use std::collections::HashSet;
use std::sync::Arc;

use xor_ui::{Tree, TreeConfig, TreeModel, TreeNode, TreeView};

fn large_tree() -> Vec<TreeNode> {
    (0..100)
        .map(|root| {
            TreeNode::new(format!("root_{root}"), format!("Root {root}")).with_children(
                (0..99)
                    .map(|child| {
                        TreeNode::new(
                            format!("root_{root}_child_{child}"),
                            format!("Child {root}:{child}"),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn ten_thousand_nodes_share_model_and_materialize_a_bounded_window() {
    let model = Arc::new(TreeModel::from_nodes(&large_tree()));
    let expanded = Arc::new(HashSet::new());
    let view = Arc::new(TreeView::new(&model, &expanded));
    let tree = Tree::virtualized(
        TreeConfig::new(),
        Arc::clone(&model),
        Arc::clone(&view),
        Arc::clone(&expanded),
    )
    .size(300.0, 280.0)
    .scroll_row(50);

    assert_eq!(model.len(), 10_000);
    assert_eq!(tree.visible_row_count(), 100);
    assert_eq!(tree.materialized_row_count(), 10);
    assert!(tree.row_rect_for_key("root_50").is_some());
    assert!(tree.row_rect_for_key("root_49").is_none());
    assert!(Arc::strong_count(&model) >= 2);
}

#[test]
fn expansion_changes_view_without_rebuilding_model() {
    let model = Arc::new(TreeModel::from_nodes(&large_tree()));
    let collapsed = Arc::new(HashSet::new());
    let collapsed_view = TreeView::new(&model, &collapsed);
    let expanded = Arc::new(HashSet::from(["root_0".to_string()]));
    let expanded_view = Arc::new(TreeView::new(&model, &expanded));
    let hidden_selection = Arc::new(HashSet::from(["viewport_only".to_string()]));
    let tree = Tree::virtualized(
        TreeConfig::new(),
        Arc::clone(&model),
        expanded_view,
        expanded,
    )
    .shared_selected_keys(
        hidden_selection,
        Arc::from(vec!["viewport_only".to_string()]),
    );

    assert_eq!(collapsed_view.len(), 100);
    assert_eq!(tree.visible_row_count(), 199);
    assert!(tree.is_selected("viewport_only"));
    assert_eq!(tree.get_selected_keys(), vec!["viewport_only".to_string()]);
}
