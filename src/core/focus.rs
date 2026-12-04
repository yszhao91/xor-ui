//! 焦点管理系统
//!
//! 提供完整的焦点管理功能，包括：
//! - 焦点状态管理
//! - Tab 键导航
//! - 焦点事件分发
//! - 焦点陷阱（Modal 等）

use std::collections::HashMap;
use uuid::Uuid;

/// 组件 ID 类型
pub type ComponentId = Uuid;

/// 焦点管理器
#[derive(Debug, Clone)]
pub struct FocusManager {
    /// 当前焦点组件 ID
    focused: Option<ComponentId>,

    /// 焦点顺序（Tab 键顺序）
    focus_order: Vec<ComponentId>,

    /// 组件是否可聚焦的映射
    focusable_map: HashMap<ComponentId, bool>,

    /// 焦点历史（用于恢复焦点）
    focus_history: Vec<ComponentId>,

    /// 焦点陷阱栈（用于 Modal 等）
    focus_trap_stack: Vec<FocusTrap>,
}

/// 焦点陷阱（限制焦点在特定区域内）
#[derive(Debug, Clone)]
pub struct FocusTrap {
    /// 陷阱 ID
    pub id: ComponentId,

    /// 陷阱内的可聚焦组件
    pub components: Vec<ComponentId>,

    /// 进入陷阱前的焦点
    pub previous_focus: Option<ComponentId>,
}

impl FocusManager {
    /// 创建新的焦点管理器
    pub fn new() -> Self {
        Self {
            focused: None,
            focus_order: Vec::new(),
            focusable_map: HashMap::new(),
            focus_history: Vec::new(),
            focus_trap_stack: Vec::new(),
        }
    }

    /// 设置焦点到指定组件
    pub fn focus(&mut self, id: ComponentId) -> bool {
        // 检查是否可聚焦
        if !self.is_focusable(id) {
            return false;
        }

        // 检查是否在焦点陷阱内
        if let Some(trap) = self.focus_trap_stack.last()
            && !trap.components.contains(&id)
        {
            return false;
        }

        // 如果已经是当前焦点，不做任何事
        if self.focused == Some(id) {
            return true;
        }

        // 设置新焦点
        self.focused = Some(id);
        self.focus_history.push(id);

        // 限制历史记录长度
        if self.focus_history.len() > 100 {
            self.focus_history.remove(0);
        }

        true
    }

    /// 移除所有焦点
    pub fn blur_all(&mut self) {
        self.focused = None;
    }

    /// 切换到下一个可聚焦组件（Tab 键）
    pub fn focus_next(&mut self) -> bool {
        if self.focus_order.is_empty() {
            return false;
        }

        // 如果在焦点陷阱内，只在陷阱内循环
        if !self.focus_trap_stack.is_empty() {
            // 克隆陷阱数据以避免借用冲突
            let trap_components = self.focus_trap_stack.last().unwrap().components.clone();
            return self.focus_next_in_components(&trap_components);
        }

        // 获取当前焦点在顺序中的位置
        let current_index = if let Some(focused) = self.focused {
            self.focus_order.iter().position(|&id| id == focused)
        } else {
            None
        };

        // 找到下一个可聚焦的组件
        let start_index = current_index.map(|i| i + 1).unwrap_or(0);
        for i in 0..self.focus_order.len() {
            let index = (start_index + i) % self.focus_order.len();
            let id = self.focus_order[index];
            if self.is_focusable(id) {
                return self.focus(id);
            }
        }

        false
    }

    /// 切换到上一个可聚焦组件（Shift+Tab 键）
    pub fn focus_previous(&mut self) -> bool {
        if self.focus_order.is_empty() {
            return false;
        }

        // 如果在焦点陷阱内，只在陷阱内循环
        if !self.focus_trap_stack.is_empty() {
            // 克隆陷阱数据以避免借用冲突
            let trap_components = self.focus_trap_stack.last().unwrap().components.clone();
            return self.focus_previous_in_components(&trap_components);
        }

        // 获取当前焦点在顺序中的位置
        let current_index = if let Some(focused) = self.focused {
            self.focus_order.iter().position(|&id| id == focused)
        } else {
            None
        };

        // 找到上一个可聚焦的组件
        let start_index = current_index.unwrap_or(0);
        for i in 0..self.focus_order.len() {
            let index = if start_index > i {
                start_index - i - 1
            } else {
                self.focus_order.len() + start_index - i - 1
            };
            let id = self.focus_order[index];
            if self.is_focusable(id) {
                return self.focus(id);
            }
        }

        false
    }

    /// 在指定组件列表中切换到下一个
    fn focus_next_in_components(&mut self, components: &[ComponentId]) -> bool {
        if components.is_empty() {
            return false;
        }

        let current_index = if let Some(focused) = self.focused {
            components.iter().position(|&id| id == focused)
        } else {
            None
        };

        let start_index = current_index.map(|i| i + 1).unwrap_or(0);
        for i in 0..components.len() {
            let index = (start_index + i) % components.len();
            let id = components[index];
            if self.is_focusable(id) {
                return self.focus(id);
            }
        }

        false
    }

    /// 在指定组件列表中切换到上一个
    fn focus_previous_in_components(&mut self, components: &[ComponentId]) -> bool {
        if components.is_empty() {
            return false;
        }

        let current_index = if let Some(focused) = self.focused {
            components.iter().position(|&id| id == focused)
        } else {
            None
        };

        let start_index = current_index.unwrap_or(0);
        for i in 0..components.len() {
            let index = if start_index > i {
                start_index - i - 1
            } else {
                components.len() + start_index - i - 1
            };
            let id = components[index];
            if self.is_focusable(id) {
                return self.focus(id);
            }
        }

        false
    }

    /// 检查组件是否可聚焦
    pub fn is_focusable(&self, id: ComponentId) -> bool {
        self.focusable_map.get(&id).copied().unwrap_or(false)
    }

    /// 添加组件到焦点顺序
    pub fn add_to_focus_order(&mut self, id: ComponentId, index: Option<usize>) {
        // 移除旧的（如果存在）
        self.focus_order.retain(|&x| x != id);

        // 添加到指定位置
        if let Some(idx) = index {
            self.focus_order.insert(idx.min(self.focus_order.len()), id);
        } else {
            self.focus_order.push(id);
        }

        // 标记为可聚焦
        self.focusable_map.insert(id, true);
    }

    pub(crate) fn synchronize_focus_order(
        &mut self,
        registrations: &[(ComponentId, Option<usize>)],
    ) {
        let mut order = Vec::with_capacity(registrations.len());
        for (id, index) in registrations {
            order.retain(|candidate| candidate != id);
            if let Some(index) = index {
                order.insert((*index).min(order.len()), *id);
            } else {
                order.push(*id);
            }
        }

        self.focus_order = order;
        self.focusable_map
            .retain(|id, _| self.focus_order.contains(id));
        for id in &self.focus_order {
            self.focusable_map.insert(*id, true);
        }
        if self
            .focused
            .is_some_and(|id| !self.focus_order.contains(&id))
        {
            self.focused = None;
        }
    }

    /// 获取当前焦点组件 ID
    pub fn get_focused(&self) -> Option<ComponentId> {
        self.focused
    }
}

impl Default for FocusManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;

#[path = "focus/traps.rs"]
mod traps;
