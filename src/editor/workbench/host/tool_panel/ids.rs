//! 工具面板稳定标识。

use std::fmt;

macro_rules! stable_id {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self::new(value)
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self::new(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

stable_id!(EditorToolPanelId, "工具面板的宿主稳定标识。");
stable_id!(EditorToolSectionId, "面板 section 的稳定标识。");
stable_id!(EditorToolValueId, "可编辑值的稳定标识。");
stable_id!(EditorToolTableId, "表格的稳定标识。");
stable_id!(EditorToolColumnId, "表格列的稳定标识。");
stable_id!(EditorToolRowId, "表格行的稳定标识。");
stable_id!(EditorToolActionId, "操作按钮的稳定标识。");
