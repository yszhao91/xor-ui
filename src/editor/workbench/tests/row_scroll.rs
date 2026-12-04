//! 原 UiRuntime 验收日志面板的持续滚动条与捕获，不用临时组件模拟交互。
use super::*;
use crate::core::{UiRuntime, WheelEvent, WheelType, WindowEvent};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn view(workbench: &EditorWorkbench, id: &str) -> panels::row_scroll::RowViewport {
    let bounds = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, rect)| (key == id).then(|| EditorWorkbench::dock_content_rect(rect)))
        .unwrap();
    if id == "console" {
        panels::console::row_viewport(bounds)
    } else {
        panels::output_log::row_viewport(bounds)
    }
}

fn bottom(workbench: &EditorWorkbench, id: &str) -> usize {
    workbench.read_state(|s| {
        if id == "console" {
            s.console.scroll_rows()
        } else {
            s.output_log.scroll_rows()
        }
    })
}

#[test]
fn overflowing_log_panels_expose_scrollbars_drag_page_cancel_and_clamp() {
    for id in ["console", "output_log"] {
        let mut workbench = EditorWorkbench::new(1200.0, 760.0);
        workbench.update_transform(&Transform2D::identity());
        workbench.layout();
        assert!(workbench.activate_panel_tab(id));
        workbench.with_state(|s| {
            let entry = EditorConsoleEntry::new(
                "Engine",
                (0..100)
                    .map(|i| format!("第 {i} 行实际多行输出"))
                    .collect::<Vec<_>>()
                    .join("\n"),
                EditorConsoleLevel::Info,
            );
            s.console.push_output(entry.clone());
            s.output_log.push(entry);
        });
        let mut runtime = UiRuntime::new(workbench);
        let mut ctx = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
        runtime.render(&mut ctx);
        let viewport = view(root(&mut runtime), id);
        let metrics = viewport
            .scrollbar(100, 0)
            .expect("首次渲染即有滚动条，不依赖悬停或滚轮");
        assert_eq!(metrics.thumb.bottom(), metrics.track.bottom());
        assert!(viewport.text_bounds(100).right() < metrics.track.x);
        let start = Point::new(metrics.thumb.x + 3.0, metrics.thumb.y + 3.0);
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_down(start))
                .pointer_capture
                .is_some()
        );
        // 离开面板也由原 Runtime 捕获处理，不能被 Dock 吞掉。
        runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
            start.x,
            viewport.bounds.y - 100.0,
        )));
        assert_eq!(bottom(root(&mut runtime), id), viewport.max_rows(100));
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_up(start))
                .pointer_capture
                .is_none()
        );
        let current = viewport
            .scrollbar(100, bottom(root(&mut runtime), id))
            .unwrap();
        let page = Point::new(current.track.x + 3.0, current.track.bottom() - 2.0);
        runtime.dispatch_event(&UiEvent::pointer_down(page));
        assert!(bottom(root(&mut runtime), id) < viewport.max_rows(100));
        runtime.dispatch_event(&UiEvent::pointer_up(page));
        let thumb = viewport
            .scrollbar(100, bottom(root(&mut runtime), id))
            .unwrap()
            .thumb;
        runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
            thumb.x + 2.0,
            thumb.y + 2.0,
        )));
        assert!(
            runtime
                .dispatch_event(&UiEvent::Window(WindowEvent::Unfocused))
                .pointer_capture
                .is_none()
        );
        assert!(root(&mut runtime).read_state(|s| s.row_scroll_drag.is_none()));
        root(&mut runtime).with_state(|s| {
            if id == "console" {
                s.console.clear_entries();
            } else {
                s.output_log.clear();
            }
        });
        runtime.render(&mut ctx);
        assert_eq!(bottom(root(&mut runtime), id), 0);
        assert!(viewport.scrollbar(0, 0).is_none());
        assert!(root(&mut runtime).take_host_commands().is_empty());
    }
}

