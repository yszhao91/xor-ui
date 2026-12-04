//! 工作台真实捕获路线：集合滑块不触发资产拖放或层级作者事务。
use super::{fixture::*, *};
use crate::UiRuntime;
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn workbench_hierarchy_scroll_runtime_drag_escape_and_filter_keep_selection() {
    let mut w = reference_workbench(1100.0, 750.0);
    w.with_state(|s| {
        let template = s.entities[0].clone();
        s.entities = (0..100)
            .map(|i| {
                let mut e = template.clone();
                e.id = i.to_string();
                e.label = format!("Entity {i}");
                e.parent_id = None;
                e
            })
            .collect();
        s.scene_hierarchy_revision += 1;
    });
    w.layout();
    w.update_transform(&Transform2D::identity());
    let content =
        EditorWorkbench::dock_content_rect(w.dock_layout.panel_rect("hierarchy").unwrap());
    let tree = w.read_state(|s| EditorWorkbench::hierarchy_tree_for_state(content, s));
    let metrics = tree.scrollbar_world_metrics().unwrap();
    let selected = w.selected_entity_id();
    let mut runtime = UiRuntime::new(w);
    let point = Point::new(metrics.thumb.x + 5.0, metrics.thumb.y + 10.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        point.x,
        point.y + 2000.0,
    )));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(Point::new(point.x, point.y + 2000.0)))
            .pointer_capture
            .is_none()
    );
    let w = root(&mut runtime);
    assert!(w.read_state(|s| s.hierarchy_scroll_row) > 0);
    assert_eq!(w.selected_entity_id(), selected);
    assert!(w.read_state(|s| s.hierarchy_drag.is_none()));
    let tree = w.read_state(|s| EditorWorkbench::hierarchy_tree_for_state(content, s));
    let metrics = tree.scrollbar_world_metrics().unwrap();
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(
                metrics.thumb.x + 5.0,
                metrics.thumb.y + 5.0
            )))
            .pointer_capture
            .is_some()
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .pointer_capture
            .is_none()
    );
    let w = root(&mut runtime);
    w.with_state(|s| s.hierarchy_search.set_value("Entity 99"));
    let tree = w.read_state(|s| EditorWorkbench::hierarchy_tree_for_state(content, s));
    assert_eq!(tree.current_scroll_row(), 0);
    assert!(tree.scrollbar_world_metrics().is_none());
}
#[test]
fn workbench_project_scroll_runtime_reaches_last_card_without_asset_drag() {
    let mut w = reference_workbench(1100.0, 750.0);
    w.replace_asset_model(EditorAssetModel::new(
        "Assets",
        (0..70)
            .map(|i| {
                EditorAsset::new(
                    i.to_string(),
                    i.to_string(),
                    EditorAssetKind::Texture,
                    "Assets",
                )
            })
            .collect(),
    ));
    w.layout();
    w.update_transform(&Transform2D::identity());
    let content = w.project_content_rect().unwrap();
    let metrics = w
        .read_state(|s| panels::project::scrollbar_metrics(content, s))
        .unwrap();
    let search = crate::editor::workbench::layout::project_search_rect(content);
    let input_id = w.read_state(|s| s.project_search.id());
    let mut runtime = UiRuntime::new(w);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        search.x + 20.0,
        search.y + 10.0,
    )));
    assert_eq!(runtime.focused(), Some(input_id));
    let point = Point::new(metrics.thumb.x + 5.0, metrics.thumb.y + 10.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .pointer_capture
            .is_some()
    );
    assert_eq!(runtime.focused(), Some(input_id));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        point.x,
        point.y + 2000.0,
    )));
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_up(Point::new(point.x, point.y + 2000.0)))
            .pointer_capture
            .is_none()
    );
    let w = root(&mut runtime);
    let cards = w.read_state(|s| panels::project_asset_tiles(content, s));
    assert!(cards.iter().any(|(asset, _)| asset.id == "69"));
    assert!(w.read_state(|s| s.asset_drag.is_none()));
}
