//! 原工具Input的单次运行时焦点转换；不依赖迁出后已不存在的布局矩形。
use super::EditorToolPanelSession;
use crate::editor::workbench::host::EditorToolPanelRequest;
use crate::{Component, EventCtx, UiEvent};

impl EditorToolPanelSession {
    pub(in crate::editor::workbench) fn dispatch_runtime_input_lifecycle(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        requests: &mut Vec<EditorToolPanelRequest>,
    ) -> bool {
        if !ctx.is_runtime_focus_lifecycle(event) {
            return false;
        }
        let target = match event {
            UiEvent::Focus(value) => &value.target_id,
            UiEvent::Blur(value) => &value.target_id,
            _ => return false,
        };
        let Ok(target) = crate::ComponentId::parse_str(target) else {
            return false;
        };
        if self.scm_actions.dispatch_lifecycle(target, ctx, event) {
            return true;
        }
        let Some(value_id) = self
            .inputs
            .iter()
            .find_map(|(id, input)| (input.id() == target).then(|| id.clone()))
        else {
            return false;
        };
        let input = self.inputs.get_mut(&value_id).expect("原Input已按身份命中");
        let before = input.value().to_string();
        Component::handle_event(input, ctx, event);
        // 与原可见工具路径相同：只有原Input值真正变化才发布原字段变更。
        let changed = before != input.value();
        if changed && let Some(request) = self.commit_input(&value_id) {
            requests.push(EditorToolPanelRequest::ValueChanged(request));
        }
        true
    }
}
