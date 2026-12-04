//! UI 图集的 RGBA 上传原语。
//!
//! 图像与字形拥有独立缓存生命周期，但必须共享同一套 wgpu 行对齐规则。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RgbaUploadMode {
    Preserve,
    AlphaMask,
}

struct PackedRgbaRows {
    bytes: Vec<u8>,
    bytes_per_row: u32,
}

pub(super) fn write_rgba_region(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    origin: wgpu::Origin3d,
    width: u32,
    height: u32,
    pixels: &[u8],
    mode: RgbaUploadMode,
) -> bool {
    let Some(upload) = pack_aligned_rgba_rows(width, height, pixels, mode) else {
        return false;
    };

    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin,
            aspect: wgpu::TextureAspect::All,
        },
        &upload.bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(upload.bytes_per_row),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    true
}

fn pack_aligned_rgba_rows(
    width: u32,
    height: u32,
    pixels: &[u8],
    mode: RgbaUploadMode,
) -> Option<PackedRgbaRows> {
    let source_stride = width.checked_mul(4)?;
    let expected_len = source_stride.checked_mul(height)? as usize;
    if width == 0 || height == 0 || pixels.len() != expected_len {
        return None;
    }

    let alignment = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let bytes_per_row = source_stride.div_ceil(alignment).checked_mul(alignment)?;
    let mut bytes = vec![0; bytes_per_row.checked_mul(height)? as usize];

    for row in 0..height as usize {
        let source_start = row * source_stride as usize;
        let target_start = row * bytes_per_row as usize;
        let target = &mut bytes[target_start..target_start + source_stride as usize];
        target.copy_from_slice(&pixels[source_start..source_start + source_stride as usize]);
        if mode == RgbaUploadMode::AlphaMask {
            for pixel in target.as_chunks_mut::<4>().0 {
                pixel[..3].fill(255);
            }
        }
    }

    Some(PackedRgbaRows {
        bytes,
        bytes_per_row,
    })
}

#[cfg(test)]
mod tests {
    use super::{RgbaUploadMode, pack_aligned_rgba_rows};

    #[test]
    fn row_packing_obeys_wgpu_alignment_boundaries() {
        for width in [1, 64, 65] {
            let pixels = vec![17; width * 4 * 2];
            let packed = pack_aligned_rgba_rows(width as u32, 2, &pixels, RgbaUploadMode::Preserve)
                .expect("合法 RGBA 数据应可打包");

            assert_eq!(packed.bytes_per_row % 256, 0);
            assert_eq!(packed.bytes.len(), packed.bytes_per_row as usize * 2);
            assert_eq!(&packed.bytes[..width * 4], &pixels[..width * 4]);
            let second_row = packed.bytes_per_row as usize;
            assert_eq!(
                &packed.bytes[second_row..second_row + width * 4],
                &pixels[width * 4..]
            );
        }
    }

    #[test]
    fn alpha_mask_preserves_alpha_and_replaces_rgb() {
        let packed =
            pack_aligned_rgba_rows(2, 1, &[1, 2, 3, 0, 4, 5, 6, 127], RgbaUploadMode::AlphaMask)
                .expect("合法蒙版应可打包");

        assert_eq!(&packed.bytes[..8], &[255, 255, 255, 0, 255, 255, 255, 127]);
    }

    #[test]
    fn invalid_rgba_shape_is_rejected() {
        assert!(pack_aligned_rgba_rows(0, 1, &[], RgbaUploadMode::Preserve).is_none());
        assert!(pack_aligned_rgba_rows(1, 1, &[0; 3], RgbaUploadMode::Preserve).is_none());
    }
}
