//! 真实 UI Runtime 路由验证集合滑块、捕获释放、末项选择与内容缩减。
use crate::core::{KeyCode, Point, Theme, Transform2D, UiEvent};
use crate::{
    Component, List, ListConfig, ListItem, Table, TableColumn, TableConfig, TableRow, Tree,
    TreeConfig, TreeNode, UIRenderContext, UiRuntime,
};
fn prepare(component: impl Component + 'static) -> UiRuntime {
    let mut r = UiRuntime::new(component);
    r.root_mut().update_transform(&Transform2D::identity());
    r
}
fn drag(runtime: &mut UiRuntime, point: Point) {
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        point.x,
        point.y + 2000.0,
    )));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(Point::new(point.x, point.y + 2000.0)))
            .pointer_capture
            .is_none()
    );
}
#[test]
fn tree_scroll_runtime_reaches_last_row_and_resize_clamps() {
    let tree = Tree::new(
        TreeConfig::new(),
        (0..40)
            .map(|i| TreeNode::new(i.to_string(), i.to_string()))
            .collect(),
    )
    .size(220.0, 150.0);
    let mut runtime = prepare(tree);
    drag(&mut runtime, Point::new(215.0, 10.0));
    let tree = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Tree>()
        .unwrap();
    assert!(tree.current_scroll_row() > 0);
    let height = tree.config.row_height;
    let last = 40 - tree.current_scroll_row();
    Component::handle_event(
        tree,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(40.0, (last as f32 - 0.5) * height)),
    );
    assert_eq!(tree.selected_key(), Some("39"));
    tree.size.1 = 4000.0;
    assert_eq!(tree.current_scroll_row(), 0);
}
#[test]
fn list_scroll_runtime_drag_cancel_and_shrink_preserve_selection() {
    let list = List::new(ListConfig::new())
        .items((0..40).map(|i| ListItem::new(i.to_string(), i.to_string())))
        .width(220.0)
        .height(168.0);
    let mut runtime = prepare(list);
    drag(&mut runtime, Point::new(215.0, 10.0));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(40.0, 140.0)));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<List>()
            .unwrap()
            .selected_key(),
        Some("39")
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(215.0, 158.0)))
            .pointer_capture
            .is_some()
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .pointer_capture
            .is_none()
    );
    let list = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<List>()
        .unwrap();
    list.items.truncate(1);
    let mut ctx = UIRenderContext::new_headless(240, 180, Theme::light());
    list.render(&mut ctx);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(40.0, 20.0)));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<List>()
            .unwrap()
            .selected_key(),
        Some("0")
    );
}
#[test]
fn table_scroll_runtime_keeps_header_and_last_row_accessible() {
    let table = Table::new(TableConfig::new([TableColumn::new("value", "Value")]))
        .rows((0..40).map(|i| TableRow::new(i.to_string()).values([i.to_string()])))
        .width(240.0)
        .height(168.0);
    let mut runtime = prepare(table);
    drag(&mut runtime, Point::new(235.0, 50.0));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(50.0, 150.0)));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Table>()
            .unwrap()
            .clicked_row_key(),
        Some("39")
    );
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(50.0, 12.0)));
    assert!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Table>()
            .unwrap()
            .sorter
            .is_some()
    );
}

#[test]
fn collection_scrollbar_first_drag_keeps_existing_input_focus_and_moves_content() {
    use crate::layout::container::Container;
    let mut input = crate::Input::new(crate::InputConfig::new());
    input.size = (220.0, 32.0);
    let input_id = input.id();
    let list = List::new(ListConfig::new())
        .items((0..40).map(|i| ListItem::new(i.to_string(), i.to_string())))
        .width(220.0)
        .height(168.0);
    let mut container = Container::new(240.0, 260.0);
    container.add_child(Box::new(input));
    container.add_child(Box::new(list));
    container.layout();
    let bounds = container.get_child_rects()[1];
    let mut runtime = prepare(container);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(20.0, 16.0)));
    assert_eq!(runtime.focused(), Some(input_id));
    let down = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        bounds.right() - 5.0,
        bounds.y + 10.0,
    )));
    assert!(down.pointer_capture.is_some());
    assert_eq!(down.focused, Some(input_id));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        bounds.right() - 5.0,
        bounds.y + 2000.0,
    )));
    let up = runtime.dispatch_event(&UiEvent::pointer_up(Point::new(
        bounds.right() - 5.0,
        bounds.y + 2000.0,
    )));
    assert!(up.pointer_capture.is_none());
    assert_eq!(up.focused, Some(input_id));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(40.0, bounds.y + 140.0)));
    let mut selected = None;
    runtime.root_mut().visit_children_mut(&mut |child| {
        if let Some(list) = child.as_any_mut().downcast_mut::<List>() {
            selected = list.selected_key().map(str::to_owned);
        }
    });
    assert_eq!(selected.as_deref(), Some("39"));
}
