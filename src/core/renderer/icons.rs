//! 原渲染器的icons职责，保持原数据与算法合同。

use super::*;

struct ImageSource<'a> {
    pixels: &'a [u8],
    width: u32,
    height: u32,
    mask: bool,
    identity: Option<ImageHandle>,
}

#[cfg(test)]
mod tests;

impl UIRenderContext {
    /// 绘制图标（支持 SVG、图片和 Unicode）
    pub fn draw_icon(
        &mut self,
        icon: &crate::core::icon::IconData,
        pos: Point,
        size: f32,
        color: [f32; 4],
    ) {
        self.draw_identified_icon(icon, pos, size, color, None);
    }

    /// 内置组件只读借用原缓存；图集不存在该内容时仍由原所有者上传。
    pub(crate) fn draw_cached_icon(
        &mut self,
        icon: &crate::core::icon::CachedIconData,
        pos: Point,
        size: f32,
        color: [f32; 4],
    ) {
        self.draw_identified_icon(icon.data(), pos, size, color, icon.image_identity());
    }

    fn draw_identified_icon(
        &mut self,
        icon: &crate::core::icon::IconData,
        pos: Point,
        size: f32,
        color: [f32; 4],
        identity: Option<ImageHandle>,
    ) {
        use crate::core::icon::IconType;

        match &icon.icon_type {
            IconType::Unicode(text) => {
                // Unicode 字符使用文字渲染
                self.draw_text(
                    text,
                    pos,
                    crate::core::theme::TextAlign::Left,
                    crate::core::theme::TextBaseline::Middle,
                    color,
                    size,
                );
            }
            IconType::Svg(_) | IconType::Semantic(_) => {
                // SVG 和图片使用纹理渲染
                // 将图标像素数据渲染为矩形纹理
                self.draw_icon_texture(
                    ImageSource {
                        pixels: &icon.pixels,
                        width: icon.width,
                        height: icon.height,
                        mask: true,
                        identity,
                    },
                    pos,
                    size,
                    color,
                );
            }
            IconType::Image(_) => {
                self.draw_icon_texture(
                    ImageSource {
                        pixels: &icon.pixels,
                        width: icon.width,
                        height: icon.height,
                        mask: false,
                        identity,
                    },
                    pos,
                    size,
                    color,
                );
            }
            IconType::Texture(handle) => {
                let (offset_x, offset_y) = self.get_current_transform();
                self.image_renderer.add_quad(
                    handle.0,
                    Rect::new(pos.x + offset_x, pos.y + offset_y, size, size),
                    color,
                );
            }
        }
    }

    pub fn register_image(
        &mut self,
        pixels: &[u8],
        width: u32,
        height: u32,
    ) -> Option<ImageHandle> {
        self.image_renderer.register(pixels, width, height, false)
    }

    pub fn draw_image(&mut self, handle: ImageHandle, rect: Rect, tint: [f32; 4]) -> bool {
        let (offset_x, offset_y) = self.get_current_transform();
        self.image_renderer.add_quad(
            handle,
            Rect::new(
                rect.x + offset_x,
                rect.y + offset_y,
                rect.width,
                rect.height,
            ),
            tint,
        )
    }

    /// 名称键复用原图像渲染器；文件主题保留原色，操作图标使用主题前景色。
    pub fn draw_icon_key(&mut self, key: &str, pos: Point, size: f32, color: [f32; 4]) -> bool {
        if let Some(icon) = crate::core::SemanticIcon::from_key(key) {
            return self.draw_semantic_icon(icon, pos, size, color);
        }
        match crate::core::icon::IconData::get_or_create_builtin(key, 48) {
            Ok(data) => {
                self.draw_cached_icon(
                    &data,
                    pos,
                    size,
                    if key.starts_with("material:") {
                        [1.0; 4]
                    } else {
                        color
                    },
                );
                true
            }
            Err(_) => false,
        }
    }
    pub fn draw_semantic_icon(
        &mut self,
        icon: crate::core::SemanticIcon,
        pos: Point,
        size: f32,
        color: [f32; 4],
    ) -> bool {
        match crate::core::icon::IconData::shared_semantic(icon, 48) {
            Ok(icon_data) => {
                self.draw_cached_icon(&icon_data, pos, size, color);
                true
            }
            Err(_) => false,
        }
    }

    fn draw_icon_texture(
        &mut self,
        source: ImageSource<'_>,
        pos: Point,
        size: f32,
        tint: [f32; 4],
    ) {
        let ImageSource {
            pixels,
            width,
            height,
            mask,
            identity,
        } = source;
        let (offset_x, offset_y) = self.get_current_transform();
        let source_aspect = width as f32 / height.max(1) as f32;
        let (draw_width, draw_height) = if source_aspect >= 1.0 {
            (size, size / source_aspect)
        } else {
            (size * source_aspect, size)
        };
        let rect = Rect::new(
            pos.x + offset_x + (size - draw_width) * 0.5,
            pos.y + offset_y + (size - draw_height) * 0.5,
            draw_width,
            draw_height,
        );
        if self.is_rect_clipped(rect) {
            return;
        }
        let registered = if let Some(handle) = identity {
            self.image_renderer
                .register_identified(handle, pixels, width, height, mask)
        } else {
            self.image_renderer.register(pixels, width, height, mask)
        };
        if let Some(handle) = registered {
            self.image_renderer.add_quad(handle, rect, tint);
        }
    }
}
