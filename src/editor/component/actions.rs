//! 属性事务、历史与应用请求；只沿用原 InspectorSession。
use super::*;
impl EditorInspector {
    /// 只读资格，防外部选区切换隐式结束尚未交付作者的原输入。
    pub(crate) fn has_pending_author_input(&self) -> bool {
        self.changed || self.grid.is_editing_text_field() || self.property_popup_is_open()
    }

    pub(super) fn apply_grid_action(
        &mut self,
        ctx: &mut EventCtx,
        action: PropertyGridAction,
        restore_owned_focus: bool,
    ) {
        self.last_command = Some(match &action {
            PropertyGridAction::ValueChanged {
                property_key,
                value,
                ..
            } => format!("{property_key}={}", value.display_text()),
            PropertyGridAction::ValuePreviewed {
                property_key,
                value,
                ..
            } => format!("preview/{property_key}={}", value.display_text()),
            PropertyGridAction::ValueDragCommitted {
                property_key,
                value,
                ..
            } => format!("commit/{property_key}={}", value.display_text()),
            PropertyGridAction::ValueDragCancelled { property_key, .. } => {
                format!("cancel/{property_key}")
            }
            PropertyGridAction::AssetPickerRequested {
                section_key,
                property_key,
                ..
            } => format!("asset-picker/{section_key}/{property_key}"),
            PropertyGridAction::AssetLocateRequested { reference } => format!(
                "asset-locate/{}",
                reference.id.as_deref().unwrap_or_default()
            ),
            PropertyGridAction::PropertyReset {
                property_key,
                value,
                ..
            } => format!("reset/{property_key}={}", value.display_text()),
            PropertyGridAction::SectionToggled {
                section_key,
                expanded,
            } => format!("section/{section_key}/expanded={expanded}"),
            PropertyGridAction::SectionMoveRequested {
                section_key,
                offset,
            } => format!("section/{section_key}/move={offset}"),
            PropertyGridAction::SectionRemoveRequested { section_key } => {
                format!("section/{section_key}/remove")
            }
        });
        let mut rebuild = true;
        let changed = match action {
            PropertyGridAction::ValueChanged {
                section_key,
                property_key,
                value,
            } => self.session.set_value(&section_key, &property_key, value),
            PropertyGridAction::ValuePreviewed {
                section_key,
                property_key,
                value,
            } => {
                rebuild = false;
                self.session
                    .preview_value(&section_key, &property_key, value)
            }
            PropertyGridAction::ValueDragCommitted {
                section_key,
                property_key,
                value,
            } => {
                self.session
                    .preview_value(&section_key, &property_key, value);
                self.session.commit_continuous_edit()
            }
            PropertyGridAction::ValueDragCancelled { .. } => self.session.cancel_continuous_edit(),
            PropertyGridAction::AssetPickerRequested {
                section_key,
                property_key,
                current,
                anchor,
            } => {
                rebuild = false;
                let request = AssetPickerRequest {
                    scope: self.session.document().scope.clone(),
                    selected_entity_ids: self.session.document().selected_entity_ids.clone(),
                    component_id: section_key,
                    property_id: property_key,
                    current,
                    anchor,
                };
                if let Ok(action) = request.into_application_action() {
                    ctx.submit_action(action);
                }
                false
            }
            PropertyGridAction::AssetLocateRequested { reference } => {
                rebuild = false;
                if let Ok(payload) = serde_json::to_string(&reference) {
                    ctx.submit_action(
                        crate::ApplicationAction::new(
                            super::super::action::INSPECTOR_ASSET_LOCATE_ACTION,
                        )
                        .with_payload(payload),
                    );
                }
                false
            }
            PropertyGridAction::PropertyReset {
                section_key,
                property_key,
                ..
            } => self.session.reset_property(&section_key, &property_key),
            PropertyGridAction::SectionToggled {
                section_key,
                expanded,
            } => self
                .session
                .set_component_expanded_without_history(&section_key, expanded),
            PropertyGridAction::SectionMoveRequested {
                section_key,
                offset,
            } => self.session.move_component(&section_key, offset),
            PropertyGridAction::SectionRemoveRequested { section_key } => {
                self.session.remove_component(&section_key)
            }
        };
        self.changed |= changed;
        if rebuild {
            self.rebuild_grid();
            // 资格由处理原事件前的同一Grid/Input焦点投影传入；Blur不能复活隐藏新Grid。
            if restore_owned_focus && let Some(focus) = self.grid.focus_registration() {
                ctx.request_focus(focus.id);
            }
        }
    }

    pub(super) fn undo(&mut self) -> bool {
        let changed = self.session.undo();
        if changed {
            self.changed = true;
            self.last_command = Some("undo".to_string());
            self.rebuild_grid();
        }
        changed
    }

    pub(super) fn redo(&mut self) -> bool {
        let changed = self.session.redo();
        if changed {
            self.changed = true;
            self.last_command = Some("redo".to_string());
            self.rebuild_grid();
        }
        changed
    }

    pub(super) fn handle_history_shortcut(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        let grid_owns_focus = self
            .grid
            .focus_registration()
            .is_some_and(|registration| ctx.has_focus(registration.id));
        if !grid_owns_focus || self.grid.is_editing_text_field() || self.property_popup_is_open() {
            return false;
        }
        let UiEvent::Keyboard(keyboard) = event else {
            return false;
        };
        if !keyboard.is_down() || !(keyboard.ctrl || keyboard.meta) {
            return false;
        }
        match keyboard.key {
            KeyCode::Z if keyboard.shift => self.redo(),
            KeyCode::Z => self.undo(),
            KeyCode::Y => self.redo(),
            _ => return false,
        };
        if let Some(focus) = self.grid.focus_registration() {
            ctx.request_focus(focus.id);
        }
        true
    }
}
