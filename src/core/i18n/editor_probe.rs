//! 原Inspector探针作者入口；体积为世界单位，Transform是唯一位置/旋转。
use super::Language;
pub(super) fn messages(language: Language) -> impl Iterator<Item = (&'static str, &'static str)> {
    let rows = [
        (
            "editor.probe_title",
            "反射探针（指定HDR）",
            "Reflection Probe (Assigned HDR)",
        ),
        (
            "editor.probe_description",
            "借用项目HDR；体积使用世界单位，位置与旋转沿实体Transform；首层不捕获场景。",
            "Uses project HDR. Volume is in world units; position and rotation use entity Transform. Scene capture is unavailable.",
        ),
        (
            "editor.probe_enabled",
            "启用反射探针",
            "Enable Reflection Probe",
        ),
        ("editor.probe_source", "指定HDR源", "Assigned HDR Source"),
        ("editor.probe_volume", "影响体积", "Influence Volume"),
        (
            "editor.probe_half_extents",
            "盒半尺寸（世界单位）",
            "Box Half Extents (World Units)",
        ),
        (
            "editor.probe_radius",
            "球半径（世界单位）",
            "Sphere Radius (World Units)",
        ),
        (
            "editor.probe_capture_offset",
            "HDR视点偏移（体积局部单位）",
            "HDR Viewpoint Offset (Volume Local Units)",
        ),
        (
            "editor.probe_blend_distance",
            "边界混合距离（世界单位）",
            "Boundary Blend Distance (World Units)",
        ),
        ("editor.probe_intensity", "反射强度", "Reflection Intensity"),
        (
            "editor.probe_receiver_mask",
            "接收层掩码",
            "Receiver Layer Mask",
        ),
    ];
    rows.into_iter().map(move |(key, zh, en)| {
        (
            key,
            match language {
                Language::ZhCn => zh,
                Language::En => en,
            },
        )
    })
}
