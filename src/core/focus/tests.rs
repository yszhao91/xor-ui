//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

#[test]
fn test_focus_manager_basic() {
    let mut manager = FocusManager::new();
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();

    // 添加到焦点顺序
    manager.add_to_focus_order(id1, None);
    manager.add_to_focus_order(id2, None);

    // 设置焦点
    assert!(manager.focus(id1));
    assert_eq!(manager.get_focused(), Some(id1));

    // 切换焦点
    assert!(manager.focus(id2));
    assert_eq!(manager.get_focused(), Some(id2));
}

#[test]
fn test_focus_next_previous() {
    let mut manager = FocusManager::new();
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    let id3 = Uuid::new_v4();

    manager.add_to_focus_order(id1, None);
    manager.add_to_focus_order(id2, None);
    manager.add_to_focus_order(id3, None);

    // 从第一个开始
    manager.focus(id1);

    // Tab 到下一个
    assert!(manager.focus_next());
    assert_eq!(manager.get_focused(), Some(id2));

    // 再 Tab
    assert!(manager.focus_next());
    assert_eq!(manager.get_focused(), Some(id3));

    // 循环回第一个
    assert!(manager.focus_next());
    assert_eq!(manager.get_focused(), Some(id1));

    // Shift+Tab 到上一个
    assert!(manager.focus_previous());
    assert_eq!(manager.get_focused(), Some(id3));
}

#[test]
fn test_focus_trap() {
    let mut manager = FocusManager::new();
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    let id3 = Uuid::new_v4();
    let trap_id = Uuid::new_v4();

    manager.add_to_focus_order(id1, None);
    manager.add_to_focus_order(id2, None);
    manager.add_to_focus_order(id3, None);

    // 聚焦 id1
    manager.focus(id1);

    // 进入焦点陷阱（只包含 id2 和 id3）
    manager.enter_focus_trap(trap_id, vec![id2, id3]);

    // 应该自动聚焦 id2
    assert_eq!(manager.get_focused(), Some(id2));

    // Tab 应该只在陷阱内循环
    assert!(manager.focus_next());
    assert_eq!(manager.get_focused(), Some(id3));

    assert!(manager.focus_next());
    assert_eq!(manager.get_focused(), Some(id2));

    // 退出陷阱
    assert!(manager.exit_focus_trap(trap_id));

    // 应该恢复到 id1
    assert_eq!(manager.get_focused(), Some(id1));
}

#[test]
fn test_disabled_component() {
    let mut manager = FocusManager::new();
    let id1 = Uuid::new_v4();

    manager.add_to_focus_order(id1, None);
    manager.synchronize_focus_order(&[(id1, None)]);

    // 聚焦 id1
    manager.focus(id1);

    // Tab 应该跳过 id2，循环回 id1
    assert!(manager.focus_next());
    assert_eq!(manager.get_focused(), Some(id1));
}
