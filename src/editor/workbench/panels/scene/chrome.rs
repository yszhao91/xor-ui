//! 视口 Chrome 的紧凑布局、绘制与命中测试。

use xor_ui::core::{Point, Rect, UIRenderContext};

use super::super::{draw_label, draw_panel_block, draw_panel_outline};
use crate::editor::workbench::host::ViewportChromeModel;
use crate::editor::workbench::state::EditorWorkbenchState;

mod presentation;
mod style_layout;
use presentation::{draw_info, draw_legend, draw_selection, draw_styles};

const EDGE: f32 = 10.0;
const GAP: f32 = 6.0;
const AXIS_WIDE: f32 = 56.0;
const AXIS_NARROW: f32 = 52.0;
const INFO_HEIGHT: f32 = 32.0;
const FOOTER_HEIGHT: f32 = 26.0;

#[derive(Debug, Clone)]
pub(super) struct ViewportChromeLayout {
    pub axis: Rect,
    pub info: Rect,
    pub styles: Rect,
    pub style_items: Vec<Rect>,
    pub compact_styles: bool,
    pub selection: Rect,
    pub legend: Rect,
    pub compact: bool,
}

pub(super) fn layout(viewport: Rect, model: &ViewportChromeModel) -> ViewportChromeLayout {
    let compact = viewport.width < 620.0;
    let axis_size = if compact { AXIS_NARROW } else { AXIS_WIDE };
    let axis = Rect::new(viewport.x + EDGE, viewport.y + EDGE, axis_size, axis_size);
    let (styles, style_items, compact_styles) = style_layout::style_layout(viewport, model);
    let info = if compact {
        Rect::new(
            viewport.x + EDGE,
            axis.bottom() + GAP,
            (viewport.width - EDGE * 2.0).clamp(0.0, 190.0),
            INFO_HEIGHT,
        )
    } else {
        let x = axis.right() + GAP;
        Rect::new(
            x,
            viewport.y + EDGE,
            (styles.x - GAP - x).clamp(0.0, 190.0),
            INFO_HEIGHT,
        )
    };
    let footer_width = (viewport.width * 0.44).clamp(84.0, 360.0);
    let selection = Rect::new(
        viewport.x + EDGE,
        viewport.bottom() - EDGE - FOOTER_HEIGHT,
        footer_width.min((viewport.width - EDGE * 2.0).max(0.0)),
        FOOTER_HEIGHT,
    );
    let legend_width = (viewport.width * 0.30).clamp(92.0, 220.0);
    let legend = Rect::new(
        (viewport.right() - EDGE - legend_width).max(selection.right() + GAP),
        viewport.bottom() - EDGE - FOOTER_HEIGHT,
        legend_width.min((viewport.width - EDGE * 2.0).max(0.0)),
        FOOTER_HEIGHT,
    );
    ViewportChromeLayout {
        axis,
        info,
        styles,
        style_items,
        compact_styles,
        selection,
        legend,
        compact,
    }
}

/// 游戏工作台已为 2D / 3D 预留视口栏，显示模式使用同一行左侧空间。
/// 宽度不足时采用原浮层，避免覆盖右侧开关。命中与绘制共用相同变换。
fn arranged(viewport: Rect, state: &EditorWorkbenchState) -> ViewportChromeLayout {
    let model = &state.viewport_chrome;
    let mut chrome = layout(viewport, model);
    if state.profile.persistent_toolbar()
        && !model.show_axes
        && super::scene_view_controls_visible(state)
        && chrome.styles.width + super::SCENE_CONTROLS_WIDTH + 8. <= viewport.width
    {
        let dx = viewport.x + 2. - chrome.styles.x;
        let dy = viewport.y - super::SCENE_CHROME_HEIGHT - chrome.styles.y;
        for r in std::iter::once(&mut chrome.styles).chain(&mut chrome.style_items) {
            r.x += dx;
            r.y += dy;
        }
    }
    chrome
}

