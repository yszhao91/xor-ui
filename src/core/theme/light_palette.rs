//! light_palette：复用原类型和状态，保留原执行顺序。
use super::*;

impl ColorPalette {
    /// 创建浅色主题
    pub fn light() -> Self {
        Self {
            // 主色 - #1677ff (Ant Design 5.x)
            primary: hex_to_rgba("#1677ff"),
            primary_hover: hex_to_rgba("#4096ff"),
            primary_active: hex_to_rgba("#0958d9"),
            primary_disabled: hex_to_rgba("#1677ff40"),
            primary_outline: hex_to_rgba("#1677ff40"),
            primary_bg: hex_to_rgba("#e6f4ff"),
            primary_bg_hover: hex_to_rgba("#bae0ff"),
            primary_light: hex_to_rgba("#69c0ff"),
            primary_dark: hex_to_rgba("#0050b3"),

            // 成功色 - #52c41a
            success: hex_to_rgba("#52c41a"),
            success_hover: hex_to_rgba("#73d13d"),
            success_active: hex_to_rgba("#389e0d"),
            success_disabled: hex_to_rgba("#52c41a40"),
            success_bg: hex_to_rgba("#f6ffed"),
            success_bg_hover: hex_to_rgba("#d9f7be"),
            success_border: hex_to_rgba("#b7eb8f"),

            // 警告色 - #faad14
            warning: hex_to_rgba("#faad14"),
            warning_hover: hex_to_rgba("#ffc53d"),
            warning_active: hex_to_rgba("#d48806"),
            warning_disabled: hex_to_rgba("#faad1440"),
            warning_bg: hex_to_rgba("#fffbe6"),
            warning_bg_hover: hex_to_rgba("#ffe58f"),
            warning_border: hex_to_rgba("#ffe58f"),

            // 错误色 - #ff4d4f
            error: hex_to_rgba("#ff4d4f"),
            error_hover: hex_to_rgba("#ff7875"),
            error_active: hex_to_rgba("#cf1322"),
            error_disabled: hex_to_rgba("#ff4d4f40"),
            error_bg: hex_to_rgba("#fff2f0"),
            error_bg_hover: hex_to_rgba("#ffccc7"),
            error_border: hex_to_rgba("#ffccc7"),

            // 信息色 - #1677ff (Ant Design 5.x - same as primary)
            info: hex_to_rgba("#1677ff"),
            info_hover: hex_to_rgba("#4096ff"),
            info_active: hex_to_rgba("#0958d9"),
            info_disabled: hex_to_rgba("#1677ff40"),
            info_bg: hex_to_rgba("#e6f4ff"),
            info_bg_hover: hex_to_rgba("#bae0ff"),
            info_border: hex_to_rgba("#91caff"),

            // 中性色
            white: [1.0, 1.0, 1.0, 1.0],
            black: [0.0, 0.0, 0.0, 1.0],
            transparent: [0.0, 0.0, 0.0, 0.0],

            // 文本色
            // Text tokens are opaque display colors. Alpha-based web tokens
            // become substantially lighter when blended in a linear GPU
            // render target and make native text look washed out.
            text_primary: hex_to_rgba("#101828"),
            text_secondary: hex_to_rgba("#344054"),
            text_tertiary: hex_to_rgba("#667085"),
            text_quaternary: hex_to_rgba("#98a2b3"),
            text_disabled: hex_to_rgba("#98a2b3"),
            text_on_primary: [1.0, 1.0, 1.0, 1.0],
            text_on_success: [1.0, 1.0, 1.0, 1.0],
            text_on_warning: [0.0, 0.0, 0.0, 1.0],
            text_on_error: [1.0, 1.0, 1.0, 1.0],
            text_on_info: [1.0, 1.0, 1.0, 1.0],

            // 背景色
            bg_base: hex_to_rgba("#f3f6fa"),
            bg_container: [1.0, 1.0, 1.0, 1.0],
            bg_elevated: hex_to_rgba("#f8fafc"),
            bg_layout: hex_to_rgba("#f3f6fa"),
            bg_spotlight: hex_to_rgba("rgba(0, 0, 0, 0.85)"),
            bg_mask: hex_to_rgba("rgba(0, 0, 0, 0.45)"),
            bg_card: [1.0, 1.0, 1.0, 1.0],
            bg_popover: [1.0, 1.0, 1.0, 1.0],
            bg_dialog: [1.0, 1.0, 1.0, 1.0],

            // 边框色
            border: hex_to_rgba("#cbd5e1"),
            border_primary: hex_to_rgba("#1890ff"),
            border_secondary: hex_to_rgba("#e2e8f0"),
            border_secondary_structured: hex_to_rgba("#d8e0eb"),
            border_disabled: hex_to_rgba("#e2e8f0"),
            border_primary_width: 1.0,

            // 阴影
            shadow: hex_to_rgba("rgba(0, 0, 0, 0.08)"),
            shadow_2: hex_to_rgba("rgba(0, 0, 0, 0.12)"),
            shadow_3: hex_to_rgba("rgba(0, 0, 0, 0.16)"),

            // 组件色
            component: hex_to_rgba("#f1f5f9"),
            component_hover: hex_to_rgba("#eaf2ff"),
            component_active: hex_to_rgba("#dceaff"),

            // 预设颜色 - Pink
            pink: hex_to_rgba("#eb2f96"),
            pink_hover: hex_to_rgba("#f759ab"),
            pink_active: hex_to_rgba("#c41d7f"),
            pink_bg: hex_to_rgba("#fff0f6"),
            pink_border: hex_to_rgba("#ffadd2"),

            // 预设颜色 - Purple
            purple: hex_to_rgba("#722ed1"),
            purple_hover: hex_to_rgba("#9254de"),
            purple_active: hex_to_rgba("#531dab"),
            purple_bg: hex_to_rgba("#f9f0ff"),
            purple_border: hex_to_rgba("#d3adf7"),

            // 预设颜色 - Cyan
            cyan: hex_to_rgba("#13c2c2"),
            cyan_hover: hex_to_rgba("#36cfc9"),
            cyan_active: hex_to_rgba("#08979c"),
            cyan_bg: hex_to_rgba("#e6fffb"),
            cyan_border: hex_to_rgba("#87e8de"),

            // 预设颜色 - Green
            green: hex_to_rgba("#52c41a"),
            green_hover: hex_to_rgba("#73d13d"),
            green_active: hex_to_rgba("#389e0d"),
            green_bg: hex_to_rgba("#f6ffed"),
            green_border: hex_to_rgba("#b7eb8f"),

            // 预设颜色 - Magenta
            magenta: hex_to_rgba("#eb2f96"),
            magenta_hover: hex_to_rgba("#f759ab"),
            magenta_active: hex_to_rgba("#c41d7f"),
            magenta_bg: hex_to_rgba("#fff0f6"),
            magenta_border: hex_to_rgba("#ffadd2"),

            // 预设颜色 - Red
            red: hex_to_rgba("#f5222d"),
            red_hover: hex_to_rgba("#ff4d4f"),
            red_active: hex_to_rgba("#cf1322"),
            red_bg: hex_to_rgba("#fff1f0"),
            red_border: hex_to_rgba("#ffa39e"),

            // 预设颜色 - Volcano
            volcano: hex_to_rgba("#fa541c"),
            volcano_hover: hex_to_rgba("#ff7a45"),
            volcano_active: hex_to_rgba("#d4380d"),
            volcano_bg: hex_to_rgba("#fff2e8"),
            volcano_border: hex_to_rgba("#ffbb96"),

            // 预设颜色 - Orange
            orange: hex_to_rgba("#fa8c16"),
            orange_hover: hex_to_rgba("#ffa940"),
            orange_active: hex_to_rgba("#d46b08"),
            orange_bg: hex_to_rgba("#fff7e6"),
            orange_border: hex_to_rgba("#ffd591"),

            // 预设颜色 - Gold
            gold: hex_to_rgba("#faad14"),
            gold_hover: hex_to_rgba("#ffc53d"),
            gold_active: hex_to_rgba("#d48806"),
            gold_bg: hex_to_rgba("#fffbe6"),
            gold_border: hex_to_rgba("#ffe58f"),

            // 预设颜色 - Lime
            lime: hex_to_rgba("#a0d911"),
            lime_hover: hex_to_rgba("#bae637"),
            lime_active: hex_to_rgba("#7cb305"),
            lime_bg: hex_to_rgba("#fcffe6"),
            lime_border: hex_to_rgba("#eaff8f"),

            // 预设颜色 - Geekblue
            geekblue: hex_to_rgba("#2f54eb"),
            geekblue_hover: hex_to_rgba("#597ef7"),
            geekblue_active: hex_to_rgba("#1d39c4"),
            geekblue_bg: hex_to_rgba("#f0f5ff"),
            geekblue_border: hex_to_rgba("#adc6ff"),
        }
    }
}
