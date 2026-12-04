//! 文件标题选择/关闭进入原宿主事务，不能让通用Dock先删除未保存文件。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_document_tab_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        let action = if let Some(local) = self.event_to_local(event)
            && local.is_primary_pointer_event(crate::PointerPhase::Down)
            && let Some(point) = local.pointer_position()
        {
            self.all_panels().into_iter().find_map(|tab| {
                let id = tab.key.strip_prefix(PREFIX)?;
                let header = self.dock_layout.tab_header_rect(&tab.key)?;
                if !header.contains(point) {
                    return None;
                }
                let group = self.dock_layout.panel_for_tab(&tab.key)?;
                let keys = self.dock_layout.panel_tab_keys(&group)?;
                let index = keys.iter().position(|key| key == &tab.key)?;
                let close = self
                    .dock_layout
                    .panel_tab_close_rect(&group, index)
                    .is_some_and(|rect| rect.contains(point));
                Some((id.to_owned(), close))
            })
        } else if let UiEvent::Keyboard(key) = event
            && key.is_down()
            && (key.ctrl || key.meta)
            && !key.alt
            && key.key == KeyCode::W
        {
            self.dock_layout
                .get_active_tab_rects()
                .into_iter()
                .find_map(|(key, _)| key.strip_prefix(PREFIX).map(|id| (id.to_owned(), true)))
        } else {
            None
        };
        let Some((id, close)) = action else {
            return false;
        };
        self.dispatch_action(EditorAction::QueueHostCommand(
            EditorWorkbenchCommand::new(if close {
                "document/close"
            } else {
                "document/activate"
            })
            .with_payload(serde_json::json!({"document_id":id}).to_string()),
        ));
        ctx.request_redraw();
        // 选择继续交Dock捕获拖动；关闭必须先经原作者未保存确认。
        close
    }
}