#[test]
fn log_wheel_units_filter_and_resize_preserve_author_data() {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    assert!(workbench.activate_panel_tab("output_log"));
    workbench.with_state(|s| {
        for i in 0..120 {
            s.output_log.push(EditorConsoleEntry::new(
                "Engine",
                format!("line {i}"),
                EditorConsoleLevel::Info,
            ));
        }
    });
    let mut runtime = UiRuntime::new(workbench);
    let viewport = view(root(&mut runtime), "output_log");
    let position = Point::new(viewport.bounds.x + 2.0, viewport.bounds.y + 2.0);
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 44.0,
        wheel_type: WheelType::Pixel,
        position,
    }));
    assert_eq!(bottom(root(&mut runtime), "output_log"), 2);
    runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.0,
        delta_y: 1.0,
        wheel_type: WheelType::Page,
        position,
    }));
    assert_eq!(
        bottom(root(&mut runtime), "output_log"),
        2 + viewport.capacity()
    );
    let mut ctx = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    root(&mut runtime).with_state(|s| s.output_log_search.set_value("line 119"));
    runtime.render(&mut ctx);
    assert_eq!(bottom(root(&mut runtime), "output_log"), 0);
    assert_eq!(
        root(&mut runtime).read_state(|s| s.output_log.entries().len()),
        120
    );
    assert!(viewport.scrollbar(1, 0).is_none());
    // 当容器变大，无剩余溢出仍不产生负坐标/无意义的滚动条。
    let larger = panels::row_scroll::RowViewport {
        bounds: Rect::new(0.0, 0.0, 200.0, 5000.0),
        row_height: 22.0,
    };
    assert!(larger.scrollbar(120, 119).is_none());
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn log_first_drag_preserves_existing_text_focus_and_does_not_cancel_capture() {
    for id in ["console", "output_log"] {
        let mut workbench = EditorWorkbench::new(1200.0, 760.0);
        workbench.update_transform(&Transform2D::identity());
        workbench.layout();
        assert!(workbench.activate_panel_tab(id));
        workbench.with_state(|s| {
            let entry =
                EditorConsoleEntry::new("Engine", "line\n".repeat(100), EditorConsoleLevel::Info);
            s.console.push_output(entry.clone());
            s.output_log.push(entry);
        });
        let mut runtime = UiRuntime::new(workbench);
        let mut ctx = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
        runtime.render(&mut ctx);
        let workbench = root(&mut runtime);
        let panel = workbench
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| (key == id).then(|| EditorWorkbench::dock_content_rect(rect)))
            .unwrap();
        // 事件分发使用同一个面板布局；不能用绘制过程中临时投影后的输入变换猜位置。
        let bounds = if id == "console" {
            panels::console_input_rect(panel)
        } else {
            panels::output_log::search_rect(panel)
        };
        let input_id = workbench.read_state(|s| {
            if id == "console" {
                s.console_input.id()
            } else {
                s.output_log_search.id()
            }
        });
        let input_point = Point::new(bounds.x + 20.0, bounds.y + bounds.height / 2.0);
        runtime.dispatch_event(&UiEvent::pointer_down(input_point));
        runtime.dispatch_event(&UiEvent::pointer_up(input_point));
        runtime.dispatch_event(&UiEvent::pointer_click(input_point));
        assert_eq!(runtime.focused(), Some(input_id));
        let viewport = view(root(&mut runtime), id);
        let thumb = viewport.scrollbar(100, 0).unwrap().thumb;
        let start = Point::new(thumb.x + 3.0, thumb.y + 3.0);
        let down = runtime.dispatch_event(&UiEvent::pointer_down(start));
        assert_eq!(down.focused, Some(input_id));
        assert!(
            down.pointer_capture.is_some(),
            "第一次按下不得被随后文本Blur取消"
        );
        runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
            start.x,
            viewport.bounds.y - 100.0,
        )));
        assert_eq!(bottom(root(&mut runtime), id), viewport.max_rows(100));
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_up(start))
                .pointer_capture
                .is_none()
        );
        assert_eq!(runtime.focused(), Some(input_id));
        assert!(root(&mut runtime).take_host_commands().is_empty());
    }
}
