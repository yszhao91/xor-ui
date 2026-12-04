//! 原PTY队列不被隐藏候选启动、重置或消费；身份与原缓冲在接纳后仍同一。
use super::*;
#[test]
fn dock_transfer_pending_terminal_preserves_original_sessions_handles_and_requests() {
    let mut source = fixture();
    wb(&mut source).show_panel_raw("terminal");
    render(&mut source);
    let ids = wb(&mut source).read_state(|s| {
        s.terminal
            .entries
            .iter()
            .map(|(id, v)| (*id, v.id()))
            .collect::<Vec<_>>()
    });
    let handle = wb(&mut source).terminal_handle();
    handle.take_requests();
    handle.request_start();
    handle.send_input(b"xor-original-input".to_vec()).unwrap();
    handle.push_output(b"xor-original-screen");
    let request = request(&mut source, "terminal");
    let mut destination = pending(&mut source, &request);
    disturb_pending(&mut destination);
    assert_eq!(
        wb(&mut destination).read_state(|s| s
            .terminal
            .entries
            .iter()
            .map(|(id, v)| (*id, v.id()))
            .collect::<Vec<_>>()),
        ids
    );
    assert_eq!(
        handle.take_requests(),
        vec![
            crate::TerminalRequest::Start,
            crate::TerminalRequest::Input(b"xor-original-input".to_vec())
        ]
    );
    assert!(
        wb(&mut destination)
            .terminal_handle()
            .contents()
            .contains("xor-original-screen")
    );
    wb(&mut source).cancel_detach_request(request);
    drop(destination);
    let (_, rect) = wb(&mut source)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "terminal")
        .unwrap();
    click(&mut source, EditorWorkbench::dock_content_rect(rect));
    source.dispatch_event(&UiEvent::Text(crate::TextEvent::new("after-cancel")));
    assert_eq!(
        handle.take_requests(),
        vec![crate::TerminalRequest::Input(b"after-cancel".to_vec())]
    );
    assert_eq!(source.focused(), Some(ids[0].1));
}
#[test]
fn dock_transfer_failed_batch_return_preserves_both_actual_source_runtimes_and_authors() {
    let mut main = fixture();
    wb(&mut main).open_chat_editor("chat:return", model("return"));
    let chat_request = request(&mut main, "chat:return");
    let mut floating = pending(&mut main, &chat_request);
    wb(&mut main).commit_detach_request(chat_request).unwrap();
    main.synchronize();
    wb(&mut floating).activate_detached_host();
    render(&mut floating);
    let author = snapshot(&mut floating, "chat:return");
    let unknown = crate::DockContainerMetadata {
        role: Some("plugin.unavailable".into()),
        empty: crate::DockEmptyBehavior::Remove,
    };
    // 第二原来源是真实文本浮窗，最后插件槽已收拢，不能用伪Tab替代失败保全。
    wb(&mut main).open_text_document("plugin.md", "插件原文".into());
    wb(&mut main)
        .edit_text_document_buffer("plugin.md", "插件原文", "插件编辑稿")
        .unwrap();
    let text = wb(&mut main)
        .dock_layout
        .take_tab_by_key("text:plugin.md")
        .unwrap();
    assert!(wb(&mut main).dock_layout.attach_tab_at_edge(
        text,
        crate::DockDirection::Right,
        unknown
    ));
    let plugin_request = request(&mut main, "text:plugin.md");
    let mut plugin = pending(&mut main, &plugin_request);
    wb(&mut main).commit_detach_request(plugin_request).unwrap();
    main.synchronize();
    wb(&mut plugin).activate_detached_host();
    render(&mut plugin);
    let plugin_input = wb(&mut plugin)
        .text_document_surface_identity("plugin.md")
        .unwrap();
    let plugin_tab = wb(&mut plugin).dock_layout.all_tabs()[0].clone();
    let plugin_container = wb(&mut plugin)
        .panel_container_for_tab("text:plugin.md")
        .unwrap();
    let original = serde_json::to_value(wb(&mut main).dock_layout_snapshot()).unwrap();
    let tab = wb(&mut floating).dock_layout.all_tabs()[0].clone();
    assert!(
        wb(&mut main)
            .reattach_panels_in_containers(vec![
                (tab.clone(), request_container()),
                (plugin_tab.clone(), plugin_container)
            ])
            .is_err()
    );
    assert_eq!(
        serde_json::to_value(wb(&mut main).dock_layout_snapshot()).unwrap(),
        original
    );
    assert_eq!(snapshot(&mut floating, "chat:return"), author);
    assert!(wb(&mut floating).dock_layout.contains_tab_key(&tab.key));
    let chat_input_rect = panel(&mut floating, "chat:return", false);
    click(&mut floating, chat_input_rect);
    floating.dispatch_event(&UiEvent::Text(crate::TextEvent::new("原浮窗继续")));
    assert!(
        snapshot(&mut floating, "chat:return")
            .draft
            .contains("原浮窗继续")
    );
    let rect = wb(&mut plugin).dock_layout.get_active_panel_rects()[0].1;
    click(&mut plugin, Rect::new(rect.x + 40., rect.y + 70., 4., 4.));
    assert_eq!(plugin.focused(), Some(plugin_input));
    plugin.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(
        wb(&mut plugin)
            .text_document_snapshot("plugin.md")
            .unwrap()
            .0,
        "插件原文"
    );
    assert_eq!(
        wb(&mut plugin).dock_layout.all_tabs()[0].instance_id(),
        plugin_tab.instance_id()
    );
    assert!(
        wb(&mut main)
            .external_panel_keys()
            .contains(&"text:plugin.md".into())
    );
}
fn request_container() -> crate::DockContainerMetadata {
    workspace::containers::metadata(workspace::view_regions::ViewRegion::Editor)
}
