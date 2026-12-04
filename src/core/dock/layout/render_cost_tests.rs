//! 真实Runtime/Dock绘制的布局次数与几何合同；探针只在本测试线程存活。
use super::*;
use crate::core::{Theme, Transform2D, UiRuntime};
use std::{cell::Cell, sync::Mutex};

thread_local! {
    static COMPUTES: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn record_compute() {
    COMPUTES.with(|count| count.set(count.get() + 1));
}

fn take_computes() -> usize {
    COMPUTES.with(|count| count.replace(0))
}

type Draws = Arc<Mutex<Vec<(String, Rect, (f32, f32))>>>;

fn fixture() -> (DockLayout, Draws) {
    let root = DockNode::new_split(
        "root".into(),
        SplitDirection::Horizontal,
        0.5,
        DockNode::new_panel("left".into(), PanelTab::new("left", "左侧")),
        DockNode::new_panel("right".into(), PanelTab::new("right", "右侧")),
    );
    let draws: Draws = Arc::new(Mutex::new(Vec::new()));
    let sink = draws.clone();
    let mut dock = DockLayout::new(Rect::new(0., 0., 640., 400.))
        .with_root(root)
        .with_panel_renderer(Arc::new(move |key, rect, ctx| {
            sink.lock()
                .unwrap()
                .push((key.into(), rect, ctx.get_current_transform()));
        }));
    dock.set_header_actions(|_| {
        vec![DockHeaderAction {
            command: "session/new",
            icon: "codicon:add",
            tooltip: "新建会话",
            source_token: None,
        }]
    });
    dock.layout();
    take_computes();
    (dock, draws)
}

fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn context() -> UIRenderContext {
    UIRenderContext::new_headless(900, 650, Theme::light())
}

#[test]
fn runtime_dock_frame_computes_layout_once_and_preserves_geometry() {
    let (mut dock, draws) = fixture();
    dock.transform_mut().set_position(13., 17.);
    dock.update_transform(&Transform2D::translate(7., 11.));
    let expected = dock.get_panel_rects();
    assert_eq!(
        expected,
        vec![
            ("left".into(), Rect::new(0., 0., 318., 400.)),
            ("right".into(), Rect::new(322., 0., 318., 400.)),
        ]
    );
    let mut runtime = UiRuntime::new(dock);
    let mut ctx = context();
    ctx.push_transform(7., 11.);
    ctx.push_clip(Rect::new(0., 0., 850., 600.));
    let clip = ctx.current_clip();
    take_computes();
    runtime.render(&mut ctx);
    let computations = take_computes();
    assert_eq!(root(&mut runtime).get_panel_rects(), expected);
    assert_eq!(
        root(&mut runtime)
            .panel_hit(Point::new(10., 100.))
            .unwrap()
            .0,
        "left"
    );
    assert_eq!(
        root(&mut runtime)
            .panel_hit(Point::new(600., 100.))
            .unwrap()
            .0,
        "right"
    );
    assert!(root(&mut runtime).hit_test(40., 100.));
    assert_eq!(root(&mut runtime).split_ratio("root"), Some(0.5));
    assert_eq!(ctx.get_current_transform(), (7., 11.));
    assert_eq!(ctx.current_clip(), clip);
    let actual = draws.lock().unwrap();
    assert_eq!(actual.len(), 2);
    assert_eq!(
        actual[0],
        ("left".into(), Rect::new(4., 39., 310., 357.), (20., 28.))
    );
    assert_eq!(
        actual[1],
        ("right".into(), Rect::new(326., 39., 310., 357.), (20., 28.))
    );
    assert_eq!(computations, 1, "原Runtime同一Dock帧不得紧邻重复布局");
}

#[test]
fn direct_render_content_still_recomputes_after_bounds_change() {
    let (mut dock, draws) = fixture();
    dock.set_bounds(Rect::new(3., 5., 800., 420.));
    let mut ctx = context();
    // direct内容入口的调用者仍按原合同提供当前绘制stack。
    ctx.push_transform(20., 28.);
    ctx.push_clip(Rect::new(0., 0., 850., 600.));
    let clip = ctx.current_clip();
    take_computes();
    dock.render_content(&mut ctx);
    assert_eq!(take_computes(), 1);
    assert_eq!(dock.panel_rect("left"), Some(Rect::new(3., 5., 398., 420.)));
    assert_eq!(
        dock.panel_rect("right"),
        Some(Rect::new(405., 5., 398., 420.))
    );
    assert_eq!(dock.panel_hit(Point::new(20., 100.)).unwrap().0, "left");
    assert_eq!(ctx.get_current_transform(), (20., 28.));
    assert_eq!(ctx.current_clip(), clip);
    let actual = draws.lock().unwrap();
    assert_eq!(actual.len(), 2);
    assert_eq!(
        actual[0],
        ("left".into(), Rect::new(7., 44., 390., 377.), (20., 28.))
    );
}

#[test]
fn runtime_render_preserves_header_hover_press_capture_and_release() {
    let (dock, _) = fixture();
    let rect = dock.panel_rect("left").unwrap();
    let button = dock.header_buttons(dock.panel("left").unwrap(), rect)[0].0;
    let point = Point::new(button.x + 10., button.y + 10.);
    let mut runtime = UiRuntime::new(dock);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    assert!(root(&mut runtime).header_hovered.is_some());
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(root(&mut runtime).header_pressed.is_some());
    let capture = runtime.pointer_capture();
    assert_eq!(capture, root(&mut runtime).pointer_capture_registration());
    let hover = root(&mut runtime).header_hovered.clone();
    let pressed = root(&mut runtime).header_pressed.clone();
    let mut ctx = context();
    runtime.render(&mut ctx);
    assert_eq!(root(&mut runtime).header_hovered, hover);
    assert!(root(&mut runtime).header_pressed == pressed);
    assert_eq!(runtime.pointer_capture(), capture);
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(runtime.pointer_capture(), None);
    let commands = root(&mut runtime).take_header_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].command, "session/new");
    runtime.dispatch_event(&UiEvent::pointer_leave());
    assert!(root(&mut runtime).header_hovered.is_none());
    assert!(root(&mut runtime).take_header_commands().is_empty());
}
