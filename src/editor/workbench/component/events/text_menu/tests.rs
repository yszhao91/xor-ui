//! 产品工作台的真实文本菜单路由，不能退化成对象菜单或 AI 发送。
use super::*;
use crate::{ClipboardCommand, PointerButton, PointerEvent, PointerPhase, Theme, UiRuntime};

fn root_workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn right(point: Point) -> UiEvent {
    UiEvent::Pointer(PointerEvent {
        x: point.x,
        y: point.y,
        event_type: PointerPhase::Down,
        button: PointerButton::Right,
        modifiers: Default::default(),
    })
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
}

#[test]
fn hierarchy_input_menu_owns_copy_and_preserves_query_without_object_commands() {
    let workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.with_state(|state| state.hierarchy_search.set_value("Cube"));
    let mut runtime = UiRuntime::new(workbench);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    render(&mut runtime);
    let point = root_workbench(&mut runtime).read_state(|state| {
        let (x, y) = state.hierarchy_search.transform.local_to_world(40.0, 16.0);
        Point::new(x, y)
    });
    runtime.dispatch_event(&right(point));
    render(&mut runtime);
    assert!(
        root_workbench(&mut runtime)
            .read_state(|state| state.hierarchy_search.text_context_menu_is_open())
    );
    assert!(!root_workbench(&mut runtime).context_menu.is_open());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter)); // 全选。
    runtime.dispatch_event(&right(point));
    render(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home)); // 剪切。
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down)); // 复制。
    let copy = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        copy.clipboard_commands,
        vec![ClipboardCommand::Write("Cube".into())]
    );
    assert_eq!(
        root_workbench(&mut runtime).read_state(|state| state.hierarchy_search.value().to_string()),
        "Cube"
    );
    assert!(root_workbench(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn ai_input_menu_enter_selects_text_without_sending_prompt() {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    assert!(workbench.activate_panel_tab("ai_assistant"));
    workbench.with_state(|state| state.ai_input.set_value("不应发送到模型"));
    let mut runtime = UiRuntime::new(workbench);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    render(&mut runtime);
    let point = root_workbench(&mut runtime).read_state(|state| {
        let (x, y) = state.ai_input.transform.local_to_world(40.0, 16.0);
        Point::new(x, y)
    });
    runtime.dispatch_event(&right(point));
    render(&mut runtime);
    assert!(
        root_workbench(&mut runtime).read_state(|state| state.ai_input.text_context_menu_is_open())
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        root_workbench(&mut runtime).read_state(|state| state.ai_input.selected_text()),
        Some("不应发送到模型".into())
    );
    assert!(root_workbench(&mut runtime).take_host_commands().is_empty());
}
