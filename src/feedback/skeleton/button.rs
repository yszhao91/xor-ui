//! 原所有者的button职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone)]
pub struct SkeletonButton {
    pub size: Size,
    pub shape: SkeletonButtonShape,
    pub active: bool,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: Option<f32>,
}

impl Default for SkeletonButton {
    fn default() -> Self {
        Self::new(Size::Middle, SkeletonButtonShape::Default)
    }
}

impl SkeletonButton {
    pub fn new(size: Size, shape: SkeletonButtonShape) -> Self {
        Self {
            size,
            shape,
            active: false,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: None,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: SkeletonButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub(super) fn dimensions(&self) -> (f32, f32) {
        let height = self.size.get_button_height();
        let natural_width = match self.shape {
            SkeletonButtonShape::Circle => height,
            SkeletonButtonShape::Default | SkeletonButtonShape::Round => height * 2.4,
        };
        (self.width.unwrap_or(natural_width), height)
    }
}

impl Component for SkeletonButton {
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
        let (width, height) = self.dimensions();
        Rect::new(0.0, 0.0, width, height)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let (width, height) = self.dimensions();
        let radius = match self.shape {
            SkeletonButtonShape::Default => 6.0,
            SkeletonButtonShape::Circle | SkeletonButtonShape::Round => height / 2.0,
        };
        draw_placeholder(ctx, Rect::new(0.0, 0.0, width, height), radius, self.active);
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkeletonButtonShape {
    Default,
    Circle,
    Round,
}
