//! 图像处理模块 - 支持高性能马赛克和箭头绘制
//!
//! 主要特性：
//! - 优化的马赛克算法，使用区域缓存和预计算
//! - 抗锯齿箭头绘制，支持亚像素精度
//! - 实时预览功能
//! - 线程安全的图像操作

use image::{ImageBuffer, Rgba, open, imageops::FilterType};
use iced::widget::image::Handle as ImageHandle;

mod error;
mod rect;
mod mosaic;
mod drawing;
mod arrow;
mod input_manager;

pub use error::ImageProcessorError;
pub use rect::Rect;
pub use mosaic::{MosaicCache, MosaicProcessor};
pub use arrow::ArrowProcessor;
pub use input_manager::InputManager;

const DISPLAY_MAX_SIZE: u32 = 2048;

/// 主图像处理器结构
#[derive(Clone, Debug)]
pub struct ImageProcessor {
    image_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    original_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    display_buffer: Option<ImageBuffer<Rgba<u8>, Vec<u8>>>,
    display_scale: f32,
    arrows: Vec<((u32, u32), (u32, u32))>,
    mosaic_cache: Option<MosaicCache>,
    arrow_width: f32,
}

impl ImageProcessor {
    /// 创建指定尺寸的新图像处理器
    pub fn new(width: u32, height: u32) -> Self {
        if width == 0 || height == 0 {
            panic!("图像尺寸不能为0");
        }

        let image_buffer = ImageBuffer::from_pixel(width, height, Rgba([255, 255, 255, 255]));
        let original_buffer = image_buffer.clone();
        let (display_buffer, display_scale) = Self::create_display_buffer(&image_buffer);

        Self {
            image_buffer,
            original_buffer,
            display_buffer: Some(display_buffer),
            display_scale,
            arrows: Vec::new(),
            mosaic_cache: None,
            arrow_width: 6.0,
        }
    }

    /// 从文件路径加载图像
    pub fn load_from_path(path: &str) -> Result<Self, ImageProcessorError> {
        let img = open(path)
            .map_err(|e| ImageProcessorError::LoadError(e.to_string()))?;

        let image_buffer = img.to_rgba8();
        let original_buffer = image_buffer.clone();

        if image_buffer.width() == 0 || image_buffer.height() == 0 {
            return Err(ImageProcessorError::InvalidDimensions(
                image_buffer.width(),
                image_buffer.height()
            ));
        }

        let (display_buffer, display_scale) = Self::create_display_buffer(&image_buffer);

        Ok(Self {
            image_buffer,
            original_buffer,
            display_buffer: Some(display_buffer),
            display_scale,
            arrows: Vec::new(),
            mosaic_cache: None,
            arrow_width: 6.0,
        })
    }

    /// 应用马赛克笔刷到指定路径
    pub fn apply_brush_mosaic(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32) {
        if path.is_empty() || intensity <= 0.0 {
            return;
        }

        // 参数边界检查
        let radius = radius.clamp(1, 50);
        let intensity = intensity.clamp(0.0, 1.0);
        let block_size = MosaicProcessor::calculate_block_size(intensity);

        // 获取图像尺寸
        let (width, height) = self.dimensions();

        // 预计算所有路径点的最大影响区域
        let mut total_affected = Rect::new(width, height, 0, 0);
        for &(x, y) in path {
            if x < width && y < height {
                let rect = MosaicProcessor::calculate_affected_rect(x, y, radius, width, height);
                total_affected = MosaicProcessor::union_rects(&total_affected, &rect);
            }
        }

        // 如果有有效的区域，应用马赛克
        if total_affected.width > 0 && total_affected.height > 0 {
            // 创建缓存以提高性能
            let mut cache = MosaicCache::new(total_affected, block_size);
            MosaicProcessor::fill_mosaic_cache(&mut cache, &self.image_buffer, width, height);

            MosaicProcessor::apply_mosaic_path_optimized(
                &mut self.image_buffer,
                &cache,
                path,
                radius,
                intensity,
                width,
                height
            );

            self.mosaic_cache = Some(cache);
            self.refresh_display_buffer();
        }
    }

    /// 设置箭头宽度 (1-20px)
    pub fn set_arrow_width(&mut self, width: f32) {
        self.arrow_width = width.clamp(1.0, 20.0);
        self.redraw_all_arrows();
    }

