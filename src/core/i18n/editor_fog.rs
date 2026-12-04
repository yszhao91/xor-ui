//! 原环境Inspector的米制解析雾文案；明确线性HDR与非体积雾边界。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        (
            "editor.fog_enabled",
            "启用解析高度雾",
            "Enable analytic height fog",
        ),
        (
            "editor.fog_color_linear",
            "雾散射色（线性HDR）",
            "Fog scattering color (linear HDR)",
        ),
        (
            "editor.fog_attenuation_distance",
            "消光距离（米）",
            "Attenuation distance (m)",
        ),
        (
            "editor.fog_base_height",
            "雾基高（世界米）",
            "Fog base height (world m)",
        ),
        (
            "editor.fog_height_falloff",
            "上方高度衰减（1/米）",
            "Upper height falloff (1/m)",
        ),
        (
            "editor.fog_start_distance",
            "雾起始距离（米）",
            "Fog start distance (m)",
        ),
        (
            "editor.fog_max_distance",
            "最大积分距离（米）",
            "Maximum integration distance (m)",
        ),
        ("editor.fog_max_opacity", "最大不透明度", "Maximum opacity"),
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
