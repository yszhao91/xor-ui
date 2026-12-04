//! 通用插件范围走真实菜单/Ribbon/Shelf；不使用CAD ID或另一份菜单状态。
use super::*;
use crate::{SemanticIcon as I, ToolbarButtonSpec};

fn menus() -> Vec<MenuItem> {
    vec![
        MenuItem::new("file", "File").children(vec![MenuItem::new("save", "Save")]),
        MenuItem::new("edit", "Edit").children(vec![MenuItem::new("copy", "Copy")]),
        MenuItem::new("create", "Create").children(vec![MenuItem::new("add", "Add").icon(I::Mesh)]),
        MenuItem::new("modify", "Modify")
            .children(vec![MenuItem::new("change", "Change").icon(I::Scale)]),
    ]
}
const FALLBACK: [ToolbarButtonSpec; 1] = [ToolbarButtonSpec {
    key: "line",
    label: "Line",
    tooltip_key: "Line",
    command_key: None,
    icon: I::Line,
    width: 28.0,
    tool: Some(SceneToolMode::Line),
}];
fn fixture() -> EditorWorkbench {
    let mut workbench = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            menu_factory: Some(menus),
            tool_shelf_menu_keys: &["create", "modify"],
            toolbar_wide: &FALLBACK,
            grouped_toolbar: true,
            show_edit_mode_stack: true,
            ..Default::default()
        },
    );
    for id in ["scope.outer", "scope.generic", "scope.empty"] {
        let mode = SceneEditModeDescriptor::new(SceneEditModeId::new(id), id, I::Tools);
        let mode = match id {
            "scope.outer" => mode.tool_menu_scope(["modify"]),
            "scope.empty" => mode.tool_menu_scope(std::iter::empty::<&str>()),
            _ => mode,
        };
        workbench.register_scene_edit_mode(mode);
    }
    workbench.update_transform(&Transform2D::identity());
    workbench
}
fn categories(workbench: &mut EditorWorkbench) -> Vec<String> {
    workbench.synchronize_toolbar_model();
    workbench
        .toolbar
        .items
        .iter()
        .filter_map(|item| {
            item.key
                .strip_prefix("ribbon/category/")
                .map(str::to_string)
        })
        .collect()
}
fn shelf(workbench: &EditorWorkbench) -> Vec<String> {
    workbench.read_state(|state| {
        state
            .command_shelf
            .items()
            .iter()
            .map(|i| i.action_id.clone())
            .collect()
    })
}

#[test]
fn plugin_scope_filters_both_real_consumers_but_keeps_basic_menus_and_disabled_commands() {
    let mut workbench = fixture();
    workbench.enter_scene_edit_mode(SceneEditModeId::new("scope.outer"));
    assert_eq!(categories(&mut workbench), ["modify"]);
    assert_eq!(shelf(&workbench), ["modify/change"]);
    let basic = workbench.editor_menu_items();
    assert!(basic.iter().any(|m| m.key == "file"));
    assert!(basic.iter().any(|m| m.key == "edit"));
    let original = workbench
        .toolbar_item_rect("ribbon/command/modify/change")
        .unwrap();
    for disabled in [true, false, true] {
        workbench.set_menu_item_states(vec![EditorMenuItemState {
            command: "modify/change".into(),
            disabled,
            checked: false,
        }]);
        assert_eq!(categories(&mut workbench), ["modify"]);
        assert_eq!(shelf(&workbench), ["modify/change"]);
        assert_eq!(
            workbench.toolbar_item_rect("ribbon/command/modify/change"),
            Some(original)
        );
        assert_eq!(
            workbench.read_state(|state| state.command_shelf.items()[0].disabled),
            disabled
        );
    }
    assert!(workbench.replace_scene_model(EditorSceneModel::new(
        vec![EditorEntity::new("selection-test", "测试对象")],
        vec![crate::InspectorDocument::new(
            vec!["selection-test".into()],
            vec![]
        )],
    )));
    // 返回值只表示选择是否变化；原模型投影可能已选中首个对象。
    let _ = workbench.set_selected_entity_id("selection-test");
    assert_eq!(workbench.selected_entity_ids(), ["selection-test"]);
    assert_eq!(categories(&mut workbench), ["modify"]);
    assert_eq!(shelf(&workbench), ["modify/change"]);
}

#[test]
fn nested_none_inherits_empty_overrides_and_pop_restores_scope_without_static_tool_leak() {
    let mut workbench = fixture();
    assert_eq!(categories(&mut workbench), ["create", "modify"]);
    assert!(
        shelf(&workbench)
            .iter()
            .any(|key| key == "shelf/toolbar/line")
    );
    workbench.enter_scene_edit_mode(SceneEditModeId::new("scope.outer"));
    assert_eq!(categories(&mut workbench), ["modify"]);
    workbench.enter_scene_edit_mode(SceneEditModeId::new("scope.generic"));
    assert_eq!(
        categories(&mut workbench),
        ["modify"],
        "None不能越过外层明确范围"
    );
    assert_eq!(shelf(&workbench), ["modify/change"]);
    workbench.enter_scene_edit_mode(SceneEditModeId::new("scope.empty"));
    assert!(categories(&mut workbench).is_empty());
    assert!(shelf(&workbench).is_empty(), "显式空范围不能补回静态Line");
    workbench.exit_scene_edit_mode();
    assert_eq!(categories(&mut workbench), ["modify"]);
    workbench.exit_scene_edit_mode();
    assert_eq!(categories(&mut workbench), ["modify"]);
    workbench.exit_scene_edit_mode();
    assert_eq!(categories(&mut workbench), ["create", "modify"]);
    assert!(
        shelf(&workbench)
            .iter()
            .any(|key| key == "shelf/toolbar/line")
    );
}

#[test]
fn non_cad_all_none_modes_preserve_original_profile_categories_and_fallback() {
    let mut workbench = fixture();
    workbench.enter_scene_edit_mode(SceneEditModeId::new("scope.generic"));
    assert_eq!(categories(&mut workbench), ["create", "modify"]);
    let entries = shelf(&workbench);
    assert!(entries.iter().any(|key| key == "create/add"));
    assert!(entries.iter().any(|key| key == "modify/change"));
    assert!(entries.iter().any(|key| key == "shelf/toolbar/line"));
}
