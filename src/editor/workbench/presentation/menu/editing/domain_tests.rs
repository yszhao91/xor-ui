//! 文字菜单不能替代 CAD 原有的几何剪贴板及领域准入。
use super::*;
use crate::{Theme, UiRuntime};
fn menus() -> Vec<MenuItem> {
    vec![MenuItem::new("edit", "编辑").children(vec![MenuItem::new("copy", "复制")])]
}
fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn click(runtime: &mut UiRuntime, key: &str) -> crate::RuntimeOutcome {
    let rect = wb(runtime).menu_command_rect(key).unwrap();
    let p = Point::new(rect.x + 10., rect.y + rect.height * 0.5);
    runtime.dispatch_event(&UiEvent::pointer_down(p));
    runtime.dispatch_event(&UiEvent::pointer_up(p));
    runtime.dispatch_event(&UiEvent::pointer_click(p))
}
#[test]
fn host_geometry_copy_remains_enabled_and_uses_original_host_command() {
    let profile = EditorWorkbenchProfile {
        menu_factory: Some(menus),
        ..Default::default()
    };
    let root = EditorWorkbench::new_with_profile(1440., 900., profile);
    root.set_menu_item_states(vec![EditorMenuItemState {
        command: "edit/copy".into(),
        disabled: false,
        checked: false,
    }]);
    let mut runtime = UiRuntime::new(root);
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
    click(&mut runtime, "edit");
    assert!(!wb(&mut runtime).menu.items[0].children[0].disabled);
    assert!(
        click(&mut runtime, "edit/copy")
            .clipboard_commands
            .is_empty()
    );
    assert_eq!(
        wb(&mut runtime)
            .take_host_commands()
            .iter()
            .map(|c| c.key.as_str())
            .collect::<Vec<_>>(),
        vec!["edit/copy"]
    );
}
