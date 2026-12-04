//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn comment() -> Comment {
    Comment::message("Mina", "Looks good.\nPlease wire this into the editor.")
        .datetime("12:14")
        .action(CommentAction::new("Reply"))
        .action(CommentAction::new("Resolve"))
        .action(CommentAction::new("Delete").danger(true).disabled(true))
        .reply(Comment::message("Alex", "Done.").datetime("12:18"))
}

#[test]
fn comment_renders_surface_avatar_actions_and_replies() {
    let mut comment = comment();
    let mut ctx = UIRenderContext::new_headless(520, 260, Theme::light());

    Component::render(&mut comment, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|fill| fill.rect.width >= DEFAULT_WIDTH));
    assert!(fills.iter().any(|fill| {
        (fill.rect.width - AVATAR_SIZE).abs() <= 0.01
            && (fill.rect.height - AVATAR_SIZE).abs() <= 0.01
    }));
    assert!(fills.iter().any(|fill| {
        (fill.rect.height - ACTION_HEIGHT).abs() <= 0.01 && fill.rect.width >= 42.0
    }));
    assert!(comment.local_bounds().height > comment.own_height());
}

#[test]
fn action_hover_and_click_report_action_key() {
    let mut comment = comment();
    comment.update_transform(&Transform2D::translate(100.0, 200.0));
    let first_action = comment.action_rects_at(Point::new(0.0, 0.0))[0].1;
    let world = Point::new(100.0 + first_action.x + 4.0, 200.0 + first_action.y + 4.0);

    assert_eq!(
        Component::handle_event(
            &mut comment,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(world)
        ),
        EventPropagation::Stop
    );
    assert_eq!(comment.hovered_action(), Some("Reply"));

    assert_eq!(
        Component::handle_event(
            &mut comment,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(world)
        ),
        EventPropagation::Stop
    );
    assert_eq!(comment.take_clicked_action().as_deref(), Some("Reply"));
}

#[test]
fn disabled_action_does_not_click() {
    let mut comment = comment();
    let disabled_action = comment.action_rects_at(Point::new(0.0, 0.0))[2].1;
    let point = Point::new(disabled_action.x + 4.0, disabled_action.y + 4.0);

    assert_eq!(
        Component::handle_event(
            &mut comment,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(comment.clicked_action(), None);
}

#[test]
fn keyboard_activates_hovered_action() {
    let mut comment = comment();
    let first_action = comment.action_rects_at(Point::new(0.0, 0.0))[0].1;
    Component::handle_event(
        &mut comment,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_move(Point::new(first_action.x + 4.0, first_action.y + 4.0)),
    );

    assert_eq!(
        Component::handle_event(
            &mut comment,
            &mut crate::core::EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter)
        ),
        EventPropagation::Stop
    );
    assert_eq!(comment.take_clicked_action().as_deref(), Some("Reply"));
}

#[test]
fn empty_comment_renders_empty_content_state() {
    let mut comment = Comment::default().action(CommentAction::new("Reply"));
    let mut ctx = UIRenderContext::new_headless(520, 140, Theme::light());

    Component::render(&mut comment, &mut ctx);

    assert!(ctx.shape_renderer.debug_fill_rects().len() >= 3);
    assert!(comment.local_bounds().height >= MIN_HEIGHT);
}
