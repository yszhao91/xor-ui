//! 工作台细节与设置呈现的共同双语文案。
use super::Language;
use std::collections::HashMap;
pub(super) fn messages(language: Language) -> HashMap<&'static str, &'static str> {
    [
        ("vscode.outline", "大纲", "Outline"),
        ("vscode.timeline", "时间线", "Timeline"),
        ("vscode.new_file", "新建文件…", "New File…"),
        ("vscode.new_folder", "新建文件夹…", "New Folder…"),
        ("vscode.refresh", "刷新资源管理器", "Refresh Explorer"),
        (
            "vscode.collapse_all",
            "折叠资源管理器中的文件夹",
            "Collapse Folders in Explorer",
        ),
        (
            "vscode.no_view_content",
            "当前文件尚未提供此视图内容。",
            "The current file has no content for this view.",
        ),
        ("vscode.settings_search", "搜索设置", "Search settings"),
        ("vscode.settings_all", "全部设置", "All settings"),
        (
            "vscode.settings_modified",
            "仅显示已修改",
            "Show modified settings",
        ),
        ("vscode.settings_reset", "重置此设置", "Reset setting"),
        (
            "vscode.settings_empty",
            "没有匹配的设置",
            "No matching settings",
        ),
        (
            "vscode.settings_json",
            "打开设置 (JSON)",
            "Open Settings (JSON)",
        ),
        (
            "vscode.settings_reload",
            "重新加载配置文件并放弃未保存编辑",
            "Reload configuration and discard unsaved edits",
        ),
        ("vscode.settings_user", "用户", "User"),
        ("vscode.settings_workspace", "工作区", "Workspace"),
        ("vscode.ai_welcome", "使用助手构建", "Build with Agent"),
        (
            "vscode.ai_accuracy",
            "AI 回复可能不准确",
            "AI responses may be inaccurate",
        ),
        ("vscode.ai_add_context", "添加上下文", "Add Context"),
        ("vscode.ai_prompt_project_label", "了解当前项目", "Explore this project"),
        ("vscode.ai_prompt_project", "请查看当前项目的目录和文件，说明项目的组织与可编辑内容。", "Inspect the current project's directories and files and explain its organization and editable contents."),
        (
            "vscode.json_invalid",
            "设置JSON无效",
            "Invalid settings JSON",
        ),
        (
            "vscode.json_legacy_shape",
            "配置值文件不能包含旧模型的kind/sections/revision根字段",
            "Settings values cannot contain legacy kind/sections/revision fields",
        ),
        (
            "vscode.json_version",
            "不支持的设置配置版本",
            "Unsupported settings format version",
        ),
        (
            "vscode.json_scope_missing",
            "设置配置缺少作用域",
            "Settings configuration has no scope",
        ),
        (
            "vscode.json_scope",
            "用户设置与工作区设置的作用域不能混用",
            "User and workspace configuration scopes cannot be mixed",
        ),
        (
            "vscode.json_revision",
            "设置修订必须为非负整数",
            "Settings revision must be a non-negative integer",
        ),
        (
            "vscode.json_readonly",
            "只读设置不能修改",
            "Read-only setting cannot be modified",
        ),
        (
            "vscode.json_type",
            "设置类型或选项无效",
            "Invalid setting type or choice",
        ),
        (
            "vscode.json_comment",
            "设置JSONC的块注释未结束",
            "Unterminated block comment in settings JSONC",
        ),
        (
            "vscode.json_utf8",
            "设置配置不是有效UTF-8",
            "Settings configuration is not valid UTF-8",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
