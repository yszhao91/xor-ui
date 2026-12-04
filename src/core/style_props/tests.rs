//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

#[test]
fn style_props_merge_keeps_base_when_override_is_empty() {
    let base = StyleProps::new()
        .size(120.0, 40.0)
        .background([0.1, 0.2, 0.3, 1.0])
        .border_color([0.4, 0.5, 0.6, 1.0])
        .border_width(1.0)
        .color([0.7, 0.8, 0.9, 1.0])
        .placeholder_color([0.2, 0.3, 0.4, 1.0])
        .affix_color([0.3, 0.4, 0.5, 1.0])
        .font_size(13.0);

    assert_eq!(base.merge(StyleProps::new()), base);
}

#[test]
fn style_props_merge_overrides_only_present_values() {
    let base = StyleProps::new()
        .size(120.0, 40.0)
        .background([0.1, 0.2, 0.3, 1.0])
        .border_color([0.4, 0.5, 0.6, 1.0])
        .border_width(1.0)
        .color([0.7, 0.8, 0.9, 1.0])
        .placeholder_color([0.2, 0.3, 0.4, 1.0])
        .padding_x(8.0)
        .padding_y(4.0)
        .font_size(13.0);
    let overrides = StyleProps::new()
        .height(44.0)
        .background([0.9, 0.1, 0.2, 1.0])
        .border_radius(6.0)
        .border_line_style(BorderLineStyle::Dashed)
        .affix_color([0.8, 0.7, 0.6, 1.0])
        .opacity(0.5)
        .overflow(Overflow::Hidden)
        .font_weight(FontWeight::Semibold)
        .letter_spacing(0.25)
        .text_align(TextAlign::Center)
        .font_size(15.0);

    let merged = base.merge(overrides);

    assert_eq!(merged.width, Some(120.0));
    assert_eq!(merged.height, Some(44.0));
    assert_eq!(merged.background, Some([0.9, 0.1, 0.2, 1.0]));
    assert_eq!(merged.border.color, Some([0.4, 0.5, 0.6, 1.0]));
    assert_eq!(merged.border.width, Some(1.0));
    assert_eq!(merged.border.radius, Some(6.0));
    assert_eq!(merged.border.line_style, Some(BorderLineStyle::Dashed));
    assert_eq!(merged.text.color, Some([0.7, 0.8, 0.9, 1.0]));
    assert_eq!(merged.text.placeholder_color, Some([0.2, 0.3, 0.4, 1.0]));
    assert_eq!(merged.text.affix_color, Some([0.8, 0.7, 0.6, 1.0]));
    assert_eq!(merged.text.font_size, Some(15.0));
    assert_eq!(merged.opacity, Some(0.5));
    assert_eq!(merged.overflow_x, Some(Overflow::Hidden));
    assert_eq!(merged.overflow_y, Some(Overflow::Hidden));
    assert_eq!(merged.text.font_weight, Some(FontWeight::Semibold));
    assert_eq!(merged.text.letter_spacing, Some(0.25));
    assert_eq!(merged.text.text_align, Some(TextAlign::Center));
    assert!(merged.clips_overflow());
}

#[test]
fn style_props_visibility_and_opacity_helpers_match_css_like_flags() {
    let hidden = StyleProps::new()
        .display(Display::None)
        .opacity(0.4)
        .background([0.2, 0.3, 0.4, 0.5]);

    assert!(!hidden.is_displayed());
    assert!(!hidden.is_visible());
    assert_eq!(
        hidden.apply_opacity([1.0, 1.0, 1.0, 0.5]),
        [1.0, 1.0, 1.0, 0.2]
    );

    let invisible = StyleProps::new().visibility(Visibility::Hidden);
    assert!(invisible.is_displayed());
    assert!(!invisible.is_visible());
}
