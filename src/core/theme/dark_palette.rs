//! dark_palette：复用原类型和状态，保留原执行顺序。
use super::*;

impl ColorPalette {
    /// 创建深色主题
    pub fn dark() -> Self {
        Self {
            // 主色 - #177ddc
            primary: hex_to_rgba("#177ddc"),
            primary_hover: hex_to_rgba("#4aa9ff"),
            primary_active: hex_to_rgba("#165996"),
            primary_disabled: hex_to_rgba("#177ddc40"),
            primary_outline: hex_to_rgba("#177ddc40"),
            primary_bg: hex_to_rgba("#111a2c"),
            primary_bg_hover: hex_to_rgba("#1f365a"),
            primary_light: hex_to_rgba("#3c9ae8"),
            primary_dark: hex_to_rgba("#1765ad"),

            // 成功色 - #49aa19
            success: hex_to_rgba("#49aa19"),
            success_hover: hex_to_rgba("#6bc740"),
            success_active: hex_to_rgba("#388b12"),
            success_disabled: hex_to_rgba("#49aa1940"),
            success_bg: hex_to_rgba("#1a2608"),
            success_bg_hover: hex_to_rgba("#253611"),
            success_border: hex_to_rgba("#274916"),

            // 警告色 - #d89614
            warning: hex_to_rgba("#d89614"),
            warning_hover: hex_to_rgba("#f0b732"),
            warning_active: hex_to_rgba("#ad6800"),
            warning_disabled: hex_to_rgba("#d8961440"),
            warning_bg: hex_to_rgba("#2b2100"),
            warning_bg_hover: hex_to_rgba("#3a2e00"),
            warning_border: hex_to_rgba("#594214"),

            // 错误色 - #dc4446
            error: hex_to_rgba("#dc4446"),
            error_hover: hex_to_rgba("#f06969"),
            error_active: hex_to_rgba("#a83232"),
            error_disabled: hex_to_rgba("#dc444640"),
            error_bg: hex_to_rgba("#2a1214"),
            error_bg_hover: hex_to_rgba("#3d1a1c"),
            error_border: hex_to_rgba("#58181c"),

            // 信息色 - #177ddc
            info: hex_to_rgba("#177ddc"),
            info_hover: hex_to_rgba("#4aa9ff"),
            info_active: hex_to_rgba("#165996"),
            info_disabled: hex_to_rgba("#177ddc40"),
            info_bg: hex_to_rgba("#111a2c"),
            info_bg_hover: hex_to_rgba("#1f365a"),
            info_border: hex_to_rgba("#153450"),

            // 中性色
            white: hex_to_rgba("#ffffff"),
            black: hex_to_rgba("#000000"),
            transparent: [0.0, 0.0, 0.0, 0.0],

            // 文本色
            text_primary: hex_to_rgba("#f8fafc"),
            text_secondary: hex_to_rgba("#cbd5e1"),
            text_tertiary: hex_to_rgba("#94a3b8"),
            text_quaternary: hex_to_rgba("#64748b"),
            text_disabled: hex_to_rgba("#64748b"),
            text_on_primary: hex_to_rgba("#ffffff"),
            text_on_success: hex_to_rgba("#ffffff"),
            text_on_warning: [0.0, 0.0, 0.0, 1.0],
            text_on_error: hex_to_rgba("#ffffff"),
            text_on_info: hex_to_rgba("#ffffff"),

            // 背景色
            bg_base: hex_to_rgba("#000000"),
            bg_container: hex_to_rgba("#141414"),
            bg_elevated: hex_to_rgba("#1f1f1f"),
            bg_layout: hex_to_rgba("#000000"),
            bg_spotlight: hex_to_rgba("rgba(0, 0, 0, 0.85)"),
            bg_mask: hex_to_rgba("rgba(0, 0, 0, 0.75)"),
            bg_card: hex_to_rgba("#1f1f1f"),
            bg_popover: hex_to_rgba("#1f1f1f"),
            bg_dialog: hex_to_rgba("#1f1f1f"),

            // 边框色
            border: hex_to_rgba("#303030"),
            border_primary: hex_to_rgba("#177ddc"),
            border_secondary: hex_to_rgba("#303030"),
            border_secondary_structured: hex_to_rgba("#303030"),
            border_disabled: hex_to_rgba("#303b4a"),
            border_primary_width: 1.0,

            // 阴影
            shadow: hex_to_rgba("rgba(0, 0, 0, 0.30)"),
            shadow_2: hex_to_rgba("rgba(0, 0, 0, 0.40)"),
            shadow_3: hex_to_rgba("rgba(0, 0, 0, 0.50)"),

            // 组件色
            component: hex_to_rgba("#1f1f1f"),
            component_hover: hex_to_rgba("#2a2a2a"),
            component_active: hex_to_rgba("#141414"),

            // 预设颜色 - Pink (暗色主题)
            pink: hex_to_rgba("#eb2f96"),
            pink_hover: hex_to_rgba("#f759ab"),
            pink_active: hex_to_rgba("#c41d7f"),
            pink_bg: hex_to_rgba("#291321"),
            pink_border: hex_to_rgba("#551c3b"),

            // 预设颜色 - Purple (暗色主题)
            purple: hex_to_rgba("#722ed1"),
            purple_hover: hex_to_rgba("#9254de"),
            purple_active: hex_to_rgba("#531dab"),
            purple_bg: hex_to_rgba("#1a0f2e"),
            purple_border: hex_to_rgba("#301c4d"),

            // 预设颜色 - Cyan (暗色主题)
            cyan: hex_to_rgba("#13c2c2"),
            cyan_hover: hex_to_rgba("#36cfc9"),
            cyan_active: hex_to_rgba("#08979c"),
            cyan_bg: hex_to_rgba("#0d2626"),
            cyan_border: hex_to_rgba("#144848"),

            // 预设颜色 - Green (暗色主题)
            green: hex_to_rgba("#52c41a"),
            green_hover: hex_to_rgba("#73d13d"),
            green_active: hex_to_rgba("#389e0d"),
            green_bg: hex_to_rgba("#162312"),
            green_border: hex_to_rgba("#274916"),

            // 预设颜色 - Magenta (暗色主题)
            magenta: hex_to_rgba("#eb2f96"),
            magenta_hover: hex_to_rgba("#f759ab"),
            magenta_active: hex_to_rgba("#c41d7f"),
            magenta_bg: hex_to_rgba("#291321"),
            magenta_border: hex_to_rgba("#551c3b"),

            // 预设颜色 - Red (暗色主题)
            red: hex_to_rgba("#f5222d"),
            red_hover: hex_to_rgba("#ff4d4f"),
            red_active: hex_to_rgba("#cf1322"),
            red_bg: hex_to_rgba("#2a1215"),
            red_border: hex_to_rgba("#58181c"),

            // 预设颜色 - Volcano (暗色主题)
            volcano: hex_to_rgba("#fa541c"),
            volcano_hover: hex_to_rgba("#ff7a45"),
            volcano_active: hex_to_rgba("#d4380d"),
            volcano_bg: hex_to_rgba("#2b1611"),
            volcano_border: hex_to_rgba("#592716"),

            // 预设颜色 - Orange (暗色主题)
            orange: hex_to_rgba("#fa8c16"),
            orange_hover: hex_to_rgba("#ffa940"),
            orange_active: hex_to_rgba("#d46b08"),
            orange_bg: hex_to_rgba("#2b1d11"),
            orange_border: hex_to_rgba("#593815"),

            // 预设颜色 - Gold (暗色主题)
            gold: hex_to_rgba("#faad14"),
            gold_hover: hex_to_rgba("#ffc53d"),
            gold_active: hex_to_rgba("#d48806"),
            gold_bg: hex_to_rgba("#2b2111"),
            gold_border: hex_to_rgba("#594214"),

            // 预设颜色 - Lime (暗色主题)
            lime: hex_to_rgba("#a0d911"),
            lime_hover: hex_to_rgba("#bae637"),
            lime_active: hex_to_rgba("#7cb305"),
            lime_bg: hex_to_rgba("#1f2611"),
            lime_border: hex_to_rgba("#3f4a15"),

            // 预设颜色 - Geekblue (暗色主题)
            geekblue: hex_to_rgba("#2f54eb"),
            geekblue_hover: hex_to_rgba("#597ef7"),
            geekblue_active: hex_to_rgba("#1d39c4"),
            geekblue_bg: hex_to_rgba("#131629"),
            geekblue_border: hex_to_rgba("#1c2755"),
        }
    }
}
