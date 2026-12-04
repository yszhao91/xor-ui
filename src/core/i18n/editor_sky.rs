//! 天空与天体资产的作者字段。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        (
            "editor.moon_textures_enabled",
            "使用月球纹理",
            "Use Moon Textures",
        ),
        (
            "editor.moon_color_texture",
            "月面反照率（sRGB）",
            "Moon Albedo (sRGB)",
        ),
        (
            "editor.moon_phase_normal_texture",
            "月相法线（线性）",
            "Moon Phase Normal (Linear)",
        ),
        (
            "editor.cloud_formation_texture",
            "云形体纹理图册（线性）",
            "Cloud Formation Atlas (Linear)",
        ),
        (
            "editor.full_moon_illuminance_lux",
            "满月方向光照度（lux）",
            "Full Moon Illuminance (lux)",
        ),
        (
            "editor.new_moon_illuminance_ratio",
            "新月/满月照度比（0–1）",
            "New Moon / Full Moon Illuminance (0–1)",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| {
        (
            key,
            match language {
                Language::ZhCn => zh,
                Language::En => en,
            },
        )
    })
    .collect()
}
