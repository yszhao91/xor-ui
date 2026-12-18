//! 通用目录呈现；宿主提供目录事实，UI不访问文件系统、不解释领域内容。
use super::*;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
pub(in crate::editor::workbench) mod catalog;
pub(super) mod chrome;
mod chrome_events;
mod chrome_render;
#[cfg(test)]
mod chrome_tests;
#[cfg(test)]
mod clipboard_tests;
pub(super) mod context_menu;
pub(in crate::editor::workbench) mod edit_target;
mod events;
mod file_actions;
mod file_tooltip;
pub(super) mod grid;
mod grid_events;
mod grid_keyboard;
mod initial_layout;
pub(in crate::editor::workbench) mod inline_edit;
mod keyboard;
mod naming;
pub(super) mod rendering;
#[cfg(test)]
mod tests;
mod tree;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorProjectEntry {
    pub path: String,
    pub name: String,
    pub directory: bool,
    pub byte_len: u64,
}

/// 按同一项目相对路径查原资源目录，只取已有预览，不建立第二资源身份。
pub(super) fn selected_asset(state: &state::EditorWorkbenchState) -> Option<&EditorAsset> {
    let selected = state.project_browser.selected.as_deref()?;
    let absolute = format!(
        "{}/{}",
        state.asset_root_path.trim_end_matches(['/', '\\']),
        selected
    )
    .replace('\\', "/");
    state
        .assets
        .iter()
        .find(|asset| asset.source_path.replace('\\', "/") == absolute)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorProjectDirectoryPage {
    pub path: String,
    pub offset: usize,
    pub total: usize,
    pub next_offset: Option<usize>,
    pub entries: Vec<EditorProjectEntry>,
}
#[derive(Debug, Clone, Default)]
pub(super) struct ProjectBrowserState {
    pub chrome: chrome::ExplorerChrome,
    pub inline: Option<inline_edit::InlineFileEdit>,
    /// 成功移除命名输入后，仅在焦点未转移给其他控件时交回文件树。
    pub completed_inline_focus: Option<crate::core::ComponentId>,
    pub enabled: bool,
    /// 同一资源面板可浏览项目目录，或检索整个资产目录。
    pub catalog: bool,
    pub name: String,
    pub current: String,
    pub grid_row: usize,
    pub hovered: Option<String>,
    /// 只借原hover key；来源/锚点/发布页资格不保存第二路径。
    file_tooltip: Option<file_tooltip::FileTooltipSource>,
    pub action_hover: Option<String>,
    pub clipboard: Option<(String, bool)>,
    pub pages: BTreeMap<String, Arc<EditorProjectDirectoryPage>>,
    pub loading: HashSet<String>,
    pub error: Option<String>,
    pub selected: Option<String>,
    pub explorer: Tree,
    pub resources: Tree,
    pub focus: Option<String>,
    pub scene_active: bool,
    pub(in crate::editor::workbench) hierarchy_parked: bool,
    /// 原生适配器提供Down/Click；连续点按按面板和文件身份判定，避免跨页面误开。
    pub last_click: Option<(String, String, web_time::Instant)>,
}
impl ProjectBrowserState {
    fn rebuild(&mut self) {
        tree::rebuild(self);
    }
    fn request(&mut self, path: &str, offset: usize) -> EditorWorkbenchCommand {
        self.loading.insert(path.to_owned());
        EditorWorkbenchCommand::new("project/directory")
            .with_payload(serde_json::json!({"path":path,"offset":offset}).to_string())
    }
}
impl EditorWorkbench {
    /// 项目浏览默认进入Explorer；原场景和资源面板会话仍由原宿主持有。
    pub fn enable_project_browser(&mut self, name: &str) {
        let initialized = self.with_state(|state| {
            state.project_browser.name = name.to_owned();
            std::mem::replace(&mut state.project_browser.enabled, true)
        });
        // 启动占位工作台随后由真实工程接管。只更新名称，不能再次拆分用户的停靠树。
        if initialized {
            return;
        }
        self.register_tool_panel_deferred(
            EditorPanelDescriptor {
                id: "explorer".into(),
                label: t("editor.project.explorer"),
                category: "project".into(),
                allow_close: false,
                allow_detach: true,
            },
            "hierarchy",
            crate::DockDirection::Center,
        );
        self.register_tool_panel_deferred(
            EditorPanelDescriptor {
                id: "project".into(),
                label: t("editor.project.resources"),
                category: "project".into(),
                allow_close: true,
                allow_detach: true,
            },
            "explorer",
            crate::DockDirection::Center,
        );
        self.dock_layout.take_tab_by_key("project");
        self.show_panel_raw("explorer");
        self.arrange_project_sidebar();
        if self.profile.persistent_toolbar() && self.profile.layout.start_bottom_panel_open {
            self.show_asset_catalog(false);
        }
        self.dock_layout.take_tab_by_key("game");
        self.dock_layout
            .set_tab_label("scene", &t("editor.project.overview"));
        // 首开把属性检查放在右栏；已有布局仍由原持久化树恢复，助手保留原标签。
        let initial = if self.profile.persistent_toolbar() {
            "inspector"
        } else {
            "ai_assistant"
        };
        if self.profile.compact_shell && self.dock_layout.contains_tab_key(initial) {
            self.dock_layout.activate_tab_by_key(initial);
        }
        self.dock_layout.layout();
    }
    /// 文件切换仅发布上下文资格，不能增删/重排Sidebar或改写用户活动视图。
    pub fn synchronize_project_document_shell(&mut self, active_scene: bool) {
        if !self.read_state(|s| s.project_browser.enabled) {
            return;
        }
        self.with_state(|s| s.project_browser.scene_active = active_scene);
    }
    /// 发布目录页；追加页按路径去重，未知类型与空目录保留。
    pub fn publish_project_directory(&self, page: EditorProjectDirectoryPage) {
        self.with_state(|state| {
            let browser = &mut state.project_browser;
            browser.loading.remove(&page.path);
            browser.error = None;
            if page.offset > 0
                && let Some(previous) = browser.pages.get_mut(&page.path)
            {
                let previous = Arc::make_mut(previous);
                for entry in page.entries {
                    if !previous.entries.iter().any(|old| old.path == entry.path) {
                        previous.entries.push(entry);
                    }
                }
                previous.total = page.total;
                previous.next_offset = page.next_offset;
            } else {
                browser.pages.insert(page.path.clone(), Arc::new(page));
            }
            browser.rebuild();
        });
    }
    /// 同一原目录中已加载及仍在请求的路径；失效后不能遗失未加载目录的刷新意图。
    pub fn project_directory_paths(&self) -> Vec<String> {
        self.read_state(|s| {
            let browser = &s.project_browser;
            let mut paths: std::collections::BTreeSet<_> = browser.pages.keys().cloned().collect();
            paths.extend(browser.loading.iter().cloned());
            paths.into_iter().collect()
        })
    }
    /// 移动或回收目录后同步浏览位置，迟到目录页由宿主代次门禁拒绝。
    pub fn project_file_path_changed(&self, source: &str, destination: Option<&str>) {
        self.with_state(|s| {
            let b = &mut s.project_browser;
            let remap = |path: &str| {
                if path == source || path.starts_with(&format!("{source}/")) {
                    destination.map(|target| format!("{target}{}", &path[source.len()..]))
                } else {
                    Some(path.to_owned())
                }
            };
            // 只由真实文件成功回执协调剪贴板；失败保留，剪切移动后不重放旧路径。
            b.clipboard = b.clipboard.take().and_then(|(path, cut)| {
                let target = remap(&path)?;
                (!cut || target == path).then_some((target, cut))
            });
            b.selected = b.selected.as_deref().and_then(remap);
            b.current = remap(&b.current).unwrap_or_else(|| {
                source
                    .rsplit_once('/')
                    .map_or("", |(parent, _)| parent)
                    .into()
            });
            // 成功回执只迁移原重读意图；旧页内容不能改名冒充目标目录事实。
            let mut loading: HashSet<_> = std::mem::take(&mut b.loading)
                .into_iter()
                .filter_map(|path| remap(&path))
                .collect();
            b.pages.retain(|path, _| match remap(path) {
                Some(target) if target == path.as_str() => true,
                Some(target) => {
                    loading.insert(target);
                    false
                }
                None => false,
            });
            b.loading = loading;
            let expanded: Vec<_> = b
                .explorer
                .get_expanded_keys()
                .into_iter()
                .filter_map(|path| remap(&path))
                .collect();
            b.explorer.set_expanded_keys(expanded);
            b.last_click = None;
            b.hovered = None;
            b.grid_row = 0;
            b.rebuild();
            let current = b.current.clone();
            let command = b.request(&current, 0);
            s.host_commands.push(command);
        });
    }
    pub fn publish_project_directory_error(&self, path: &str, error: String) {
        self.with_state(|state| {
            state.project_browser.loading.remove(path);
            state.project_browser.error = Some(error);
        });
    }
    /// 资源管理属于Sidebar功能页，也可沿原Dock移至底部Panel。
    pub fn open_resource_browser(&mut self, path: &str) {
        self.with_state(|state| {
            state.project_browser.catalog = false;
            if state.project_browser.current != path {
                state.project_browser.selected = None;
                state.project_browser.last_click = None;
                state.project_browser.grid_row = 0;
                state.project_browser.error = None;
            }
            state.project_browser.current = path.to_owned();
            state.project_browser.rebuild();
            if !state.project_browser.pages.contains_key(path)
                && !state.project_browser.loading.contains(path)
            {
                let command = state.project_browser.request(path, 0);
                state.host_commands.push(command);
            }
        });
        self.show_panel_raw("project");
    }
}
