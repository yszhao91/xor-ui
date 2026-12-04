//! 编辑器菜单和右键显示文案；命令、配方标识及资源数据保持原值。
use super::Language;

pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor_menu.authoring", "创作", "Create"),
        ("editor_menu.hlod", "细节层级", "HLOD"),
        ("editor_menu.create_object", "创建对象", "Create Object"),
        ("editor_menu.create_child", "创建子对象", "Create Child"),
        ("editor_menu.object_folder", "对象文件夹", "Object Folder"),
        ("editor_menu.asset_folder", "资源文件夹", "Asset Folder"),
        ("editor_menu.add_component", "添加组件", "Add Component"),
        ("editor_menu.reset_transform", "重置变换", "Reset Transform"),
        ("editor_menu.enabled", "启用", "Enabled"),
        ("editor_menu.hidden", "隐藏", "Hidden"),
        ("editor_menu.locked", "锁定", "Locked"),
        ("editor_menu.float_panel", "浮动面板", "Float Panel"),
        ("editor_menu.close_panel", "关闭面板", "Close Panel"),
        ("editor_menu.reset_layout", "恢复默认布局", "Reset Layout"),
        ("editor_menu.ask_ai", "向 AI 提问", "Ask AI"),
        ("editor_menu.explain_ai", "解释选区", "Explain Selection"),
        ("editor_menu.improve_ai", "改进选区", "Improve Selection"),
        (
            "editor_menu.terrain_material",
            "三层地形材质",
            "Terrain Material",
        ),
        ("editor_menu.heightfield", "随机高度图", "Noise Heightfield"),
        (
            "editor_menu.mip_recipes",
            "纹理过滤配方",
            "Texture Filter Recipe",
        ),
        (
            "editor_menu.tangent_policy",
            "模型切线策略",
            "Model Tangent Policy",
        ),
        ("editor_menu.mip_legacy", "兼容配方", "Legacy Recipe"),
        ("editor_menu.mip_color", "颜色：线性过滤", "Color: Linear"),
        (
            "editor_menu.mip_alpha",
            "颜色：Alpha 加权",
            "Color: Alpha Weighted",
        ),
        ("editor_menu.mip_data", "数据：线性过滤", "Data: Linear"),
        ("editor_menu.mip_normal_plus", "法线：Y 正向", "Normal: Y+"),
        ("editor_menu.mip_normal_minus", "法线：Y 反向", "Normal: Y-"),
        (
            "editor_menu.tangent_strict",
            "严格保留输入",
            "Preserve Input",
        ),
        (
            "editor_menu.tangent_uv",
            "补全 UV 退化切线",
            "Complete UV Degenerates",
        ),
        (
            "editor_menu.tangent_generated",
            "补全生成退化切线",
            "Complete Generated Degenerates",
        ),
        ("editor_menu.pcg", "程序生成", "Procedural"),
        ("editor_menu.import", "导入…", "Import…"),
        ("editor_menu.create_material", "创建材质", "Create Material"),
        ("editor_menu.create_prefab", "创建预制体", "Create Prefab"),
        (
            "editor_menu.new_3d_project",
            "新建 3D 项目…",
            "New 3D Project…",
        ),
        (
            "editor_menu.new_empty_project",
            "新建空项目…",
            "New Empty Project…",
        ),
        ("editor_menu.open_project", "打开项目…", "Open Project…"),
        ("editor_menu.save_project", "保存项目", "Save Project"),
        (
            "editor_menu.save_project_as",
            "项目另存为…",
            "Save Project As…",
        ),
        ("editor_menu.close_project", "关闭项目", "Close Project"),
        ("editor_menu.new_3d_level", "新建 3D 关卡…", "New 3D Level…"),
        (
            "editor_menu.new_empty_level",
            "新建空关卡…",
            "New Empty Level…",
        ),
        ("editor_menu.open_level", "打开关卡…", "Open Level…"),
        ("editor_menu.save_level", "保存关卡", "Save Level"),
        ("editor_menu.save_level_as", "关卡另存为…", "Save Level As…"),
        ("editor_menu.build", "构建项目", "Build Project"),
        ("editor_menu.package", "打包项目", "Package Project"),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
