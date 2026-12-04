//! 原Runtime宽Ribbon键盘Before：不伪造Focus/Context，不直接调用activate_key。
use super::*;
use crate::{KeyCode, KeyboardEvent, KeyboardEventType, WindowEvent};

const FIRST: &str = "ribbon/command/keyboard-probe/first";
const SECOND: &str = "ribbon/command/keyboard-probe/second";

fn fixture() -> UiRuntime {
    let mut w = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            compact_shell: false,
            grouped_toolbar: true,
            show_edit_mode_stack: true,
            tool_shelf_menu_keys: &["file"],
            ..Default::default()
        },
    );
    let mut disabled = CommandPaletteItem::new("keyboard-probe/disabled", "禁用关闭")
        .icon(SemanticIcon::Close)
        .tool_group("probe.file", "文件", ToolbarGroupStyle::IconsOnly);
    disabled.disabled = true;
    assert!(w.set_document_tool_contribution(Some((
        "原文档工具贡献接口".into(),
        vec![
            CommandPaletteItem::new("keyboard-probe/first", "保存")
                .icon(SemanticIcon::Save)
                .tool_group("probe.file", "文件", ToolbarGroupStyle::IconsOnly),
            disabled,
            CommandPaletteItem::new("keyboard-probe/second", "查找")
                .icon(SemanticIcon::Search)
                .tool_group("probe.navigation", "导航", ToolbarGroupStyle::IconAndText),
        ],
    ))));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    frame(&mut runtime);
    let w = root(&mut runtime);
    assert_eq!(w.toolbar.config.appearance, ToolbarAppearance::Ribbon);
    assert_eq!(w.toolbar.item_rect(FIRST).unwrap().width, 28.0);
    assert!(w.toolbar.item_rect(SECOND).unwrap().width > 28.0);
    assert!(w.take_host_commands().is_empty());
    runtime
}

fn take_commands(runtime: &mut UiRuntime) -> Vec<String> {
    root(runtime)
        .take_host_commands()
        .into_iter()
        .map(|command| command.key)
        .collect()
}

fn key(runtime: &mut UiRuntime, key: KeyCode, shift: bool, repeat: bool) {
    dispatch(
        runtime,
        UiEvent::Keyboard(KeyboardEvent {
            shift,
            repeat,
            ..KeyboardEvent::new(key, KeyboardEventType::Down)
        }),
    );
}

fn first_pointer_action(runtime: &mut UiRuntime) {
    let rect = root(runtime).toolbar_item_rect(FIRST).unwrap();
    click(
        runtime,
        Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5),
    );
    assert_eq!(take_commands(runtime), ["keyboard-probe/first"]);
}

#[test]
fn wide_ribbon_keyboard_before_tab_reaches_original_toolbar_and_shift_tab_leaves() {
    let mut runtime = fixture();
    let id = root(&mut runtime).toolbar.focus_id();
    let mut reached = false;
    // 有限遍历实际可见树；只发原Tab，不向FocusManager塞ID或直接派Focus。
    for _ in 0..128 {
        key(&mut runtime, KeyCode::Tab, false, false);
        if runtime.focused() == Some(id) {
            reached = true;
            break;
        }
    }
    assert!(reached, "可见宽Ribbon原Toolbar应参与同一Runtime Tab顺序");
    assert_eq!(root(&mut runtime).toolbar.focused_key(), Some(FIRST));
    assert!(take_commands(&mut runtime).is_empty(), "导航不能执行命令");
    key(&mut runtime, KeyCode::Tab, true, false);
    assert_ne!(runtime.focused(), Some(id));
    assert!(root(&mut runtime).toolbar.focus_indicator_key().is_none());
}

#[test]
fn wide_ribbon_keyboard_before_arrows_enter_space_use_one_original_queue_across_styles() {
    let mut runtime = fixture();
    // 先证明同一最终按钮/原宿主队列的鼠标路径有效，避免拿命令缺资格冒充键盘缺口。
    first_pointer_action(&mut runtime);
    key(&mut runtime, KeyCode::Right, false, false);
    key(&mut runtime, KeyCode::Enter, false, false);
    assert_eq!(take_commands(&mut runtime), ["keyboard-probe/second"]);
    assert_eq!(root(&mut runtime).toolbar.focused_key(), Some(SECOND));
    key(&mut runtime, KeyCode::Enter, false, true);
    dispatch(
        &mut runtime,
        UiEvent::Keyboard(KeyboardEvent::new(KeyCode::Enter, KeyboardEventType::Up)),
    );
    assert!(
        take_commands(&mut runtime).is_empty(),
        "重复/尾Up不能再执行"
    );
    key(&mut runtime, KeyCode::Left, false, false);
    key(&mut runtime, KeyCode::Space, false, false);
    assert_eq!(take_commands(&mut runtime), ["keyboard-probe/first"]);
    key(&mut runtime, KeyCode::Down, false, false);
    assert_eq!(root(&mut runtime).toolbar.focused_key(), Some(SECOND));
    key(&mut runtime, KeyCode::Up, false, false);
    assert_eq!(root(&mut runtime).toolbar.focused_key(), Some(FIRST));
    key(&mut runtime, KeyCode::Space, false, true);
    assert!(take_commands(&mut runtime).is_empty());
    assert!(!root(&mut runtime).read_state(|s| s.play_mode));
}

#[test]
fn wide_ribbon_keyboard_before_window_blur_never_replays_hovered_toolbar_action() {
    let mut runtime = fixture();
    first_pointer_action(&mut runtime);
    dispatch(&mut runtime, UiEvent::Window(WindowEvent::Unfocused));
    assert_eq!(runtime.focused(), None);
    assert!(root(&mut runtime).toolbar.focus_indicator_key().is_none());
    key(&mut runtime, KeyCode::Enter, false, false);
    key(&mut runtime, KeyCode::Space, false, false);
    assert!(take_commands(&mut runtime).is_empty());
}

#[path = "keyboard_before/boundaries.rs"]
mod boundaries;
