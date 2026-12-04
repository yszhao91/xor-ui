//! 原生异构文档编辑器边界：领域拥有作者状态，工作台拥有唯一窗口和 UI 运行时。

use std::path::Path;

use super::{DocumentCommandAccess, DocumentCommandError, DocumentCommandOutcome};

use crate::{EditorSceneDocument, EditorWorkbench, EditorWorkbenchCommand, WgpuFrameTarget};

/// 领域编辑器只接收宿主借出的工作台/帧目标，不创建窗口、Surface 或事件循环。
/// `attach`、`suspend`、`suspend_with_render_handoff` 和 `accept_render_handoff`
/// 不得消费、清空或重排进入回调前的宿主命令前缀；新增意图只能沿
/// `queue_host_command` 追加到原队尾。
pub trait WorkbenchDocumentEditor {
    /// 返回权威文档摘要；身份在会话中保持稳定。
    fn document(&self) -> EditorSceneDocument;
    /// 当前作者修订，用于AI/异步结果的文档资格校验。
    fn revision(&self) -> u64;
    /// 激活时安装原 Canvas 回调和领域贡献，不替换工作台。
    fn attach(&mut self, workbench: &mut EditorWorkbench, scale_factor: f32);
    /// 同步选择、属性和后台结果；不得消费宿主全局命令队列。
    fn synchronize(&mut self, workbench: &mut EditorWorkbench) -> bool;
    /// 关闭/切换前交付原Inspector失焦输入，不能写入下一文档。
    fn flush_input(&mut self, workbench: &EditorWorkbench) -> bool;
    /// 唯一领域命令入口；未归属本领域的命令返回None。
    ///
    /// Interactive继续原宿主/UI路由。LiveMemory先由宿主核对原会话和活动文档，
    /// 再由领域核作者revision与原命令描述符；不能信任payload的risk/read_only声明。
    /// LiveMemory不进入宿主打开/保存/激活/关闭分支；None也不能回落这些生命周期。
    /// 同一作者的结构化结果和错误按值转交，不从output推断changed或GPU完成。
    fn command(
        &mut self,
        workbench: &mut EditorWorkbench,
        command: &EditorWorkbenchCommand,
        access: DocumentCommandAccess,
    ) -> Option<Result<DocumentCommandOutcome, DocumentCommandError>>;
    /// 显式选择只改变瞬态选区；调用者已绑定当前文档，提供者须再核作者修订。
    /// 默认拒绝；不能把未支持提供者回落到游戏场景或任意Interactive命令。
    fn set_selection(
        &mut self,
        _workbench: &mut EditorWorkbench,
        _references: &[String],
        _expected_author_revision: u64,
    ) -> Result<DocumentCommandOutcome, DocumentCommandError> {
        Err(DocumentCommandError {
            code: "document.selection_unsupported".into(),
            message: "当前文档提供者未支持显式选区".into(),
            details: serde_json::Value::Null,
        })
    }
    /// 成功复制后导出不透明值快照；None表示本次复制不是可跨文档载荷。
    /// 宿主只保存格式身份和值，不持有领域作者、历史或源会话指针。
    fn clipboard_payload(&self) -> Option<(&'static str, serde_json::Value)> {
        None
    }
    /// 宿主发布当前不透明剪贴板的格式资格；仅用于菜单状态，不复制载荷或修改作者。
    /// 实际粘贴仍须由paste_clipboard_payload校验完整值并沿原事务提交。
    fn set_host_clipboard_format(&mut self, _format: Option<&str>) -> bool {
        false
    }
    /// 当前活动文档尝试接受跨文档值；未知格式返回None，保留原粘贴行为。
    /// 接受者须核对可见目标，并经原领域命令准入/历史原子提交，不能直接写作者。
    fn paste_clipboard_payload(
        &mut self,
        _workbench: &mut EditorWorkbench,
        _format: &str,
        _payload: &serde_json::Value,
    ) -> Option<Result<DocumentCommandOutcome, DocumentCommandError>> {
        None
    }
    /// 在唯一 UI 帧的 Canvas 外部 Pass 中渲染。
    fn render(&mut self, target: &mut WgpuFrameTarget<'_>) -> Result<(), String>;
    /// 借出原渲染器最近编码的事实；未建GPU或无渲染能力时不伪造样本。
    fn render_diagnostics(&self) -> Option<serde_json::Value> {
        None
    }
    /// 原提供者仍有UI/Canvas输入或异步拾取未交付时返回true；只观察，不消费。
    /// None表示未提供观察合同，不能被外部自动化当作idle。
    fn pending_ui_input(&self) -> Option<bool> {
        None
    }
    /// 呈现结果与作者输入分别交付，GPU 失败不能吞掉已经发生的事务。
    fn finish_frame(&mut self, workbench: &EditorWorkbench, presented: bool) -> bool;
    /// 挂起前取消临时交互并释放 GPU；保留作者模型与历史。
    fn suspend(&mut self, workbench: &EditorWorkbench);
    /// 文件间直接移交派生资源；默认仍挂起释放。不得携带作者或编辑历史。
    fn suspend_with_render_handoff(
        &mut self,
        workbench: &EditorWorkbench,
    ) -> Option<Box<dyn std::any::Any>> {
        self.suspend(workbench);
        None
    }
    /// 接收方只接受自身类型，使用前必须核对真实设备/质量并重新绑定文档。
    fn accept_render_handoff(&mut self, _handoff: Box<dyn std::any::Any>) {}
    /// 保存到原格式；只有成功才清除脏标记。
    fn save(&mut self) -> Result<(), String>;
}

/// 文件提供者延迟创建文档，未知格式不产生领域状态。
pub trait WorkbenchDocumentProvider: Send + Sync {
    /// 稳定领域提供者身份，与产品名和文档身份分开。
    fn id(&self) -> &'static str;
    /// 可发现的扩展名；supports仍负责复合后缀等更严格格式判断。
    fn file_extensions(&self) -> &'static [&'static str] {
        &[]
    }
    /// 文件选择只读取格式元数据，不创建作者或GPU状态。
    fn supports(&self, path: &Path) -> bool;
    /// 后台读取与验证候选；失败不得改变当前作者。
    fn prepare(&self, path: &Path) -> Result<Box<dyn PreparedWorkbenchDocument>, String>;
    /// 领域启动选项只在提供者边界解释。
    fn prepare_with_options(
        &self,
        path: &Path,
        options: &serde_json::Value,
    ) -> Result<Box<dyn PreparedWorkbenchDocument>, String> {
        if !options.is_null() {
            return Err("此编辑器不接受启动选项".into());
        }
        self.prepare(path)
    }
    /// 提供者显式支持的新建；不支持时返回可行动错误。
    fn create(&self) -> Result<Box<dyn WorkbenchDocumentEditor>, String> {
        Err("此编辑器不支持新建文档".into())
    }
    /// 新建沿用同一领域启动选项。
    fn create_with_options(
        &self,
        options: &serde_json::Value,
    ) -> Result<Box<dyn WorkbenchDocumentEditor>, String> {
        if !options.is_null() {
            return Err("此编辑器不接受启动选项".into());
        }
        self.create()
    }
    /// 无头调用者可同步使用；GUI使用prepare后台候选再在主线程接管。
    fn open(&self, path: &Path) -> Result<Box<dyn WorkbenchDocumentEditor>, String> {
        self.prepare(path)?.activate()
    }
}

/// 可跨线程传递的未发布CPU模型/派生候选；UI、GPU及非Send缓存只在主线程创建。
pub trait PreparedWorkbenchDocument: Send {
    fn activate(self: Box<Self>) -> Result<Box<dyn WorkbenchDocumentEditor>, String>;
}
