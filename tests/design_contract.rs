/// Xor UI design contract tests.
///
/// Ant Design remains a visual reference, but the executable contract is
/// owned by Xor UI and must use the same theme tokens as the components.
use xor_ui::{Button, ButtonConfig, Input, InputConfig, SemanticType, Size, Theme};

/// 颜色容差（允许的最大差异）
const COLOR_TOLERANCE: f32 = 0.02;

/// 尺寸容差（像素）
const SIZE_TOLERANCE: f32 = 1.0;

#[derive(Debug)]
struct ColorSpec {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

fn alert_colors(alert_type: SemanticType, theme: &Theme) -> ([f32; 4], [f32; 4], [f32; 4]) {
    match alert_type {
        SemanticType::Success => (
            theme.colors.success_bg,
            theme.colors.success_border,
            theme.colors.success,
        ),
        SemanticType::Info => (
            theme.colors.info_bg,
            theme.colors.info_border,
            theme.colors.info,
        ),
        SemanticType::Warning => (
            theme.colors.warning_bg,
            theme.colors.warning_border,
            theme.colors.warning,
        ),
        SemanticType::Error => (
            theme.colors.error_bg,
            theme.colors.error_border,
            theme.colors.error,
        ),
        _ => (
            theme.colors.info_bg,
            theme.colors.info_border,
            theme.colors.info,
        ),
    }
}

impl ColorSpec {
    fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap() as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap() as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap() as f32 / 255.0;
        let a = if hex.len() == 8 {
            u8::from_str_radix(&hex[6..8], 16).unwrap() as f32 / 255.0
        } else {
            1.0
        };
        Self { r, g, b, a }
    }

    fn matches(&self, other: &[f32; 4]) -> bool {
        (self.r - other[0]).abs() < COLOR_TOLERANCE
            && (self.g - other[1]).abs() < COLOR_TOLERANCE
            && (self.b - other[2]).abs() < COLOR_TOLERANCE
            && (self.a - other[3]).abs() < COLOR_TOLERANCE
    }
}

/// 测试按钮尺寸规范
#[test]
fn test_button_sizes() {
    let theme = Theme::light();

    let specs = vec![
        (Size::Large, 40.0, 16.0, 8.0),
        (Size::Middle, 32.0, 14.0, 6.0),
        (Size::Small, 24.0, 14.0, 4.0),
    ];

    for (size, expected_height, expected_font_size, expected_radius) in specs {
        let config = ButtonConfig::new("Test").size(size);
        let button = Button::new(config);

        let actual_height = button.get_actual_height();
        assert!(
            (actual_height - expected_height).abs() < SIZE_TOLERANCE,
            "Button {:?} height mismatch: expected {}, got {}",
            size,
            expected_height,
            actual_height
        );

        // 验证字体大小
        let font_size = size.get_button_font_size();
        assert!(
            (font_size - expected_font_size).abs() < SIZE_TOLERANCE,
            "Button {:?} font size mismatch: expected {}, got {}",
            size,
            expected_font_size,
            font_size
        );

        // 验证圆角 - 从主题获取
        let radius = match size {
            Size::Large => theme.border_radius.lg,
            Size::Middle => theme.border_radius.md,
            Size::Small => theme.border_radius.sm,
        };
        assert!(
            (radius - expected_radius).abs() < SIZE_TOLERANCE,
            "Button {:?} border radius mismatch: expected {}, got {}",
            size,
            expected_radius,
            radius
        );
    }
}

/// 测试按钮颜色规范
#[test]
fn test_button_primary_colors() {
    let theme = Theme::light();

    // Primary 按钮
    let button = Button::primary("Test");
    let bg_spec = ColorSpec::from_hex("#1677ff");

    // 获取默认状态的背景色
    let bg_color = button
        .config
        .button_type
        .get_bg_color(&theme, &button.state, false);

    assert!(
        bg_spec.matches(&bg_color),
        "Primary button background color mismatch: expected RGB({:.2}, {:.2}, {:.2}), got RGB({:.2}, {:.2}, {:.2})",
        bg_spec.r,
        bg_spec.g,
        bg_spec.b,
        bg_color[0],
        bg_color[1],
        bg_color[2]
    );
}

