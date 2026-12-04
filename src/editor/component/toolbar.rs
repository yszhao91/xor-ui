//! Inspector历史按钮的绘制，不承载编辑事务。
use super::*;
use crate::general::StyledIcon;

pub(super) fn draw_tool_button(
    ctx: &mut UIRenderContext,
    rect: Rect,
    icon: SemanticIcon,
    enabled: bool,
) {
    let theme = current_theme();
    let mut surface = StyledSurface::from_rect(rect).style(
        StyleProps::new()
            .size(rect.width, rect.height)
            .background(if enabled {
                theme.colors.bg_elevated
            } else {
                theme.colors.bg_container
            })
            .border_radius(5.0)
            .border_width(1.0)
            .border_color(theme.colors.border),
    );
    Component::render(&mut surface, ctx);
    let mut icon = StyledIcon::new(icon, 14.0)
        .position(
            rect.x + (rect.width - 14.0) / 2.0,
            rect.y + (rect.height - 14.0) / 2.0,
        )
        .style(StyleProps::new().size(14.0, 14.0).color(if enabled {
            theme.colors.text_secondary
        } else {
            theme.colors.text_disabled
        }));
    Component::render(&mut icon, ctx);
}

impl EditorInspector {
    pub(super) fn search_width(width: f32) -> f32 {
        (width - TOOLBAR_PADDING * 2.0 - TOOL_BUTTON_SIZE * 2.0 - TOOL_BUTTON_GAP * 2.0).max(44.0)
    }

    pub(super) fn undo_rect(&self) -> Rect {
        Rect::new(
            self.size.0 - TOOLBAR_PADDING - TOOL_BUTTON_SIZE * 2.0 - TOOL_BUTTON_GAP,
            TOOLBAR_PADDING,
            TOOL_BUTTON_SIZE,
            TOOL_BUTTON_SIZE,
        )
    }

    pub(super) fn redo_rect(&self) -> Rect {
        Rect::new(
            self.size.0 - TOOLBAR_PADDING - TOOL_BUTTON_SIZE,
            TOOLBAR_PADDING,
            TOOL_BUTTON_SIZE,
            TOOL_BUTTON_SIZE,
        )
    }
}
