//! 视口常驻信息与动作的领域无关宿主协议。

use xor_ui::core::SemanticIcon;

use super::super::EditorWorkbench;
use super::EditorWorkbenchCommand;

const MAX_VIEW_STYLES: usize = 8;
const MAX_LEGENDS: usize = 4;

/// 视口方向轴。宿主决定标签与颜色，工作台不解释坐标系语义。
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportChromeAxis {
    pub label: String,
    pub color: [f32; 4],
    /// 世界轴在屏幕平面上的投影方向，Y 正方向朝屏幕下方。
    pub screen_direction: [f32; 2],
    /// 世界轴朝向观察者的分量；投影退化时用于绘制入屏/出屏标记。
    pub view_depth: f32,
}

impl ViewportChromeAxis {
    pub fn new(label: impl Into<String>, color: [f32; 4]) -> Self {
        Self {
            label: label.into(),
            color,
            screen_direction: [1.0, 0.0],
            view_depth: 0.0,
        }
    }

    pub fn projected(mut self, screen_direction: [f32; 2], view_depth: f32) -> Self {
        self.screen_direction = screen_direction;
        self.view_depth = view_depth;
        self
    }
}

/// 可点击的视图表现动作；命令含义完全由宿主负责。
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportChromeAction {
    pub id: String,
    pub label: String,
    pub icon: SemanticIcon,
    pub command_id: String,
    pub active: bool,
}

impl ViewportChromeAction {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        icon: SemanticIcon,
        command_id: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            command_id: command_id.into(),
            active: false,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// 视口状态图例；颜色与文字均由宿主提供。
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportChromeLegend {
    pub label: String,
    pub color: [f32; 4],
}

impl ViewportChromeLegend {
    pub fn new(label: impl Into<String>, color: [f32; 4]) -> Self {
        Self {
            label: label.into(),
            color,
        }
    }
}

/// 宿主按 revision 发布的视口 Chrome 快照。
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportChromeModel {
    pub revision: u64,
    pub visible: bool,
    pub mode_text: String,
    pub unit_text: String,
    pub selection_text: String,
    pub selection_path: String,
    /// 宿主没有实际相机轴投影时隐藏方向指示器，避免显示无依据的默认方向。
    pub show_axes: bool,
    pub axes: [ViewportChromeAxis; 3],
    pub view_styles: Vec<ViewportChromeAction>,
    pub legends: Vec<ViewportChromeLegend>,
}

impl ViewportChromeModel {
    pub fn new(revision: u64) -> Self {
        Self {
            revision,
            visible: true,
            ..Self::default()
        }
    }

    pub fn activate_command(&mut self, command_id: &str) -> bool {
        let mut found = false;
        let mut changed = false;
        for action in &mut self.view_styles {
            let active = action.command_id == command_id;
            found |= active;
            changed |= action.active != active;
            action.active = active;
        }
        found && changed
    }

    fn normalize(&mut self) {
        self.view_styles.truncate(MAX_VIEW_STYLES);
        self.legends.truncate(MAX_LEGENDS);
        if !self.view_styles.is_empty() && !self.view_styles.iter().any(|item| item.active) {
            self.view_styles[0].active = true;
        }
    }
}

impl Default for ViewportChromeModel {
    fn default() -> Self {
        Self {
            revision: 0,
            visible: false,
            mode_text: String::new(),
            unit_text: String::new(),
            selection_text: String::new(),
            selection_path: String::new(),
            show_axes: true,
            axes: [
                ViewportChromeAxis::new("X", [0.95, 0.30, 0.26, 1.0]).projected([0.95, 0.32], 0.0),
                ViewportChromeAxis::new("Y", [0.30, 0.82, 0.44, 1.0])
                    .projected([-0.59, -0.81], 0.0),
                ViewportChromeAxis::new("Z", [0.28, 0.56, 0.98, 1.0]).projected([0.32, -0.95], 0.0),
            ],
            view_styles: Vec::new(),
            legends: Vec::new(),
        }
    }
}

/// 工作台当前选择的轻量摘要，供宿主构造 Chrome 模型。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewportChromeSelection {
    pub count: usize,
    pub path: String,
}

impl EditorWorkbench {
    /// 仅在 revision 变化时替换模型，避免稳定帧重复分配和重建。
    pub fn set_viewport_chrome_model(&self, mut model: ViewportChromeModel) -> bool {
        model.normalize();
        self.with_state(|state| {
            if state.viewport_chrome.revision == model.revision {
                return false;
            }
            state.viewport_chrome = model;
            true
        })
    }

