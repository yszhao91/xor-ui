//! GroupFlow显式启用的组头复用原Toolbar交互；展开权威仍留在宿主。
use super::*;
use crate::core::{TextAlign, TextBaseline};

impl Toolbar {
    /// 静态Ribbon标题默认disabled；只有原Shelf明确启用的流式组头是控件。
    pub(super) fn is_group_control(&self, item: &ToolbarItem) -> bool {
        self.config.appearance == ToolbarAppearance::GroupFlow
            && item.kind == ToolbarItemKind::GroupLabel
            && !item.disabled
            && !item.key.is_empty()
    }
    pub(super) fn supports_action(&self, item: &ToolbarItem) -> bool {
        matches!(
            item.kind,
            ToolbarItemKind::Button | ToolbarItemKind::Toggle | ToolbarItemKind::Dropdown
        ) || self.is_group_control(item)
    }
    pub(super) fn render_flow_group(
        &self,
        ctx: &mut UIRenderContext,
        item: &ToolbarItem,
        rect: Rect,
    ) {
        let colors = &ctx.theme.colors;
        let hovered = self.hovered_key.as_deref() == Some(item.key.as_str());
        let pressed = self.pressed_key.as_deref() == Some(item.key.as_str());
        let focused = self.has_focus && self.focused_key.as_deref() == Some(item.key.as_str());
        let interactive = self.is_group_control(item);
        let background = if pressed {
            colors.component_active
        } else {
            colors.component_hover
        };
        let foreground = if interactive && (hovered || focused) {
            colors.text_primary
        } else {
            colors.text_secondary
        };
        let focus = colors.primary;
        ctx.push_clip(rect);
        if interactive && (hovered || pressed) {
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 3.0, background);
        }
        if interactive && focused {
            ctx.stroke_rounded_rect(rect, 3.0, 1.0, focus, None);
        }
        let icon = if item.active {
            SemanticIcon::ChevronDown
        } else {
            SemanticIcon::ChevronRight
        };
        let _ = ctx.draw_semantic_icon(icon, Point::new(rect.x, rect.y + 5.0), 12.0, foreground);
        let title =
            crate::core::text_fit::fit_text(ctx, &item.label, (rect.width - 20.0).max(0.0), 12.0);
        ctx.draw_text(
            &title,
            Point::new(rect.x + 18.0, rect.y + rect.height * 0.5),
            TextAlign::Left,
            TextBaseline::Middle,
            foreground,
            12.0,
        );
        ctx.pop_clip();
    }
}
