//! 工作台与选择弹窗之间的领域命令映射。

use serde_json::json;

use super::catalog::append_menu_commands;
use super::*;
use crate::editor::workbench::{EditorAction, EditorWorkbench, EditorWorkbenchCommand};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn open_component_picker(&mut self, ctx: &mut EventCtx) {
        let items = self.read_state(|state| state.component_catalog.items.clone());
        self.picker.open(
            WorkbenchPickerKind::AddComponent,
            t("editor.add_component"),
            items,
        );
        self.picker
            .update_transform(&self.transform.world_transform);
        self.picker.reconcile_runtime_state(ctx);
        ctx.request_redraw();
    }

    pub(in crate::editor::workbench) fn open_object_picker(&mut self, ctx: &mut EventCtx) {
        // 宿主未声明创建协议时，任何入口都不能打开会提交空命令的选择器。
        if self.profile.interaction.create_object_command.is_empty() {
            return;
        }
        let items = self.read_state(|state| state.object_catalog.items.clone());
        self.picker.open(
            WorkbenchPickerKind::CreateObject,
            t("editor.create_object"),
            items,
        );
        self.picker
            .update_transform(&self.transform.world_transform);
        self.picker.reconcile_runtime_state(ctx);
        ctx.request_redraw();
    }

    pub(in crate::editor::workbench) fn open_command_picker(&mut self, ctx: &mut EventCtx) {
        self.capture_palette_file_source(ctx);
        let mut items = Vec::new();
        let mut menus = self.editor_menu_items();
        self.project_edit_items_for_focus(&mut menus, ctx.focused());
        let mode = self.read_state(|state| state.scene_edit_modes.active().as_str().to_owned());
        for parent in menus {
            append_menu_commands(
                &mut items,
                &parent.label,
                &parent.key,
                &parent.children,
                self.profile.interaction.shortcuts,
                &mode,
            );
        }
        if let Some((_, contributed)) = self.read_state(|s| s.document_tools.clone()) {
            items.extend(contributed);
        }
        self.command_palette.set_items(items);
        self.configure_command_palette();
        self.command_palette.open();
        self.command_palette
            .update_transform(&self.transform.world_transform);
        self.command_palette.reconcile_runtime_state(ctx);
        // 新模态接管输入时立即清除背景工具栏提示，不能等下一次指针移动。
        self.reconcile_toolbar_hover(ctx, None);
        ctx.request_redraw();
    }

    pub(in crate::editor::workbench) fn configure_command_palette(&mut self) {
        let width = (self.size.0 - 32.0).clamp(280.0, 640.0);
        self.command_palette.config.width = width;
        self.command_palette
            .transform
            .set_position((self.size.0 - width) * 0.5, 64.0);
    }

    pub(in crate::editor::workbench) fn dispatch_command_palette_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.command_palette.is_open() {
            return EventPropagation::Continue;
        }
        let propagation = Component::handle_event(&mut self.command_palette, ctx, event);
        if let Some(action_id) = self.command_palette.take_invoked_action() {
            if let Some(command) = crate::core::EditCommand::from_key(&action_id) {
                ctx.edit_after_overlay_close(self.command_palette.overlay_id(), command);
            } else {
                self.apply_menu_result(ctx, Some(action_id), None);
            }
            return EventPropagation::Stop;
        }
        if self.command_palette.is_open() {
            EventPropagation::Stop
        } else {
            self.cancel_palette_file_source();
            propagation
        }
    }

    pub(in crate::editor::workbench) fn dispatch_picker_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.picker.is_open() {
            return EventPropagation::Continue;
        }
        let propagation = Component::handle_event(&mut self.picker, ctx, event);
        if self.consume_picker_result(ctx) {
            return EventPropagation::Stop;
        }
        propagation
    }

    /// 普通派发和指针捕获回传只消费一次同一结果。
    pub(in crate::editor::workbench) fn consume_picker_result(
        &mut self,
        ctx: &mut EventCtx,
    ) -> bool {
        if let Some(result) = self.picker.take_result() {
            let selected_entity = self.selected_entity_id();
            let command = match result.kind {
                WorkbenchPickerKind::AddComponent => {
                    EditorWorkbenchCommand::new("inspector/add_component").with_payload(
                        json!({
                            "component_id": result.item_id,
                            "entity_ids": [selected_entity],
                        })
                        .to_string(),
                    )
                }
                WorkbenchPickerKind::CreateObject => {
                    let command = self.profile.interaction.create_object_command;
                    EditorWorkbenchCommand::new(command).with_payload(
                        json!({
                            "template_id": result.item_id,
                            "parent_id": selected_entity,
                        })
                        .to_string(),
                    )
                }
            };
            self.dispatch_action(EditorAction::QueueHostCommand(command));
            ctx.request_redraw();
            return true;
        }
        false
    }
}
