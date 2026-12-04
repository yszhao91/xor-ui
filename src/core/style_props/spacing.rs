//! spacing：复用原类型和状态，保留原执行顺序。
use super::*;

impl StyleProps {
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = Some(EdgeInsets::all(margin));
        self
    }

    pub fn margin_x(mut self, horizontal: f32) -> Self {
        let mut margin = self.margin.unwrap_or_default();
        margin.left = horizontal;
        margin.right = horizontal;
        self.margin = Some(margin);
        self
    }

    pub fn margin_y(mut self, vertical: f32) -> Self {
        let mut margin = self.margin.unwrap_or_default();
        margin.top = vertical;
        margin.bottom = vertical;
        self.margin = Some(margin);
        self
    }

    pub fn margin_vh(mut self, vertical: f32, horizontal: f32) -> Self {
        self.margin = Some(EdgeInsets::vertical_horizontal(vertical, horizontal));
        self
    }

    pub fn margin_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.margin = Some(EdgeInsets::trbl(top, right, bottom, left));
        self
    }

    pub fn margin_top(mut self, top: f32) -> Self {
        let mut margin = self.margin.unwrap_or_default();
        margin.top = top;
        self.margin = Some(margin);
        self
    }

    pub fn margin_right(mut self, right: f32) -> Self {
        let mut margin = self.margin.unwrap_or_default();
        margin.right = right;
        self.margin = Some(margin);
        self
    }

    pub fn margin_bottom(mut self, bottom: f32) -> Self {
        let mut margin = self.margin.unwrap_or_default();
        margin.bottom = bottom;
        self.margin = Some(margin);
        self
    }

    pub fn margin_left(mut self, left: f32) -> Self {
        let mut margin = self.margin.unwrap_or_default();
        margin.left = left;
        self.margin = Some(margin);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(EdgeInsets::all(padding));
        self
    }

    pub fn padding_x(mut self, horizontal: f32) -> Self {
        let mut padding = self.padding.unwrap_or_default();
        padding.left = horizontal;
        padding.right = horizontal;
        self.padding = Some(padding);
        self
    }

    pub fn padding_y(mut self, vertical: f32) -> Self {
        let mut padding = self.padding.unwrap_or_default();
        padding.top = vertical;
        padding.bottom = vertical;
        self.padding = Some(padding);
        self
    }

    pub fn padding_vh(mut self, vertical: f32, horizontal: f32) -> Self {
        self.padding = Some(EdgeInsets::vertical_horizontal(vertical, horizontal));
        self
    }

    pub fn padding_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.padding = Some(EdgeInsets::trbl(top, right, bottom, left));
        self
    }

    pub fn padding_top(mut self, top: f32) -> Self {
        let mut padding = self.padding.unwrap_or_default();
        padding.top = top;
        self.padding = Some(padding);
        self
    }

    pub fn padding_right(mut self, right: f32) -> Self {
        let mut padding = self.padding.unwrap_or_default();
        padding.right = right;
        self.padding = Some(padding);
        self
    }

    pub fn padding_bottom(mut self, bottom: f32) -> Self {
        let mut padding = self.padding.unwrap_or_default();
        padding.bottom = bottom;
        self.padding = Some(padding);
        self
    }

    pub fn padding_left(mut self, left: f32) -> Self {
        let mut padding = self.padding.unwrap_or_default();
        padding.left = left;
        self.padding = Some(padding);
        self
    }
}
