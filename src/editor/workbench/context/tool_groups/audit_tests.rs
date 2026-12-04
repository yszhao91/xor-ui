//! 真实Workbench/Runtime中的搜索菜单与上层弹层生命周期，不增加输入作者。
use super::*;
use crate::{
    CommandPaletteItem, ComponentId, Input, KeyboardEvent, KeyboardEventType, UiRuntime,
    WindowEvent,
};
fn workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn search<R>(runtime: &mut UiRuntime, mut action: impl FnMut(&mut Input) -> R) -> R {
    let mut result = None;
    workbench(runtime).with_state(|state| {
        state.command_shelf.visit_children_mut(&mut |child| {
            if let Some(input) = child.as_any_mut().downcast_mut::<Input>() {
                result = Some(action(input));
            }
        })
    });
    result.expect("原Shelf搜索Input")
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
}
fn fixture() -> UiRuntime {
    let mut w = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            compact_shell: true,
            layout: EditorWorkbenchLayoutProfile {
                show_tool_shelf: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    w.set_host_managed_context_menu(true);
    w.set_document_tool_contribution(Some((
        "目录".into(),
        vec![
            CommandPaletteItem::new("command", "工具")
                .icon(SemanticIcon::Save)
                .tool_group("test.commands", "工具", ToolbarGroupStyle::IconsOnly),
        ],
    )));
    w.activate_panel_tab("tools");
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    render(&mut runtime);
    runtime
}
#[test]
fn full_native_right_sequence_on_shelf_search_uses_only_original_text_menu_and_enter() {
    let mut runtime = fixture();
    search(&mut runtime, |input| input.set_value("command"));
    render(&mut runtime);
    let point = search(&mut runtime, |input| {
        let (x, y) = input.transform.local_to_world(40.0, 12.0);
        Point::new(x, y)
    });
    for phase in [PointerPhase::Down, PointerPhase::Up, PointerPhase::Click] {
        runtime.dispatch_event(&UiEvent::pointer(point, PointerButton::Right, phase));
    }
    render(&mut runtime);
    assert!(search(&mut runtime, |input| input.text_context_menu_is_open()));
    assert!(!workbench(&mut runtime).context_menu.is_open());
    assert!(
        workbench(&mut runtime)
            .take_context_menu_request()
            .is_none(),
        "输入菜单不得落到领域Panel请求"
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        search(&mut runtime, |input| input.selected_text()).as_deref(),
        Some("command")
    );
    assert!(
        workbench(&mut runtime).take_host_commands().is_empty(),
        "文字菜单Enter不执行搜索命中的工具"
    );
}
#[test]
fn command_palette_blur_reaches_original_shelf_input_before_overlay_routing() {
    let mut runtime = fixture();
    let id = search(&mut runtime, |input| input.id());
    runtime.synchronize_native_focus(id, true);
    assert!(search(&mut runtime, |input| input.focused));
    let mut key = KeyboardEvent::new(KeyCode::P, KeyboardEventType::Down);
    key.ctrl = true;
    key.shift = true;
    runtime.dispatch_event(&UiEvent::Keyboard(key));
    assert!(workbench(&mut runtime).command_palette.is_open());
    assert!(
        !search(&mut runtime, |input| input.focused),
        "旧原Input必须收到Blur而非被新弹层拦截"
    );
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Focused));
    assert_eq!(runtime.focused(), None::<ComponentId>);
    let before = search(&mut runtime, |input| input.value().to_owned());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("不能串写旧搜索")));
    assert_eq!(
        search(&mut runtime, |input| input.value().to_owned()),
        before
    );
}
fn open_group_menu_with_original_search_focus(runtime: &mut UiRuntime) -> ComponentId {
    let id = search(runtime, |input| input.id());
    runtime.synchronize_native_focus(id, true);
    let w = workbench(runtime);
    let bounds = w
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "tools")
        .unwrap()
        .1;
    let point = (bounds.y as u32..bounds.bottom() as u32)
        .find_map(|y| {
            let point = Point::new(bounds.x + 20.0, y as f32 + 0.5);
            w.tool_group_at(point).map(|_| point)
        })
        .unwrap();
    // Click-only是原公开宿主协议；原非模态菜单打开后保留同一搜索焦点。
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Right,
        PointerPhase::Click,
    ));
    render(runtime);
    assert!(workbench(runtime).context_menu.is_open());
    assert_eq!(runtime.focused(), Some(id));
    id
}
#[test]
fn group_menu_closure_preserves_original_search_focus_and_input_owner() {
    let mut runtime = fixture();
    let id = open_group_menu_with_original_search_focus(&mut runtime);
    let w = workbench(&mut runtime);
    let key = w.context_menu.items[0].key.clone();
    let rect = w.context_menu.command_rect(&key).unwrap();
    let point = Point::new(rect.x + 10.0, rect.y + rect.height * 0.5);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert_eq!(
        runtime.focused(),
        Some(id),
        "菜单内Down由原遮罩消费，保留原焦点"
    );
    assert!(search(&mut runtime, |input| input.focused));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert_eq!(runtime.focused(), Some(id));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("保留原搜索")));
    assert_eq!(
        search(&mut runtime, |input| input.value().to_owned()),
        "保留原搜索"
    );
    assert!(workbench(&mut runtime).take_host_commands().is_empty());
}
#[test]
fn group_menu_native_focus_transfer_delivers_original_search_blur_before_overlay() {
    let mut runtime = fixture();
    let id = open_group_menu_with_original_search_focus(&mut runtime);
    // 使用原宿主焦点通知合同，实际发生失焦；不修改产品菜单的焦点政策。
    runtime.synchronize_native_focus(id, false);
    assert!(runtime.focused().is_none());
    assert!(!search(&mut runtime, |input| input.focused));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    let before = search(&mut runtime, |input| input.value().to_owned());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("不能串写")));
    assert_eq!(
        search(&mut runtime, |input| input.value().to_owned()),
        before
    );
}
