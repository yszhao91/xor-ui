//! 原Runtime撤贡献/原响应式预算/宽带内置组；不直接选择菜单命令或伪造Focus。
use super::*;

fn commands(dense: bool) -> Vec<CommandPaletteItem> {
    let mut values = Vec::new();
    if dense {
        for index in 0..24 {
            values.push(
                CommandPaletteItem::new(format!("preceding/{index}"), format!("工具{index}"))
                    .icon(SemanticIcon::Move3D)
                    .tool_group("preceding", "前置工具", ToolbarGroupStyle::IconsOnly),
            );
        }
    }
    values.push(
        CommandPaletteItem::new("text/save", "保存")
            .icon(SemanticIcon::Save)
            .tool_group("text.file", "文件", ToolbarGroupStyle::IconsOnly),
    );
    values
}
fn fixture(dense: bool) -> UiRuntime {
    let mut w = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            compact_shell: false,
            grouped_toolbar: true,
            show_edit_mode_stack: true,
            tool_shelf_menu_keys: &["file"],
            ..Default::default()
        },
    );
    w.set_host_managed_context_menu(true);
    w.set_document_tool_contribution(Some(("原工具".into(), commands(dense))));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    frame(&mut runtime);
    runtime
}
fn open(runtime: &mut UiRuntime, id: &str) {
    let point = header_point(runtime, id);
    right_click(runtime, point);
    frame(runtime);
    assert!(root(runtime).context_menu.is_open());
}
fn choose_text(runtime: &mut UiRuntime, id: &str) {
    let rect = root(runtime)
        .context_menu
        .command_rect(&format!("{TEXT}{id}"))
        .expect("原已打开菜单实际动作");
    click(
        runtime,
        Point::new(rect.x + 12.0, rect.y + rect.height * 0.5),
    );
}

#[test]
fn wide_ribbon_style_entry_removed_contribution_rejects_old_choice_without_publishing() {
    let mut runtime = fixture(false);
    let original = root(&mut runtime).read_state(|state| state.editor_settings.clone());
    open(&mut runtime, "text.file");
    root(&mut runtime).set_document_tool_contribution(Some(("已替换".into(), vec![])));
    frame(&mut runtime);
    assert!(root(&mut runtime).ribbon_group_style("text.file").is_none());
    choose_text(&mut runtime, "text.file");
    let w = root(&mut runtime);
    assert!(w.take_host_commands().is_empty());
    assert_eq!(
        w.read_state(|state| state.editor_settings.clone()),
        original
    );
}

#[test]
fn wide_ribbon_style_entry_responsive_final_items_revoke_hidden_group_then_recover() {
    let mut runtime = fixture(true);
    assert!(root(&mut runtime).ribbon_group_style("text.file").is_some());
    assert!(
        root(&mut runtime)
            .ribbon_group_style("unknown.group")
            .is_none()
    );
    root(&mut runtime).set_size(320.0, 900.0);
    frame(&mut runtime);
    let w = root(&mut runtime);
    assert!(
        !w.toolbar.items.iter().any(|item| item
            .group_presentation
            .as_ref()
            .is_some_and(|group| group.id == "text.file")),
        "原responsive预算必须已实际移除末组，不能假造隐藏标志"
    );
    assert!(w.ribbon_group_style("text.file").is_none());
    assert!(w.take_host_commands().is_empty());
    w.set_size(1440.0, 900.0);
    frame(&mut runtime);
    open(&mut runtime, "text.file");
    choose_text(&mut runtime, "text.file");
    let values = root(&mut runtime).take_host_commands();
    assert_eq!(values.len(), 1, "原宽度恢复仍能提出一次真实设置意图");
    assert_eq!(values[0].key, "settings/apply");
}

#[test]
fn wide_ribbon_style_entry_declared_runtime_group_without_shelf_uses_original_transaction() {
    const RUNTIME: [model::ToolbarButtonSpec; 1] = [model::ToolbarButtonSpec {
        key: "play",
        label: "运行",
        tooltip_key: "运行",
        command_key: None,
        icon: SemanticIcon::Play,
        width: 54.0,
        tool: None,
    }];
    let mut w = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            compact_shell: false,
            grouped_toolbar: true,
            show_edit_mode_stack: true,
            tool_shelf_menu_keys: &["file"],
            toolbar_wide: &RUNTIME,
            ..Default::default()
        },
    );
    w.set_host_managed_context_menu(true);
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    frame(&mut runtime);
    let w = root(&mut runtime);
    assert!(
        !w.tool_groups()
            .iter()
            .any(|group| group.id == "workbench.runtime")
    );
    assert!(
        !w.request_tool_group_style("workbench.runtime", ToolbarGroupStyle::IconAndText),
        "原Shelf未知组门不放宽"
    );
    open(&mut runtime, "workbench.runtime");
    choose_text(&mut runtime, "workbench.runtime");
    let w = root(&mut runtime);
    let values = w.take_host_commands();
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].key, "settings/apply");
    let model: EditorSettingsModel =
        serde_json::from_str(values[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(
        model.tool_group_styles().unwrap()["workbench.runtime"],
        ToolbarGroupStyle::IconAndText
    );
    assert_eq!(
        w.ribbon_group_style("workbench.runtime"),
        Some(ToolbarGroupStyle::IconsOnly),
        "仍等待原成功快照"
    );
}

#[test]
fn wide_ribbon_style_entry_legacy_display_name_has_no_persistent_menu_target() {
    let mut runtime = fixture(false);
    root(&mut runtime).set_document_tool_contribution(Some((
        "旧贡献".into(),
        vec![
            CommandPaletteItem::new("legacy/save", "旧保存")
                .icon(SemanticIcon::Save)
                .group("旧组"),
        ],
    )));
    frame(&mut runtime);
    let point = header_point(&mut runtime, "legacy:旧组");
    right_click(&mut runtime, point);
    frame(&mut runtime);
    let w = root(&mut runtime);
    assert!(!w.context_menu.is_open());
    assert!(w.take_host_commands().is_empty());
    assert!(w.take_context_menu_request().is_none());
}
