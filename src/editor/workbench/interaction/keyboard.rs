//! 工作台快捷键、场景工具键与控制台提交。

use super::super::*;
use crate::TextEvent;

mod bindings;

impl EditorWorkbench {
    fn scene_tool_shortcut(&self, key: KeyCode) -> Option<SceneToolMode> {
        // 声明宿主工具映射后由快捷键目录拥有工具键，不再使用游戏工具默认键。
        if self.profile.interaction.menu_tool_resolver.is_some() {
            return None;
        }
        let tool = SceneToolMode::from_key(key)?;
        // 三维产品只接受自身公开的工具，避免隐藏的草图快捷键切入二维模式。
        // 二维工作台仍保留建模工具键，具体可用性由编辑模式校验。
        if self.profile.scene.canvas_profile == xor_ui::CanvasRenderProfile::Scene3D
            && !self
                .profile
                .toolbar_compact
                .iter()
                .chain(self.profile.toolbar_wide)
                .any(|spec| spec.tool == Some(tool))
        {
            return None;
        }
        Some(tool)
    }

    fn text_input_has_focus(&self) -> bool {
        self.read_state(|state| {
            state.console_input.focused
                || state.hierarchy_search.focused
                || state.output_log_search.focused
                || state.project_search.focused
                || state.ai_input.focused
                || state.selected_inspector().text_input_is_active()
        })
    }

    fn handle_key_down(&self, key: KeyCode) -> EventPropagation {
        if key == KeyCode::Escape && self.read_state(|state| state.open_menu.is_some()) {
            self.dispatch_action(EditorAction::SetOpenMenu(None));
            return EventPropagation::Stop;
        }
        if key == KeyCode::Escape && self.read_state(|state| state.hovered_toolbar_key.is_some()) {
            self.dispatch_action(EditorAction::SetHoveredToolbarKey(None));
            return EventPropagation::Stop;
        }
        if self.text_input_has_focus() {
            return EventPropagation::Continue;
        }

        if let Some(tool) = self.scene_tool_shortcut(key) {
            self.dispatch_action(EditorAction::SetSceneTool(tool));
            return EventPropagation::Stop;
        }
        // 已配置运行命令的产品只接受声明的键，不能保留隐藏的 Space 播放路径。
        if Some(key) == self.profile.runtime_toggle_fallback_key
            && self.profile.interaction.runtime_controls
        {
            self.dispatch_action(EditorAction::TogglePlayMode);
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }

    pub(in crate::editor::workbench) fn handle_text_shortcut(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &TextEvent,
    ) -> EventPropagation {
        if self.text_input_has_focus() || event.text.chars().count() != 1 {
            return EventPropagation::Continue;
        }
        let Some(key) = KeyCode::from_name(&event.text) else {
            return EventPropagation::Continue;
        };
        // 原生字符键只生成 Text；与 Keyboard 共用宿主命令入口，不能只处理工具键。
        // 已聚焦的输入框在上方优先返回，输入文本不会触发宿主命令。
        if self.dispatch_host_shortcut(ctx, key, false, false) {
            return EventPropagation::Stop;
        }
        let Some(tool) = self.scene_tool_shortcut(key) else {
            return EventPropagation::Continue;
        };
        self.dispatch_action(EditorAction::SetSceneTool(tool));
        EventPropagation::Stop
    }

    pub(in crate::editor::workbench) fn handle_keyboard_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &KeyboardEvent,
    ) -> EventPropagation {
        if event.event_type != KeyboardEventType::Down {
            return EventPropagation::Continue;
        }
        // 文件名 Input 未消费的功能键也不能落入场景作者；只核原 Runtime 焦点。
        let has_text_input_focus = self.text_input_has_focus()
            || self.read_state(|state| {
                state
                    .project_browser
                    .inline
                    .as_ref()
                    .is_some_and(|edit| ctx.has_focus(edit.input.id()))
            });
        if has_text_input_focus {
            let console_result = self.with_state(|state| {
                if !state.console_input.focused {
                    return None;
                }
                Some(match event.key {
                    KeyCode::L if event.ctrl || event.meta => {
                        state.console.clear_entries();
                        EventPropagation::Stop
                    }
                    KeyCode::Up => {
                        let state::EditorWorkbenchState {
                            console,
                            console_input,
                            ..
                        } = state;
                        if console.history_previous(console_input) {
                            EventPropagation::Stop
                        } else {
                            EventPropagation::Continue
                        }
                    }
                    KeyCode::Down => {
                        let state::EditorWorkbenchState {
                            console,
                            console_input,
                            ..
                        } = state;
                        if console.history_next(console_input) {
                            EventPropagation::Stop
                        } else {
                            EventPropagation::Continue
                        }
                    }
                    KeyCode::Enter => {
                        state.apply_action(EditorAction::SubmitConsoleInput);
                        EventPropagation::Stop
                    }
                    _ => EventPropagation::Continue,
                })
            });
            if let Some(result) = console_result {
                return result;
            }
            return EventPropagation::Continue;
        }

        // Alt 组合不属于当前绑定合同；自动重复只用于文本/导航，不能重复执行创作或运行命令。
        if event.alt {
            return EventPropagation::Continue;
        }
        if event.repeat
            && (self.profile.interaction.shortcuts.iter().any(|binding| {
                binding.matches(event.key, event.ctrl || event.meta, event.shift)
                    && !binding.allow_repeat
            }) || (Some(event.key) == self.profile.runtime_toggle_fallback_key
                && self.profile.interaction.runtime_controls))
        {
            return EventPropagation::Stop;
        }

        // Escape 先关闭工作台自身的临时层。只有未被菜单或工具栏弹层消费时，
        // 才继续匹配宿主快捷键，确保一次按键只取消一层交互上下文。
        if event.key == KeyCode::Escape {
            if event.repeat {
                return EventPropagation::Stop;
            }
            let propagation = self.handle_key_down(event.key);
            if propagation == EventPropagation::Stop {
                return propagation;
            }
            let tool_cancelled = self.with_state(|state| {
                let active_mode = state.scene_edit_modes.active().clone();
                let Some(default_tool) = state
                    .scene_edit_mode_registry
                    .get(&active_mode)
                    .map(|descriptor| descriptor.default_scene_tool())
                else {
                    return false;
                };
                if state.scene_tool == default_tool {
                    return false;
                }
                state.set_scene_tool(default_tool);
                true
            });
            if tool_cancelled {
                self.dispatch_tool_cancel(ctx);
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }

        if self.dispatch_host_shortcut(ctx, event.key, event.ctrl || event.meta, event.shift) {
            return EventPropagation::Stop;
        }

        // 字母工具热键只接受无修饰键输入。Ctrl/Meta/Alt 组合键若未配置为
        // 工作台命令，必须继续交给宿主或文本系统，不能退化成场景工具切换。
        if event.ctrl || event.meta || event.alt {
            return EventPropagation::Continue;
        }

        match event.key {
            KeyCode::F2 => {
                // 通用项目没有活动场景时，不让失焦的文件/文本快捷键误入对象改名。
                if self.read_state(|s| s.project_browser.enabled && !s.project_browser.scene_active)
                {
                    return EventPropagation::Continue;
                }
                self.open_rename_prompt(ctx, self.selected_entity_id());
                EventPropagation::Stop
            }
            _ => self.handle_key_down(event.key),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod behavior_tests;

#[cfg(test)]
mod mode_runtime_tests;
