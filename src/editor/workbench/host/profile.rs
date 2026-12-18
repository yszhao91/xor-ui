//! 宿主工作台外观与命令配置契约。
//!
//! Profile 只携带通用 UI 数据和策略函数，xor-ui 不解释宿主领域语义。

mod defaults;

use xor_ui::core::{KeyCode, SemanticIcon};
use xor_ui::general::ContextMenuItem;
use xor_ui::navigation::MenuItem;

use crate::editor::workbench::model::{
    SceneEditModeId, SceneToolMode, SceneViewMode, ToolbarButtonSpec,
};

pub type EditorMenuFactory = fn() -> Vec<MenuItem>;
pub type EditorToolbarGroupResolver = fn(&str) -> &'static str;
pub type EditorToolbarIconResolver = fn(&str, SemanticIcon) -> SemanticIcon;
pub type EditorContextMenuFactory = fn(EditorContextArea) -> Vec<ContextMenuItem>;
pub type EditorSceneToolHintResolver = fn(SceneToolMode) -> &'static str;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditorContextArea {
    Hierarchy,
    Scene,
    Project,
    Inspector,
    Panel,
}

mod shortcut;
pub use shortcut::EditorCommandShortcut;

#[derive(Debug, Clone, Copy)]
pub struct EditorWorkbenchBootstrapProfile {
    pub scene_name: &'static str,
    pub document_id: &'static str,
    pub initial_edit_mode: &'static str,
    pub initial_view_mode: SceneViewMode,
}

