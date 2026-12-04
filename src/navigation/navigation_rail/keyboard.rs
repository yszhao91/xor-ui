//! 单个 Tab 停靠点内的方向键导航；焦点与宿主选中分离，确认才切换面板。
use super::*;
use crate::core::{KeyCode, Point, PointerPhase};
impl NavigationRail {
    fn enabled_keys(&mut self) -> Vec<String> {
        self.toolbar()
            .items
            .clone()
            .into_iter()
            .chain(self.footer.items.clone())
            .filter(|item| {
                !item.disabled
                    && matches!(
                        item.kind,
                        crate::ToolbarItemKind::Button | crate::ToolbarItemKind::Toggle
                    )
            })
            .map(|item| item.key)
            .collect()
    }
    pub(super) fn handle_navigation_key(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> Option<EventPropagation> {
        self.focused = ctx.has_focus(self.id);
        if !self.focused {
            return None;
        }
        let UiEvent::Keyboard(key) = event else {
            return None;
        };
        if !key.is_down() || key.ctrl || key.alt || key.meta {
            return None;
        }
        let keys = self.enabled_keys();
        if keys.is_empty() {
            return None;
        }
        let current = self
            .focus_key
            .as_ref()
            .and_then(|key| keys.iter().position(|k| k == key));
        let index = match key.key {
            KeyCode::Home => 0,
            KeyCode::End => keys.len() - 1,
            KeyCode::Up | KeyCode::Left => current.map_or(keys.len() - 1, |index| {
                (index + keys.len() - 1) % keys.len()
            }),
            KeyCode::Down | KeyCode::Right => current.map_or(0, |index| (index + 1) % keys.len()),
            KeyCode::Enter | KeyCode::Space if !key.repeat => {
                let key = self
                    .focus_key
                    .clone()
                    .filter(|key| keys.contains(key))
                    .unwrap_or_else(|| keys[0].clone());
                let toolbar = if self.footer.items.iter().any(|item| item.key == key) {
                    &mut self.footer
                } else {
                    self.toolbar()
                };
                let rect = toolbar.item_rect(&key)?;
                let (x, y) = toolbar.transform.local_to_world(rect.x + 1.0, rect.y + 1.0);
                // 复用 Toolbar 的禁用/单次动作机制，不执行领域命令。
                toolbar.handle_event(ctx, &UiEvent::pointer_click(Point::new(x, y)));
                ctx.request_redraw();
                return Some(EventPropagation::Stop);
            }
            _ => return None,
        };
        self.focus_key = Some(keys[index].clone());
        if let Some(rect) = self.toolbar().item_rect(&keys[index]) {
            let visible = self.scroll.size.1;
            let offset = self.scroll.scroll_offset.y;
            let next = if rect.y < offset {
                rect.y
            } else {
                (rect.bottom() - visible).max(offset)
            };
            self.scroll.scroll_to(0.0, next);
            self.scroll.layout_children();
        }
        ctx.request_redraw();
        Some(EventPropagation::Stop)
    }
    pub(super) fn draw_keyboard_focus(&mut self, ctx: &mut UIRenderContext) {
        if !self.focused {
            return;
        }
        let Some(key) = self
            .focus_key
            .clone()
            .or_else(|| self.enabled_keys().first().cloned())
        else {
            return;
        };
        let Some(rect) = self.item_rect(&key) else {
            return;
        };
        let Some((x, y)) = self.transform.world_to_local(rect.x, rect.y) else {
            return;
        };
        ctx.push_clip(self.local_bounds());
        let color = ctx.theme.colors.primary;
        let a = Point::new(x + 1.0, y + 1.0);
        let b = Point::new(x + rect.width - 1.0, y + rect.height - 1.0);
        for (start, end) in [
            (a, Point::new(b.x, a.y)),
            (Point::new(b.x, a.y), b),
            (b, Point::new(a.x, b.y)),
            (Point::new(a.x, b.y), a),
        ] {
            ctx.draw_line(start, end, 1.0, color);
        }
        ctx.pop_clip();
    }
    pub(super) fn reconcile_navigation_focus(&mut self, ctx: &mut EventCtx) {
        let focused = ctx.has_focus(self.id);
        if self.focused != focused {
            self.focused = focused;
            ctx.request_redraw();
        }
        let keys = self.enabled_keys();
        if self
            .focus_key
            .as_ref()
            .is_none_or(|key| !keys.contains(key))
        {
            self.focus_key = keys.first().cloned();
        }
    }
    pub(super) fn focus_pointer_item(&mut self, event: &UiEvent) {
        if !event.is_primary_pointer_event(PointerPhase::Down) {
            return;
        }
        let Some(point) = event.pointer_position() else {
            return;
        };
        for key in self.enabled_keys() {
            if self
                .item_rect(&key)
                .is_some_and(|rect| rect.contains(point))
            {
                self.focus_key = Some(key);
                break;
            }
        }
    }
}
