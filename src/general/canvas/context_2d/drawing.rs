//! drawing：复用原类型和状态，保留原执行顺序。
use super::*;

impl Canvas2DContext {
    pub fn begin_path(&mut self) {
        self.current_path.clear();
    }

    pub fn move_to(&mut self, x: f32, y: f32) {
        self.current_path.move_to(x, y);
    }

    pub fn line_to(&mut self, x: f32, y: f32) {
        self.current_path.line_to(x, y);
    }

    pub fn close_path(&mut self) {
        self.current_path.close_path();
    }

    pub fn rect(&mut self, rect: Rect) {
        self.current_path.rect(rect);
    }

    pub fn quadratic_curve_to(&mut self, control: Point, end: Point) {
        self.current_path.quadratic_curve_to(control, end);
    }

    pub fn bezier_curve_to(&mut self, control1: Point, control2: Point, end: Point) {
        self.current_path.bezier_curve_to(control1, control2, end);
    }

    pub fn arc(
        &mut self,
        center: Point,
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    ) {
        self.current_path
            .arc(center, radius, start_angle, end_angle, counter_clockwise);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(
        &mut self,
        center: Point,
        radius_x: f32,
        radius_y: f32,
        rotation: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    ) {
        self.current_path.ellipse(
            center,
            radius_x,
            radius_y,
            rotation,
            start_angle,
            end_angle,
            counter_clockwise,
        );
    }

    pub fn fill(&mut self, rule: CanvasFillRule) -> bool {
        self.record(CanvasCommand::FillPath {
            path: self.current_path.clone(),
            state: self.state.clone(),
            rule,
        })
    }

    pub fn stroke(&mut self) -> bool {
        self.record(CanvasCommand::StrokePath {
            path: self.current_path.clone(),
            state: self.state.clone(),
        })
    }

    pub fn fill_rect(&mut self, rect: Rect) -> bool {
        let mut path = CanvasPath::new();
        path.rect(rect);
        self.record(CanvasCommand::FillPath {
            path,
            state: self.state.clone(),
            rule: CanvasFillRule::NonZero,
        })
    }

    pub fn stroke_rect(&mut self, rect: Rect) -> bool {
        let mut path = CanvasPath::new();
        path.rect(rect);
        self.record(CanvasCommand::StrokePath {
            path,
            state: self.state.clone(),
        })
    }

    pub fn fill_text(&mut self, text: impl Into<String>, position: Point) -> bool {
        self.record(CanvasCommand::FillText {
            text: text.into(),
            position,
            state: self.state.clone(),
        })
    }

    pub fn draw_image(&mut self, handle: ImageHandle, rect: Rect, tint: [f32; 4]) -> bool {
        self.record(CanvasCommand::DrawImage {
            handle,
            rect,
            tint,
            state: self.state.clone(),
        })
    }
}
