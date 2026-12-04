use super::*;
use crate::editor::workbench::host::ViewportChromeAction;
use xor_ui::core::SemanticIcon;

fn fixture_model(count: usize) -> ViewportChromeModel {
    let mut model = ViewportChromeModel::new(1);
    model.view_styles = (0..count)
        .map(|index| {
            ViewportChromeAction::new(
                index.to_string(),
                "A",
                SemanticIcon::Frame,
                format!("view/{index}"),
            )
        })
        .collect();
    model
}

fn inside(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right() + 0.01
        && inner.bottom() <= outer.bottom() + 0.01
}

#[test]
fn chrome_layout_stays_inside_wide_and_narrow_viewports() {
    for viewport in [
        Rect::new(20.0, 40.0, 1280.0, 720.0),
        Rect::new(10.0, 20.0, 360.0, 420.0),
        Rect::new(0.0, 0.0, 240.0, 260.0),
    ] {
        let value = layout(viewport, &fixture_model(3));
        for rect in [
            value.axis,
            value.info,
            value.styles,
            value.selection,
            value.legend,
        ] {
            assert!(inside(viewport, rect), "{rect:?} escaped {viewport:?}");
        }
        assert!(value.info.y >= value.axis.bottom() || value.info.x >= value.axis.right());
    }
}

#[test]
fn narrow_layout_keeps_primary_blocks_separate() {
    let value = layout(Rect::new(0.0, 0.0, 320.0, 300.0), &fixture_model(3));
    assert!(value.compact);
    assert!(value.info.y >= value.axis.bottom());
    assert!(value.selection.bottom() <= 290.01);
}

#[test]
fn style_click_resolves_configured_command() {
    let viewport = Rect::new(0.0, 0.0, 900.0, 600.0);
    let mut model = ViewportChromeModel::new(1);
    model.view_styles = vec![
        ViewportChromeAction::new("a", "A", SemanticIcon::Frame, "view/a"),
        ViewportChromeAction::new("b", "B", SemanticIcon::Fallback, "view/b"),
        ViewportChromeAction::new("c", "C", SemanticIcon::Construction, "view/c"),
    ];
    let value = layout(viewport, &model);
    let item = value.style_items[1];
    let point = Point::new(item.x + item.width / 2.0, item.y + item.height / 2.0);
    assert_eq!(
        command_at(viewport, &model, point).as_deref(),
        Some("view/b")
    );
}

#[test]
fn viewport_action_titles_fit_their_own_content_without_changing_hit_commands() {
    let mut model = ViewportChromeModel::new(1);
    model.view_styles = ["光照 (Lit)", "网格", "光栅化诊断模式", "深度", "世界法线"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            ViewportChromeAction::new(
                index.to_string(),
                label,
                SemanticIcon::Frame,
                format!("view/{index}"),
            )
        })
        .collect();
    for width in [640.0, 714.0, 900.0, 1280.0] {
        let viewport = Rect::new(10.0, 20.0, width, 600.0);
        let chrome = layout(viewport, &model);
        let mut ctx = UIRenderContext::new_headless(1400, 700, xor_ui::core::Theme::light());
        presentation::draw_styles(&mut ctx, &chrome, &model, None);
        for (index, action) in model.view_styles.iter().enumerate() {
            let item = chrome.style_items[index];
            let budget = item.width - 38.0;
            let title = xor_ui::core::text_fit::fit_text(&ctx, &action.label, budget, 12.0);
            assert!(ctx.measure_text(&title, 12.0) <= budget + 0.01);
            let point = Point::new(item.x + item.width / 2.0, item.y + item.height / 2.0);
            assert_eq!(
                command_at(viewport, &model, point).as_deref(),
                Some(action.command_id.as_str())
            );
        }
    }
}

