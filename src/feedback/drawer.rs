//! Drawer feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{ControlEventOutcome, ControlInteraction};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{EventCtx, OverlayController, OverlayTransition};
use crate::core::{Point, PointerPhase, Rect, RenderLayer, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_OVERLAY_WIDTH: f32 = 800.0;
const DEFAULT_OVERLAY_HEIGHT: f32 = 600.0;
const HEADER_HEIGHT: f32 = 56.0;
const CLOSE_SIZE: f32 = 24.0;
const CLOSE_HIT_SIZE: f32 = 32.0;
const PANEL_RADIUS: f32 = 0.0;

#[derive(Debug, Clone)]
pub struct DrawerConfig {
    pub title: String,
    pub visible: bool,
    pub placement: DrawerPlacement,
    pub width: f32,
    pub closable: bool,
    pub mask: bool,
    pub mask_closable: bool,
    pub keyboard: bool,
    pub content: Option<String>,
}

impl Default for DrawerConfig {
    fn default() -> Self {
        Self {
            title: String::new(),
            visible: false,
            placement: DrawerPlacement::Right,
            width: 378.0,
            closable: true,
            mask: true,
            mask_closable: true,
            keyboard: true,
            content: None,
        }
    }
}

impl DrawerConfig {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn placement(mut self, placement: DrawerPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    pub fn mask_closable(mut self, mask_closable: bool) -> Self {
        self.mask_closable = mask_closable;
        self
    }

    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.keyboard = keyboard;
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrawerPlacement {
    Top,
    Right,
    Bottom,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerAction {
    None,
    Close,
}

#[derive(Debug, Clone)]
pub struct Drawer {
    pub config: DrawerConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub last_action: DrawerAction,
    close_interaction: ControlInteraction,
    mask_rect: Option<Rect>,
    panel_rect: Option<Rect>,
    close_rect: Option<Rect>,
    overlay: OverlayController,
}

impl Default for Drawer {
    fn default() -> Self {
        Self::new(DrawerConfig::default())
    }
}

impl Drawer {
    pub fn new(config: DrawerConfig) -> Self {
        let overlay = OverlayController::new()
            .close_on_outside_click(config.mask_closable)
            .close_on_escape(config.keyboard)
            .modal(Vec::new());
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_OVERLAY_WIDTH, DEFAULT_OVERLAY_HEIGHT),
            last_action: DrawerAction::None,
            close_interaction: ControlInteraction::new(),
            mask_rect: None,
            panel_rect: None,
            close_rect: None,
            overlay,
        }
    }

    pub fn open(mut self, visible: bool) -> Self {
        self.config.visible = visible;
        self
    }

    pub fn visible(&self) -> bool {
        self.config.visible
    }

    pub fn show(&mut self) {
        self.config.visible = true;
        self.last_action = DrawerAction::None;
    }

    pub fn close(&mut self) {
        self.config.visible = false;
        self.last_action = DrawerAction::Close;
        self.close_interaction.reset_transient();
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.config.title = title.into();
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.config.content = Some(content.into());
        self
    }

    pub fn placement(mut self, placement: DrawerPlacement) -> Self {
        self.config.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.config.width = width;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn mask_closable(mut self, mask_closable: bool) -> Self {
        self.config.mask_closable = mask_closable;
        self.overlay = self.overlay.close_on_outside_click(mask_closable);
        self
    }

    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.config.keyboard = keyboard;
        self.overlay = self.overlay.close_on_escape(keyboard);
        self
    }

    pub fn close_hovered(&self) -> bool {
        self.close_interaction.hovered
    }

    fn panel_rect(&self) -> Rect {
        let thickness = self.config.width.max(0.0).min(self.size.0.max(self.size.1));
        match self.config.placement {
            DrawerPlacement::Left => Rect::new(0.0, 0.0, thickness.min(self.size.0), self.size.1),
            DrawerPlacement::Right => {
                let width = thickness.min(self.size.0);
                Rect::new(self.size.0 - width, 0.0, width, self.size.1)
            }
            DrawerPlacement::Top => Rect::new(0.0, 0.0, self.size.0, thickness.min(self.size.1)),
            DrawerPlacement::Bottom => {
                let height = thickness.min(self.size.1);
                Rect::new(0.0, self.size.1 - height, self.size.0, height)
            }
        }
    }

    fn close_rect_for_panel(&self, panel: Rect) -> Rect {
        Rect::new(
            panel.x + panel.width - CLOSE_HIT_SIZE - 16.0,
            panel.y + (HEADER_HEIGHT - CLOSE_HIT_SIZE) / 2.0,
            CLOSE_HIT_SIZE,
            CLOSE_HIT_SIZE,
        )
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform().event_point_to_local(event)
    }

    fn close_runtime(&mut self, ctx: &mut EventCtx) {
        self.config.visible = true;
        self.overlay.close(ctx, &mut self.config.visible);
        self.last_action = DrawerAction::Close;
        self.close_interaction.reset_transient();
    }

    fn update_cached_rects(&mut self) {
        if !self.config.visible {
            self.mask_rect = None;
            self.panel_rect = None;
            self.close_rect = None;
            return;
        }

        let panel = self.panel_rect();
        self.mask_rect = Some(Rect::new(0.0, 0.0, self.size.0, self.size.1));
        self.panel_rect = Some(panel);
        self.close_rect = self
            .config
            .closable
            .then(|| self.close_rect_for_panel(panel));
    }
}

#[cfg(test)]
mod tests;

#[path = "drawer/component_contract.rs"]
mod component_contract;
