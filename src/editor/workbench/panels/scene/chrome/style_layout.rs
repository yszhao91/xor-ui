//! 模式分段按原共享字体的实际宽度收拢；绘制与事件命中复用同一无状态几何。
use super::*;
use crate::core::font::FontSystem;

pub(super) const ICON_SIZE: f32 = 14.0;
pub(super) const ICON_GAP: f32 = 6.0;
pub(super) const ITEM_PADDING: f32 = 8.0;
pub(super) const FONT_SIZE: f32 = 12.0;
const HEIGHT: f32 = 28.0;
const PADDING: f32 = 2.0;
const GAP: f32 = 2.0;

pub(super) fn style_layout(viewport: Rect, model: &ViewportChromeModel) -> (Rect, Vec<Rect>, bool) {
    let count = model.view_styles.len();
    let axis_width = if model.show_axes {
        AXIS_NARROW + GAP + EDGE
    } else {
        0.0
    };
    let available = (viewport.width - EDGE * 2.0 - axis_width)
        .max(0.0)
        .min(viewport.width * 0.70);
    let fonts = FontSystem::shared().ok();
    let widths: Vec<_> = model
        .view_styles
        .iter()
        .map(|action| {
            let label = fonts.as_ref().map_or(0.0, |fonts| {
                fonts.shape_text(&action.label, FONT_SIZE).width
            });
            (ITEM_PADDING * 2.0 + ICON_SIZE + ICON_GAP + label).clamp(32.0, 160.0)
        })
        .collect();
    let spaces = PADDING * 2.0 + GAP * count.saturating_sub(1) as f32;
    let compact = fonts.is_none() || widths.iter().sum::<f32>() + spaces > available;
    let widths: Vec<_> = if compact {
        let width = 32.0_f32.min(((available - spaces) / count.max(1) as f32).max(0.0));
        vec![width; count]
    } else {
        widths
    };
    let width = if count == 0 {
        0.0
    } else {
        widths.iter().sum::<f32>() + spaces
    };
    let rect = Rect::new(
        viewport.right() - EDGE - width,
        viewport.y + EDGE,
        width,
        HEIGHT,
    );
    let mut x = rect.x + PADDING;
    let items = widths
        .into_iter()
        .map(|width| {
            let item = Rect::new(x, rect.y + PADDING, width, HEIGHT - PADDING * 2.0);
            x += width + GAP;
            item
        })
        .collect();
    (rect, items, compact)
}
