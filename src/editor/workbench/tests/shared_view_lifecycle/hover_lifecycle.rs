//! 原hover来源在关闭、搬迁和同key重开时撤销，后来的新宿主不被旧Leave清理。
use super::{
    fixture::*,
    hover::{hovered_pair, leave},
    *,
};

#[test]
fn hierarchy_hover_close_reopen_same_key_revokes_old_instance() {
    let (mut source, _target) = hovered_pair();
    let original = root(&mut source).panel_tab_instance("hierarchy").unwrap();
    assert!(root(&mut source).dock_layout.close_tab_by_key("hierarchy"));
    assert!(root(&mut source).show_panel_raw("hierarchy"));
    assert_ne!(
        root(&mut source).panel_tab_instance("hierarchy"),
        Some(original)
    );
    source.synchronize();
    assert!(root(&mut source).read_state(|s| s.hovered_entity_id.is_none()));
}
#[test]
fn hierarchy_hover_transfer_then_new_hover_survives_old_source_leave() {
    let (mut source, mut target) = hovered_pair();
    let tab = root(&mut source)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "hierarchy")
        .unwrap();
    let original = tab.instance_id();
    let container = root(&mut source).panel_container_for_tab(&tab.key).unwrap();
    let request = root(&mut source)
        .prepare_panel_detach(&tab, Point::new(20.0, 20.0))
        .unwrap();
    assert!(
        root(&mut target)
            .reattach_panel_in_container(tab, container)
            .unwrap()
    );
    root(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    assert!(root(&mut source).read_state(|s| s.hovered_entity_id.is_none()));
    render(&mut target, 640, 480);
    assert_eq!(
        root(&mut target).panel_tab_instance("hierarchy"),
        Some(original)
    );
    let rect = content(&mut target, "hierarchy");
    let row = root(&mut target).read_state(|s| {
        EditorWorkbench::hierarchy_tree_for_state(rect, s)
            .row_rect_for_key("terrain_chunk_00")
            .unwrap()
    });
    target.dispatch_event(&UiEvent::pointer_move(Point::new(
        row.x + row.width * 0.5,
        row.y + row.height * 0.5,
    )));
    let identity = root(&mut target).component_id;
    root(&mut target).read_state(|s| {
        let hover = s.hovered_entity_id.as_ref().unwrap();
        assert_eq!(hover.source.owner, identity);
        assert_eq!(hover.source.tab, original);
        assert_eq!(hover.value, "terrain_chunk_00");
    });
    leave(&mut source);
    assert_eq!(
        root(&mut target)
            .read_state(|s| s.hovered_entity_id.clone())
            .as_deref(),
        Some("terrain_chunk_00")
    );
    leave(&mut target);
    assert!(root(&mut target).read_state(|s| s.hovered_entity_id.is_none()));
}
