//! interaction：复用原类型和状态，保留原执行顺序。
use super::*;

impl Breadcrumb {
    pub(super) fn activate_item(&mut self, index: usize) -> bool {
        if !self.can_activate(index) {
            return false;
        }
        self.selected_index = Some(index);
        self.clicked_index = Some(index);
        true
    }

    pub(super) fn move_focus(&mut self, delta: isize) -> EventPropagation {
        if self.items.is_empty() {
            return EventPropagation::Continue;
        }

        let start = self
            .hovered_index
            .or(self.selected_index)
            .or_else(|| self.current_index())
            .unwrap_or(0);
        let mut next = start as isize;
        for _ in 0..self.items.len() {
            next = (next + delta).clamp(0, self.items.len() as isize - 1);
            let index = next as usize;
            if index == start {
                break;
            }
            if self.can_activate(index) {
                self.hovered_index = Some(index);
                return EventPropagation::Stop;
            }
            if next == 0 || next == self.items.len() as isize - 1 {
                break;
            }
        }
        EventPropagation::Continue
    }

    pub(super) fn set_focus_to_edge(&mut self, first: bool) -> EventPropagation {
        let range: Box<dyn Iterator<Item = usize>> = if first {
            Box::new(0..self.items.len())
        } else {
            Box::new((0..self.items.len()).rev())
        };
        for index in range {
            if self.can_activate(index) {
                self.hovered_index = Some(index);
                return EventPropagation::Stop;
            }
        }
        EventPropagation::Continue
    }

    pub(super) fn render_separator(&self, ctx: &mut UIRenderContext, rect: Rect) {
        let theme = current_theme();
        if self.config.separator.trim().eq_ignore_ascii_case("chevron")
            || self.config.separator.trim() == ">"
        {
            let _ = ctx.draw_semantic_icon(
                SemanticIcon::ChevronRight,
                Point::new(rect.x + 2.0, rect.y + 8.0),
                14.0,
                theme.colors.text_quaternary,
            );
        } else {
            ctx.draw_text(
                &self.config.separator,
                Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_quaternary,
                13.0,
            );
        }
    }
}
