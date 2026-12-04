//! Progress feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy)]
struct ArcStroke {
    center: Point,
    radius: f32,
    width: f32,
    start_angle: f32,
    sweep: f32,
    color: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct ProgressConfig {
    pub percent: f32,
    pub progress_type: ProgressType,
    pub status: ProgressStatus,
    pub show_info: bool,
    pub line_cap: LineCap,
}

impl Default for ProgressConfig {
    fn default() -> Self {
        Self {
            percent: 0.0,
            progress_type: ProgressType::Line,
            status: ProgressStatus::Normal,
            show_info: true,
            line_cap: LineCap::Round,
        }
    }
}

impl ProgressConfig {
    pub fn new(percent: f32) -> Self {
        Self {
            percent,
            ..Self::default()
        }
    }

    pub fn progress_type(mut self, progress_type: ProgressType) -> Self {
        self.progress_type = progress_type;
        self
    }

    pub fn status(mut self, status: ProgressStatus) -> Self {
        self.status = status;
        self
    }

    pub fn show_info(mut self, show_info: bool) -> Self {
        self.show_info = show_info;
        self
    }

    pub fn line_cap(mut self, line_cap: LineCap) -> Self {
        self.line_cap = line_cap;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressType {
    Line,
    Circle,
    Dashboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressStatus {
    Normal,
    Success,
    Exception,
    Active,
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub config: ProgressConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Progress {
    fn default() -> Self {
        Self::new(ProgressConfig::default())
    }
}

impl Progress {
    pub fn new(config: ProgressConfig) -> Self {
        let size = match config.progress_type {
            ProgressType::Line => (240.0, 32.0),
            ProgressType::Circle | ProgressType::Dashboard => (120.0, 120.0),
        };
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size,
        }
    }

    pub fn percent(mut self, percent: f32) -> Self {
        self.config.percent = percent;
        self
    }

    pub fn progress_type(mut self, progress_type: ProgressType) -> Self {
        self.config.progress_type = progress_type;
        self.size = match progress_type {
            ProgressType::Line => (240.0, 32.0),
            ProgressType::Circle | ProgressType::Dashboard => (120.0, 120.0),
        };
        self
    }

    pub fn status(mut self, status: ProgressStatus) -> Self {
        self.config.status = status;
        self
    }

    pub fn show_info(mut self, show_info: bool) -> Self {
        self.config.show_info = show_info;
        self
    }

    pub fn line_cap(mut self, line_cap: LineCap) -> Self {
        self.config.line_cap = line_cap;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn normalized_percent(&self) -> f32 {
        self.config.percent.clamp(0.0, 100.0)
    }

    fn status_color(&self) -> [f32; 4] {
        let theme = current_theme();
        match self.config.status {
            ProgressStatus::Normal | ProgressStatus::Active => theme.colors.primary,
            ProgressStatus::Success => theme.colors.success,
            ProgressStatus::Exception => theme.colors.error,
        }
    }

    fn text_color(&self) -> [f32; 4] {
        let theme = current_theme();
        match self.config.status {
            ProgressStatus::Exception => theme.colors.error,
            ProgressStatus::Success => theme.colors.success,
            _ => theme.colors.text_secondary,
        }
    }

    fn percent_label(&self) -> String {
        format!("{:.0}%", self.normalized_percent())
    }

    fn render_line(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let percent = self.normalized_percent() / 100.0;
        let text_width = if self.config.show_info { 48.0 } else { 0.0 };
        let track_width = (self.size.0 - text_width).max(0.0);
        let track_height = 8.0;
        let track_y = (self.size.1 - track_height) / 2.0;
        let radius = if self.config.line_cap == LineCap::Round {
            track_height / 2.0
        } else {
            0.0
        };
        let track = Rect::new(0.0, track_y, track_width, track_height);
        let filled_width = track_width * percent;

        ctx.fill_rounded_rect(
            track,
            track.width,
            track.height,
            radius,
            theme.colors.bg_layout,
        );
        if filled_width > 0.0 {
            ctx.fill_rounded_rect(
                Rect::new(track.x, track.y, filled_width, track.height),
                filled_width,
                track.height,
                radius.min(filled_width / 2.0),
                self.status_color(),
            );
        }

        if self.config.show_info {
            ctx.draw_text(
                &self.percent_label(),
                Point::new(track_width + 10.0, self.size.1 / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                self.text_color(),
                12.0,
            );
        }
    }

    fn render_arc(&self, ctx: &mut UIRenderContext, start_angle: f32, sweep: f32) {
        let theme = current_theme();
        let percent = self.normalized_percent() / 100.0;
        let center = Point::new(self.size.0 / 2.0, self.size.1 / 2.0);
        let radius = self.size.0.min(self.size.1) / 2.0 - 8.0;
        let width = 7.0;

        self.draw_arc_segments(
            ctx,
            ArcStroke {
                center,
                radius,
                width,
                start_angle,
                sweep,
                color: theme.colors.bg_layout,
            },
        );
        if percent > 0.0 {
            self.draw_arc_segments(
                ctx,
                ArcStroke {
                    center,
                    radius,
                    width,
                    start_angle,
                    sweep: sweep * percent,
                    color: self.status_color(),
                },
            );
        }

        if self.config.show_info {
            ctx.draw_text(
                &self.percent_label(),
                center,
                TextAlign::Center,
                TextBaseline::Middle,
                self.text_color(),
                16.0,
            );
        }
    }

    fn draw_arc_segments(&self, ctx: &mut UIRenderContext, stroke: ArcStroke) {
        let ArcStroke {
            center,
            radius,
            width,
            start_angle,
            sweep,
            color,
        } = stroke;
        if radius <= 0.0 || sweep.abs() <= 0.001 {
            return;
        }

        let segments = ((sweep.abs() / TAU) * 64.0).ceil().max(4.0) as usize;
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineCap {
    Round,
    Square,
}

#[cfg(test)]
mod tests;

#[path = "progress/component_contract.rs"]
mod component_contract;
