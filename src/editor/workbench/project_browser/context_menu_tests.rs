//! 新建目录跨菜单层级仍派发同一命令；选择和剪贴板门禁使用原目录事实。
use super::*;
use crate::{Component, ContextMenu, EventCtx};
fn factory() -> Vec<MenuItem> {
    vec![MenuItem::new("code", "代码").children(vec![MenuItem::new("project/new_text/rs", "Rust")])]
}
#[test]
fn project_context_reuses_factory_and_keyboard_emits_absolute_command() {
    let mut workbench = EditorWorkbench::new_with_profile(
        1200.0,
        800.0,
        EditorWorkbenchProfile {
            project_creation_menu_factory: Some(factory),
            ..Default::default()
        },
    );
    workbench.enable_project_browser("Project");
    let menu_items = items(&workbench);
    assert_eq!(
        menu_items
            .iter()
            .find(|item| item.key == "project/cut")
            .unwrap()
            .icon,
        Some(SemanticIcon::Cut)
    );
    for key in [
        "project/open",
        "project/open_text",
        "project/rename",
        "project/copy",
        "project/paste",
        "project/delete",
    ] {
        assert!(
            menu_items
                .iter()
                .find(|item| item.key == key)
                .unwrap()
                .disabled
        );
    }
    let new = menu_items
        .into_iter()
        .find(|item| item.key == "new")
        .unwrap();
    let mut menu = ContextMenu::new(vec![new]);
    menu.open_at(Point::new(10.0, 10.0));
    let mut ctx = EventCtx::default();
    for key in [
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Right,
        KeyCode::Enter,
    ] {
        Component::handle_event(&mut menu, &mut ctx, &UiEvent::key_down(key));
    }
    assert_eq!(
        menu.take_clicked_key().as_deref(),
        Some("project/new_text/rs")
    );
    workbench.set_menu_item_states(vec![EditorMenuItemState {
        command: "project/new_text/rs".into(),
        disabled: true,
        checked: false,
    }]);
    let new = items(&workbench)
        .into_iter()
        .find(|item| item.key == "new")
        .unwrap();
    assert!(new.children[0].children[0].disabled);
}
