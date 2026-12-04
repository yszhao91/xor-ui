//! 原生导航资格的只读UI投影；不保存相机或按键，不改变文本/弹层的优先级。
use super::super::*;
impl EditorWorkbench {
    pub fn set_scene_navigation_active(&mut self, active: bool) {
        self.scene_navigation_active = active;
    }
    pub fn scene_navigation_is_active(&self) -> bool {
        self.scene_navigation_active
    }
    /// 原生raw motion不必产生CursorMoved；实际导航使用后原右键菜单手势亦须抑制。
    pub fn mark_scene_navigation_used(&mut self) {
        if let Some(g) = self.context_pointer.as_mut() {
            g.mark_navigation_used();
        }
    }
    pub(in crate::editor::workbench) fn scene_navigation_owns_keys(
        &self,
        ctx: &xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        self.scene_navigation_active
            && self.focused_canvas_id(ctx.focused()).as_deref() == Some("xor-editor-scene")
            && self.menu.current_open_key().is_none()
            && !self.context_menu.is_open()
            && match event {
                UiEvent::Text(_) => true,
                UiEvent::Keyboard(k) => !k.ctrl && !k.meta && !k.alt,
                _ => false,
            }
    }
}
