//! 高度侵蚀制作入口；业务使用稳定字段和布尔开关，不使用译文决定算法。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor_erosion.title", "侵蚀高度图…", "Erode Heightfield…"),
        (
            "editor_erosion.source_section",
            "实际高度来源与米制尺度（不覆盖原资源）",
            "Ready heightfield and metric scale (preserves source)",
        ),
        (
            "editor_erosion.source",
            "来源高度资源",
            "Source heightfield",
        ),
        (
            "editor_erosion.path",
            "新.heightfield路径（空白自动命名）",
            "New .heightfield path (blank: automatic)",
        ),
        (
            "editor_erosion.spacing_x",
            "相邻X采样距离（米）",
            "X sample spacing (m)",
        ),
        (
            "editor_erosion.spacing_z",
            "相邻Z采样距离（米）",
            "Z sample spacing (m)",
        ),
        (
            "editor_erosion.height_unit",
            "一个来源高度单位（米）",
            "Meters per source height unit",
        ),
        (
            "editor_erosion.thermal",
            "热崩塌（超过休止角才搬运）",
            "Thermal (transport above talus angle)",
        ),
        (
            "editor_erosion.hydraulic",
            "水力侵蚀（闭边界、最终沉积）",
            "Hydraulic (closed boundary, final deposition)",
        ),
        ("editor_erosion.enabled", "启用此阶段", "Enable stage"),
        (
            "editor_erosion.iterations",
            "迭代次数（1～256，受工作量限制）",
            "Iterations (1–256, work budget applies)",
        ),
        (
            "editor_erosion.talus",
            "休止角（度）",
            "Talus angle (degrees)",
        ),
        (
            "editor_erosion.relaxation",
            "搬运松弛比例（0～1）",
            "Transport relaxation (0–1)",
        ),
        (
            "editor_erosion.dt",
            "每步秒数（0.001～0.1）",
            "Timestep seconds (0.001–0.1)",
        ),
        ("editor_erosion.rain", "降雨（米/秒）", "Rainfall (m/s)"),
        (
            "editor_erosion.evaporation",
            "蒸发速率（每秒）",
            "Evaporation rate (/s)",
        ),
        (
            "editor_erosion.capacity",
            "输沙经验系数（秒/米）",
            "Sediment capacity coefficient (s/m)",
        ),
        (
            "editor_erosion.erode",
            "侵蚀速率（每秒）",
            "Erosion rate (/s)",
        ),
        (
            "editor_erosion.deposit",
            "沉积速率（每秒）",
            "Deposition rate (/s)",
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
