//! 密钥输入通用文案；与 AI 服务商解耦。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.secret_label", "API 密钥", "API key"),
        (
            "editor.ai_recommended_model",
            "推荐模型",
            "Recommended model",
        ),
        (
            "editor.ai_custom_model",
            "自定义模型名称",
            "Custom model name",
        ),
        (
            "editor.ai_advanced",
            "高级连接设置",
            "Advanced connection settings",
        ),
        (
            "editor.secret_placeholder",
            "输入密钥；留空保留已保存密钥",
            "Enter key; leave blank to keep saved key",
        ),
        (
            "editor.secret_saved_placeholder",
            "系统已保存密钥；留空保留",
            "Key saved in system; leave blank to keep",
        ),
        ("editor.secret_remove", "清除已存密钥", "Remove saved key"),
        (
            "editor.secret_remove_pending",
            "保存后清除当前服务商与地址的密钥",
            "Save to remove the key for this provider and endpoint",
        ),
        (
            "editor.secret_keep_hint",
            "仅保存在系统凭据中；留空不删除，输入后保存替换",
            "Stored in system credentials only; blank keeps it, save replaces it",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
