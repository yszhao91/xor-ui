//! 原Workbench宽/窄Ribbon预算与实际Runtime点击；不替换Host执行链。
use super::*;
use crate::{CommandPaletteItem, Theme, ToolbarGroupStyle, UiRuntime};

fn root(rt: &mut UiRuntime) -> &mut EditorWorkbench {
    rt.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn commands() -> Vec<CommandPaletteItem> {
    (0..16)
        .map(|i| {
            CommandPaletteItem::new(format!("fixture/move/{i}"), "移动")
                .icon(SemanticIcon::Move3D)
                .tool_group(
                    format!("g{i}"),
                    format!("常用工具{i}"),
                    ToolbarGroupStyle::IconsOnly,
                )
        })
        .collect()
}
fn assert_bounds(w: &EditorWorkbench) {
    let available = w.toolbar_rect();
    let needed = Toolbar::measure_width(&w.toolbar.items, &w.toolbar.config).unwrap();
    assert!(needed <= available.width + 0.01);
    let fonts = crate::core::FontSystem::shared().unwrap();
    let headers: Vec<_> = w
        .toolbar
        .items
        .iter()
        .filter(|i| i.kind == ToolbarItemKind::GroupLabel)
        .map(|i| (i, w.toolbar.item_rect(&i.key).unwrap()))
        .collect();
    assert!(!headers.is_empty());
    for (item, rect) in &headers {
        assert!(rect.width >= fonts.shape_text(&item.label, 10.0).width + 7.99);
        assert!(rect.x >= 0.0 && rect.right() <= available.width + 0.01);
    }
    for pair in headers.windows(2) {
        assert!(pair[0].1.right() <= pair[1].1.x);
    }
    for item in w
        .toolbar
        .items
        .iter()
        .filter(|i| i.key.starts_with("ribbon/command/"))
    {
        let rect = w.toolbar.item_rect(&item.key).unwrap();
        assert_eq!(rect.width, 28.0);
        let height = if w.toolbar.config.appearance == crate::ToolbarAppearance::Ribbon {
            28.0
        } else {
            26.0
        };
        assert_eq!(
            rect.height, height,
            "保原Ribbon/44px Grouped高度，不借标题改按钮尺寸"
        );
        assert!(rect.x >= 0.0 && rect.right() <= available.width + 0.01);
    }
}

#[test]
fn workbench_runtime_caption_width_budget_keeps_overflow_visible_and_clicks_once_after_resize() {
    for show_edit_mode_stack in [false, true] {
        for scale in [1.0, 1.5, 2.0] {
            let profile = EditorWorkbenchProfile {
                grouped_toolbar: true,
                show_edit_mode_stack,
                tool_shelf_menu_keys: &["file"],
                toolbar_overflow_always_visible: true,
                ..Default::default()
            };
            let mut w = EditorWorkbench::new_with_profile(1600.0, 900.0, profile);
            w.set_document_tool_contribution(Some(("标题测试".into(), commands())));
            w.update_transform(&Transform2D::identity());
            w.layout();
            let mut rt = UiRuntime::new(w);
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(1600, 900, scale, Theme::dark());
            rt.render(&mut ctx);
            assert_bounds(root(&mut rt));
            assert_eq!(
                root(&mut rt)
                    .toolbar
                    .items
                    .iter()
                    .filter(|i| i.kind == ToolbarItemKind::GroupLabel)
                    .count(),
                16
            );
            root(&mut rt).set_size(720.0, 640.0);
            root(&mut rt).layout();
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(720, 640, scale, Theme::light());
            rt.render(&mut ctx);
            assert_bounds(root(&mut rt));
            assert!(
                root(&mut rt)
                    .toolbar_item_rect("toolbar/overflow")
                    .is_some()
            );
            let rect = root(&mut rt)
                .toolbar_item_rect("ribbon/command/fixture/move/0")
                .unwrap();
            let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
            for event in [
                UiEvent::pointer_move(point),
                UiEvent::pointer_down(point),
                UiEvent::pointer_up(point),
                UiEvent::pointer_click(point),
            ] {
                rt.dispatch_event(&event);
            }
            let commands = root(&mut rt).take_host_commands();
            assert_eq!(commands.len(), 1);
            assert_eq!(commands[0].key, "fixture/move/0");
            let rect = root(&mut rt).toolbar_item_rect("toolbar/overflow").unwrap();
            let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
            for event in [
                UiEvent::pointer_down(point),
                UiEvent::pointer_up(point),
                UiEvent::pointer_click(point),
            ] {
                rt.dispatch_event(&event);
            }
            assert!(root(&mut rt).command_palette.is_open());
            assert!(root(&mut rt).take_host_commands().is_empty());
            assert!(
                root(&mut rt)
                    .toolbar_item_rect("ribbon/command/fixture/move/15")
                    .is_none(),
                "被溢出的末组不能仍占据可见工具带命中槽"
            );
            // 沿原overflow打开的命令面板输入/回车，证明隐藏命令仍实际可达一次。
            rt.dispatch_event(&UiEvent::Text(crate::TextEvent::new("fixture/move/15")));
            assert_eq!(root(&mut rt).command_palette.query(), "fixture/move/15");
            rt.dispatch_event(&UiEvent::key_down(crate::KeyCode::Enter));
            rt.dispatch_event(&UiEvent::key_up(crate::KeyCode::Enter));
            let commands = root(&mut rt).take_host_commands();
            assert_eq!(commands.len(), 1);
            assert_eq!(commands[0].key, "fixture/move/15");
            rt.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
            root(&mut rt).set_size(1600.0, 900.0);
            root(&mut rt).layout();
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(1600, 900, scale, Theme::dark());
            rt.render(&mut ctx);
            assert_bounds(root(&mut rt));
            assert_eq!(
                root(&mut rt)
                    .toolbar
                    .items
                    .iter()
                    .filter(|i| i.kind == ToolbarItemKind::GroupLabel)
                    .count(),
                16
            );
            let rect = root(&mut rt)
                .toolbar_item_rect("ribbon/command/fixture/move/15")
                .unwrap();
            let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
            for event in [
                UiEvent::pointer_down(point),
                UiEvent::pointer_up(point),
                UiEvent::pointer_click(point),
            ] {
                rt.dispatch_event(&event);
            }
            let commands = root(&mut rt).take_host_commands();
            assert_eq!(commands.len(), 1);
            assert_eq!(commands[0].key, "fixture/move/15");
        }
    }
}
