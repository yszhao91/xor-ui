//! 焦点管理系统
//!
//! 提供完整的焦点管理功能，包括：
//! - 焦点状态管理
//! - Tab 键导航
//! - 焦点事件分发
//! - 焦点陷阱（Modal 等）

use std::collections::HashSet;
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
    focusable: HashSet<ComponentId>,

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
            focusable: HashSet::new(),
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

    /// Tab 和 Shift+Tab 共享唯一的顺序，模态内只借用最内层列表。
    pub fn focus_next(&mut self) -> bool {
        self.advance(false)
    }

    /// 反向循环。在尚未获得焦点时从末尾开始。
    pub fn focus_previous(&mut self) -> bool {
        self.advance(true)
    }

    fn advance(&mut self, reverse: bool) -> bool {
        let order = self
            .focus_trap_stack
            .last()
            .map_or(self.focus_order.as_slice(), |trap| {
                trap.components.as_slice()
            });
        let current = self
            .focused
            .and_then(|id| order.iter().position(|item| *item == id));
        let start = current.map_or(0, |i| if reverse { i } else { i + 1 });
        let (before, after) = order.split_at(start);
        let mut sequence = after.iter().chain(before);
        let next = if reverse {
            sequence.rev().find(|id| self.is_focusable(**id))
        } else {
            sequence.find(|id| self.is_focusable(**id))
        };
        next.copied().is_some_and(|id| self.focus(id))
    }

    /// 检查组件是否可聚焦
    pub fn is_focusable(&self, id: ComponentId) -> bool {
        self.focusable.contains(&id)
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
        self.focusable.insert(id);
    }

    pub(crate) fn synchronize_focus_order(
        &mut self,
        registrations: &[(ComponentId, Option<usize>)],
    ) {
        // 默认树序未变时只顺序比较，不重建集合。显式插入和重复身份保留原逐项语义。
        if registrations.len() == self.focus_order.len()
            && registrations
                .iter()
                .zip(&self.focus_order)
                .all(|((id, index), old)| index.is_none() && id == old)
        {
            return;
        }
        self.focus_order.clear();
        self.focusable.clear();
        for &(id, index) in registrations {
            if !self.focusable.insert(id) {
                self.focus_order.retain(|old| *old != id);
            }
            match index {
                Some(i) => self.focus_order.insert(i.min(self.focus_order.len()), id),
                None => self.focus_order.push(id),
            }
        }
        if self.focused.is_some_and(|id| !self.is_focusable(id)) {
            self.blur_all();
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
