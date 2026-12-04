use super::{
    AssetPickerRequest, InspectorComponent, InspectorDocument, InspectorSession, InspectorValue,
};
use crate::general::StyledSurface;
use crate::{
    AssetReference, Component, ComponentTransform, EventCtx, EventPropagation, Input, InputConfig,
    KeyCode, LayoutProps, Point, PointerPhase, PropertyGrid, PropertyGridAction,
    PropertyGridConfig, PropertyGridItem, PropertyGridSection, PropertyGridValue, Rect,
    SemanticIcon, StyleProps, UIRenderContext, UiEvent, current_theme, impl_component_layout_props,
    t,
};

#[path = "component/actions.rs"]
mod actions;
#[path = "component/focus.rs"]
mod focus;
#[path = "component/grid.rs"]
mod grid;
#[path = "component/lifecycle.rs"]
mod lifecycle;
#[path = "component/runtime.rs"]
mod runtime;
#[path = "component/settings.rs"]
mod settings;
#[path = "component/toolbar.rs"]
mod toolbar;
use toolbar::draw_tool_button;

#[cfg(test)]
#[path = "component/color_runtime_tests.rs"]
mod color_runtime_tests;
#[cfg(test)]
#[path = "component/first_pointer_runtime_tests.rs"]
mod first_pointer_runtime_tests;
#[cfg(test)]
#[path = "component/preview_tests.rs"]
mod preview_tests;
#[cfg(test)]
#[path = "component/select_runtime_tests.rs"]
mod select_runtime_tests;

const TOOLBAR_HEIGHT: f32 = 46.0;
const TOOLBAR_PADDING: f32 = 8.0;
const TOOL_BUTTON_SIZE: f32 = 30.0;
const TOOL_BUTTON_GAP: f32 = 6.0;

/// Professional editor Inspector composed from the canonical [`PropertyGrid`]
/// and [`Input`] implementations.
///
/// The component owns only editor-specific orchestration: search, history and
/// component commands. Property rows, field editing, IME, clipboard behavior,
/// scrolling, reset affordances and section actions remain implemented exactly
/// once by `PropertyGrid`.
#[derive(Debug, Clone)]
pub struct EditorInspector {
    transform: ComponentTransform,
    pub layout_props: LayoutProps,
    size: (f32, f32),
    label_width: Option<f32>,
    session: InspectorSession,
    search: Input,
    grid: PropertyGrid,
    changed: bool,
    last_command: Option<String>,
}

impl EditorInspector {
    pub fn new(session: InspectorSession) -> Self {
        let size = (320.0, 640.0);
        let search = Input::new(InputConfig::new().placeholder(format!("{}…", t("common.search"))))
            .position(TOOLBAR_PADDING, TOOLBAR_PADDING)
            .size(Self::search_width(size.0), TOOL_BUTTON_SIZE);
        let grid = Self::grid_from_document(session.document(), "", size, 0.0);
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size,
            label_width: None,
            session,
            search,
            grid,
            changed: false,
            last_command: None,
        }
    }

    pub fn session(&self) -> &InspectorSession {
        &self.session
    }

    pub fn replace_session(&mut self, session: InspectorSession) {
        self.session = session;
        self.rebuild_grid();
    }

    /// 刷新宿主权威文档但保留 Inspector 的撤销重做历史。
    pub fn synchronize_documents(&mut self, documents: Vec<InspectorDocument>) -> bool {
        if !self.session.synchronize_selection(documents) {
            return false;
        }
        self.rebuild_grid();
        true
    }

    pub fn property_grid(&self) -> &PropertyGrid {
        &self.grid
    }

    /// 返回指定属性字段在 EditorInspector 局部坐标系中的矩形。
    ///
    /// 调用方无需了解搜索工具区和内部 PropertyGrid 的相对布局。
    pub fn property_field_rect(&self, property_key: &str) -> Option<Rect> {
        let mut rect = self.grid.property_field_rect(property_key)?;
        rect.y += TOOLBAR_HEIGHT;
        Some(rect)
    }

    /// 返回指定属性字段的世界坐标矩形。
    ///
    /// 宿主必须先完成 Inspector 的尺寸配置和变换更新。
    pub fn property_field_world_rect(&self, property_key: &str) -> Option<Rect> {
        self.grid
            .property_field_rect(property_key)
            .map(|rect| self.grid.transform.local_rect_to_world(rect))
    }

    pub fn value(&self, property_key: &str) -> Option<&InspectorValue> {
        self.session
            .document()
            .components
            .iter()
            .flat_map(|component| component.properties.iter())
            .find(|property| property.id == property_key)
            .map(|property| &property.value)
    }

    pub fn component_count(&self) -> usize {
        self.session.document().components.len()
    }

    pub fn selection_count(&self) -> usize {
        self.session.selection_count()
    }

    pub(crate) fn text_input_is_active(&self) -> bool {
        self.search.focused || self.grid.is_editing_text_field() || self.property_popup_is_open()
    }

    /// 通过 Inspector 统一事务路径写入一个类型化属性值。
    pub fn assign_value(
        &mut self,
        component_id: &str,
        property_id: &str,
        value: InspectorValue,
    ) -> bool {
        let changed = self.session.set_value(component_id, property_id, value);
        if changed {
            self.changed = true;
            self.last_command = Some(format!("property/{component_id}/{property_id}"));
            self.rebuild_grid();
        }
        changed
    }

    /// Applies a host-selected asset through the same batch/history path as
    /// every other property edit.
    pub fn assign_asset(
        &mut self,
        component_id: &str,
        property_id: &str,
        reference: AssetReference,
    ) -> bool {
        let changed = self.session.set_value(
            component_id,
            property_id,
            PropertyGridValue::Asset(reference.clone()),
        );
        if changed {
            self.changed = true;
            self.last_command = Some(format!(
                "asset/{component_id}/{property_id}={}",
                reference.id.as_deref().unwrap_or("none")
            ));
            self.rebuild_grid();
        }
        changed
    }

    pub fn add_component(&mut self, component: InspectorComponent) -> bool {
        let component_id = component.id.clone();
        let changed = self.session.add_component(component);
        if changed {
            self.changed = true;
            self.last_command = Some(format!("section/{component_id}/add"));
            self.rebuild_grid();
        }
        changed
    }

    pub fn query(&self) -> &str {
        self.search.value()
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        let query = query.into();
        self.search.set_value(query.clone());
        self.grid.set_query(query);
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.size = (width.max(1.0), height.max(1.0));
        self.search.size = (
            if self.grid.settings.is_some() {
                (self.size.0 - 16.).max(44.)
            } else {
                Self::search_width(self.size.0)
            },
            TOOL_BUTTON_SIZE,
        );
        self.grid.size = (self.size.0, (self.size.1 - TOOLBAR_HEIGHT).max(1.0));
        self.grid.set_scroll_offset(self.grid.scroll_offset());
    }

    pub fn scroll_offset(&self) -> f32 {
        self.grid.scroll_offset()
    }

    pub fn last_error(&self) -> Option<&str> {
        self.grid.last_error()
    }

    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    pub fn take_last_command(&mut self) -> Option<String> {
        self.last_command.take()
    }

    fn toolbar_button_at(&self, point: Point) -> Option<SemanticIcon> {
        if self.grid.settings.is_some() {
            return None;
        }
        if self.undo_rect().contains(point) {
            Some(SemanticIcon::Undo)
        } else if self.redo_rect().contains(point) {
            Some(SemanticIcon::Redo)
        } else {
            None
        }
    }
}
