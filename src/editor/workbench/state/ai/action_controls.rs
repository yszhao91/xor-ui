//! Chat动作只持有原Toolbar；来源receipt仅校验原宿主/Tab，不注册第二份焦点。
use crate::editor::workbench::state::view_interaction::ViewSource;
use crate::{Component, ComponentId, EventCtx, Toolbar, UiEvent};

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct AiActionControls {
    pub header: Toolbar,
    pub context: Toolbar,
    pub submit: Toolbar,
    pub continuation: Toolbar,
    source: Option<ViewSource>,
}

impl Default for AiActionControls {
    fn default() -> Self {
        Self {
            header: Toolbar::new(Vec::new()),
            context: Toolbar::new(Vec::new()),
            submit: Toolbar::new(Vec::new()),
            continuation: Toolbar::new(Vec::new()),
            source: None,
        }
    }
}

impl AiActionControls {
    pub fn all_mut(&mut self) -> [&mut Toolbar; 4] {
        [
            &mut self.header,
            &mut self.context,
            &mut self.submit,
            &mut self.continuation,
        ]
    }
    pub fn all(&self) -> [&Toolbar; 4] {
        [
            &self.header,
            &self.context,
            &self.submit,
            &self.continuation,
        ]
    }
    /// 原控件换Tab实例/宿主时更新自身焦点身份，并保留旧手势尾屏障。
    pub fn bind_source(&mut self, source: ViewSource) -> bool {
        if self.source == Some(source) {
            return false;
        }
        for toolbar in self.all_mut() {
            toolbar.renew_interaction_identity();
        }
        self.source = Some(source);
        true
    }
    /// 原conversation实际改变只取消未消费动作，不改变原Input/作者/焦点注册。
    pub fn cancel_pending_activation(&mut self) {
        for toolbar in self.all_mut() {
            toolbar.cancel_pending_activation();
        }
    }
    pub fn owns_focus(&self, id: ComponentId) -> bool {
        self.all().iter().any(|toolbar| toolbar.focus_id() == id)
    }
    pub fn dispatch_lifecycle(
        &mut self,
        target: ComponentId,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        for toolbar in self.all_mut() {
            if toolbar.focus_id() == target {
                Component::handle_event(toolbar, ctx, event);
                return true;
            }
        }
        false
    }
    pub fn hovered_action(&self) -> Option<&'static str> {
        self.all()
            .iter()
            .find_map(|toolbar| toolbar.hovered_key().and_then(action_key))
    }
    pub fn tooltip_action(&self) -> Option<&str> {
        self.all().into_iter().find_map(Toolbar::tooltip_key)
    }
    pub fn clear_owned_hover(&mut self, owner: ComponentId, ctx: &mut EventCtx) {
        if self.source.is_some_and(|source| source.owner == owner) {
            for toolbar in self.all_mut() {
                Component::clear_hover_state(toolbar, ctx);
            }
        }
    }
    pub fn cancel_owned(&mut self, owner: ComponentId, ctx: &mut EventCtx) {
        if self.source.is_some_and(|source| source.owner == owner) {
            for toolbar in self.all_mut() {
                Component::cancel_pointer_interaction(toolbar, ctx);
            }
        }
    }
}

fn action_key(key: &str) -> Option<&'static str> {
    match key {
        "new" | "retry_history" => Some("new"),
        "settings" => Some("settings"),
        "more" => Some("more"),
        "add_context" => Some("add_context"),
        "send" => Some("send"),
        "stop" => Some("stop"),
        "continue" => Some("continue"),
        _ => None,
    }
}
