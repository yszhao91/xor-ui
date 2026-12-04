//! 工作台共享状态与场景 Canvas 的受控访问。

use super::*;

impl EditorWorkbench {
    /// 让宿主配置工作台持有的唯一 Scene Canvas。
    ///
    /// Xor Editor 通过该入口安装外部渲染与输入桥；Showcase 则直接使用
    /// 默认的二维参考场景。Canvas 生命周期始终属于工作台组件。
    pub fn with_scene_canvas_mut<R>(&self, update: impl FnOnce(&mut Canvas) -> R) -> R {
        let mut canvas = self
            .scene_canvas
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        update(&mut canvas)
    }

    #[cfg(test)]
    pub(super) fn state_snapshot(&self) -> EditorWorkbenchState {
        self.state
            .lock()
            .expect("editor workbench state poisoned")
            .clone()
    }

    pub(super) fn read_state<R>(&self, read: impl FnOnce(&EditorWorkbenchState) -> R) -> R {
        let state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        read(&state)
    }

    pub(super) fn with_state<R>(&self, update: impl FnOnce(&mut EditorWorkbenchState) -> R) -> R {
        let mut state = self.state.lock().expect("editor workbench state poisoned");
        update(&mut state)
    }

    pub(super) fn dispatch_action(&self, action: EditorAction) {
        self.with_state(|state| state.apply_action(action));
    }

    pub(super) fn dispatch_actions(&self, actions: impl IntoIterator<Item = EditorAction>) {
        self.with_state(|state| {
            for action in actions {
                state.apply_action(action);
            }
        });
    }

    #[cfg(test)]
    pub(super) fn handle_event(&mut self, event: &UiEvent) -> EventPropagation {
        Component::handle_event(self, &mut xor_ui::core::EventCtx::default(), event)
    }
}
