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

    /// 进入焦点陷阱
    pub fn enter_focus_trap(&mut self, trap_id: ComponentId, components: Vec<ComponentId>) {
        let trap = FocusTrap {
            id: trap_id,
            components: components.clone(),
            previous_focus: self.focused,
        };

        self.focus_trap_stack.push(trap);

        // 聚焦陷阱内的第一个可聚焦组件
        for &id in &components {
            if self.is_focusable(id) {
                self.focus(id);
                break;
            }
        }
    }

    /// 退出焦点陷阱
    pub fn exit_focus_trap(&mut self, trap_id: ComponentId) -> bool {
        if let Some(pos) = self.focus_trap_stack.iter().position(|t| t.id == trap_id) {
            let trap = self.focus_trap_stack.remove(pos);

            // 恢复之前的焦点
            if let Some(prev) = trap.previous_focus {
                if self.is_focusable(prev) {
                    self.focus(prev);
                } else {
                    self.blur_all();
                }
            } else {
                self.blur_all();
            }

            true
        } else {
            false
        }
    }
}
