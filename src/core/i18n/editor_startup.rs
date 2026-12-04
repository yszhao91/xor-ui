//! 启动真实阶段与失败文案；品牌名称独立于本地化键。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.startup.subtitle", "编辑器", "Editor"),
        (
            "editor.startup.session",
            "正在启动编辑器…",
            "Starting the editor…",
        ),
        (
            "editor.startup.documents",
            "正在恢复场景与工作会话…",
            "Restoring scene and work session…",
        ),
        (
            "editor.startup.settings",
            "正在读取配置与渲染策略…",
            "Reading settings and rendering policy…",
        ),
        (
            "editor.startup.services",
            "正在准备布局、AI 与编辑器服务…",
            "Preparing layout, AI and editor services…",
        ),
        (
            "editor.startup.window",
            "正在创建编辑器窗口…",
            "Creating the editor window…",
        ),
        (
            "editor.startup.graphics",
            "正在初始化图形设备与界面管线…",
            "Initializing graphics device and UI pipelines…",
        ),
        (
            "editor.startup.workspace",
            "正在装配工作台与面板…",
            "Assembling workspace and panels…",
        ),
        (
            "editor.startup.project",
            "正在载入项目与场景数据…",
            "Loading project and scene data…",
        ),
        (
            "editor.startup.resources",
            "正在准备字体、场景资源与首帧…",
            "Preparing fonts, scene assets and first frame…",
        ),
        (
            "editor.startup.scene_renderer",
            "正在准备场景渲染管线与 GPU 资源…",
            "Preparing scene pipelines and GPU resources…",
        ),
        ("editor.startup.ready", "编辑器已就绪", "Editor ready"),
        (
            "editor.startup.failed",
            "启动失败，请关闭此窗口并查看日志",
            "Startup failed; close this window and check the log",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::En { en } else { zh }))
    .collect()
}
