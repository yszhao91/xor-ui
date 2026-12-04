// data-entry/slider.rs
// Ant Design 风格滑动输入条组件

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{InteractionState, PointerPhase, UiEvent};
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::theme::current_theme;
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::transform::Transform2D;
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

// ============================================================================
// 滑块方向
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SliderOrientation {
    #[default]
    Horizontal,
    Vertical,
}

// ============================================================================
// 滑块配置
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SliderConfig {
    pub min: f64,
    pub max: f64,
    pub step: Option<f64>,
    pub disabled: bool,
    pub orientation: SliderOrientation,
    pub reverse: bool,
    #[serde(skip)]
    pub marks: HashMap<i32, String>,
    pub included: bool,
}

impl Default for SliderConfig {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            step: Some(1.0),
            disabled: false,
            orientation: SliderOrientation::Horizontal,
            reverse: false,
            marks: HashMap::new(),
            included: true,
        }
    }
}

// ============================================================================
// 把手索引
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum HandleIndex {
    Single,
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
enum DragState {
    #[default]
    None,
    Dragging(HandleIndex),
}

// ============================================================================
// 滑块组件
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slider {
    config: SliderConfig,
    value: f64,
    range_value: Option<(f64, f64)>,
    is_range: bool,
    #[serde(skip)]
    state: InteractionState,
    #[serde(skip)]
    drag_state: DragState,
    #[serde(skip)]
    hover_handle: Option<HandleIndex>,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    #[serde(skip, default = "Uuid::new_v4")]
    component_id: crate::core::ComponentId,
}

impl Slider {
    pub fn new(default_value: f64) -> Self {
        Self {
            config: SliderConfig::default(),
            value: default_value.clamp(0.0, 100.0),
            range_value: None,
            is_range: false,
            state: InteractionState::Normal,
            drag_state: DragState::None,
            hover_handle: None,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (300.0, 40.0),
            component_id: Uuid::new_v4(),
        }
    }

    pub fn new_range(default_value: (f64, f64)) -> Self {
        let min_val = default_value.0.min(default_value.1).clamp(0.0, 100.0);
        let max_val = default_value.0.max(default_value.1).clamp(0.0, 100.0);

        Self {
            config: SliderConfig::default(),
            value: 0.0,
            range_value: Some((min_val, max_val)),
            is_range: true,
            state: InteractionState::Normal,
            drag_state: DragState::None,
            hover_handle: None,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (300.0, 40.0),
            component_id: Uuid::new_v4(),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    pub fn id(&self) -> crate::core::ComponentId {
        self.component_id
    }

    pub fn min(mut self, min: f64) -> Self {
        self.config.min = min;
        self.clamp_values();
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.config.max = max;
        self.clamp_values();
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.config.step = Some(step);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self
    }

    pub fn marks(mut self, marks: HashMap<i32, String>) -> Self {
        self.config.marks = marks;
        self
    }

    pub fn get_value(&self) -> f64 {
        self.value
    }

    pub fn get_range_value(&self) -> Option<(f64, f64)> {
        self.range_value
    }

    fn clamp_values(&mut self) {
        if self.is_range {
            if let Some((start, end)) = self.range_value {
                self.range_value = Some((
                    start.clamp(self.config.min, self.config.max),
                    end.clamp(self.config.min, self.config.max),
                ));
            }
        } else {
            self.value = self.value.clamp(self.config.min, self.config.max);
        }
    }

    fn apply_step(&self, value: f64) -> f64 {
        if let Some(step) = self.config.step {
            let steps = ((value - self.config.min) / step).round();
            (self.config.min + steps * step).clamp(self.config.min, self.config.max)
        } else {
            value.clamp(self.config.min, self.config.max)
        }
    }

    fn value_to_position(&self, value: f64) -> f64 {
        let range = self.config.max - self.config.min;
        if range == 0.0 {
            return 0.0;
        }
        let normalized = (value - self.config.min) / range;
        if self.config.reverse {
            1.0 - normalized
        } else {
            normalized
        }
    }

    fn position_to_value(&self, position: f64) -> f64 {
        let normalized = if self.config.reverse {
            1.0 - position
        } else {
            position
        };
        let range = self.config.max - self.config.min;
        self.config.min + normalized * range
    }

    fn get_rail_bounds(&self) -> Rect {
        let padding = 10.0;
        let rail_height = 4.0;
        let y = (self.size.1 - rail_height) / 2.0;

        Rect {
            x: padding,
            y,
            width: self.size.0 - padding * 2.0,
            height: rail_height,
        }
    }

    fn get_handle_position(&self, value: f64) -> Point {
        let rail = self.get_rail_bounds();
        let pos = self.value_to_position(value);

        Point {
            x: rail.x + (pos as f32) * rail.width,
            y: rail.y + rail.height / 2.0,
        }
    }

    pub fn builder() -> SliderBuilder {
        SliderBuilder::default()
    }
}

// Component trait implementation

// ============================================================================
// Builder
// ============================================================================

#[cfg(test)]
mod tests;

#[path = "slider/builder.rs"]
mod builder;
pub use builder::SliderBuilder;

#[path = "slider/interaction.rs"]
mod interaction;
#[path = "slider/painting.rs"]
mod painting;

#[path = "slider/component_contract.rs"]
mod component_contract;
