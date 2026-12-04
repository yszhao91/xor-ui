//! 原工具组右键菜单到同一设置队列，保存前不能提前改变显示。
use super::*;
use crate::{CommandPaletteItem, UiRuntime};

fn workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
}
fn fixture() -> (UiRuntime, Point) {
    let mut w = EditorWorkbench::new_with_profile(
        1440.,
        900.,
        EditorWorkbenchProfile {
            compact_shell: true,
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
                .tool_group("text.file", "文件", ToolbarGroupStyle::IconsOnly),
            CommandPaletteItem::new("text/find", "查找")
                .icon(SemanticIcon::Search)
                .tool_group("text.navigation", "导航", ToolbarGroupStyle::IconAndText),
        ],
    )));
    assert!(w.activate_panel_tab("tools"));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    render(&mut runtime);
    let w = workbench(&mut runtime);
    let rect = w
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "tools")
        .unwrap()
        .1;
    // 使用原组命中发现标题，避免复制布局公式或把内容按钮当标题。
    let point = (rect.y as u32..rect.bottom() as u32)
        .find_map(|y| {
            let point = Point::new(rect.x + 20., y as f32 + 0.5);
            w.tool_group_at(point)
                .filter(|group| group.id == "text.file")
                .map(|_| point)
        })
        .expect("原组标题实际可命中");
    (runtime, point)
}
fn open(runtime: &mut UiRuntime, point: Point) {
    for phase in [PointerPhase::Down, PointerPhase::Up, PointerPhase::Click] {
        runtime.dispatch_event(&UiEvent::pointer(point, PointerButton::Right, phase));
    }
    render(runtime);
    assert!(workbench(runtime).context_menu.is_open());
}
fn choose(runtime: &mut UiRuntime) {
    let key = format!("{TEXT}text.file");
    let rect = workbench(runtime).context_menu.command_rect(&key).unwrap();
    let point = Point::new(rect.x + 10., rect.y + rect.height / 2.);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}

#[test]
fn group_context_menu_queues_one_original_settings_transaction_and_waits_for_success() {
    let (mut runtime, point) = fixture();
    open(&mut runtime, point);
    let items = &workbench(&mut runtime).context_menu.items;
    assert!(items[0].checked);
    assert!(!items[1].checked);
    choose(&mut runtime);
    let w = workbench(&mut runtime);
    let commands = w.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "settings/apply");
    assert_eq!(w.tool_groups()[0].style, ToolbarGroupStyle::IconsOnly);
    assert!(
        w.take_context_menu_request().is_none(),
        "不走领域菜单执行器"
    );
    let model: EditorSettingsModel =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(model.revision, 1);
    assert!(w.set_settings_model(model));
    render(&mut runtime);
    let w = workbench(&mut runtime);
    assert_eq!(w.tool_groups()[0].style, ToolbarGroupStyle::IconAndText);
    assert_eq!(w.tool_groups()[1].style, ToolbarGroupStyle::IconAndText);
    assert!(w.take_host_commands().is_empty(), "成功投影不产生写盘回环");
    open(&mut runtime, point);
    let items = &workbench(&mut runtime).context_menu.items;
    assert!(!items[0].checked);
    assert!(items[1].checked);
}

#[test]
fn removed_or_hidden_tool_group_cannot_apply_old_context_choice() {
    for hidden in [false, true] {
        let (mut runtime, point) = fixture();
        open(&mut runtime, point);
        if hidden {
            let w = workbench(&mut runtime);
            let panel = w.dock_layout.panel_for_tab("tools").unwrap();
            w.dock_layout.set_panel_visible(&panel, false);
        } else {
            workbench(&mut runtime).set_document_tool_contribution(Some(("new".into(), vec![])));
            render(&mut runtime);
        }
        choose(&mut runtime);
        assert!(workbench(&mut runtime).take_host_commands().is_empty());
    }
}
