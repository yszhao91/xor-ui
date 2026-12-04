use super::*;

impl ScrollView {
    pub(super) fn handle_scrollbar_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                // 转换为本地坐标
                let Some(local_pos) = self.event_local_point(event) else {
                    return false;
                };

                // 更新滚动条悬停状态
                self.scrollbar_hover = None;

                if let Some(v_rect) = self.get_vertical_scrollbar_rect()
                    && local_pos.x >= v_rect.x
                    && local_pos.x <= v_rect.x + v_rect.width
                    && local_pos.y >= v_rect.y
                    && local_pos.y <= v_rect.y + v_rect.height
                {
                    self.scrollbar_hover = Some(ScrollBarHover::Vertical);
                    self.scrollbar_visible_timer = 2.0;
                }

                if let Some(h_rect) = self.get_horizontal_scrollbar_rect()
                    && local_pos.x >= h_rect.x
                    && local_pos.x <= h_rect.x + h_rect.width
                    && local_pos.y >= h_rect.y
                    && local_pos.y <= h_rect.y + h_rect.height
                {
                    self.scrollbar_hover = Some(ScrollBarHover::Horizontal);
                    self.scrollbar_visible_timer = 2.0;
                }

                // 处理拖动
                if let Some(drag) = self.dragging_scrollbar {
                    match drag {
                        ScrollBarDrag::Vertical {
                            start_y,
                            start_offset,
                        } => {
                            if let Some(metrics) =
                                crate::layout::scrollbar::VerticalScrollMetrics::new(
                                    Rect::new(
                                        self.size.0 - self.config.scrollbar.width,
                                        0.0,
                                        self.config.scrollbar.width,
                                        self.size.1,
                                    ),
                                    self.content_size.1,
                                    self.scroll_offset.y,
                                )
                            {
                                self.scroll_to(
                                    self.scroll_offset.x,
                                    metrics.offset_after_drag(start_offset, local_pos.y - start_y),
                                );
                            }
                        }
                        ScrollBarDrag::Horizontal {
                            start_x,
                            start_offset,
                        } => {
                            let delta_x = local_pos.x - start_x;
                            let max_scroll = self.content_size.0 - self.size.0;
                            let scrollbar_width = (self.size.0 / self.content_size.0) * self.size.0;
                            let scrollbar_width = scrollbar_width.max(20.0);
                            let max_scrollbar_offset = self.size.0 - scrollbar_width;

                            if max_scrollbar_offset > 0.0 {
                                let scroll_ratio = delta_x / max_scrollbar_offset;
                                self.scroll_to(
                                    start_offset + scroll_ratio * max_scroll,
                                    self.scroll_offset.y,
                                );
                            }
                        }
                    }
                    ctx.request_redraw();
                    return true;
                }

                false
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                // 转换为本地坐标
                let Some(local_pos) = self.event_local_point(event) else {
                    return false;
                };

                // 检查是否点击滚动条
                let on_vertical_track = self.get_vertical_scrollbar_rect().is_some_and(|thumb| {
                    Rect::new(thumb.x, 0.0, thumb.width, self.size.1).contains(local_pos)
                });
                let on_horizontal_track =
                    self.get_horizontal_scrollbar_rect().is_some_and(|thumb| {
                        Rect::new(0.0, thumb.y, self.size.0, thumb.height).contains(local_pos)
                    });
                // 滚动不转移文本焦点；同时阻止默认 Blur 取消第一次滑块拖动。
                if (on_vertical_track || on_horizontal_track)
                    && let Some(focused) = ctx.focused()
                {
                    ctx.request_focus(focused);
                }
                if let Some(v_rect) = self.get_vertical_scrollbar_rect()
                    && local_pos.x >= v_rect.x
                    && local_pos.x <= v_rect.x + v_rect.width
                    && local_pos.y >= v_rect.y
                    && local_pos.y <= v_rect.y + v_rect.height
                {
                    ctx.capture_pointer(self.id);
                    self.dragging_scrollbar = Some(ScrollBarDrag::Vertical {
                        start_y: local_pos.y,
                        start_offset: self.scroll_offset.y,
                    });
                    return true;
                }

                if let Some(h_rect) = self.get_horizontal_scrollbar_rect()
                    && local_pos.x >= h_rect.x
                    && local_pos.x <= h_rect.x + h_rect.width
                    && local_pos.y >= h_rect.y
                    && local_pos.y <= h_rect.y + h_rect.height
                {
                    ctx.capture_pointer(self.id);
                    self.dragging_scrollbar = Some(ScrollBarDrag::Horizontal {
                        start_x: local_pos.x,
                        start_offset: self.scroll_offset.x,
                    });
                    return true;
                }

                if let Some(v_rect) = self.get_vertical_scrollbar_rect() {
                    let track = Rect::new(v_rect.x, 0.0, v_rect.width, self.size.1);
                    if track.contains(local_pos) {
                        self.scroll_by(
                            0.0,
                            if local_pos.y < v_rect.y {
                                -self.size.1
                            } else {
                                self.size.1
                            },
                        );
                        return true;
                    }
                }
                if let Some(h_rect) = self.get_horizontal_scrollbar_rect() {
                    let track = Rect::new(0.0, h_rect.y, self.size.0, h_rect.height);
                    if track.contains(local_pos) {
                        self.scroll_by(
                            if local_pos.x < h_rect.x {
                                -self.size.0
                            } else {
                                self.size.0
                            },
                            0.0,
                        );
                        return true;
                    }
                }

                false
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up)
                || event.is_primary_pointer_event(PointerPhase::Click) =>
            {
                if self.dragging_scrollbar.is_some() {
                    self.dragging_scrollbar = None;
                    ctx.release_pointer(self.id);
                    ctx.request_redraw();
                    return true;
                }
                false
            }
            _ if event.is_key_down(crate::core::KeyCode::Escape)
                || matches!(event, UiEvent::Blur(_)) =>
            {
                let dragging = self.dragging_scrollbar.take().is_some();
                ctx.release_pointer(self.id);
                dragging
            }
            _ => false,
        }
    }
}
