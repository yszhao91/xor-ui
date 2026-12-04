//! 行内命名只持有临时Input；Enter后由原文件Operation确认真实结果。
use super::*;
use crate::{
    Input, InputConfig, InputVariant,
    core::{EventCtx, PointerPhase},
};
pub(in crate::editor::workbench) mod geometry;
mod submission;
#[cfg(test)]
mod tests;
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct InlineFileEdit {
    pub action: String,
    pub subject: String,
    pub scope: Option<String>,
    pub parent: String,
    pub row: String,
    pub input: Input,
    pub error: Option<String>,
    pub submitted: bool,
    pub focus_seen: bool,
    pub need_focus: bool,
}
impl InlineFileEdit {
    fn target_path(&self) -> String {
        let name = naming::new_name(&self.action, self.input.value());
        if self.parent.is_empty() {
            name
        } else {
            format!("{}/{}", self.parent, name)
        }
    }
}
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn begin_project_inline(
        &mut self,
        ctx: &mut EventCtx,
        action: &str,
        selected: Option<String>,
        directory: String,
        scope: Option<String>,
    ) {
        if self.read_state(|s| {
            s.project_browser
                .inline
                .as_ref()
                .is_some_and(|e| e.submitted)
        }) {
            return;
        }
        self.activate_sidebar_panel("explorer");
        let focus = self.with_state(|s| {
            let b = &mut s.project_browser;
            b.chrome.root_collapsed = false;
            b.chrome.focused = None;
            let rename = action == "project/rename";
            let subject = if rename {
                selected.unwrap_or_default()
            } else {
                directory.clone()
            };
            if rename && subject.is_empty() {
                return None;
            }
            // 重命名保持条目的同级目录；选中目录本身只用作新建动作的父目录。
            let parent = if rename {
                subject
                    .rsplit_once('/')
                    .map_or("", |(parent, _)| parent)
                    .to_owned()
            } else {
                directory.clone()
            };
            let initial = if rename {
                subject.rsplit('/').next().unwrap_or("").to_owned()
            } else {
                String::new()
            };
            let mut input = Input::new(InputConfig::new().value(initial.clone()));
            if rename {
                input.select_all();
            }
            let id = input.id();
            b.inline = Some(InlineFileEdit {
                action: action.into(),
                subject: subject.clone(),
                scope,
                parent: parent.clone(),
                row: if rename { subject } else { "\0edit".into() },
                input,
                error: None,
                submitted: false,
                focus_seen: false,
                need_focus: false,
            });
            b.focus = Some("explorer".into());
            if !parent.is_empty() {
                let mut expanded = b.explorer.get_expanded_keys();
                let parts = parent.split('/').collect::<Vec<_>>();
                for i in 1..=parts.len() {
                    let path = parts[..i].join("/");
                    if !expanded.contains(&path) {
                        expanded.push(path);
                    }
                }
                b.explorer.set_expanded_keys(expanded);
                if !b.pages.contains_key(&parent) && !b.loading.contains(&parent) {
                    s.host_commands.push(b.request(&parent, 0));
                }
            }
            b.rebuild();
            b.explorer
                .reveal_key(b.inline.as_ref().expect("新命名行").row.as_str());
            Some(id)
        });
        if let Some(id) = focus {
            ctx.request_focus(id);
            ctx.request_redraw();
        }
    }
    pub(in crate::editor::workbench) fn reconcile_project_inline(&self, ctx: &mut EventCtx) {
        self.with_state(|s| {
            let b = &mut s.project_browser;
            if let Some(previous) = b.completed_inline_focus.take()
                && b.focus.as_deref() == Some("explorer")
                && (ctx.focused().is_none() || ctx.has_focus(previous))
            {
                ctx.request_focus(self.component_id);
            }
            let Some(edit) = &mut b.inline else {
                return;
            };
            if edit.submitted {
                return;
            }
            if edit.need_focus {
                ctx.request_focus(edit.input.id());
                edit.need_focus = false;
                edit.focus_seen = false;
                return;
            }
            if ctx.has_focus(edit.input.id()) {
                edit.focus_seen = true;
            } else if edit.focus_seen {
                b.inline = None;
                b.rebuild();
                ctx.request_redraw();
            }
        });
    }
    pub(in crate::editor::workbench) fn dispatch_project_inline(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        // 菜单拥有 Enter/Escape 和指针手势；命名框保留原焦点，不能先提交或取消文件。
        if self.visible_menu_open()
            || self.context_menu.is_open()
            || self
                .transform
                .event_point_to_local(event)
                .is_some_and(|point| self.menu_bar_rect().contains(point))
        {
            return false;
        }
        if self.read_state(|s| {
            s.project_browser
                .inline
                .as_ref()
                .is_some_and(|edit| edit.input.text_context_menu_is_open())
        }) {
            return self.with_state(|s| {
                s.project_browser.inline.as_mut().is_some_and(|edit| {
                    edit.input.handle_event(ctx, event) == EventPropagation::Stop
                })
            });
        }
        let active = self.read_state(|s| {
            s.project_browser.inline.as_ref().map(|e| {
                (
                    e.input.id(),
                    e.input
                        .transform()
                        .local_rect_to_world(e.input.local_bounds()),
                    e.submitted,
                )
            })
        });
        let Some((id, bounds, pending)) = active else {
            return false;
        };
        if event.is_primary_pointer_event(PointerPhase::Down)
            && event
                .pointer_position()
                .is_some_and(|p| !bounds.contains(p))
        {
            if !pending {
                self.cancel_project_inline(ctx);
            }
            return false;
        }
        if let UiEvent::Keyboard(key) = event
            && key.is_down()
            && ctx.has_focus(id)
        {
            if pending {
                return true;
            }
            if key.key == KeyCode::Escape {
                self.cancel_project_inline(ctx);
                return true;
            }
            if key.key == KeyCode::Enter {
                let composing = self.read_state(|s| {
                    s.project_browser
                        .inline
                        .as_ref()
                        .is_some_and(|e| e.input.has_ime_preedit())
                });
                if !composing {
                    self.submit_project_inline(ctx);
                }
                return true;
            }
        }
        if pending {
            return false;
        }
        if event.pointer_position().is_some_and(|p| bounds.contains(p))
            || event.pointer_position().is_none() && ctx.has_focus(id)
        {
            return self.with_state(|s| {
                s.project_browser.inline.as_mut().is_some_and(|edit| {
                    edit.input.handle_event(ctx, event) == EventPropagation::Stop
                })
            });
        }
        false
    }
    fn cancel_project_inline(&self, ctx: &mut EventCtx) {
        self.with_state(|s| {
            s.project_browser.inline = None;
            s.project_browser.rebuild();
        });
        ctx.clear_focus();
        ctx.request_redraw();
    }
    /// 实际文件worker成功才撤去命名行；失败保留用户输入并回到可编辑状态。
    pub fn finish_project_inline(&self, error: Option<String>) {
        self.with_state(|s| {
            let b = &mut s.project_browser;
            let Some(edit) = &mut b.inline else {
                return;
            };
            if let Some(error) = error {
                edit.error = Some(error);
                edit.submitted = false;
                edit.need_focus = true;
            } else {
                let target = edit.target_path();
                b.completed_inline_focus = Some(edit.input.id());
                b.selected = Some(target.clone());
                b.inline = None;
                b.rebuild();
                b.explorer.reveal_key(&target);
            }
        });
    }
}
