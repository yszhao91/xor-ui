//! 普通资源/未知二进制的只读文件视图；只保存路径与长度，预览借原资源快照。
use super::*;
pub(super) const PREFIX: &str = "resource:";
impl EditorWorkbench {
    pub(super) fn reconcile_resource_documents(&self) {
        let mut keys = self
            .all_panels()
            .into_iter()
            .map(|t| t.key)
            .collect::<std::collections::HashSet<_>>();
        keys.extend(self.sidebar_detached_keys.iter().cloned());
        self.with_state(|s| {
            s.resource_documents
                .retain(|path, _| keys.contains(&format!("{PREFIX}{path}")))
        });
    }
    /// 复用文件事务的规范路径发布；只读视图无未保存内容，回收后直接关闭。
    pub fn resource_document_path_changed(&mut self, source: &str, destination: Option<&str>) {
        let paths = self.read_state(|s| {
            s.resource_documents
                .keys()
                .filter(|p| *p == source || p.starts_with(&format!("{source}/")))
                .cloned()
                .collect::<Vec<_>>()
        });
        for path in paths {
            let length = self.with_state(|s| s.resource_documents.remove(&path));
            let key = format!("{PREFIX}{path}");
            let active = self.visible_tab_keys().contains(&key);
            self.dock_layout.take_tab_by_key(&key);
            if let (Some(target), Some(length)) = (destination, length) {
                let target = format!("{target}{}", &path[source.len()..]);
                let previous = self.visible_tab_keys();
                self.open_resource_document(&target, length);
                if !active {
                    for key in previous {
                        self.activate_panel_tab(&key);
                    }
                }
            }
        }
    }
    /// 没有领域编辑器的文件也占中央一个Tab；不把二进制当文本写回。
    pub fn open_resource_document(&mut self, path: &str, byte_len: u64) {
        self.with_state(|s| {
            s.resource_documents.insert(path.into(), byte_len);
        });
        let key = format!("{PREFIX}{path}");
        let tab = DockPanelTab::new(&key, path.rsplit('/').next().unwrap_or(path)).with_icon(
            crate::file_icon_key(
                path,
                false,
                false,
                crate::current_theme().colors.text_primary[0] < 0.5,
            ),
        );
        self.attach_in_region(tab, workspace::view_regions::ViewRegion::Editor);
        self.dock_layout.activate_tab_by_key(&key);
        self.dock_layout.layout();
    }
    /// 有界只读摘要，与文本和领域作者共用宿主查询；关闭即不再列出。
    pub fn resource_document_metadata(
        &self,
        offset: usize,
        limit: usize,
    ) -> Vec<EditorSceneDocument> {
        let tabs = self.all_panels();
        self.read_state(|s| {
            s.resource_documents
                .keys()
                .filter(|path| tabs.iter().any(|tab| tab.key == format!("{PREFIX}{path}")))
                .skip(offset)
                .take(limit.min(256))
                .map(|path| {
                    EditorSceneDocument::new(
                        format!("{PREFIX}{path}"),
                        path.rsplit('/').next().unwrap_or(path),
                        path,
                        false,
                    )
                })
                .collect()
        })
    }
}
pub(super) fn render(
    path: &str,
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &EditorWorkbenchState,
) {
    let colors = theme::editor_colors(&ctx.theme);
    let Some(byte_len) = state.resource_documents.get(path) else {
        return;
    };
    let asset = project_browser::grid::asset_for_path(state, path)
        .filter(|asset| asset.thumbnail.is_some());
    let preview = Rect::new(
        rect.x + 24.,
        rect.y + 24.,
        (rect.width - 48.).clamp(1., 640.),
        if asset.is_some() {
            (rect.height - 140.).clamp(1., 480.)
        } else {
            96.
        },
    );
    ctx.push_clip(rect);
    if let Some(asset) = asset {
        let mut view = crate::AssetItemView::new(asset.clone().into_ui_item())
            .compact(false)
            .show_metadata(false)
            .size(preview.width, preview.height)
            .position(preview.x, preview.y);
        view.update_transform(&Transform2D::identity());
        view.render(ctx);
    } else {
        ctx.draw_icon_key(
            &crate::file_icon_key(path, false, false, ctx.theme.colors.text_primary[0] < 0.5),
            Point::new(preview.x + 16., preview.y + 16.),
            64.,
            colors.text,
        );
    }
    panels::drawing::draw_label(
        ctx,
        path,
        preview.x,
        preview.bottom() + 24.,
        14.,
        colors.text,
    );
    panels::drawing::draw_label(
        ctx,
        &format!("{byte_len} B · {}", t("editor.resource.readonly")),
        preview.x,
        preview.bottom() + 50.,
        12.,
        colors.subtle_text,
    );
    panels::drawing::draw_label(
        ctx,
        &t("editor.resource.provider_hint"),
        preview.x,
        preview.bottom() + 76.,
        12.,
        colors.subtle_text,
    );
    ctx.pop_clip();
}
