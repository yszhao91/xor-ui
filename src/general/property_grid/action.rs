//! PropertyGrid 通用一次性动作编辑器。

use crate::core::style_props::StyleProps;
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::{Component, Rect, Theme, UIRenderContext};
use crate::general::{StyledSurface, StyledText};

use super::{PropertyGridItem, PropertyGridValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ActionVisualState {
    Normal,
    Hovered,
    Focused,
    Pressed,
    Disabled,
    ReadOnly,
}

/// Action 使用统一布尔脉冲作为一次性提交值，宿主无需理解指针或键盘来源。
pub(super) fn action_trigger_value() -> PropertyGridValue {
    PropertyGridValue::Bool(true)
}

pub(super) fn action_caption(item: &PropertyGridItem) -> &str {
    match &item.value {
        PropertyGridValue::Text(value) if !value.trim().is_empty() => value,
        _ => &item.label,
    }
}

pub(super) fn action_visual_state(
    item: &PropertyGridItem,
    editable: bool,
    hovered: bool,
    focused: bool,
    pressed: bool,
) -> ActionVisualState {
    if item.disabled || !editable {
        ActionVisualState::Disabled
    } else if item.read_only {
        ActionVisualState::ReadOnly
    } else if pressed {
        ActionVisualState::Pressed
    } else if focused {
        ActionVisualState::Focused
    } else if hovered {
        ActionVisualState::Hovered
    } else {
        ActionVisualState::Normal
    }
}

pub(super) fn render_action_button(
    ctx: &mut UIRenderContext,
    rect: Rect,
    item: &PropertyGridItem,
    hovered: bool,
    focused: bool,
    pressed: bool,
    theme: &Theme,
) {
    let state = action_visual_state(item, true, hovered, focused, pressed);
    let (background, border, text) = match state {
        ActionVisualState::Pressed => (
            theme.colors.primary,
            theme.colors.primary,
            theme.colors.text_primary,
        ),
        ActionVisualState::Focused => (
            theme.colors.bg_elevated,
            theme.colors.primary,
            theme.colors.text_primary,
        ),
        ActionVisualState::Hovered => (
            theme.colors.component_hover,
            theme.colors.primary,
            theme.colors.text_primary,
        ),
        ActionVisualState::Disabled | ActionVisualState::ReadOnly => (
            theme.colors.bg_elevated,
            theme.colors.border,
            theme.colors.text_disabled,
        ),
        ActionVisualState::Normal => (
            theme.colors.bg_container,
            theme.colors.border,
            theme.colors.text_secondary,
        ),
    };
    let button = Rect::new(
        rect.x + 1.0,
        rect.y + 1.0,
        rect.width - 2.0,
        rect.height - 2.0,
    );
    let mut surface = StyledSurface::from_rect(button).style(
        StyleProps::new()
            .size(button.width, button.height)
            .background(background)
            .border_radius(4.0)
            .border_width(1.0)
            .border_color(border),
    );
    Component::render(&mut surface, ctx);

    let mut caption = StyledText::new(action_caption(item))
        .position(button.x + 8.0, button.y)
        .align(TextAlign::Center)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size((button.width - 16.0).max(0.0), button.height)
                .color(text)
                .font_size(12.0),
        );
    Component::render(&mut caption, ctx);
}
