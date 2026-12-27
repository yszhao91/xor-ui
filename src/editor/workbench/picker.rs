//! 组件和对象模板的统一可搜索选择弹窗。

use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::{
    ComponentId, EventCtx, KeyCode, OverlayController, OverlayTransition, OverlayWindowController,
    Rect, RenderLayer, UIRenderContext, UiEvent, t,
};
use xor_ui::data_entry::{Input, InputConfig};
use xor_ui::impl_component_layout_props;

use super::EditorCatalogItem;

pub(super) mod catalog;
mod geometry;
mod rendering;
mod scrolling;
mod workflow;

const DIALOG_WIDTH: f32 = 680.0;
const DIALOG_HEIGHT: f32 = 500.0;
const ROW_HEIGHT: f32 = 54.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WorkbenchPickerKind {
    AddComponent,
    CreateObject,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct WorkbenchPickerResult {
    pub kind: WorkbenchPickerKind,
    pub item_id: String,
}

pub(super) struct WorkbenchPicker {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    open: bool,
    overlay: OverlayController,
    window: OverlayWindowController,
    kind: WorkbenchPickerKind,
    title: String,
    items: Vec<EditorCatalogItem>,
    visible: Vec<usize>,
    selected: usize,
    scroll_row: usize,
    scrollbar: crate::data_display::collection_scroll::CollectionScrollbar,
    search: Input,
    result: Option<WorkbenchPickerResult>,
}

impl WorkbenchPicker {
    pub(super) fn new() -> Self {
        let search =
            Input::new(InputConfig::new().placeholder(t("editor.picker_search_placeholder")));
        let mut overlay = OverlayController::new().modal(vec![search.id()]);
        let window = OverlayWindowController::new();
        overlay.set_owner(window.capture_id());
        let mut scrollbar = crate::data_display::collection_scroll::CollectionScrollbar::default();
        scrollbar.id = window.capture_id();
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (1.0, 1.0),
            open: false,
            overlay,
            window,
            kind: WorkbenchPickerKind::AddComponent,
            title: String::new(),
            items: Vec::new(),
            visible: Vec::new(),
            selected: 0,
            scroll_row: 0,
            scrollbar,
            search,
            result: None,
        }
    }

    pub(super) fn set_size(&mut self, width: f32, height: f32) {
        self.size = (width.max(1.0), height.max(1.0));
        self.configure_search();
    }

    pub(super) fn open(
        &mut self,
        kind: WorkbenchPickerKind,
        title: impl Into<String>,
        items: Vec<EditorCatalogItem>,
    ) {
        self.kind = kind;
        self.title = title.into();
        self.items = items;
        self.search.set_value("");
        self.result = None;
        self.open = true;
        self.window.reset_position();
        self.selected = 0;
        self.scroll_row = 0;
        self.rebuild_visible();
        self.configure_search();
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    pub(super) fn take_result(&mut self) -> Option<WorkbenchPickerResult> {
        self.result.take()
    }

    fn rebuild_visible(&mut self) {
        let query = self.search.value().trim().to_lowercase();
        self.visible = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                query.is_empty()
                    || item.label.to_lowercase().contains(&query)
                    || item.category.to_lowercase().contains(&query)
                    || item.description.to_lowercase().contains(&query)
                    || item
                        .keywords
                        .iter()
                        .any(|keyword| keyword.to_lowercase().contains(&query))
            })
            .map(|(index, _)| index)
            .collect();
        self.selected = self.selected.min(self.visible.len().saturating_sub(1));
        self.scroll_row = 0;
        self.keep_selected_visible();
    }

    fn confirm(&mut self, ctx: &mut EventCtx) -> EventPropagation {
        let Some(item) = self
            .visible
            .get(self.selected)
            .and_then(|index| self.items.get(*index))
            .filter(|item| item.enabled)
        else {
            return EventPropagation::Stop;
        };
        self.result = Some(WorkbenchPickerResult {
            kind: self.kind,
            item_id: item.id.clone(),
        });
        self.close(ctx)
    }

    /// 与文本弹窗一样按原输入 ID 分发生命周期，关闭后也要清除预编辑。
    pub(super) fn input_lifecycle(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        Component::handle_event(&mut self.search, ctx, event) == EventPropagation::Stop
    }

    fn release(&mut self, ctx: &mut EventCtx) {
        self.window.cancel_drag(ctx);
        self.scrollbar.cancel(ctx);
        ctx.release_pointer(
            ctx.captured_pointer()
                .filter(|id| *id == self.search.id())
                .unwrap_or(self.window.capture_id()),
        );
    }

    fn close(&mut self, ctx: &mut EventCtx) -> EventPropagation {
        self.release(ctx);
        self.overlay.close(ctx, &mut self.open);
        EventPropagation::Stop
    }
}

mod component;

#[cfg(test)]
mod scroll_tests;
