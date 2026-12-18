//! 工作台中性色阶与交互颜色的唯一配置。
//! 参考 VS Code 1220a0f4 的 Light/Dark Modern 角色；保留 Xor 业务成功/警告语义。
use xor_ui::Theme;

/// 创建编辑器浅色主题。
pub fn editor_light_theme() -> Theme {
    let mut theme = Theme::light();
    let colors = &mut theme.colors;
    colors.primary = rgb(0x004F9F);
    colors.primary_hover = rgb(0x0258A8);
    colors.primary_active = rgb(0x004C91);
    colors.primary_bg = rgb(0xD9E9FC);
    colors.primary_bg_hover = rgb(0xDCE6EF);
    colors.bg_base = rgb(0xFFFFFF);
    colors.bg_layout = rgb(0xCFD9E4);
    colors.bg_container = rgb(0xFFFFFF);
    colors.bg_elevated = rgb(0xFFFFFF);
    colors.component = rgb(0xEAF0F6);
    colors.component_hover = rgb(0xDCE4EF);
    colors.component_active = rgb(0xD9E9FC);
    colors.text_primary = rgb(0x1C293A);
    colors.text_secondary = rgb(0x45586F);
    colors.text_tertiary = rgb(0x767676);
    colors.text_quaternary = rgb(0x8B8B8B);
    colors.text_disabled = rgb(0x999999);
    colors.border = rgb(0xCECECE);
    colors.border_secondary = rgb(0xCFD9E4);
    colors.border_secondary_structured = rgb(0xCFD9E4);
    colors.border_disabled = rgb(0xCFD9E4);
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
    colors.primary = rgb(0x76BAFF);
    colors.primary_hover = rgb(0x97C1FF);
    colors.primary_active = rgb(0x64A6F5);
    colors.primary_bg = rgb(0x203B5F);
    colors.primary_bg_hover = rgb(0x263C60);
    colors.bg_base = rgb(0x111720);
    colors.bg_layout = rgb(0x0E1219);
    colors.bg_container = rgb(0x1C222C);
    colors.bg_elevated = rgb(0x242C39);
    colors.component = rgb(0x121720);
    colors.component_hover = rgb(0x313B4B);
    colors.component_active = rgb(0x254976);
    colors.text_primary = rgb(0xE0E7F2);
    colors.text_secondary = rgb(0xB0BDD0);
    colors.text_tertiary = rgb(0x94A3B7);
    colors.text_quaternary = rgb(0x767676);
    colors.text_disabled = rgb(0x6E6E6E);
    colors.border = rgb(0x445168);
    colors.border_secondary = rgb(0x313B4B);
    colors.border_secondary_structured = rgb(0x313B4B);
    colors.border_disabled = rgb(0x313B4B);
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
