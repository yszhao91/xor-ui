//! 原Runtime创建手势：取消旧尾静默，新鲜手势和Click-only仍归原Input。
use super::*;

fn fixture(key: &'static str) -> (UiRuntime, Point) {
    let view = workbench();
    let rect = panel(&view);
    let header = view.read_state(|s| chrome::sections(rect, &s.project_browser.chrome)[0].0);
    let bounds = chrome::actions(header)
        .into_iter()
        .find(|(_, action, _, _)| *action == key)
        .expect("原创建动作实际存在于Explorer标题栏")
        .0;
    let point = Point::new(
        bounds.x + bounds.width * 0.5,
        bounds.y + bounds.height * 0.5,
    );
    let mut runtime = UiRuntime::new(view);
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert!(root(&mut runtime).read_state(|s| s.project_browser.inline.is_none()));
    (runtime, point)
}

fn assert_original_input(runtime: &mut UiRuntime, key: &str) {
    let input = root(runtime).read_state(|s| {
        let edit = s
            .project_browser
            .inline
            .as_ref()
            .expect("合法新手势必须打开原Input");
        assert_eq!(edit.action, key);
        assert!(edit.input.value().is_empty());
        edit.input.id()
    });
    assert_eq!(runtime.focused(), Some(input));
    assert!(
        root(runtime).take_host_commands().is_empty(),
        "命名未确认不得排文件写入"
    );
}

fn cancelled_tail(key: &'static str, with_up: bool) {
    let (mut runtime, point) = fixture(key);
    let id = root(&mut runtime).component_id;
    let before = root(&mut runtime).read_state(|s| {
        (
            s.project_browser.pages.clone(),
            s.project_browser.selected.clone(),
        )
    });
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert_eq!(
        root(&mut runtime).read_state(|s| s.project_browser.chrome.hovered),
        Some(chrome::ChromeHit::Action(key))
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .consumed
    );
    assert_eq!(
        runtime.focused(),
        Some(id),
        "必须抵达原Chrome Down的真实焦点请求"
    );
    assert!(root(&mut runtime).read_state(|s| s.project_browser.inline.is_none()));
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert!(
        runtime.focused().is_none(),
        "必须经过原Runtime失焦/取消分发"
    );
    assert!(root(&mut runtime).read_state(|s| s.project_browser.inline.is_none()));
    if with_up {
        runtime.dispatch_event(&UiEvent::pointer_up(point));
    }
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(
        root(&mut runtime).read_state(|s| s.project_browser.inline.is_none()),
        "取消后的旧尾不可打开命名Input: key={key}, with_up={with_up}"
    );
    assert!(runtime.focused().is_none(), "旧创建尾不能抢回焦点");
    assert_eq!(
        root(&mut runtime).read_state(|s| {
            (
                s.project_browser.pages.clone(),
                s.project_browser.selected.clone(),
            )
        }),
        before
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Focused));
    click(&mut runtime, point);
    assert_original_input(&mut runtime, key);
}

fn click_only(key: &'static str) {
    let (mut runtime, point) = fixture(key);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_original_input(&mut runtime, key);
}

#[test]
fn new_file_unfocused_native_click_tail_stays_silent() {
    cancelled_tail("project/new_file", false);
}

#[test]
fn new_file_unfocused_up_click_tail_stays_silent() {
    cancelled_tail("project/new_file", true);
}

#[test]
fn new_folder_unfocused_native_click_tail_stays_silent() {
    cancelled_tail("project/new_folder", false);
}

#[test]
fn new_folder_unfocused_up_click_tail_stays_silent() {
    cancelled_tail("project/new_folder", true);
}

#[test]
fn new_file_click_only_keeps_original_inline_input() {
    click_only("project/new_file");
}

#[test]
fn new_folder_click_only_keeps_original_inline_input() {
    click_only("project/new_folder");
}
