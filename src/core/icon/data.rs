//! SVG 栅格化、图片缩放与进程内图标缓存。

use super::SemanticIcon;
use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use std::path::PathBuf;
use std::sync::Arc;

const FALLBACK_ICON_FILE: &str = "circle-help.svg";

/// 图标类型
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum IconType {
    /// Unicode 字符图标（如 emoji）
    Unicode(String),
    /// SVG 路径或内容
    Svg(String),
    /// 图片路径或 base64
    Image(String),
    Semantic(SemanticIcon),
    /// 已加载的纹理ID
    #[serde(skip)]
    Texture(crate::core::IconHandle),
}

/// 图标数据
#[derive(Debug, Clone)]
pub struct IconData {
    /// 图标类型
    pub icon_type: IconType,
    /// 宽度（像素）
    pub width: u32,
    /// 高度（像素）
    pub height: u32,
    /// RGBA 像素数据
    pub pixels: Vec<u8>,
}

impl IconData {
    pub(super) fn embedded_svg(file_name: &str) -> Option<&'static str> {
        // 自有资源仅在语义目录声明；厂商生成目录保持原内容与回退规则。
        if let Some(svg) = SemanticIcon::local_svg_by_file(file_name) {
            return Some(svg);
        }
        let name = file_name.strip_suffix(".svg").unwrap_or(file_name);
        let icon = crate::general::Icon::from_name(name);
        icon.svg_content()
    }

    fn normalize_svg(svg_content: &str) -> String {
        let trimmed = svg_content.trim();
        let svg = if trimmed.starts_with("<svg")
            || trimmed.starts_with("<!--")
            || trimmed.starts_with("<?xml")
        {
            trimmed.to_string()
        } else {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
                trimmed
            )
        };

        svg.replace("currentColor", "#000000")
    }

    pub fn from_svg(svg_content: &str, size: u32) -> Result<Self, String> {
        // 解析 SVG
        let svg_content = Self::normalize_svg(svg_content);
        let opt = usvg::Options::default();
        let tree = usvg::Tree::from_str(&svg_content, &opt)
            .map_err(|e| format!("Failed to parse SVG: {}", e))?;

        // 创建渲染目标
        let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("Failed to create pixmap")?;

        // 渲染 SVG
        let tree_size = tree.size();
        let scale = (size as f32 / tree_size.width()).min(size as f32 / tree_size.height());
        let tx = (size as f32 - tree_size.width() * scale) * 0.5;
        let ty = (size as f32 - tree_size.height() * scale) * 0.5;
        let transform = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, tx, ty);

        resvg::render(&tree, transform, &mut pixmap.as_mut());

        // 转换为 RGBA
        let pixels = pixmap.data().to_vec();

        Ok(Self {
            icon_type: IconType::Svg(svg_content),
            width: size,
            height: size,
            pixels,
        })
    }

    /// 从图片文件创建图标
    pub fn from_svg_path(path: impl Into<PathBuf>, size: u32) -> Result<Self, String> {
        let path = path.into();
        let svg_content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read SVG {}: {}", path.display(), e))?;
        Self::from_svg(&svg_content, size)
    }

    pub fn from_semantic(icon: SemanticIcon, size: u32) -> Result<Self, String> {
        // 自有来源优先于同名厂商键，不允许资源升级悄悄替换专业图形。
        let svg = icon
            .local_svg()
            .or_else(|| super::product::svg(icon))
            .or_else(|| Self::embedded_svg(icon.file_name()))
            .ok_or_else(|| format!("embedded semantic icon is missing: {}", icon.file_name()));
        match svg.and_then(|svg| Self::from_svg(svg, size)) {
            Ok(mut data) => {
                data.icon_type = IconType::Semantic(icon);
                Ok(data)
            }
            Err(err) if icon != SemanticIcon::Fallback => {
                let fallback_svg = Self::embedded_svg(FALLBACK_ICON_FILE).ok_or_else(|| {
                    format!("embedded fallback icon is missing: {FALLBACK_ICON_FILE}")
                })?;
                let mut data = Self::from_svg(fallback_svg, size)
                    .map_err(|fallback_err| format!("{err}; fallback failed: {fallback_err}"))?;
                data.icon_type = IconType::Semantic(SemanticIcon::Fallback);
                Ok(data)
            }
            Err(err) => Err(err),
        }
    }

    pub fn get_or_create_semantic(icon: SemanticIcon, size: u32) -> Result<Self, String> {
        Self::shared_semantic(icon, size).map(|icon| icon.data().clone())
    }

    pub(crate) fn shared_semantic(
        icon: SemanticIcon,
        size: u32,
    ) -> Result<Arc<super::CachedIconData>, String> {
        let key = format!("semantic:{}:{}", icon.key(), size);
        super::cache::get_or_create(&key, || Self::from_semantic(icon, size))
    }

    pub fn from_image_path(path: &str, size: Option<u32>) -> Result<Self, String> {
        let img = image::open(path).map_err(|e| format!("Failed to load image: {}", e))?;

        Self::from_dynamic_image(img, size)
    }

    /// 从图片数据创建图标
    pub fn from_image_bytes(bytes: &[u8], size: Option<u32>) -> Result<Self, String> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| format!("Failed to load image from bytes: {}", e))?;

        Self::from_dynamic_image(img, size)
    }

    /// 从 DynamicImage 创建图标
    fn from_dynamic_image(img: DynamicImage, size: Option<u32>) -> Result<Self, String> {
        let (width, height) = img.dimensions();

        // 如果指定了大小，进行缩放
        let rgba = if let Some(target_size) = size {
            let scale = (target_size as f32 / width as f32).min(target_size as f32 / height as f32);
            let resized_width = (width as f32 * scale).round().max(1.0) as u32;
            let resized_height = (height as f32 * scale).round().max(1.0) as u32;
            let resized = img
                .resize(
                    resized_width,
                    resized_height,
                    image::imageops::FilterType::Lanczos3,
                )
                .to_rgba8();
            let mut canvas = ImageBuffer::from_pixel(target_size, target_size, Rgba([0, 0, 0, 0]));
            let offset_x = (target_size - resized_width) / 2;
            let offset_y = (target_size - resized_height) / 2;
            for y in 0..resized_height {
                for x in 0..resized_width {
                    canvas.put_pixel(offset_x + x, offset_y + y, *resized.get_pixel(x, y));
                }
            }
            canvas
        } else {
            img.to_rgba8()
        };
        let (width, height) = rgba.dimensions();
        let pixels = rgba.into_raw();

        Ok(Self {
            icon_type: IconType::Image(String::new()),
            width,
            height,
            pixels,
        })
    }

    /// 从 Unicode 字符创建图标（使用字体渲染）
    pub fn from_unicode(text: &str, font_size: f32) -> Result<Self, String> {
        // 这个方法返回一个占位符，实际渲染由文字渲染器处理
        Ok(Self {
            icon_type: IconType::Unicode(text.to_string()),
            width: font_size as u32,
            height: font_size as u32,
            pixels: vec![],
        })
    }

    /// 获取或创建图标（带缓存）
    pub fn get_or_create(
        key: &str,
        creator: impl FnOnce() -> Result<IconData, String>,
    ) -> Result<IconData, String> {
        super::cache::get_or_create(key, creator).map(|icon| icon.data().clone())
    }

    /// 清除缓存
    pub fn clear_cache() {
        super::cache::clear();
    }
}
