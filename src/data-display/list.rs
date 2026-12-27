//! List data display component.

use super::collection_scroll::CollectionViewport;
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{Size, TextAlign, TextBaseline, current_theme};
use crate::core::{Point, PointerPhase, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;

const DEFAULT_WIDTH: f32 = 360.0;
const EMPTY_HEIGHT: f32 = 96.0;
const PADDING_X: f32 = 16.0;
const AVATAR_SIZE: f32 = 28.0;
const AVATAR_GAP: f32 = 12.0;

#[derive(Debug, Clone)]
pub struct ListConfig {
    pub bordered: bool,
    pub size: Size,
}

impl Default for ListConfig {
    fn default() -> Self {
        Self {
            bordered: false,
            size: Size::Middle,
        }
    }
}

impl ListConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

#[derive(Debug, Clone)]
pub struct List {
    pub config: ListConfig,
    pub items: Vec<ListItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub width: f32,
    hovered_key: Option<String>,
    selected_key: Option<String>,
    viewport_height: Option<f32>,
    scroll_offset: f32,
    focus: super::collection_navigation::CollectionFocus,
    scrollbar: super::collection_scroll::CollectionScrollbar,
}

impl Default for List {
    fn default() -> Self {
        Self::new(ListConfig::default())
    }
}

impl List {
    pub fn new(config: ListConfig) -> Self {
        Self {
            config,
            items: Vec::new(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            width: DEFAULT_WIDTH,
            hovered_key: None,
            selected_key: None,
            viewport_height: None,
            scroll_offset: 0.0,
            focus: Default::default(),
            scrollbar: Default::default(),
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.config.bordered = bordered;
        self
    }

    pub fn size_variant(mut self, size: Size) -> Self {
        self.config.size = size;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ListItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: ListItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected_key(&self) -> Option<&str> {
        self.selected_key.as_deref()
    }

    pub fn hovered_key(&self) -> Option<&str> {
        self.hovered_key.as_deref()
    }

    pub fn row_height(&self) -> f32 {
        match self.config.size {
            Size::Small => 42.0,
            Size::Middle => 56.0,
            Size::Large => 68.0,
        }
    }

    fn natural_height(&self) -> f32 {
        if self.items.is_empty() {
            EMPTY_HEIGHT
        } else {
            self.row_height() * self.items.len() as f32
        }
    }

    fn item_at(&self, point: Point) -> Option<usize> {
        if point.x < 0.0
            || point.x > self.width
            || point.y < 0.0
            || point.y > self.viewport_height()
        {
            return None;
        }
        let index = ((point.y + self.scroll_offset) / self.row_height()).floor() as usize;
        (index < self.items.len()).then_some(index)
    }

    fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform().event_point_to_local(event)
    }
}

#[path = "list/component.rs"]
mod component;
#[path = "list/model.rs"]
mod model;
#[path = "list/render.rs"]
mod render;
pub use model::*;
#[cfg(test)]
#[path = "list/tests.rs"]
mod tests;
impl List {
    /// 指定集合视口，内容溢出时默认可滚动；自然高度模式由外层容器负责。
    pub fn height(mut self, height: f32) -> Self {
        self.viewport_height = Some(height.max(0.0));
        self
    }
    fn viewport_height(&self) -> f32 {
        self.viewport_height
            .or(self.layout_props.max_height)
            .unwrap_or(self.natural_height())
    }
    fn scroll_event(&mut self, ctx: &mut crate::core::EventCtx, event: &UiEvent) -> bool {
        let height = self.viewport_height();
        let content = self.natural_height();
        let step = self.row_height();
        self.scrollbar.handle(
            &self.transform,
            CollectionViewport {
                bounds: Rect::new(0.0, 0.0, self.width, height),
                content_height: content,
                wheel_step: step,
            },
            &mut self.scroll_offset,
            ctx,
            event,
        )
    }
}