    /// 重绘所有箭头
    fn redraw_all_arrows(&mut self) {
        // 恢复原始图像
        self.image_buffer = self.original_buffer.clone();

        // 克隆箭头列表以避免借用检查器错误
        let arrows = self.arrows.clone();

        // 绘制所有箭头
        for (start, end) in arrows {
            ArrowProcessor::draw_arrow_to_image_internal(&mut self.image_buffer, start, end, self.arrow_width);
        }
    }

    /// 添加箭头
    pub fn add_arrow(&mut self, start: (u32, u32), end: (u32, u32)) {
        self.arrows.push((start, end));
        ArrowProcessor::draw_arrow_to_image_internal(&mut self.image_buffer, start, end, self.arrow_width);
        self.refresh_display_buffer();
    }

    /// 检查是否有箭头
    pub fn has_arrow(&self) -> bool {
        !self.arrows.is_empty()
    }

    /// 获取带箭头的预览图像
    pub fn get_preview_with_arrow(&self, start: (u32, u32), end: (u32, u32)) -> ImageHandle {
        let preview = ArrowProcessor::get_preview_with_arrow(
            &self.image_buffer,
            start,
            end,
            self.arrow_width,
        );

        let (width, height) = (preview.width(), preview.height());

        if width == 0 || height == 0 {
            return ImageHandle::from_pixels(1, 1, vec![255, 255, 255, 255]);
        }

        let raw_data = preview.into_raw();
        let expected_len = (width * height * 4) as usize;

        if raw_data.len() != expected_len {
            let placeholder = vec![255; expected_len];
            ImageHandle::from_pixels(width, height, placeholder)
        } else {
            ImageHandle::from_pixels(width, height, raw_data)
        }
    }

    pub fn get_preview_with_crop(&self, start: (u32, u32), end: (u32, u32)) -> ImageHandle {
        let mut buffer = if let Some(ref display_buffer) = self.display_buffer {
            display_buffer.clone()
        } else {
            self.image_buffer.clone()
        };

        let scale = self.display_scale;
        
        // Convert coordinates to display space
        let x1 = (start.0 as f32 * scale) as u32;
        let y1 = (start.1 as f32 * scale) as u32;
        let x2 = (end.0 as f32 * scale) as u32;
        let y2 = (end.1 as f32 * scale) as u32;
        
        let start_x = x1.min(x2);
        let start_y = y1.min(y2);
        let end_x = x1.max(x2);
        let end_y = y1.max(y2);
        
        let width = buffer.width();
        let height = buffer.height();
        
        // Apply mask to non-selected area
        for y in 0..height {
            for x in 0..width {
                if x < start_x || x > end_x || y < start_y || y > end_y {
                    let pixel = buffer.get_pixel_mut(x, y);
                    let Rgba([r, g, b, a]) = *pixel;
                    // Darken the pixel (50% brightness)
                    *pixel = Rgba([r / 3, g / 3, b / 3, a]);
                }
            }
        }
        
        let color = Rgba([0, 255, 0, 255]); // Green
        
        // Simple line drawing
        for x in start_x..=end_x {
            if x < width {
                if start_y < height { buffer.put_pixel(x, start_y, color); }
                if end_y < height { buffer.put_pixel(x, end_y, color); }
                // Thicker lines
                if start_y > 0 && start_y - 1 < height { buffer.put_pixel(x, start_y - 1, color); }
                if end_y + 1 < height { buffer.put_pixel(x, end_y + 1, color); }
            }
        }
        
        for y in start_y..=end_y {
            if y < height {
                if start_x < width { buffer.put_pixel(start_x, y, color); }
                if end_x < width { buffer.put_pixel(end_x, y, color); }
                // Thicker lines
                if start_x > 0 && start_x - 1 < width { buffer.put_pixel(start_x - 1, y, color); }
                if end_x + 1 < width { buffer.put_pixel(end_x + 1, y, color); }
            }
        }
        
        let (w, h) = (buffer.width(), buffer.height());
        ImageHandle::from_pixels(w, h, buffer.into_raw())
    }

    pub fn clear_arrow(&mut self) {
        self.arrows.clear();
        self.image_buffer = self.original_buffer.clone();
        self.refresh_display_buffer();
    }

