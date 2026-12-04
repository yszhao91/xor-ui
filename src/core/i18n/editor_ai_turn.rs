//! 会话合并与真实用量的中文基线；内部修订号不作为主区说明。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.ai_turn_activity", "执行过程", "Activity"),
        ("editor.ai_turn_tools", "工具操作", "Tool operations"),
        ("editor.ai_copy_all", "复制全部", "Copy all"),
        ("editor.ai_turn_reasoning", "思考过程", "Thinking"),
        (
            "editor.ai_usage_requests",
            "{count} 次模型请求",
            "{count} model requests",
        ),
        (
            "editor.ai_usage_missing",
            "服务未返回用量",
            "Usage not reported by the service",
        ),
        (
            "editor.ai_usage_tokens",
            "输入 {input} · 输出 {output} token",
            "Input {input} · output {output} tokens",
        ),
        (
            "editor.ai_usage_partial",
            "已收到 {reported}/{requests} 轮用量",
            "Usage reported for {reported}/{requests} requests",
        ),
        (
            "editor.ai_usage_legacy",
            "历史记录仅保留最后一轮用量",
            "History only retained the last request usage",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::En { en } else { zh }))
    .collect()
}
