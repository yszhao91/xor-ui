//! 宿主提供给工作台的层级实体摘要。

#[derive(Debug, Clone, PartialEq)]
pub struct EditorEntity {
    pub id: String,
    pub label: String,
    pub parent_id: Option<String>,
    pub tag: String,
    pub actor_class_id: String,
    pub active: bool,
    pub hidden: bool,
    pub locked: bool,
    pub layer: String,
    pub is_folder: bool,
    /// 是否投影到主层级树；隐藏项仍可被视口、关系面板和 Inspector 选择。
    pub hierarchy_visible: bool,
    /// 首次安装分支时的展开策略；后续刷新不得覆盖用户展开选择。
    pub hierarchy_expanded_by_default: bool,
    pub scene_note: String,
    /// 仅供无外部渲染器的 Showcase 使用；真实引擎宿主应保持为 `None`。
    pub preview_frame: Option<(f32, f32, f32, f32)>,
}

impl EditorEntity {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parent_id: None,
            tag: "Untagged".to_string(),
            actor_class_id: "empty".to_string(),
            active: true,
            hidden: false,
            locked: false,
            layer: "Default".to_string(),
            is_folder: false,
            hierarchy_visible: true,
            hierarchy_expanded_by_default: true,
            scene_note: String::new(),
            preview_frame: None,
        }
    }

    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = tag.into();
        self
    }

    pub fn with_hierarchy_state(
        mut self,
        actor_class_id: impl Into<String>,
        active: bool,
        hidden: bool,
        locked: bool,
        layer: impl Into<String>,
        is_folder: bool,
    ) -> Self {
        self.actor_class_id = actor_class_id.into();
        self.active = active;
        self.hidden = hidden;
        self.locked = locked;
        self.layer = layer.into();
        self.is_folder = is_folder;
        self
    }

    pub fn with_scene_note(mut self, scene_note: impl Into<String>) -> Self {
        self.scene_note = scene_note.into();
        self
    }

    pub fn hidden_from_hierarchy(mut self) -> Self {
        self.hierarchy_visible = false;
        self
    }

    /// 只改变第一次展示，不影响层级身份、搜索或作者数据。
    pub fn initially_collapsed(mut self) -> Self {
        self.hierarchy_expanded_by_default = false;
        self
    }

    pub fn with_preview_frame(mut self, frame: (f32, f32, f32, f32)) -> Self {
        self.preview_frame = Some(frame);
        self
    }
}
