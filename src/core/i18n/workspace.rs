//! 工作区和助手呈现文案，与领域执行命令解耦。
use super::Language;
use std::collections::HashMap;
pub(super) fn messages(language: Language) -> HashMap<&'static str, &'static str> {
    [
        ("file_creation.new", "新建", "New"),
        ("editor.project.new_file", "新建文件…", "New File…"),
        ("editor.project.new_folder", "新建文件夹…", "New Folder…"),
        ("file_creation.text", "文本 (.txt)", "Text (.txt)"),
        ("file_creation.code", "代码", "Code"),
        ("file_creation.configuration", "配置", "Configuration"),
        (
            "file_creation.model",
            "建模 / 约束 / 装配 (.xm)",
            "Model / Constraint / Assembly (.xm)",
        ),
        ("editor.project.overview", "项目总览", "Project Overview"),
        (
            "editor.project.open_project_file",
            "打开项目文件…",
            "Open Project File…",
        ),
        ("editor.project.explorer", "文件", "Explorer"),
        (
            "editor.project.set_main_scene",
            "设为运行主场景",
            "Set as Startup Scene",
        ),
        ("editor.scm.title", "源代码管理", "Source Control"),
        ("editor.project.resources", "资源管理", "Resources"),
        (
            "editor.project.open_file",
            "打开文件以选择对应编辑器",
            "Open a file with its editor",
        ),
        (
            "editor.project.no_editor",
            "此文件尚无可用的内置编辑器",
            "No built-in editor is available for this file",
        ),
        (
            "editor.project.loading",
            "正在读取目录…",
            "Loading directory…",
        ),
        (
            "editor.project.empty",
            "此目录为空",
            "This directory is empty",
        ),
        ("editor.project.more", "加载更多…", "Load more…"),
        ("editor.project.refresh", "刷新", "Refresh"),
        ("editor.project.up", "上一级", "Parent folder"),
        ("editor.application.label", "应用", "Application"),
        (
            "editor.application.close_unsaved",
            "存在未保存修改。请选择保存并关闭、不保存关闭或取消。",
            "There are unsaved changes. Save and close, close without saving, or cancel.",
        ),
        (
            "editor.document.save_and_close",
            "保存并关闭",
            "Save and Close",
        ),
        (
            "editor.document.close_without_saving",
            "不保存关闭",
            "Close Without Saving",
        ),
        ("editor.workspace.loose", "独立场景", "Loose Scene"),
        (
            "editor.workspace.close_unsaved",
            "此工作区包含未保存关卡。请选择保存全部、放弃或取消。",
            "This workspace has unsaved scenes. Save all, discard, or cancel.",
        ),
        (
            "editor.document.close_unsaved",
            "此关卡包含未保存修改。请选择保存、放弃或取消。",
            "This scene has unsaved changes. Save, discard, or cancel.",
        ),
        ("workspace.tools", "工具", "Tools"),
        ("sidebar.hierarchy", "层级", "Objects"),
        ("sidebar.project", "资源", "Assets"),
        ("editor.project.new_md_name", "新建文档.md", "Untitled.md"),
        (
            "editor.project.invalid_name",
            "文件名无效，请检查保留字符与结尾",
            "Invalid file name",
        ),
        (
            "editor.project.name_exists",
            "同名条目已经存在",
            "A file or folder with this name already exists",
        ),
        (
            "editor.project.paste_stale",
            "粘贴目标已失效，请重新选择文件",
            "Paste target is no longer valid; select the file again",
        ),
        ("sidebar.ai", "AI", "AI"),
        ("sidebar.logs", "日志", "Logs"),
        ("sidebar.functions", "功能区", "Panels"),
        (
            "workspace.tool_search",
            "搜索工具名称或命令…",
            "Search tools or commands…",
        ),
        ("workspace.tools_all", "全部", "All"),
        ("workspace.tool_icons_only", "仅图标", "Icons only"),
        (
            "workspace.tool_icon_and_text",
            "图标和文字",
            "Icons and text",
        ),
        (
            "workspace.tools_context",
            "选择工具开始创作",
            "Choose a tool to create",
        ),
        ("workspace.tools_empty", "没有匹配工具", "No matching tools"),
        (
            "workspace.tools_hint",
            "分类浏览 · 搜索全部工具 · Enter 执行",
            "Browse categories · Search all tools · Enter to run",
        ),
        ("toolbar.group.common", "常用操作", "Common"),
        ("toolbar.more", "更多", "More"),
        (
            "toolbar.more_hint",
            "搜索菜单与当前上下文的命令",
            "Search menu and context commands",
        ),
        ("toolbar.group.document", "文档与创建", "Document & create"),
        ("toolbar.group.transform", "变换工具", "Transform"),
        ("toolbar.group.snap", "吸附", "Snapping"),
        ("toolbar.group.runtime", "运行控制", "Runtime"),
        ("workspace.layouts", "工作区布局", "Workspace layouts"),
        ("workspace.scene", "场景创作", "Scene"),
        ("workspace.ai", "AI 协作", "AI workspace"),
        (
            "workspace.scene_hint",
            "场景为主区，资源置底，属性置右",
            "Scene, assets and inspector",
        ),
        (
            "workspace.ai_hint",
            "助手置于侧栏，保留场景与资源工作区",
            "Assistant beside the scene",
        ),
        (
            "workspace.ai_welcome",
            "使用 Agent 构建",
            "Build with Agent",
        ),
        (
            "workspace.ai_welcome_hint",
            "AI 响应可能不准确",
            "AI responses may be inaccurate",
        ),
        (
            "workspace.ai_input",
            "描述你想构建的内容",
            "Describe what to build",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
