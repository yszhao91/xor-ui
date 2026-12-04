//! 原所有者的avatar职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone)]
pub struct SkeletonAvatar {
    pub size: Size,
    pub shape: SkeletonAvatarShape,
    pub active: bool,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
}

impl Default for SkeletonAvatar {
    fn default() -> Self {
        Self::new(Size::Middle, SkeletonAvatarShape::Circle)
    }
}

impl SkeletonAvatar {
    pub fn new(size: Size, shape: SkeletonAvatarShape) -> Self {
        Self {
            size,
            shape,
            active: false,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: SkeletonAvatarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub(super) fn dimension(&self) -> f32 {
        skeleton_avatar_size(self.size)
    }
}

impl Component for SkeletonAvatar {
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
        let size = self.dimension();
        Rect::new(0.0, 0.0, size, size)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let size = self.dimension();
        let radius = match self.shape {
            SkeletonAvatarShape::Circle => size / 2.0,
            SkeletonAvatarShape::Square => 6.0,
        };
        draw_placeholder(ctx, Rect::new(0.0, 0.0, size, size), radius, self.active);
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
pub enum SkeletonAvatarShape {
    Circle,
    Square,
}
