//! EditorWorkbench 的统一 Component 生命周期实现。

use super::*;
mod children;
mod dispatch;
mod events;
mod focus;
mod rendering;
mod timing;

impl Component for EditorWorkbench {
    impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn pointer_capture_registration(&self) -> Option<xor_ui::core::ComponentId> {
        self.host_published.then_some(self.component_id)
    }

    fn focus_registration(&self) -> Option<crate::core::FocusRegistration> {
        self.host_published
            .then(|| self.browser_focus_registration())
            .flatten()
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut xor_ui::core::EventCtx) {
        if !self.host_published {
            return;
        }
        self.consume_document_close_action(ctx);
        self.with_state(|s| {
            s.ai_completion_press
                .reconcile_focus(self.component_id, ctx.focused())
        });
        self.reconcile_tool_scroll(ctx);
        self.configure_scm_actions(Some(ctx));
        self.reconcile_panel_hover(ctx);
        self.reconcile_project_file_tooltip(ctx);
        self.reconcile_ai_action_hover(ctx, None);
        self.synchronize_file_inspector();
        if self.visible_menu_open() || self.context_menu.is_open() {
            // 键盘打开覆盖层也必须撤销背景提示，不能等下一次鼠标移动。
            self.clear_hover_state(ctx);
        }
        if self.ai_panel_rect().is_none() {
            self.close_ai_controls(ctx);
        }
        self.reconcile_toolbar_hover(ctx, None);
        self.reconcile_asset_picker(ctx);
        if self.with_state(|state| state.refresh_asset_directory()) {
            ctx.request_redraw();
        }
        if ctx.was_overlay_closed(self.menu.overlay_id()) {
            self.with_state(|state| state.open_menu = None);
        }
        if !self.context_menu.is_open() {
            self.context_target = None;
        }
        self.activate_pending_inspector_edit(ctx);
        self.reconcile_project_inline(ctx);
    }

    fn cancel_pointer_interaction(&mut self, ctx: &mut xor_ui::core::EventCtx) {
        if !self.host_published {
            return;
        }
        self.cancel_menu_edit_source();
        if self.clear_project_file_tooltip() {
            ctx.request_redraw();
        }
        self.toolbar.cancel_pointer_interaction(ctx);
        self.sidebar_toolbar.cancel_pointer_interaction(ctx);
        self.sidebar_tabs.cancel_pointer_interaction(ctx);
        self.window_chrome.cancel_pointer_interaction(ctx);
        self.close_ai_controls(ctx);
        self.scene_navigation_active = false;
        let ai_drag = self.cancel_owned_ai_interactions(ctx);
        let tool_drag = self.cancel_owned_tool_scroll(ctx);
        self.clear_owned_scm_actions(ctx);
        let panel_hover = self.clear_owned_panel_hover(ctx);
        let had_drag = self.with_state(|state| {
            let explorer_press = state.project_browser.chrome.cancel_pending_press();
            let asset_drag = state.asset_drag.take().is_some();
            let hierarchy_drag = state.hierarchy_drag.take().is_some();
            let row_drag = state.row_scroll_drag.take().is_some();
            let collection_drag = state.collection_scroll_drag.take().is_some();
            let toolbar_hover = state.hovered_toolbar_key.take().is_some();
            asset_drag
                || hierarchy_drag
                || tool_drag
                || row_drag
                || collection_drag
                || toolbar_hover
                || explorer_press
        });
        let dock_changed = self.dock_layout.cancel_active_drag();
        let context_changed = self.context_pointer.take().is_some();
        if had_drag || ai_drag || panel_hover || dock_changed || context_changed {
            ctx.release_pointer(self.component_id);
            ctx.request_redraw();
        }
    }

    fn clear_hover_state(&mut self, ctx: &mut xor_ui::core::EventCtx) {
        if !self.host_published {
            return;
        }
        let completion_press = self.cancel_owned_ai_completion_presses();
        self.clear_owned_ai_action_hover(ctx);
        self.clear_owned_scm_actions(ctx);
        self.toolbar.clear_hover_state(ctx);
        self.sidebar_toolbar.clear_hover_state(ctx);
        self.sidebar_tabs.clear_hover_state(ctx);
        self.window_chrome.clear_hover_state(ctx);
        self.titlebar_commands.clear_hover_state(ctx);
        let panel_hover = self.clear_owned_panel_hover(ctx);
        let owns_file_hover = self.owns_project_file_hover();
        let changed = self.with_state(|state| {
            let toolbar = state.hovered_toolbar_key.take().is_some();
            let browser = (owns_file_hover && state.project_browser.hovered.take().is_some())
                | state.project_browser.action_hover.take().is_some()
                | state.project_browser.chrome.hovered.take().is_some();
            toolbar || browser
        });
        let file_tooltip = self.clear_project_file_tooltip();
        if changed || panel_hover || completion_press || file_tooltip {
            ctx.request_redraw();
        }
    }

