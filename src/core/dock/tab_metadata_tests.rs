//! 原Dock精确key重映射与旧输入收据失效。
use super::*;
use crate::core::UiRuntime;
fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut dock = DockLayout::new(Rect::new(0., 0., 640., 400.))
        .with_root(DockNode::Panel {
            id: "files".into(),
            container: DockContainerMetadata::default(),
            tabs: vec![
                PanelTab::new("text:a.md", "a.md"),
                PanelTab::new("other", "其它"),
            ],
            active_tab: 1,
        })
        .with_content_key_resolver(|key| {
            if key.starts_with("text:") {
                "text"
            } else {
                key
            }
        });
    dock.layout();
    UiRuntime::new(dock)
}
fn update(source: &str, target: &str, label: &str, icon: Option<&str>) -> DockTabMetadataUpdate {
    DockTabMetadataUpdate {
        source: source.into(),
        target: target.into(),
        label: label.into(),
        icon: icon.map(str::to_owned),
    }
}
fn assert_unknown_source_preserves_original_drag() {
    let mut runtime = fixture();
    let bounds = root(&mut runtime).tab_header_rect("other").unwrap();
    let point = Point::new(bounds.x + 8., bounds.y + 12.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(900., 200.)));
    assert!(
        root(&mut runtime).is_dragging_panel(),
        "原真实Down/Move必须已经开始拖动"
    );
    let capture = runtime.pointer_capture().expect("原拖动必须已捕获");
    let before = serde_json::to_value(&root(&mut runtime).root).unwrap();
    let queued = root(&mut runtime).drag_events.len();
    assert_eq!(
        root(&mut runtime)
            .apply_tab_metadata_updates(&[update("text", "text:new.rs", "new.rs", None)])
            .unwrap(),
        0
    );
    runtime.synchronize();
    assert!(
        root(&mut runtime).is_dragging_panel(),
        "无匹配源不得取消原拖动"
    );
    assert_eq!(runtime.pointer_capture(), Some(capture));
    assert_eq!(
        root(&mut runtime).drag_events.len(),
        queued,
        "不得新增Cancelled事件"
    );
    assert_eq!(
        serde_json::to_value(&root(&mut runtime).root).unwrap(),
        before
    );
}
#[test]
fn dock_batch_rekey_uses_exact_identity_and_rejects_whole_colliding_batch() {
    assert_unknown_source_preserves_original_drag();
    let mut runtime = fixture();
    let before = serde_json::to_value(&root(&mut runtime).root).unwrap();
    assert_eq!(
        root(&mut runtime)
            .apply_tab_metadata_updates(&[update("text", "text:new.rs", "new.rs", None)])
            .unwrap(),
        0
    );
    for plan in [
        vec![
            update("text:a.md", "text:new.rs", "new.rs", None),
            update("other", "text:a.md", "bad", None),
        ],
        vec![
            update("text:a.md", "same", "bad", None),
            update("other", "same", "bad", None),
        ],
    ] {
        assert!(
            root(&mut runtime)
                .apply_tab_metadata_updates(&plan)
                .is_err()
        );
        assert_eq!(
            serde_json::to_value(&root(&mut runtime).root).unwrap(),
            before
        );
    }
    let ids = root(&mut runtime)
        .panel("files")
        .unwrap()
        .tabs
        .iter()
        .map(PanelTab::instance_id)
        .collect::<Vec<_>>();
    let plan = [
        update("text:a.md", "text:new.rs", "new.rs", Some("actual-icon")),
        update("other", "renamed-other", "新其它", None),
    ];
    assert_eq!(
        root(&mut runtime)
            .apply_tab_metadata_updates(&plan)
            .unwrap(),
        2
    );
    let panel = root(&mut runtime).panel("files").unwrap();
    assert_eq!(
        panel
            .tabs
            .iter()
            .map(PanelTab::instance_id)
            .collect::<Vec<_>>(),
        ids
    );
    assert_eq!(panel.tabs[0].key, "text:new.rs");
    assert_eq!(panel.tabs[0].label, "new.rs");
    assert_eq!(panel.tabs[0].icon.as_deref(), Some("actual-icon"));
    assert_eq!(panel.tabs[1].key, "renamed-other");
    assert_eq!(panel.active_tab, 1);
}
#[test]
fn dock_batch_rekey_cancels_old_drag_and_detach_but_fresh_instance_remains_usable() {
    let mut runtime = fixture();
    let old = root(&mut runtime).panel("files").unwrap().tabs[0].clone();
    let request = root(&mut runtime)
        .prepare_panel_detach(&old, Point::new(900., 200.))
        .unwrap();
    let bounds = root(&mut runtime).tab_header_rect(&old.key).unwrap();
    let point = Point::new(bounds.x + 8., bounds.y + 12.);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(900., 200.)));
    assert!(root(&mut runtime).is_dragging_panel());
    root(&mut runtime)
        .apply_tab_metadata_updates(&[update(&old.key, "text:b.md", "b.md", None)])
        .unwrap();
    runtime.synchronize();
    assert_eq!(runtime.pointer_capture(), None);
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(900., 200.)));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(900., 200.)));
    assert!(!root(&mut runtime).is_dragging_panel());
    assert!(root(&mut runtime).take_detach_requests().is_empty());
    assert!(!root(&mut runtime).can_commit_detach_request(&request));
    let rejected = root(&mut runtime)
        .commit_detach_request(request)
        .unwrap_err();
    root(&mut runtime).cancel_detach_request(*rejected);
    let renamed = root(&mut runtime).panel("files").unwrap().tabs[0].clone();
    assert_eq!(renamed.instance_id(), old.instance_id());
    let fresh = root(&mut runtime)
        .prepare_panel_detach(&renamed, point)
        .unwrap();
    assert!(root(&mut runtime).can_commit_detach_request(&fresh));
}
