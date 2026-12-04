//! 原所有者的rendering职责；复用同一模型和执行合同。
use super::*;

#[test]
pub(super) fn all_showcase_tabs_render_finite_reasonable_rects() {
    for tab in AppState::main_tab_items() {
        let mut app = AppState::new();
        app.active_tab = tab.key.clone();
        let mut root = app.build_root_container(1200.0, 800.0);
        root.transform_mut().set_position(0.0, 0.0);
        root.transform_mut()
            .update_world_transform(&Transform2D::identity());

        let mut ctx = UIRenderContext::new_headless(1200, 800, Theme::light());
        root.render(&mut ctx);

        let mut rect_count = 0;
        for entry in ctx.shape_renderer.debug_fill_rects() {
            let rect = entry.rect;
            assert!(
                rect.x.is_finite()
                    && rect.y.is_finite()
                    && rect.width.is_finite()
                    && rect.height.is_finite(),
                "{} produced non-finite rect {:?}",
                tab.key,
                rect
            );
            assert!(
                rect.width.abs() < 10_000.0 && rect.height.abs() < 10_000.0,
                "{} produced unreasonable rect {:?}",
                tab.key,
                rect
            );
            assert!(
                rect.right() >= -4.0
                    && rect.x <= 1204.0
                    && rect.bottom() >= -4.0
                    && rect.y <= 804.0,
                "{} produced a fill rect outside the viewport {:?}",
                tab.key,
                rect
            );
            rect_count += 1;
        }

        assert!(rect_count > 0, "{} produced no fill rects", tab.key);
    }
}

#[test]
pub(super) fn all_showcase_tabs_render_finite_reasonable_rects_on_narrow_viewport() {
    for tab in AppState::main_tab_items() {
        let mut app = AppState::new();
        app.active_tab = tab.key.clone();
        let mut root = app.build_root_container(420.0, 960.0);
        root.transform_mut().set_position(0.0, 0.0);
        root.transform_mut()
            .update_world_transform(&Transform2D::identity());

        let mut ctx = UIRenderContext::new_headless(420, 960, Theme::light());
        root.render(&mut ctx);

        let mut rect_count = 0;
        for entry in ctx.shape_renderer.debug_fill_rects() {
            let rect = entry.rect;
            assert!(
                rect.x.is_finite()
                    && rect.y.is_finite()
                    && rect.width.is_finite()
                    && rect.height.is_finite(),
                "{} produced non-finite rect on narrow viewport {:?}",
                tab.key,
                rect
            );
            assert!(
                rect.width >= 0.0 && rect.height >= 0.0,
                "{} produced negative-size rect on narrow viewport {:?}",
                tab.key,
                rect
            );
            assert!(
                rect.width.abs() < 10_000.0 && rect.height.abs() < 10_000.0,
                "{} produced unreasonable rect on narrow viewport {:?}",
                tab.key,
                rect
            );
            assert!(
                rect.right() >= -4.0 && rect.x <= 424.0 && rect.bottom() >= -4.0 && rect.y <= 964.0,
                "{} produced a fill rect outside the narrow viewport {:?}",
                tab.key,
                rect
            );
            rect_count += 1;
        }

        assert!(
            rect_count > 0,
            "{} produced no fill rects on narrow viewport",
            tab.key
        );
    }
}
