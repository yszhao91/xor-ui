//! 页脚通过原Runtime与原Input验证手势、组合输入及取消；不调用提交私有入口。
use super::*;
use crate::{ComponentId, EditCommand, EditorSettingField, EditorSettingsSection, ImeEvent};
use crate::{Input, KeyCode, Point, TextEvent, Theme, UiRuntime};

mod fixture;
mod ime;
mod pointer;
use fixture::*;

mod hover_lifecycle_tests;
