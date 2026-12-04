//! Dropdown 只拥有触发器与已提交结果；菜单树、层序和生命周期复用 ContextMenu。
use crate::{
    Component, ComponentId, ComponentTransform, ContextMenu, ContextMenuConfig, ContextMenuItem,
    EventCtx, EventPropagation, KeyCode, LayoutProps, Point, PointerButton, PointerPhase, Rect,
    SemanticIcon, UIRenderContext, UiEvent, impl_component_layout_props,
};

mod component;
mod interaction;
mod model;
mod popup;
pub use model::{DropdownConfig, DropdownItem, DropdownPlacement, DropdownTrigger};
#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod tests;

/// 带菜单的触发按钮；外部仍通过原 DropdownItem 数据与 clicked_key 消费命令。
#[derive(Debug, Clone)]
pub struct Dropdown {
    pub config: DropdownConfig,
    pub label: String,
    pub items: Vec<DropdownItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    component_id: ComponentId,
    trigger_hovered: bool,
    focused: bool,
    selected_key: Option<String>,
    popup: ContextMenu,
}

impl Dropdown {
    pub fn new(label: impl Into<String>, items: Vec<DropdownItem>) -> Self {
        Self::with_config(label, items, DropdownConfig::default())
    }
    pub fn with_config(
        label: impl Into<String>,
        items: Vec<DropdownItem>,
        config: DropdownConfig,
    ) -> Self {
        Self {
            config,
            label: label.into(),
            items,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (136.0, 32.0),
            component_id: ComponentId::new_v4(),
            trigger_hovered: false,
            focused: false,
            selected_key: None,
            popup: ContextMenu::with_config(
                Vec::new(),
                ContextMenuConfig {
                    trigger_on_right_click: false,
                    ..Default::default()
                },
            ),
        }
    }
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }
    pub fn trigger(mut self, trigger: DropdownTrigger) -> Self {
        self.config.trigger = trigger;
        self
    }
    pub fn placement(mut self, placement: DropdownPlacement) -> Self {
        self.config.placement = placement;
        self
    }
    pub fn menu_width(mut self, width: f32) -> Self {
        self.config.menu_width = width;
        self
    }
    pub fn set_open(&mut self, open: bool) {
        self.sync_popup();
        if open {
            self.open_popup();
        } else {
            self.popup.set_open(false);
        }
    }
    pub fn is_open(&self) -> bool {
        self.popup.is_open()
    }
    pub fn selected_key(&self) -> Option<&str> {
        self.selected_key.as_deref()
    }
    pub fn clicked_key(&self) -> Option<&str> {
        self.popup.clicked_key()
    }
    pub fn take_clicked_key(&mut self) -> Option<String> {
        self.popup.take_clicked_key()
    }
    fn trigger_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
}
