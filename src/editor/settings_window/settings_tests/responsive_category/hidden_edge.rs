//! 复用原响应式合同的真实Runtime；零宽导航不能夺走正文边界的Click/Wheel。
use super::*;
use crate::{WheelEvent, WheelType};

#[test]
fn settings_hidden_category_left_edge_click_cannot_restore_an_invisible_filter() {
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model(), 920., 720.));
    frame(&mut runtime, 920);
    select_files(&mut runtime);
    root(&mut runtime).set_size(560., 720.);
    frame(&mut runtime, 560);
    assert_eq!(root(&mut runtime).inspector.settings_category(), None);
    let area = root(&mut runtime).categories_rect();
    assert_eq!(area.width, 0.);
    let edge =
        root(&mut runtime)
            .transform
            .local_rect_to_world(Rect::new(area.x, area.y + 65., 0., 0.));
    let point = Point::new(edge.x, edge.y);
    let authored = root(&mut runtime).current_model();
    assert!(gesture(&mut runtime, point).is_empty());
    search(&mut runtime, "窗口显示偏好");
    let visible = root(&mut runtime)
        .inspector
        .property_field_world_rect("appearance/enabled");
    eprintln!(
        "SETTINGS_HIDDEN_EDGE_CLICK point={point:?} category={:?} actual_field={visible:?}",
        root(&mut runtime).inspector.settings_category()
    );
    assert!(visible.is_some(), "零宽导航边界点击不得重新建立隐藏分类");
    assert_eq!(root(&mut runtime).inspector.settings_category(), None);
    assert_eq!(root(&mut runtime).current_model(), authored);
    root(&mut runtime).set_size(920., 720.);
    frame(&mut runtime, 920);
    search(&mut runtime, "");
    select_files(&mut runtime);
}

fn wheel(runtime: &mut UiRuntime, point: Point) {
    let result = runtime.dispatch_event(&UiEvent::Wheel(WheelEvent {
        modifiers: Default::default(),
        position: point,
        delta_x: 0.,
        delta_y: -1.,
        wheel_type: WheelType::Line,
    }));
    assert!(result.consumed && result.redraw_requested);
    assert!(result.application_actions.is_empty());
}

#[test]
fn settings_hidden_category_left_edge_wheel_reaches_the_original_scroll_owner() {
    // 原生允许560×420；两分类的原纵向属性行确实超过正文高度。
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model(), 560., 420.));
    runtime.render(&mut UIRenderContext::new_headless(560, 420, Theme::light()));
    let area = root(&mut runtime).categories_rect();
    assert_eq!(area.width, 0.);
    assert_eq!(root(&mut runtime).inspector.settings_category(), None);
    let original = root(&mut runtime).current_model();
    let original_field = root(&mut runtime)
        .inspector
        .property_field_world_rect("appearance/enabled")
        .unwrap();
    let before = root(&mut runtime).inspector.scroll_offset();
    assert_eq!(before, 0.);
    let edge =
        root(&mut runtime)
            .transform
            .local_rect_to_world(Rect::new(area.x, area.y + 65., 0., 0.));
    let point = Point::new(edge.x, edge.y);
    wheel(&mut runtime, point);
    let after = root(&mut runtime).inspector.scroll_offset();
    eprintln!(
        "SETTINGS_HIDDEN_EDGE_WHEEL point={point:?} body_scroll_before={before} after={after} category_scroll={}",
        root(&mut runtime).chrome.category_scroll
    );
    assert!(after > before, "零宽导航不得拦走原正文边界滚轮");
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_world_rect("appearance/enabled")
            .unwrap()
            .y
            < original_field.y
    );
    assert_eq!(root(&mut runtime).chrome.category_scroll, 0.);
    assert_eq!(root(&mut runtime).current_model(), original);

    // 有宽度的原分类栏仍按自己的内容滚动，不能全局禁用分类Wheel。
    let mut many = model();
    for index in 0..12 {
        let mut section = many.sections[0].clone();
        section.key = format!("extra_{index}");
        many.sections.push(section);
    }
    let mut wide = UiRuntime::new(EditorSettingsWindow::new(many, 920., 420.));
    wide.render(&mut UIRenderContext::new_headless(920, 420, Theme::light()));
    let area = root(&mut wide).categories_rect();
    assert!(area.width > 0.);
    let saved = root(&mut wide).current_model();
    wheel(&mut wide, Point::new(area.x + 20., area.y + 65.));
    assert!(root(&mut wide).chrome.category_scroll > 0.);
    assert_eq!(root(&mut wide).inspector.scroll_offset(), 0.);
    assert_eq!(root(&mut wide).current_model(), saved);
}
