//! 共用文字整形、基线与图集顶点收集；裁剪与层排序沿用原渲染上下文。

use super::*;
#[path = "text/baseline.rs"]
mod baseline;

impl UIRenderContext {
    /// 普通层文字保持原遮挡策略，样式、基线、裁剪和字形图集共用原管线。
    pub fn draw_text_paint(&mut self, text: &str, pos: Point, paint: TextPaint) {
        self.draw_text_inner(text, pos, paint, true);
    }
    /// 富文本弹层只绕过遮挡判断，仍严格遵守原裁剪栈。
    pub fn draw_text_paint_overlay(&mut self, text: &str, pos: Point, paint: TextPaint) {
        self.draw_text_inner(text, pos, paint, false);
    }
    /// 按原整形和基线绘制普通文字，逐字形遵守世界裁剪范围。
    pub fn draw_text(
        &mut self,
        text: &str,
        pos: Point,
        align: crate::core::theme::TextAlign,
        baseline: crate::core::theme::TextBaseline,
        color: [f32; 4],
        font_size: f32,
    ) {
        self.draw_text_inner(
            text,
            pos,
            TextPaint {
                align,
                baseline,
                color,
                font_size,
                style: Default::default(),
            },
            true,
        );
    }

    /// 弹层文字跳过普通遮挡判断，仍遵守调用者显式建立的裁剪范围。
    pub fn draw_text_overlay(
        &mut self,
        text: &str,
        pos: Point,
        align: crate::core::theme::TextAlign,
        baseline: crate::core::theme::TextBaseline,
        color: [f32; 4],
        font_size: f32,
    ) {
        self.draw_text_inner(
            text,
            pos,
            TextPaint {
                align,
                baseline,
                color,
                font_size,
                style: Default::default(),
            },
            false,
        );
    }

    /// 富文本沿原字形图集、DPI和裁剪管线，字重和等宽使用真实字体整形。
    pub fn draw_styled_text_overlay(
        &mut self,
        text: &str,
        pos: Point,
        color: [f32; 4],
        font_size: f32,
        style: crate::core::font::FontTextStyle,
    ) {
        self.draw_text_inner(
            text,
            pos,
            TextPaint {
                align: crate::core::theme::TextAlign::Left,
                baseline: crate::core::theme::TextBaseline::Middle,
                color,
                font_size,
                style,
            },
            false,
        );
    }

    fn draw_text_inner(
        &mut self,
        text: &str,
        pos: Point,
        paint: TextPaint,
        respect_occlusion: bool,
    ) {
        self.draw_text_with_anchor(text, pos, paint, respect_occlusion, false);
    }

