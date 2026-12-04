//! Canvas showcase.
//!
//! Demonstrates Canvas as both a retained 2D surface and an external renderer viewport.

use super::layout_helpers::*;
use xor_ui::core::{Point, Rect, TextAlign, TextBaseline};
use xor_ui::general::{
    Canvas, CanvasConfig, CanvasFillRule, CanvasLineCap, CanvasLineJoin, CanvasPaint,
    CanvasRenderProfile,
};
use xor_ui::layout::FlexBox;

pub struct CanvasShowcase {
    pub container: FlexBox,
}

impl CanvasShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Canvas Viewports",
            "Canvas only describes viewport rectangles and input. Any Rust/WGPU renderer can consume the request and draw the actual scene.",
        );

        let mut primary = create_example_section(
            "External renderer contract",
            "Each canvas emits CanvasRenderRequest: id, logical/world rect, pixel size, profile, clear color, MSAA hint, and normalized pointer coordinates.",
        );
        let mut viewport_row = create_horizontal_example_container();
        viewport_row.add_child(Box::new(Self::viewport_example(
            "Editor Scene",
            "editor.scene",
            CanvasRenderProfile::Scene3D,
            320.0,
            150.0,
            [0.12, 0.14, 0.18, 1.0],
        )));
        viewport_row.add_child(Box::new(Self::viewport_example(
            "CAD / Modeling",
            "cad.model_view",
            CanvasRenderProfile::Cad,
            300.0,
            140.0,
            [0.07, 0.09, 0.11, 1.0],
        )));
        viewport_row.add_child(Box::new(Self::viewport_example(
            "Game Output",
            "game.output",
            CanvasRenderProfile::Game,
            300.0,
            130.0,
            [0.10, 0.12, 0.16, 1.0],
        )));
        viewport_row.layout_children();
        primary.add_child(Box::new(viewport_row));
        primary.layout_children();
        container.add_child(Box::new(primary));

        let mut drawing = create_example_section(
            "Retained Canvas 2D",
            "The same Canvas records paths, transforms, gradients, text, images and hit regions. Commands remain cached until application data changes.",
        );
        drawing.add_child(Box::new(Self::drawing_surface()));
        drawing.layout_children();
        container.add_child(Box::new(drawing));

        let mut notes = create_example_section(
            "Integration boundary",
            "Xor UI owns layout, input, 2D overlays and the shared frame. External renderers consume CanvasRenderRequest for 3D/game/CAD content without creating another Surface.",
        );
        notes.layout_children();
        container.add_child(Box::new(notes));

        container.layout_children();

        Self { container }
    }

    fn viewport_example(
        label: &str,
        id: &str,
        profile: CanvasRenderProfile,
        width: f32,
        height: f32,
        background: [f32; 4],
    ) -> xor_ui::layout::VBox {
        let mut example = create_vertical_example_container();
        example.add_child(create_example_label(label));
        example.add_child(Box::new(Canvas::new(
            CanvasConfig::new(width, height)
                .with_id(id)
                .with_profile(profile)
                .with_background(background)
                .with_msaa(4)
                .with_grid(true)
                .with_overlay_label(true),
        )));
        example.layout_children();
        example
    }

    fn drawing_surface() -> Canvas {
        let mut canvas = Canvas::new(
            CanvasConfig::new(720.0, 260.0)
                .with_id("canvas.2d")
                .with_profile(CanvasRenderProfile::TwoD)
                .with_background([0.035, 0.055, 0.095, 1.0])
                .with_placeholder(true)
                .with_overlay_label(true),
        );
        let context = canvas.context_2d_mut();

        let mut background =
            CanvasPaint::linear_gradient(Point::new(0.0, 0.0), Point::new(720.0, 260.0));
        background.add_color_stop(0.0, [0.04, 0.12, 0.26, 1.0]);
        background.add_color_stop(0.55, [0.08, 0.36, 0.58, 1.0]);
        background.add_color_stop(1.0, [0.22, 0.08, 0.42, 1.0]);
        context.set_fill_style(background);
        context.fill_rect(Rect::new(0.0, 0.0, 720.0, 260.0));

        context.save();
        context.translate(112.0, 132.0);
        context.rotate(-0.18);
        context.set_fill_style(CanvasPaint::solid([0.14, 0.82, 0.72, 0.88]));
        context.begin_path();
        context.arc(
            Point::new(0.0, 0.0),
            72.0,
            0.0,
            std::f32::consts::TAU,
            false,
        );
        context.close_path();
        context.fill(CanvasFillRule::NonZero);
        context.add_hit_region("canvas-orbit", CanvasFillRule::NonZero);
        context.restore();

        context.set_stroke_style(CanvasPaint::solid([0.98, 0.78, 0.30, 1.0]));
        context.set_line_width(6.0);
        context.set_line_cap(CanvasLineCap::Round);
        context.set_line_join(CanvasLineJoin::Round);
        context.begin_path();
        context.move_to(238.0, 174.0);
        context.bezier_curve_to(
            Point::new(330.0, 22.0),
            Point::new(446.0, 242.0),
            Point::new(540.0, 82.0),
        );
        context.stroke();

        context.set_fill_style(CanvasPaint::solid([1.0, 1.0, 1.0, 0.96]));
        context.set_text_style(24.0, TextAlign::Left, TextBaseline::Middle);
        context.fill_text("Paths · gradients · transforms", Point::new(244.0, 116.0));
        context.set_fill_style(CanvasPaint::solid([0.78, 0.88, 1.0, 0.92]));
        context.set_text_style(13.0, TextAlign::Left, TextBaseline::Middle);
        context.fill_text(
            "Persistent display list + hit regions + shared WGPU frame",
            Point::new(244.0, 146.0),
        );
        canvas
    }
}
