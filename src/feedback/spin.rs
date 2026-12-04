//! Spin loading feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{Size, TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use std::f32::consts::TAU;

#[derive(Debug, Clone)]
pub struct SpinConfig {
    pub spinning: bool,
    pub size: Size,
    pub tip: Option<String>,
}

impl Default for SpinConfig {
    fn default() -> Self {
        Self {
            spinning: true,
            size: Size::Middle,
            tip: None,
        }
    }
}

impl SpinConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spinning(mut self, spinning: bool) -> Self {
        self.spinning = spinning;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct Spin {
    pub config: SpinConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Spin {
    fn default() -> Self {
        Self::new(SpinConfig::default())
    }
}

impl Spin {
    pub fn new(config: SpinConfig) -> Self {
        let mut spin = Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (0.0, 0.0),
        };
        spin.update_size();
        spin
    }

    pub fn spinning(mut self, spinning: bool) -> Self {
        self.config.spinning = spinning;
        self.update_size();
        self
    }

    pub fn size_variant(mut self, size: Size) -> Self {
        self.config.size = size;
        self.update_size();
        self
    }

    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.config.tip = Some(tip.into());
        self.update_size();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    fn indicator_size(&self) -> f32 {
        match self.config.size {
            Size::Small => 18.0,
            Size::Middle => 28.0,
            Size::Large => 38.0,
        }
    }

    fn update_size(&mut self) {
        let indicator = self.indicator_size();
        self.size = if let Some(tip) = &self.config.tip {
            let text_width = tip.chars().count() as f32 * 7.0 + 32.0;
            (text_width.max(112.0), indicator + 44.0)
        } else {
            (indicator, indicator)
        };
    }

    fn render_ring(&self, ctx: &mut UIRenderContext, center: Point, radius: f32) {
        let theme = current_theme();
        draw_arc(ctx, center, radius, 3.0, 0.0, TAU, theme.colors.bg_layout);
        draw_arc(
            ctx,
            center,
            radius,
            3.0,
            -TAU * 0.25,
            TAU * 0.72,
            theme.colors.primary,
        );
        ctx.fill_rounded_rect(
            Rect::new(center.x + radius - 2.5, center.y - 2.5, 5.0, 5.0),
            5.0,
            5.0,
            2.5,
            theme.colors.primary,
        );
    }
}

impl Component for Spin {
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
        if !self.config.spinning {
            return;
        }

        let theme = current_theme();
        let indicator = self.indicator_size();
        let bounds = self.local_bounds();

        if self.config.tip.is_some() {
            ctx.fill_rounded_rect(
                bounds,
                bounds.width,
                bounds.height,
                8.0,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        let center = Point::new(bounds.width / 2.0, indicator / 2.0 + 10.0);
        self.render_ring(ctx, center, indicator / 2.0 - 2.0);

        if let Some(tip) = &self.config.tip {
            ctx.draw_text(
                tip,
                Point::new(bounds.width / 2.0, indicator + 30.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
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

#[derive(Debug, Clone)]
pub struct SpinIndicator {
    pub custom: bool,
}

fn draw_arc(
    ctx: &mut UIRenderContext,
    center: Point,
    radius: f32,
    width: f32,
    start_angle: f32,
    sweep: f32,
    color: [f32; 4],
) {
    if radius <= 0.0 || sweep.abs() <= 0.001 {
        return;
    }

    let segments = ((sweep.abs() / TAU) * 40.0).ceil().max(4.0) as usize;
    for segment in 0..segments {
        let t0 = segment as f32 / segments as f32;
        let t1 = (segment + 1) as f32 / segments as f32;
        let a0 = start_angle + sweep * t0;
        let a1 = start_angle + sweep * t1;
        let p0 = Point::new(center.x + radius * a0.cos(), center.y + radius * a0.sin());
        let p1 = Point::new(center.x + radius * a1.cos(), center.y + radius * a1.sin());
        ctx.draw_line(p0, p1, width, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Theme, UIRenderContext};

    #[test]
    fn spin_renders_ring_when_spinning() {
        let mut spin = Spin::default();
        let mut ctx = UIRenderContext::new_headless(80, 80, Theme::light());

        spin.render(&mut ctx);

        assert!(
            ctx.shape_renderer.vertices.len() > 16,
            "spin should render a visible circular indicator"
        );
    }

    #[test]
    fn spin_tip_renders_panel_background() {
        let mut spin = Spin::new(SpinConfig::new().tip("Loading scene"));
        let mut ctx = UIRenderContext::new_headless(180, 120, Theme::light());

        spin.render(&mut ctx);

        let fills = ctx.shape_renderer.debug_fill_rects();
        assert!(
            fills.iter().any(|entry| {
                (entry.rect.x - 0.0).abs() <= 0.01
                    && (entry.rect.y - 0.0).abs() <= 0.01
                    && (entry.rect.width - spin.local_bounds().width).abs() <= 0.01
                    && (entry.rect.height - spin.local_bounds().height).abs() <= 0.01
            }),
            "spin with tip should render a background panel"
        );
    }

    #[test]
    fn spin_not_spinning_skips_rendering() {
        let mut spin = Spin::new(SpinConfig::new().spinning(false));
        let mut ctx = UIRenderContext::new_headless(80, 80, Theme::light());

        spin.render(&mut ctx);

        assert!(ctx.shape_renderer.debug_fill_rects().is_empty());
        assert!(ctx.shape_renderer.vertices.is_empty());
    }

    #[test]
    fn spin_large_variant_has_larger_bounds() {
        let spin = Spin::new(SpinConfig::new().size(Size::Large));

        assert_eq!(spin.local_bounds().width, 38.0);
        assert_eq!(spin.local_bounds().height, 38.0);
    }
}
