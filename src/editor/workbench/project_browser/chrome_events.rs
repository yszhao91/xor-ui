//! 分节动作在Click提交；Down/Up不重复执行，离开按钮的释放不会误建文件。
use super::chrome::{ChromeHit, ChromePress, sections};
use super::*;
use crate::core::{EventCtx, PointerPhase};
impl EditorWorkbench {
    pub(super) fn dispatch_explorer_chrome(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        rect: Rect,
    ) -> bool {
        let Some(point) = event.pointer_position() else {
            return false;
        };
        let hit = self.read_state(|s| {
            let browser = &s.project_browser;
            let section = sections(rect, &browser.chrome)
                .into_iter()
                .enumerate()
                .find(|(_, (header, _))| header.contains(point))?;
            if section.0 == 0
                && let Some((_, key, _, _)) = chrome::actions(section.1.0)
                    .into_iter()
                    .find(|(r, _, _, _)| r.contains(point))
            {
                return Some(ChromeHit::Action(key));
            }
            Some(ChromeHit::Section(section.0))
        });
        if event.is_pointer_event(PointerPhase::Move) {
            self.with_state(|s| s.project_browser.chrome.hovered = hit);
            ctx.request_redraw();
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.with_state(|s| {
                s.project_browser.chrome.pressed = hit.map_or(ChromePress::Idle, ChromePress::Held);
                s.project_browser.chrome.focused = match hit {
                    Some(ChromeHit::Section(i)) => Some(i),
                    _ => None,
                };
                s.project_browser.focus = Some("explorer".into());
            });
            if hit.is_some() {
                ctx.request_focus(self.component_id);
            }
        }
        if event.is_primary_pointer_event(PointerPhase::Click) {
            let pressed =
                self.with_state(|s| std::mem::take(&mut s.project_browser.chrome.pressed));
            if pressed == ChromePress::Cancelled {
                return true;
            }
            if pressed == ChromePress::Idle
                || matches!(pressed, ChromePress::Held(key) if Some(key) == hit)
            {
                match hit {
                    Some(ChromeHit::Section(0)) => self.with_state(|s| {
                        s.project_browser.chrome.root_collapsed ^= true;
                    }),
                    Some(ChromeHit::Section(i)) => self.with_state(|s| {
                        s.project_browser.chrome.views[i - 1].collapsed ^= true;
                    }),
                    Some(ChromeHit::Action("project/collapse_all")) => self.with_state(|s| {
                        s.project_browser
                            .explorer
                            .set_expanded_keys(Vec::<String>::new());
                    }),
                    Some(ChromeHit::Action("project/refresh")) => {
                        self.refresh_explorer_directories()
                    }
                    Some(ChromeHit::Action(key)) => {
                        self.apply_project_file_ui(ctx, key);
                    }
                    None => {}
                }
                ctx.request_redraw();
            }
        }
        hit.is_some() || self.read_state(|s| s.project_browser.chrome.root_collapsed)
    }
    fn refresh_explorer_directories(&self) {
        self.with_state(|s| {
            let paths = std::iter::once(String::new())
                .chain(s.project_browser.explorer.get_expanded_keys())
                .collect::<Vec<_>>();
            for path in paths {
                if !s.project_browser.loading.contains(&path) {
                    let command = s.project_browser.request(&path, 0);
                    s.host_commands.push(command);
                }
            }
        });
    }
    pub(super) fn dispatch_explorer_section_key(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        let UiEvent::Keyboard(key) = event else {
            return false;
        };
        if key.event_type != KeyboardEventType::Down
            || key.ctrl
            || key.meta
            || key.alt
            || !ctx.has_focus(self.component_id)
        {
            return false;
        }
        let Some(section) = self.read_state(|s| {
            (s.project_browser.focus.as_deref() == Some("explorer"))
                .then_some(s.project_browser.chrome.focused)
                .flatten()
        }) else {
            return false;
        };
        let collapsed = match key.key {
            KeyCode::Left => Some(true),
            KeyCode::Right => Some(false),
            KeyCode::Enter | KeyCode::Space => None,
            _ => return false,
        };
        self.with_state(|s| {
            let value = if section == 0 {
                &mut s.project_browser.chrome.root_collapsed
            } else {
                &mut s.project_browser.chrome.views[section - 1].collapsed
            };
            *value = collapsed.unwrap_or(!*value);
        });
        ctx.request_redraw();
        true
    }
}
