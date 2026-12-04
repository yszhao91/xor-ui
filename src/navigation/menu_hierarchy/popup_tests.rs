//! 同一弹层绘制入口验证真实字体分列与字形裁剪，不以字符数估宽。
use super::popup::*;
use crate::core::renderer::GlyphInfo;
use crate::core::{Point, Rect, Theme, UIRenderContext};

#[test]
fn compact_popup_density_preserves_icon_hit_commands_at_all_supported_dpi() {
    use crate::{Component, EventCtx, Menu, MenuItem, Transform2D, UiEvent};
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let mut menu = Menu::horizontal(vec![MenuItem::new("file", "文件").children(vec![
            MenuItem::new("save", "保存").icon(crate::SemanticIcon::Save).disabled(true),
            MenuItem::new("open", "打开").icon(crate::SemanticIcon::Open),
        ])])
        .open_key(Some("file"));
        menu.update_transform(&Transform2D::identity());
        let mut ctx = UIRenderContext::new_headless_with_scale_factor(
            (400.0 * scale) as u32,
            (240.0 * scale) as u32,
            scale,
            Theme::dark(),
        );
        Component::render(&mut menu, &mut ctx);
        let row = menu.command_rect("file/open").unwrap();
        assert_eq!(row.height, 24.0, "24逻辑像素，与物理DPI独立");
        Component::handle_event(
            &mut menu,
            &mut EventCtx::default(),
            &UiEvent::pointer_click(Point::new(row.x + 12.0, row.y + row.height / 2.0)),
        );
        assert_eq!(menu.take_clicked_key().as_deref(), Some("file/open"));
        assert_eq!(crate::ContextMenuConfig::default().item_height, row.height);
    }
}
#[test]
fn professional_popup_columns_use_real_fonts_and_keep_shortcuts_separate() {
    let ctx = UIRenderContext::new_headless(400, 120, Theme::light());
    assert!(measure_menu_text("WWWW", 13.0) > measure_menu_text("iiii", 13.0));
    let rect = Rect::new(20.0, 30.0, 230.0, 32.0);
    let (label, shortcut) = popup_columns(&ctx, rect, Some("Ctrl+Shift+S"));
    assert!(label.right() + 11.99 <= shortcut.x);
    assert!(shortcut.right() <= rect.right() - 24.0);
    assert!((shortcut.width - ctx.measure_text("Ctrl+Shift+S", 12.0)).abs() < 0.01);
}
#[test]
fn professional_popup_label_and_shortcut_glyphs_stay_in_their_own_columns() {
    for scale in [1.0, 1.5, 2.0] {
        let theme = Theme::dark();
        let mut ctx =
            UIRenderContext::new_headless_with_scale_factor(400, 120, scale, theme.clone());
        for character in ['A', 'B', '…'] {
            ctx.text_renderer.insert_test_glyph(
                character,
                GlyphInfo {
                    uv: [0.0, 0.0, 0.1, 0.1],
                    offset_x: 0.0,
                    offset_y: -10.0,
                    width: 10.0,
                    height: 20.0,
                    is_color: false,
                },
            );
        }
        let rect = Rect::new(20.0, 30.0, 180.0, 32.0);
        let (label, shortcut) = popup_columns(&ctx, rect, Some("BBBB"));
        paint_popup_row(
            &mut ctx,
            rect,
            PopupRow {
                label: "AAAAAAAAAAAAAAAAAAAAAAAAAAA",
                shortcut: Some("BBBB"),
                icon: None,
                disabled: false,
                danger: true,
                checked: true,
                separator: false,
                branch: true,
                hovered: true,
            },
            &theme,
        );
        assert!(!ctx.text_renderer.data.vertices.is_empty());
        for vertex in &ctx.text_renderer.data.vertices {
            let point = Point::new(vertex.position[0], vertex.position[1]);
            let column = if vertex.color == theme.colors.error {
                label
            } else {
                shortcut
            };
            assert!(column.contains(point), "正文和快捷键须遵守独立列边界");
        }
    }
}