    /// 宿主按已发布版本判断是否需要重建；按钮预选不能冒充已执行的新模式。
    pub fn viewport_chrome_revision(&self) -> u64 {
        self.read_state(|state| state.viewport_chrome.revision)
    }

    pub fn viewport_chrome_active_command(&self) -> Option<String> {
        self.read_state(|state| {
            state
                .viewport_chrome
                .view_styles
                .iter()
                .find(|item| item.active)
                .map(|item| item.command_id.clone())
        })
    }

    /// 增量更新方向指示器，不要求宿主重建其余 Chrome 数据。
    pub fn set_viewport_chrome_axes(&self, axes: [ViewportChromeAxis; 3]) -> bool {
        self.with_state(|state| {
            if state.viewport_chrome.axes == axes {
                return false;
            }
            state.viewport_chrome.axes = axes;
            true
        })
    }

    /// 激活已注册动作并提交宿主命令；未知命令不会进入队列。
    pub(in crate::editor::workbench) fn trigger_viewport_chrome_command(
        &self,
        command_id: &str,
    ) -> bool {
        self.with_state(|state| {
            if !state
                .viewport_chrome
                .view_styles
                .iter()
                .any(|item| item.command_id == command_id)
            {
                return false;
            }
            state.viewport_chrome.activate_command(command_id);
            state
                .host_commands
                .push(EditorWorkbenchCommand::new(command_id));
            true
        })
    }

    /// 基于通用实体树生成一次性路径快照，不把路径拼接放入逐帧渲染热路径。
    pub fn viewport_selection_summary(&self) -> ViewportChromeSelection {
        self.read_state(|state| {
            let count = state.selected_entity_ids.len();
            let Some(primary) = state.selected_entity_ids.last() else {
                return ViewportChromeSelection::default();
            };
            let mut labels = Vec::with_capacity(6);
            let mut current = Some(primary.as_str());
            for _ in 0..12 {
                let Some(id) = current else { break };
                let Some(entity) = state.entities.iter().find(|item| item.id == id) else {
                    break;
                };
                labels.push(entity.label.as_str());
                current = entity.parent_id.as_deref();
            }
            labels.reverse();
            ViewportChromeSelection {
                count,
                path: labels.join(" / "),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::workbench::EditorWorkbenchProfile;

    #[test]
    fn model_only_updates_when_revision_changes() {
        let workbench =
            EditorWorkbench::new_with_profile(900.0, 640.0, EditorWorkbenchProfile::default());
        let mut first = ViewportChromeModel::new(1);
        first.mode_text = "Mode A".into();
        assert!(workbench.set_viewport_chrome_model(first));
        let mut stale = ViewportChromeModel::new(1);
        stale.mode_text = "Stale".into();
        assert!(!workbench.set_viewport_chrome_model(stale));
        assert!(workbench.set_viewport_chrome_model(ViewportChromeModel::new(2)));
    }

    #[test]
    fn registered_action_activates_and_queues_exact_command() {
        let workbench =
            EditorWorkbench::new_with_profile(900.0, 640.0, EditorWorkbenchProfile::default());
        let mut model = ViewportChromeModel::new(1);
        model.view_styles = vec![
            ViewportChromeAction::new("a", "A", SemanticIcon::Frame, "view/a").active(true),
            ViewportChromeAction::new("b", "B", SemanticIcon::Fallback, "view/b"),
        ];
        assert!(workbench.set_viewport_chrome_model(model));
        assert!(workbench.trigger_viewport_chrome_command("view/b"));
        assert_eq!(
            workbench.viewport_chrome_active_command().as_deref(),
            Some("view/b")
        );
        assert_eq!(workbench.take_host_commands()[0].key, "view/b");
        assert!(!workbench.trigger_viewport_chrome_command("view/unknown"));
    }

    #[test]
    fn camera_axes_update_independently_from_other_chrome_data() {
        let workbench =
            EditorWorkbench::new_with_profile(900.0, 640.0, EditorWorkbenchProfile::default());
        let mut axes = ViewportChromeModel::default().axes;
        axes[2].screen_direction = [0.0, 0.0];
        axes[2].view_depth = -1.0;
        assert!(workbench.set_viewport_chrome_axes(axes.clone()));
        assert!(!workbench.set_viewport_chrome_axes(axes));
    }
}
