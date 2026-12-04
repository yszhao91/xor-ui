//! 原菜单必须核自身owner、当前open及实际命中，错误通知不得清旧尾资格。
use super::*;
use crate::{Theme, Transform2D, UiRuntime};

fn menu(runtime: &mut UiRuntime) -> &mut ContextMenu {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
#[test]
fn context_menu_opening_release_owner_notice_rejects_foreign_closed_and_outside() {
    let mut value = ContextMenu::with_config(
        vec![ContextMenuItem::new("original/action", "原动作")],
        ContextMenuConfig {
            trigger_on_right_click: false,
            ..Default::default()
        },
    );
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    runtime.render(&mut UIRenderContext::new_headless(500, 400, Theme::light()));
    let owner = menu(&mut runtime).overlay.owner();
    menu(&mut runtime).open_at(Point::new(20., 40.));
    menu(&mut runtime).retain_opening_release(&UiEvent::pointer_up(Point::new(10., 10.)));
    runtime.synchronize();
    let row = menu(&mut runtime).panels()[0].rows[0].1;
    let inside = Point::new(row.x + 10., row.y + 10.);
    let outside = Point::new(400., 300.);
    assert!(!menu(&mut runtime).observe_consumed_overlay_down(
        crate::ComponentId::new_v4(),
        &UiEvent::pointer_down(inside)
    ));
    assert!(
        !menu(&mut runtime).observe_consumed_overlay_down(owner, &UiEvent::pointer_down(outside))
    );
    assert!(!menu(&mut runtime).observe_consumed_overlay_down(owner, &UiEvent::pointer_up(inside)));
    runtime.dispatch_event(&UiEvent::pointer_click(inside));
    assert!(
        menu(&mut runtime).take_clicked_key().is_none(),
        "错误owner/阶段/命中不能撤销原尾屏障"
    );
    assert!(menu(&mut runtime).is_open());
    runtime.dispatch_event(&UiEvent::pointer_click(inside));
    assert_eq!(
        menu(&mut runtime).take_clicked_key().as_deref(),
        Some("original/action")
    );
    assert!(
        !menu(&mut runtime).observe_consumed_overlay_down(owner, &UiEvent::pointer_down(inside)),
        "关闭的原owner不能接受通知"
    );
}
