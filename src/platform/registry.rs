use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Display, Formatter};

/// 通用组件的功能域。应用专用组件也必须归入一个通用交互域。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ComponentCategory {
    Foundation,
    Layout,
    Action,
    Navigation,
    DataEntry,
    DataDisplay,
    Feedback,
    Visualization,
    Workbench,
}

/// 组件在组合体系中的职责，而不是具体产品用途。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ComponentRole {
    Primitive,
    Composite,
    Infrastructure,
}

/// 公共 API 稳定性。实验组件不得被应用误认为长期兼容契约。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ComponentStability {
    Stable,
    Experimental,
}

/// 可被能力发现、自动化和质量门禁查询的交互能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ComponentCapability {
    Pointer,
    Keyboard,
    Focus,
    TextInput,
    Overlay,
    DragDrop,
    Scroll,
    Virtualization,
    DataBinding,
    Canvas,
    Localization,
}

/// 组件能力描述。ID 使用稳定命名空间，例如 `xor-ui.button`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDescriptor {
    pub id: String,
    pub type_name: String,
    pub category: ComponentCategory,
    pub role: ComponentRole,
    pub stability: ComponentStability,
    pub capabilities: Vec<ComponentCapability>,
}

impl ComponentDescriptor {
    pub fn new(
        id: impl Into<String>,
        type_name: impl Into<String>,
        category: ComponentCategory,
        role: ComponentRole,
        stability: ComponentStability,
        capabilities: impl IntoIterator<Item = ComponentCapability>,
    ) -> Self {
        let mut capabilities = capabilities.into_iter().collect::<Vec<_>>();
        capabilities.sort_unstable();
        capabilities.dedup();
        Self {
            id: id.into(),
            type_name: type_name.into(),
            category,
            role,
            stability,
            capabilities,
        }
    }

    pub fn supports(&self, capability: ComponentCapability) -> bool {
        self.capabilities.binary_search(&capability).is_ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentRegistryError {
    EmptyId,
    DuplicateId(String),
}

impl Display for ComponentRegistryError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyId => formatter.write_str("组件 ID 不能为空"),
            Self::DuplicateId(id) => write!(formatter, "组件 ID 已注册: {id}"),
        }
    }
}

impl Error for ComponentRegistryError {}

/// UI 平台和应用共享的组件能力目录。
///
/// 注册表不构造组件，也不保存应用状态。应用和插件在自己的装配层登记组件，
/// 供命令发现、AI、文档和质量门禁查询。
#[derive(Debug, Clone, Default)]
pub struct ComponentRegistry {
    descriptors: BTreeMap<String, ComponentDescriptor>,
}

impl ComponentRegistry {
    pub fn with_builtins() -> Self {
        let descriptors = builtin_component_descriptors()
            .into_iter()
            .map(|descriptor| (descriptor.id.clone(), descriptor))
            .collect();
        Self { descriptors }
    }

    pub fn register(
        &mut self,
        descriptor: ComponentDescriptor,
    ) -> Result<(), ComponentRegistryError> {
        if descriptor.id.trim().is_empty() {
            return Err(ComponentRegistryError::EmptyId);
        }
        if self.descriptors.contains_key(&descriptor.id) {
            return Err(ComponentRegistryError::DuplicateId(descriptor.id));
        }
        self.descriptors.insert(descriptor.id.clone(), descriptor);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&ComponentDescriptor> {
        self.descriptors.get(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &ComponentDescriptor> {
        self.descriptors.values()
    }

    pub fn by_category(
        &self,
        category: ComponentCategory,
    ) -> impl Iterator<Item = &ComponentDescriptor> {
        self.iter()
            .filter(move |descriptor| descriptor.category == category)
    }

    pub fn supporting(
        &self,
        capability: ComponentCapability,
    ) -> impl Iterator<Item = &ComponentDescriptor> {
        self.iter()
            .filter(move |descriptor| descriptor.supports(capability))
    }
}

mod builtin;
pub use builtin::builtin_component_descriptors;
