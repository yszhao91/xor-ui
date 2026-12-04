//! 原既有fixture补全Up尾；只读真实按压资格，不写Toolbar私有状态。
use super::*;

#[test]
fn toolbar_activation_surviving_reorder_full_release_does_not_activate_neighbor() {
    let mut runtime = fixture();
    let rect = toolbar(&mut runtime).item_rect("old").unwrap();
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_eq!(
        toolbar(&mut runtime).pressed_key.as_deref(),
        Some("old"),
        "必须已实际按中原Toolbar的old，不能空手势冒充"
    );
    assert!(toolbar(&mut runtime).take_clicked_key().is_none());

    // 原第三项reflow用例的同一列表：old仍存在，只移到new旁边。
    toolbar(&mut runtime).set_items(vec![
        ToolbarItem::button("new", "新动作", 72.0),
        ToolbarItem::button("old", "原动作", 72.0),
    ]);
    assert!(
        toolbar(&mut runtime)
            .item_rect("new")
            .unwrap()
            .contains(point)
    );
    assert!(
        !toolbar(&mut runtime)
            .item_rect("old")
            .unwrap()
            .contains(point)
    );
    assert_eq!(toolbar(&mut runtime).pressed_key.as_deref(), Some("old"));

    runtime.dispatch_event(&UiEvent::pointer_up(point));
    assert!(
        toolbar(&mut runtime).take_clicked_key().is_none(),
        "释放到邻居时不能直接执行new或old"
    );
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(
        toolbar(&mut runtime).take_clicked_key().is_none(),
        "同一手势的Up已取消old，尾Click不能冒充独立Click执行new"
    );

    // 原独立下一轮Down/Click仍可执行，不能用永久吞掉点击满足取消断言。
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("new")
    );
}
