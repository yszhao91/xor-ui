//! Carousel data display component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{ControlEventOutcome, ControlInteraction};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 420.0;
const DEFAULT_HEIGHT: f32 = 180.0;
const NAV_SIZE: f32 = 32.0;
const DOT_WIDTH: f32 = 18.0;
const DOT_HEIGHT: f32 = 6.0;

#[derive(Debug, Clone)]
pub struct CarouselConfig {
    pub autoplay: bool,
    pub dots: bool,
    pub effect: CarouselEffect,
}

impl Default for CarouselConfig {
    fn default() -> Self {
        Self {
            autoplay: false,
            dots: true,
            effect: CarouselEffect::ScrollX,
        }
    }
}

impl CarouselConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    pub fn dots(mut self, dots: bool) -> Self {
        self.dots = dots;
        self
    }

    pub fn effect(mut self, effect: CarouselEffect) -> Self {
        self.effect = effect;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CarouselEffect {
    ScrollX,
    Fade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarouselAction {
    None,
    Previous,
    Next,
    Select(usize),
}

#[derive(Debug, Clone)]
pub struct Carousel {
    pub config: CarouselConfig,
    pub slides: Vec<CarouselSlide>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    active_index: usize,
    prev_interaction: ControlInteraction,
    next_interaction: ControlInteraction,
    hovered_dot: Option<usize>,
    pub last_action: CarouselAction,
}

impl Default for Carousel {
    fn default() -> Self {
        Self::new(CarouselConfig::default())
    }
}

impl Carousel {
    pub fn new(config: CarouselConfig) -> Self {
        Self {
            config,
            slides: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, DEFAULT_HEIGHT),
            active_index: 0,
            prev_interaction: ControlInteraction::new(),
            next_interaction: ControlInteraction::new(),
            hovered_dot: None,
            last_action: CarouselAction::None,
        }
    }

    pub fn slides(mut self, slides: impl IntoIterator<Item = CarouselSlide>) -> Self {
        self.slides = slides.into_iter().collect();
        self.clamp_active_index();
        self
    }

    pub fn slide(mut self, slide: CarouselSlide) -> Self {
        self.slides.push(slide);
        self.clamp_active_index();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn active_index(mut self, index: usize) -> Self {
        self.set_active_index(index);
        self
    }

    pub fn current_index(&self) -> usize {
        self.active_index
    }

    pub fn hovered_dot(&self) -> Option<usize> {
        self.hovered_dot
    }

    pub fn set_active_index(&mut self, index: usize) {
        self.active_index = if self.slides.is_empty() {
            0
        } else {
            index.min(self.slides.len() - 1)
        };
    }

    pub fn next(&mut self) {
        if self.slides.is_empty() {
            return;
        }
        self.active_index = (self.active_index + 1) % self.slides.len();
        self.last_action = CarouselAction::Next;
    }

    pub fn previous(&mut self) {
        if self.slides.is_empty() {
            return;
        }
        self.active_index = if self.active_index == 0 {
            self.slides.len() - 1
        } else {
            self.active_index - 1
        };
        self.last_action = CarouselAction::Previous;
    }

    fn clamp_active_index(&mut self) {
        if self.slides.is_empty() {
            self.active_index = 0;
        } else if self.active_index >= self.slides.len() {
            self.active_index = self.slides.len() - 1;
        }
    }

    fn current_slide(&self) -> Option<&CarouselSlide> {
        self.slides.get(self.active_index)
    }

    fn prev_rect(&self) -> Rect {
        Rect::new(14.0, (self.size.1 - NAV_SIZE) / 2.0, NAV_SIZE, NAV_SIZE)
    }

    fn next_rect(&self) -> Rect {
        Rect::new(
            self.size.0 - NAV_SIZE - 14.0,
            (self.size.1 - NAV_SIZE) / 2.0,
            NAV_SIZE,
            NAV_SIZE,
        )
    }

    fn dot_rect(&self, index: usize) -> Rect {
        let count = self.slides.len() as f32;
        let gap = 8.0;
        let total_width = count * DOT_WIDTH + (count - 1.0).max(0.0) * gap;
        let start_x = (self.size.0 - total_width) / 2.0;
        Rect::new(
            start_x + index as f32 * (DOT_WIDTH + gap),
            self.size.1 - 22.0,
            DOT_WIDTH,
            DOT_HEIGHT,
        )
    }

    fn dot_at(&self, point: Point) -> Option<usize> {
        if !self.config.dots {
            return None;
        }
        (0..self.slides.len()).find(|index| self.dot_rect(*index).contains(point))
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform().event_point_to_local(event)
    }

    fn slide_color(&self, slide: &CarouselSlide) -> [f32; 4] {
        slide.color.unwrap_or_else(|| {
            let theme = current_theme();
            match self.active_index % 4 {
                0 => theme.colors.primary_bg,
                1 => theme.colors.success_bg,
                2 => theme.colors.warning_bg,
                _ => theme.colors.info_bg,
            }
        })
    }

    fn render_nav_button(
        &self,
        ctx: &mut UIRenderContext,
        rect: Rect,
        icon: SemanticIcon,
        interaction: ControlInteraction,
    ) {
        let theme = current_theme();
        let bg = if interaction.pressed {
            theme.colors.component_active
        } else if interaction.hovered {
            theme.colors.bg_container
        } else {
            [1.0, 1.0, 1.0, 0.72]
        };
        ctx.fill_rounded_rect(rect, rect.width, rect.height, rect.height / 2.0, bg);
        ctx.stroke_rounded_rect(
            rect,
            rect.height / 2.0,
            1.0,
            theme.colors.border_secondary,
            None,
        );
        let _ = ctx.draw_semantic_icon(
            icon,
            Point::new(rect.x + 8.0, rect.y + 8.0),
            16.0,
            theme.colors.text_primary,
        );
    }
}

#[derive(Debug, Clone)]
pub struct CarouselSlide {
    pub title: String,
    pub description: Option<String>,
    pub color: Option<[f32; 4]>,
}

impl CarouselSlide {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            color: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn color(mut self, color: [f32; 4]) -> Self {
        self.color = Some(color);
        self
    }
}

#[cfg(test)]
mod tests;

#[path = "carousel/component_contract.rs"]
mod component_contract;
