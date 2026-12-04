//! 文本焦点与保存/关闭优先于领域快捷键，关闭复用原未保存确认。
use super::*;
use crate::core::{EventCtx, PointerPhase};
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_text_document_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        // 焦点生命周期指向事件原身份；旧标签隐藏后也必须释放原 Input 私有状态。
        // 不能根据后来获得焦点的标签去消费旧目标的 Blur。
        let focus_target = match event {
            UiEvent::Focus(focus) => Some(focus.target_id.as_str()),
            UiEvent::Blur(blur) => Some(blur.target_id.as_str()),
            _ => None,
        };
        if let Some(target) = focus_target {
            let Ok(identity) = target.parse::<crate::ComponentId>() else {
                return false;
            };
            return self.with_state(|s| {
                s.text_documents
                    .values_mut()
                    .find(|d| d.input.id() == identity)
                    .is_some_and(|d| d.handle_event(ctx, event) == EventPropagation::Stop)
            });
        }
        if let Some(local) = self.event_to_local(event)
            && local.is_primary_pointer_event(PointerPhase::Down)
            && let Some(point) = local.pointer_position()
        {
            let close = self
                .read_state(|s| s.text_documents.keys().cloned().collect::<Vec<_>>())
                .into_iter()
                .find(|path| {
                    let key = panel_key(path);
                    self.dock_layout
                        .panel_for_tab(&key)
                        .and_then(|panel| {
                            let keys = self.dock_layout.panel_tab_keys(&panel)?;
                            let index = keys.iter().position(|k| k == &key)?;
                            self.dock_layout.panel_tab_close_rect(&panel, index)
                        })
                        .is_some_and(|rect| rect.contains(point))
                });
            if let Some(path) = close {
                self.request_text_close(&path);
                ctx.request_redraw();
                return true;
            }
        }
        let local_point = self
            .event_to_local(event)
            .and_then(|e| e.pointer_position());
        let active = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| {
                key.strip_prefix("text:")
                    .filter(|p| {
                        if let Some(point) = local_point {
                            return Self::dock_content_rect(rect).contains(point);
                        }
                        ctx.focused().is_none()
                            || self.text_document_surface_identity(p) == ctx.focused()
                    })
                    .map(|p| (p.to_owned(), key.clone(), rect))
            });
        let Some((path, key, rect)) = active else {
            return false;
        };
        if let Some(local) = self.event_to_local(event)
            && let Some(point) = local.pointer_position()
        {
            if local.is_primary_pointer_event(PointerPhase::Down) {
                let close = self.dock_layout.panel_for_tab(&key).and_then(|panel| {
                    let keys = self.dock_layout.panel_tab_keys(&panel)?;
                    let index = keys.iter().position(|k| k == &key)?;
                    self.dock_layout.panel_tab_close_rect(&panel, index)
                });
                if close.is_some_and(|r| r.contains(point)) {
                    self.request_text_close(&path);
                    ctx.request_redraw();
                    return true;
                }
            }
            if !Self::dock_content_rect(rect).contains(point) {
                return false;
            }
        }
        let focused = self.read_state(|s| {
            s.text_documents
                .get(&path)
                .is_some_and(|d| ctx.has_focus(d.input.id()))
        });
        if event.pointer_position().is_none() && ctx.focused().is_some() && !focused {
            return false;
        }
        if let UiEvent::Keyboard(key) = event
            && key.is_down()
            && (key.ctrl || key.meta)
            && !key.alt
        {
            if key.key == KeyCode::S {
                self.queue_text_save(&path, false);
                ctx.request_redraw();
                return true;
            }
            if key.key == KeyCode::W {
                self.request_text_close(&path);
                ctx.request_redraw();
                return true;
            }
        }
        let world = self.transform.world_transform;
        let (stopped, content_changed) = self.with_state(|s| {
            let Some(d) = s.text_documents.get_mut(&path) else {
                return (false, false);
            };
            let generation = d.input.content_generation();
            let content = Self::dock_content_rect(rect);
            d.input.size = (content.width, (content.height - 24.0).max(0.0));
            d.input.transform_mut().set_position(content.x, content.y);
            d.input.update_transform(&world);
            let stopped = d.handle_event(ctx, event) == EventPropagation::Stop;
            (
                stopped,
                !d.embedded && generation != d.input.content_generation(),
            )
        });
        // 原Input写入点已提供O(1)变更证据；Focus/选区/预编辑不刷新正文修订。
        if content_changed {
            self.refresh_text_title(&path);
        }
        stopped
    }
    pub(in crate::editor::workbench) fn queue_text_save(&self, path: &str, close: bool) {
        if self.read_state(|s| {
            s.text_documents
                .get(path)
                .is_some_and(|d| d.original.is_some())
        }) {
            return;
        }
        if let Some((content, expected)) = self.text_document_snapshot(path) {
            self.queue_host_command(EditorWorkbenchCommand::new("project/save_text").with_payload(serde_json::json!({"path":path,"content":content,"expected_content":expected,"close":close}).to_string()));
        }
    }
    pub(in crate::editor::workbench) fn request_text_close(&mut self, path: &str) {
        if self.read_state(|s| s.text_documents.get(path).is_some_and(|d| d.composing)) {
            return;
        }
        if self.read_state(|state| {
            state
                .text_documents
                .get(path)
                .is_some_and(|document| document.embedded)
        }) {
            if let Some(request) = self.text_close_request(path, false) {
                self.queue_text_close_request(request);
            }
            return;
        }
        if self.unsaved_text_documents().contains(&path.to_owned()) {
            self.open_document_close_confirmation(panel_key(path), path);
        } else {
            self.close_text_document(path);
        }
    }
}
