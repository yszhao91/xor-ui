//! 宿主运行状态、目录及模式与原工作台交换；不拥有第二状态。
use super::*;

impl EditorWorkbench {
    /// 以宿主运行时为权威源同步播放、暂停和编辑状态。
    pub fn set_runtime_state(&self, runtime: EditorRuntimeState) -> bool {
        self.with_state(|state| {
            let play_mode = runtime != EditorRuntimeState::Editing;
            let paused = runtime == EditorRuntimeState::Paused;
            let initializing = runtime == EditorRuntimeState::Initializing;
            if state.play_mode == play_mode
                && state.runtime_paused == paused
                && state.runtime_initializing == initializing
            {
                return false;
            }
            state.play_mode = play_mode;
            state.runtime_paused = paused;
            state.runtime_initializing = initializing;
            true
        })
    }

    /// 运行时已完成的帧、模拟秒和独立窗口状态。更新读数无需重建工具命令或移动命中区。
    pub fn set_runtime_clock(&self, frame: u64, seconds: f64, windowed: bool) {
        self.with_state(|s| s.runtime_clock = (frame, seconds, windowed));
    }

    /// 替换项目设置或编辑器设置的宿主权威快照。
    pub fn set_settings_model(&self, model: EditorSettingsModel) -> bool {
        let styles = match model.tool_group_styles() {
            Ok(styles) => styles,
            Err(_) => return false,
        };
        self.with_state(|state| {
            let style_changed = model.kind == EditorSettingKind::Editor
                && state.command_shelf.set_group_styles(styles);
            let target = match model.kind {
                EditorSettingKind::Project => &mut state.project_settings,
                EditorSettingKind::Editor => &mut state.editor_settings,
            };
            if target == &model {
                return style_changed;
            }
            *target = model;
            true
        })
    }

    /// 替换宿主提供的可添加组件目录。
    pub fn set_component_catalog(&self, catalog: EditorComponentCatalog) -> bool {
        self.with_state(|state| {
            if state.component_catalog == catalog {
                return false;
            }
            state.component_catalog = catalog;
            true
        })
    }

    /// 替换宿主提供的可创建对象模板目录。
    pub fn set_object_catalog(&self, catalog: EditorObjectCatalog) -> bool {
        self.with_state(|state| {
            if state.object_catalog == catalog {
                return false;
            }
            state.object_catalog = catalog;
            true
        })
    }

    pub fn scene_tool(&self) -> SceneToolMode {
        self.read_state(|state| state.scene_tool)
    }

    /// 控制 Inspector 是否提供组件插入入口；不影响已有组件的查看和编辑。
    pub fn set_inspector_component_insertion_enabled(&self, enabled: bool) -> bool {
        self.with_state(|state| {
            if state.inspector_component_insertion_enabled == enabled {
                return false;
            }
            state.inspector_component_insertion_enabled = enabled;
            true
        })
    }

    pub fn scene_edit_mode(&self) -> SceneEditModeId {
        self.read_state(|state| state.scene_edit_modes.active().clone())
    }

    pub fn scene_edit_mode_stack(&self) -> Vec<SceneEditModeId> {
        self.read_state(|state| state.scene_edit_modes.snapshot())
    }

    pub fn scene_edit_mode_descriptor(&self) -> SceneEditModeDescriptor {
        self.read_state(|state| {
            state
                .scene_edit_mode_registry
                .get(state.scene_edit_modes.active())
                .cloned()
                .expect("活动编辑模式必须存在于注册表")
        })
    }

    /// 注册或替换编辑模式。插件可在工作台创建后动态扩展模式集合。
    pub fn register_scene_edit_mode(&self, descriptor: SceneEditModeDescriptor) -> bool {
        self.with_state(|state| state.scene_edit_mode_registry.register(descriptor))
    }

    /// 将已注册模式压入编辑模式栈，并使其成为当前模式。
    pub fn enter_scene_edit_mode(&self, mode: SceneEditModeId) -> bool {
        self.with_state(|state| state.set_scene_edit_mode(mode))
    }

    /// 弹出当前编辑模式；根对象模式不可弹出。
    pub fn exit_scene_edit_mode(&self) -> bool {
        self.with_state(|state| state.pop_scene_edit_mode())
    }

    pub fn scene_view_mode(&self) -> SceneViewMode {
        self.read_state(|state| state.scene_view_mode)
    }

    /// 取出菜单与快捷键提交的宿主命令；每条命令只会消费一次。
    pub fn take_host_commands(&self) -> Vec<EditorWorkbenchCommand> {
        self.with_state(|state| std::mem::take(&mut state.host_commands))
    }

    /// 返回是否存在等待宿主处理的命令，不消费队列。
    ///
    /// 原生事件宿主不能只依赖事件传播结果决定是否抽取命令：复合组件可能已在
    /// 事件处理中成功入队，但上层传播仍报告未消费。显式查询可避免动作延迟到
    /// 下一次鼠标或键盘事件，同时不会迫使宿主在每次指针移动时执行完整同步。
    pub fn has_host_commands(&self) -> bool {
        self.read_state(|state| !state.host_commands.is_empty())
    }

    /// 仅借当前文档/会话的原待办队列匹配；不取出、重排或复制命令。
    pub fn any_pending_host_command_for_document(
        &self,
        document: &str,
        mut predicate: impl FnMut(&EditorWorkbenchCommand) -> bool,
    ) -> bool {
        self.read_state(|state| {
            state.scene_documents.active_id == document
                && state.host_commands.iter().any(|command| {
                    let current = match &command.workspace_scope {
                        None => true,
                        Some(EditorWorkbenchCommandScope::Workspace(id)) => {
                            state.workspace_session_id.as_ref() == Some(id)
                        }
                        Some(EditorWorkbenchCommandScope::Unavailable) => false,
                    };
                    current && predicate(command)
                })
        })
    }

    /// 只读当前待办数量；它不证明队列身份，调用者必须另证同栈顺序不变。
    pub fn pending_host_command_count(&self) -> usize {
        self.read_state(|state| state.host_commands.len())
    }

    /// 允许异步宿主服务把已经解析完成的命令送回统一命令队列。
    pub fn queue_host_command(&self, command: EditorWorkbenchCommand) {
        self.with_state(|state| state.host_commands.push(command));
    }
}

#[cfg(test)]
mod pending_commands;
