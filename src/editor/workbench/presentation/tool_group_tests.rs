//! 真实工作台中原Sidebar/原Ribbon读取同一贡献和组偏好，执行仍进入原宿主队列。
use super::super::*;
use crate::{CommandPaletteItem, SemanticIcon as I, ToolbarGroupStyle as S};
fn profile(compact_shell: bool) -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        compact_shell,
        grouped_toolbar: true,
        tool_shelf_menu_keys: &["file"],
        show_edit_mode_stack: true,
        layout: EditorWorkbenchLayoutProfile {
            show_tool_shelf: true,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn commands() -> Vec<CommandPaletteItem> {
    vec![
        CommandPaletteItem::new("text/save", "保存")
            .icon(I::Save)
            .shortcut("Ctrl+S")
            .tool_group("text.file", "文件", S::IconsOnly),
        CommandPaletteItem::new("text/close", "关闭")
            .icon(I::Close)
            .shortcut("Ctrl+W")
            .tool_group("text.file", "文件", S::IconsOnly),
        CommandPaletteItem::new("text/find", "查找")
            .icon(I::Search)
            .tool_group("text.navigation", "导航", S::IconAndText),
    ]
}
#[test]
fn compact_product_tools_and_wide_ribbon_share_mixed_group_styles_and_setting_revision() {
    // 紧凑工作台由工具库承接文档命令，宽 Ribbon 实例验证实际顶栏。
    let mut compact = EditorWorkbench::new_with_profile(1440.0, 900.0, profile(true));
    let mut w = EditorWorkbench::new_with_profile(1440.0, 900.0, profile(false));
    for workbench in [&mut compact, &mut w] {
        workbench.set_document_tool_contribution(Some(("Markdown".into(), commands())));
        workbench.update_transform(&Transform2D::identity());
        workbench.layout();
        workbench.synchronize_toolbar_model();
    }
    let groups = compact.tool_groups();
    assert_eq!(groups, w.tool_groups());
    assert!(
        compact
            .toolbar
            .item_rect("ribbon/command/text/save")
            .is_none()
    );
    assert_eq!(
        groups
            .iter()
            .map(|group| (&*group.id, group.style))
            .collect::<Vec<_>>(),
        [
            ("text.file", S::IconsOnly),
            ("text.navigation", S::IconAndText)
        ]
    );
    let ribbon = w.toolbar.item_rect("ribbon/command/text/save").unwrap();
    assert_eq!(ribbon.width, 28.0);
    assert!(
        w.toolbar
            .items
            .iter()
            .any(|item| item.key == "ribbon/command/text/save"
                && item.label == "保存"
                && item.tooltip.as_deref() == Some("保存 · Ctrl+S"))
    );
    let rebuilds = w.toolbar_model_rebuilds;
    let compact_rebuilds = compact.toolbar_model_rebuilds;
    assert!(compact.request_tool_group_style("text.file", S::IconAndText));
    assert_eq!(compact.toolbar_model_rebuilds, compact_rebuilds);
    assert_eq!(w.toolbar_model_rebuilds, rebuilds);
    let intent = compact.take_tool_group_style_change().unwrap();
    assert!(compact.set_tool_group_style(intent.group_id.clone(), intent.style));
    assert!(w.set_tool_group_style(intent.group_id, intent.style));
    assert!(w.toolbar_model_rebuilds > rebuilds);
    assert_eq!(compact.tool_groups(), w.tool_groups());
    assert!(
        w.toolbar
            .item_rect("ribbon/command/text/save")
            .unwrap()
            .width
            > 28.0
    );
    assert!(w.take_host_commands().is_empty());
    assert!(w.take_tool_group_style_change().is_none());
    assert!(compact.take_host_commands().is_empty());
    assert!(compact.take_tool_group_style_change().is_none());
}
#[test]
fn compact_sidebar_search_keeps_original_host_action_single_after_style_change() {
    let mut w = EditorWorkbench::new_with_profile(1440.0, 900.0, profile(true));
    w.set_document_tool_contribution(Some(("Markdown".into(), commands())));
    w.synchronize_toolbar_model();
    w.activate_panel_tab("tools");
    w.update_transform(&Transform2D::identity());
    w.layout();
    let bounds = w
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, rect)| (key == "tools").then(|| EditorWorkbench::dock_content_rect(rect)))
        .unwrap();
    let mut runtime = crate::UiRuntime::new(w);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        bounds.x + 80.0,
        bounds.y + 55.0,
    )));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("text/find")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let w = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let actions = w.take_host_commands();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].key, "text/find");
}
#[test]
fn plugin_group_identity_is_not_relocalized_or_allowed_to_leak_previous_group_style() {
    let mut w = EditorWorkbench::new_with_profile(3000.0, 900.0, profile(false));
    w.register_scene_edit_mode(
        SceneEditModeDescriptor::new(SceneEditModeId::new("object"), "对象", I::Pointer).tools([
            SceneEditToolDescriptor::new("line", "线段", "plugin/line", I::Line).tool_group(
                "plugin.draw",
                "绘制",
                S::IconsOnly,
            ),
            SceneEditToolDescriptor::new("circle", "圆", "plugin/circle", I::Circle).tool_group(
                "plugin.inspect",
                "检查",
                S::IconAndText,
            ),
        ]),
    );
    w.update_transform(&Transform2D::identity());
    w.layout();
    w.synchronize_toolbar_model();
    let groups = w.tool_groups();
    assert!(groups.iter().any(|group| group.id == "plugin.draw"
        && group.label == "绘制"
        && group.stable_id
        && group.style == S::IconsOnly));
    assert!(groups.iter().any(|group| group.id == "plugin.inspect"
        && group.label == "检查"
        && group.stable_id
        && group.style == S::IconAndText));
    assert_eq!(
        w.toolbar
            .item_rect("edit_tool/line|plugin/line")
            .unwrap()
            .width,
        28.0
    );
    assert!(
        w.toolbar
            .item_rect("edit_tool/circle|plugin/circle")
            .unwrap()
            .width
            > 28.0
    );
}
