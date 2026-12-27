//! 原生子表面的焦点通知仍受同一个组件树、焦点陷阱与失焦生命周期约束。
use super::*;

impl UiRuntime {
    /// 宿主已验证来源身份后报告子表面焦点；隐藏或模态外的组件不能抢焦点。
    /// 迟到的失焦只清理同一目标，不能清除后来已获得焦点的其它控件。
    /// 返回本次产生的动作、剪贴板和窗口状态。winit 宿主使用同名宿主方法消费。
    pub fn synchronize_native_focus(
        &mut self,
        target: ComponentId,
        active: bool,
    ) -> RuntimeOutcome {
        let old = self.focus.get_focused();
        let mut effects = Effects::default();
        self.reconcile_component_state(Vec::new(), &mut effects);
        if active {
            self.focus.focus(target);
        } else if self.focus.get_focused() == Some(target) {
            self.focus.blur_all();
        }
        self.finish_focus_change(old, &mut effects, false);
        self.outcome(false, effects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_focus_obeys_original_registration_and_modal_trap() {
        let input = crate::Input::with_value("原作者");
        let id = input.id();
        let unknown = uuid::Uuid::new_v4();
        let mut runtime = UiRuntime::new(input);
        runtime.synchronize_native_focus(id, true);
        assert_eq!(runtime.focused(), Some(id));
        runtime.synchronize_native_focus(unknown, true);
        runtime.synchronize_native_focus(unknown, false);
        assert_eq!(runtime.focused(), Some(id));
        let trap = uuid::Uuid::new_v4();
        runtime.focus.enter_focus_trap(trap, vec![unknown]);
        runtime.focus.blur_all();
        runtime.synchronize_native_focus(id, true);
        assert_eq!(runtime.focused(), None);
        runtime.focus.exit_focus_trap(trap);
        runtime.synchronize_native_focus(id, true);
        assert_eq!(runtime.focused(), Some(id));
        runtime.synchronize_native_focus(id, false);
        assert_eq!(runtime.focused(), None);
    }
}
