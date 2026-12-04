//! 显式视图作用域复用原AI绘制/交互；离开作用域后立即恢复侧栏视图。
use super::*;
pub(in crate::editor::workbench) struct ChatScope {
    id: String,
    root: ChatEditorView,
    commands: usize,
}
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn begin_chat_scope(&self, id: &str) -> Option<ChatScope> {
        self.with_state(|s| {
            let mut root = s.chat_editors.remove(id)?;
            root.swap(s);
            s.routed_chat_editor = Some(id.into());
            Some(ChatScope {
                id: id.into(),
                root,
                commands: s.host_commands.len(),
            })
        })
    }
    pub(in crate::editor::workbench) fn end_chat_scope(&self, mut scope: ChatScope) {
        self.with_state(|s| {
            for command in s.host_commands.iter_mut().skip(scope.commands) {
                if command.key.starts_with("ai/") && command.key!="ai/new_editor" && command.key!="ai/editor_command" {
                    let payload=serde_json::json!({"view_id":scope.id,"key":command.key,"payload":command.payload}).to_string();
                    *command=EditorWorkbenchCommand::new("ai/editor_command").with_payload(payload);
                }
            }
            scope.root.swap(s);s.routed_chat_editor=None;s.chat_editors.insert(scope.id,scope.root);
        });
    }
    /// 宿主处理该视图的原AI命令时使用相同作用域，禁止混用侧栏草稿。
    pub fn with_chat_editor<R>(&mut self, id: &str, run: impl FnOnce(&mut Self) -> R) -> Option<R> {
        let scope = self.begin_chat_scope(id)?;
        let result = run(self);
        self.end_chat_scope(scope);
        Some(result)
    }
    pub(in crate::editor::workbench) fn chat_scope_for_event(
        &self,
        ctx: &crate::EventCtx,
        event: &UiEvent,
    ) -> Option<ChatScope> {
        // 菜单已持有原 context_target；当前指针/焦点不能再把其它 Chat 换入原槽。
        if self.context_menu.is_open() {
            return None;
        }
        let pointer = event
            .pointer_position()
            .and_then(|_| self.transform.event_point_to_local(event));
        let captured = ctx.captured_pointer();
        let visible = self.dock_layout.get_active_panel_rects();
        // 已捕获的滚动/补全必须先于当前指针落点；正文捕获由原组件直接处理。
        let key = self.read_state(|s| {
            s.chat_editors
                .iter()
                .find(|(_, v)| {
                    captured
                        .is_some_and(|id| id == v.input.id() || id == v.transcript.edit_target_id())
                        || captured == Some(self.component_id)
                            && (v.transcript.drag.is_some() || v.composer.drag.is_some())
                })
                .map(|(id, _)| id.clone())
        });
        let key = key.or_else(|| {
            if let Some(point) = pointer {
                visible.iter().find_map(|(key, rect)| {
                    (key.starts_with("chat:") && Self::dock_content_rect(*rect).contains(point))
                        .then(|| key.clone())
                })
            } else {
                let focused = ctx.focused()?;
                self.read_state(|s| {
                    s.chat_editors
                        .iter()
                        .find(|(key, v)| {
                            visible.iter().any(|(id, _)| id == *key)
                                && ([
                                    v.input.id(),
                                    v.transcript.edit_target_id(),
                                    v.transcript.workbench.session_select.id(),
                                    v.transcript.workbench.agent_select.id(),
                                ]
                                .contains(&focused)
                                    || v.transcript.workbench.actions.owns_focus(focused))
                        })
                        .map(|(id, _)| id.clone())
                })
            }
        })?;
        self.begin_chat_scope(&key)
    }
}
