//! Steps navigation component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{KeyCode, Point, PointerPhase, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_HORIZONTAL_WIDTH: f32 = 640.0;
const DEFAULT_HORIZONTAL_HEIGHT: f32 = 96.0;
const DEFAULT_VERTICAL_WIDTH: f32 = 320.0;
const STEP_VERTICAL_HEIGHT: f32 = 70.0;
const ICON_SIZE: f32 = 26.0;
const ICON_RADIUS: f32 = 13.0;
const PADDING_X: f32 = 16.0;
const PADDING_Y: f32 = 14.0;

#[derive(Debug, Clone)]
pub struct StepsConfig {
    pub current: usize,
    pub direction: StepsDirection,
    pub status: StepsStatus,
}

impl Default for StepsConfig {
    fn default() -> Self {
        Self {
            current: 0,
            direction: StepsDirection::Horizontal,
            status: StepsStatus::Process,
        }
    }
}

impl StepsConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    pub fn direction(mut self, direction: StepsDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn status(mut self, status: StepsStatus) -> Self {
        self.status = status;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepsDirection {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepsStatus {
    Wait,
    Process,
    Finish,
    Error,
}

#[derive(Debug, Clone)]
pub struct Steps {
    pub config: StepsConfig,
    pub steps: Vec<Step>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    hovered_index: Option<usize>,
    pressed_index: Option<usize>,
    clicked_index: Option<usize>,
}

impl Default for Steps {
    fn default() -> Self {
        Self::new(StepsConfig::default())
    }
}

impl Steps {
    pub fn new(config: StepsConfig) -> Self {
        let size = match config.direction {
            StepsDirection::Horizontal => (DEFAULT_HORIZONTAL_WIDTH, DEFAULT_HORIZONTAL_HEIGHT),
            StepsDirection::Vertical => (DEFAULT_VERTICAL_WIDTH, STEP_VERTICAL_HEIGHT),
        };
        Self {
            config,
            steps: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size,
            hovered_index: None,
            pressed_index: None,
            clicked_index: None,
        }
    }

    pub fn with_steps(config: StepsConfig, steps: impl IntoIterator<Item = Step>) -> Self {
        Self::new(config).steps(steps)
    }

    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Self {
        self.steps = steps.into_iter().collect();
        self.clamp_current();
        self
    }

    pub fn step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self.clamp_current();
        self
    }

    pub fn current(mut self, current: usize) -> Self {
        self.config.current = current;
        self.clamp_current();
        self
    }

    pub fn direction(mut self, direction: StepsDirection) -> Self {
        self.config.direction = direction;
        self
    }

    pub fn status(mut self, status: StepsStatus) -> Self {
        self.config.status = status;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(180.0), height.max(60.0));
        self
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn current_index(&self) -> usize {
        self.config.current
    }

    pub fn hovered_index(&self) -> Option<usize> {
        self.hovered_index
    }

    pub fn clicked_index(&self) -> Option<usize> {
        self.clicked_index
    }

    pub fn take_clicked_index(&mut self) -> Option<usize> {
        self.clicked_index.take()
    }

    fn clamp_current(&mut self) {
        if self.steps.is_empty() {
            self.config.current = 0;
        } else {
            self.config.current = self.config.current.min(self.steps.len() - 1);
        }
    }

    fn can_activate(&self, index: usize) -> bool {
        self.steps.get(index).is_some_and(|step| !step.disabled)
    }

    fn activate_step(&mut self, index: usize) -> bool {
        if !self.can_activate(index) {
            return false;
        }
        self.config.current = index;
        self.clicked_index = Some(index);
        true
    }

    fn move_current(&mut self, delta: isize) -> EventPropagation {
        if self.steps.is_empty() {
            return EventPropagation::Continue;
        }
        let next =
            (self.config.current as isize + delta).clamp(0, self.steps.len() as isize - 1) as usize;
        if next == self.config.current {
            return EventPropagation::Continue;
        }
        if self.activate_step(next) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

#[derive(Debug, Clone)]
struct StepLayout {
    index: usize,
    icon: Rect,
    text: Rect,
    hit: Rect,
    connector: Option<Rect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub title: String,
    pub description: Option<String>,
    pub status: StepsStatus,
    pub disabled: bool,
}

impl Step {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            status: StepsStatus::Wait,
            disabled: false,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn status(mut self, status: StepsStatus) -> Self {
        self.status = status;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepStatus {
    Wait,
    Process,
    Finish,
    Error,
}

impl From<StepStatus> for StepsStatus {
    fn from(status: StepStatus) -> Self {
        match status {
            StepStatus::Wait => StepsStatus::Wait,
            StepStatus::Process => StepsStatus::Process,
            StepStatus::Finish => StepsStatus::Finish,
            StepStatus::Error => StepsStatus::Error,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelPlacement {
    Horizontal,
    Vertical,
}

#[cfg(test)]
mod tests;

#[path = "steps/geometry.rs"]
mod geometry;
#[path = "steps/painting.rs"]
mod painting;

#[path = "steps/component_contract.rs"]
mod component_contract;
