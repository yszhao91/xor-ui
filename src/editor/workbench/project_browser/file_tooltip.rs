//! 文件提示只借原目录身份与Tree锚点；资格不是第二份路径/作者模型。
use super::*;
use crate::editor::workbench::state::view_interaction::ViewSource;

#[derive(Debug, Clone)]
pub(super) struct FileTooltipSource {
    source: ViewSource,
    anchor: Rect,
    world: Transform2D,
    page: Arc<EditorProjectDirectoryPage>,
    workspace: Option<String>,
    catalog_revision: u64,
}
impl PartialEq for FileTooltipSource {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
            && self.anchor == other.anchor
            && self.world == other.world
            && Arc::ptr_eq(&self.page, &other.page)
            && self.workspace == other.workspace
            && self.catalog_revision == other.catalog_revision
    }
}

impl EditorWorkbench {
    /// 原共享hover只有一个key；旧Host的尾清理不能抹掉新Host的文件来源。
    pub(in crate::editor::workbench) fn owns_project_file_hover(&self) -> bool {
        self.read_state(|s| {
            s.project_browser
                .file_tooltip
                .as_ref()
                .is_none_or(|hover| hover.source.owner == self.component_id)
        })
    }

    pub(in crate::editor::workbench) fn clear_project_file_tooltip(&self) -> bool {
        self.with_state(|s| {
            if s.project_browser
                .file_tooltip
                .as_ref()
                .is_some_and(|hover| hover.source.owner == self.component_id)
            {
                s.project_browser.file_tooltip = None;
                true
            } else {
                false
            }
        })
    }

    fn file_tooltip_blocked(&self) -> bool {
        if self.visible_menu_open()
            || self.context_menu.is_open()
            || self.command_palette.is_open()
            || self.picker.is_open()
            || self.asset_picker.is_open()
            || self.prompt_dialog.is_open()
            || self.document_close_dialog.is_open()
        {
            return true;
        }
        let visible = self.dock_layout.get_active_panel_rects();
        let sidebar_ai = self.ai_panel_rect().is_some();
        self.read_state(|s| {
            let open = |composer: &state::ai::AiComposerViewState| {
                composer.trigger.is_some() && composer.dismissed != composer.trigger
            };
            sidebar_ai && open(&s.ai_composer)
                || visible.iter().any(|(key, _)| {
                    key.starts_with("chat:")
                        && s.chat_editors
                            .get(key)
                            .is_some_and(|view| open(&view.composer))
                })
        })
    }

