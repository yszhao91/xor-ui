//! Ant Design style button group.

use crate::core::UiEvent;
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::PointerPhase;
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::theme::Size;
use crate::core::transform::Transform2D;
use crate::general::button::{Button, ButtonConfig, ButtonType, ButtonVariant};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ButtonGroupConfig {
    pub buttons: Vec<ButtonConfig>,
    pub size: Size,
    pub mode: ButtonGroupMode,
    pub gap: f32,
}

impl Default for ButtonGroupConfig {
    fn default() -> Self {
        Self {
            buttons: Vec::new(),
            size: Size::Middle,
            mode: ButtonGroupMode::Normal,
            gap: 0.0,
        }
    }
}

impl ButtonGroupConfig {
    pub fn new(buttons: Vec<ButtonConfig>) -> Self {
        Self {
            buttons,
            ..Default::default()
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn mode(mut self, mode: ButtonGroupMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ButtonGroupMode {
    #[default]
    Normal,
    Radio,
}

#[derive(Debug, Clone)]
pub struct ButtonGroup {
    pub config: ButtonGroupConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub selected_index: Option<usize>,
    hovered_index: Option<usize>,
    pressed_index: Option<usize>,
    clicked_index: Option<usize>,
}

impl ButtonGroup {
    pub fn new(config: ButtonGroupConfig) -> Self {
        let size = Self::measure_size(&config);
        Self {
            config,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size,
            selected_index: None,
            hovered_index: None,
            pressed_index: None,
            clicked_index: None,
        }
    }

    pub fn from_buttons(buttons: Vec<ButtonConfig>) -> Self {
        Self::new(ButtonGroupConfig::new(buttons))
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index.filter(|i| *i < self.config.buttons.len());
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.config.gap = gap;
        self.size = Self::measure_size(&self.config);
        self
    }

    pub fn set_selected_index(&mut self, index: Option<usize>) {
        self.selected_index = index.filter(|i| *i < self.config.buttons.len());
    }

    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    pub fn clicked_index(&self) -> Option<usize> {
        self.clicked_index
    }

    pub fn take_clicked_index(&mut self) -> Option<usize> {
        self.clicked_index.take()
    }

    pub fn push_button(&mut self, button: ButtonConfig) {
        self.config.buttons.push(button);
        self.size = Self::measure_size(&self.config);
    }

    fn measure_size(config: &ButtonGroupConfig) -> (f32, f32) {
        let mut width = 0.0;
        let mut height = 0.0;

        for (index, button_config) in config.buttons.iter().enumerate() {
            let mut button_config = button_config.clone();
            button_config.size = config.size;
            let button = Button::new(button_config);
            let bounds = button.local_bounds();
            width += bounds.width;
            height = f32::max(height, bounds.height);
            if index + 1 < config.buttons.len() {
                width += config.gap;
            }
        }

        (width, height)
    }

    fn local_button_rects(&self) -> Vec<(usize, Rect)> {
        let mut x = 0.0;
        let mut rects = Vec::with_capacity(self.config.buttons.len());

        for (index, button_config) in self.config.buttons.iter().enumerate() {
            let mut button_config = button_config.clone();
            button_config.size = self.config.size;
            let button = Button::new(button_config);
            let bounds = button.local_bounds();
            let rect = Rect::new(x, 0.0, bounds.width, self.size.1.max(bounds.height));
            rects.push((index, rect));
            x += bounds.width + self.config.gap;
        }

        rects
    }

    fn button_index_at_local_point(&self, point: Point) -> Option<usize> {
        self.local_button_rects()
            .into_iter()
            .find(|(index, rect)| {
                rect.contains(point)
                    && !self
                        .config
                        .buttons
                        .get(*index)
                        .is_some_and(|button| button.disabled || button.loading)
            })
            .map(|(index, _)| index)
    }

    fn button_index_at_event_point(&self, event: &UiEvent) -> Option<usize> {
        self.transform
            .event_point_to_local(event)
            .and_then(|local| self.button_index_at_local_point(local))
    }

    fn visual_config_for_index(&self, index: usize) -> ButtonConfig {
        let mut config = self.config.buttons[index].clone();
        config.size = self.config.size;

        if matches!(self.config.mode, ButtonGroupMode::Radio) && self.selected_index == Some(index)
        {
            config.button_type = ButtonType::Primary;
            config.variant = Some(ButtonVariant::Solid);
        }

        config
    }
}

#[cfg(test)]
mod tests;

#[path = "buttongroup/component_contract.rs"]
mod component_contract;
