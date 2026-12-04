//! 原Runtime文件改名的Tab所有权；不复制作者、停靠树或历史。
use super::*;
use crate::UiRuntime;
use crate::core::{DockContainerMetadata, DockEmptyBehavior, DockNode, SplitDirection};

fn workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        800,
        crate::Theme::light(),
    ));
}
fn tab(w: &EditorWorkbench, path: &str) -> DockPanelTab {
    w.all_panels()
        .into_iter()
        .find(|t| t.key == panel_key(path))
        .unwrap()
}

#[test]
fn original_runtime_directory_remap_preserves_background_tab_container_and_active_page() {
    let mut w = EditorWorkbench::new(1200., 800.);
    w.open_text_document("Clips/a.md", "saved".into());
    w.edit_text_document_buffer("Clips/a.md", "saved", "edited")
        .unwrap();
    w.apply_text_document_history("Clips/a.md", "edited", false)
        .unwrap();
    w.open_text_document("Keep.md", "keep".into());
    let a = tab(&w, "Clips/a.md");
    let keep = tab(&w, "Keep.md");
    let input = w.text_document_surface_identity("Clips/a.md").unwrap();
    let container = DockContainerMetadata {
        role: Some("xor.workbench.editor".into()),
        empty: DockEmptyBehavior::KeepVisible,
    };
    w.dock_layout.root = Some(DockNode::new_split(
        "original-split".into(),
        SplitDirection::Horizontal,
        0.37,
        DockNode::Panel {
            id: "original-files".into(),
            tabs: vec![a.clone(), keep.clone()],
            active_tab: 1,
            container: container.clone(),
        },
        DockNode::new_panel("original-side".into(), DockPanelTab::new("tools", "工具")),
    ));
    w.dock_layout.layout();
    w.dock_layout.set_panel_visible("original-side", false);
    w.dock_layout.set_maximized_panel(Some("original-files"));
    let mut runtime = UiRuntime::new(w);
    render(&mut runtime);
    // 原Main可合法补概览；在原首次render后冻结实际组成员，不假设只有两个Tab。
    let (original_tabs, active) = {
        let w = workbench(&mut runtime);
        let panel = w.dock_layout.panel("original-files").unwrap();
        let original = panel
            .tabs
            .iter()
            .map(|tab| (tab.key.clone(), tab.instance_id()))
            .collect::<Vec<_>>();
        assert_eq!(
            panel.tabs[panel.active_tab].instance_id(),
            keep.instance_id()
        );
        (original, panel.active_tab)
    };
    workbench(&mut runtime).remap_text_documents("Clips", "Moved");
    runtime.synchronize();
    render(&mut runtime);
    let w = workbench(&mut runtime);
    let panel = w.dock_layout.panel("original-files").expect("原组不得重建");
    assert_eq!(panel.tabs.len(), original_tabs.len());
    for (current, (key, instance)) in panel.tabs.iter().zip(&original_tabs) {
        assert_eq!(
            current.instance_id(),
            *instance,
            "原Tab实例及组内顺序必须保留"
        );
        assert_eq!(
            current.key,
            if key == "text:Clips/a.md" {
                "text:Moved/a.md"
            } else {
                key
            }
        );
    }
    assert_eq!(panel.active_tab, active, "后台文件改名不能抢活动页");
    assert_eq!(panel.tabs[active].instance_id(), keep.instance_id());
    assert_eq!(panel.container, &container);
    assert_eq!(w.dock_layout.hidden_panel_ids(), vec!["original-side"]);
    assert_eq!(w.dock_layout.maximized_panel(), Some("original-files"));
    assert!(
        matches!(w.dock_layout.root.as_ref(), Some(DockNode::Split { ratio, .. }) if *ratio == 0.37)
    );
    assert_eq!(w.active_text_document_path().as_deref(), Some("Keep.md"));
    assert_eq!(w.text_document_surface_identity("Moved/a.md"), Some(input));
    assert_eq!(w.text_document_history_state("Moved/a.md"), (false, true));
    assert!(
        w.apply_text_document_history("Moved/a.md", "saved", true)
            .unwrap()
    );
    assert_eq!(w.text_document_snapshot("Moved/a.md").unwrap().0, "edited");
    assert!(
        w.apply_text_document_history("Moved/a.md", "edited", false)
            .unwrap()
    );
    assert_eq!(w.text_document_snapshot("Moved/a.md").unwrap().0, "saved");
}

#[test]
fn original_runtime_remap_collision_keeps_every_original_author_and_tab() {
    let mut w = EditorWorkbench::new(1200., 800.);
    for (path, text) in [
        ("Clips/a.md", "a"),
        ("Clips/b.md", "b"),
        ("Moved/b.md", "occupied"),
    ] {
        w.open_text_document(path, text.into());
    }
    let original = ["Clips/a.md", "Clips/b.md", "Moved/b.md"].map(|p| {
        (
            p,
            w.text_document_surface_identity(p).unwrap(),
            tab(&w, p).instance_id(),
            w.text_document_snapshot(p).unwrap(),
        )
    });
    let mut runtime = UiRuntime::new(w);
    render(&mut runtime);
    workbench(&mut runtime).remap_text_documents("Clips", "Moved");
    runtime.synchronize();
    let w = workbench(&mut runtime);
    for (path, input, instance, snapshot) in original {
        assert_eq!(
            w.text_document_snapshot(path),
            Some(snapshot),
            "碰撞不得部分移动或覆盖{path}"
        );
        assert_eq!(w.text_document_surface_identity(path), Some(input));
        assert_eq!(tab(w, path).instance_id(), instance);
    }
    assert!(w.text_document_snapshot("Moved/a.md").is_none());
}
