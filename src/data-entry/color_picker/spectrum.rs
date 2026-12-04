//! 颜色平面、色相与透明度使用共用 GPU 网格和相同命中几何。
use super::*;
impl ColorPicker {
    pub(super) fn update_spectrum(
        &mut self,
        target: ColorPickerTarget,
        point: Point,
        ctx: &mut EventCtx,
    ) {
        let r = self.spectrum_rect(target);
        let x = ((point.x - r.x) / r.width).clamp(0.0, 1.0);
        let [_, mut s, mut v] = color_math::hsv(self.config.color);
        let mut h = self.hue;
        let mut a = self.config.color[3];
        match target {
            ColorPickerTarget::SaturationValue => {
                s = x;
                v = (1.0 - (point.y - r.y) / r.height).clamp(0.0, 1.0);
            }
            ColorPickerTarget::Hue => {
                h = x.min(0.99999);
                self.hue = h;
            }
            ColorPickerTarget::Alpha => a = x,
            _ => return,
        }
        self.set_color(color_math::rgb(h, s, v, a));
        ctx.request_redraw();
    }
    pub(super) fn render_spectrum(&self, ctx: &mut UIRenderContext) {
        let [_, s, v] = color_math::hsv(self.config.color);
        let h = self.hue;
        for target in [
            ColorPickerTarget::SaturationValue,
            ColorPickerTarget::Hue,
            ColorPickerTarget::Alpha,
        ] {
            if target == ColorPickerTarget::Alpha && !self.config.show_alpha {
                continue;
            }
            let r = self.spectrum_rect(target);
            let rows = if target == ColorPickerTarget::SaturationValue {
                16
            } else {
                1
            };
            let cols = if target == ColorPickerTarget::Hue {
                6
            } else {
                16
            };
            if target == ColorPickerTarget::Alpha {
                self.draw_checkerboard(ctx, r, 5.0);
            }
            let mut vertices = Vec::new();
            let mut indices = Vec::new();
            for y in 0..=rows {
                for x in 0..=cols {
                    let fx = x as f32 / cols as f32;
                    let fy = y as f32 / rows as f32;
                    let c = match target {
                        ColorPickerTarget::SaturationValue => color_math::rgb(h, fx, 1.0 - fy, 1.0),
                        ColorPickerTarget::Hue => color_math::rgb(fx, 1.0, 1.0, 1.0),
                        _ => {
                            let mut c = self.config.color;
                            c[3] = fx;
                            c
                        }
                    };
                    vertices.push((Point::new(r.x + fx * r.width, r.y + fy * r.height), c));
                }
            }
            for y in 0..rows {
                for x in 0..cols {
                    let i = (y * (cols + 1) + x) as u32;
                    let next = i + (cols + 1) as u32;
                    indices.extend_from_slice(&[i, i + 1, next, i + 1, next + 1, next]);
                }
            }
            ctx.fill_colored_mesh(&vertices, &indices);
            ctx.stroke_rounded_rect(r, 2.0, 1.0, ctx.theme.colors.border_secondary, None);
            let marker = match target {
                ColorPickerTarget::SaturationValue => {
                    Point::new(r.x + s * r.width, r.y + (1.0 - v) * r.height)
                }
                ColorPickerTarget::Hue => Point::new(r.x + h * r.width, r.y + r.height / 2.0),
                _ => Point::new(r.x + self.config.color[3] * r.width, r.y + r.height / 2.0),
            };
            ctx.stroke_rounded_rect(
                Rect::new(marker.x - 4.0, marker.y - 4.0, 8.0, 8.0),
                4.0,
                2.0,
                [1.0; 4],
                None,
            );
        }
    }
}
