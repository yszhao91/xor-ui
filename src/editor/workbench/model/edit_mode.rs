//! 可注册的建模编辑模式契约、注册表与模式栈。

use std::borrow::Cow;
mod menu_scope;

use crate::core::SemanticIcon;

use super::{SceneEditToolDescriptor, SceneToolMode, SceneViewMode};

/// 稳定编辑模式标识；内置模式与插件模式使用同一类型。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SceneEditModeId(Cow<'static, str>);

impl SceneEditModeId {
    pub const OBJECT: Self = Self(Cow::Borrowed("object"));
    pub const SKETCH: Self = Self(Cow::Borrowed("sketch"));
    pub const FEATURE: Self = Self(Cow::Borrowed("feature"));
    pub const ASSEMBLY: Self = Self(Cow::Borrowed("assembly"));

    pub fn new(id: impl Into<String>) -> Self {
        Self(Cow::Owned(id.into()))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl Default for SceneEditModeId {
    fn default() -> Self {
        Self::OBJECT
    }
}

/// 编辑模式能力名称。宿主只依赖能力，不依赖具体模式 ID。
pub struct SceneEditCapability;

impl SceneEditCapability {
    pub const WORKPLANE: &'static str = "interaction.workplane";
    /// 紧凑宿主在原场景文档顶部呈现toolbar_keys所引用的模式工具。
    pub const VIEWPORT_TOOLBAR: &'static str = "presentation.viewport_toolbar";
    /// 宿主保持当前视口上下文，不呈现或命中二维/三维模式切换；相机工具仍可使用。
    pub const HIDE_VIEW_MODE_CONTROLS: &'static str = "presentation.hide_view_mode_controls";
    /// 工具属于当前作者上下文，切换工具不得隐式转入草图模式或二维视图。
    pub const PRESERVE_TOOL_CONTEXT: &'static str = "interaction.preserve_tool_context";
    pub const SELECT_OBJECT: &'static str = "selection.object";
    pub const SELECT_SKETCH: &'static str = "selection.sketch";
    pub const SELECT_FEATURE: &'static str = "selection.feature";
    /// 允许选择 B-Rep 面。
    pub const SELECT_FACE: &'static str = "selection.face";
    /// 允许选择 B-Rep 边。
    pub const SELECT_EDGE: &'static str = "selection.edge";
    /// 允许选择 B-Rep 顶点。
    pub const SELECT_VERTEX: &'static str = "selection.vertex";
}

/// 可由宿主或插件注册的编辑模式描述。
#[derive(Debug, Clone, PartialEq)]
pub struct SceneEditModeDescriptor {
    id: SceneEditModeId,
    label: Cow<'static, str>,
    icon: SemanticIcon,
    default_tool: SceneToolMode,
    view_mode: SceneViewMode,
    toolbar_keys: Vec<Cow<'static, str>>,
    tool_menu_keys: Option<Vec<Cow<'static, str>>>,
    capabilities: Vec<Cow<'static, str>>,
    tools: Vec<SceneEditToolDescriptor>,
}

impl SceneEditModeDescriptor {
    pub fn new(
        id: SceneEditModeId,
        label: impl Into<Cow<'static, str>>,
        icon: SemanticIcon,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            icon,
            default_tool: SceneToolMode::Move,
            view_mode: SceneViewMode::ThreeD,
            toolbar_keys: Vec::new(),
            tool_menu_keys: None,
            capabilities: Vec::new(),
            tools: Vec::new(),
        }
    }

    pub fn default_tool(mut self, tool: SceneToolMode) -> Self {
        self.default_tool = tool;
        self
    }

    pub fn view_mode(mut self, mode: SceneViewMode) -> Self {
        self.view_mode = mode;
        self
    }

    pub fn toolbar_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'static, str>>,
    {
        self.toolbar_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn capabilities<I, S>(mut self, capabilities: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'static, str>>,
    {
        self.capabilities = capabilities.into_iter().map(Into::into).collect();
        self
    }

    pub fn tools<I>(mut self, tools: I) -> Self
    where
        I: IntoIterator<Item = SceneEditToolDescriptor>,
    {
        self.tools = tools.into_iter().collect();
        self
    }

    pub fn id(&self) -> &SceneEditModeId {
        &self.id
    }

    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    pub fn icon(&self) -> SemanticIcon {
        self.icon
    }

    pub fn default_scene_tool(&self) -> SceneToolMode {
        self.default_tool
    }

    pub fn default_view_mode(&self) -> SceneViewMode {
        self.view_mode
    }

    pub fn has_capability(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|item| item == capability)
    }

    pub fn contributed_tools(&self) -> &[SceneEditToolDescriptor] {
        &self.tools
    }

    pub(in crate::editor::workbench) fn allows_toolbar_key(&self, key: &str) -> bool {
        matches!(
            key,
            "save" | "undo" | "redo" | "copy" | "paste" | "delete" | "select" | "move"
        ) || self.toolbar_keys.iter().any(|item| item == key)
    }

    pub(in crate::editor::workbench) fn toolbar_key(&self) -> String {
        format!("edit_mode/{}", self.id.as_str())
    }
}

/// 对象模式始终为根；进入子模式时保留返回路径。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::editor::workbench) struct SceneEditModeStack {
    modes: Vec<SceneEditModeId>,
}

impl SceneEditModeStack {
    pub(in crate::editor::workbench) fn new(active: SceneEditModeId) -> Self {
        let mut modes = vec![SceneEditModeId::OBJECT];
        if active != SceneEditModeId::OBJECT {
            modes.push(active);
        }
        Self { modes }
    }

