//! 原工作台与 Runtime 的共享验收夹具。
use super::*;
pub(super) fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
}
pub(super) fn select(
    r: &mut UiRuntime,
    path: &str,
    token: u64,
    side: &str,
    ranges: Vec<[u32; 4]>,
    delete: bool,
) -> bool {
    let revision = wb(r).text_document_revision(path).unwrap();
    wb(r).set_embedded_text_selection(
        path,
        EmbeddedTextSelection {
            token,
            side: side.into(),
            ranges,
            revision,
            eol: "\n".into(),
            line_copy: false,
            delete,
        },
    )
}
pub(super) fn runtime(path: &str, diff: bool) -> UiRuntime {
    let mut w = EditorWorkbench::new_with_profile(
        1440.,
        900.,
        EditorWorkbenchProfile {
            compact_shell: true,
            menu_factory: Some(text_menus),
            ..Default::default()
        },
    );
    if diff {
        w.open_text_document_diff(path, "旧🧩".into(), "新文档".into());
    } else {
        w.open_text_document(path, "新文档".into());
    }
    w.set_text_document_embedded(path, true);
    let mut runtime = UiRuntime::new(w);
    render(&mut runtime);
    let id = wb(&mut runtime)
        .text_document_surface_identity(path)
        .unwrap();
    runtime.synchronize_native_focus(id, true);
    assert_eq!(runtime.focused(), Some(id));
    runtime
}

fn text_menus() -> Vec<MenuItem> {
    vec![
        MenuItem::new("edit", "编辑").children(
            [
                "undo",
                "redo",
                "cut",
                "copy",
                "paste",
                "select_all",
                "delete",
                "duplicate",
            ]
            .into_iter()
            .map(|key| MenuItem::new(key, key))
            .collect(),
        ),
    ]
}
