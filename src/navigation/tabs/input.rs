//! 命中依据最近一次绘制。按钮、标签和关闭区均使用同一 DIP 坐标。
use super::geometry::TabLayout;
use super::*;

impl Tabs {
    fn current_layout(&self) -> Option<&TabLayout> {
        self.layout.as_ref().filter(|layout| {
            layout.placement == self.config.tab_placement
                && layout.bar == self.bar_rect()
                && layout.items.len() == self.tabs.len()
                && self
                    .tabs
                    .iter()
                    .zip(&layout.items)
                    .all(|(tab, (id, _))| tab.instance_id() == *id)
        })
    }

    pub(super) fn hit_item(&self, event: &UiEvent) -> Option<(usize, bool)> {
        let point = self.transform.event_point_to_local(event)?;
        let layout = self.current_layout()?;
        if !layout.viewport.contains(point) || layout.scroll != self.scroll_offset {
            return None;
        }
        let index = layout
            .items
            .iter()
            .position(|(_, rect)| rect.contains(point))?;
        let tab = &self.tabs[index];
        if tab.disabled {
            return None;
        }
        let close = self.config.tab_type == TabType::EditableCard
            && tab.closable
            && self.close_rect(layout.items[index].1).contains(point);
        Some((index, close))
    }

    pub(super) fn handle_event_internal(&mut self, event: &UiEvent) -> Option<TabEvent> {
        if event.is_pointer_event(PointerPhase::Move) || event.is_pointer_event(PointerPhase::Leave)
        {
            let hit = self
                .hit_item(event)
                .filter(|_| !event.is_pointer_event(PointerPhase::Leave));
            self.hovered_tab = hit.map(|(i, _)| i);
            self.hovered_close = hit.and_then(|(i, close)| close.then_some(i));
            return None;
        }
        let point = self.transform.event_point_to_local(event)?;
        let layout = self.current_layout()?;
        if !layout.bar.contains(point) {
            return None;
        }
        let delta = if let UiEvent::Wheel(wheel) = event {
            let delta = if !self.vertical() && wheel.delta_x.abs() > wheel.delta_y.abs() {
                wheel.delta_x
            } else {
                wheel.delta_y
            };
            // 像素事件已换算为 DIP；传统滚轮沿用每行 30 DIP。
            delta
                * match wheel.wheel_type {
                    crate::WheelType::Pixel => 1.,
                    crate::WheelType::Line => 30.,
                    crate::WheelType::Page if self.vertical() => layout.viewport.height,
                    crate::WheelType::Page => layout.viewport.width,
                }
        } else if event.is_primary_pointer_event(PointerPhase::Click) {
            if layout.add.is_some_and(|button| button.contains(point))
                && !self.config.hide_add
                && self.config.tab_type == TabType::EditableCard
            {
                return Some(TabEvent::Edit(String::new(), EditAction::Add));
            }
            if let Some((i, close)) = self.hit_item(event) {
                let key = self.tabs[i].key.clone();
                return Some(if close {
                    TabEvent::Edit(key, EditAction::Remove)
                } else {
                    TabEvent::Click(key)
                });
            }
            let (left, right) = layout.arrows?;
            let step = layout.viewport.width.max(Self::OVERFLOW_CONTROL_WIDTH) * 0.7;
            if left.contains(point) {
                step
            } else if right.contains(point) {
                -step
            } else {
                return None;
            }
        } else {
            return None;
        };
        let next = (self.scroll_offset + delta).clamp(layout.min_scroll, 0.);
        if next == self.scroll_offset || !next.is_finite() {
            return None;
        }
        self.hovered_tab = None;
        self.hovered_close = None;
        self.scroll_offset = next;
        Some(TabEvent::Scroll(match (self.vertical(), delta > 0.) {
            (true, true) => TabScrollDirection::Top,
            (true, false) => TabScrollDirection::Bottom,
            (false, true) => TabScrollDirection::Left,
            (false, false) => TabScrollDirection::Right,
        }))
    }
}
