use super::*;

impl ScrollView {
    pub fn handle_scroll(&mut self, delta: f32) {
        match self.config.direction {
            ScrollDirection::Vertical => {
                self.scroll_by(0.0, -delta * self.config.scroll_speed);
            }
            ScrollDirection::Horizontal => {
                self.scroll_by(-delta * self.config.scroll_speed, 0.0);
            }
            ScrollDirection::Both => {
                self.scroll_by(0.0, -delta * self.config.scroll_speed);
            }
        }
        self.scrollbar_visible_timer = 2.0;
    }

    pub fn get_content_offset(&self) -> Point {
        Point::new(-self.scroll_offset.x, -self.scroll_offset.y)
    }

    pub fn is_in_viewport(&self, point: Point) -> bool {
        point.x >= 0.0 && point.x <= self.size.0 && point.y >= 0.0 && point.y <= self.size.1
    }

    pub fn get_target_offset(&self) -> Point {
        self.target_scroll_offset
    }

    pub fn get_content_transform(&self) -> Transform2D {
        Transform2D::translate(-self.scroll_offset.x, -self.scroll_offset.y)
    }

    pub fn get_child_visual_rects(&self) -> Vec<Rect> {
        self.children
            .iter()
            .map(|child| {
                let (x, y) = child.transform().local_transform.translation();
                let bounds = child.local_bounds();
                Rect::new(
                    x - self.scroll_offset.x,
                    y - self.scroll_offset.y,
                    bounds.width,
                    bounds.height,
                )
            })
            .collect()
    }
}
