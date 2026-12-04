//! 顶层页签几何、事件身份和单页折叠验收。
use super::*;
use crate::{Transform2D, UiRuntime};

fn tabs(count: usize) -> Vec<EditorWorkspaceSessionTab> {
    (0..count)
        .map(|id| EditorWorkspaceSessionTab {
            id: id.to_string(),
            title: format!("Project {id}"),
            modified: id == 0,
        })
        .collect()
}

#[test]
fn single_session_collapses_and_multiple_sessions_reserve_exactly_one_32_pixel_row() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    let original = workbench.dock_bounds();
    workbench.set_workspace_sessions(tabs(1), "0".into());
    assert_eq!(workbench.dock_bounds(), original);
    workbench.set_workspace_sessions(tabs(2), "1".into());
    let multiple = workbench.dock_bounds();
    assert_eq!(multiple.y, original.y + 32.0);
    assert_eq!(multiple.height, original.height - 32.0);
    workbench.set_workspace_sessions(tabs(12), "11".into());
    assert_eq!(workbench.dock_bounds(), multiple);
    assert!(
        workbench.workspace_tabs.offset > 0,
        "多页签时活动项目必须进入可见范围"
    );
}

#[test]
fn clicking_workspace_tab_queues_stable_session_identity_without_document_command() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench.set_workspace_sessions(tabs(2), "0".into());
    workbench.update_transform(&Transform2D::identity());
    let rect = workbench.workspace_tab_bounds(1);
    let point = Point::new(rect.x + 40.0, rect.y + 16.0);
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "workspace/activate");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(commands[0].payload.as_deref().unwrap()).unwrap()
            ["session_id"],
        "1"
    );
}
