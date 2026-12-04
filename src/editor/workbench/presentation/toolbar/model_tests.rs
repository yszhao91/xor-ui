//! 保留最新主线的上下文响应式回归。
use super::*;

#[test]
fn responsive_fit_preserves_edit_context_labels() {
    let profile = EditorWorkbenchProfile::default();
    let items = vec![
        ToolbarItem::button("edit_mode/object", "Object", 82.0),
        ToolbarItem::toggle("edit_mode/sketch", ">  Sketch", 92.0).active(true),
        ToolbarItem::button("line", "Line", 66.0),
        overflow_item(&profile),
    ];

    let fitted = fit(items, 252.0, &profile);
    assert_eq!(
        fitted
            .iter()
            .find(|item| item.key == "edit_mode/sketch")
            .map(|item| item.label.as_str()),
        Some(">  Sketch")
    );
    assert!(
        fitted.iter().all(|item| item.key != "edit_mode/object"),
        "极窄布局应先折叠父路径，而不是当前编辑上下文"
    );
}
