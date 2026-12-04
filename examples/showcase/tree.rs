//! Tree showcase.

use super::layout_helpers::*;
use xor_ui::data_display::{Tree, TreeConfig, TreeNode};
use xor_ui::layout::{AlignItems, Dimension, FlexWrap};
use xor_ui::{HBox, VBox};

pub struct TreeShowcase {
    pub container: VBox,
}

impl TreeShowcase {
    fn scene_tree() -> Vec<TreeNode> {
        vec![TreeNode::new("scene", "SampleScene").with_children(vec![
            TreeNode::new("camera", "Main Camera"),
            TreeNode::new("light", "Directional Light"),
            TreeNode::new("player", "Player").with_children(vec![
                TreeNode::new("mesh", "Mesh Renderer"),
                TreeNode::new("controller", "Player Controller"),
                TreeNode::new("collider", "Capsule Collider"),
            ]),
            TreeNode::new("environment", "Environment").with_children(vec![
                TreeNode::new("terrain", "Terrain"),
                TreeNode::new("sky", "Skybox Volume"),
            ]),
        ])]
    }

    fn asset_tree() -> Vec<TreeNode> {
        vec![TreeNode::new("assets", "Assets").with_children(vec![
            TreeNode::new("materials", "Materials").with_children(vec![
                TreeNode::new("mat-player", "M_Player"),
                TreeNode::new("mat-ground", "M_Ground"),
            ]),
            TreeNode::new("prefabs", "Prefabs").with_children(vec![
                TreeNode::new("prefab-player", "Player.prefab"),
                TreeNode::new("prefab-enemy", "Enemy.prefab"),
            ]),
            TreeNode::new("scripts", "Scripts").with_children(vec![
                TreeNode::new("script-player", "PlayerController.rs"),
                TreeNode::new("script-camera", "CameraFollow.rs"),
            ]),
        ])]
    }
}

impl TreeShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Tree 树形控件",
            "多层级结构列表，用于场景层级、资源目录、组件树和项目结构导航。",
        );

        let mut basic_section =
            create_example_section("基础结构", "支持展开、收起、选中和 hover 状态。");
        let mut basic_row =
            create_horizontal_example_container().align_items(AlignItems::FlexStart);
        basic_row.add_child(Box::new(
            Tree::new(
                TreeConfig::new().default_expand_all(true),
                Self::scene_tree(),
            )
            .selected_keys(["player"])
            .size(320.0, 280.0),
        ));
        basic_section.add_child(Box::new(basic_row));
        container.add_child(Box::new(basic_section));

        let mut checkable_section = create_example_section(
            "可勾选与连接线",
            "适合 Layer、批量选择、导入过滤和资源目录选择。",
        );
        let mut checkable_row = HBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .gap(ShowcaseSpacing::LARGE)
            .align_items(AlignItems::FlexStart)
            .flex_wrap(FlexWrap::Wrap);
        checkable_row.add_child(Box::new(
            Tree::new(
                TreeConfig::new()
                    .checkable(true)
                    .show_line(true)
                    .default_expand_all(true),
                Self::asset_tree(),
            )
            .checked_keys(["materials", "mat-player", "mat-ground"])
            .selected_keys(["prefabs"])
            .size(320.0, 300.0),
        ));
        checkable_row.add_child(Box::new(
            Tree::new(
                TreeConfig::new().show_line(true).default_expand_all(true),
                Self::scene_tree(),
            )
            .selected_keys(["camera"])
            .size(320.0, 300.0),
        ));
        checkable_section.add_child(Box::new(checkable_row));
        container.add_child(Box::new(checkable_section));

        container.layout_children();

        Self { container }
    }
}
