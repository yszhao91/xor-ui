//! 父级只识别原搜索/工具栏身份并直送生命周期，不复制焦点或编辑作者。
use super::*;
impl CommandShelf {
    /// 上层弹出菜单不能截断原Input/Toolbar的Focus/Blur，包括隐藏后的旧身份。
    pub(crate) fn dispatch_lifecycle(
        &mut self,
        target: ComponentId,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_)) {
            return false;
        }
        if target == self.search.id() {
            Component::handle_event(&mut self.search, ctx, event);
            return true;
        }
        if target == self.content.get_mut().toolbar.focus_id() {
            Component::handle_event(&mut self.content.get_mut().toolbar, ctx, event);
            return true;
        }
        false
    }
    /// 输入右键弹层仍交原Shelf事件及原消费回调，不能降级为工具组/领域Panel菜单。
    pub(crate) fn owns_search_context_event(&self, event: &UiEvent, trigger: bool) -> bool {
        self.search.text_context_menu_is_open()
            || (trigger
                && event
                    .pointer_position()
                    .is_some_and(|point| self.search.hit_test(point.x, point.y)))
    }
}
