//! 视口浮层的正文与动作呈现；各文字区只占自己的内容预算。
use super::*;
use xor_ui::core::text_fit::fit_text;

pub(super) fn draw_info(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &EditorWorkbenchState,
    model: &ViewportChromeModel,
) {
    let mode_is_visible = model
        .view_styles
        .iter()
        .any(|action| action.active && action.label == model.mode_text);
    // 活动工具条和文档栏已呈现同一模式，场景内不再叠一张重复白卡。
    // 单位/相机等独立状态仍保留，不能丢掉宿主提供的有效信息。
    if rect.width < 54.0
        || (model.unit_text.is_empty() && (model.mode_text.is_empty() || mode_is_visible))
    {
        return;
    }
    draw_chrome_surface(ctx, rect);
    let view = if state.scene_view_mode == crate::editor::workbench::SceneViewMode::TwoD {
        state.profile.scene.two_d_label
    } else {
        state.profile.scene.three_d_label
    };
    let detail = if model.unit_text.is_empty() {
        format!("{view}  ·  {}", model.mode_text)
    } else if model.mode_text == view {
        format!("{view}  ·  {}", model.unit_text)
    } else {
        format!("{view}  ·  {}  ·  {}", model.mode_text, model.unit_text)
    };
    let foreground = ctx.theme.colors.text_secondary;
    bounded_label(
        ctx,
        rect,
        &detail,
        10.0,
        rect.height / 2.0,
        12.0,
        foreground,
    );
}

pub(super) fn draw_styles(
    ctx: &mut UIRenderContext,
    layout: &ViewportChromeLayout,
    model: &ViewportChromeModel,
    hovered: Option<&str>,
) {
    use style_layout::{FONT_SIZE, ICON_GAP, ICON_SIZE, ITEM_PADDING};
    let rect = layout.styles;
    if model.view_styles.is_empty() || rect.width <= 0.0 {
        return;
    }
    if model.show_axes || rect.y > layout.axis.y {
        draw_chrome_surface(ctx, rect);
    }
    let colors = ctx.theme.colors.clone();
    ctx.push_clip(rect);
    for (index, action) in model.view_styles.iter().enumerate() {
        let item = layout.style_items[index];
        if item.width <= 0.0 || item.height <= 0.0 {
            continue;
        }
        let foreground = if action.active {
            colors.primary
        } else {
            colors.text_secondary
        };
        if action.active {
            draw_panel_block(ctx, item, 4.0, colors.primary_bg);
            draw_panel_outline(ctx, item, 4.0, 1.0, colors.primary_outline);
        } else if hovered == Some(action.command_id.as_str()) {
            draw_panel_block(ctx, item, 4.0, colors.component_hover);
        }
        let labeled = !layout.compact_styles;
        let icon_x = if labeled {
            item.x + ITEM_PADDING
        } else {
            item.x + (item.width - ICON_SIZE) / 2.0
        };
        ctx.push_clip(item);
        let _ = ctx.draw_semantic_icon(
            action.icon,
            Point::new(icon_x, item.y + (item.height - ICON_SIZE) / 2.0),
            ICON_SIZE,
            foreground,
        );
        if labeled {
            bounded_label(
                ctx,
                item,
                &action.label,
                ITEM_PADDING + ICON_SIZE + ICON_GAP,
                item.height / 2.0,
                FONT_SIZE,
                foreground,
            );
        }
        ctx.pop_clip();
    }
    ctx.pop_clip();
}

pub(super) fn draw_selection(
    ctx: &mut UIRenderContext,
    rect: Rect,
    compact: bool,
    model: &ViewportChromeModel,
) {
    if model.selection_text.is_empty() && model.selection_path.is_empty() {
        return;
    }
    draw_chrome_surface(ctx, rect);
    let text = if compact || model.selection_path.is_empty() {
        &model.selection_text
    } else {
        &model.selection_path
    };
    let foreground = ctx.theme.colors.text_secondary;
    bounded_label(ctx, rect, text, 9.0, rect.height / 2.0, 11.0, foreground);
}

pub(super) fn draw_legend(ctx: &mut UIRenderContext, rect: Rect, model: &ViewportChromeModel) {
    if model.legends.is_empty() {
        return;
    }
    draw_chrome_surface(ctx, rect);
    let foreground = ctx.theme.colors.text_secondary;
    let width = rect.width / model.legends.len() as f32;
    for (index, legend) in model.legends.iter().enumerate() {
        let x = rect.x + index as f32 * width + 8.0;
        ctx.draw_line(
            Point::new(x, rect.y + 13.0),
            Point::new(x + 10.0, rect.y + 13.0),
            3.0,
            legend.color,
        );
        let item = Rect::new(rect.x + index as f32 * width, rect.y, width, rect.height);
        bounded_label(ctx, item, &legend.label, 23.0, 13.0, 11.0, foreground);
    }
}

/// 视口覆盖层使用同一主题和边界，避免浅色工作台混入一排独立深色按钮。
pub(super) fn draw_chrome_surface(ctx: &mut UIRenderContext, rect: Rect) {
    let mut background = ctx.theme.colors.bg_elevated;
    background[3] = 0.96;
    draw_panel_block(ctx, rect, 6.0, background);
    let border = ctx.theme.colors.border_secondary_structured;
    draw_panel_outline(ctx, rect, 6.0, 1.0, border);
}

/// 浮层文字按真实字体度量缩略，并沿用原裁剪栈；不能压住隔壁动作或伸出卡片。
fn bounded_label(
    ctx: &mut UIRenderContext,
    rect: Rect,
    text: &str,
    left: f32,
    y: f32,
    size: f32,
    color: [f32; 4],
) {
    let fitted = fit_text(ctx, text, (rect.width - left - 8.0).max(0.0), size);
    ctx.push_clip(rect);
    draw_label(ctx, &fitted, rect.x + left, rect.y + y, size, color);
    ctx.pop_clip();
}

/// 窄视口图标和被省略的长标签沿用原Tooltip组件，不另画没有边界管理的浮层。
pub(super) fn draw_style_tooltip(
    ctx: &mut UIRenderContext,
    layout: &ViewportChromeLayout,
    model: &ViewportChromeModel,
    hovered: Option<&str>,
) {
    use crate::{Component, Tooltip, TooltipPlacement, TooltipTrigger};
    let Some(index) = model
        .view_styles
        .iter()
        .position(|action| hovered == Some(action.command_id.as_str()))
    else {
        return;
    };
    let item = layout.style_items[index];
    let mut tooltip = Tooltip::new("", model.view_styles[index].label.clone())
        .trigger(TooltipTrigger::Hover)
        .show_trigger(false)
        .placement(TooltipPlacement::Bottom)
        .position(item.x + item.width * 0.5, item.bottom() + 4.0);
    tooltip.set_open(true);
    Component::render(&mut tooltip, ctx);
}
