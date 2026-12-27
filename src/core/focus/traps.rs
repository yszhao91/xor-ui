//! traps：复用原类型和状态，保留原执行顺序。
use super::*;

impl FocusManager {
    /// 只允许最内层陷阱恢复原目标；Some(None) 表示有效陷阱原本没有焦点。
    pub(crate) fn restoration_target(&self, id: ComponentId) -> Option<Option<ComponentId>> {
        self.focus_trap_stack
            .last()
            .filter(|trap| trap.id == id)
            .map(|trap| trap.previous_focus)
    }

    /// 同一覆盖层重复挂载时更新可选项，保留初次进入前的返回目标。
    pub fn enter_focus_trap(&mut self, trap_id: ComponentId, components: Vec<ComponentId>) {
        if let Some(index) = self
            .focus_trap_stack
            .iter()
            .position(|trap| trap.id == trap_id)
        {
            self.focus_trap_stack[index].components = components;
            if index + 1 != self.focus_trap_stack.len()
                || self.focused.is_some_and(|id| {
                    self.focus_trap_stack[index].components.contains(&id) && self.is_focusable(id)
                })
            {
                return;
            }
        } else {
            self.focus_trap_stack.push(FocusTrap {
                id: trap_id,
                components,
                previous_focus: self.focused,
            });
        }
        // 子控件可能要到下一次组件树同步才注册，此时不能保留背景焦点。
        self.blur_all();
        self.focus_next();
    }

    /// 关闭非顶层时只接续返回链。顶层退出后优先恢复仍合法的原目标。
    pub fn exit_focus_trap(&mut self, trap_id: ComponentId) -> bool {
        let Some(pos) = self
            .focus_trap_stack
            .iter()
            .position(|trap| trap.id == trap_id)
        else {
            return false;
        };
        let trap = self.focus_trap_stack.remove(pos);
        if let Some(child) = self.focus_trap_stack.get_mut(pos) {
            child.previous_focus = trap.previous_focus;
        } else {
            self.blur_all();
            if let Some(previous) = trap.previous_focus
                && !self.focus(previous)
                && !self.focus_trap_stack.is_empty()
            {
                self.focus_next();
            }
        }
        true
    }
}
