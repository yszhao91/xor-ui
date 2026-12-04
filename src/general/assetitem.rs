//! # AssetPicker - 资源选择器
//!
//! 用于编辑器中选择和预览资源（图片、模型、音频等）

#[cfg(test)]
use crate::core::Point;
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::PointerPhase;
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::StyleProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Rect, UIRenderContext, UiEvent};
use crate::general::{StyledSurface, StyledText};
use crate::impl_component_layout_props;

mod types;
pub use types::{AssetItem, AssetPreview, AssetType};

#[derive(Debug, Clone)]
pub struct AssetItemViewConfig {
    pub item: AssetItem,
    pub selected: bool,
    pub compact: bool,
    pub show_metadata: bool,
    pub style: StyleProps,
    pub selected_style: StyleProps,
    pub hover_style: StyleProps,
    pub pressed_style: StyleProps,
    pub preview_style: StyleProps,
    pub compact_preview_style: StyleProps,
    pub type_label_style: StyleProps,
    pub name_style: StyleProps,
    pub metadata_style: StyleProps,
}

impl AssetItemViewConfig {
    pub fn new(item: AssetItem) -> Self {
        Self {
            item,
            selected: false,
            compact: false,
            show_metadata: true,
            style: StyleProps::new(),
            selected_style: StyleProps::new(),
            hover_style: StyleProps::new(),
            pressed_style: StyleProps::new(),
            preview_style: StyleProps::new(),
            compact_preview_style: StyleProps::new(),
            type_label_style: StyleProps::new(),
            name_style: StyleProps::new(),
            metadata_style: StyleProps::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AssetItemView {
    pub config: AssetItemViewConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    hovered: bool,
    pressed: bool,
    clicked: bool,
}

impl AssetItemView {
    pub fn new(item: AssetItem) -> Self {
        Self::with_config(AssetItemViewConfig::new(item))
    }

    pub fn with_config(config: AssetItemViewConfig) -> Self {
        let size = if config.compact {
            (220.0, 52.0)
        } else {
            (132.0, 132.0)
        };

        Self {
            config,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size,
            hovered: false,
            pressed: false,
            clicked: false,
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

    pub fn selected(mut self, selected: bool) -> Self {
        self.config.selected = selected;
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.config.compact = compact;
        if compact {
            self.size = (self.size.0.max(180.0), 52.0);
        }
        self
    }

    pub fn show_metadata(mut self, show_metadata: bool) -> Self {
        self.config.show_metadata = show_metadata;
        self
    }

    pub fn style(mut self, style: StyleProps) -> Self {
        self.config.style = self.config.style.merge(style);
        self
    }

    pub fn selected_style(mut self, style: StyleProps) -> Self {
        self.config.selected_style = self.config.selected_style.merge(style);
        self
    }

    pub fn hover_style(mut self, style: StyleProps) -> Self {
        self.config.hover_style = self.config.hover_style.merge(style);
        self
    }

    pub fn pressed_style(mut self, style: StyleProps) -> Self {
        self.config.pressed_style = self.config.pressed_style.merge(style);
        self
    }

    pub fn preview_style(mut self, style: StyleProps) -> Self {
        self.config.preview_style = self.config.preview_style.merge(style);
        self
    }

    pub fn compact_preview_style(mut self, style: StyleProps) -> Self {
        self.config.compact_preview_style = self.config.compact_preview_style.merge(style);
        self
    }

    pub fn type_label_style(mut self, style: StyleProps) -> Self {
        self.config.type_label_style = self.config.type_label_style.merge(style);
        self
    }

    pub fn name_style(mut self, style: StyleProps) -> Self {
        self.config.name_style = self.config.name_style.merge(style);
        self
    }

    pub fn metadata_style(mut self, style: StyleProps) -> Self {
        self.config.metadata_style = self.config.metadata_style.merge(style);
        self
    }

    pub fn item(&self) -> &AssetItem {
        &self.config.item
    }

    pub fn item_id(&self) -> &str {
        &self.config.item.id
    }

    pub fn set_selected(&mut self, selected: bool) {
        self.config.selected = selected;
    }

    pub fn is_selected(&self) -> bool {
        self.config.selected
    }

    pub fn is_hovered(&self) -> bool {
        self.hovered
    }

    /// 恢复宿主持久化的悬停状态，避免虚拟化列表重建后闪烁。
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn was_clicked(&self) -> bool {
        self.clicked
    }

    pub fn take_clicked(&mut self) -> bool {
        let clicked = self.clicked;
        self.clicked = false;
        clicked
    }

    fn contains_event_point(&self, event: &UiEvent) -> bool {
        self.transform
            .event_point_to_local(event)
            .is_some_and(|local| self.local_bounds().contains(local))
    }
}

mod rendering;

impl Component for AssetItemView {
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
        let bounds = self.local_bounds();
        ctx.push_clip(bounds);
        let mut surface = StyledSurface::from_rect(bounds).style(self.card_style());
        Component::render(&mut surface, ctx);

        if self.config.compact {
            self.render_compact(ctx);
        } else {
            self.render_grid(ctx);
        }
        ctx.pop_clip();
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.hovered = self.contains_event_point(event);
                if self.hovered {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                if self.contains_event_point(event) {
                    self.pressed = true;
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                let inside = self.contains_event_point(event);
                if self.pressed && inside {
                    self.clicked = true;
                    self.pressed = false;
                    EventPropagation::Stop
                } else {
                    self.pressed = false;
                    EventPropagation::Continue
                }
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if self.contains_event_point(event) {
                    self.clicked = true;
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
                self.pressed = false;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}

#[cfg(test)]
mod tests;
