//! 编辑器宿主提供的组件、对象模板和面板目录。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorCatalogItem {
    pub id: String,
    pub label: String,
    pub category: String,
    pub description: String,
    pub keywords: Vec<String>,
    pub enabled: bool,
    pub badge: Option<String>,
}

impl EditorCatalogItem {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        category: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            category: category.into(),
            description: String::new(),
            keywords: Vec::new(),
            enabled: true,
            badge: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct EditorComponentCatalog {
    pub revision: u64,
    pub items: Vec<EditorCatalogItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct EditorObjectCatalog {
    pub revision: u64,
    pub items: Vec<EditorCatalogItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorPanelDescriptor {
    pub id: String,
    pub label: String,
    pub category: String,
    pub allow_close: bool,
    pub allow_detach: bool,
}

pub(in crate::editor::workbench) fn reference_component_catalog() -> EditorComponentCatalog {
    let items = [
        (
            "render.mesh_renderer",
            "Mesh Renderer",
            "渲染",
            "网格与材质渲染",
        ),
        (
            "render.material",
            "Material Override",
            "渲染",
            "材质与着色参数",
        ),
        ("render.camera", "Camera", "渲染", "透视与正交相机"),
        ("render.light", "Light", "渲染", "方向、点光源与聚光灯"),
        (
            "physics.rigid_body",
            "Rigid Body",
            "物理",
            "动态、运动学与静态刚体",
        ),
        (
            "physics.box_collider",
            "Box Collider",
            "物理",
            "盒体碰撞形状",
        ),
        (
            "physics.sphere_collider",
            "Sphere Collider",
            "物理",
            "球体碰撞形状",
        ),
        (
            "physics.capsule_collider",
            "Capsule Collider",
            "物理",
            "胶囊碰撞形状",
        ),
        (
            "physics.mesh_collider",
            "Mesh Collider",
            "物理",
            "网格碰撞形状",
        ),
        ("gameplay.script", "Script", "玩法", "Rust/Python 玩法脚本"),
        ("animation.animator", "Animator", "动画", "动画图与状态机"),
        (
            "navigation.agent",
            "Navigation Agent",
            "导航",
            "寻路代理参数",
        ),
        ("audio.source", "Audio Source", "音频", "空间化音频源"),
        (
            "effects.particle",
            "Particle System",
            "特效",
            "粒子发射与模拟",
        ),
        ("world.terrain", "Terrain", "世界", "地形块与材质"),
        ("ui.canvas", "UI Canvas", "界面", "游戏 UI 根画布"),
        (
            "network.identity",
            "Network Identity",
            "网络",
            "复制实体身份",
        ),
    ]
    .into_iter()
    .map(|(id, label, category, description)| {
        EditorCatalogItem::new(id, label, category)
            .description(description)
            .keywords([label, category, description])
    })
    .collect();
    EditorComponentCatalog { revision: 1, items }
}

pub(in crate::editor::workbench) fn reference_object_catalog() -> EditorObjectCatalog {
    let items = [
        ("empty", "Empty Object", "基础", "只包含 Transform 的空对象"),
        ("mesh.cube", "Cube", "3D 对象", "立方体网格"),
        ("mesh.sphere", "Sphere", "3D 对象", "球体网格"),
        ("mesh.plane", "Plane", "3D 对象", "平面网格"),
        ("camera", "Camera", "渲染", "透视相机"),
        ("light.directional", "Directional Light", "灯光", "方向光"),
        ("light.point", "Point Light", "灯光", "点光源"),
        ("light.spot", "Spot Light", "灯光", "聚光灯"),
        ("audio.source", "Audio Source", "音频", "空间音频对象"),
        ("effects.particle", "Particle Emitter", "特效", "粒子发射器"),
    ]
    .into_iter()
    .map(|(id, label, category, description)| {
        EditorCatalogItem::new(id, label, category)
            .description(description)
            .keywords([label, category, description])
    })
    .collect();
    EditorObjectCatalog { revision: 1, items }
}
