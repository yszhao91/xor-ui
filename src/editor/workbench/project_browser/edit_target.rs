//! 一次原文件动作冻结的轻量目标；不把目录冒充文字作者，不另建剪贴板。
use super::*;
use crate::{ComponentId, EditCommand};

#[derive(Clone, Debug)]
pub(in crate::editor::workbench) struct FileActionTarget {
    pub selected: Option<String>,
    pub directory: String,
    pub clipboard: Option<(String, bool)>,
    pub scope: Option<String>,
}
impl FileActionTarget {
    pub(super) fn current(state: &state::EditorWorkbenchState) -> Self {
        let browser = &state.project_browser;
        let selected = browser.selected.clone();
        let directory = selected
            .as_deref()
            .and_then(|path| tree::entry(browser, path))
            .map(|entry| {
                if entry.directory {
                    entry.path.clone()
                } else {
                    entry
                        .path
                        .rsplit_once('/')
                        .map_or("", |(parent, _)| parent)
                        .into()
                }
            })
            .or_else(|| {
                selected.as_ref().filter(|_| browser.catalog).map(|p| {
                    p.rsplit_once('/')
                        .map_or("", |(parent, _)| parent)
                        .to_owned()
                })
            })
            .unwrap_or_else(|| browser.current.clone());
        Self {
            selected,
            directory,
            clipboard: browser.clipboard.clone(),
            scope: state.workspace_session_id.clone(),
        }
    }
}

/// 只借原发布页的Arc，不证明磁盘文件ID或未观测外部替换。
#[derive(Clone, Debug)]
pub(in crate::editor::workbench) struct FileEditTarget {
    pub action: FileActionTarget,
    surface: String,
    tab: ComponentId,
    selected_page: Option<Arc<EditorProjectDirectoryPage>>,
    directory_page: Option<Arc<EditorProjectDirectoryPage>>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::editor::workbench) struct FileEditCapabilities {
    selected: bool,
    clipboard: bool,
    restore: bool,
}
impl FileEditCapabilities {
    pub(in crate::editor::workbench) fn enabled(self, command: EditCommand) -> bool {
        match command {
            EditCommand::Copy | EditCommand::Cut | EditCommand::Delete => self.selected,
            EditCommand::Paste => self.clipboard,
            EditCommand::Undo => self.restore,
            // 多选与文件Redo没有原作者能力，不能借领域历史执行。
            _ => false,
        }
    }
}

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn capture_file_edit_target(&self) -> Option<FileEditTarget> {
        if !self.host_published || crate::core::Component::focus_registration(self).is_none() {
            return None;
        }
        let surface = self.read_state(|s| s.project_browser.focus.clone())?;
        let tab = self.file_surface_instance(&surface)?;
        Some(self.read_state(|state| {
            let action = FileActionTarget::current(state);
            let browser = &state.project_browser;
            let selected_page = action.selected.as_deref().and_then(|path| {
                let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
                browser
                    .pages
                    .get(parent)
                    .filter(|page| page.entries.iter().any(|e| e.path == path))
                    .cloned()
            });
            FileEditTarget {
                directory_page: browser.pages.get(&action.directory).cloned(),
                action,
                surface,
                tab,
                selected_page,
            }
        }))
    }
    fn file_surface_instance(&self, key: &str) -> Option<ComponentId> {
        if !matches!(key, "explorer" | "project")
            || !self
                .dock_layout
                .get_active_panel_rects()
                .iter()
                .any(|(visible, _)| visible == key)
        {
            return None;
        }
        let panel = self.dock_layout.panel_for_tab(key)?;
        self.dock_layout
            .panel(&panel)?
            .tabs
            .iter()
            .find(|tab| tab.key == key)
            .map(|tab| tab.instance_id())
    }
    pub(in crate::editor::workbench) fn file_edit_target_valid(
        &self,
        target: &FileEditTarget,
    ) -> bool {
        if !self.host_published || self.file_surface_instance(&target.surface) != Some(target.tab) {
            return false;
        }
        self.read_state(|state| {
            let browser = &state.project_browser;
            if !browser.enabled || state.workspace_session_id != target.action.scope {
                return false;
            }
            let same = |key: &str, expected: Option<&Arc<EditorProjectDirectoryPage>>| match (
                browser.pages.get(key),
                expected,
            ) {
                (Some(current), Some(expected)) => Arc::ptr_eq(current, expected),
                (None, None) => true,
                _ => false,
            };
            let selected_valid = target.action.selected.as_deref().is_none_or(|path| {
                target.selected_page.is_some()
                    && same(
                        path.rsplit_once('/').map_or("", |(parent, _)| parent),
                        target.selected_page.as_ref(),
                    )
            });
            selected_valid && same(&target.action.directory, target.directory_page.as_ref())
        })
    }
    pub(in crate::editor::workbench) fn file_edit_capabilities(
        &self,
        target: &FileEditTarget,
    ) -> FileEditCapabilities {
        if !self.file_edit_target_valid(target) {
            return FileEditCapabilities::default();
        }
        FileEditCapabilities {
            selected: target.action.selected.is_some() && target.selected_page.is_some(),
            clipboard: target.action.clipboard.is_some(),
            restore: self.read_state(file_actions::restore_available),
        }
    }
    pub(in crate::editor::workbench) fn apply_file_edit_target(
        &mut self,
        ctx: &mut crate::EventCtx,
        command: EditCommand,
        target: &FileEditTarget,
    ) {
        if !self.file_edit_capabilities(target).enabled(command) {
            return;
        }
        let key = match command {
            EditCommand::Copy => "project/copy",
            EditCommand::Cut => "project/cut",
            EditCommand::Paste => "project/paste",
            EditCommand::Delete => "project/delete",
            EditCommand::Undo => "project/restore",
            _ => return,
        };
        self.apply_project_file_target(ctx, key, target.action.clone());
    }
}
