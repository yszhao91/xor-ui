//! 补原提示短标题与按下中间帧的控制；所有命中仍由原Runtime和Toolbar完成。
use super::*;

const SHORT_TITLE: &str = "保存";

fn save_point(runtime: &mut UiRuntime) -> Point {
    let view = toolbar(runtime);
    let rect = view
        .transform
        .local_rect_to_world(view.item_rect("save").expect("原图文组保存动作"));
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

fn dispatch_control(runtime: &mut UiRuntime, event: UiEvent) -> bool {
    let outcome = runtime.dispatch_event(&event);
    assert!(outcome.application_actions.is_empty() && outcome.clipboard_commands.is_empty());
    outcome.redraw_requested
}

fn visible_body(runtime: &mut UiRuntime, baseline: usize) -> Rect {
    let mut ctx = UIRenderContext::new_headless(900, 400, Theme::dark());
    assert!(
        ctx.text_renderer.font_system.is_some(),
        "复用原共享字体，不用无字体估宽"
    );
    runtime.render(&mut ctx);
    let mut color = ctx.theme.colors.bg_popover;
    color[3] = 1.0;
    // 短Save复用原弹层正文角色，不把focus/border直边或最后一块当正文。
    let bodies = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|shape| shape.color == color)
        .collect::<Vec<_>>();
    assert_eq!(
        bodies.len(),
        baseline + 1,
        "原Toolbar之外恰有一个真实提示body"
    );
    let body = bodies[0];
    assert_eq!(body.color, color);
    // 13px正文和每侧12px是原Tooltip的固定内容合同，不复制fit/placement算法。
    assert!(ctx.measure_text(SHORT_TITLE, 13.0) <= body.rect.width - 24.0);
    body.rect
}

fn assert_no_action(runtime: &mut UiRuntime) {
    assert!(toolbar(runtime).take_clicked_key().is_none());
}

#[test]
fn short_default_tooltip_hover_shows_complete_title_and_leave_hides() {
    let (mut runtime, baseline) = fixture();
    let point = save_point(&mut runtime);
    let view = toolbar(&mut runtime);
    let save = view.items.iter().find(|item| item.key == "save").unwrap();
    assert!(save.tooltip.is_none(), "本例须走原短标签回退而非另写长提示");
    assert_eq!(save.tooltip_text(), SHORT_TITLE);
    assert_eq!(view.item_rect("save").unwrap().width, 76.0);
    assert_eq!(view.item_rect("move").unwrap().width, 28.0);
    assert_eq!(runtime.focused(), None);
    assert_eq!(render(&mut runtime), baseline);
    assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
    assert_eq!(toolbar(&mut runtime).hovered_key(), Some("save"));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), Some("save"));
    visible_body(&mut runtime, baseline);
    assert_no_action(&mut runtime);
    assert!(!dispatch_control(
        &mut runtime,
        UiEvent::pointer_move(point)
    ));
    visible_body(&mut runtime, baseline);
    let leave = UiEvent::pointer(point, crate::PointerButton::Left, PointerPhase::Leave);
    assert!(dispatch_control(&mut runtime, leave));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    assert_eq!(runtime.focused(), None);
    assert_no_action(&mut runtime);
    assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
    visible_body(&mut runtime, baseline);
    assert_no_action(&mut runtime);
}

#[test]
fn hovered_tooltip_hides_on_down_and_stays_hidden_until_fresh_hover() {
    let (mut runtime, baseline) = fixture();
    let point = save_point(&mut runtime);
    assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
    visible_body(&mut runtime, baseline);
    assert!(dispatch_control(&mut runtime, UiEvent::pointer_down(point)));
    let id = toolbar(&mut runtime).focus_id();
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(toolbar(&mut runtime).pressed_key.as_deref(), Some("save"));
    assert_eq!(toolbar(&mut runtime).hovered_key(), Some("save"));
    assert_no_action(&mut runtime);
    // 首业务目标：Down已自然触发原FM Focus，立即观测；尚无Up/Click/Move或synchronize。
    assert_eq!(
        toolbar(&mut runtime).tooltip_key(),
        None,
        "按下当帧必须撤回提示"
    );
    assert_eq!(render(&mut runtime), baseline);
    // 原键盘Owner与原同点hover均不能让仍按住的提示重新出现。
    assert!(dispatch_control(
        &mut runtime,
        UiEvent::key_down(KeyCode::End)
    ));
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(toolbar(&mut runtime).focused_key(), Some("save"));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    assert!(!dispatch_control(
        &mut runtime,
        UiEvent::pointer_move(point)
    ));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    assert_no_action(&mut runtime);
    dispatch_control(&mut runtime, UiEvent::pointer_up(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("save")
    );
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    dispatch_control(&mut runtime, UiEvent::pointer_click(point));
    assert_no_action(&mut runtime);
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    // 释放后新hover重新有资格；不丢旧手势尾屏障，也不吞下一次DownClick协议。
    assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
    visible_body(&mut runtime, baseline);
    dispatch_control(&mut runtime, UiEvent::pointer_down(point));
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    assert_no_action(&mut runtime);
    dispatch_control(&mut runtime, UiEvent::pointer_click(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("save")
    );
    assert_eq!(toolbar(&mut runtime).tooltip_key(), None);
    assert_eq!(render(&mut runtime), baseline);
    let outside = blank(&mut runtime);
    dispatch_control(&mut runtime, UiEvent::pointer_move(outside));
    assert_eq!(render(&mut runtime), baseline);
    assert!(dispatch_control(&mut runtime, UiEvent::pointer_move(point)));
    visible_body(&mut runtime, baseline);
    assert_no_action(&mut runtime);
}

#[path = "visibility_controls/click_only_focus.rs"]
mod click_only_focus;
