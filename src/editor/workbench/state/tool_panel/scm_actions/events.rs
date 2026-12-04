//! 释放先送原Toolbar按压所有者；原row_action仍唯一快照准入。
use super::*;
use crate::editor::workbench::panels::tool_panel::source_control::row_action;
use crate::{EventPropagation, PointerPhase};

impl ScmActionControls {
    pub fn dispatch(
        &mut self,
        model: &EditorToolPanelModel,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> (bool, Vec<crate::EditorToolActionRequest>) {
        if matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_)) {
            return (false, Vec::new());
        }
        let original_focus = ctx.focused();
        let mut handled = false;
        let mut released = false;
        // 已退役/被裁切控件仍持原completed屏障，不能将尾Click送给新坐标控件。
        self.each_mut(|toolbar| {
            if !released && toolbar.owns_pointer_release(event) {
                handled |= Component::handle_event(toolbar, ctx, event) == EventPropagation::Stop;
                released = true;
            }
        });
        if !released {
            self.each_mut(|toolbar| {
                // 每一次真正Down均交原控件清尾；普通事件命中后停止继续语义分发。
                if !handled
                    || event.is_primary_pointer_event(PointerPhase::Down)
                    || event.is_pointer_event(PointerPhase::Move)
                {
                    handled |=
                        Component::handle_event(toolbar, ctx, event) == EventPropagation::Stop;
                }
            });
        }
        if handled && event.pointer_phase().is_some() {
            // 与原手绘TableAction相同：鼠标暂存不使Input先Blur而丢预编辑。
            if let Some(id) = original_focus {
                ctx.request_focus(id);
            } else {
                ctx.clear_focus();
            }
        }
        let mut actions = Vec::new();
        self.each_mut(|toolbar| {
            let Some(key) = toolbar.take_clicked_key() else {
                return;
            };
            let Ok((table, row, action)) =
                serde_json::from_str::<(String, Option<String>, String)>(&key)
            else {
                return;
            };
            if !matches!(action.as_str(), "stage" | "unstage") {
                return;
            }
            let table: EditorToolTableId = table.into();
            let row = row.map(EditorToolRowId::from);
            if let Some(request) = row_action(model, &table, row.as_ref(), &action.into()) {
                actions.push(request);
            }
        });
        self.prune_retired();
        if handled {
            ctx.request_redraw();
        }
        (handled, actions)
    }
}