pub(super) fn render(ctx: &mut UIRenderContext, viewport: Rect, state: &EditorWorkbenchState) {
    let model = &state.viewport_chrome;
    if !model.visible || viewport.width < 180.0 || viewport.height < 150.0 {
        return;
    }
    let mut chrome = arranged(viewport, state);
    if model.show_axes {
        draw_axis(ctx, chrome.axis, model);
    } else {
        chrome.info.y = viewport.y + 42.0;
    }
    draw_info(ctx, chrome.info, state, model);
    draw_styles(
        ctx,
        &chrome,
        model,
        state.hovered_viewport_command.as_deref(),
    );
    draw_selection(ctx, chrome.selection, chrome.compact, model);
    if chrome.legend.x < viewport.right() - EDGE {
        draw_legend(ctx, chrome.legend, model);
    }
    presentation::draw_style_tooltip(
        ctx,
        &chrome,
        model,
        state.hovered_viewport_command.as_deref(),
    );
}

pub(super) fn action_at(
    viewport: Rect,
    state: &EditorWorkbenchState,
    point: Point,
) -> Option<String> {
    let model = &state.viewport_chrome;
    if !model.visible || viewport.width < 180.0 || viewport.height < 150.0 {
        return None;
    }
    hit(&arranged(viewport, state), model, point)
}

#[cfg(test)]
pub(super) fn command_at(
    viewport: Rect,
    model: &ViewportChromeModel,
    point: Point,
) -> Option<String> {
    if !model.visible || viewport.width < 180.0 || viewport.height < 150.0 {
        return None;
    }
    hit(&layout(viewport, model), model, point)
}
fn hit(chrome: &ViewportChromeLayout, model: &ViewportChromeModel, point: Point) -> Option<String> {
    if !chrome.styles.contains(point) || model.view_styles.is_empty() {
        return None;
    }
    model
        .view_styles
        .iter()
        .enumerate()
        .find(|(index, _)| chrome.style_items[*index].contains(point))
        .map(|(_, item)| item.command_id.clone())
}

fn draw_axis(ctx: &mut UIRenderContext, rect: Rect, model: &ViewportChromeModel) {
    presentation::draw_chrome_surface(ctx, rect);
    let origin = Point::new(rect.x + rect.width * 0.46, rect.y + rect.height * 0.58);
    let radius = rect.width * 0.39;
    for axis in &model.axes {
        let [x, y] = axis.screen_direction;
        let projected_length = (x * x + y * y).sqrt();
        if projected_length <= 0.08 {
            draw_depth_axis(ctx, origin, axis);
            continue;
        }
        let end = Point::new(origin.x + x * radius, origin.y + y * radius);
        ctx.draw_line(origin, end, 2.0, axis.color);
        draw_label(ctx, &axis.label, end.x, end.y, 10.0, axis.color);
    }
}

fn draw_depth_axis(
    ctx: &mut UIRenderContext,
    origin: Point,
    axis: &crate::editor::workbench::host::ViewportChromeAxis,
) {
    let radius = 4.0;
    let points = [
        Point::new(origin.x, origin.y - radius),
        Point::new(origin.x + radius, origin.y),
        Point::new(origin.x, origin.y + radius),
        Point::new(origin.x - radius, origin.y),
    ];
    for index in 0..points.len() {
        ctx.draw_line(
            points[index],
            points[(index + 1) % points.len()],
            1.5,
            axis.color,
        );
    }
    if axis.view_depth >= 0.0 {
        ctx.draw_line(
            Point::new(origin.x - 1.0, origin.y),
            Point::new(origin.x + 1.0, origin.y),
            3.0,
            axis.color,
        );
    } else {
        ctx.draw_line(points[0], points[2], 1.5, axis.color);
        ctx.draw_line(points[1], points[3], 1.5, axis.color);
    }
    draw_label(
        ctx,
        &axis.label,
        origin.x + radius + 2.0,
        origin.y - radius,
        10.0,
        axis.color,
    );
}

#[cfg(test)]
mod tests;
