//! 玻璃材质作者文案沿原本地化入口，不继续扩大基础语言表。
use super::Language;

pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        (
            "editor.pcg_scatter_bake",
            "按配方生成 PCG 散布实例",
            "Bake PCG Scatter Instances",
        ),
        (
            "editor.transmission_enabled",
            "启用光学透射",
            "Enable Optical Transmission",
        ),
        (
            "editor.transmission_factor",
            "光学透射强度",
            "Optical Transmission Factor",
        ),
        (
            "editor.transmission_factor_texture",
            "透射强度纹理（R）",
            "Transmission Factor Texture (R)",
        ),
        (
            "editor.volume_enabled",
            "启用材质体积",
            "Enable Material Volume",
        ),
        (
            "editor.volume_thickness",
            "体积厚度（模型单位）",
            "Volume Thickness (Mesh Units)",
        ),
        (
            "editor.volume_thickness_texture",
            "体积厚度纹理（G）",
            "Volume Thickness Texture (G)",
        ),
        (
            "editor.volume_attenuation_infinite",
            "无限衰减距离",
            "Infinite Attenuation Distance",
        ),
        (
            "editor.volume_attenuation_distance",
            "衰减距离（场景单位）",
            "Attenuation Distance (Scene Units)",
        ),
        (
            "editor.volume_attenuation_color",
            "衰减颜色（线性）",
            "Attenuation Color (Linear)",
        ),
        (
            "editor.material_graph_source",
            "作者节点图",
            "Author Node Graph",
        ),
        (
            "editor.material_graph_node",
            "选择图节点",
            "Select Graph Node",
        ),
        ("editor.material_graph_summary", "材质图", "Material Graph"),
        (
            "editor.material_graph_inherit",
            "内建/继承表面",
            "Built-in or Inherited Surface",
        ),
        (
            "editor.material_graph_disabled",
            "显式使用内建表面",
            "Explicit Built-in Surface",
        ),
        ("editor.material_graph_nodes", "节点数", "Nodes"),
        (
            "editor.material_graph_constant",
            "常量参数",
            "Constant Value",
        ),
        ("editor.anisotropy_enabled", "各向异性", "Anisotropy"),
        (
            "editor.anisotropy_strength",
            "各向异性强度",
            "Anisotropy Strength",
        ),
        (
            "editor.anisotropy_rotation",
            "各向异性旋转（弧度）",
            "Anisotropy Rotation (rad)",
        ),
        (
            "editor.anisotropy_texture",
            "方向/强度贴图（RG/B）",
            "Direction/Strength Texture (RG/B)",
        ),
        ("editor.sheen_enabled", "绒面高光", "Sheen"),
        ("editor.sheen_color", "绒面颜色", "Sheen Color"),
        ("editor.sheen_roughness", "绒面粗糙度", "Sheen Roughness"),
        (
            "editor.sheen_color_texture",
            "绒面颜色贴图（RGB）",
            "Sheen Color Texture (RGB)",
        ),
        (
            "editor.sheen_roughness_texture",
            "绒面粗糙度贴图（A）",
            "Sheen Roughness Texture (A)",
        ),
        ("editor.hlod_title", "静态层级代理", "Static HLOD"),
        (
            "editor.hlod_distance",
            "切换距离（世界单位）",
            "Switch Distance (World Units)",
        ),
        ("editor.hlod_proxy", "代理对象", "Proxy Object"),
        (
            "editor.hlod_fine",
            "原件（前16项）",
            "Fine Objects (First 16)",
        ),
        (
            "editor.hlod_children",
            "子组（前16项）",
            "Child Groups (First 16)",
        ),
        (
            "editor.hlod_count",
            "原件数 / 子组数",
            "Fine / Child Counts",
        ),
        ("editor.hlod_proof", "来源证明", "Source Proof"),
        (
            "editor.hlod_captured",
            "已捕获；源变化时保守使用原件",
            "Captured; Source Changes Retain Fine Objects",
        ),
        (
            "editor.hlod_refresh_required",
            "需要更新；当前使用原件",
            "Refresh Required; Fine Objects Used",
        ),
        (
            "editor.hlod_set_selection",
            "以层级选区首项为代理建立HLOD",
            "Create HLOD with First Hierarchy Selection as Proxy",
        ),
        (
            "editor.hlod_refresh",
            "更新HLOD来源证明",
            "Refresh HLOD Source Proof",
        ),
        ("editor.hlod_remove", "移除HLOD组", "Remove HLOD Group"),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
