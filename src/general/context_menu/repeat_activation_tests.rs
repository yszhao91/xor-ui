//! 原ContextMenu长按确认的真实组件合同，不依赖尚未实现的Chat按钮。
use super::*;

#[test]
fn context_menu_repeat_confirm_must_not_activate_first_item() {
    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut menu = ContextMenu::new(vec![ContextMenuItem::new("original/action", "原动作")]);
        let mut ctx = EventCtx::default();
        menu.open_at(Point::new(24.0, 48.0));
        menu.update_transform(&crate::Transform2D::identity());
        Component::reconcile_runtime_state(&mut menu, &mut ctx);
        let mut repeated = crate::KeyboardEvent::new(key, crate::KeyboardEventType::Down);
        repeated.repeat = true;
        assert_eq!(
            Component::handle_event(&mut menu, &mut ctx, &UiEvent::Keyboard(repeated)),
            EventPropagation::Stop,
        );
        assert!(
            menu.take_clicked_key().is_none(),
            "长按打开键不能执行原菜单首项"
        );
        assert!(menu.is_open(), "长按不能替代新的确认手势");
        Component::handle_event(&mut menu, &mut ctx, &UiEvent::key_up(key));
        assert!(menu.take_clicked_key().is_none());
        assert!(menu.is_open());
        Component::handle_event(&mut menu, &mut ctx, &UiEvent::key_down(key));
        assert_eq!(menu.take_clicked_key().as_deref(), Some("original/action"));
        assert!(!menu.is_open(), "新的非repeat按键仍能执行原动作");
    }
}
