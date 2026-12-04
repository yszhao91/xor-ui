//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Pagination {
    pub(super) fn activate_target(&mut self, target: PaginationTarget) -> bool {
        if self.is_target_disabled(target) {
            return false;
        }

        match target {
            PaginationTarget::Prev => {
                self.config.current = self.config.current.saturating_sub(1).max(1);
                self.clicked_page = Some(self.config.current);
                true
            }
            PaginationTarget::Next => {
                self.config.current = (self.config.current + 1).min(self.page_count());
                self.clicked_page = Some(self.config.current);
                true
            }
            PaginationTarget::Page(page) => {
                self.config.current = page.clamp(1, self.page_count());
                self.clicked_page = Some(self.config.current);
                true
            }
            PaginationTarget::PageSize(size) => {
                self.config.page_size = size.max(1);
                self.clamp_current();
                self.changed_page_size = Some(self.config.page_size);
                true
            }
            PaginationTarget::Ellipsis => false,
        }
    }

    pub(super) fn render_button(
        &self,
        ctx: &mut UIRenderContext,
        rect: Rect,
        target: PaginationTarget,
        label: Option<String>,
        icon: Option<SemanticIcon>,
    ) {
        let theme = current_theme();
        let selected = match target {
            PaginationTarget::Page(page) => page == self.config.current,
            PaginationTarget::PageSize(size) => size == self.config.page_size,
            _ => false,
        };
        let disabled = self.is_target_disabled(target);
        let hovered = self.hovered_target == Some(target) && !disabled;
        let pressed = self.pressed_target == Some(target) && !disabled;

        let bg = if selected {
            theme.colors.primary
        } else if pressed {
            theme.colors.primary_bg_hover
        } else if hovered {
            theme.colors.component_hover
        } else if disabled {
            theme.colors.bg_layout
        } else {
            theme.colors.bg_container
        };
        let border = if selected {
            theme.colors.primary
        } else {
            theme.colors.border_secondary
        };
        let text = if selected {
            [1.0, 1.0, 1.0, 1.0]
        } else if disabled {
            theme.colors.text_disabled
        } else if hovered || pressed {
            theme.colors.primary
        } else {
            theme.colors.text_primary
        };

        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, bg);
        ctx.stroke_rounded_rect(rect, 4.0, 1.0, border, None);

        if let Some(icon) = icon {
            let _ = ctx.draw_semantic_icon(
                icon,
                Point::new(rect.x + (rect.width - 14.0) / 2.0, rect.y + 8.0),
                14.0,
                text,
            );
        } else if let Some(label) = label {
            ctx.draw_text(
                &label,
                Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                text,
                12.0,
            );
        }
    }
}
