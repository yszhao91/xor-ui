//! AI生产工作台文案；提示只写入输入框，不伪造执行结果。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.ai_session", "会话", "Conversation"),
        ("editor.ai_history_label", "会话", "Chats"),
        ("editor.ai_new_short", "新建", "New"),
        ("editor.ai_retry_short", "重试", "Retry"),
        ("editor.ai_model_caption", "模型", "Model"),
        ("editor.ai_tool_count", "工具", "Tools"),
        ("editor.ai_phase_thinking", "模型正在思考", "Model thinking"),
        ("editor.ai_role_reasoning", "模型思考", "Model reasoning"),
        (
            "editor.ai_message_count",
            "{count} 条消息",
            "{count} messages",
        ),
        (
            "editor.ai_current_saved",
            "当前会话",
            "Current conversation",
        ),
        (
            "editor.ai_current_unsent",
            "当前为新会话 · 输入目标开始对话",
            "New conversation · Enter a goal to begin",
        ),
        (
            "editor.ai_history_working",
            "正在保存或加载会话…",
            "Saving or loading conversations…",
        ),
        (
            "editor.ai_retry_history",
            "重试会话保存/加载",
            "Retry conversation save/load",
        ),
        ("editor.ai_agent", "助手", "Agent"),
        (
            "editor.ai_empty_title",
            "从当前项目开始",
            "Start with your project",
        ),
        (
            "editor.ai_empty_hint",
            "描述目标，或引用场景对象与资源；所有修改均可审查。",
            "Describe your goal or reference objects and assets. Changes remain reviewable.",
        ),
        (
            "editor.ai_prompt_scene_label",
            "了解当前场景",
            "Understand the scene",
        ),
        (
            "editor.ai_prompt_scene",
            "请分析当前场景和选中对象，说明可以改进的地方。",
            "Analyze the current scene and selection, and suggest improvements.",
        ),
        (
            "editor.ai_prompt_assets_label",
            "检查资源",
            "Inspect assets",
        ),
        (
            "editor.ai_prompt_assets",
            "请检查当前项目资源及引用，列出缺失或需要处理的问题。",
            "Inspect project assets and references, and list missing or problematic items.",
        ),
        (
            "editor.ai_prompt_diagnostics_label",
            "排查问题",
            "Investigate issues",
        ),
        (
            "editor.ai_prompt_diagnostics",
            "请读取当前编辑器诊断，解释问题并给出修复计划。",
            "Read editor diagnostics, explain issues, and propose a repair plan.",
        ),
        ("editor.ai_details", "参数与结果", "Arguments and results"),
        ("editor.ai_arguments", "参数", "Arguments"),
        ("editor.ai_result", "结果", "Result"),
        ("editor.ai_selected_context", "已引用", "Referenced"),
        ("editor.ai_risk_read", "读取", "Read only"),
        (
            "editor.ai_risk_reversible",
            "可撤销修改",
            "Reversible change",
        ),
        ("editor.ai_risk_external", "外部写入", "External write"),
        (
            "editor.ai_risk_destructive",
            "破坏性操作",
            "Destructive action",
        ),
        (
            "editor.ai_risk_credentials",
            "需凭据",
            "Credentials required",
        ),
        (
            "editor.ai_history_incomplete",
            "历史未完成",
            "History: incomplete",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::En { en } else { zh }))
    .collect()
}