    fn draw_text_with_anchor(
        &mut self,
        text: &str,
        pos: Point,
        paint: TextPaint,
        respect_occlusion: bool,
        alphabetic: bool,
    ) {
        let TextPaint {
            align,
            baseline,
            color,
            font_size,
            style,
        } = paint;
        let Some(shaped) =
            self.text_renderer.font_system.as_ref().map(|fonts| {
                fonts.shape_styled_at_scale(text, font_size, self.scale_factor, style)
            })
        else {
            return;
        };
        for glyph in &shaped.glyphs {
            self.text_renderer.ensure_glyph_cached(glyph);
        }

        // 与裁剪栈使用同一累积位移，将锚点转成世界逻辑像素。
        let (offset_x, offset_y) = self.get_current_transform();
        let transformed_pos = Point {
            x: pos.x + offset_x,
            y: pos.y + offset_y,
        };

        let total_width = shaped.width;

        // 根据对齐方式调整起始x
        let start_x = match align {
            crate::core::theme::TextAlign::Left => transformed_pos.x,
            crate::core::theme::TextAlign::Center => transformed_pos.x - total_width / 2.0,
            crate::core::theme::TextAlign::Right => transformed_pos.x - total_width,
        };

        let text_height = shaped.height;
        // 基线必须依据最终栅格化字形的可见边界，而不是字体行高。
        // 行高包含字体预留的上下空间，用它居中会让中文和英文都产生视觉偏移。
        let ink_vertical_bounds: Option<(f32, f32)> = shaped
            .glyphs
            .iter()
            .filter_map(|shaped_glyph| {
                let glyph = self.text_renderer.glyph(shaped_glyph, text)?;
                if glyph.width <= 0.0 || glyph.height <= 0.0 {
                    return None;
                }

                let raster_scale = shaped_glyph.raster_scale.max(0.1);
                let top = (shaped_glyph.physical_y as f32 + glyph.offset_y) / raster_scale;
                let bottom = top + glyph.height / raster_scale;
                Some((top, bottom))
            })
            .fold(None, |bounds, (top, bottom)| {
                Some(match bounds {
                    Some((current_top, current_bottom)) => {
                        (current_top.min(top), current_bottom.max(bottom))
                    }
                    None => (top, bottom),
                })
            });
        let (ink_top, ink_bottom) = ink_vertical_bounds.unwrap_or((0.0, text_height));
        let text_y = if alphabetic {
            // CosmicText 的 physical_y 使用物理整数行基线；锚点也需消除同一整数位移，
            // 否则 Consolas 等分数行基线在逐单元吸附时会出现一像素的上下偏移。
            let baseline = shaped.glyphs.first().map_or(font_size, |glyph| {
                let scale = glyph.raster_scale.max(0.1);
                (glyph.y * scale).floor() / scale
            });
            transformed_pos.y - baseline
        } else {
            match baseline {
                crate::core::theme::TextBaseline::Top => transformed_pos.y - ink_top,
                crate::core::theme::TextBaseline::Middle => {
                    transformed_pos.y - (ink_top + ink_bottom) / 2.0
                }
                crate::core::theme::TextBaseline::Bottom => transformed_pos.y - ink_bottom,
            }
        };
        let text_bounds = Rect::new(
            start_x,
            text_y + ink_top,
            total_width,
            (ink_bottom - ink_top).max(0.0),
        );
        if respect_occlusion && self.is_text_occluded(text_bounds) {
            return;
        }

        let snapped_start_x = snap_to_physical_pixel(start_x, self.scale_factor);
        let snapped_text_y = snap_to_physical_pixel(text_y, self.scale_factor);
        for shaped_glyph in &shaped.glyphs {
            if let Some(glyph) = self.text_renderer.glyph(shaped_glyph, text) {
                let raster_scale = shaped_glyph.raster_scale.max(0.1);
                let glyph_x = snapped_start_x
                    + (shaped_glyph.physical_x as f32 + glyph.offset_x) / raster_scale;
                let glyph_y = snapped_text_y
                    + (shaped_glyph.physical_y as f32 + glyph.offset_y) / raster_scale;
                let glyph_width = glyph.width / raster_scale;
                let glyph_height = glyph.height / raster_scale;
                let vertex_color = if glyph.is_color {
                    [1.0, 1.0, 1.0, color[3]]
                } else {
                    color
                };
                let content = f32::from(glyph.is_color);

                // 裁剪已吸附物理像素的世界坐标，同时截取图集 UV，不能拉伸剩余字形。
                let Some((bounds, [u, v, uw, vh])) = clip_glyph(
                    Rect::new(glyph_x, glyph_y, glyph_width, glyph_height),
                    glyph.uv,
                    self.current_clip(),
                ) else {
                    continue;
                };
                let (glyph_x, glyph_y) = (bounds.x, bounds.y);
                let (glyph_width, glyph_height) = (bounds.width, bounds.height);
                let base = self.text_renderer.data.vertices.len() as u32;

                self.text_renderer.data.vertices.extend_from_slice(&[
                    TextVertex {
                        position: [glyph_x, glyph_y],
                        uv: [u, v],
                        color: vertex_color,
                        content,
                    },
                    TextVertex {
                        position: [glyph_x + glyph_width, glyph_y],
                        uv: [u + uw, v],
                        color: vertex_color,
                        content,
                    },
                    TextVertex {
                        position: [glyph_x + glyph_width, glyph_y + glyph_height],
                        uv: [u + uw, v + vh],
                        color: vertex_color,
                        content,
                    },
                    TextVertex {
                        position: [glyph_x, glyph_y + glyph_height],
                        uv: [u, v + vh],
                        color: vertex_color,
                        content,
                    },
                ]);

                self.text_renderer.data.indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base,
                    base + 2,
                    base + 3,
                ]);
            }
        }
    }
}

/// 在原文字顶点入口裁剪；弹层仅跳过遮挡判断，仍遵守显式裁剪栈。
fn clip_glyph(bounds: Rect, uv: [f32; 4], clip: Option<Rect>) -> Option<(Rect, [f32; 4])> {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return None;
    }
    let Some(clip) = clip else {
        return Some((bounds, uv));
    };
    let left = bounds.x.max(clip.x);
    let top = bounds.y.max(clip.y);
    let right = (bounds.x + bounds.width).min(clip.x + clip.width);
    let bottom = (bounds.y + bounds.height).min(clip.y + clip.height);
    if right <= left || bottom <= top {
        return None;
    }
    let [u, v, uw, vh] = uv;
    Some((
        Rect::new(left, top, right - left, bottom - top),
        [
            u + uw * (left - bounds.x) / bounds.width,
            v + vh * (top - bounds.y) / bounds.height,
            uw * (right - left) / bounds.width,
            vh * (bottom - top) / bounds.height,
        ],
    ))
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
