//! 原Runtime真实NavRail焦点切换必须在紧接的绘制中生效；不手写Focus owner或补一次同步。
use super::*;
use crate::core::KeyCode;

const DOCUMENT: &str = "text:README.md";
const DOCUMENT_ITEM: &str = "sidebar/panel/text:README.md";

fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

fn focused_document(runtime: &mut UiRuntime) -> crate::core::ComponentId {
    let rail = wb(runtime).sidebar_tabs.focus_registration().unwrap().id;
    for _ in 0..256 {
        dispatch(runtime, UiEvent::key_down(KeyCode::Tab));
        if runtime.focused() == Some(rail) {
            break;
        }
    }
    assert_eq!(runtime.focused(), Some(rail), "必须自然Tab到真实Rail");
    let index = wb(runtime)
        .sidebar_panel_tabs()
        .iter()
        .position(|tab| tab.key == DOCUMENT)
        .unwrap();
    dispatch(runtime, UiEvent::key_down(KeyCode::Home));
    for _ in 0..index {
        dispatch(runtime, UiEvent::key_down(KeyCode::Down));
    }
    rail
}

fn ring_drawn(runtime: &mut UiRuntime) -> bool {
    let row = wb(runtime).sidebar_tabs.item_rect(DOCUMENT_ITEM).unwrap();
    let mut ctx = UIRenderContext::new_headless(1440, 900, Theme::dark());
    // 直接绘制本次事件后的原树，不能先synchronize让reconcile替丢失的Blur擦尾。
    runtime.render(&mut ctx);
    let active = Rect::new(row.x, row.y + 5., 3., (row.height - 10.).max(0.));
    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| { fill.rect == active && fill.color == ctx.theme.colors.primary }),
        "撤销焦点框不得顺便清掉原当前文档active竖条"
    );
    let (_, count) = ctx.shape_renderer.geometry_counts();
    // 原Rail的1px上边框右端外角；左侧active竖条没有这个几何点。
    ctx.shape_renderer
        .indexed_positions_for_test(0..count as u32)
        .any(|[x, y]| (x - (row.right() - 1.)).abs() < 0.01 && (y - (row.y + 0.5)).abs() < 0.01)
}

#[test]
fn sidebar_rail_window_unfocus_clears_real_ring_before_next_synchronize() {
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
    let mut root = EditorWorkbench::new_with_profile(1440., 900., profile);
    root.update_transform(&Transform2D::identity());
    root.open_text_document("README.md", "# 原作者\n".into());
    root.layout();
    let instance = root
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == DOCUMENT)
        .unwrap()
        .instance_id();
    let source = root.dock_layout.tab_header_rect(DOCUMENT).unwrap();
    let target = root.dock_layout.panel_rect("hierarchy").unwrap();
    let mut runtime = UiRuntime::new(root);
    let original = author(&mut runtime);
    let target = Point::new(target.x + target.width * 0.5, target.y + 16.);
    for event in [
        UiEvent::pointer_down(center(source)),
        UiEvent::pointer_move(target),
        UiEvent::pointer_up(target),
    ] {
        dispatch(&mut runtime, event);
    }
    runtime.synchronize();
    wb(&mut runtime).layout();
    assert_eq!(
        wb(&mut runtime).view_region(DOCUMENT),
        ViewRegion::PrimarySidebar
    );
    let rail = focused_document(&mut runtime);
    assert!(ring_drawn(&mut runtime), "失焦前须真实画出README焦点环");
    let explorer = wb(&mut runtime)
        .sidebar_tabs
        .item_rect("sidebar/panel/explorer")
        .unwrap();
    dispatch(&mut runtime, UiEvent::pointer_move(center(explorer)));
    assert!(wb(&mut runtime).sidebar_tabs.hovered_item().is_some());
    dispatch(&mut runtime, UiEvent::Window(crate::WindowEvent::Unfocused));
    assert_eq!(runtime.focused(), None);
    assert!(wb(&mut runtime).sidebar_tabs.hovered_item().is_none());
    let drawn = ring_drawn(&mut runtime);
    eprintln!(
        "SIDEBAR_RAIL_UNFOCUS runtime_focus={:?} original_rail={rail} ring_drawn={drawn} author_same={}",
        runtime.focused(),
        author(&mut runtime) == original
    );
    assert!(
        !drawn,
        "Runtime已失焦时，原NavRail不得在下一帧保留完整焦点环"
    );
    assert_eq!(author(&mut runtime), original);

    // 下一轮自然Tab仍可到原实例；普通派发的伪Blur没有原Runtime收据。
    assert_eq!(focused_document(&mut runtime), rail);
    assert!(ring_drawn(&mut runtime));
    dispatch(
        &mut runtime,
        UiEvent::Blur(crate::BlurEvent {
            target_id: rail.to_string(),
        }),
    );
    assert_eq!(runtime.focused(), Some(rail));
    assert!(ring_drawn(&mut runtime));
    // 普通ShiftTab转移焦点同样必须在紧接的原绘制里撤环。
    let UiEvent::Keyboard(mut backward) = UiEvent::key_down(KeyCode::Tab) else {
        unreachable!()
    };
    backward.shift = true;
    dispatch(&mut runtime, UiEvent::Keyboard(backward));
    assert_ne!(runtime.focused(), Some(rail));
    assert!(!ring_drawn(&mut runtime));
    assert_eq!(author(&mut runtime), original);
    assert_eq!(
        wb(&mut runtime)
            .all_panels()
            .into_iter()
            .find(|tab| tab.key == DOCUMENT)
            .unwrap()
            .instance_id(),
        instance
    );
}
