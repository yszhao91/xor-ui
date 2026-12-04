//! 分类只借原Toolbar实际焦点和原网格；不创建第二焦点/布局/命令所有者。
use super::*;
use crate::core::{KeyCode, PointerPhase};

impl CommandShelf {
    pub(super) fn handle_category_keyboard(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        let UiEvent::Keyboard(key) = event else {
            return false;
        };
        if !key.is_down()
            || !key.ctrl
            || key.alt
            || key.shift
            || key.meta
            || !matches!(key.key, KeyCode::PageUp | KeyCode::PageDown)
            || !ctx.has_focus(self.content.get_mut().toolbar.focus_id())
        {
            return false;
        }
        if self.items.is_empty() {
            return false;
        }
        if key.repeat {
            return true;
        }
        let categories = self.categories();
        let mut values = vec![None];
        values.extend(categories.into_iter().map(Some));
        let current = values
            .iter()
            .position(|value| value == &self.category)
            .unwrap_or(0);
        let next = if key.key == KeyCode::PageDown {
            (current + 1) % values.len()
        } else {
            (current + values.len() - 1) % values.len()
        };
        self.select_category(values.swap_remove(next));
        self.refresh_content();
        ctx.request_redraw();
        true
    }

    pub(super) fn reconcile_category_pointer(&mut self, ctx: &mut EventCtx, event: &UiEvent) {
        let fresh_down = event.is_primary_pointer_event(PointerPhase::Down);
        if !fresh_down && !event.is_pointer_event(PointerPhase::Move) {
            return;
        }
        if fresh_down && self.pressed.is_some() {
            self.cancel_header_press();
            ctx.request_redraw();
        }
        let hovered = self
            .transform
            .event_point_to_local(event)
            .and_then(|point| {
                self.category_layout()
                    .0
                    .into_iter()
                    .find_map(|(category, rect)| {
                        rect.contains(point)
                            .then_some(geometry::Hit::Category(category))
                    })
            });
        if self.hovered_category != hovered {
            self.hovered_category = hovered;
            ctx.request_redraw();
        }
    }

    pub(super) fn clear_category_hover(&mut self, ctx: &mut EventCtx) {
        if self.hovered_category.take().is_some() {
            ctx.request_redraw();
        }
    }

    /// 模型/几何变化只撤销本分类瞬态，原Shelf仍持有未结束手势的尾Click屏障。
    pub(super) fn reset_category_interaction(&mut self) {
        self.hovered_category = None;
        self.cancel_header_press();
    }
}
