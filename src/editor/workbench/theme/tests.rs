//! 编辑器常读文字在两种主题下都保持明确对比，强调色不依赖透明混合。
use super::*;

fn luminance(color: [f32; 4]) -> f32 {
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    linear(color[0]) * 0.2126 + linear(color[1]) * 0.7152 + linear(color[2]) * 0.0722
}

fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn editor_text_and_selected_icons_remain_readable_in_both_themes() {
    for theme in [editor_light_theme(), editor_dark_theme()] {
        let colors = theme.colors;
        for surface in [
            colors.bg_container,
            colors.bg_elevated,
            colors.component,
            colors.bg_popover,
        ] {
            assert!(contrast(colors.text_primary, surface) >= 7.0);
            assert!(contrast(colors.text_secondary, surface) >= 4.5);
        }
        assert!(contrast(colors.primary, colors.primary_bg) >= 4.5);
        assert!(contrast(colors.text_primary, colors.primary_bg) >= 7.0);
        assert!(contrast(colors.success, colors.bg_elevated) >= 4.5);
        assert!(contrast(colors.warning, colors.bg_elevated) >= 4.5);
        for solid in [colors.primary, colors.primary_hover, colors.primary_active] {
            assert!(contrast(colors.text_on_primary, solid) >= 4.5);
        }
        assert_eq!(colors.border_primary, colors.primary);
        assert_eq!(&colors.primary_outline[..3], &colors.primary[..3]);
        assert_eq!(colors.primary_disabled, colors.primary_outline);
        assert_eq!(colors.text_primary[3], 1.0);
        assert_eq!(colors.text_secondary[3], 1.0);
    }
}
