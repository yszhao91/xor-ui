//! Empty state feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct EmptyConfig {
    pub description: String,
    pub image: EmptyImage,
}

impl Default for EmptyConfig {
    fn default() -> Self {
        Self {
            description: "No Data".to_string(),
            image: EmptyImage::Default,
        }
    }
}

impl EmptyConfig {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            ..Self::default()
        }
    }

    pub fn image(mut self, image: EmptyImage) -> Self {
        self.image = image;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmptyImage {
    Default,
    Simple,
}

#[derive(Debug, Clone)]
pub struct Empty {
    pub config: EmptyConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Empty {
    fn default() -> Self {
        Self::new(EmptyConfig::default())
    }
}

impl Empty {
    pub fn new(config: EmptyConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (240.0, 156.0),
        }
    }

    pub fn simple(description: impl Into<String>) -> Self {
        Self::new(EmptyConfig::new(description).image(EmptyImage::Simple))
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.config.description = description.into();
        self
    }

    pub fn image(mut self, image: EmptyImage) -> Self {
        self.config.image = image;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    fn render_default_image(&self, ctx: &mut UIRenderContext, center_x: f32, top: f32) {
        let theme = current_theme();
        let tray = Rect::new(center_x - 44.0, top + 25.0, 88.0, 36.0);
        let document = Rect::new(center_x - 28.0, top + 10.0, 56.0, 44.0);
        let folded = Rect::new(center_x + 12.0, top + 14.0, 12.0, 12.0);

        ctx.fill_rounded_rect(tray, tray.width, tray.height, 8.0, theme.colors.bg_layout);
        ctx.stroke_rounded_rect(tray, 8.0, 1.0, theme.colors.border_secondary, None);
        ctx.fill_rounded_rect(
            document,
            document.width,
            document.height,
            5.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(document, 5.0, 1.0, theme.colors.border, None);
        ctx.fill_rounded_rect(
            folded,
            folded.width,
            folded.height,
            3.0,
            theme.colors.primary_bg,
        );

        for offset in [0.0, 11.0, 22.0] {
            let line = Rect::new(center_x - 18.0, top + 22.0 + offset, 36.0, 3.0);
            ctx.fill_rounded_rect(line, line.width, line.height, 1.5, theme.colors.border);
        }
    }

    fn render_simple_image(&self, ctx: &mut UIRenderContext, center_x: f32, top: f32) {
        let theme = current_theme();
        let icon = Rect::new(center_x - 22.0, top + 16.0, 44.0, 44.0);
        let shadow = Rect::new(center_x - 34.0, top + 54.0, 68.0, 8.0);

        ctx.fill_rounded_rect(
            shadow,
            shadow.width,
            shadow.height,
            4.0,
            theme.colors.bg_layout,
        );
        ctx.fill_rounded_rect(icon, icon.width, icon.height, 22.0, theme.colors.primary_bg);
        ctx.stroke_rounded_rect(icon, 22.0, 1.0, theme.colors.border_primary, None);
        ctx.fill_rounded_rect(
            Rect::new(center_x - 12.0, top + 36.0, 24.0, 3.0),
            24.0,
            3.0,
            1.5,
            theme.colors.primary,
        );
    }
}

impl Component for Empty {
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
        let theme = current_theme();
        let bounds = self.local_bounds();
        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            6.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 6.0, 1.0, theme.colors.border_secondary, None);

        let center_x = bounds.width / 2.0;
        let image_top = 20.0_f32.max((bounds.height - 96.0) * 0.35);
        match self.config.image {
            EmptyImage::Default => self.render_default_image(ctx, center_x, image_top),
            EmptyImage::Simple => self.render_simple_image(ctx, center_x, image_top),
        }

        ctx.draw_text(
            &self.config.description,
            Point::new(center_x, image_top + 88.0),
            TextAlign::Center,
            TextBaseline::Middle,
            theme.colors.text_secondary,
            13.0,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Theme, UIRenderContext};

    #[test]
    fn empty_renders_surface_and_artwork_instead_of_only_text() {
        let mut empty = Empty::new(EmptyConfig::new("No assets")).size(220.0, 140.0);
        let mut ctx = UIRenderContext::new_headless(260, 180, Theme::light());

        empty.render(&mut ctx);

        let fills = ctx.shape_renderer.debug_fill_rects();
        assert!(
            fills.len() >= 5,
            "empty state should render a surface and artwork fills, got {fills:?}"
        );
        assert!(fills.iter().any(|entry| {
            (entry.rect.x - 0.0).abs() <= 0.01
                && (entry.rect.y - 0.0).abs() <= 0.01
                && (entry.rect.width - 220.0).abs() <= 0.01
                && (entry.rect.height - 140.0).abs() <= 0.01
        }));
    }

    #[test]
    fn empty_simple_variant_keeps_stable_bounds() {
        let empty = Empty::simple("Nothing selected").size(180.0, 120.0);
        let bounds = empty.local_bounds();

        assert_eq!(bounds.width, 180.0);
        assert_eq!(bounds.height, 120.0);
        assert_eq!(empty.config.image, EmptyImage::Simple);
    }
}
