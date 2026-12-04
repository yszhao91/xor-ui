//! Statistic data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;

const DEFAULT_WIDTH: f32 = 220.0;
const DEFAULT_HEIGHT: f32 = 96.0;
const PADDING_X: f32 = 16.0;
const PADDING_Y: f32 = 14.0;

#[derive(Debug, Clone, Default)]
pub struct StatisticConfig {
    pub title: String,
    pub value: String,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
}

impl StatisticConfig {
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            value: value.into(),
            ..Self::default()
        }
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct Statistic {
    pub config: StatisticConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Statistic {
    fn default() -> Self {
        Self::new(StatisticConfig::default())
    }
}

impl Statistic {
    pub fn new(config: StatisticConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, DEFAULT_HEIGHT),
        }
    }

    pub fn value(title: impl Into<String>, value: impl Into<String>) -> Self {
        Self::new(StatisticConfig::new(title, value))
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.config.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.config.suffix = Some(suffix.into());
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn value_text(&self) -> String {
        let mut text = String::new();
        if let Some(prefix) = &self.config.prefix {
            text.push_str(prefix);
        }
        text.push_str(if self.config.value.is_empty() {
            "-"
        } else {
            &self.config.value
        });
        if let Some(suffix) = &self.config.suffix {
            text.push_str(suffix);
        }
        text
    }
}

impl Component for Statistic {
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
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);

        if !self.config.title.is_empty() {
            ctx.draw_text(
                &self.config.title,
                Point::new(PADDING_X, PADDING_Y),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_secondary,
                13.0,
            );
        }

        let value = self.value_text();
        ctx.draw_text(
            &value,
            Point::new(
                PADDING_X,
                (bounds.height - PADDING_Y - 28.0).max(PADDING_Y + 22.0),
            ),
            TextAlign::Left,
            TextBaseline::Top,
            theme.colors.text_primary,
            24.0,
        );

        let accent_width = (value.chars().count() as f32 * 11.0)
            .max(32.0)
            .min((bounds.width - PADDING_X * 2.0).max(0.0));
        ctx.fill_rounded_rect(
            Rect::new(PADDING_X, bounds.height - 8.0, accent_width, 3.0),
            accent_width,
            3.0,
            1.5,
            theme.colors.primary,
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
pub struct StatisticCountdown {
    pub value: u64,
    pub format: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Theme, UIRenderContext};

    #[test]
    fn statistic_renders_card_background_and_accent() {
        let mut statistic = Statistic::value("FPS", "60").suffix(" fps");
        let mut ctx = UIRenderContext::new_headless(260, 140, Theme::light());

        statistic.render(&mut ctx);

        let fills = ctx.shape_renderer.debug_fill_rects();
        assert!(
            fills.len() >= 2,
            "statistic should render card background and accent: {fills:?}"
        );
        assert!(fills.iter().any(|entry| {
            (entry.rect.x - 0.0).abs() <= 0.01
                && (entry.rect.y - 0.0).abs() <= 0.01
                && (entry.rect.width - DEFAULT_WIDTH).abs() <= 0.01
                && (entry.rect.height - DEFAULT_HEIGHT).abs() <= 0.01
        }));
        assert_eq!(statistic.value_text(), "60 fps");
    }

    #[test]
    fn statistic_prefix_suffix_join_value() {
        let statistic = Statistic::value("Memory", "128").prefix("~").suffix(" MB");

        assert_eq!(statistic.value_text(), "~128 MB");
    }

    #[test]
    fn statistic_empty_value_falls_back_to_dash() {
        let statistic = Statistic::value("Errors", "");

        assert_eq!(statistic.value_text(), "-");
    }

    #[test]
    fn statistic_size_controls_bounds() {
        let statistic = Statistic::value("Assets", "24").size(180.0, 88.0);
        let bounds = statistic.local_bounds();

        assert_eq!(bounds.width, 180.0);
        assert_eq!(bounds.height, 88.0);
    }
}
