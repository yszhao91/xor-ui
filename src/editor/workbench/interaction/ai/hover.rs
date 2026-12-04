//! 原Toolbar拥有hover/press；ViewHover只投影同一动作及原宿主/Tab来源。
use super::*;
use crate::editor::workbench::state::ai::AiHoverTarget;
use crate::editor::workbench::state::view_interaction::{self, ViewHover, ViewSource};

impl EditorWorkbench {
    /// 焦点子树注册与事件协调共用原root/Tab准入；不等下一次指针事件才更新身份。
    pub(in crate::editor::workbench) fn bind_ai_action_source(
        &self,
        key: &str,
        state: &mut state::EditorWorkbenchState,
    ) -> bool {
        if !self.host_published {
            return false;
        }
        let Some(tab) = self.panel_tab_instance(key) else {
            return false;
        };
        let view = &mut state.ai_transcript.workbench;
        if !view.actions.bind_source(ViewSource {
            owner: self.component_id,
            tab,
        }) {
            return false;
        }
        view.hovered_action = None;
        true
    }
    pub(in crate::editor::workbench) fn reconcile_ai_action_hover(
        &self,
        ctx: &mut EventCtx,
        event: Option<&UiEvent>,
    ) {
        if !self.host_published {
            return;
        }
        let visible = self.dock_layout.get_active_tab_rects();
        let parent = self.transform.world_transform;
        let changed = self.with_state(|state| {
            let mut keys = vec!["ai_assistant".to_owned()];
            keys.extend(state.chat_editors.keys().cloned());
            let mut changed = false;
            for key in keys {
                let source = self.panel_tab_instance(&key).map(|tab| ViewSource {
                    owner: self.component_id,
                    tab,
                });
                let panel = visible
                    .iter()
                    .find(|(id, _)| id == &key)
                    .map(|(_, bounds)| Self::dock_content_rect(*bounds));
                let mut update = |state: &mut state::EditorWorkbenchState| {
                    let rebound = self.bind_ai_action_source(&key, state);
                    if let Some(panel) = panel.filter(|_| source.is_some()) {
                        panels::ai::header::configure(state, panel, parent);
                    }
                    reconcile_view(
                        state,
                        &key,
                        self.component_id,
                        source.zip(panel),
                        parent,
                        ctx,
                        event,
                    ) || rebound
                };
                if key == "ai_assistant" {
                    changed |= update(state);
                } else {
                    changed |= state.with_chat_editor(&key, update).unwrap_or(false);
                }
            }
            changed
        });
        if changed {
            ctx.request_redraw();
        }
    }
    pub(in crate::editor::workbench) fn clear_owned_ai_action_hover(&self, ctx: &mut EventCtx) {
        if !self.host_published {
            return;
        }
        self.with_state(|state| {
            clear_view(&mut state.ai_transcript.workbench, self.component_id, ctx);
            for view in state.chat_editors.values_mut() {
                clear_view(&mut view.transcript.workbench, self.component_id, ctx);
            }
        });
    }
}

fn reconcile_view(
    state: &mut state::EditorWorkbenchState,
    key: &str,
    owner: ComponentId,
    target: Option<(ViewSource, Rect)>,
    parent: crate::core::Transform2D,
    ctx: &mut EventCtx,
    event: Option<&UiEvent>,
) -> bool {
    if target.is_some() {
        if let Some(event) = event.filter(|event| {
            event.is_pointer_event(PointerPhase::Move)
                || event.is_pointer_event(PointerPhase::Leave)
        }) {
            for toolbar in state.ai_transcript.workbench.actions.all_mut() {
                Component::handle_event(toolbar, ctx, event);
            }
        }
    } else {
        // 缺席宿主只清自己的原组件，不能清已经发布目的窗口的同一共享视图。
        state
            .ai_transcript
            .workbench
            .actions
            .clear_owned_hover(owner, ctx);
    }
    let next = target.and_then(|(source, panel)| {
        let view = &state.ai_transcript.workbench;
        let previous = view
            .hovered_action
            .as_ref()
            .filter(|old| old.source == source && old.panel == key)
            .map(|old| &old.value);
        let value = view
            .actions
            .hovered_action()
            .map(AiHoverTarget::Action)
            .or_else(|| context_target(state, panel, parent, previous, event))?;
        Some(ViewHover {
            source,
            panel: key.into(),
            value,
        })
    });
    view_interaction::replace_from(
        &mut state.ai_transcript.workbench.hovered_action,
        next,
        owner,
    )
}

fn context_target(
    state: &state::EditorWorkbenchState,
    panel: Rect,
    parent: crate::core::Transform2D,
    previous: Option<&AiHoverTarget>,
    event: Option<&UiEvent>,
) -> Option<AiHoverTarget> {
    if event.is_some_and(|event| event.is_pointer_event(PointerPhase::Leave)) {
        return None;
    }
    if let Some(point) = event.and_then(UiEvent::pointer_position) {
        let (x, y) = parent.inverse()?.transform_point(point.x, point.y);
        return panels::ai::context::hit(panel, state, crate::Point::new(x, y)).and_then(|chip| {
            Some(AiHoverTarget::Context {
                key: chip.key,
                bounds: chip.bounds,
                parent,
                source: chip.source?,
            })
        });
    }
    let AiHoverTarget::Context {
        key,
        bounds,
        parent: old_parent,
        source,
    } = previous?
    else {
        return None;
    };
    // 原Runtime的无事件reconcile只保原命中；布局/父变换变化必须先撤销，不能追随旧位置。
    (*old_parent == parent
        && panels::ai::context::chips(panel, state)
            .into_iter()
            .any(|chip| chip.matches(key, *bounds, source)))
    .then(|| AiHoverTarget::Context {
        key,
        bounds: *bounds,
        parent,
        source: source.clone(),
    })
}

fn clear_view(view: &mut state::ai::AiWorkbenchView, owner: ComponentId, ctx: &mut EventCtx) {
    view.actions.clear_owned_hover(owner, ctx);
    if view_interaction::clear_from(&mut view.hovered_action, owner) {
        ctx.request_redraw();
    }
}