impl Default for EditorWorkbenchBootstrapProfile {
    fn default() -> Self {
        Self {
            scene_name: "Workspace",
            document_id: "workspace",
            initial_edit_mode: "object",
            initial_view_mode: SceneViewMode::ThreeD,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EditorWorkbenchLayoutProfile {
    pub narrow_scene_ratio: f32,
    pub narrow_main_ratio: f32,
    pub show_project_panel: bool,
    pub show_ai_panel: bool,
    /// 原右侧 Dock 标签组包含工具库；不引入第二个停靠系统。
    pub show_tool_shelf: bool,
    /// 功能区归入左侧同一个原 Dock 标签组，竖向导航仍使用这些标签身份。
    pub sidebar_function_tabs: bool,
    /// 是否在初始布局中展开底部工具区；关闭后仍可通过窗口菜单恢复面板。
    pub start_bottom_panel_open: bool,
    pub inspector_fraction: f32,
    pub inspector_min_width: f32,
    pub inspector_max_width: f32,
    pub hierarchy_fraction: f32,
    pub hierarchy_min_width: f32,
    pub hierarchy_max_width: f32,
    pub hierarchy_min_ratio: f32,
    pub hierarchy_max_ratio: f32,
    pub scene_ratio: f32,
}

impl Default for EditorWorkbenchLayoutProfile {
    fn default() -> Self {
        Self {
            narrow_scene_ratio: 0.74,
            narrow_main_ratio: 0.56,
            show_project_panel: true,
            show_ai_panel: true,
            show_tool_shelf: false,
            sidebar_function_tabs: false,
            start_bottom_panel_open: true,
            inspector_fraction: 0.23,
            inspector_min_width: 288.0,
            inspector_max_width: 336.0,
            hierarchy_fraction: 0.16,
            hierarchy_min_width: 176.0,
            hierarchy_max_width: 232.0,
            hierarchy_min_ratio: 0.14,
            hierarchy_max_ratio: 0.28,
            scene_ratio: 0.70,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EditorScenePresentationProfile {
    /// 产品明确声明视口角色；通用工作台不能默认采用 CAD。
    pub canvas_profile: crate::CanvasRenderProfile,
    pub two_d_label: &'static str,
    pub three_d_label: &'static str,
    pub status_hint: &'static str,
    /// 将通用场景工具映射为宿主领域的下一步操作提示。
    pub tool_hint_resolver: Option<EditorSceneToolHintResolver>,
    /// 是否在三维视口绘制屏幕空间地平线；精密建模视口通常应关闭。
    pub show_three_d_horizon: bool,
    pub show_reference_overlay: bool,
}

impl Default for EditorScenePresentationProfile {
    fn default() -> Self {
        Self {
            canvas_profile: crate::CanvasRenderProfile::Custom,
            two_d_label: "2D",
            three_d_label: "3D",
            status_hint: "",
            tool_hint_resolver: None,
            show_three_d_horizon: true,
            show_reference_overlay: true,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EditorStatusPresentationProfile {
    pub idle_mode_label: &'static str,
    pub scene_metric_label: &'static str,
    pub tool_metric_label: &'static str,
}

impl Default for EditorStatusPresentationProfile {
    fn default() -> Self {
        Self {
            idle_mode_label: "编辑中",
            scene_metric_label: "场景",
            tool_metric_label: "工具",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EditorWorkbenchInteractionProfile {
    pub runtime_controls: bool,
    pub auto_activate_sketch_mode: bool,
    /// 创建对象的宿主命令；空字符串表示未配置，工作台不开放模板选择器。
    /// 菜单与右键仅识别该命令及其 `_child` 入口；确认仍提交本命令和选中父对象。
    pub create_object_command: &'static str,
    pub shortcuts: &'static [EditorCommandShortcut],
    pub context_menu_factory: Option<EditorContextMenuFactory>,
    /// 将宿主菜单命令映射为工作台工具状态；xor-ui 不解释命令命名空间。
    pub menu_tool_resolver: Option<fn(&str) -> Option<crate::editor::workbench::SceneToolMode>>,
    /// 结束当前编辑模式的宿主菜单命令；未配置时工作台不推断退出语义。
    pub finish_edit_mode_command: Option<&'static str>,
}

const NO_SHORTCUTS: [EditorCommandShortcut; 0] = [];
const DEFAULT_SHORTCUTS: [EditorCommandShortcut; 6] = [
    EditorCommandShortcut::command(KeyCode::S, false, "file/save_project"),
    EditorCommandShortcut::command(KeyCode::O, false, "file/open_project"),
    EditorCommandShortcut::command(KeyCode::N, true, "file/new_project_3d"),
    EditorCommandShortcut::command(KeyCode::Z, false, "edit/undo"),
    EditorCommandShortcut::command(KeyCode::Y, false, "edit/redo"),
    EditorCommandShortcut::command(KeyCode::D, false, "edit/duplicate"),
];

impl Default for EditorWorkbenchInteractionProfile {
    fn default() -> Self {
        Self {
            runtime_controls: false,
            auto_activate_sketch_mode: false,
            create_object_command: "",
            shortcuts: &NO_SHORTCUTS,
            context_menu_factory: None,
            menu_tool_resolver: None,
            finish_edit_mode_command: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EditorWorkbenchDockLabels {
    pub hierarchy: &'static str,
    pub scene: &'static str,
    pub project: &'static str,
    pub console: &'static str,
    pub output_log: &'static str,
    pub ai: &'static str,
    pub inspector: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct EditorWorkbenchProfile {
    pub id: &'static str,
    pub brand_title: &'static str,
    pub brand_subtitle: &'static str,
    pub brand_width: f32,
    pub bootstrap: EditorWorkbenchBootstrapProfile,
    pub menu_factory: Option<EditorMenuFactory>,
    /// 文件菜单和目录右键共用的真实新建入口；领域Writer仍由宿主拥有。
    pub project_creation_menu_factory: Option<EditorMenuFactory>,
    /// 顶部只显示这些全局菜单；完整分类仍用于 Ribbon、工具库和命令检索。
    pub menu_bar_keys: &'static [&'static str],
    pub toolbar_compact: &'static [ToolbarButtonSpec],
    pub toolbar_wide: &'static [ToolbarButtonSpec],
    pub toolbar_compact_breakpoint: f32,
    pub grouped_toolbar: bool,
    /// 高频侧边工具只引用原工具目录 key；空集合表示产品不装配侧栏。
    pub sidebar_toolbar_keys: &'static [&'static str],
    /// 最左侧功能导航的原面板 key；其他插件面板从现有 Dock 描述追加。
    pub sidebar_panel_keys: &'static [&'static str],
    /// 活动栏底部设置按钮复用的原菜单命令；None 表示不装配。
    pub sidebar_settings_command: Option<&'static str>,
    /// 顶部整合窗口控制；宿主必须关闭系统装饰并接收 WindowChromeAction。
    pub custom_window_chrome: bool,
    /// VS Code 分区密度：图标活动栏，取消跨侧栏的全局工具带。
    pub compact_shell: bool,
    /// 宿主已绑定真实 PTY 服务时启用终端入口。
    pub terminal_enabled: bool,
    /// 工具库与 Ribbon 按这些原菜单分类投影，顺序由产品任务组织决定。
    pub tool_shelf_menu_keys: &'static [&'static str],
    /// 进入编辑模式时产品选择关联任务类别；未知插件模式保留用户当前分类。
    pub ribbon_mode_category: Option<fn(&SceneEditModeId) -> Option<&'static str>>,
    pub show_edit_mode_stack: bool,
    pub toolbar_group: Option<EditorToolbarGroupResolver>,
    pub toolbar_icon: Option<EditorToolbarIconResolver>,
    pub toolbar_tooltips_are_literal: bool,
    pub toolbar_overflow_label: &'static str,
    pub toolbar_overflow_tooltip: &'static str,
    /// 即使当前工具都能容纳，也保留命令选择器入口。
    pub toolbar_overflow_always_visible: bool,
    /// 没有宿主命令时的播放键；产品可设为 None，只使用声明的运行快捷键。
    pub runtime_toggle_fallback_key: Option<KeyCode>,
    /// 退出当前编辑模式的宿主文案。
    pub edit_mode_pop_label: &'static str,
    /// 退出当前编辑模式的宿主提示。
    pub edit_mode_pop_tooltip: &'static str,
    pub dock_labels: EditorWorkbenchDockLabels,
    pub layout: EditorWorkbenchLayoutProfile,
    pub scene: EditorScenePresentationProfile,
    pub status: EditorStatusPresentationProfile,
    pub interaction: EditorWorkbenchInteractionProfile,
}

impl Default for EditorWorkbenchProfile {
    fn default() -> Self {
        Self {
            id: "xor-ui.workbench",
            brand_title: "XOR UI",
            brand_subtitle: "WORKBENCH",
            brand_width: 82.0,
            bootstrap: EditorWorkbenchBootstrapProfile::default(),
            menu_factory: Some(defaults::menu_items),
            project_creation_menu_factory: None,
            menu_bar_keys: &[],
            toolbar_compact: &defaults::TOOLBAR,
            toolbar_wide: &defaults::TOOLBAR,
            toolbar_compact_breakpoint: 520.0,
            grouped_toolbar: false,
            sidebar_toolbar_keys: &[],
            sidebar_panel_keys: &[],
            sidebar_settings_command: None,
            custom_window_chrome: false,
            compact_shell: false,
            terminal_enabled: false,
            tool_shelf_menu_keys: &[],
            ribbon_mode_category: None,
            show_edit_mode_stack: false,
            toolbar_group: None,
            toolbar_icon: None,
            toolbar_tooltips_are_literal: false,
            toolbar_overflow_label: "More",
            toolbar_overflow_tooltip: "Show more commands",
            toolbar_overflow_always_visible: false,
            runtime_toggle_fallback_key: Some(KeyCode::Space),
            edit_mode_pop_label: "Back",
            edit_mode_pop_tooltip: "Leave current edit mode",
            dock_labels: EditorWorkbenchDockLabels::default(),
            layout: EditorWorkbenchLayoutProfile::default(),
            scene: EditorScenePresentationProfile::default(),
            status: EditorStatusPresentationProfile::default(),
            interaction: EditorWorkbenchInteractionProfile {
                shortcuts: &DEFAULT_SHORTCUTS,
                ..EditorWorkbenchInteractionProfile::default()
            },
        }
    }
}

impl EditorWorkbenchProfile {
    /// 紧凑壳声明标准运行栏时，不依赖活动文档的工具组。领域文档仍用原工具带。
    pub(crate) fn persistent_toolbar(&self) -> bool {
        self.compact_shell
            && self.interaction.runtime_controls
            && !self.grouped_toolbar
            && self
                .toolbar_compact
                .iter()
                .any(|button| button.key == "play")
    }
}
