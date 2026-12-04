//! 网格选择、滚动、双击与位置切换；仅输出原宿主请求。
use super::*;
use crate::core::{EventCtx, PointerPhase};
impl EditorWorkbench {
    pub(super) fn dispatch_resource_grid(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        rect: Rect,
    ) -> bool {
        let body = rendering::body_rect(rect, true);
        if let UiEvent::Wheel(wheel) = event {
            self.with_state(|s| {
                let b = &mut s.project_browser;
                let count = b.pages.get(&b.current).map_or(0, |p| p.entries.len());
                let max = count
                    .div_ceil(grid::columns(body))
                    .saturating_sub((body.height / grid::STEP).floor().max(1.0) as usize);
                b.grid_row = if wheel.delta_y < 0.0 {
                    (b.grid_row + 1).min(max)
                } else {
                    b.grid_row.saturating_sub(1)
                };
                if wheel.delta_y < 0.0
                    && b.grid_row >= max
                    && !b.loading.contains(&b.current)
                    && let Some(offset) = b.pages.get(&b.current).and_then(|p| p.next_offset)
                {
                    let path = b.current.clone();
                    let command = b.request(&path, offset);
                    s.host_commands.push(command);
                }
            });
        } else if event.is_primary_pointer_event(PointerPhase::Down) {
            let Some(point) = event.pointer_position() else {
                return false;
            };
            ctx.request_focus(self.component_id);
            self.with_state(|s| s.project_browser.focus = Some("project".into()));
            for (bounds, command, _) in rendering::resource_actions(rect) {
                if bounds.contains(point) {
                    if command == "project/dock" {
                        self.move_resource_panel();
                    } else {
                        self.apply_project_file_ui(ctx, command);
                    }
                    ctx.request_redraw();
                    return true;
                }
            }
            self.with_state(|s| {
                let b = &mut s.project_browser;
                if let Some((entry, _)) = grid::tiles(body, b)
                    .into_iter()
                    .find(|(_, r)| r.contains(point))
                {
                    b.selected = Some(entry.path.clone());
                    let now = web_time::Instant::now();
                    let open = b.last_click.take().is_some_and(|(panel, path, time)| {
                        panel == "project"
                            && path == entry.path
                            && now.saturating_duration_since(time).as_millis() <= 500
                    });
                    if open {
                        s.host_commands
                            .push(super::events::open_command(b, &entry.path, true));
                    } else {
                        b.last_click = Some(("project".into(), entry.path, now));
                    }
                }
            });
        } else if event.is_pointer_event(PointerPhase::Move) {
            let hovered = event.pointer_position().and_then(|p| {
                self.read_state(|s| {
                    grid::tiles(body, &s.project_browser)
                        .into_iter()
                        .find(|(_, r)| r.contains(p))
                        .map(|(e, _)| e.path)
                })
            });
            let action = event.pointer_position().and_then(|p| {
                rendering::resource_actions(rect)
                    .into_iter()
                    .find(|(r, _, _)| r.contains(p))
                    .map(|(_, key, _)| key.to_owned())
            });
            self.with_state(|s| {
                // 真实资源页Move替换了原共享key，旧文件提示不得借此换行。
                s.project_browser.file_tooltip = None;
                s.project_browser.hovered = hovered;
                s.project_browser.action_hover = action;
            });
        } else if event.is_primary_pointer_event(PointerPhase::DoubleClick) {
            self.with_state(|s| {
                if let Some(path) = s.project_browser.selected.clone() {
                    s.host_commands.push(super::events::open_command(
                        &s.project_browser,
                        &path,
                        true,
                    ));
                }
            });
        }
        ctx.request_redraw();
        true
    }
    fn move_resource_panel(&mut self) {
        let region =
            if self.view_region("project") == workspace::view_regions::ViewRegion::PrimarySidebar {
                workspace::view_regions::ViewRegion::Panel
            } else {
                workspace::view_regions::ViewRegion::PrimarySidebar
            };
        let original = self.dock_layout.root.clone();
        let Some(tab) = self.dock_layout.take_tab_by_key("project") else {
            return;
        };
        if !self.attach_in_region(tab, region) {
            self.dock_layout.root = original;
        }
        self.dock_layout.activate_tab_by_key("project");
        self.dock_layout.layout();
    }
}
