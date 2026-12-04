//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;

#[test]
fn descriptions_render_surface_and_label_backgrounds() {
    let mut descriptions = Descriptions::new(
        DescriptionsConfig::new()
            .title("Entity")
            .bordered(true)
            .column(2),
    )
    .items([
        DescriptionsItem::new("Name", "Player"),
        DescriptionsItem::new("Tag", "PlayerControlled"),
        DescriptionsItem::new("Script", "player_controller.rs").span(2),
    ]);
    let mut ctx = UIRenderContext::new_headless(700, 200, Theme::light());

    Component::render(&mut descriptions, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|fill| fill.rect.width >= 640.0));
    assert!(
        fills
            .iter()
            .any(|fill| { (fill.rect.height - ROW_HEIGHT).abs() <= 0.01 && fill.color[3] > 0.0 })
    );
    assert_eq!(
        descriptions.local_bounds().height,
        TITLE_HEIGHT + ROW_HEIGHT * 2.0
    );
}

#[test]
fn descriptions_empty_state_has_background() {
    let mut descriptions = Descriptions::default().title("Properties");
    let mut ctx = UIRenderContext::new_headless(700, 180, Theme::light());

    Component::render(&mut descriptions, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.height >= EMPTY_HEIGHT)
    );
}
