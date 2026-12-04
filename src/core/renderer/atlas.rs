//! 原单字形图集容量管理；扩容保留本帧字形和已提交 UV，不中途清空纹理。

use super::*;

impl TextRenderContext {
    /// 容量超出真实设备限制时可读取明确原因；既有文字和图集仍保留。
    pub fn atlas_capacity_error(&self) -> Option<&str> {
        self.atlas_capacity_error.as_deref()
    }

    fn grow_atlas(&mut self, required_width: u32, required_height: u32) -> bool {
        if required_width <= self.texture_width && required_height <= self.texture_height {
            return true;
        }
        let Some(device) = self.device.as_ref() else {
            return false;
        };
        let limit = device.limits().max_texture_dimension_2d;
        if required_width > limit || required_height > limit {
            let error = format!(
                "UI 字形图集需要 {required_width}×{required_height}，设备单纹理上限 {limit}；保留既有字形"
            );
            if self.atlas_capacity_error.as_ref() != Some(&error) {
                log::error!("{error}");
            }
            self.atlas_capacity_error = Some(error);
            return false;
        }
        let (Some(queue), Some(old)) = (self.queue.as_ref(), self.font_texture.as_ref()) else {
            return false;
        };
        let new_width = atlas_dimension(self.texture_width, required_width, limit);
        let new_height = atlas_dimension(self.texture_height, required_height, limit);
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Font Texture"),
            size: Extent3d {
                width: new_width,
                height: new_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        // 同一 Queue 先提交旧像素复制，再上传新字形；GPU 不会读到被重置的旧槽。
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("UI atlas capacity growth"),
        });
        encoder.copy_texture_to_texture(
            old.as_image_copy(),
            texture.as_image_copy(),
            Extent3d {
                width: self.texture_width,
                height: self.texture_height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        let factors = [
            self.texture_width as f32 / new_width as f32,
            self.texture_height as f32 / new_height as f32,
        ];
        for glyph in self.glyph_cache.values_mut() {
            glyph.uv[0] *= factors[0];
            glyph.uv[2] *= factors[0];
            glyph.uv[1] *= factors[1];
            glyph.uv[3] *= factors[1];
        }
        for vertex in &mut self.data.vertices {
            vertex.uv[0] *= factors[0];
            vertex.uv[1] *= factors[1];
        }
        // 生产后端每帧由此 view 建立 bind group，无第二份图集所有者。
        self.font_view = Some(Arc::new(
            texture.create_view(&wgpu::TextureViewDescriptor::default()),
        ));
        self.font_texture = Some(Arc::new(texture));
        self.texture_width = new_width;
        self.texture_height = new_height;
        true
    }

    pub(super) fn cache_glyph(&mut self, queue: &Queue, glyph: GlyphUpload<'_>) {
        let GlyphUpload {
            key,
            pixels,
            width,
            height,
            offset_x,
            offset_y,
            is_color,
        } = glyph;
        if width == 0
            || height == 0
            || pixels.len() != (width.saturating_mul(height).saturating_mul(4)) as usize
        {
            return;
        }

        if self.glyph_cache.contains_key(&key) {
            return;
        }

        let padding = 2u32;
        let required_width = width.saturating_add(padding);
        if !self.grow_atlas(required_width, self.texture_height) {
            return;
        }
        let (mut x, mut y) = if self.next_x.saturating_add(required_width) > self.texture_width {
            (
                0,
                self.next_y
                    .saturating_add(self.line_height)
                    .saturating_add(padding),
            )
        } else {
            (self.next_x, self.next_y)
        };
        // 高度已到设备上限时，可在原末行向右扩容；不误把窄图集当成设备已满。
        if let Some(device) = self.device.as_ref() {
            let limit = device.limits().max_texture_dimension_2d;
            let appended_right = self.next_x.saturating_add(required_width);
            if y.saturating_add(height).saturating_add(padding) > limit
                && appended_right <= limit
                && appended_right > self.texture_width
                && self.grow_atlas(appended_right, self.texture_height)
            {
                x = self.next_x;
                y = self.next_y;
            }
        }
        if !self.grow_atlas(
            self.texture_width,
            y.saturating_add(height).saturating_add(padding),
        ) {
            return;
        }
        if y != self.next_y {
            self.line_height = 0;
        }
        self.next_x = x;
        self.next_y = y;
        self.line_height = self.line_height.max(height);

        if let Some(ref texture) = self.font_texture {
            crate::core::texture_upload::write_rgba_region(
                queue,
                texture,
                wgpu::Origin3d {
                    x: self.next_x,
                    y: self.next_y,
                    z: 0,
                },
                width,
                height,
                pixels,
                crate::core::texture_upload::RgbaUploadMode::Preserve,
            );
        }

        let uv_x = self.next_x as f32 / self.texture_width as f32;
        let uv_y = self.next_y as f32 / self.texture_height as f32;
        let uv_w = width as f32 / self.texture_width as f32;
        let uv_h = height as f32 / self.texture_height as f32;

        let glyph_info = GlyphInfo {
            uv: [uv_x, uv_y, uv_w, uv_h],
            offset_x: offset_x as f32,
            offset_y: offset_y as f32,
            width: width as f32,
            height: height as f32,
            is_color,
        };

        self.glyph_cache.insert(key, glyph_info);
        self.next_x += width + padding;
    }

    pub(super) fn ensure_glyph_cached(&mut self, shaped: &ShapedGlyph) {
        if self.glyph_cache.contains_key(&shaped.cache_key) {
            return;
        }

        let Some(font_system) = self.font_system.as_ref().cloned() else {
            return;
        };
        let Some(queue) = self.queue.as_ref().cloned() else {
            return;
        };

        if let Some(glyph) = font_system.rasterize(shaped) {
            self.cache_glyph(
                &queue,
                GlyphUpload {
                    key: shaped.cache_key,
                    pixels: &glyph.pixels,
                    width: glyph.width,
                    height: glyph.height,
                    offset_x: glyph.offset_x,
                    offset_y: glyph.offset_y,
                    is_color: glyph.is_color,
                },
            );
        }
    }
}

fn atlas_dimension(current: u32, required: u32, limit: u32) -> u32 {
    let mut dimension = current.max(1);
    while dimension < required {
        dimension = dimension.saturating_mul(2).min(limit);
    }
    dimension
}