    fn handle_captured_descendant_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        target: xor_ui::core::ComponentId,
        event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        if !self.host_published {
            return propagation;
        }
        if self.consume_document_close_action(ctx) {
            return EventPropagation::Stop;
        }
        self.reconcile_ai_action_hover(ctx, Some(event));
        // 捕获正文仍通过原父级选择算法处理；该表面拥有独立捕获ID。
        self.consume_dock_header_commands(ctx);
        if target == self.read_state(|s| s.output_log.edit_target_id())
            && self.dispatch_output_log_selection(ctx, event)
        {
            return EventPropagation::Stop;
        }
        self.reconcile_toolbar_hover(ctx, Some(event));
        self.reconcile_asset_picker(ctx);
        self.consume_tool_shelf_action(ctx);
        let canvas_id = self.with_scene_canvas_mut(|canvas| canvas.component_id());
        // 原Runtime已交Canvas的捕获事件仍须经过同一次键政策，禁止重复派发Down/Up。
        if target == canvas_id && self.dispatch_tool_secondary(ctx, event, true) {
            return EventPropagation::Stop;
        }
        if target == canvas_id
            && event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
            && let Some(local_event) = self.event_to_local(event)
            && let Some(scene_rect) = self
                .dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find_map(|(panel_id, panel_rect)| {
                    (panel_id == "scene").then(|| Self::dock_content_rect(panel_rect))
                })
        {
            self.select_scene_entity_at(&local_event, scene_rect);
        }

        let changed = self.with_state(|state| {
            let entity_id = state.selected_entity_id.clone();
            let inspector = state.selected_inspector_mut();
            if !inspector.take_changed() {
                return false;
            }
            let command = inspector
                .take_last_command()
                .unwrap_or_else(|| "property_update".to_string());
            state.mark_inspector_update(command.clone());
            state.record_console_command(format!("inspector:{entity_id}/{command}"));
            true
        });
        if changed {
            ctx.request_redraw();
        }
        propagation
    }

    fn layout(&mut self) {
        if !self.host_published {
            return;
        }
        let mut timing = timing::begin("layout");
        self.synchronize_document_tabs();
        timing.checkpoint("documents");
        self.dock_layout.set_bounds(self.dock_bounds());
        self.dock_layout.layout();
        timing.checkpoint("dock");
        self.picker.set_size(self.size.0, self.size.1);
        self.asset_picker.set_viewport(self.size.0, self.size.1);
        self.prompt_dialog.set_size(self.size.0, self.size.1);
        self.configure_command_palette();
        timing.checkpoint("dialogs");
        self.synchronize_menu_model();
        timing.checkpoint("menu");
        self.synchronize_toolbar_model();
        timing.checkpoint("toolbar");
    }

    fn update_transform(&mut self, parent_world: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent_world);
        if changed {
            self.dock_layout.layout();
            self.dock_layout
                .update_transform(&self.transform.world_transform);
            self.menu.update_transform(&self.transform.world_transform);
            self.toolbar
                .update_transform(&self.transform.world_transform);
            self.context_menu
                .update_transform(&self.transform.world_transform);
            self.command_palette
                .update_transform(&self.transform.world_transform);
            self.picker
                .update_transform(&self.transform.world_transform);
            self.asset_picker
                .update_transform(&self.transform.world_transform);
            self.prompt_dialog
                .update_transform(&self.transform.world_transform);
            self.document_close_dialog
                .update_transform(&self.transform.world_transform);
        }
        changed
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        if !self.host_published {
            return;
        }
        self.render_workbench_content(ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.host_published {
            return EventPropagation::Continue;
        }
        self.dispatch_workbench_event(ctx, event)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn handles_tab_navigation(&self) -> bool {
        if !self.host_published {
            return false;
        }
        self.read_state(|s| {
            s.chat_editors.values().any(|v| {
                v.input.focused
                    && v.composer.trigger.is_some()
                    && v.composer.dismissed != v.composer.trigger
                    && !v.composer.candidates.is_empty()
            })
        }) || self.ai_panel_rect().is_some()
            && self.read_state(|state| {
                state.ai_input.focused
                    && state.ai_composer.trigger.is_some()
                    && state.ai_composer.dismissed != state.ai_composer.trigger
                    && !state.ai_composer.candidates.is_empty()
            })
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if !self.host_published {
            return;
        }
        self.visit_workbench_children(visitor);
    }
}
