//! transforms：复用原类型和状态，保留原执行顺序。
use super::*;

impl Canvas2DContext {
    pub fn save(&mut self) {
        self.stack.push(self.state.clone());
    }

    pub fn restore(&mut self) -> bool {
        let Some(state) = self.stack.pop() else {
            return false;
        };
        self.state = state;
        true
    }

    pub fn reset_transform(&mut self) {
        self.state.transform = Transform2D::identity();
    }

    pub fn set_transform(&mut self, transform: Transform2D) {
        self.state.transform = transform;
    }

    pub fn transform(&mut self, transform: Transform2D) {
        self.state.transform = self.state.transform * transform;
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        self.transform(Transform2D::translate(x, y));
    }

    pub fn scale(&mut self, x: f32, y: f32) {
        self.transform(Transform2D::scale(x, y));
    }

    pub fn rotate(&mut self, radians: f32) {
        self.transform(Transform2D::rotate(radians));
    }

    pub fn clip_rect(&mut self, rect: Rect) {
        let transformed = transform_rect_bounds(rect, self.state.transform);
        self.state.clip_rect = Some(match self.state.clip_rect {
            Some(current) => current.intersection(transformed),
            None => transformed,
        });
    }
}
