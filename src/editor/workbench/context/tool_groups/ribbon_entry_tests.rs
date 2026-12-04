//! 原可见宽Ribbon组标题→原ContextMenu→原设置候选；不伪造焦点或选择动作。
use super::*;
use crate::{CommandPaletteItem, ToolbarAppearance, UiRuntime};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn frame(runtime: &mut UiRuntime) {
    let mut ctx = UIRenderContext::new_headless(1440, 900, crate::editor_light_theme());
    runtime.render(&mut ctx);
    assert!(!ctx.shape_renderer.vertices.is_empty());
}
fn dispatch(runtime: &mut UiRuntime, event: UiEvent) {
    let outcome = runtime.dispatch_event(&event);
    assert!(outcome.application_actions.is_empty());
    assert!(outcome.clipboard_commands.is_empty());
}
fn right_click(runtime: &mut UiRuntime, point: Point) {
    for phase in [PointerPhase::Down, PointerPhase::Up, PointerPhase::Click] {
        dispatch(
            runtime,
            UiEvent::pointer(point, PointerButton::Right, phase),
        );
    }
}
fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        dispatch(runtime, event);
    }
}
fn styles(runtime: &mut UiRuntime) -> Vec<(String, ToolbarGroupStyle)> {
    root(runtime)
        .toolbar
        .items
        .iter()
        .filter_map(|item| {
            item.group_presentation
                .as_ref()
                .map(|group| (group.id.clone(), group.style))
        })
        .collect()
}
fn header_point(runtime: &mut UiRuntime, group_id: &str) -> Point {
    let w = root(runtime);
    assert_eq!(w.mode, WorkbenchMode::Main);
    assert!(!w.profile.compact_shell, "必须真实显示非compact工具带");
    assert_eq!(w.toolbar.config.appearance, ToolbarAppearance::Ribbon);
    let rect = w.toolbar_rect();
    assert!(rect.width >= 1200.0 && rect.height > 0.0);
    let item = w
        .toolbar
        .items
        .iter()
        .find(|item| {
            item.group_presentation
                .as_ref()
                .is_some_and(|group| group.id == group_id)
        })
        .expect("最终原Toolbar中真实稳定组");
    let header = w.toolbar_item_rect(&item.key).expect("原最终组标题几何");
    assert!(header.width > 0.0 && header.height > 0.0);
    let point = Point::new(
        header.x + header.width * 0.5,
        header.y + header.height * 0.5,
    );
    let local = w
        .transform
        .world_to_local(point.x, point.y)
        .expect("原Workbench世界变换可逆");
    let local = Point::new(local.0, local.1);
    assert!(rect.contains(local), "必须使用实际可见Ribbon内的原标题点");
    assert!(
        w.dock_layout
            .get_active_panel_rects()
            .iter()
            .all(|(_, rect)| !rect.contains(local)),
        "不能用Tools面板标题代替宽Ribbon入口"
    );
    point
}