    pub(in crate::editor::workbench) fn active(&self) -> &SceneEditModeId {
        self.modes.last().unwrap_or(&self.modes[0])
    }

    /// 激活全新模式时压栈；激活返回路径中已有模式时退栈到该层。
    ///
    /// 模式 ID 是栈帧的稳定身份，同一 ID 不允许重复出现，否则工具栏切换会
    /// 不断制造无法解释的返回路径，例如 `object -> feature -> object`。
    pub(in crate::editor::workbench) fn activate(&mut self, mode: SceneEditModeId) -> bool {
        if self.active() == &mode {
            return false;
        }
        if let Some(index) = self.modes.iter().position(|item| item == &mode) {
            self.modes.truncate(index + 1);
            return true;
        }
        self.modes.push(mode);
        true
    }

    pub(in crate::editor::workbench) fn pop(&mut self) -> bool {
        if self.modes.len() <= 1 {
            return false;
        }
        self.modes.pop();
        true
    }

    pub(in crate::editor::workbench) fn snapshot(&self) -> Vec<SceneEditModeId> {
        self.modes.clone()
    }

    pub(in crate::editor::workbench) fn depth(&self) -> usize {
        self.modes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activating_an_existing_mode_unwinds_instead_of_duplicating_it() {
        let mut stack = SceneEditModeStack::new(SceneEditModeId::OBJECT);
        assert!(stack.activate(SceneEditModeId::SKETCH));
        assert!(stack.activate(SceneEditModeId::FEATURE));

        assert!(stack.activate(SceneEditModeId::SKETCH));
        assert_eq!(
            stack.snapshot(),
            vec![SceneEditModeId::OBJECT, SceneEditModeId::SKETCH]
        );
        assert!(stack.activate(SceneEditModeId::OBJECT));
        assert_eq!(stack.snapshot(), vec![SceneEditModeId::OBJECT]);
    }

    #[test]
    fn activating_a_new_mode_preserves_the_return_path() {
        let mut stack = SceneEditModeStack::new(SceneEditModeId::OBJECT);

        assert!(stack.activate(SceneEditModeId::FEATURE));
        assert_eq!(
            stack.snapshot(),
            vec![SceneEditModeId::OBJECT, SceneEditModeId::FEATURE]
        );
        assert!(!stack.activate(SceneEditModeId::FEATURE));
    }
}
