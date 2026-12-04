//! 调用方拥有滚动；这里只绘制viewport内的缓存块，颜色每帧取当前主题。
use super::model::*;
use crate::core::{Point, Rect, SemanticIcon, UIRenderContext};

impl MarkdownLayout {
    pub fn render(&self, ctx: &mut UIRenderContext, origin: Point, viewport: Rect) {
        self.render_selected(ctx, origin, viewport, None);
    }
    /// 调用方传入瞬时选择，选区与文本遵循同一滚动和裁剪空间。
    pub fn render_selected(
        &self,
        ctx: &mut UIRenderContext,
        origin: Point,
        viewport: Rect,
        selection: Option<super::selection::MarkdownSelection>,
    ) {
        let highlights =
            selection.map_or_else(Vec::new, |selection| self.selection_rects(selection));
        ctx.push_clip(viewport);
        ctx.push_transform(origin.x, origin.y);
        let top = viewport.y - origin.y;
        let bottom = viewport.bottom() - origin.y;
        let colors = ctx.theme.colors.clone();
        let start = self
            .chunks
            .partition_point(|chunk| chunk.y + chunk.height < top);
        for chunk in self.chunks[start..]
            .iter()
            .take_while(|chunk| chunk.y <= bottom)
        {
            for surface in chunk
                .surfaces
                .iter()
                .filter(|surface| surface.bounds.bottom() >= top && surface.bounds.y <= bottom)
            {
                match surface.kind {
                    SurfaceKind::Code => {
                        ctx.fill_rounded_rect(
                            surface.bounds,
                            surface.bounds.width,
                            surface.bounds.height,
                            6.0,
                            colors.bg_layout,
                        );
                        ctx.stroke_rounded_rect(surface.bounds, 6.0, 1.0, colors.border, None);
                    }
                    SurfaceKind::TableHeader => {
                        ctx.fill_rounded_rect(
                            surface.bounds,
                            surface.bounds.width,
                            surface.bounds.height,
                            0.0,
                            colors.component_hover,
                        );
                        ctx.stroke_rounded_rect(surface.bounds, 0.0, 1.0, colors.border, None);
                    }
                    SurfaceKind::TableCell => {
                        ctx.stroke_rounded_rect(surface.bounds, 0.0, 1.0, colors.border, None)
                    }
                    SurfaceKind::Quote => ctx.fill_rounded_rect(
                        surface.bounds,
                        surface.bounds.width,
                        surface.bounds.height,
                        1.0,
                        colors.primary,
                    ),
                    SurfaceKind::Rule => ctx.fill_rounded_rect(
                        surface.bounds,
                        surface.bounds.width,
                        surface.bounds.height,
                        0.0,
                        colors.border,
                    ),
                }
            }
            let first = chunk.runs.partition_point(|run| run.bounds.bottom() < top);
            for run in chunk.runs[first..]
                .iter()
                .take_while(|run| run.bounds.y <= bottom)
            {
                if run.inline_code {
                    ctx.fill_rounded_rect(
                        run.bounds,
                        run.bounds.width,
                        run.bounds.height,
                        3.0,
                        colors.bg_layout,
                    );
                }
                ctx.push_clip(run.bounds);
                for rect in highlights.iter().filter(|rect| {
                    (rect.y - run.bounds.y).abs() < 0.01
                        && rect.right() > run.bounds.x
                        && rect.x < run.bounds.right()
                }) {
                    let mut color = colors.primary;
                    color[3] = 0.22;
                    ctx.fill_rounded_rect(*rect, rect.width, rect.height, 1.0, color);
                }
                ctx.draw_styled_text_overlay(
                    &run.text[run.range.clone()],
                    Point::new(run.bounds.x, run.bounds.y + run.bounds.height * 0.5),
                    colors.text_primary,
                    run.size,
                    run.style,
                );
                ctx.pop_clip();
            }
            for target in chunk
                .copies
                .iter()
                .filter(|target| target.bounds.bottom() >= top && target.bounds.y <= bottom)
            {
                let _ = ctx.draw_semantic_icon(
                    SemanticIcon::Copy,
                    Point::new(target.bounds.x + 4.0, target.bounds.y + 2.0),
                    16.0,
                    colors.text_secondary,
                );
            }
        }
        ctx.pop_transform();
        ctx.pop_clip();
    }
}
