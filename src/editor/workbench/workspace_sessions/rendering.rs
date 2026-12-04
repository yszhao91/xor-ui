//! 复用工作台中性表面、字体与强调色，保持32逻辑像素的紧凑页签行。
use super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn draw_workspace_tabs(&self, ctx: &mut UIRenderContext) {
        let rect = self.workspace_tab_rect();
        if rect.height == 0.0 {
            return;
        }
        let colors = theme::editor_colors(&ctx.theme);
        Self::draw_rect(ctx, rect, colors.menu_bar);
        for (index, tab) in self
            .workspace_tabs
            .tabs
            .iter()
            .skip(self.workspace_tabs.offset)
            .take(self.workspace_tab_capacity())
            .enumerate()
        {
            let bounds = self.workspace_tab_bounds(index);
            let active = tab.id == self.workspace_tabs.active;
            Self::draw_rect(
                ctx,
                bounds,
                if active {
                    colors.surface
                } else if self.workspace_tabs.hovered.as_ref() == Some(&tab.id) {
                    colors.hover_surface
                } else {
                    colors.muted_surface
                },
            );
            Self::draw_rect(
                ctx,
                Rect::new(bounds.right() - 1.0, bounds.y, 1.0, bounds.height),
                colors.border,
            );
            if active {
                Self::draw_rect(
                    ctx,
                    Rect::new(bounds.x, bounds.y, bounds.width, 1.0),
                    colors.accent,
                );
            }
            let _ = ctx.draw_semantic_icon(
                crate::SemanticIcon::Folder,
                Point::new(bounds.x + 10.0, bounds.y + 8.0),
                16.0,
                colors.muted_text,
            );
            let title = crate::core::text_fit::fit_text(ctx, &tab.title, WIDTH - 60.0, 13.0);
            let mut label = StyledText::new(title)
                .position(bounds.x + 32.0, bounds.y)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(
                    StyleProps::new()
                        .size(WIDTH - 60.0, HEIGHT)
                        .color(if active {
                            colors.text
                        } else {
                            colors.muted_text
                        })
                        .font_size(13.0),
                );
            Component::render(&mut label, ctx);
            if tab.modified && self.workspace_tabs.hovered.as_ref() != Some(&tab.id) {
                let mut dirty = StyledText::new("●")
                    .position(bounds.right() - 23.0, bounds.y)
                    .baseline(TextBaseline::Middle)
                    .style(
                        StyleProps::new()
                            .size(14.0, HEIGHT)
                            .color(colors.muted_text)
                            .font_size(10.0),
                    );
                Component::render(&mut dirty, ctx);
            } else {
                let _ = ctx.draw_semantic_icon(
                    crate::SemanticIcon::Close,
                    Point::new(bounds.right() - 23.0, bounds.y + 9.0),
                    14.0,
                    colors.muted_text,
                );
            }
        }
        if self.workspace_tabs.tabs.len() > self.workspace_tab_capacity() {
            for (index, icon) in [
                crate::SemanticIcon::ChevronLeft,
                crate::SemanticIcon::ChevronRight,
            ]
            .iter()
            .enumerate()
            {
                let _ = ctx.draw_semantic_icon(
                    *icon,
                    Point::new(rect.right() - 50.0 + index as f32 * 28.0, rect.y + 8.0),
                    16.0,
                    colors.muted_text,
                );
            }
        }
        Self::draw_rect(
            ctx,
            Rect::new(rect.x, rect.bottom() - 1.0, rect.width, 1.0),
            colors.border,
        );
    }
}
