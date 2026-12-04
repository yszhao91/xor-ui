//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Canvas {
    pub(super) fn placeholder_background(&self) -> [f32; 4] {
        self.config
            .style
            .background
            .unwrap_or(match self.config.profile {
                CanvasRenderProfile::Cad => [0.08, 0.10, 0.12, 1.0],
                CanvasRenderProfile::Scene3D | CanvasRenderProfile::Game => [0.12, 0.14, 0.18, 1.0],
                _ => [0.10, 0.10, 0.10, 1.0],
            })
    }

    pub(super) fn draw_grid(&self, ctx: &mut UIRenderContext, bounds: Rect) {
        if !self.config.show_grid || bounds.width <= 8.0 || bounds.height <= 8.0 {
            return;
        }
        let major = match self.config.profile {
            CanvasRenderProfile::Cad => 40.0_f32,
            CanvasRenderProfile::Scene3D | CanvasRenderProfile::Game => 64.0,
            _ => 32.0,
        };
        let minor = (major / 4.0).max(8.0);
        let minor_color = [1.0, 1.0, 1.0, 0.07];
        let major_color = [1.0, 1.0, 1.0, 0.15];
        let mut x = bounds.x;
        let mut index = 0;
        while x <= bounds.right() {
            ctx.draw_line(
                Point::new(x, bounds.y),
                Point::new(x, bounds.bottom()),
                1.0,
                if index % 4 == 0 {
                    major_color
                } else {
                    minor_color
                },
            );
            x += minor;
            index += 1;
        }
        let mut y = bounds.y;
        let mut index = 0;
        while y <= bounds.bottom() {
            ctx.draw_line(
                Point::new(bounds.x, y),
                Point::new(bounds.right(), y),
                1.0,
                if index % 4 == 0 {
                    major_color
                } else {
                    minor_color
                },
            );
            y += minor;
            index += 1;
        }
    }

    pub(super) fn draw_overlay_label(&self, ctx: &mut UIRenderContext, bounds: Rect) {
        if !self.config.show_overlay_label || bounds.height < 30.0 {
            return;
        }
        let (pixel_width, pixel_height) = self.pixel_size();
        let text = format!(
            "{}  {}  {}x{}",
            self.config.id,
            self.config.profile.label(),
            pixel_width,
            pixel_height
        );
        let width = (ctx.measure_text(&text, 11.0) + 18.0).min((bounds.width - 16.0).max(0.0));
        if width <= 0.0 {
            return;
        }
        let rect = Rect::new(bounds.x + 8.0, bounds.y + 8.0, width, 24.0);
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 5.0, [0.0, 0.0, 0.0, 0.48]);
        ctx.draw_text(
            &text,
            Point::new(rect.x + 9.0, rect.y + rect.height * 0.5),
            TextAlign::Left,
            TextBaseline::Middle,
            [1.0, 1.0, 1.0, 0.94],
            11.0,
        );
    }

    pub(super) fn draw_selection_marquee(&self, ctx: &mut UIRenderContext) {
        let Some((start, current)) = self.selection_marquee else {
            return;
        };
        if (current.x - start.x).abs().max((current.y - start.y).abs()) < 3.0 {
            return;
        }
        let rect = Rect::new(
            start.x.min(current.x),
            start.y.min(current.y),
            (current.x - start.x).abs(),
            (current.y - start.y).abs(),
        );
        let crossing = current.x < start.x;
        let color =
            if crossing && self.selection_marquee_mode == CanvasSelectionMarqueeMode::WindowOnly {
                [0.95, 0.42, 0.24, 0.95]
            } else if crossing {
                [0.20, 0.86, 0.52, 0.95]
            } else {
                [0.16, 0.58, 1.0, 0.95]
            };
        ctx.fill_rounded_rect(
            rect,
            rect.width,
            rect.height,
            0.0,
            [color[0], color[1], color[2], 0.12],
        );
        ctx.draw_line(
            Point::new(rect.x, rect.y),
            Point::new(rect.right(), rect.y),
            1.0,
            color,
        );
        ctx.draw_line(
            Point::new(rect.right(), rect.y),
            Point::new(rect.right(), rect.bottom()),
            1.0,
            color,
        );
        ctx.draw_line(
            Point::new(rect.right(), rect.bottom()),
            Point::new(rect.x, rect.bottom()),
            1.0,
            color,
        );
        ctx.draw_line(
            Point::new(rect.x, rect.bottom()),
            Point::new(rect.x, rect.y),
            1.0,
            color,
        );
    }
}
