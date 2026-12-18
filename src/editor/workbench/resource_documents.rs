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
    /// 热重载同步源文件长度。只更新已打开的只读标签，不重新激活或覆盖作者状态。
    pub fn refresh_resource_lengths<'a>(&self, entries: impl IntoIterator<Item = (&'a str, u64)>) {
        self.with_state(|state| {
            if state.resource_documents.is_empty() {
                return;
            }
            for (path, bytes) in entries {
                if let Some(len) = state.resource_documents.get_mut(path) {
                    *len = bytes;
                }
            }
        });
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
fn viewable(asset: &EditorAsset) -> bool {
    asset.kind == EditorAssetKind::Model
        && !matches!(
            asset.status,
            EditorAssetStatus::Failed(_) | EditorAssetStatus::Unsupported
        )
}

impl EditorWorkbench {
    /// 模型文档只依赖有效目录项，不随目录缩略图的生成和逐出销毁。
    pub fn active_model_view(&self) -> Option<(String, Rect)> {
        if self.game_exclusive {
            return None;
        }
        let active = self.dock_layout.get_active_panel_rects();
        self.read_state(|s| {
            active.iter().find_map(|(key, rect)| {
                let path = key.strip_prefix(PREFIX)?;
                let asset = project_browser::grid::asset_for_path(s, path)?;
                viewable(asset)
                    .then(|| (asset.id.clone(), model_rect(Self::dock_content_rect(*rect))))
            })
        })
    }
}

fn model_rect(rect: Rect) -> Rect {
    Rect::new(
        rect.x + 8.,
        rect.y + 42.,
        (rect.width - 16.).max(1.),
        (rect.height - 100.).max(1.),
    )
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
    let asset = project_browser::grid::asset_for_path(state, path);
    let preview = model_rect(rect);
    ctx.push_clip(rect);
    panels::drawing::draw_label(
        ctx,
        path.rsplit('/').next().unwrap_or(path),
        preview.x,
        rect.y + 23.,
        15.,
        colors.text,
    );
    panels::drawing::draw_panel_block(ctx, preview, 4., colors.active_surface);
    if asset.is_some_and(viewable) {
        if preview.width > 500. {
            panels::drawing::draw_label(
                ctx,
                "左键旋转   中键平移   滚轮缩放   F 复位",
                preview.right() - 268.,
                rect.y + 23.,
                12.,
                colors.subtle_text,
            );
        }
        ctx.mark_external_layer();
    } else if let Some(EditorAssetStatus::Failed(reason)) = asset.map(|a| &a.status) {
        // 导入失败时直接展示来源诊断，避免用户对着占位图猜测故障。
        ctx.push_clip(preview);
        let width = ((preview.width - 36.) / 14.).max(1.) as usize;
        let text = format!("导入失败 · {reason}");
        for (i, line) in text.chars().collect::<Vec<_>>().chunks(width).enumerate() {
            panels::drawing::draw_label(
                ctx,
                &line.iter().collect::<String>(),
                preview.x + 18.,
                preview.y + 30. + i as f32 * 21.,
                14.,
                colors.text,
            );
        }
        ctx.pop_clip();
    } else if let Some(asset) = asset.filter(|a| a.thumbnail.is_some()) {
        let mut view =
            crate::general::AssetPreviewView::new(asset.kind.ui_type(), asset.thumbnail.clone())
                .checkerboard(asset.kind == EditorAssetKind::Texture)
                .size(preview.width, preview.height)
                .position(preview.x, preview.y);
        view.update_transform(&Transform2D::identity());
        view.render(ctx);
    } else {
        ctx.draw_icon_key(
            &crate::file_icon_key(path, false, false, ctx.theme.colors.text_primary[0] < 0.5),
            Point::new(
                preview.x + preview.width / 2. - 32.,
                preview.y + preview.height / 2. - 32.,
            ),
            64.,
            colors.text,
        );
    }
    let info = asset
        .map(|a| {
            a.clone()
                .into_ui_item()
                .metadata
                .remove("detail")
                .unwrap_or_default()
        })
        .unwrap_or_else(|| t("editor.resource.provider_hint"));
    panels::drawing::draw_label(
        ctx,
        &format!("{info} · {byte_len} B · {}", t("editor.resource.readonly")),
        preview.x,
        preview.bottom() + 21.,
        13.,
        colors.text,
    );
    panels::drawing::draw_label(
        ctx,
        path,
        preview.x,
        preview.bottom() + 43.,
        12.,
        colors.subtle_text,
    );
    ctx.pop_clip();
}
