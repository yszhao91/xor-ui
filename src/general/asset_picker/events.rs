//! 目录、搜索、键盘、滚轮及滑块统一浏览；确认前不提交资产引用。
use super::*;

impl AssetPicker {
    pub(super) fn process_buttons(&mut self, ctx: &mut EventCtx) {
        if std::mem::take(&mut self.import.clicked) {
            self.result = Some(AssetPickerResult::ImportRequested);
            self.close(ctx);
        }
        if std::mem::take(&mut self.cancel.clicked) {
            self.close(ctx);
        }
        if std::mem::take(&mut self.clear.clicked) {
            self.result = Some(AssetPickerResult::Cleared);
            self.close(ctx);
        }
        if std::mem::take(&mut self.confirm.clicked) {
            self.confirm_selection(ctx);
        }
        self.confirm.config.disabled = !self.selected_entry().is_some_and(|entry| entry.enabled);
    }
    fn move_selection(&mut self, delta: isize) {
        if self.visible.is_empty() {
            return;
        }
        let index = self
            .visible
            .iter()
            .position(|index| self.selected.as_deref() == Some(&self.entries[*index].item.id));
        let next = match index {
            Some(index) => index
                .saturating_add_signed(delta)
                .min(self.visible.len() - 1),
            None => 0,
        };
        self.selected = Some(self.entries[self.visible[next]].item.id.clone());
        self.keep_selection_visible();
    }
    pub(super) fn handle_picker_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) {
        if event.is_key_down(KeyCode::Escape) {
            self.close(ctx);
            return;
        }
        if self.scroll_drag.is_some() {
            if event.is_pointer_event(PointerPhase::Move)
                && let Some(point) = self.transform.event_point_to_local(event)
                && let Some(metrics) = self.scrollbar()
                && let Some((start_y, start_scroll)) = self.scroll_drag
            {
                self.scroll = metrics.offset_after_drag(start_scroll, point.y - start_y);
                ctx.request_redraw();
                return;
            }
            if event.is_primary_pointer_event(PointerPhase::Up) {
                self.scroll_drag = None;
                ctx.release_pointer(self.id);
                ctx.request_redraw();
                return;
            }
        }
        if self.folder.is_open {
            Component::handle_event(&mut self.folder, ctx, event);
            self.synchronize_controls(ctx);
            return;
        }
        if event.is_key_down(KeyCode::Enter) {
            self.confirm_selection(ctx);
            return;
        }
        if let Some(delta) = if event.is_key_down(KeyCode::Up) {
            Some(-(self.columns() as isize))
        } else if event.is_key_down(KeyCode::Down) {
            Some(self.columns() as isize)
        } else {
            None
        } {
            self.move_selection(delta);
            ctx.request_redraw();
            return;
        }
        if let UiEvent::Wheel(wheel) = event
            && self
                .transform
                .world_point_to_local(wheel.position)
                .is_some_and(|point| self.grid_rect().contains(point))
        {
            self.scroll -= wheel.delta_y
                * match wheel.wheel_type {
                    crate::core::WheelType::Line => geometry::TILE_HEIGHT,
                    crate::core::WheelType::Pixel => 1.0,
                    crate::core::WheelType::Page => self.grid_rect().height,
                };
            self.clamp_scroll();
            ctx.request_redraw();
            return;
        }
        let query = self.search.value().to_owned();
        if ctx.has_focus(self.id)
            && (event.is_key_down(KeyCode::Left) || event.is_key_down(KeyCode::Right))
        {
            self.move_selection(if event.is_key_down(KeyCode::Left) {
                -1
            } else {
                1
            });
            ctx.request_redraw();
            return;
        }
        Component::handle_event(&mut self.search, ctx, event);
        Component::handle_event(&mut self.folder, ctx, event);
        for button in [
            &mut self.clear,
            &mut self.cancel,
            &mut self.confirm,
            &mut self.import,
        ] {
            Component::handle_event(button, ctx, event);
        }
        if self.search.value() != query {
            self.scroll = 0.0;
            self.rebuild_visible();
            ctx.request_redraw();
        }
        self.synchronize_controls(ctx);
        self.process_buttons(ctx);
        if !self.open {
            return;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return;
        };
        if event.is_primary_pointer_event(PointerPhase::Down)
            && let Some(metrics) = self
                .scrollbar()
                .filter(|metrics| metrics.track.contains(point))
        {
            if metrics.thumb.contains(point) {
                self.scroll_drag = Some((point.y, self.scroll));
                ctx.capture_pointer(self.id);
            } else {
                self.scroll += if point.y < metrics.thumb.y {
                    -metrics.track.height
                } else {
                    metrics.track.height
                };
                self.clamp_scroll();
            }
            ctx.request_redraw();
            return;
        }
        if self.grid_rect().contains(point)
            && event.is_primary_pointer_event(PointerPhase::Click)
            && let Some((index, _)) = self
                .tile_rects()
                .into_iter()
                .find(|(_, rect)| rect.contains(point))
        {
            self.selected = Some(self.entries[index].item.id.clone());
            ctx.request_focus(self.id);
            self.process_buttons(ctx);
            ctx.request_redraw();
        }
    }
}
