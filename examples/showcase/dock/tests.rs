//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use xor_ui::core::component::Component;

#[test]
fn dock_showcase_uses_the_same_interactive_dock_contract_as_editor() {
    let dock = review_dock(760.0, 420.0);

    assert_eq!(dock.get_panel_rects().len(), 3);
    assert_eq!(dock.panel_tab_keys("scene").map(|tabs| tabs.len()), Some(2));
    assert!(dock.local_bounds().width <= 760.0);
}

#[test]
fn compact_dock_uses_tab_groups_instead_of_unusable_narrow_columns() {
    let dock = review_dock(320.0, 420.0);

    assert_eq!(dock.get_panel_rects().len(), 2);
    assert_eq!(
        dock.panel_tab_keys("hierarchy").map(|tabs| tabs.len()),
        Some(2)
    );
}
