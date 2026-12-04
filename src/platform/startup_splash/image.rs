use super::StartupSplashError;
use image::{ImageDecoder, ImageReader, Limits};
use std::io::Cursor;

pub(super) struct Bitmap {
    pub width: i32,
    pub height: i32,
    pub bgra: Vec<u8>,
}

impl Bitmap {
    pub fn decode(bytes: &[u8], maximum_side: u32) -> Result<Self, StartupSplashError> {
        if bytes.len() > 8 * 1024 * 1024 {
            return Err(StartupSplashError::InvalidImage("PNG 超过 8 MiB".into()));
        }
        let mut reader = ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = Limits::default();
        limits.max_image_width = Some(maximum_side);
        limits.max_image_height = Some(maximum_side);
        limits.max_alloc = Some(32 * 1024 * 1024);
        reader.limits(limits);
        let decoder = reader.into_decoder().map_err(image_error)?;
        let (width, height) = decoder.dimensions();
        if width == 0 || height == 0 || width > maximum_side || height > maximum_side {
            return Err(StartupSplashError::InvalidImage("PNG 尺寸超过预算".into()));
        }
        let mut bgra = image::DynamicImage::from_decoder(decoder)
            .map_err(image_error)?
            .into_rgba8()
            .into_raw();
        for pixel in bgra.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Ok(Self {
            width: width as i32,
            height: height as i32,
            bgra,
        })
    }

    /// 在源图上一次合成透明 Logo，避免 GDI 的 32 位位图忽略 alpha。
    pub fn overlay_logo(&mut self, logo: &Self) {
        let scale = self.width as f64 / 960.0;
        let side = (64.0 * scale).round().max(1.0) as i32;
        let origin = (28.0 * scale).round() as i32;
        for y in 0..side {
            for x in 0..side {
                let target_x = origin + x;
                let target_y = origin + y;
                if target_x >= self.width || target_y >= self.height {
                    continue;
                }
                let source_x = x * logo.width / side;
                let source_y = y * logo.height / side;
                let source = ((source_y * logo.width + source_x) * 4) as usize;
                let target = ((target_y * self.width + target_x) * 4) as usize;
                let alpha = u32::from(logo.bgra[source + 3]);
                for channel in 0..3 {
                    self.bgra[target + channel] = ((u32::from(logo.bgra[source + channel]) * alpha
                        + u32::from(self.bgra[target + channel]) * (255 - alpha)
                        + 127)
                        / 255) as u8;
                }
                self.bgra[target + 3] = 255;
            }
        }
    }
}

fn image_error(error: image::ImageError) -> StartupSplashError {
    StartupSplashError::InvalidImage(error.to_string())
}
