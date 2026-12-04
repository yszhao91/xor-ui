//! 真实双Runtime共享作者队列回归；无第二作者/队列夹具。
use super::*;
fn pair() -> (UiRuntime, UiRuntime) {
    let mut main = runtime("a.md", false);
    let tab = wb(&mut main)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "text:a.md")
        .unwrap();
    let id = wb(&mut main)
        .text_document_surface_identity("a.md")
        .unwrap();
    let request = wb(&mut main)
        .prepare_panel_detach(&tab, Point::new(1500., 300.))
        .unwrap();
    let detached = wb(&mut main)
        .detached_from_container(tab, request.container.clone(), 1440., 900.)
        .unwrap();
    let mut floating = UiRuntime::new(detached);
    wb(&mut main).commit_detach_request(request).unwrap();
    main.synchronize();
    wb(&mut floating).activate_detached_host();
    render(&mut main);
    render(&mut floating);
    assert!(
        wb(&mut floating)
            .visible_panel_keys()
            .contains(&"text:a.md".into()),
        "新发布text浮窗首帧无需重新激活原请求Tab"
    );
    assert_eq!(
        wb(&mut floating).text_document_surface_identity("a.md"),
        Some(id)
    );
    wb(&mut floating).set_text_document_embedded("a.md", true);
    floating.synchronize_native_focus(id, true);
    (main, floating)
}

#[test]
fn newly_published_text_float_first_frame_keeps_requested_tab() {
    let (_, mut floating) = pair();
    assert_eq!(
        wb(&mut floating)
            .all_panels()
            .iter()
            .map(|tab| tab.key.as_str())
            .collect::<Vec<_>>(),
        vec!["text:a.md"]
    );
    assert_eq!(wb(&mut floating).visible_tab_keys(), vec!["text:a.md"]);
}
#[test]
fn main_drain_cannot_consume_original_floating_runtime_paste() {
    let (mut main, mut floating) = pair();
    assert!(select(
        &mut floating,
        "a.md",
        1,
        "modified",
        vec![[1, 2, 1, 4]],
        true
    ));
    floating.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("中文🧩".into())));
    assert!(wb(&mut main).take_embedded_text_edits().is_empty());
    let edits = wb(&mut floating).take_embedded_text_edits();
    assert_eq!(edits.len(), 1, "主Runtime不得吞掉原浮窗待执行意图");
    assert_eq!(edits[0].path, "a.md");
    assert_eq!(edits[0].command, "paste");
    assert_eq!(edits[0].text.as_deref(), Some("中文🧩"));
    assert!(wb(&mut floating).take_embedded_text_edits().is_empty());
    assert_eq!(
        wb(&mut floating).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
}
#[test]
fn main_drain_cannot_reset_floating_original_history_barrier() {
    let (mut main, mut floating) = pair();
    wb(&mut floating)
        .edit_embedded_text_document("a.md", "新文档", "已编辑🧩")
        .unwrap();
    assert!(select(&mut floating, "a.md", 2, "modified", vec![], false));
    floating.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert!(wb(&mut main).take_embedded_text_edits().is_empty());
    assert!(wb(&mut floating).read_state(|s| s.text_documents["a.md"].embedded_pending_history));
    let edits = wb(&mut floating).take_embedded_text_edits();
    assert_eq!(edits.len(), 1, "主Runtime不得吞Undo并清除原历史屏障");
    assert_eq!(edits[0].command, "undo");
    wb(&mut floating)
        .embedded_text_document_history("a.md", "已编辑🧩", false)
        .unwrap();
    assert_eq!(
        wb(&mut floating).text_document_snapshot("a.md").unwrap().0,
        "新文档"
    );
}

#[test]
fn unpublished_candidate_cannot_consume_source_queue_or_focus() {
    let mut source = runtime("a.md", false);
    let focused = source.focused();
    assert!(select(
        &mut source,
        "a.md",
        1,
        "modified",
        vec![[1, 2, 1, 4]],
        true
    ));
    source.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "不能丢失".into(),
    )));
    let tab = wb(&mut source)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "text:a.md")
        .unwrap();
    let container = wb(&mut source).panel_container_for_tab(&tab.key).unwrap();
    let pending = wb(&mut source)
        .detached_from_container(tab, container, 1440., 900.)
        .unwrap();
    let mut pending = UiRuntime::new(pending);
    assert!(wb(&mut pending).take_embedded_text_edits().is_empty());
    assert_eq!(source.focused(), focused);
    assert!(pending.focused().is_none());
    let edits = wb(&mut source).take_embedded_text_edits();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].text.as_deref(), Some("不能丢失"));
}

#[test]
fn resource_drain_validates_original_input_before_take() {
    let mut source = runtime("a.md", false);
    assert!(select(
        &mut source,
        "a.md",
        1,
        "modified",
        vec![[1, 2, 1, 4]],
        true
    ));
    source.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        "冻结队列".into(),
    )));
    assert!(
        wb(&mut source)
            .take_embedded_text_edits_for_surfaces(&[])
            .is_empty()
    );
    let wrong = ComponentId::new_v4();
    assert!(
        wb(&mut source)
            .take_embedded_text_edits_for_surfaces(&[("a.md".into(), wrong)])
            .is_empty()
    );
    let id = wb(&mut source)
        .text_document_surface_identity("a.md")
        .unwrap();
    let edits = wb(&mut source).take_embedded_text_edits_for_surfaces(&[("a.md".into(), id)]);
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].text.as_deref(), Some("冻结队列"));
}
