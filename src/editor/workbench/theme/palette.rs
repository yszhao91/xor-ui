//! 工作台中性色阶与交互颜色的唯一配置。
//! 参考 VS Code 1220a0f4 的 Light/Dark Modern 角色；保留 Xor 业务成功/警告语义。
use xor_ui::Theme;

/// 创建编辑器浅色主题。
pub fn editor_light_theme() -> Theme {
    let mut theme = Theme::light();
    let colors = &mut theme.colors;
    colors.primary = rgb(0x005FB8);
    colors.primary_hover = rgb(0x0258A8);
    colors.primary_active = rgb(0x004C91);
    colors.primary_bg = rgb(0xE5EBF1);
    colors.primary_bg_hover = rgb(0xDCE6EF);
    colors.bg_base = rgb(0xFFFFFF);
    colors.bg_layout = rgb(0xE5E5E5);
    colors.bg_container = rgb(0xFFFFFF);
    colors.bg_elevated = rgb(0xFFFFFF);
    colors.component = rgb(0xF8F8F8);
    colors.component_hover = rgb(0xE8E8E8);
    colors.component_active = rgb(0xE5EBF1);
    colors.text_primary = rgb(0x3B3B3B);
    colors.text_secondary = rgb(0x616161);
    colors.text_tertiary = rgb(0x767676);
    colors.text_quaternary = rgb(0x8B8B8B);
    colors.text_disabled = rgb(0x999999);
    colors.border = rgb(0xCECECE);
    colors.border_secondary = rgb(0xE5E5E5);
    colors.border_secondary_structured = rgb(0xE5E5E5);
    colors.border_disabled = rgb(0xE5E5E5);
    colors.primary_outline = [
        colors.primary[0],
        colors.primary[1],
        colors.primary[2],
        0.30,
    ];
    colors.border_primary = colors.primary;
    colors.primary_disabled = colors.primary_outline;
    colors.text_on_primary = rgb(0xFFFFFF);
    colors.success = rgb(0x197449);
    colors.warning = rgb(0x9B6200);
    colors.error = rgb(0xB64040);
    colors.bg_card = colors.bg_elevated;
    colors.bg_popover = colors.bg_elevated;
    colors.bg_dialog = colors.bg_elevated;
    theme
}

/// 创建编辑器深色主题。
pub fn editor_dark_theme() -> Theme {
    let mut theme = Theme::dark();
    let colors = &mut theme.colors;
    // 当前 primary 同时用于按钮和选中前景；以对比证据选择亮蓝，避免深色背景上不可读。
    colors.primary = rgb(0x73ABFF);
    colors.primary_hover = rgb(0x97C1FF);
    colors.primary_active = rgb(0x5390ED);
    colors.primary_bg = rgb(0x202F48);
    colors.primary_bg_hover = rgb(0x263C60);
    colors.bg_base = rgb(0x1F1F1F);
    colors.bg_layout = rgb(0x2B2B2B);
    colors.bg_container = rgb(0x1F1F1F);
    colors.bg_elevated = rgb(0x1F1F1F);
    colors.component = rgb(0x181818);
    colors.component_hover = rgb(0x2B2B2B);
    colors.component_active = rgb(0x264778);
    colors.text_primary = rgb(0xCCCCCC);
    colors.text_secondary = rgb(0x9D9D9D);
    colors.text_tertiary = rgb(0x868686);
    colors.text_quaternary = rgb(0x767676);
    colors.text_disabled = rgb(0x6E6E6E);
    colors.border = rgb(0x3C3C3C);
    colors.border_secondary = rgb(0x2B2B2B);
    colors.border_secondary_structured = rgb(0x2B2B2B);
    colors.border_disabled = rgb(0x2B2B2B);
    colors.primary_outline = [
        colors.primary[0],
        colors.primary[1],
        colors.primary[2],
        0.30,
    ];
    colors.border_primary = colors.primary;
    colors.primary_disabled = colors.primary_outline;
    // 三个实心按钮状态均与深色字保持至少 4.5:1 对比。
    colors.text_on_primary = colors.bg_base;
    colors.success = rgb(0x72C694);
    colors.warning = rgb(0xF0BD69);
    colors.error = rgb(0xF28B82);
    colors.bg_card = colors.bg_elevated;
    colors.bg_popover = colors.bg_elevated;
    colors.bg_dialog = colors.bg_elevated;
    theme
}

fn rgb(value: u32) -> [f32; 4] {
    [
        ((value >> 16) & 255) as f32 / 255.0,
        ((value >> 8) & 255) as f32 / 255.0,
        (value & 255) as f32 / 255.0,
        1.0,
    ]
}
