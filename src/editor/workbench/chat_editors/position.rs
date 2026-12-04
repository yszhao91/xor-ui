//! Chat 移动只重排原 Tab；菜单来源使用原正文身份，不复制会话或保存第二位置。
use super::*;
use crate::core::EventCtx;
use crate::editor::workbench::workspace::view_regions::ViewRegion;
impl EditorWorkbench {
    /// 旧菜单不能在原页关闭重建、换会话或转到外部窗口后指向新所有者。
    pub(super) fn chat_menu_source_matches(&self, key: &str, source: &str) -> bool {
        let Ok(source) = source.parse::<crate::ComponentId>() else {
            return false;
        };
        if !self.dock_layout.contains_tab_key(key) || self.sidebar_detached_keys.contains(key) {
            return false;
        }
        self.read_state(|state| {
            let (model, transcript) = if key == "ai_assistant" {
                (&state.ai_model, &state.ai_transcript)
            } else if let Some(view) = state.chat_editors.get(key) {
                (&view.model, &view.transcript)
            } else {
                return false;
            };
            transcript.edit_target_id() == source
                && transcript.workbench.source_conversation_id == model.conversation_id
        })
    }
    pub(super) fn move_existing_chat_view(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
        action: &str,
    ) -> bool {
        if !self.dock_layout.contains_tab_key(key) || self.sidebar_detached_keys.contains(key) {
            return false;
        }
        let Some(target) = self.chat_position_target(action) else {
            // 不按 key 猜测一个新分栏，缺真实容器保持原布局。
            return false;
        };
        if self.dock_layout.panel_for_tab(key).as_deref() != Some(target.as_str()) {
            let original = self.dock_layout.root.clone();
            let Some(tab) = self.dock_layout.take_tab_by_key(key) else {
                return false;
            };
            if !self.dock_layout.attach_tab_to_panel(
                tab,
                &target,
                crate::DockDirection::Center,
                None,
            ) {
                self.dock_layout.root = original;
                self.dock_layout.layout();
                return false;
            }
        }
        self.dock_layout.set_panel_visible(&target, true);
        self.dock_layout.activate_tab_by_key(key);
        self.dock_layout.layout();
        ctx.request_redraw();
        true
    }
    /// UI 可用性和实际移动共用原 Dock 区域查询，关闭或浮出的容器不能被冒充。
    pub(super) fn chat_position_target(&self, action: &str) -> Option<String> {
        let region = match action {
            "move_left" => ViewRegion::PrimarySidebar,
            "move_right" => ViewRegion::SecondarySidebar,
            _ => return None,
        };
        self.dock_layout.root.as_ref().and_then(|root| {
            workspace::containers::group_ids(root, region.role())
                .into_iter()
                .next()
        })
    }
}