    /// Tree在本入口使用WB局部坐标；只有Tooltip最终投影一次WB父变换。
    fn current_project_file_source(&self) -> Option<FileTooltipSource> {
        if self.file_tooltip_blocked() {
            return None;
        }
        let tab = self.panel_tab_instance("explorer")?;
        let rect = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| (key == "explorer").then_some(rect))?;
        self.with_state(|s| {
            let b = &mut s.project_browser;
            if !b.enabled || b.chrome.root_collapsed || b.inline.is_some() {
                return None;
            }
            let key = b.hovered.as_deref()?;
            // 和原FileEditTarget一样只借已发布页；不复制目录，也不证明磁盘文件ID。
            let page = b
                .pages
                .get(key.rsplit_once('/').map_or("", |(parent, _)| parent))?
                .clone();
            if page
                .entries
                .iter()
                .find(|entry| entry.path == key)?
                .directory
            {
                return None;
            }
            let body = chrome::root_body(Self::dock_content_rect(rect), &b.chrome);
            if body.width <= 0.0 || body.height <= 0.0 {
                return None;
            }
            b.explorer.size = (body.width, body.height);
            b.explorer.transform_mut().set_position(body.x, body.y);
            b.explorer.update_transform(&Transform2D::identity());
            let anchor = b.explorer.row_rect_for_key(key)?.intersection(body);
            (anchor.width > 0.0 && anchor.height > 0.0).then_some(FileTooltipSource {
                source: ViewSource {
                    owner: self.component_id,
                    tab,
                },
                anchor,
                world: self.transform.world_transform,
                page,
                workspace: s.workspace_session_id.clone(),
                catalog_revision: s.asset_catalog_revision,
            })
        })
    }

    /// 仅在原路由处理Move之后签发，不抢事件或触发任何Host命令。
    pub(in crate::editor::workbench) fn observe_project_file_tooltip(
        &self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) {
        if event.is_pointer_event(crate::PointerPhase::Move) {
            let next = self.current_project_file_source().filter(|hover| {
                self.transform
                    .event_point_to_local(event)
                    .is_some_and(|point| hover.anchor.contains(point))
            });
            let changed = self.with_state(|s| {
                let slot = &mut s.project_browser.file_tooltip;
                if next.is_none()
                    && slot
                        .as_ref()
                        .is_some_and(|h| h.source.owner != self.component_id)
                {
                    return false;
                }
                if *slot == next {
                    return false;
                }
                *slot = next;
                true
            });
            if changed {
                ctx.request_redraw();
            }
        } else if (event.is_primary_pointer_event(crate::PointerPhase::Down)
            || event.is_pointer_event(crate::PointerPhase::Leave)
            || matches!(
                event,
                UiEvent::Wheel(_) | UiEvent::Keyboard(_) | UiEvent::Blur(_)
            ))
            && self.clear_project_file_tooltip()
        {
            ctx.request_redraw();
        }
    }

    pub(in crate::editor::workbench) fn reconcile_project_file_tooltip(
        &self,
        ctx: &mut crate::EventCtx,
    ) {
        if self.project_file_tooltip_current().is_none() && self.clear_project_file_tooltip() {
            ctx.request_redraw();
        }
    }

    fn project_file_tooltip_current(&self) -> Option<Rect> {
        let recorded = self.read_state(|s| s.project_browser.file_tooltip.clone())?;
        if recorded.source.owner != self.component_id {
            return None;
        }
        let current = self.current_project_file_source()?;
        (recorded == current).then_some(current.anchor)
    }

    pub(in crate::editor::workbench) fn draw_project_file_tooltip(
        &self,
        ctx: &mut UIRenderContext,
    ) {
        let Some(anchor) = self.project_file_tooltip_current() else {
            self.clear_project_file_tooltip();
            return;
        };
        let title = self.read_state(|s| {
            let key = s.project_browser.hovered.as_deref()?;
            let page = s
                .project_browser
                .pages
                .get(key.rsplit_once('/').map_or("", |(parent, _)| parent))?;
            let entry = page.entries.iter().find(|entry| entry.path == key)?;
            let kind = xor_document::kind_for_path(std::path::Path::new(&entry.path));
            // 原模型可能以“未打开项目”作展示占位；只对明确的绝对root拼接。
            let path = if !std::path::Path::new(&s.asset_root_path).is_absolute() {
                entry.path.clone()
            } else {
                format!(
                    "{}/{}",
                    s.asset_root_path.trim_end_matches(['/', '\\']),
                    entry.path
                )
            };
            Some(format!(
                "{} · {}",
                path,
                kind.map_or("文件", |kind| &kind.info().title)
            ))
        });
        let Some(title) = title else { return };
        let mut tooltip = Tooltip::new("", title)
            .multiline(320., 8)
            .show_trigger(false)
            .placement(TooltipPlacement::Bottom)
            .position(anchor.x, anchor.y)
            .size(anchor.width, anchor.height);
        tooltip.set_open(true);
        let [m11, m12, m13, m21, m22, m23] = ctx.get_transform_matrix();
        tooltip.update_transform(&Transform2D {
            m11,
            m12,
            m13,
            m21,
            m22,
            m23,
        });
        Component::render(&mut tooltip, ctx);
    }
}