/// 测试输入框尺寸规范
#[test]
fn test_input_sizes() {
    let theme = Theme::light();

    let specs = vec![
        (Size::Large, 40.0, 16.0, 8.0),
        (Size::Middle, 32.0, 14.0, 6.0),
        (Size::Small, 24.0, 14.0, 4.0),
    ];

    for (size, expected_height, expected_font_size, expected_radius) in specs {
        let config = InputConfig::new().size(size);
        let input = Input::new(config);

        let actual_height = input.get_actual_height();
        assert!(
            (actual_height - expected_height).abs() < SIZE_TOLERANCE,
            "Input {:?} height mismatch: expected {}, got {}",
            size,
            expected_height,
            actual_height
        );

        let font_size = size.get_input_font_size();
        assert!(
            (font_size - expected_font_size).abs() < SIZE_TOLERANCE,
            "Input {:?} font size mismatch: expected {}, got {}",
            size,
            expected_font_size,
            font_size
        );

        let radius = match size {
            Size::Large => theme.border_radius.lg,
            Size::Middle => theme.border_radius.md,
            Size::Small => theme.border_radius.sm,
        };
        assert!(
            (radius - expected_radius).abs() < SIZE_TOLERANCE,
            "Input {:?} border radius mismatch: expected {}, got {}",
            size,
            expected_radius,
            radius
        );
    }
}

/// 测试输入框边框颜色
#[test]
fn test_light_theme_border_contrast_baseline() {
    let theme = Theme::light();

    let border_spec = ColorSpec::from_hex("#cbd5e1");

    assert!(
        border_spec.matches(&theme.colors.border),
        "Input default border color mismatch: expected RGB({:.2}, {:.2}, {:.2}), got RGB({:.2}, {:.2}, {:.2})",
        border_spec.r,
        border_spec.g,
        border_spec.b,
        theme.colors.border[0],
        theme.colors.border[1],
        theme.colors.border[2]
    );
}

/// 测试 Alert 颜色规范
#[test]
fn test_alert_colors() {
    let theme = Theme::light();

    let specs = vec![
        (SemanticType::Success, "#f6ffed", "#b7eb8f", "#52c41a"),
        (SemanticType::Info, "#e6f4ff", "#91caff", "#1677ff"),
        (SemanticType::Warning, "#fffbe6", "#ffe58f", "#faad14"),
        (SemanticType::Error, "#fff2f0", "#ffccc7", "#ff4d4f"),
    ];

    for (alert_type, bg_hex, border_hex, text_hex) in specs {
        let bg_spec = ColorSpec::from_hex(bg_hex);
        let border_spec = ColorSpec::from_hex(border_hex);
        let text_spec = ColorSpec::from_hex(text_hex);

        let (bg_color, border_color, text_color) = alert_colors(alert_type, &theme);

        assert!(
            bg_spec.matches(&bg_color),
            "Alert {:?} background color mismatch: expected {}, got RGB({:.2}, {:.2}, {:.2})",
            alert_type,
            bg_hex,
            bg_color[0],
            bg_color[1],
            bg_color[2]
        );

        assert!(
            border_spec.matches(&border_color),
            "Alert {:?} border color mismatch: expected {}, got RGB({:.2}, {:.2}, {:.2})",
            alert_type,
            border_hex,
            border_color[0],
            border_color[1],
            border_color[2]
        );

        assert!(
            text_spec.matches(&text_color),
            "Alert {:?} text color mismatch: expected {}, got RGB({:.2}, {:.2}, {:.2})",
            alert_type,
            text_hex,
            text_color[0],
            text_color[1],
            text_color[2]
        );
    }
}

/// 测试主题颜色规范
#[test]
fn test_theme_colors() {
    let theme = Theme::light();

    let specs = vec![
        ("primary", "#1677ff", &theme.colors.primary),
        ("success", "#52c41a", &theme.colors.success),
        ("warning", "#faad14", &theme.colors.warning),
        ("error", "#ff4d4f", &theme.colors.error),
        ("info", "#1677ff", &theme.colors.info),
    ];

    for (name, hex, actual) in specs {
        let spec = ColorSpec::from_hex(hex);
        assert!(
            spec.matches(actual),
            "Theme {} color mismatch: expected {}, got RGB({:.2}, {:.2}, {:.2})",
            name,
            hex,
            actual[0],
            actual[1],
            actual[2]
        );
    }
}
