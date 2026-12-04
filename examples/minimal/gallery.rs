//! 有限组件目录；四组均装配到同一个UiRuntime，不启用实验API或第二UI。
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

pub use root::Gallery;

#[derive(Clone, Copy)]
pub enum Category {
    Controls,
    Data,
    Layout,
    Feedback,
}

impl Category {
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            "controls" => Ok(Self::Controls),
            "data" => Ok(Self::Data),
            "layout" => Ok(Self::Layout),
            "feedback" => Ok(Self::Feedback),
            _ => Err("未知演示分类；请选择controls、data、layout或feedback"),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Controls => "controls",
            Self::Data => "data",
            Self::Layout => "layout",
            Self::Feedback => "feedback",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Controls => "输入与选择",
            Self::Data => "树、列表与表格",
            Self::Layout => "标签页与布局",
            Self::Feedback => "反馈与菜单",
        }
    }
}
