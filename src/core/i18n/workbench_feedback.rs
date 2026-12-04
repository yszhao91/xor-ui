//! 工作台操作反馈与属性标题文案；显示翻译不改变作者数据标识。
use super::Language;

pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("workbench.runtime.play", "运行", "Play"),
        ("workbench.runtime.stop", "停止", "Stop"),
        ("workbench.runtime.pause", "暂停", "Pause"),
        ("workbench.runtime.resume", "继续", "Resume"),
        ("workbench.runtime.step", "单步", "Step"),
        ("workbench.status.unsaved", "未保存", "Unsaved"),
        ("workbench.status.selected", "选中", "Selected"),
        (
            "workbench.menu.recent",
            "最近打开：{name}",
            "Recent: {name}",
        ),
        (
            "workbench.inspector.properties",
            "{count} 个属性",
            "{count} properties",
        ),
        (
            "workbench.inspector.overrides",
            "{count} 项已修改",
            "{count} modified",
        ),
        ("workbench.inspector.actor", "对象", "Actor"),
        ("workbench.inspector.folder", "文件夹", "Folder"),
        ("workbench.inspector.name", "名称", "Name"),
        ("workbench.inspector.entity_id", "对象编号", "Entity ID"),
        (
            "workbench.inspector.mesh_renderer",
            "网格渲染",
            "Mesh Renderer",
        ),
        ("workbench.inspector.mesh", "网格", "Mesh"),
        ("workbench.inspector.material", "材质", "Material"),
        ("workbench.inspector.visible", "可见", "Visible"),
        (
            "workbench.inspector.cast_shadows",
            "投射阴影",
            "Cast Shadows",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
