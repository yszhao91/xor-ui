//! 原i18n的XDM消息目录分段，稳定键不依赖显示语言。
pub(super) const MESSAGES: &[(&str, &str, Option<&str>)] = &[
    ("xdm.tool.text_3d", "三维文字", Some("3D Text")),
    (
        "xdm.tool.text_3d.pending",
        "尚未接入字体轮廓、孔环与直接源实体生成",
        None,
    ),
    ("xdm.tool.axes", "调整坐标轴", Some("Axes")),
    (
        "xdm.tool.axes.pending",
        "尚未接入原点及红绿轴定向的直接编辑上下文",
        None,
    ),
    ("xdm.tool.guides", "创建辅助线", Some("Guides")),
    (
        "xdm.tool.guides.pending",
        "尚未接入无限辅助线、距离输入和推断显示",
        None,
    ),
    (
        "xdm.tool.delete_guides",
        "删除辅助线",
        Some("Delete Guides"),
    ),
    (
        "xdm.tool.delete_guides.pending",
        "尚未接入直接源辅助线作者与批量删除事务",
        None,
    ),
    ("xdm.tool.paint_bucket", "材质油漆桶", Some("Paint Bucket")),
    (
        "xdm.tool.paint_bucket.pending",
        "尚未接入面和群组材质、前后面及共享实例继承",
        None,
    ),
    (
        "xdm.tool.sample_material",
        "吸取材质",
        Some("Sample Material"),
    ),
    (
        "xdm.tool.sample_material.pending",
        "尚未接入实际表面材质拾取与当前材质设置",
        None,
    ),
    (
        "xdm.tool.texture_position",
        "纹理定位",
        Some("Position Texture"),
    ),
    (
        "xdm.tool.texture_position.pending",
        "尚未接入面内纹理图钉、投射与可撤销UV变换",
        None,
    ),
    ("xdm.tool.orbit", "环绕视图", Some("Orbit")),
    (
        "xdm.tool.orbit.pending",
        "已有中键导航；尚未接入可持续激活的单独环绕工具",
        None,
    ),
    ("xdm.tool.pan", "平移视图", Some("Pan")),
    (
        "xdm.tool.pan.pending",
        "已有组合键导航；尚未接入可持续激活的单独平移工具",
        None,
    ),
    ("xdm.tool.zoom", "缩放视图", Some("Zoom")),
    (
        "xdm.tool.zoom.pending",
        "已有滚轮缩放；尚未接入独立缩放工具及视野数值输入",
        None,
    ),
    ("xdm.tool.zoom_window", "窗口缩放", Some("Zoom Window")),
    (
        "xdm.tool.zoom_window.pending",
        "尚未接入拖框范围与相机投影的精确适配",
        None,
    ),
    ("xdm.tool.walk", "漫游", Some("Walk")),
    (
        "xdm.tool.walk.pending",
        "尚未接入眼高、碰撞、步进与持续漫游工具",
        None,
    ),
    ("xdm.tool.look_around", "转头观察", Some("Look Around")),
    (
        "xdm.tool.look_around.pending",
        "尚未接入固定眼位的方位和俯仰交互",
        None,
    ),
    ("xdm.tool.perspective", "透视投影", Some("Perspective")),
    (
        "xdm.tool.perspective.pending",
        "尚未接入直接工作区透视切换及每文档相机持久化",
        None,
    ),
    (
        "xdm.tool.parallel_projection",
        "平行投影",
        Some("Parallel Projection"),
    ),
    (
        "xdm.tool.parallel_projection.pending",
        "尚未接入平行投影、缩放与像素拾取的一致合同",
        None,
    ),
    ("xdm.tool.section", "剖切平面", Some("Section Plane")),
    (
        "xdm.tool.section.pending",
        "尚未接入交互剖切平面及原场景渲染裁剪",
        None,
    ),
    (
        "xdm.tool.section_toggle",
        "切换剖切",
        Some("Toggle Section Cut"),
    ),
    (
        "xdm.tool.section_toggle.pending",
        "尚未接入活动剖切平面与可撤销启用状态",
        None,
    ),
    ("xdm.tool.section_fill", "剖面填充", Some("Section Fill")),
    (
        "xdm.tool.section_fill.pending",
        "尚未接入剖面闭圈、孔环和剖面材质",
        None,
    ),
    ("xdm.tool.xray", "透视隐藏面", Some("X-Ray")),
    (
        "xdm.tool.xray.pending",
        "尚未接入透明深度排序与可见子元素选择规则",
        None,
    ),
    (
        "xdm.tool.hidden_geometry",
        "隐藏几何",
        Some("Hidden Geometry"),
    ),
    (
        "xdm.tool.hidden_geometry.pending",
        "尚未接入软边和隐藏边的区别显示与拾取",
        None,
    ),
    ("xdm.tool.shadows", "阴影显示", Some("Shadows")),
    (
        "xdm.tool.shadows.pending",
        "尚未接入直接工作区阴影质量、时间与视图设置",
        None,
    ),
];
