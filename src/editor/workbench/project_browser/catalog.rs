//! 工程文件与可检索资产的交汇处。只转交原路径及命令，文件打开和写入由宿主确认。
use super::super::state::EditorWorkbenchState;
use super::*;

pub(in crate::editor::workbench) fn relative_path(
    s: &EditorWorkbenchState,
    asset: &EditorAsset,
) -> Option<String> {
    let root = s.asset_root_path.replace('\\', "/");
    let absolute = asset.source_path.replace('\\', "/");
    let path = absolute
        .strip_prefix(root.trim_end_matches('/'))?
        .strip_prefix('/')?;
    (!path.split('/').any(|c| matches!(c, "" | "." | ".."))).then(|| path.to_owned())
}

pub(in crate::editor::workbench) fn press(s: &mut EditorWorkbenchState, asset: &EditorAsset) {
    let Some(path) = relative_path(s, asset) else {
        return;
    };
    let b = &mut s.project_browser;
    let now = web_time::Instant::now();
    if b.last_click.take().is_some_and(|(panel, previous, time)| {
        panel == "catalog"
            && previous == asset.id
            && now.saturating_duration_since(time).as_millis() <= 500
    }) {
        s.host_commands.push(events::open_command(b, &path, false));
    } else {
        b.last_click = Some(("catalog".into(), asset.id.clone(), now));
    }
}
impl EditorWorkbench {
    /// 首次优先贴在控制台所在的底部组；手动移位后尊重原停靠位置。
    pub(in crate::editor::workbench) fn show_asset_catalog(&mut self, toggle: bool) {
        if self.sidebar_detached_keys.contains("project") {
            return;
        }
        let existing = self.dock_layout.panel_for_tab("project");
        if toggle
            && self.read_state(|s| s.project_browser.catalog)
            && self.project_content_rect().is_some()
            && let Some(id) = existing.as_ref()
        {
            if self.view_region("project") == workspace::view_regions::ViewRegion::PrimarySidebar
                && self.dock_layout.panel_for_tab("explorer") == existing
            {
                self.show_panel_raw("explorer");
            } else {
                self.dock_layout.set_panel_visible(id, false);
            }
            self.dock_layout.layout();
            return;
        }
        if existing.is_none() {
            let tab = Self::dock_panel_tab("project", &t("editor.project.resources"), "");
            if !self.attach_in_region(tab, workspace::view_regions::ViewRegion::Panel) {
                return;
            }
        }
        self.with_state(|s| {
            s.project_browser.catalog = true;
            s.project_browser.focus = None;
            s.project_browser.last_click = None;
        });
        self.show_panel_raw("project");
        self.dock_layout.layout();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EditorAssetKind;
    #[test]
    fn catalog_double_click_opens_exact_path_only_inside_project() {
        let w = EditorWorkbench::new(1280., 800.);
        w.with_state(|s| {
            s.asset_root_path = "P:/Demo".into();
            let mut a = EditorAsset::new("id", "same.glb", EditorAssetKind::Model, "Assets");
            for outside in ["P:/DemoOther/same.glb", "P:/Demo/../same.glb"] {
                a.source_path = outside.into();
                assert_eq!(relative_path(s, &a), None);
            }
            a.source_path = "P:/Demo/Assets/1/same.glb".into();
            press(s, &a);
            assert!(s.host_commands.is_empty());
            press(s, &a);
            let cmd = s.host_commands.last().unwrap();
            assert_eq!(cmd.key, "project/open_entry");
            assert_eq!(
                cmd.payload.as_deref(),
                Some(r#"{"path":"Assets/1/same.glb"}"#)
            );
        });
    }
}
