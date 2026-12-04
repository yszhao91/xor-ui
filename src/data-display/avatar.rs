//! Avatar data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::icon::IconData;
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct AvatarConfig {
    pub size: AvatarSize,
    pub shape: AvatarShape,
    pub src: Option<String>,
    pub alt: String,
}

impl Default for AvatarConfig {
    fn default() -> Self {
        Self {
            size: AvatarSize::Default,
            shape: AvatarShape::Circle,
            src: None,
            alt: String::new(),
        }
    }
}

impl AvatarConfig {
    pub fn new(alt: impl Into<String>) -> Self {
        Self {
            alt: alt.into(),
            ..Self::default()
        }
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn src(mut self, src: impl Into<String>) -> Self {
        self.src = Some(src.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AvatarSize {
    Small,
    Default,
    Large,
    Custom(u32),
}

impl AvatarSize {
    pub fn pixels(self) -> f32 {
        match self {
            AvatarSize::Small => 24.0,
            AvatarSize::Default => 32.0,
            AvatarSize::Large => 40.0,
            AvatarSize::Custom(size) => size.max(1) as f32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AvatarShape {
    Circle,
    Square,
}

#[derive(Debug, Clone)]
pub struct Avatar {
    pub config: AvatarConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new(AvatarConfig::default())
    }
}

impl Avatar {
    pub fn new(config: AvatarConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
        }
    }

    pub fn text(alt: impl Into<String>) -> Self {
        Self::new(AvatarConfig::new(alt))
    }

    pub fn image(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self::new(AvatarConfig::new(alt).src(src))
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.config.size = size;
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.config.shape = shape;
        self
    }

    pub fn src(mut self, src: impl Into<String>) -> Self {
        self.config.src = Some(src.into());
        self
    }

    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.config.alt = alt.into();
        self
    }

    pub fn dimension(&self) -> f32 {
        self.config.size.pixels()
    }

    pub fn initials(&self) -> String {
        let trimmed = self.config.alt.trim();
        if trimmed.is_empty() {
            return "?".to_string();
        }

        let mut initials = String::new();
        for part in trimmed.split_whitespace().take(2) {
            if let Some(ch) = part.chars().next() {
                initials.push(ch);
            }
        }

        if initials.is_empty() {
            initials = trimmed.chars().take(2).collect();
        }
        initials.to_uppercase()
    }

    fn radius(&self) -> f32 {
        match self.config.shape {
            AvatarShape::Circle => self.dimension() / 2.0,
            AvatarShape::Square => (self.dimension() * 0.18).clamp(4.0, 8.0),
        }
    }

    fn background_color(&self) -> [f32; 4] {
        let theme = current_theme();
        let palette = [
            theme.colors.primary,
            theme.colors.success,
            theme.colors.warning,
            theme.colors.info,
            theme.colors.purple,
            theme.colors.cyan,
        ];
        let hash = self
            .config
            .alt
            .bytes()
            .fold(0usize, |acc, byte| acc.wrapping_add(byte as usize));
        palette[hash % palette.len()]
    }
}

impl Component for Avatar {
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
        let theme = current_theme();
        let size = self.dimension();
        let bounds = self.local_bounds();
        let radius = self.radius();

        ctx.fill_rounded_rect(bounds, size, size, radius, self.background_color());

        if let Some(src) = &self.config.src
            && let Ok(icon) = IconData::from_image_path(src, Some(size.round() as u32))
        {
            ctx.draw_icon(&icon, Point::new(0.0, 0.0), size, [1.0, 1.0, 1.0, 1.0]);
            return;
        }

        ctx.draw_text(
            &self.initials(),
            Point::new(size / 2.0, size / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            theme.colors.text_on_primary,
            (size * 0.42).clamp(11.0, 18.0),
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

#[derive(Debug, Clone)]
pub struct AvatarGroup {
    pub max_count: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Theme, UIRenderContext};

    #[test]
    fn avatar_renders_visible_surface_and_initials() {
        let mut avatar = Avatar::text("Scene Owner");
        let mut ctx = UIRenderContext::new_headless(80, 80, Theme::light());

        avatar.render(&mut ctx);

        let fills = ctx.shape_renderer.debug_fill_rects();
        assert!(!fills.is_empty(), "avatar should render a background");
        assert_eq!(fills[0].rect.width, 32.0);
        assert_eq!(avatar.initials(), "SO");
    }

    #[test]
    fn avatar_custom_size_controls_bounds() {
        let avatar = Avatar::text("玩家").size(AvatarSize::Custom(48));
        let bounds = avatar.local_bounds();

        assert_eq!(bounds.width, 48.0);
        assert_eq!(bounds.height, 48.0);
        assert_eq!(avatar.initials(), "玩");
    }

    #[test]
    fn avatar_square_shape_keeps_stable_radius_surface() {
        let mut avatar = Avatar::text("Editor").shape(AvatarShape::Square);
        let mut ctx = UIRenderContext::new_headless(80, 80, Theme::light());

        avatar.render(&mut ctx);

        assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
        assert_eq!(avatar.config.shape, AvatarShape::Square);
    }
}
