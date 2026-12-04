//! 文本编辑动作的本地化，不使用产品菜单键冒充通用控件语义。
use super::Language;
use std::collections::HashMap;

pub(super) fn messages(language: Language) -> HashMap<&'static str, &'static str> {
    [
        ("input.undo", "撤销", "Undo"),
        ("input.redo", "重做", "Redo"),
        ("input.cut", "剪切", "Cut"),
        ("input.copy", "复制", "Copy"),
        ("input.paste", "粘贴", "Paste"),
        ("input.select_all", "全选", "Select all"),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
