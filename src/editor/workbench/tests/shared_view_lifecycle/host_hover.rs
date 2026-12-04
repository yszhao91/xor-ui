//! 两个不同集合可含同一实体；原来源资格区分视图，不按实体key猜宿主。
use super::{fixture::*, hover::leave, *};

fn at(runtime: &mut UiRuntime, key: &str) -> Point {
    let bounds = content(runtime, key);
    let row = root(runtime).read_state(|s| {
        EditorWorkbench::host_panel_tree_for_state(key, bounds, s)
            .row_rect_for_key("terrain_chunk_00")
            .unwrap()
    });
    Point::new(row.x + row.width * 0.5, row.y + row.height * 0.5)
}
#[test]
fn different_host_collections_keep_one_original_hover_value_with_exact_source() {
    let mut workbench = super::super::fixture::reference_workbench(1200.0, 760.0);
    for (id, target) in [("objects.a", "hierarchy"), ("objects.b", "inspector")] {
        assert!(workbench.register_host_panel(
            EditorPanelDescriptor {
                id: id.into(),
                label: id.into(),
                category: "test".into(),
                allow_close: true,
                allow_detach: true,
            },
            target,
            DockDirection::Center
        ));
        assert!(workbench.set_host_panel_model(EditorHostPanelModel {
            panel_id: id.into(),
            summary: "原集合".into(),
            items: vec![EditorHostPanelItem::new("terrain_chunk_00", id)],
        }));
    }
    let tab = workbench.take_panel("objects.b").unwrap();
    let mut floating = workbench.detached_from(tab, 640.0, 480.0);
    workbench.update_transform(&Transform2D::identity());
    floating.update_transform(&Transform2D::identity());
    let mut source = UiRuntime::new(workbench);
    let mut target = UiRuntime::new(floating);
    render(&mut source, 1200, 760);
    render(&mut target, 640, 480);
    let point = at(&mut source, "objects.a");
    source.dispatch_event(&UiEvent::pointer_move(point));
    leave(&mut target);
    assert!(root(&mut source).read_state(|s| {
        s.hovered_entity_id
            .as_ref()
            .is_some_and(|h| h.for_panel("objects.a").is_some())
    }));
    let point = at(&mut target, "objects.b");
    target.dispatch_event(&UiEvent::pointer_move(point));
    let identity = root(&mut target).component_id;
    let tab = root(&mut target).panel_tab_instance("objects.b").unwrap();
    root(&mut target).read_state(|s| {
        let hover = s.hovered_entity_id.as_ref().unwrap();
        assert_eq!(hover.source.owner, identity);
        assert_eq!(hover.source.tab, tab);
        assert!(hover.for_panel("objects.a").is_none());
        assert_eq!(
            hover.for_panel("objects.b").map(String::as_str),
            Some("terrain_chunk_00")
        );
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