#[test]
fn wide_ribbon_style_entry_original_header_queues_one_settings_candidate_before_publication() {
    let mut w = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            compact_shell: false,
            grouped_toolbar: true,
            show_edit_mode_stack: true,
            tool_shelf_menu_keys: &["file"],
            layout: EditorWorkbenchLayoutProfile {
                show_tool_shelf: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    w.set_host_managed_context_menu(true);
    w.set_document_tool_contribution(Some((
        "Markdown".into(),
        vec![
            CommandPaletteItem::new("text/save", "保存")
                .icon(SemanticIcon::Save)
                .shortcut("Ctrl+S")
                .tool_group("text.file", "文件", ToolbarGroupStyle::IconsOnly),
            CommandPaletteItem::new("text/close", "关闭")
                .icon(SemanticIcon::Close)
                .tool_group("text.file", "文件", ToolbarGroupStyle::IconsOnly),
            CommandPaletteItem::new("text/find", "查找")
                .icon(SemanticIcon::Search)
                .tool_group("text.navigation", "导航", ToolbarGroupStyle::IconAndText),
        ],
    )));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    frame(&mut runtime);
    let initial = root(&mut runtime).read_state(|state| state.editor_settings.clone());
    let original_toolbar = root(&mut runtime).toolbar.focus_id();
    let original_styles = styles(&mut runtime);
    assert_eq!(
        original_styles,
        [
            ("text.file".into(), ToolbarGroupStyle::IconsOnly),
            ("text.navigation".into(), ToolbarGroupStyle::IconAndText),
        ],
        "同一真实宽Ribbon必须先有两个不同风格的组"
    );
    let w = root(&mut runtime);
    assert_eq!(
        w.toolbar
            .item_rect("ribbon/command/text/save")
            .unwrap()
            .width,
        28.0
    );
    assert!(
        w.toolbar
            .item_rect("ribbon/command/text/find")
            .unwrap()
            .width
            > 28.0
    );
    assert!(w.take_host_commands().is_empty());
    let point = header_point(&mut runtime, "text.file");
    right_click(&mut runtime, point);
    frame(&mut runtime);
    let w = root(&mut runtime);
    assert!(
        w.context_menu.is_open(),
        "真实wideRibbon组标题须能打开同一原ContextMenu样式入口"
    );
    let text = format!("{TEXT}text.file");
    let icons = format!("{ICONS}text.file");
    assert_eq!(w.context_menu.items.len(), 2);
    assert!(
        w.context_menu
            .items
            .iter()
            .any(|item| item.key == icons && item.checked)
    );
    assert!(
        w.context_menu
            .items
            .iter()
            .any(|item| item.key == text && !item.checked)
    );
    assert!(w.take_context_menu_request().is_none());
    assert!(
        w.take_host_commands().is_empty(),
        "打开菜单不能提前提交设置"
    );
    let rect = w
        .context_menu
        .command_rect(&text)
        .expect("原菜单动作实际几何");
    let point = Point::new(rect.x + 12.0, rect.y + rect.height * 0.5);
    click(&mut runtime, point);
    let w = root(&mut runtime);
    let commands = w.take_host_commands();
    assert_eq!(commands.len(), 1, "完整Down/Up/Click只能排一条原设置命令");
    assert_eq!(commands[0].key, "settings/apply");
    let candidate: EditorSettingsModel =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    let expected = initial
        .with_tool_group_style(&ToolGroupStyleChange {
            group_id: "text.file".into(),
            style: ToolbarGroupStyle::IconAndText,
        })
        .unwrap();
    assert_eq!(candidate, expected, "沿原模型构造精确候选，不在UI写配置");
    assert_eq!(w.read_state(|state| state.editor_settings.clone()), initial);
    assert_eq!(
        styles(&mut runtime),
        original_styles,
        "成功发布前不能改变组呈现"
    );
    assert_eq!(root(&mut runtime).toolbar.focus_id(), original_toolbar);
    // 这里只消费原成功快照，不冒充App条件Writer/磁盘验收。
    assert!(root(&mut runtime).set_settings_model(candidate));
    frame(&mut runtime);
    assert_eq!(
        styles(&mut runtime),
        [
            ("text.file".into(), ToolbarGroupStyle::IconAndText),
            ("text.navigation".into(), ToolbarGroupStyle::IconAndText),
        ]
    );
    let w = root(&mut runtime);
    for key in ["ribbon/command/text/save", "ribbon/command/text/close"] {
        assert!(w.toolbar.item_rect(key).unwrap().width > 28.0);
    }
    assert_eq!(w.toolbar.focus_id(), original_toolbar);
    assert!(
        w.take_host_commands().is_empty(),
        "原成功投影不能产生写盘回环"
    );
}

#[path = "ribbon_entry_tests/boundaries.rs"]
mod boundaries;

#[path = "ribbon_entry_tests/keyboard_before.rs"]
mod keyboard_before;
