//! 宿主状态原位投影及最近文档重建合同。
use super::super::*;

#[test]
fn document_states_override_only_owned_commands_and_clear_with_document() {
    let profile = EditorWorkbenchProfile {
        menu_factory: Some(factory),
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1280.0, 800.0, profile);
    let host = vec![EditorMenuItemState {
        command: "file/save_level".into(),
        disabled: true,
        checked: false,
    }];
    workbench.set_menu_item_states(host.clone());
    workbench.install_document_ui_profile(EditorWorkbenchProfile::default());
    let domain = vec![EditorMenuItemState {
        command: "file/save_level".into(),
        disabled: false,
        checked: false,
    }];
    assert!(workbench.set_document_menu_item_states(domain.clone()));
    assert!(!workbench.set_menu_item_states(host.clone()));
    assert!(!workbench.set_document_menu_item_states(domain));
    workbench.synchronize_menu_model();
    assert!(!workbench.menu.items[0].children[0].disabled);
    workbench.clear_document_ui_profile();
    workbench.synchronize_menu_model();
    assert!(workbench.menu.items[0].children[0].disabled);
    assert_eq!(workbench.read_state(|s| s.host_menu_states.clone()), host);
    assert!(workbench.read_state(|s| s.document_menu_states.is_empty()));
}

fn factory() -> Vec<MenuItem> {
    vec![MenuItem::new("file", "File").children(vec![
        MenuItem::new("save_level", "Save"),
        MenuItem::separator(),
        MenuItem::new("group", "Group").children(vec![MenuItem::new("view/lit", "Lit")]),
    ])]
}

#[test]
fn stable_host_projection_reuses_menu_and_recent_rebuild_retains_states_and_relative_commands() {
    let profile = EditorWorkbenchProfile {
        menu_factory: Some(factory),
        ..Default::default()
    };
    let mut workbench = EditorWorkbench::new_with_profile(1280.0, 800.0, profile);
    let states = vec![
        EditorMenuItemState {
            command: "file/save_level".into(),
            disabled: true,
            checked: false,
        },
        EditorMenuItemState {
            command: "view/lit".into(),
            disabled: false,
            checked: true,
        },
    ];
    let original = workbench.menu.items.as_ptr();
    assert!(workbench.set_menu_item_states(states.clone()));
    workbench.synchronize_menu_model();
    assert_eq!(workbench.menu.items.as_ptr(), original);
    assert!(workbench.menu.items[0].children[0].disabled);
    assert!(workbench.menu.items[0].children[2].children[0].checked);
    assert!(!workbench.set_menu_item_states(states));
    workbench.synchronize_menu_model();
    assert_eq!(workbench.menu.items.as_ptr(), original);
    workbench.set_scene_documents(EditorSceneDocumentModel {
        recent_paths: vec!["Assets/Scenes/Main.xorscene".into()],
        ..Default::default()
    });
    workbench.synchronize_menu_model();
    assert!(workbench.menu.items[0].children[0].disabled);
    assert!(workbench.menu.items[0].children[2].children[0].checked);
    assert!(
        workbench.menu.items[0]
            .children
            .iter()
            .any(|item| item.key == "open_recent_0")
    );
    assert!(workbench.editor_menu_items()[0].children[0].disabled);
    let mut changed = workbench.read_state(|state| state.host_menu_states.clone());
    changed[0].disabled = false;
    changed[1].checked = false;
    assert!(workbench.set_menu_item_states(changed));
    let current = workbench.menu.items.as_ptr();
    workbench.synchronize_menu_model();
    assert_eq!(workbench.menu.items.as_ptr(), current);
    assert!(!workbench.menu.items[0].children[0].disabled);
    assert!(!workbench.menu.items[0].children[2].children[0].checked);
}
