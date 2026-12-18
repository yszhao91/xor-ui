//! 目录选区、展开和打开请求；不会修改场景对象选区。
use super::*;
use crate::core::{EventCtx, PointerPhase};
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_project_browser_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !self.read_state(|s| s.project_browser.enabled) {
            return false;
        }
        let local = self.event_to_local(event);
        if let Some(local) = local.as_ref()
            && let Some(point) = local.pointer_position()
        {
            let area = self
                .dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find_map(|(id, r)| {
                    let rect = Self::dock_content_rect(r);
                    (rect.contains(point)
                        && matches!(id.as_str(), "explorer" | "project" | "scene"))
                    .then_some((id, rect))
                });
            let Some((id, rect)) = area else {
                if local.is_pointer_event(PointerPhase::Move) {
                    let owns_hover = self.owns_project_file_hover();
                    self.with_state(|s| {
                        if owns_hover {
                            s.project_browser.hovered = None;
                        }
                        s.project_browser.chrome.hovered = None;
                    });
                    ctx.request_redraw();
                }
                if local.is_primary_pointer_event(PointerPhase::Down) {
                    self.with_state(|s| s.project_browser.focus = None);
                }
                return false;
            };
            if id == "scene" {
                if local.is_pointer_event(PointerPhase::Move) {
                    let owns_hover = self.owns_project_file_hover();
                    self.with_state(|s| {
                        if owns_hover {
                            s.project_browser.hovered = None;
                        }
                        s.project_browser.chrome.hovered = None;
                    });
                    ctx.request_redraw();
                }
                if self.read_state(|s| s.scene_documents.documents.is_empty()) {
                    if local.is_primary_pointer_event(PointerPhase::Down)
                        && point.y > rect.y + 108.0
                        && point.y < rect.y + 152.0
                    {
                        self.open_resource_browser("");
                        ctx.request_redraw();
                    }
                    return true;
                }
                return false;
            }
            if id == "explorer" && self.dispatch_explorer_chrome(ctx, local, rect) {
                return true;
            }
            if id == "project" && self.read_state(|s| s.project_browser.catalog) {
                // 由同一资产面板处理筛选、输入、滚动和拖放。文件操作不能抢占搜索文本。
                if local.is_primary_pointer_event(PointerPhase::Down) {
                    self.with_state(|s| s.project_browser.focus = None);
                }
                return false;
            }
            if id == "project" {
                let (up, refresh) = super::rendering::footer_buttons(rect);
                if !(local.is_primary_pointer_event(PointerPhase::Down)
                    && (up.contains(point) || refresh.contains(point)))
                {
                    return self.dispatch_resource_grid(ctx, local, rect);
                }
            }
            if local.is_primary_pointer_event(PointerPhase::Down) {
                ctx.request_focus(self.component_id);
                self.with_state(|s| s.project_browser.focus = Some(id.clone()));
                let (up, refresh) = super::rendering::footer_buttons(rect);
                if id == "project" && (up.contains(point) || refresh.contains(point)) {
                    let (path, refresh) = self.read_state(|s| {
                        let current = &s.project_browser.current;
                        (
                            current
                                .rsplit_once('/')
                                .map_or("", |(parent, _)| parent)
                                .to_owned(),
                            refresh.contains(point),
                        )
                    });
                    if refresh {
                        self.with_state(|s| {
                            let path = s.project_browser.current.clone();
                            let command = s.project_browser.request(&path, 0);
                            s.host_commands.push(command);
                        });
                    } else {
                        self.open_resource_browser(&path);
                    }
                    ctx.request_redraw();
                    return true;
                }
            }
            if matches!(
                local.pointer_phase(),
                Some(PointerPhase::Click | PointerPhase::Up)
            ) {
                return true;
            }
            self.with_state(|s| {
                let b = &mut s.project_browser;
                if local.is_primary_pointer_event(PointerPhase::Down) {
                    b.chrome.focused = None;
                }
                let tree = if id == "project" {
                    &mut b.resources
                } else {
                    &mut b.explorer
                };
                let body = if id == "project" {
                    super::rendering::body_rect(rect, true)
                } else {
                    chrome::root_body(rect, &b.chrome)
                };
                tree.size = (body.width, body.height);
                tree.transform_mut().set_position(body.x, body.y);
                tree.update_transform(&Transform2D::identity());
                tree.handle_event(ctx, local);
                if local.is_pointer_event(PointerPhase::Move) {
                    b.hovered = tree.key_at_point(point);
                }
                let selected = if local.is_primary_pointer_event(PointerPhase::DoubleClick)
                    || local.is_primary_pointer_event(PointerPhase::Down)
                {
                    tree.key_at_point(point)
                } else {
                    tree.selected_key().map(str::to_owned)
                };
                let expanded = tree.get_expanded_keys();
                let mut commands = Vec::new();
                for path in expanded {
                    if !b.pages.contains_key(&path) && !b.loading.contains(&path) {
                        commands.push(b.request(&path, 0));
                    }
                }
                if let Some(path) = selected {
                    if path.starts_with('\0') {
                        if let Some(rest) = path.strip_prefix("\0more:")
                            && let Some((offset, dir)) = rest.split_once(':')
                            && let Ok(offset) = offset.parse()
                        {
                            commands.push(b.request(dir, offset));
                        }
                    } else {
                        b.selected = Some(path.clone());
                        let mut activate =
                            local.is_primary_pointer_event(PointerPhase::DoubleClick);
                        if local.is_primary_pointer_event(PointerPhase::Down) {
                            let now = web_time::Instant::now();
                            activate = b.last_click.take().is_some_and(|(panel, key, time)| {
                                panel == id
                                    && key == path
                                    && now.saturating_duration_since(time)
                                        <= std::time::Duration::from_millis(500)
                            });
                            if !activate {
                                b.last_click = Some((id.clone(), path.clone(), now));
                            }
                        }
                        if activate {
                            if id == "explorer"
                                && tree::entry(b, &path).is_some_and(|e| e.directory)
                            {
                                let mut expanded = b.explorer.get_expanded_keys();
                                if expanded.contains(&path) {
                                    expanded.retain(|key| key != &path);
                                } else {
                                    expanded.push(path.clone());
                                    if !b.pages.contains_key(&path) && !b.loading.contains(&path) {
                                        commands.push(b.request(&path, 0));
                                    }
                                }
                                b.explorer.set_expanded_keys(expanded);
                            } else {
                                commands.push(open_command(b, &path, id == "project"));
                            }
                        }
                    }
                }
                s.host_commands.extend(commands);
            });
            ctx.request_redraw();
            return true;
        }
        self.dispatch_explorer_section_key(ctx, event)
            || self.dispatch_project_browser_keyboard(ctx, event)
    }
}
pub(super) fn open_command(
    browser: &ProjectBrowserState,
    path: &str,
    resources: bool,
) -> EditorWorkbenchCommand {
    let key = if tree::entry(browser, path).is_some_and(|e| e.directory) && resources {
        "project/browse"
    } else {
        "project/open_entry"
    };
    EditorWorkbenchCommand::new(key).with_payload(serde_json::json!({"path":path}).to_string())
}
