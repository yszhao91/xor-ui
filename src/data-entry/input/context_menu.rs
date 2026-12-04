//! 原 ContextMenu 与 Input 编辑语义装配；不新增弹层、剪贴板或撤销所有者。
use super::*;
use crate::{ContextMenu, ContextMenuConfig, ContextMenuItem, EventCtx, PointerButton};

impl Input {
    pub(super) fn edit_menu_state(&self) -> crate::core::TextEditState {
        let enabled = !self.config.disabled && self.ime_state.preedit.is_none();
        let editable = enabled && !self.config.read_only;
        let selected = enabled
            && self.selection_range.is_some()
            && self.config.input_type != InputType::Password;
        crate::core::TextEditState {
            undo: editable && self.can_undo_text(),
            redo: editable && self.can_redo_text(),
            cut: editable && selected,
            copy: selected,
            paste: editable,
            select_all: enabled && !self.config.value.is_empty(),
            delete: editable
                && (self.selection_range.is_some()
                    || self.cursor_position < self.text_graphemes.len()),
        }
    }
    pub(crate) fn text_context_menu_is_open(&self) -> bool {
        self.context_menu
            .as_ref()
            .is_some_and(|menu| menu.is_open())
    }
    pub(crate) fn text_context_menu_contains_world_point(&self, point: crate::Point) -> bool {
        self.context_menu
            .as_ref()
            .is_some_and(|menu| menu.popup_contains_world_point(point))
    }

    fn text_context_items(&self) -> Vec<ContextMenuItem> {
        let state = self.edit_menu_state();
        let item = |key: &str, label: &str, shortcut: &str, available: bool| {
            let icon = match key {
                "undo" => Some(crate::SemanticIcon::Undo),
                "redo" => Some(crate::SemanticIcon::Redo),
                "cut" => Some(crate::SemanticIcon::Cut),
                "copy" => Some(crate::SemanticIcon::Copy),
                "paste" => Some(crate::SemanticIcon::Paste),
                "select_all" => Some(crate::SemanticIcon::SelectAll),
                _ => None,
            };
            let mut item = ContextMenuItem::new(key, crate::t(label))
                .shortcut(shortcut)
                .disabled(!available);
            item.icon = icon;
            item
        };
        vec![
            item("undo", "input.undo", "Ctrl+Z", state.undo),
            item("redo", "input.redo", "Ctrl+Y", state.redo),
            ContextMenuItem::separator(),
            item("cut", "input.cut", "Ctrl+X", state.cut),
            item("copy", "input.copy", "Ctrl+C", state.copy),
            item("paste", "input.paste", "Ctrl+V", state.paste),
            ContextMenuItem::separator(),
            item("select_all", "input.select_all", "Ctrl+A", state.select_all),
        ]
    }

    pub(super) fn handle_text_context_menu(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let trigger = event.is_pointer_button_event(PointerPhase::Down, PointerButton::Right)
            || event.is_pointer_button_event(PointerPhase::Click, PointerButton::Right);
        if trigger
            && !self.config.disabled
            && let Some(local) = self.transform.event_point_to_local(event)
            && self.local_bounds().contains(local)
        {
            let items = self.text_context_items();
            let menu = self.context_menu.get_or_insert_with(|| {
                Box::new(ContextMenu::with_config(
                    Vec::new(),
                    ContextMenuConfig {
                        trigger_on_right_click: false,
                        ..Default::default()
                    },
                ))
            });
            menu.items = items;
            menu.update_transform(&self.transform.world_transform);
            menu.open_at(local);
            menu.reconcile_runtime_state(ctx);
            // 右键保留原选区/光标，菜单关闭后仍是同一个输入会话。
            self.focused = true;
            self.state = InputState::Focus;
            self.history.break_group();
            ctx.request_focus(self.component_id);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if !self.text_context_menu_is_open() {
            return EventPropagation::Continue;
        }
        let items = self.text_context_items();
        let Some(menu) = self.context_menu.as_mut() else {
            return EventPropagation::Continue;
        };
        menu.items = items;
        menu.update_transform(&self.transform.world_transform);
        let propagation = Component::handle_event(menu.as_mut(), ctx, event);
        if let Some(command) = menu.take_clicked_key() {
            let event = match command.as_str() {
                "copy" => UiEvent::Clipboard(ClipboardEvent::Copy),
                "cut" => UiEvent::Clipboard(ClipboardEvent::Cut),
                "paste" => shortcut(KeyCode::V),
                "select_all" => shortcut(KeyCode::A),
                "undo" => shortcut(KeyCode::Z),
                "redo" => shortcut(KeyCode::Y),
                _ => return EventPropagation::Stop,
            };
            self.handle_editing_event(ctx, &event);
            ctx.request_focus(self.component_id);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        propagation
    }
}

fn shortcut(key: KeyCode) -> UiEvent {
    UiEvent::Keyboard(KeyboardEvent {
        key,
        event_type: KeyboardEventType::Down,
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
        repeat: false,
    })
}

#[cfg(test)]
mod tests;
