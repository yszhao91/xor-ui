//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

#[test]
fn registration_order_matches_incremental_insertion_for_duplicate_and_indexed_ids() {
    let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    let mut actual = FocusManager::new();
    // 穷举 4 次注册的重复、头插、越界索引。逐个公开插入作为独立参照。
    for mut code in 0..9usize.pow(4) {
        let mut expected = FocusManager::new();
        let mut batch = Vec::new();
        for _ in 0..4 {
            let id = ids[code % 3];
            let index = [None, Some(0), Some(10)][code / 3 % 3];
            expected.add_to_focus_order(id, index);
            batch.push((id, index));
            code /= 9;
        }
        actual.synchronize_focus_order(&batch);
        assert_eq!(actual.focus_order, expected.focus_order);
        for id in ids {
            assert_eq!(actual.is_focusable(id), expected.is_focusable(id));
        }
    }
}

#[test]
fn replacing_or_removing_a_lower_modal_preserves_the_live_return_chain() {
    let [base, first, second, outer, inner] = std::array::from_fn(|_| Uuid::new_v4());
    let mut focus = FocusManager::new();
    focus.synchronize_focus_order(&[(base, None), (first, None), (second, None)]);
    focus.focus(base);
    focus.enter_focus_trap(outer, vec![first]);
    focus.enter_focus_trap(inner, vec![second]);
    focus.enter_focus_trap(inner, vec![second]);
    assert!(focus.exit_focus_trap(outer));
    assert_eq!(focus.get_focused(), Some(second));
    assert!(focus.exit_focus_trap(inner));
    assert_eq!(focus.get_focused(), Some(base));
    assert!(!focus.exit_focus_trap(inner));
}

#[test]
fn empty_and_late_modal_targets_never_keep_background_focus() {
    let [base, first, second, modal] = std::array::from_fn(|_| Uuid::new_v4());
    let mut focus = FocusManager::new();
    focus.add_to_focus_order(base, None);
    focus.focus(base);
    focus.enter_focus_trap(modal, vec![first, second]);
    assert_eq!(focus.get_focused(), None);
    assert!(!focus.focus_next());
    focus.synchronize_focus_order(&[(base, None), (second, None)]);
    assert!(focus.focus_previous());
    assert_eq!(focus.get_focused(), Some(second));
    focus.exit_focus_trap(modal);
    assert_eq!(focus.get_focused(), Some(base));
}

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
