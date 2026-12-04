//! 可搜索、按分类浏览的工具库；命令描述与命令面板共用，执行由宿主负责。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::{ComponentId, EventCtx, Point, Rect, UIRenderContext, UiEvent};
use crate::data_display::collection_scroll::{CollectionScrollbar, CollectionViewport};
use crate::data_entry::Input;
use crate::impl_component_layout_props;
use crate::navigation::CommandPaletteItem;
use std::collections::HashSet;

mod category;
mod content;
mod geometry;
mod groups;
pub use groups::{ToolGroupInfo, ToolGroupStyleChange};
mod interaction;
mod model;
mod rendering;
mod routing;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone)]
/// 通用工具库，只持有检索、浏览和输入瞬态，不持有领域对象。
pub struct CommandShelf {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    search: Input,
    items: Vec<CommandPaletteItem>,
    search_index: Vec<String>,
    active_commands: HashSet<String>,
    context: String,
    category: Option<String>,
    collapsed: HashSet<String>,
    offset: f32,
    scrollbar: CollectionScrollbar,
    content: std::cell::RefCell<content::ContentProjection>,
    source_revision: u64,
    style_revision: u64,
    active_revision: u64,
    collapsed_revision: u64,
    group_styles: std::collections::HashMap<String, crate::ToolbarGroupStyle>,
    group_style_change: Option<ToolGroupStyleChange>,
    pressed: Option<geometry::Hit>,
    hovered_category: Option<geometry::Hit>,
    completed_press: bool,
    invoked: Option<String>,
}

impl Component for CommandShelf {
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
    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        None
    }
    fn pointer_capture_registration(&self) -> Option<ComponentId> {
        Some(self.scrollbar.id)
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        self.refresh_content();
        visitor(&mut self.search);
        visitor(&mut self.content.get_mut().toolbar);
    }
    fn update_transform(&mut self, parent: &crate::core::transform::Transform2D) -> bool {
        let previous = self.transform.world_transform;
        let changed = self.transform.update_world_transform(parent);
        if self.transform.world_transform != previous {
            self.reset_category_interaction();
        }
        self.search
            .update_transform(&self.transform.world_transform);
        changed
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_shelf(ctx);
    }
    fn handle_captured_descendant_event(
        &mut self,
        ctx: &mut EventCtx,
        target: ComponentId,
        event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        if target == self.search.id() {
            self.clear_category_hover(ctx);
            self.content.get_mut().toolbar.clear_hover_state(ctx);
            if matches!(
                event,
                UiEvent::Text(_) | UiEvent::Ime(_) | UiEvent::Clipboard(_)
            ) {
                self.offset = 0.0;

                ctx.request_redraw();
            }
        }
        if target == self.content.get_mut().toolbar.focus_id() {
            self.consume_content_action(ctx);
        }
        propagation
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.handle_shelf_event(ctx, event)
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.cancel_header_press();
        self.scrollbar.cancel(ctx);
        self.content
            .get_mut()
            .toolbar
            .cancel_pointer_interaction(ctx);
        self.clear_hover_state(ctx);
    }
    fn clear_hover_state(&mut self, ctx: &mut EventCtx) {
        self.cancel_header_press();
        self.clear_category_hover(ctx);
        self.content.get_mut().toolbar.clear_hover_state(ctx);
    }
}

#[cfg(test)]
mod group_tests;

#[cfg(test)]
mod group_runtime_tests;

#[cfg(test)]
mod gesture_reflow_tests;

#[cfg(test)]
mod owner_tests;

#[cfg(test)]
mod header_controls_tests;

#[cfg(test)]
mod category_controls_tests;

#[cfg(test)]
mod category_boundary_tests;

#[cfg(test)]
mod category_gpu_tests;
