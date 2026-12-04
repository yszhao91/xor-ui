//! 共用工作台的空态和选择摘要，应用不各自维护相同文案。
use super::Language;

pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        (
            "workbench.selection.empty",
            "未选择对象",
            "No object selected",
        ),
        (
            "workbench.selection.hint",
            "在视口或层级面板中选择对象以查看属性",
            "Select an object in the viewport or hierarchy to inspect its properties",
        ),
        (
            "workbench.selection.multiple",
            "已选择 {count} 项",
            "{count} objects selected",
        ),
        (
            "workbench.selection.shared",
            "{count} 个共有组件",
            "{count} shared components",
        ),
        (
            "workbench.selection.components",
            "{count} 个组件",
            "{count} components",
        ),
        (
            "workbench.assets.count",
            "{visible} / {total} 项资源",
            "{visible} / {total} assets",
        ),
        (
            "workbench.assets.empty",
            "项目中暂无资源",
            "No project assets",
        ),
        (
            "workbench.assets.empty_hint",
            "打开项目或从资源菜单导入文件",
            "Open a project or import files from the Assets menu",
        ),
        (
            "workbench.assets.no_matches",
            "没有匹配资源",
            "No matching assets",
        ),
        (
            "workbench.assets.search_hint",
            "更改搜索条件或切换资源类型",
            "Change the search or asset type filter",
        ),
        (
            "workbench.assets.drag_hint",
            "拖放到场景以创建对象",
            "Drop in the scene to create an object",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
