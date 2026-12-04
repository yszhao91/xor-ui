//! Watermark overlay component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;

const DEFAULT_WIDTH: f32 = 480.0;
const DEFAULT_HEIGHT: f32 = 320.0;
const MIN_GAP: f32 = 32.0;

#[derive(Debug, Clone)]
pub struct WatermarkConfig {
    pub content: String,
    pub font_size: f32,
    pub gap_x: f32,
    pub gap_y: f32,
    pub rotate: f32,
}

impl Default for WatermarkConfig {
    fn default() -> Self {
        Self {
            content: String::new(),
            font_size: 16.0,
            gap_x: 100.0,
            gap_y: 100.0,
            rotate: -22.0,
        }
    }
}

impl WatermarkConfig {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Self::default()
        }
    }

    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = font_size.max(8.0);
        self
    }

    pub fn gap(mut self, gap_x: f32, gap_y: f32) -> Self {
        self.gap_x = gap_x.max(MIN_GAP);
        self.gap_y = gap_y.max(MIN_GAP);
        self
    }

    pub fn rotate(mut self, rotate: f32) -> Self {
        self.rotate = rotate;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Watermark {
    pub config: WatermarkConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Watermark {
    fn default() -> Self {
        Self::new(WatermarkConfig::default())
    }
}

impl Watermark {
    pub fn new(config: WatermarkConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, DEFAULT_HEIGHT),
        }
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.config.content = content.into();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn gap(mut self, gap_x: f32, gap_y: f32) -> Self {
        self.config.gap_x = gap_x.max(MIN_GAP);
        self.config.gap_y = gap_y.max(MIN_GAP);
        self
    }

    pub fn rotate(mut self, rotate: f32) -> Self {
        self.config.rotate = rotate;
        self
    }

    pub fn tile_count(&self) -> usize {
        if self.config.content.is_empty() {
            return 0;
        }
        let columns = (self.size.0 / self.config.gap_x.max(MIN_GAP))
            .ceil()
            .max(1.0) as usize
            + 1;
        let rows = (self.size.1 / self.config.gap_y.max(MIN_GAP))
            .ceil()
            .max(1.0) as usize
            + 1;
        columns * rows
    }
}

impl Component for Watermark {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if self.config.content.is_empty() {
            return;
        }

        let theme = current_theme();
        let gap_x = self.config.gap_x.max(MIN_GAP);
        let gap_y = self.config.gap_y.max(MIN_GAP);
        let columns = (self.size.0 / gap_x).ceil().max(1.0) as usize + 1;
        let rows = (self.size.1 / gap_y).ceil().max(1.0) as usize + 1;
        let angle = self.config.rotate.to_radians();
        let dx = angle.cos() * 34.0;
        let dy = angle.sin() * 34.0;
        let text_color = [
            theme.colors.text_quaternary[0],
            theme.colors.text_quaternary[1],
            theme.colors.text_quaternary[2],
            0.32,
        ];
        let line_color = [text_color[0], text_color[1], text_color[2], 0.18];

        for row in 0..rows {
            for column in 0..columns {
                let x = column as f32 * gap_x + if row % 2 == 0 { 0.0 } else { gap_x / 2.0 };
                let y = row as f32 * gap_y;
                if x > self.size.0 + gap_x || y > self.size.1 + gap_y {
                    continue;
                }
                let center = Point::new(x, y);
                ctx.draw_line(
                    Point::new(center.x - dx, center.y - dy),
                    Point::new(center.x + dx, center.y + dy),
                    1.0,
                    line_color,
                );
                ctx.draw_text(
                    &self.config.content,
                    center,
                    TextAlign::Center,
                    TextBaseline::Middle,
                    text_color,
                    self.config.font_size.max(8.0),
                );
            }
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Theme, UIRenderContext};

    #[test]
    fn watermark_renders_repeated_text_and_angle_marks() {
        let mut watermark = Watermark::new(WatermarkConfig::new("XOR UI"))
            .size(260.0, 160.0)
            .gap(80.0, 64.0);
        let mut ctx = UIRenderContext::new_headless(300, 200, Theme::light());

        watermark.render(&mut ctx);

        assert!(watermark.tile_count() >= 9);
        assert!(
            ctx.shape_renderer.vertices.len() > 8,
            "watermark should draw repeated angle guide lines"
        );
    }

    #[test]
    fn empty_watermark_stays_transparent() {
        let mut watermark = Watermark::default();
        let mut ctx = UIRenderContext::new_headless(300, 200, Theme::light());

        watermark.render(&mut ctx);

        assert_eq!(watermark.tile_count(), 0);
        assert!(ctx.shape_renderer.debug_fill_rects().is_empty());
    }

    #[test]
    fn watermark_size_controls_bounds() {
        let watermark = Watermark::new(WatermarkConfig::new("Draft")).size(640.0, 360.0);
        let bounds = watermark.local_bounds();

        assert_eq!(bounds.width, 640.0);
        assert_eq!(bounds.height, 360.0);
    }
}
