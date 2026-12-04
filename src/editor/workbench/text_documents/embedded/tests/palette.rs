//! 命令面板复用原 Runtime、菜单状态与作者；不能在焦点陷阱退出前执行。
use super::*;

fn open_palette(r: &mut UiRuntime) {
    let mut key = crate::KeyboardEvent::new(crate::KeyCode::P, crate::KeyboardEventType::Down);
    key.ctrl = true;
    key.shift = true;
    r.dispatch_event(&UiEvent::Keyboard(key));
    assert!(wb(r).command_palette.is_open());
}
fn invoke(r: &mut UiRuntime, key: &str) -> crate::RuntimeOutcome {
    r.dispatch_event(&UiEvent::Text(crate::TextEvent::new(key)));
    r.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter))
}

#[test]
fn palette_undo_restores_original_document_before_dispatch_and_never_queues_domain_undo() {
    let mut r = runtime("a.md", false);
    let id = r.focused();
    wb(&mut r)
        .edit_embedded_text_document("a.md", "新文档", "AB")
        .unwrap();
    select(&mut r, "a.md", 1, "modified", vec![], false);
    open_palette(&mut r);
    invoke(&mut r, "edit/undo");
    assert_eq!(r.focused(), id);
    assert!(!wb(&mut r).command_palette.is_open());
    let edits = wb(&mut r).take_embedded_text_edits();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].command, "undo");
    assert!(wb(&mut r).take_host_commands().is_empty());
    wb(&mut r)
        .embedded_text_document_history("a.md", "AB", false)
        .unwrap();
    assert_eq!(
        wb(&mut r).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
}

#[test]
fn palette_readonly_original_copy_and_disabled_history_follow_actual_text_owner() {
    let mut r = runtime("diff.md", true);
    select(&mut r, "diff.md", 1, "original", vec![[1, 1, 1, 4]], false);
    open_palette(&mut r);
    let result = invoke(&mut r, "edit/copy");
    assert_eq!(
        result.clipboard_commands,
        vec![ClipboardCommand::Write("旧🧩".into())]
    );
    open_palette(&mut r);
    invoke(&mut r, "edit/undo");
    assert!(
        wb(&mut r).command_palette.is_open(),
        "禁用命令不能激活或关闭面板"
    );
    assert!(wb(&mut r).take_host_commands().is_empty());
    assert!(wb(&mut r).take_embedded_text_edits().is_empty());
}

#[test]
fn palette_cannot_retarget_undo_when_original_document_is_hidden_or_reopened() {
    for reopen in [false, true] {
        let mut r = runtime("a.md", false);
        wb(&mut r)
            .edit_embedded_text_document("a.md", "新文档", "AB")
            .unwrap();
        select(&mut r, "a.md", 1, "modified", vec![], false);
        open_palette(&mut r);
        if reopen {
            wb(&mut r).close_text_document("a.md");
            wb(&mut r).open_text_document("a.md", "新作者".into());
            wb(&mut r).set_text_document_embedded("a.md", true);
        } else {
            wb(&mut r).open_text_document("b.md", "B".into());
        }
        invoke(&mut r, "edit/undo");
        assert!(wb(&mut r).take_embedded_text_edits().is_empty());
        assert!(wb(&mut r).take_host_commands().is_empty());
    }
}

#[test]
fn native_text_selection_survives_palette_focus_roundtrip_and_copies_original_text() {
    let mut r = runtime("a.md", false);
    wb(&mut r).set_text_document_embedded("a.md", false);
    r.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    open_palette(&mut r);
    let result = invoke(&mut r, "edit/copy");
    assert_eq!(
        result.clipboard_commands,
        vec![ClipboardCommand::Write("新文档".into())]
    );
    assert!(wb(&mut r).take_host_commands().is_empty());
}

#[test]
fn pointer_click_on_real_palette_result_restores_and_copies_original_document() {
    let mut r = runtime("a.md", false);
    let id = r.focused();
    select(&mut r, "a.md", 1, "modified", vec![[1, 1, 1, 4]], false);
    open_palette(&mut r);
    r.dispatch_event(&UiEvent::Text(crate::TextEvent::new("edit/copy")));
    render(&mut r);
    let palette = &wb(&mut r).command_palette;
    // 实际布局：搜索框高 44，下面第一条结果的中心；经过原按下/抬起/点击路径。
    let (x, y) = palette.transform.local_to_world(
        palette.config.width / 2.,
        44. + palette.config.row_height / 2.,
    );
    let point = crate::Point::new(x, y);
    r.dispatch_event(&UiEvent::pointer_down(point));
    r.dispatch_event(&UiEvent::pointer_up(point));
    let result = r.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        result.clipboard_commands,
        vec![ClipboardCommand::Write("新文档".into())]
    );
    assert_eq!(r.focused(), id);
    assert!(!wb(&mut r).command_palette.is_open());
    assert!(wb(&mut r).take_host_commands().is_empty());
}

#[test]
fn palette_scene_undo_without_text_owner_keeps_original_domain_command() {
    let mut r = UiRuntime::new(EditorWorkbench::new_with_profile(
        1440.,
        900.,
        EditorWorkbenchProfile {
            compact_shell: true,
            ..Default::default()
        },
    ));
    render(&mut r);
    open_palette(&mut r);
    invoke(&mut r, "edit/undo");
    assert!(wb(&mut r).take_embedded_text_edits().is_empty());
    let commands = wb(&mut r).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "edit/undo");
}
