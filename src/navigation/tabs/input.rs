//! 标签输入路由；命中依赖最近一次有效绘制几何。
use super::*;

impl Tabs {
    pub(super) fn handle_event_internal(&mut self, event: &UiEvent) -> Option<TabEvent> {
        // 标签数量已经变化而尚未重绘时，旧命中几何不能用于新的条目。
        if self.cached_tab_widths.len() != self.tabs.len() {
            self.hovered_tab = None;
            self.hovered_close = None;
            return None;
        }
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                let pos = self.transform.event_point_to_local(event)?;
                let tab_bar_height = self.get_tab_bar_height();
                let tab_bar_y = match self.config.tab_placement {
                    TabPlacement::Top => 0.0,
                    TabPlacement::Bottom => self.size.1 - tab_bar_height,
                    _ => 0.0,
                };

                if pos.y < tab_bar_y || pos.y > tab_bar_y + tab_bar_height {
                    self.hovered_tab = None;
                    self.hovered_close = None;
                    return None;
                }

                let (padding_h, _) = self.get_tab_padding();
                let _font_size = self.get_font_size();
                let gutter = self.config.tab_bar_gutter.unwrap_or(32.0);

                // 使用缓存的tab宽度
                let tab_widths = &self.cached_tab_widths;
                if tab_widths.is_empty() {
                    return None;
                }

                let total_width = self.cached_total_width(gutter);
                let overflow =
                    self.horizontal_overflow_metrics(total_width, tab_bar_y, tab_bar_height);
                if overflow.overflow
                    && (overflow.left_control.contains(pos) || overflow.right_control.contains(pos))
                {
                    self.hovered_tab = None;
                    self.hovered_close = None;
                    return None;
                }
                if overflow.overflow
                    && (pos.x < overflow.viewport_start
                        || pos.x > overflow.viewport_start + overflow.viewport_width)
                {
                    self.hovered_tab = None;
                    self.hovered_close = None;
                    return None;
                }

                let mut tab_x = overflow.tab_start + self.scroll_offset;

                for (idx, tab) in self.tabs.iter().enumerate() {
                    let tab_width = tab_widths[idx];

                    if pos.x >= tab_x && pos.x <= tab_x + tab_width {
                        self.hovered_tab = Some(idx);

                        // Check if hovering over close button
                        if self.config.tab_type == TabType::EditableCard && tab.closable {
                            let close_size = 14.0;
                            let close_x = tab_x + tab_width - padding_h - close_size;
                            let close_y = tab_bar_y + (tab_bar_height - close_size) / 2.0;

                            if pos.x >= close_x
                                && pos.x <= close_x + close_size
                                && pos.y >= close_y
                                && pos.y <= close_y + close_size
                            {
                                self.hovered_close = Some(idx);
                            } else {
                                self.hovered_close = None;
                            }
                        }

                        return None;
                    }

                    tab_x += tab_width + gutter;
                }

                // Check add button
                if self.config.tab_type == TabType::EditableCard && !self.config.hide_add {
                    let add_size = 20.0;
                    let add_y = tab_bar_y + (tab_bar_height - add_size) / 2.0;

                    if pos.x >= tab_x
                        && pos.x <= tab_x + add_size
                        && pos.y >= add_y
                        && pos.y <= add_y + add_size
                    {
                        // Hovering over add button
                        return None;
                    }
                }

                self.hovered_tab = None;
                self.hovered_close = None;
                None
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                let pos = self.transform.event_point_to_local(event)?;
                let tab_bar_height = self.get_tab_bar_height();
                let tab_bar_y = match self.config.tab_placement {
                    TabPlacement::Top => 0.0,
                    TabPlacement::Bottom => self.size.1 - tab_bar_height,
                    _ => 0.0,
                };

                if pos.y < tab_bar_y || pos.y > tab_bar_y + tab_bar_height {
                    return None;
                }

                let (padding_h, _) = self.get_tab_padding();
                let _font_size = self.get_font_size();
                let gutter = self.config.tab_bar_gutter.unwrap_or(32.0);

                // 使用缓存的tab宽度
                let tab_widths = &self.cached_tab_widths;
                if tab_widths.is_empty() {
                    return None;
                }

                let total_width = self.cached_total_width(gutter);
                let overflow =
                    self.horizontal_overflow_metrics(total_width, tab_bar_y, tab_bar_height);
                if overflow.overflow && overflow.left_control.contains(pos) {
                    if self.scroll_offset < -0.5 {
                        self.scroll_offset = (self.scroll_offset
                            + overflow.viewport_width.max(Self::OVERFLOW_CONTROL_WIDTH) * 0.7)
                            .min(0.0);
                        return Some(TabEvent::Scroll(TabScrollDirection::Left));
                    }
                    return None;
                }
                if overflow.overflow && overflow.right_control.contains(pos) {
                    if self.scroll_offset > overflow.min_scroll + 0.5 {
                        self.scroll_offset = (self.scroll_offset
                            - overflow.viewport_width.max(Self::OVERFLOW_CONTROL_WIDTH) * 0.7)
                            .max(overflow.min_scroll);
                        return Some(TabEvent::Scroll(TabScrollDirection::Right));
                    }
                    return None;
                }
                if overflow.overflow
                    && (pos.x < overflow.viewport_start
                        || pos.x > overflow.viewport_start + overflow.viewport_width)
                {
                    return None;
                }

                let mut tab_x = overflow.tab_start + self.scroll_offset;

                for (idx, tab) in self.tabs.iter().enumerate() {
                    if tab.disabled {
                        tab_x += tab_widths[idx] + gutter;
                        continue;
                    }

                    let tab_width = tab_widths[idx];

                    if pos.x >= tab_x && pos.x <= tab_x + tab_width {
                        // Check if clicking close button
                        if self.config.tab_type == TabType::EditableCard && tab.closable {
                            let close_size = 14.0;
                            let close_x = tab_x + tab_width - padding_h - close_size;
                            let close_y = tab_bar_y + (tab_bar_height - close_size) / 2.0;

                            if pos.x >= close_x
                                && pos.x <= close_x + close_size
                                && pos.y >= close_y
                                && pos.y <= close_y + close_size
                            {
                                return Some(TabEvent::Edit(tab.key.clone(), EditAction::Remove));
                            }
                        }

                        return Some(TabEvent::Click(tab.key.clone()));
                    }

                    tab_x += tab_width + gutter;
                }

                // Check add button click
                if self.config.tab_type == TabType::EditableCard && !self.config.hide_add {
                    let add_size = 20.0;
                    let add_y = tab_bar_y + (tab_bar_height - add_size) / 2.0;

                    if pos.x >= tab_x
                        && pos.x <= tab_x + add_size
                        && pos.y >= add_y
                        && pos.y <= add_y + add_size
                    {
                        return Some(TabEvent::Edit(String::new(), EditAction::Add));
                    }
                }

                None
            }
            UiEvent::Wheel(wheel_event) => {
                let pos = self.transform.event_point_to_local(event)?;
                // 检查鼠标是否在 tab bar 区域
                let tab_bar_height = self.get_tab_bar_height();
                let tab_bar_y = match self.config.tab_placement {
                    TabPlacement::Top => 0.0,
                    TabPlacement::Bottom => self.size.1 - tab_bar_height,
                    _ => 0.0,
                };

                // 验证鼠标位置在 tab bar 内
                if pos.y < tab_bar_y || pos.y > tab_bar_y + tab_bar_height {
                    return None;
                }

                // 计算总宽度
                let gutter = self
                    .config
                    .tab_bar_gutter
                    .unwrap_or(self.theme.horizontal_item_gutter);
                let total_width = self.cached_total_width(gutter);
                let overflow =
                    self.horizontal_overflow_metrics(total_width, tab_bar_y, tab_bar_height);

                // 如果内容超出容器宽度，允许滚动
                if overflow.overflow {
                    // 水平滚动（使用垂直滚轮）
                    let scroll_speed = 30.0;
                    self.scroll_offset += wheel_event.delta_y * scroll_speed;

                    // 限制滚动范围
                    self.scroll_offset = self.scroll_offset.clamp(overflow.min_scroll, 0.0);

                    return Some(TabEvent::Scroll(if wheel_event.delta_y > 0.0 {
                        TabScrollDirection::Left
                    } else {
                        TabScrollDirection::Right
                    }));
                }

                None
            }
            _ => None,
        }
    }
}
