//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use xor_ui::core::Theme;
use xor_ui::core::transform::Transform2D;

#[test]
fn style_showcase_sections_stack_vertically() {
    let showcase = StyleShowcase::new();
    let rects = showcase.container.get_child_rects();

    assert!(rects.len() >= 4);
    for pair in rects.windows(2) {
        assert!(pair[1].y > pair[0].y);
    }
}

#[test]
fn style_token_card_renders_through_styled_components() {
    struct MountedCard {
        transform: ComponentTransform,
        layout_props: LayoutProps,
        card: StyleTokenCard,
    }

    impl Component for MountedCard {
        xor_ui::impl_component_layout_props!();

        fn transform(&self) -> &ComponentTransform {
            &self.transform
        }

        fn transform_mut(&mut self) -> &mut ComponentTransform {
            &mut self.transform
        }

        fn local_bounds(&self) -> Rect {
            self.card.local_bounds()
        }

        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }

        fn render_content(&mut self, ctx: &mut UIRenderContext) {
            self.card.render_content(ctx);
        }
    }

    let mut mounted = MountedCard {
        transform: ComponentTransform::default(),
        layout_props: LayoutProps::default(),
        card: StyleTokenCard::new(
            "Surface",
            StyleProps::new()
                .size(120.0, 48.0)
                .padding(6.0)
                .background(STYLE_CARD_BG)
                .border_color(STYLE_ACCENT)
                .border_width(1.0)
                .border_line_style(BorderLineStyle::Dotted)
                .color(STYLE_TEXT)
                .font_size(12.0),
        ),
    };
    mounted.update_transform(&Transform2D::identity());

    let mut ctx = UIRenderContext::new_headless(180, 120, Theme::light());
    Component::render(&mut mounted, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| entry.color == STYLE_CARD_BG)
    );
}
