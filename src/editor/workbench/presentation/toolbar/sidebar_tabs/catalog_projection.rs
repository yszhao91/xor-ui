//! 原文本贡献经真实Dock拖动进Sidebar后，不得把合法目录图标改成问号。
use super::*;
use crate::core::{Theme, UiRuntime};
use crate::editor::workbench::workspace::view_regions::ViewRegion;

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Author {
    id: String,
    value: String,
    saved: String,
    generation: u64,
    selection: Option<(usize, usize)>,
    caret: usize,
    undo: bool,
    redo: bool,
    preedit: bool,
}

fn author(runtime: &mut UiRuntime) -> Author {
    wb(runtime).read_state(|state| {
        let document = &state.text_documents["README.md"];
        let input = &document.input;
        Author {
            id: input.id().to_string(),
            value: input.value().to_string(),
            saved: document.saved.clone(),
            generation: input.content_generation(),
            selection: input.selection(),
            caret: input.caret_grapheme_index(),
            undo: input.can_undo_text(),
            redo: input.can_redo_text(),
            preedit: input.has_ime_preedit(),
        }
    })
}

fn dispatch(runtime: &mut UiRuntime, event: UiEvent) {
    let result = runtime.dispatch_event(&event);
    assert!(result.application_actions.is_empty());
    assert!(result.clipboard_commands.is_empty());
    assert!(wb(runtime).take_host_commands().is_empty());
}

#[test]
fn sidebar_catalog_icon_original_markdown_contribution_survives_real_dock_move() {
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        sidebar_panel_keys: &[
            "explorer",
            "source_control",
            "hierarchy",
            "tools",
            "project",
            "ai_assistant",
        ],
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            show_tool_shelf: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut root = EditorWorkbench::new_with_profile(1440.0, 900.0, profile);
    root.update_transform(&Transform2D::identity());
    // 原文本入口及原文件主题签发图标，不直接给Activity Bar伪造条目。
    root.open_text_document("README.md", "# 原作者\n".into());
    root.layout();
    let key = "text:README.md";
    let original = root
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == key)
        .unwrap();
    let icon = original.icon.clone().expect("原文件贡献必须提供图标");
    assert_eq!(icon, crate::file_icon_key("README.md", false, false, false));
    assert_eq!(icon, "material:readme");
    assert!(crate::icon_key_exists(&icon));
    assert!(SemanticIcon::from_key(&icon).is_none());
    assert_eq!(root.view_region(key), ViewRegion::Editor);
    let source = root.dock_layout.tab_header_rect(key).unwrap();
    let target = root.dock_layout.panel_rect("hierarchy").unwrap();
    let start = Point::new(
        source.x + source.width * 0.4,
        source.y + source.height * 0.5,
    );
    let end = Point::new(target.x + target.width * 0.5, target.y + 16.0);
    let mut runtime = UiRuntime::new(root);
    let before = author(&mut runtime);
    for event in [
        UiEvent::pointer_down(start),
        UiEvent::pointer_move(end),
        UiEvent::pointer_up(end),
    ] {
        dispatch(&mut runtime, event);
    }
    runtime.synchronize();
    wb(&mut runtime).layout();
    assert_eq!(
        wb(&mut runtime).view_region(key),
        ViewRegion::PrimarySidebar
    );
    let moved = wb(&mut runtime)
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == key)
        .unwrap();
    assert_eq!(moved.instance_id(), original.instance_id());
    assert_eq!(moved.icon.as_deref(), Some(icon.as_str()));
    assert_eq!(author(&mut runtime), before);
    let item_key = format!("sidebar/panel/{key}");
    let item = wb(&mut runtime).sidebar_tabs.item_rect(&item_key).unwrap();
    let point = Point::new(item.x + item.width * 0.5, item.y + item.height * 0.5);
    dispatch(&mut runtime, UiEvent::pointer_move(point));
    let (hovered, bounds) = wb(&mut runtime).sidebar_tabs.hovered_item().unwrap();
    assert_eq!(hovered.key, item_key);
    assert_eq!(bounds, item);

    // 通过原目录和原图集先注册真实期望SVG；clear只清绘制数据，不清图集。
    // 比较真实Sidebar图标quad的UV身份，不开放纹理/私有顶点API或伪画Sidebar。
    let mut ctx = UIRenderContext::new_headless(1440, 900, Theme::dark());
    assert!(ctx.draw_icon_key(&icon, Point::new(1200.0, 820.0), 24.0, [1.0; 4]));
    let expected_uv = ctx.image_renderer.data.vertices[0].uv;
    ctx.clear();
    runtime.render(&mut ctx);
    let quads = ctx.image_renderer.data.vertices.as_chunks::<4>().0;
    let actual = quads
        .iter()
        .filter(|quad| {
            quad.iter()
                .all(|vertex| item.contains(Point::new(vertex.position[0], vertex.position[1])))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual.len(),
        1,
        "必须观察到真实Activity Bar该条目的唯一图标quad"
    );
    eprintln!(
        "SIDEBAR_CATALOG_ICON original={icon} projected={:?} original_instance={} author_same={} expected_uv={expected_uv:?} actual_uv={:?}",
        hovered.icon,
        original.instance_id(),
        author(&mut runtime) == before,
        actual[0][0].uv
    );
    assert_eq!(
        actual[0][0].uv, expected_uv,
        "合法原资源必须沿Sidebar投影绘制，不能换问号或通用Document"
    );
    assert_eq!(author(&mut runtime), before);
    // Activity Bar中的已激活页一次完整手势折叠原容器，不能要求仍然可见。
    assert!(
        wb(&mut runtime)
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(active, _)| active == key)
    );
    assert!(
        wb(&mut runtime)
            .visible_panel_keys()
            .iter()
            .any(|visible| visible == key)
    );
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        dispatch(&mut runtime, event);
    }
    assert!(
        !wb(&mut runtime)
            .visible_panel_keys()
            .iter()
            .any(|visible| visible == key),
        "同一完整手势须只折叠一次，尾Click不能再次打开"
    );
    assert_eq!(author(&mut runtime), before);
    // 第二轮fresh手势使用原Rail此刻的真实几何，重新打开同一个原Tab。
    let item = wb(&mut runtime).sidebar_tabs.item_rect(&item_key).unwrap();
    let point = Point::new(item.x + item.width * 0.5, item.y + item.height * 0.5);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        dispatch(&mut runtime, event);
    }
    assert!(
        wb(&mut runtime)
            .visible_panel_keys()
            .iter()
            .any(|key| key == "text:README.md")
    );
    assert_eq!(author(&mut runtime), before);
}

#[path = "catalog_projection/rail_lifecycle.rs"]
mod rail_lifecycle;
