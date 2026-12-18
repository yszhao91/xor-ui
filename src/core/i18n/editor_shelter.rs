//! 局部天气空间与声音门户，尺寸及覆盖关系在双语作者入口中一致。
use super::Language;
pub(super) fn messages(language: Language) -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        ("shelter.title", "天气遮蔽区", "Weather shelter"),
        ("shelter.portal_title", "天气声门户", "Weather sound portal"),
        (
            "shelter.description",
            "在局部区域独立调整听感、降水遮挡与天空间接光",
            "Adjust weather audio, precipitation and indirect skylight independently",
        ),
        (
            "shelter.portal_description",
            "沿局部 +X 定义可透声开口",
            "Use local +X to orient an audible opening",
        ),
        ("shelter.shape", "体积形状", "Volume shape"),
        (
            "shelter.half_extents_m",
            "盒体半边长 X/Y/Z（米）",
            "Box half extents X/Y/Z (m)",
        ),
        ("shelter.radius_m", "半径（米）", "Radius (m)"),
        (
            "shelter.half_height_m",
            "胶囊半高（含球冠，米）",
            "Capsule half height including caps (m)",
        ),
        (
            "shelter.blend_radius_m",
            "内侧过渡宽度（米）",
            "Interior blend width (m)",
        ),
        (
            "shelter.exposure",
            "天气声透出比例",
            "Weather sound exposure",
        ),
        (
            "shelter.affects_listener",
            "影响天气声",
            "Affect weather audio",
        ),
        ("shelter.blocks_weather", "阻挡降水", "Block precipitation"),
        ("shelter.sky_visibility", "天空可见度", "Sky visibility"),
        ("shelter.range_m", "声音影响距离（米）", "Audible range (m)"),
        (
            "shelter.falloff_exponent",
            "距离衰减指数",
            "Distance falloff exponent",
        ),
        (
            "shelter.directional",
            "方向声透出比例",
            "Directional sound exposure",
        ),
        ("shelter.global", "全向声透出比例", "Global sound exposure"),
    ]
    .into_iter()
    .map(move |(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
}