#[test]
fn viewport_segments_share_visual_height_and_do_not_accept_clicks_in_gaps() {
    let mut model = ViewportChromeModel::new(1);
    model.view_styles = (0..5)
        .map(|index| {
            ViewportChromeAction::new(
                index.to_string(),
                "A",
                SemanticIcon::Frame,
                format!("view/{index}"),
            )
        })
        .collect();
    for width in [240.0, 360.0, 620.0, 832.0, 1280.0] {
        let viewport = Rect::new(10.0, 20.0, width, 600.0);
        let chrome = layout(viewport, &model);
        let first = chrome.style_items[0];
        for (index, action) in model.view_styles.iter().enumerate() {
            let item = chrome.style_items[index];
            assert!(inside(chrome.styles, item));
            assert_eq!(item.y, first.y);
            assert_eq!(item.height, first.height);
            let center = Point::new(item.x + item.width / 2.0, item.y + item.height / 2.0);
            assert_eq!(
                command_at(viewport, &model, center).as_deref(),
                Some(action.command_id.as_str())
            );
            if index + 1 < model.view_styles.len() {
                let next = chrome.style_items[index + 1];
                assert!(next.x > item.right());
                let gap = Point::new((item.right() + next.x) / 2.0, center.y);
                assert!(command_at(viewport, &model, gap).is_none());
            }
        }
    }
}

#[test]
fn viewport_segments_fit_label_width_instead_of_stretching_empty_space() {
    let mut model = ViewportChromeModel::new(1);
    model.show_axes = false;
    model.view_styles = ["光照 (Lit)", "线框", "光照 + 边线", "深度", "世界法线"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            ViewportChromeAction::new(
                index.to_string(),
                label,
                SemanticIcon::Frame,
                format!("view/{index}"),
            )
        })
        .collect();
    let wide = layout(Rect::new(0.0, 0.0, 1280.0, 720.0), &model);
    let standard = layout(Rect::new(0.0, 0.0, 832.0, 600.0), &model);
    assert!(!wide.compact_styles && !standard.compact_styles);
    assert_eq!(
        wide.styles.width, standard.styles.width,
        "增大视口不能把短标签按钮拉长，产生额外空白"
    );
    assert!(wide.styles.width < 5.0 * 112.0);
    assert!(
        wide.style_items[1].width < wide.style_items[4].width,
        "线框与深度应比长标签按钮窄"
    );
    let mut ctx = UIRenderContext::new_headless(1400, 800, xor_ui::core::Theme::light());
    ctx.text_renderer.font_system = crate::core::font::FontSystem::shared().ok();
    for (index, item) in wide.style_items.iter().enumerate() {
        let text_width = ctx.measure_text(&model.view_styles[index].label, style_layout::FONT_SIZE);
        let content = style_layout::ITEM_PADDING * 2.0
            + style_layout::ICON_SIZE
            + style_layout::ICON_GAP
            + text_width;
        assert!(
            (item.width - content).abs() < 0.01,
            "宽度仅由原文字与统一图标/内边距组成"
        );
    }
    let narrow = layout(Rect::new(0.0, 0.0, 240.0, 300.0), &model);
    assert!(narrow.compact_styles);
    for item in &narrow.style_items {
        assert!(item.width <= 32.0);
    }
    assert!(
        command_at(
            Rect::new(0.0, 0.0, 179.0, 300.0),
            &model,
            Point::new(100.0, 20.0)
        )
        .is_none(),
        "不可见工具条不得阻断Canvas输入"
    );
}

#[test]
fn viewport_mode_hover_uses_visible_command_and_clears_when_pointer_leaves() {
    use crate::{Component, EditorWorkbench, EditorWorkbenchProfile, EventCtx, UiEvent};
    let mut workbench =
        EditorWorkbench::new_with_profile(1000.0, 700.0, EditorWorkbenchProfile::default());
    let mut model = fixture_model(3);
    model.show_axes = false;
    workbench.set_viewport_chrome_model(model.clone());
    workbench.layout();
    let panel = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(id, rect)| (id == "scene").then_some(EditorWorkbench::dock_content_rect(rect)))
        .unwrap();
    let viewport = workbench.read_state(|state| super::super::scene_viewport_rect(panel, state));
    let item = layout(viewport, &model).style_items[1];
    let mut events = EventCtx::default();
    Component::handle_event(
        &mut workbench,
        &mut events,
        &UiEvent::pointer_move(Point::new(
            item.x + item.width / 2.0,
            item.y + item.height / 2.0,
        )),
    );
    assert_eq!(
        workbench.read_state(|state| state.hovered_viewport_command.clone()),
        Some("view/1".into())
    );
    assert!(
        workbench.take_host_commands().is_empty(),
        "悬停不能切换模式或写作者状态"
    );
    Component::handle_event(&mut workbench, &mut events, &UiEvent::pointer_leave());
    assert!(workbench.read_state(|state| state.hovered_viewport_command.is_none()));
}
