//! 通用 retained-mode 工具面板数据契约。
//!
//! 本模块只描述宿主数据、稳定交互标识和动作快照，不解释任何业务领域，
//! 也不把工具面板伪装成场景实体集合。

mod actions;
mod content;
mod fields;
mod ids;
mod runtime;
mod table;
mod validation;

pub use actions::*;
pub use content::*;
pub use fields::*;
pub use ids::*;
pub use table::*;
pub use validation::EditorToolPanelContractError;
