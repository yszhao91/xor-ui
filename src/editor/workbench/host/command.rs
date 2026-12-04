//! 原宿主命令只携意图及原来源资格，不拥有作者或第二队列。
/// 原UI来源资格；Unavailable必须被真实App拒绝，不能与旧无协议调用混淆。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorWorkbenchCommandScope {
    Workspace(String),
    Unavailable,
}
/// 命令来源决定结果应回写到交互式 Console，还是只进入持续日志。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorWorkbenchCommandOrigin {
    #[default]
    Ui,
    Console,
    Ai,
}

/// 工作台菜单或快捷键提交给宿主应用的命令。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorWorkbenchCommand {
    pub key: String,
    pub payload: Option<String>,
    pub origin: EditorWorkbenchCommandOrigin,
    /// 原来源会话资格；None只保留未接入此协议的既有宿主调用。
    pub workspace_scope: Option<EditorWorkbenchCommandScope>,
}

impl EditorWorkbenchCommand {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            payload: None,
            origin: EditorWorkbenchCommandOrigin::Ui,
            workspace_scope: None,
        }
    }

    /// 保留发起时原会话；缺失来源必须显式保留，不能在稍后确认时改绑。
    pub fn with_workspace_scope(mut self, workspace: Option<String>) -> Self {
        self.workspace_scope = Some(workspace.filter(|id| !id.is_empty()).map_or(
            EditorWorkbenchCommandScope::Unavailable,
            EditorWorkbenchCommandScope::Workspace,
        ));
        self
    }

    pub fn with_payload(mut self, payload: impl Into<String>) -> Self {
        self.payload = Some(payload.into());
        self
    }

    pub fn with_origin(mut self, origin: EditorWorkbenchCommandOrigin) -> Self {
        self.origin = origin;
        self
    }

    pub fn from_console(self) -> Self {
        self.with_origin(EditorWorkbenchCommandOrigin::Console)
    }

    pub fn is_from_console(&self) -> bool {
        self.origin == EditorWorkbenchCommandOrigin::Console
    }
}
