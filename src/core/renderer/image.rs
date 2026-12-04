//! 原渲染器的image职责，保持原数据与算法合同。

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageHandle(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IconHandle(pub ImageHandle);

#[derive(Debug, Clone, Copy)]
pub(super) struct ImageAtlasEntry {
    pub(super) uv: [f32; 4],
    pub(super) width: u32,
    pub(super) height: u32,
}

#[derive(Debug)]
pub struct ImageRenderContext {
    pub data: TextRenderData,
    pub texture: Option<Arc<wgpu::Texture>>,
    pub view: Option<Arc<wgpu::TextureView>>,
    pub sampler: Option<Arc<wgpu::Sampler>>,
    pub(super) entries: HashMap<ImageHandle, ImageAtlasEntry>,
    pub(super) device: Option<Arc<Device>>,
    pub(super) queue: Option<Arc<Queue>>,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) next_x: u32,
    pub(super) next_y: u32,
    pub(super) row_height: u32,
}

impl Default for ImageRenderContext {
    fn default() -> Self {
        Self {
            data: TextRenderData::new(),
            texture: None,
            view: None,
            sampler: None,
            entries: HashMap::new(),
            device: None,
            queue: None,
            width: 4096,
            height: 4096,
            next_x: 0,
            next_y: 0,
            row_height: 0,
        }
    }
}

impl ImageRenderContext {
    pub(super) fn new(device: Arc<Device>, queue: Arc<Queue>) -> Self {
        let mut context = Self::default();
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Xor UI image atlas"),
            size: Extent3d {
                width: context.width,
                height: context.height,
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
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Xor UI image atlas sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        context.texture = Some(Arc::new(texture));
        context.view = Some(Arc::new(view));
        context.sampler = Some(Arc::new(sampler));
        context.device = Some(device);
        context.queue = Some(queue);
        context
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn register(
        &mut self,
        pixels: &[u8],
        width: u32,
        height: u32,
        mask: bool,
    ) -> Option<ImageHandle> {
        let handle = Self::content_identity(pixels, width, height, mask)?;
        self.register_identified(handle, pixels, width, height, mask)
    }

    pub(crate) fn content_identity(
        pixels: &[u8],
        width: u32,
        height: u32,
        mask: bool,
    ) -> Option<ImageHandle> {
        let bytes = width.checked_mul(height)?.checked_mul(4)? as usize;
        if width == 0 || height == 0 || pixels.len() != bytes {
            return None;
        }
        let mut hasher = DefaultHasher::new();
        width.hash(&mut hasher);
        height.hash(&mut hasher);
        mask.hash(&mut hasher);
        pixels.hash(&mut hasher);
        Some(ImageHandle(hasher.finish()))
    }

    // 仅接受原不可变图标缓存生成的内容身份；动态/可修改像素仍走register重新散列。
    pub(super) fn register_identified(
        &mut self,
        handle: ImageHandle,
        pixels: &[u8],
        width: u32,
        height: u32,
        mask: bool,
    ) -> Option<ImageHandle> {
        if self.entries.contains_key(&handle) {
            return Some(handle);
        }

        const PADDING: u32 = 2;
        if self.next_x + width + PADDING > self.width {
            self.next_x = 0;
            self.next_y += self.row_height + PADDING;
            self.row_height = 0;
        }
        if self.next_y + height + PADDING > self.height {
            self.entries.clear();
            self.next_x = 0;
            self.next_y = 0;
            self.row_height = 0;
        }

        if let (Some(texture), Some(queue)) = (&self.texture, &self.queue) {
            let mode = if mask {
                super::texture_upload::RgbaUploadMode::AlphaMask
            } else {
                super::texture_upload::RgbaUploadMode::Preserve
            };
            super::texture_upload::write_rgba_region(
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
                mode,
            );
        }
        let entry = ImageAtlasEntry {
            uv: [
                self.next_x as f32 / self.width as f32,
                self.next_y as f32 / self.height as f32,
                width as f32 / self.width as f32,
                height as f32 / self.height as f32,
            ],
            width,
            height,
        };
        self.entries.insert(handle, entry);
        self.next_x += width + PADDING;
        self.row_height = self.row_height.max(height);
        Some(handle)
    }

    pub(super) fn add_quad(&mut self, handle: ImageHandle, rect: Rect, tint: [f32; 4]) -> bool {
        let Some(entry) = self.entries.get(&handle).copied() else {
            return false;
        };
        let base = self.data.vertices.len() as u32;
        let [u, v, width, height] = entry.uv;
        let _source_size = (entry.width, entry.height);
        self.data.vertices.extend_from_slice(&[
            TextVertex {
                position: [rect.x, rect.y],
                color: tint,
                uv: [u, v],
                content: 1.0,
            },
            TextVertex {
                position: [rect.right(), rect.y],
                color: tint,
                uv: [u + width, v],
                content: 1.0,
            },
            TextVertex {
                position: [rect.right(), rect.bottom()],
                color: tint,
                uv: [u + width, v + height],
                content: 1.0,
            },
            TextVertex {
                position: [rect.x, rect.bottom()],
                color: tint,
                uv: [u, v + height],
                content: 1.0,
            },
        ]);
        self.data
            .indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        true
    }
}
