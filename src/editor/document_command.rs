//! 领域文档命令的通用边界；调用者身份由原宿主验证，不解释任何领域协议。
use serde_json::Value;

/// 宿主已经确认的调用方式；不是调用者JSON中的风险等级或只读声明。
///
/// 刻意不实现反序列化或Default。LiveMemory不能借此绕过作者修订及领域准入；
/// 宿主仍须沿原会话/活动文档身份验证，不把相同revision当作相同文档。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentCommandAccess {
    /// 原交互入口；可见性、焦点、生命周期和UI反馈继续由原宿主/领域处理。
    Interactive,
    /// 对当前活动作者的受控内存命令；不隐式激活、保存或打开其它文档。
    LiveMemory {
        /// 原作者当前修订的前置条件；领域须在实际执行前与自身revision核对。
        expected_author_revision: u64,
    },
}

/// 唯一领域命令入口的事实；changed不代表已绘制、提交或呈现GPU帧。
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentCommandOutcome {
    /// Interactive兼容原交互布尔（含模式/界面发布）；LiveMemory只表示领域内存状态变化。
    pub changed: bool,
    /// 原查询输出；宿主只转交，不从JSON猜测执行或导航结果。
    pub output: Option<Value>,
    /// 原领域完整结构化结果；保留诊断、合法前置条件及实际命令收据。
    pub structured_result: Option<Value>,
}

/// 领域中立的错误传递；原领域的code/message/details应按值完整保留。
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentCommandError {
    /// 原领域稳定错误码；不得从中文展示文本反向推断。
    pub code: String,
    /// 原错误说明；交互兼容投影只能在真正需要String的调用边界执行。
    pub message: String,
    /// 原领域结构化详情；无详情时显式使用Value::Null，不伪造成功值。
    pub details: Value,
}
