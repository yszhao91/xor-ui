//! 资源卡片的数据合同；类型与视觉身份一一对应。
use crate::core::SemanticIcon;
use std::collections::HashMap;
use std::sync::Arc;
/// 资源卡片的类型语义；已发布枚举身份保持原有顺序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AssetType {
    All,
    Image,
    Audio,
    Video,
    Model,
    Script,
    /// 新类型追加于已发布身份之后，不借用图片或视频分类。
    Material,
    Prefab,
    Animation,
    Scene,
    Data,
}

impl AssetType {
    /// 没有真实缩略图时使用对象类型图标，不以文字缩写模拟预览。
    pub fn icon(self) -> SemanticIcon {
        match self {
            Self::All => SemanticIcon::NewFile,
            Self::Image => SemanticIcon::Texture,
            Self::Audio => SemanticIcon::Audio,
            Self::Video => SemanticIcon::Video,
            Self::Model => SemanticIcon::Mesh,
            Self::Script => SemanticIcon::Script,
            Self::Material => SemanticIcon::Material,
            Self::Prefab => SemanticIcon::Prefab,
            Self::Animation => SemanticIcon::Animation,
            Self::Scene => SemanticIcon::Scene,
            Self::Data => SemanticIcon::Data,
        }
    }

    /// 用户可见资源类型名称随工作台语言切换。
    pub fn display_name(self) -> String {
        crate::t(match self {
            Self::All => "asset.kind.other",
            Self::Image => "asset.kind.image",
            Self::Audio => "asset.kind.audio",
            Self::Video => "asset.kind.video",
            Self::Model => "asset.kind.model",
            Self::Script => "asset.kind.script",
            Self::Material => "asset.kind.material",
            Self::Prefab => "asset.kind.prefab",
            Self::Animation => "asset.kind.animation",
            Self::Scene => "asset.kind.scene",
            Self::Data => "asset.kind.data",
        })
    }

    pub(crate) fn color(self) -> [f32; 4] {
        match self {
            Self::All | Self::Data => [0.42, 0.46, 0.54, 1.0],
            Self::Image => [0.10, 0.50, 0.92, 1.0],
            Self::Audio => [0.50, 0.32, 0.82, 1.0],
            Self::Video | Self::Animation => [0.90, 0.32, 0.24, 1.0],
            Self::Model => [0.12, 0.62, 0.42, 1.0],
            Self::Script => [0.18, 0.22, 0.28, 1.0],
            Self::Material => [0.75, 0.45, 0.12, 1.0],
            Self::Prefab | Self::Scene => [0.25, 0.43, 0.85, 1.0],
        }
    }
}

/// 已由宿主解码的 RGBA8 预览，UI 只负责上传与绘制。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetPreview {
    pub rgba8: Arc<[u8]>,
    pub width: u32,
    pub height: u32,
}

impl AssetPreview {
    /// 校验宿主 RGBA8 像素数量后构造真实预览。
    pub fn new(rgba8: Arc<[u8]>, width: u32, height: u32) -> Option<Self> {
        let expected = width as usize * height as usize * 4;
        (width > 0 && height > 0 && rgba8.len() == expected).then_some(Self {
            rgba8,
            width,
            height,
        })
    }
}

/// 资源条目及宿主提供的预览元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetItem {
    /// 唯一标识
    pub id: String,
    /// 资源名称
    pub name: String,
    /// 资源路径
    pub path: String,
    /// 资源类型
    pub asset_type: AssetType,
    /// 缩略图路径（可选）
    pub thumbnail: Option<String>,
    /// 宿主提供的真实预览像素。
    pub preview: Option<AssetPreview>,
    /// 资源大小（字节）
    pub size: u64,
    /// 修改时间
    pub modified: u64,
    /// 元数据
    pub metadata: HashMap<String, String>,
}

impl AssetItem {
    /// 创建新的资源项
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        path: impl Into<String>,
        asset_type: AssetType,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            path: path.into(),
            asset_type,
            thumbnail: None,
            preview: None,
            size: 0,
            modified: 0,
            metadata: HashMap::new(),
        }
    }

    /// 设置缩略图
    pub fn with_thumbnail(mut self, thumbnail: impl Into<String>) -> Self {
        self.thumbnail = Some(thumbnail.into());
        self
    }

    /// 绑定已经校验的真实预览，不以类型图标代替像素内容。
    pub fn with_preview(mut self, preview: AssetPreview) -> Self {
        self.preview = Some(preview);
        self
    }

    /// 获取资源大小的可读字符串
    pub fn size_display(&self) -> String {
        if self.size < 1024 {
            format!("{} B", self.size)
        } else if self.size < 1024 * 1024 {
            format!("{:.1} KB", self.size as f64 / 1024.0)
        } else if self.size < 1024 * 1024 * 1024 {
            format!("{:.1} MB", self.size as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.1} GB", self.size as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }
}
