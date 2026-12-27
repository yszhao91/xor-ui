use super::*;
use crate::core::component::{Component, EventPropagation};
use crate::core::transform::Transform2D;
use crate::core::{Point, PointerButton, PointerModifiers, PointerPhase, UiEvent};

fn sample_tree() -> Tree {
    Tree::new(
        TreeConfig::new().checkable(true).default_expand_all(true),
        vec![TreeNode::new("root", "Root").with_children(vec![TreeNode::new("child", "Child")])],
    )
    .position(10.0, 20.0)
}

#[test]
fn tree_selects_rows_from_world_coordinates() {
    let mut tree = sample_tree();
    tree.update_transform(&Transform2D::translate(100.0, 200.0));
    let result = tree.handle_event(
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(190.0, 262.0)),
    );
    assert_eq!(result, EventPropagation::Stop);
    assert_eq!(tree.selected_key(), Some("child"));
}

#[test]
fn tree_switcher_and_checkbox_use_world_coordinates() {
    let mut tree = sample_tree();
    tree.update_transform(&Transform2D::translate(100.0, 200.0));
    assert_eq!(
        tree.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(122.0, 234.0)),
        ),
        EventPropagation::Stop
    );
    assert!(!tree.is_expanded("root"));
    tree.set_expanded_keys(["root"]);
    assert_eq!(
        tree.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(162.0, 262.0)),
        ),
        EventPropagation::Stop
    );
    assert!(tree.is_checked("child"));
}

#[test]
fn tree_scroll_row_maps_input_to_virtualized_rows() {
    let nodes = (0..100)
        .map(|index| TreeNode::new(format!("node_{index}"), format!("Node {index}")))
        .collect();
    let mut tree = Tree::new(TreeConfig::new(), nodes)
        .size(200.0, 56.0)
        .scroll_row(50);
    tree.update_transform(&Transform2D::identity());
    let result = tree.handle_event(
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(80.0, 12.0)),
    );
    assert_eq!(tree.visible_row_count(), 100);
    assert_eq!(result, EventPropagation::Stop);
    assert_eq!(tree.selected_key(), Some("node_50"));
}

#[test]
fn tree_supports_additive_and_range_selection_with_stable_primary() {
    let nodes = (0..6)
        .map(|index| TreeNode::new(format!("node_{index}"), format!("Node {index}")))
        .collect();
    let mut tree = Tree::new(TreeConfig::new().multiple(true), nodes);
    tree.update_transform(&Transform2D::identity());
    tree.handle_event(
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(80.0, 12.0)),
    );
    tree.handle_event(
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_with_modifiers(
            Point::new(80.0, 68.0),
            PointerButton::Left,
            PointerPhase::Click,
            PointerModifiers {
                ctrl: true,
                ..Default::default()
            },
        ),
    );
    assert_eq!(
        tree.get_selected_keys(),
        vec!["node_0".to_string(), "node_2".to_string()]
    );
    assert_eq!(tree.selected_key(), Some("node_2"));

    tree.handle_event(
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_with_modifiers(
            Point::new(80.0, 124.0),
            PointerButton::Left,
            PointerPhase::Click,
            PointerModifiers {
                shift: true,
                ..Default::default()
            },
        ),
    );
    assert_eq!(
        tree.get_selected_keys(),
        vec![
            "node_2".to_string(),
            "node_3".to_string(),
            "node_4".to_string()
        ]
    );
    assert_eq!(tree.selected_key(), Some("node_4"));
}

#[test]
fn ten_thousand_row_tree_only_materializes_viewport_rows() {
    let nodes = (0..10_000)
        .map(|index| TreeNode::new(format!("node_{index}"), format!("Node {index}")))
        .collect();
    let tree = Tree::new(TreeConfig::new(), nodes)
        .size(240.0, 280.0)
        .scroll_row(9_900);

    assert_eq!(tree.visible_row_count(), 10_000);
    assert_eq!(tree.materialized_row_count(), 10);
    assert_eq!(tree.visible_nodes().len(), 10);
    assert_eq!(tree.visible_nodes()[0].key, "node_9900");
}

#[test]
fn huge_viewport_never_materializes_more_than_two_hundred_rows() {
    let nodes = (0..10_000)
        .map(|index| TreeNode::new(format!("node_{index}"), format!("Node {index}")))
        .collect();
    let tree = Tree::new(TreeConfig::new(), nodes).size(320.0, 20_000.0);

    assert_eq!(tree.visible_row_count(), 10_000);
    assert_eq!(tree.materialized_row_count(), 200);
    assert_eq!(tree.visible_nodes().len(), 200);
}

#[test]
fn switcher_one_gesture_changes_once_then_navigates_expanded_rows() {
    use crate::{KeyCode, UiRuntime};
    for up in [false, true] {
        let mut tree = Tree::new(
            TreeConfig::new(),
            vec![
                TreeNode::new("root", "Root").with_children(vec![TreeNode::new("child", "Child")]),
            ],
        );
        tree.update_transform(&Transform2D::identity());
        let mut rt = UiRuntime::new(tree);
        let point = Point::new(12., 14.);
        assert!(rt.dispatch_event(&UiEvent::pointer_down(point)).consumed);
        if up {
            rt.dispatch_event(&UiEvent::pointer_up(point));
        }
        assert!(rt.dispatch_event(&UiEvent::pointer_click(point)).consumed);
        assert!(
            rt.root_mut()
                .as_any_mut()
                .downcast_mut::<Tree>()
                .unwrap()
                .is_expanded("root")
        );
        assert!(rt.dispatch_event(&UiEvent::key_down(KeyCode::End)).consumed);
        assert_eq!(
            rt.root_mut()
                .as_any_mut()
                .downcast_mut::<Tree>()
                .unwrap()
                .selected_key(),
            Some("child")
        );
    }
}
