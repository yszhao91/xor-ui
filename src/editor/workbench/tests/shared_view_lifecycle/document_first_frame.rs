//! 目的首次原render必须保原请求Tab；不手动activate掩盖构造/投影问题。
use super::{fixture::*, *};

fn separate(mut source: UiRuntime, key: &str) -> (UiRuntime, UiRuntime, ComponentId) {
    let tab = root(&mut source)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == key)
        .unwrap();
    let identity = tab.instance_id();
    let container = root(&mut source).panel_container_for_tab(key).unwrap();
    let request = root(&mut source)
        .prepare_panel_detach(&tab, Point::new(20.0, 20.0))
        .unwrap();
    let pending = root(&mut source)
        .detached_from_container(tab, container, 640.0, 480.0)
        .unwrap();
    let mut target = UiRuntime::new(pending);
    root(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    root(&mut target).activate_detached_host();
    render(&mut target, 640, 480);
    assert_eq!(
        root(&mut target)
            .all_panels()
            .iter()
            .map(|tab| tab.key.as_str())
            .collect::<Vec<_>>(),
        vec![key]
    );
    assert!(
        root(&mut target)
            .visible_tab_keys()
            .contains(&key.to_owned())
    );
    assert_eq!(root(&mut target).panel_tab_instance(key), Some(identity));
    (source, target, identity)
}
fn source_with_scenes(scenes: bool) -> UiRuntime {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    if scenes {
        workbench.set_scene_documents(EditorSceneDocumentModel {
            active_id: "level".into(),
            documents: vec![
                EditorSceneDocument::new("level", "Level", "Scenes/Level.xs", false),
                EditorSceneDocument::new("part", "Part", "Parts/Part.xm", false),
            ],
            ..Default::default()
        });
    }
    workbench.open_text_document("first.txt", "原文本作者".into());
    workbench.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(workbench);
    render(&mut runtime, 1200, 760);
    runtime
}
#[test]
fn detached_empty_scene_model_keeps_requested_text_on_first_frame() {
    let mut source = source_with_scenes(false);
    let input = root(&mut source)
        .text_document_surface_identity("first.txt")
        .unwrap();
    let (_source, mut target, _) = separate(source, "text:first.txt");
    assert_eq!(
        root(&mut target).text_document_surface_identity("first.txt"),
        Some(input)
    );
    root(&mut target).read_state(|s| {
        assert_eq!(s.text_documents["first.txt"].input.value(), "原文本作者");
        assert_eq!(s.text_documents["first.txt"].revision, 0);
    });
}
#[test]
fn detached_text_does_not_discover_other_real_scene_files_on_first_frame() {
    let source = source_with_scenes(true);
    let (_source, mut target, _) = separate(source, "text:first.txt");
    assert_eq!(
        root(&mut target).read_state(|s| s
            .scene_documents
            .documents
            .iter()
            .map(|d| d.id.as_str())
            .collect::<Vec<_>>()
            .join(",")),
        "level,part"
    );
}
#[test]
fn detached_scene_file_does_not_import_or_activate_another_main_document() {
    let source = source_with_scenes(true);
    let (_source, mut target, _) = separate(source, "document:part");
    assert_eq!(
        root(&mut target).read_state(|s| s.scene_documents.active_id.clone()),
        "level"
    );
    assert_eq!(
        root(&mut target).read_state(|s| s.scene_documents.documents.len()),
        2
    );
}
