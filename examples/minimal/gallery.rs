//! 有限组件目录；基础控件与专业组合装配到同一个UiRuntime，不启用第二UI。
#[path = "gallery/controls.rs"]
mod controls;
#[path = "gallery/data.rs"]
mod data;
#[path = "gallery/feedback.rs"]
mod feedback;
#[path = "gallery/layout.rs"]
mod layout;
#[path = "gallery/root.rs"]
mod root;
#[path = "gallery/snapshot.rs"]
mod snapshot;
#[path = "gallery/widgets.rs"]
mod widgets;
#[path = "gallery/workbench.rs"]
mod workbench;

pub use root::Gallery;

#[derive(Clone, Copy)]
pub enum Category {
    Controls,
    Data,
    Layout,
    Feedback,
    Workbench,
}

impl Category {
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            "controls" => Ok(Self::Controls),
            "data" => Ok(Self::Data),
            "layout" => Ok(Self::Layout),
            "feedback" => Ok(Self::Feedback),
            "workbench" => Ok(Self::Workbench),
            _ => Err("未知演示分类；请选择controls、data、layout、feedback或workbench"),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Controls => "controls",
            Self::Data => "data",
            Self::Layout => "layout",
            Self::Feedback => "feedback",
            Self::Workbench => "workbench",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Controls => "输入与选择",
            Self::Data => "树、列表与表格",
            Self::Layout => "标签页与布局",
            Self::Feedback => "反馈与菜单",
            Self::Workbench => "编辑器工作台组合",
        }
    }
}