    /// 裁剪图像
    pub fn crop(&mut self, x: u32, y: u32, width: u32, height: u32) {
        use image::imageops::crop;
        
        let cropped_image = crop(&mut self.image_buffer, x, y, width, height).to_image();
        let cropped_original = crop(&mut self.original_buffer, x, y, width, height).to_image();
        
        self.image_buffer = cropped_image;
        self.original_buffer = cropped_original;
        
        // 裁剪后需要清空箭头，因为坐标系变了
        self.arrows.clear();
        self.mosaic_cache = None;
        
        // 更新显示缓冲区
        let (display_buffer, display_scale) = Self::create_display_buffer(&self.image_buffer);
        self.display_buffer = Some(display_buffer);
        self.display_scale = display_scale;
    }

    pub fn reset_to_original(&mut self) {
        self.image_buffer = self.original_buffer.clone();
        self.arrows.clear();
        self.mosaic_cache = None;
        self.refresh_display_buffer();
    }

    /// 保存到文件
    pub fn save_to_path(&self, path: &str) -> Result<(), ImageProcessorError> {
        self.image_buffer.save(path)
            .map_err(|e| ImageProcessorError::SaveError(e.to_string()))
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.image_buffer.width(), self.image_buffer.height())
    }

    pub fn display_dimensions(&self) -> (u32, u32) {
        if let Some(ref display_buffer) = self.display_buffer {
            (display_buffer.width(), display_buffer.height())
        } else {
            self.dimensions()
        }
    }

    pub fn display_scale(&self) -> f32 {
        self.display_scale
    }

    fn create_display_buffer(image_buffer: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> (ImageBuffer<Rgba<u8>, Vec<u8>>, f32) {
        let (width, height) = (image_buffer.width(), image_buffer.height());

        let max_dim = width.max(height);

        if max_dim > DISPLAY_MAX_SIZE {
            let scale = DISPLAY_MAX_SIZE as f32 / max_dim as f32;
            let new_width = (width as f32 * scale) as u32;
            let new_height = (height as f32 * scale) as u32;

            log::info!("缩放图片用于显示: {}x{} -> {}x{} (缩放比例: {:.2})",
                      width, height, new_width, new_height, scale);

            let resized = image::imageops::resize(
                image_buffer,
                new_width,
                new_height,
                FilterType::Lanczos3
            );

            (resized, scale)
        } else {
            (image_buffer.clone(), 1.0)
        }
    }

    fn refresh_display_buffer(&mut self) {
        let (display_buffer, display_scale) = Self::create_display_buffer(&self.image_buffer);
        self.display_buffer = Some(display_buffer);
        self.display_scale = display_scale;
    }

    pub fn to_image_handle(&self) -> ImageHandle {
        if let Some(ref display_buffer) = self.display_buffer {
            let (width, height) = (display_buffer.width(), display_buffer.height());

            if width == 0 || height == 0 {
                return ImageHandle::from_pixels(1, 1, vec![255, 255, 255, 255]);
            }

            let raw_data = display_buffer.clone().into_raw();

            let expected_len = (width * height * 4) as usize;
            if raw_data.len() != expected_len {
                log::error!("图像数据长度不匹配: 预期 {}, 实际 {}", expected_len, raw_data.len());
                let placeholder = vec![255; expected_len];
                ImageHandle::from_pixels(width, height, placeholder)
            } else {
                ImageHandle::from_pixels(width, height, raw_data)
            }
        } else {
            let (width, height) = self.dimensions();

            if width == 0 || height == 0 {
                return ImageHandle::from_pixels(1, 1, vec![255, 255, 255, 255]);
            }

            let raw_data = self.image_buffer.clone().into_raw();

            let expected_len = (width * height * 4) as usize;
            if raw_data.len() != expected_len {
                log::error!("图像数据长度不匹配: 预期 {}, 实际 {}", expected_len, raw_data.len());
                let placeholder = vec![255; expected_len];
                ImageHandle::from_pixels(width, height, placeholder)
            } else {
                ImageHandle::from_pixels(width, height, raw_data)
            }
        }
    }
}

// 为测试提供公共getter
impl ImageProcessor {
    /// 获取当前图像缓冲区（测试用）
    #[cfg(test)]
    pub fn image_buffer(&self) -> &ImageBuffer<Rgba<u8>, Vec<u8>> {
        &self.image_buffer
    }

    /// 获取箭头列表（测试用）
    #[cfg(test)]
    pub fn arrows(&self) -> &[((u32, u32), (u32, u32))] {
        &self.arrows
    }
}
