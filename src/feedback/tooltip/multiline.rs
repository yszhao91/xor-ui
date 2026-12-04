//! 原Tooltip显式多行的派生布局；字素适配归text_fit，背景/箭头/字体归原Owner。
use super::*;
use crate::core::text_fit::wrap_text_by;

const SOURCE_BYTES: usize = 16 * 1024;
const PADDING_Y: f32 = 6.;

#[derive(Debug, Clone, Copy)]
pub(super) struct MultilineOptions {
    pub(super) max_width: f32,
    pub(super) max_lines: usize,
}
#[derive(Debug, Clone)]
pub(super) struct MultilineLayout {
    pub(super) lines: Vec<String>,
    pub(super) size: (f32, f32),
    line_height: f32,
    pub(super) single: bool,
}
impl MultilineLayout {
    fn empty() -> Self {
        Self {
            lines: Vec::new(),
            size: (0., 0.),
            line_height: 0.,
            single: false,
        }
    }
}

impl Tooltip {
    pub(super) fn refresh_multiline(&mut self) {
        self.multiline_layout = self.multiline.map(|options| self.layout_multiline(options));
    }

    fn layout_multiline(&self, options: MultilineOptions) -> MultilineLayout {
        let Some(fonts) = self.fonts.as_ref() else {
            return MultilineLayout::empty();
        };
        if !options.max_width.is_finite() || options.max_width <= 0. || options.max_lines == 0 {
            return MultilineLayout::empty();
        }
        let (available_width, available_height) = self.multiline_available();
        let width = options.max_width.min(available_width);
        let content_width = width - TOOLTIP_PADDING_X * 2.;
        let line_height = fonts.shape_text(" ", TOOLTIP_FONT_SIZE).line_height;
        if !line_height.is_finite()
            || line_height <= 0.
            || available_height < line_height + 2. * PADDING_Y
        {
            return MultilineLayout::empty();
        }
        let capacity = ((available_height - 2. * PADDING_Y) / line_height).floor() as usize;
        let wrapped = wrap_text_by(
            &self.config.title,
            content_width,
            options.max_lines.min(64).min(capacity),
            SOURCE_BYTES,
            |line| fonts.shape_text(line, TOOLTIP_FONT_SIZE).width,
        );
        if wrapped.lines.is_empty() {
            return MultilineLayout::empty();
        }
        let text_width = wrapped
            .lines
            .iter()
            .map(|line| fonts.shape_text(line, TOOLTIP_FONT_SIZE).width)
            .fold(0., f32::max);
        let single = wrapped.lines.len() == 1
            && !wrapped.truncated
            && !self.config.title.contains('\n')
            && available_height >= TOOLTIP_HEIGHT;
        let height = if single {
            TOOLTIP_HEIGHT
        } else {
            wrapped.lines.len() as f32 * line_height + PADDING_Y * 2.
        };
        MultilineLayout {
            size: (
                (text_width + TOOLTIP_PADDING_X * 2.).max(44.).min(width),
                height,
            ),
            lines: wrapped.lines,
            line_height,
            single,
        }
    }

    fn multiline_available(&self) -> (f32, f32) {
        let Some(viewport) = self.viewport else {
            return (TOOLTIP_MAX_WIDTH, f32::INFINITY);
        };
        let margin = 12.0_f32.min(viewport.width / 4.).min(viewport.height / 4.);
        let width = (viewport.width - margin * 2.).max(0.);
        let height = (viewport.height - margin * 2.).max(0.);
        let t = self.transform.world_transform;
        if ![t.m11, t.m12, t.m21, t.m22, t.m13, t.m23]
            .iter()
            .all(|v| v.is_finite())
            || t.inverse().is_none()
        {
            return (0., 0.);
        }
        if t.m12 == 0. && t.m21 == 0. {
            return (
                width / t.m11.abs().max(f32::EPSILON),
                height / t.m22.abs().max(f32::EPSILON),
            );
        }
        // 非轴对齐时用可用矩形内接的保守局部方框，不能独立估宽高漏掉交叉项。
        let side = (width / (t.m11.abs() + t.m12.abs()).max(f32::EPSILON))
            .min(height / (t.m21.abs() + t.m22.abs()).max(f32::EPSILON));
        (side, side)
    }

    pub(super) fn render_multiline_title(&self, ctx: &mut UIRenderContext, popup: Rect) {
        let Some(layout) = self.multiline_layout.as_ref() else {
            return;
        };
        let content = Rect::new(
            popup.x + TOOLTIP_PADDING_X,
            popup.y + PADDING_Y,
            (popup.width - TOOLTIP_PADDING_X * 2.).max(0.),
            (popup.height - PADDING_Y * 2.).max(0.),
        );
        ctx.push_clip(popup);
        for (row, line) in layout.lines.iter().enumerate() {
            ctx.draw_text_overlay(
                line,
                Point::new(
                    content.x,
                    content.y + (row as f32 + 0.5) * layout.line_height,
                ),
                TextAlign::Left,
                TextBaseline::Middle,
                ctx.theme.colors.text_primary,
                TOOLTIP_FONT_SIZE,
            );
        }
        ctx.pop_clip();
    }
}
