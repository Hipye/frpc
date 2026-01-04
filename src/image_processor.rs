//! 图像处理模块 - 支持高性能马赛克和箭头绘制
//! 
//! 主要特性：
//! - 优化的马赛克算法，使用区域缓存和预计算
//! - 抗锯齿箭头绘制，支持亚像素精度
//! - 实时预览功能
//! - 线程安全的图像操作

use image::{ImageBuffer, Rgba, RgbaImage, open, imageops::FilterType};
use iced::widget::image::Handle as ImageHandle;
use thiserror::Error;
use rayon::prelude::*;
use std::sync::{Arc, Mutex};

const MULTI_THREAD_THRESHOLD: u32 = 1_000_000;
const DISPLAY_MAX_SIZE: u32 = 2048;

/// 图像处理器错误类型
#[derive(Debug, Error)]
pub enum ImageProcessorError {
    #[error("加载图片失败: {0}")]
    LoadError(String),
    #[error("保存图片失败: {0}")]
    SaveError(String),
    #[error("图片尺寸无效: {0}x{1}")]
    InvalidDimensions(u32, u32),
    #[error("坐标超出范围: ({0}, {1})")]
    OutOfBounds(u32, u32),
}

/// 矩形区域定义，用于高效区域操作
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// 创建新的矩形区域
    pub fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }
    
    /// 检查点是否在矩形内
    pub fn contains(&self, point: (u32, u32)) -> bool {
        point.0 >= self.x && point.0 < self.x + self.width &&
        point.1 >= self.y && point.1 < self.y + self.height
    }
    
    /// 获取矩形边界
    pub fn bounds(&self) -> (u32, u32, u32, u32) {
        (self.x, self.y, self.x + self.width - 1, self.y + self.height - 1)
    }
    
    /// 与另一个矩形求交集
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);
        
        if x2 > x1 && y2 > y1 {
            Some(Rect::new(x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }
}

/// 马赛克计算缓存，避免重复计算
#[derive(Debug, Clone)]
struct MosaicCache {
    block_size: u32,
    average_colors: Vec<Rgba<u8>>,
    region: Rect,
}

impl MosaicCache {
    fn new(region: Rect, block_size: u32) -> Self {
        let block_count_x = (region.width + block_size - 1) / block_size;
        let block_count_y = (region.height + block_size - 1) / block_size;
        let total_blocks = (block_count_x * block_count_y) as usize;
        
        Self {
            block_size,
            average_colors: vec![Rgba([0, 0, 0, 0]); total_blocks],
            region,
        }
    }
}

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
    /// 
    /// # 参数
    /// - `width`: 图像宽度 (像素)，必须大于0
    /// - `height`: 图像高度 (像素)，必须大于0
    /// 
    /// # 示例
    /// ```
    /// let processor = ImageProcessor::new(800, 600);
    /// assert_eq!(processor.dimensions(), (800, 600));
    /// ```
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
    /// 
    /// # 参数
    /// - `path`: 图像文件路径
    /// 
    /// # 返回
    /// - `Ok(ImageProcessor)`: 加载成功的处理器
    /// - `Err(ImageProcessorError)`: 加载失败的错误
    /// 
    /// # 支持格式
    /// - PNG, JPEG, BMP, GIF, TIFF, WebP等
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
    /// 
    /// # 算法说明
    /// 1. 对每个路径点，计算受影响区域
    /// 2. 将区域划分为区块
    /// 3. 计算每个区块的平均颜色
    /// 4. 根据距离中心点的距离进行混合
    /// 5. 优化：使用缓存避免重复计算
    /// 
    /// # 复杂度
    /// - 时间: O(n * r² / b²)，其中n是路径点数，r是半径，b是区块大小
    /// - 空间: O(w*h) 用于缓存
    pub fn apply_brush_mosaic(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32) {
        if path.is_empty() || intensity <= 0.0 {
            return;
        }

        // 参数边界检查
        let radius = radius.clamp(1, 50);
        let intensity = intensity.clamp(0.0, 1.0);
        let block_size = self.calculate_block_size(intensity);
        
        // 获取图像尺寸
        let (width, height) = self.dimensions();
        
        // 预计算所有路径点的最大影响区域
        let mut total_affected = Rect::new(width, height, 0, 0);
        for &(x, y) in path {
            if x < width && y < height {
                let rect = self.calculate_affected_rect(x, y, radius);
                total_affected = self.union_rects(&total_affected, &rect);
            }
        }
        
        // 如果有有效的区域，应用马赛克
        if total_affected.width > 0 && total_affected.height > 0 {
            // 创建缓存以提高性能
            let mut cache = MosaicCache::new(total_affected, block_size);
            self.fill_mosaic_cache(&mut cache, &self.image_buffer);
            
            self.apply_mosaic_path_optimized(&cache, path, radius, intensity);
            
            self.mosaic_cache = Some(cache);
            self.refresh_display_buffer();
        }
    }

    /// 优化的大规模马赛克应用
    fn apply_mosaic_path_optimized(&mut self, cache: &MosaicCache, path: &[(u32, u32)], radius: u32, intensity: f32) {
        let block_size = cache.block_size;
        let region = cache.region;
        let (img_width, img_height) = self.dimensions();
        let use_multi_thread = (img_width * img_height) > MULTI_THREAD_THRESHOLD;
        
        let block_count_x = (region.width + block_size - 1) / block_size;
        let block_count_y = (region.height + block_size - 1) / block_size;
        let radius_f32 = radius as f32;
        
        // 将路径点转换为 f32 以减少循环内的开销
        let path_f32: Vec<(f32, f32)> = path.iter()
            .map(|&(x, y)| (x as f32, y as f32))
            .collect();

        if use_multi_thread {
            let buffer_arc = Arc::new(Mutex::new(&mut self.image_buffer));
            
            (0..block_count_y).into_par_iter().for_each(|block_y| {
                for block_x in 0..block_count_x {
                    let block_idx = (block_y * block_count_x + block_x) as usize;
                    let avg_color = &cache.average_colors[block_idx];
                    
                    let block_start_x = region.x + block_x * block_size;
                    let block_start_y = region.y + block_y * block_size;
                    
                    let block_center_x = block_start_x as f32 + block_size as f32 / 2.0;
                    let block_center_y = block_start_y as f32 + block_size as f32 / 2.0;
                    
                    // 找到最近的路径点或计算累积影响
                    let mut max_blend = 0.0f32;
                    for &(px, py) in &path_f32 {
                        let dx = block_center_x - px;
                        let dy = block_center_y - py;
                        let dist_sq = dx * dx + dy * dy;
                        
                        if dist_sq <= radius_f32 * radius_f32 {
                            let distance = dist_sq.sqrt();
                            let distance_factor = 1.0 - (distance / radius_f32);
                            let blend = intensity * distance_factor * distance_factor;
                            if blend > max_blend {
                                max_blend = blend;
                            }
                        }
                    }
                    
                    if max_blend <= 0.01 {
                        continue;
                    }
                    
                    let block_end_x = (block_start_x + block_size).min(region.x + region.width);
                    let block_end_y = (block_start_y + block_size).min(region.y + region.height);
                    
                    // 批量锁定并操作像素
                    let mut buffer = buffer_arc.lock().unwrap();
                    for y in block_start_y..block_end_y {
                        for x in block_start_x..block_end_x {
                            let pixel = buffer.get_pixel(x, y);
                            let blended = Self::blend_pixels_static(pixel, avg_color, max_blend);
                            buffer.put_pixel(x, y, blended);
                        }
                    }
                }
            });
        } else {
            for block_y in 0..block_count_y {
                for block_x in 0..block_count_x {
                    let block_idx = (block_y * block_count_x + block_x) as usize;
                    let avg_color = &cache.average_colors[block_idx];
                    
                    let block_start_x = region.x + block_x * block_size;
                    let block_start_y = region.y + block_y * block_size;
                    
                    let block_center_x = block_start_x as f32 + block_size as f32 / 2.0;
                    let block_center_y = block_start_y as f32 + block_size as f32 / 2.0;
                    
                    let mut max_blend = 0.0f32;
                    for &(px, py) in &path_f32 {
                        let dx = block_center_x - px;
                        let dy = block_center_y - py;
                        let dist_sq = dx * dx + dy * dy;
                        
                        if dist_sq <= radius_f32 * radius_f32 {
                            let distance = dist_sq.sqrt();
                            let distance_factor = 1.0 - (distance / radius_f32);
                            let blend = intensity * distance_factor * distance_factor;
                            if blend > max_blend {
                                max_blend = blend;
                            }
                        }
                    }
                    
                    if max_blend <= 0.01 {
                        continue;
                    }
                    
                    let block_end_x = (block_start_x + block_size).min(region.x + region.width);
                    let block_end_y = (block_start_y + block_size).min(region.y + region.height);
                    
                    for y in block_start_y..block_end_y {
                        for x in block_start_x..block_end_x {
                            let pixel = self.image_buffer.get_pixel(x, y);
                            let blended = Self::blend_pixels_static(pixel, avg_color, max_blend);
                            self.image_buffer.put_pixel(x, y, blended);
                        }
                    }
                }
            }
        }
    }

    /// 静态版本的像素混合，用于并行处理
    fn blend_pixels_static(original: &Rgba<u8>, mosaic: &Rgba<u8>, factor: f32) -> Rgba<u8> {
        let factor = factor.clamp(0.0, 1.0);
        let inv_factor = 1.0 - factor;
        
        let [or, og, ob, oa] = original.0;
        let [mr, mg, mb, ma] = mosaic.0;
        
        Rgba([
            ((or as f32 * inv_factor + mr as f32 * factor) as u8).min(255),
            ((og as f32 * inv_factor + mg as f32 * factor) as u8).min(255),
            ((ob as f32 * inv_factor + mb as f32 * factor) as u8).min(255),
            ((oa as f32 * inv_factor + ma as f32 * factor) as u8).min(255),
        ])
    }
    
    /// 计算马赛克块大小
    /// 
    /// 块大小随强度增加而增加，范围4-12像素
    fn calculate_block_size(&self, intensity: f32) -> u32 {
        4 + (intensity * 8.0) as u32
    }
    
    /// 计算受影响的矩形区域
    fn calculate_affected_rect(&self, center_x: u32, center_y: u32, radius: u32) -> Rect {
        let (width, height) = self.dimensions();
        let radius = radius as u32;
        
        let start_x = center_x.saturating_sub(radius);
        let start_y = center_y.saturating_sub(radius);
        let end_x = (center_x + radius).min(width - 1);
        let end_y = (center_y + radius).min(height - 1);
        
        Rect::new(
            start_x,
            start_y,
            end_x - start_x + 1,
            end_y - start_y + 1
        )
    }
    
    /// 计算两个矩形的并集
    fn union_rects(&self, a: &Rect, b: &Rect) -> Rect {
        if a.width == 0 || a.height == 0 {
            return *b;
        }
        if b.width == 0 || b.height == 0 {
            return *a;
        }
        
        let x1 = a.x.min(b.x);
        let y1 = a.y.min(b.y);
        let x2 = (a.x + a.width).max(b.x + b.width);
        let y2 = (a.y + a.height).max(b.y + b.height);
        
        Rect::new(x1, y1, x2 - x1, y2 - y1)
    }
    
    /// 填充马赛克缓存
    fn fill_mosaic_cache(&self, cache: &mut MosaicCache, src_buffer: &ImageBuffer<Rgba<u8>, Vec<u8>>) {
        let block_size = cache.block_size;
        let region = cache.region;
        let (img_width, img_height) = self.dimensions();
        let use_multi_thread = (img_width * img_height) > MULTI_THREAD_THRESHOLD;
        
        let block_count_x = (region.width + block_size - 1) / block_size;
        let block_count_y = (region.height + block_size - 1) / block_size;
        
        if use_multi_thread {
            // 使用 Rayon 进行并行处理
            cache.average_colors.par_iter_mut().enumerate().for_each(|(idx, avg_color)| {
                let block_y = idx as u32 / block_count_x;
                let block_x = idx as u32 % block_count_x;
                
                let start_x = region.x + block_x * block_size;
                let start_y = region.y + block_y * block_size;
                
                let end_x = (start_x + block_size).min(region.x + region.width);
                let end_y = (start_y + block_size).min(region.y + region.height);
                
                let (mut r_sum, mut g_sum, mut b_sum, mut a_sum) = (0u32, 0u32, 0u32, 0u32);
                let mut count = 0u32;
                
                for y in start_y..end_y {
                    for x in start_x..end_x {
                        let pixel = src_buffer.get_pixel(x, y);
                        let [r, g, b, a] = pixel.0;
                        r_sum += r as u32;
                        g_sum += g as u32;
                        b_sum += b as u32;
                        a_sum += a as u32;
                        count += 1;
                    }
                }
                
                if count > 0 {
                    *avg_color = Rgba([
                        (r_sum / count) as u8,
                        (g_sum / count) as u8,
                        (b_sum / count) as u8,
                        (a_sum / count) as u8,
                    ]);
                }
            });
        } else {
            // 串行处理
            for block_y in 0..block_count_y {
                for block_x in 0..block_count_x {
                    let start_x = region.x + block_x * block_size;
                    let start_y = region.y + block_y * block_size;
                    
                    let end_x = (start_x + block_size).min(region.x + region.width);
                    let end_y = (start_y + block_size).min(region.y + region.height);
                    
                    let (mut r_sum, mut g_sum, mut b_sum, mut a_sum) = (0u32, 0u32, 0u32, 0u32);
                    let mut count = 0u32;
                    
                    for y in start_y..end_y {
                        for x in start_x..end_x {
                            let pixel = src_buffer.get_pixel(x, y);
                            let [r, g, b, a] = pixel.0;
                            r_sum += r as u32;
                            g_sum += g as u32;
                            b_sum += b as u32;
                            a_sum += a as u32;
                            count += 1;
                        }
                    }
                    
                    if count > 0 {
                        let idx = (block_y * block_count_x + block_x) as usize;
                        cache.average_colors[idx] = Rgba([
                            (r_sum / count) as u8,
                            (g_sum / count) as u8,
                            (b_sum / count) as u8,
                            (a_sum / count) as u8,
                        ]);
                    }
                }
            }
        }
    }
    
    /// 设置箭头宽度 (1-20px)
    pub fn set_arrow_width(&mut self, width: f32) {
        self.arrow_width = width.clamp(1.0, 20.0);
        self.redraw_all_arrows();
    }

    /// 绘制箭头
    pub fn draw_arrow(&mut self, start: (u32, u32), end: (u32, u32)) {
        // 验证坐标
        let (width, height) = self.dimensions();
        if start.0 >= width || start.1 >= height || end.0 >= width || end.1 >= height {
            return;
        }
        
        self.arrows.push((start, end));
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
            self.draw_arrow_to_image_internal(start, end);
        }
    }
    
    /// 在图像上绘制箭头 (内部调用)
    fn draw_arrow_to_image_internal(&mut self, start: (u32, u32), end: (u32, u32)) {
        let (x1, y1) = (start.0 as i32, start.1 as i32);
        let (x2, y2) = (end.0 as i32, end.1 as i32);
        
        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let length = (dx * dx + dy * dy).sqrt();
        
        if length < 5.0 {
            return;
        }

        // 箭头大小根据线宽动态调整
        let arrow_size = (self.arrow_width * 3.0).max(10.0).min(length * 0.4).min(40.0);
        
        // 缩短线条，使其不超出箭头头部
        // 线条结束在箭头头部的 1/3 处，这样可以被箭头头部完美覆盖
        let shorten_len = arrow_size * 0.5;
        let line_end_x = x2 as f32 - (dx / length) * shorten_len;
        let line_end_y = y2 as f32 - (dy / length) * shorten_len;
        
        // 绘制粗线
        self.draw_thick_line_antialiased(x1, y1, line_end_x as i32, line_end_y as i32, self.arrow_width);
        
        // 绘制箭头头部
        Self::draw_arrow_head_antialiased(&mut self.image_buffer, x1, y1, x2, y2, self.arrow_width);
    }
    
    /// 绘制抗锯齿粗线
    pub fn draw_thick_line_antialiased(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, width: f32) {
        if width <= 1.0 {
            Self::draw_line_antialiased(&mut self.image_buffer, x1, y1, x2, y2);
            return;
        }

        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let length = (dx * dx + dy * dy).sqrt();
        
        if length < 1.0 {
            return;
        }

        // 计算法向量
        let nx = -dy / length;
        let ny = dx / length;
        
        let half_width = width / 2.0;
        
        // 计算矩形的四个顶点
        let p1 = (x1 as f32 + nx * half_width, y1 as f32 + ny * half_width);
        let p2 = (x1 as f32 - nx * half_width, y1 as f32 - ny * half_width);
        let p3 = (x2 as f32 - nx * half_width, y2 as f32 - ny * half_width);
        let p4 = (x2 as f32 + nx * half_width, y2 as f32 + ny * half_width);
        
        let color = Rgba([255, 0, 0, 255]);
        
        // 填充两个三角形组成的矩形
        Self::fill_triangle_antialiased(&mut self.image_buffer, 
            (p1.0 as i32, p1.1 as i32), 
            (p2.0 as i32, p2.1 as i32), 
            (p3.0 as i32, p3.1 as i32), 
            color);
        Self::fill_triangle_antialiased(&mut self.image_buffer, 
            (p1.0 as i32, p1.1 as i32), 
            (p3.0 as i32, p3.1 as i32), 
            (p4.0 as i32, p4.1 as i32), 
            color);
    }
    
    /// 绘制抗锯齿直线（Bresenham算法改进版）
    fn draw_line_antialiased(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        
        if dx == 0 && dy == 0 {
            return;
        }
        
        let color = Rgba([255, 0, 0, 255]);
        
        // 使用Wu's抗锯齿直线算法
        if dx > dy {
            // 水平为主
            let (x_start, x_end, y_start, y_end) = if x1 < x2 {
                (x1, x2, y1, y2)
            } else {
                (x2, x1, y2, y1)
            };
            
            let gradient = (y_end - y_start) as f32 / (x_end - x_start) as f32;
            
            for x in x_start..=x_end {
                let y_f32 = y_start as f32 + (x - x_start) as f32 * gradient;
                let y = y_f32.floor() as i32;
                let y_frac = y_f32 - y as f32;
                
                Self::plot_pixel_antialiased(img, x, y, 1.0 - y_frac, &color);
                Self::plot_pixel_antialiased(img, x, y + 1, y_frac, &color);
            }
        } else {
            // 垂直为主
            let (y_start, y_end, x_start, x_end) = if y1 < y2 {
                (y1, y2, x1, x2)
            } else {
                (y2, y1, x2, x1)
            };
            
            let gradient = (x_end - x_start) as f32 / (y_end - y_start) as f32;
            
            for y in y_start..=y_end {
                let x_f32 = x_start as f32 + (y - y_start) as f32 * gradient;
                let x = x_f32.floor() as i32;
                let x_frac = x_f32 - x as f32;
                
                Self::plot_pixel_antialiased(img, x, y, 1.0 - x_frac, &color);
                Self::plot_pixel_antialiased(img, x + 1, y, x_frac, &color);
            }
        }
    }
    
    /// 绘制抗锯齿箭头头部
    fn draw_arrow_head_antialiased(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32, line_width: f32) {
        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let length = (dx * dx + dy * dy).sqrt();
        
        if length < 5.0 {
            return;
        }
        
        // 箭头大小根据线宽动态调整
        let arrow_size = (line_width * 3.0).max(10.0).min(length * 0.4).min(40.0);
        let angle = dy.atan2(dx);
        
        // 箭头角度
        let arrow_angle = std::f32::consts::PI / 5.0; // 36度，更美观
        
        // 计算箭头三个顶点
        let points = [
            (x2, y2),
            (
                (x2 as f32 - arrow_size * (angle - arrow_angle).cos()) as i32,
                (y2 as f32 - arrow_size * (angle - arrow_angle).sin()) as i32
            ),
            (
                (x2 as f32 - arrow_size * (angle + arrow_angle).cos()) as i32,
                (y2 as f32 - arrow_size * (angle + arrow_angle).sin()) as i32
            ),
        ];
        
        // 填充箭头三角形
        Self::fill_triangle_antialiased(img, points[0], points[1], points[2], Rgba([255, 0, 0, 255]));
    }
    
    /// 绘制抗锯齿像素
    fn plot_pixel_antialiased(img: &mut RgbaImage, x: i32, y: i32, intensity: f32, color: &Rgba<u8>) {
        let (width, height) = (img.width() as i32, img.height() as i32);
        
        if x < 0 || x >= width || y < 0 || y >= height {
            return;
        }
        
        // 计算亚像素混合
        let pixel = img.get_pixel_mut(x as u32, y as u32);
        let [cr, cg, cb, ca] = pixel.0;
        let [fr, fg, fb, fa] = color.0;
        
        let alpha = (fa as f32 / 255.0) * intensity;
        let inv_alpha = 1.0 - alpha;
        
        pixel.0 = [
            ((fr as f32 * alpha + cr as f32 * inv_alpha) as u8),
            ((fg as f32 * alpha + cg as f32 * inv_alpha) as u8),
            ((fb as f32 * alpha + cb as f32 * inv_alpha) as u8),
            ((ca as f32 * alpha + 255.0 * inv_alpha) as u8).min(255),
        ];
    }
    
    /// 填充抗锯齿三角形
    fn fill_triangle_antialiased(img: &mut RgbaImage, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), color: Rgba<u8>) {
        let (width, height) = (img.width() as i32, img.height() as i32);
        
        // 计算边界框
        let min_x = p0.0.min(p1.0).min(p2.0).max(0);
        let max_x = p0.0.max(p1.0).max(p2.0).min(width - 1);
        let min_y = p0.1.min(p1.1).min(p2.1).max(0);
        let max_y = p0.1.max(p1.1).max(p2.1).min(height - 1);
        
        if max_x < min_x || max_y < min_y {
            return;
        }
        
        // 4x4超采样抗锯齿
        let samples = 2; // 减少采样数提高性能，仍保持良好质量
        let sample_step = 1.0 / samples as f32;
        let sample_offset = sample_step * 0.5;
        
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let mut coverage = 0.0;
                
                // 超采样
                for sy in 0..samples {
                    for sx in 0..samples {
                        let sample_x = x as f32 + sx as f32 * sample_step + sample_offset;
                        let sample_y = y as f32 + sy as f32 * sample_step + sample_offset;
                        
                        if Self::is_point_in_triangle(
                            (sample_x, sample_y),
                            (p0.0 as f32, p0.1 as f32),
                            (p1.0 as f32, p1.1 as f32),
                            (p2.0 as f32, p2.1 as f32)
                        ) {
                            coverage += 1.0;
                        }
                    }
                }
                
                coverage /= (samples * samples) as f32;
                
                if coverage > 0.0 {
                    Self::plot_pixel_antialiased(img, x, y, coverage, &color);
                }
            }
        }
    }
    
    /// 检查点是否在三角形内（重心坐标法）
    fn is_point_in_triangle(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
        let v0 = (c.0 - a.0, c.1 - a.1);
        let v1 = (b.0 - a.0, b.1 - a.1);
        let v2 = (p.0 - a.0, p.1 - a.1);
        
        let dot00 = v0.0 * v0.0 + v0.1 * v0.1;
        let dot01 = v0.0 * v1.0 + v0.1 * v1.1;
        let dot02 = v0.0 * v2.0 + v0.1 * v2.1;
        let dot11 = v1.0 * v1.0 + v1.1 * v1.1;
        let dot12 = v1.0 * v2.0 + v1.1 * v2.1;
        
        let inv_denom = 1.0 / (dot00 * dot11 - dot01 * dot01);
        let u = (dot11 * dot02 - dot01 * dot12) * inv_denom;
        let v = (dot00 * dot12 - dot01 * dot02) * inv_denom;
        
        u >= 0.0 && v >= 0.0 && (u + v) <= 1.0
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
    
    /// 添加箭头
    pub fn add_arrow(&mut self, start: (u32, u32), end: (u32, u32)) {
        self.arrows.push((start, end));
        self.draw_arrow_to_image_internal(start, end);
        self.refresh_display_buffer();
    }
    
    /// 检查是否有箭头
    pub fn has_arrow(&self) -> bool {
        !self.arrows.is_empty()
    }
    
    /// 获取带箭头的预览图像
    pub fn get_preview_with_arrow(&self, start: (u32, u32), end: (u32, u32)) -> ImageHandle {
        let mut preview = self.image_buffer.clone();
        
        let (x1, y1) = (start.0 as i32, start.1 as i32);
        let (x2, y2) = (end.0 as i32, end.1 as i32);
        
        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let length = (dx * dx + dy * dy).sqrt();
        
        if length >= 5.0 {
            // 箭头大小根据线宽动态调整
            let arrow_size = (self.arrow_width * 3.0).max(10.0).min(length * 0.4).min(40.0);
            
            // 缩短线条，使其不超出箭头头部
            let shorten_len = arrow_size * 0.5;
            let line_end_x = x2 as f32 - (dx / length) * shorten_len;
            let line_end_y = y2 as f32 - (dy / length) * shorten_len;

            let nx = -dy / length;
            let ny = dx / length;
            let half_width = self.arrow_width / 2.0;
            
            // 使用缩短后的终点
            let p1 = (x1 as f32 + nx * half_width, y1 as f32 + ny * half_width);
            let p2 = (x1 as f32 - nx * half_width, y1 as f32 - ny * half_width);
            let p3 = (line_end_x - nx * half_width, line_end_y - ny * half_width);
            let p4 = (line_end_x + nx * half_width, line_end_y + ny * half_width);
            let color = Rgba([255, 0, 0, 255]);
            
            Self::fill_triangle_antialiased(&mut preview, 
                (p1.0 as i32, p1.1 as i32), 
                (p2.0 as i32, p2.1 as i32), 
                (p3.0 as i32, p3.1 as i32), 
                color);
            Self::fill_triangle_antialiased(&mut preview, 
                (p1.0 as i32, p1.1 as i32), 
                (p3.0 as i32, p3.1 as i32), 
                (p4.0 as i32, p4.1 as i32), 
                color);
        } else if length >= 1.0 {
            // 太短的线，不画箭头头部
            Self::draw_line_antialiased(&mut preview, x1, y1, x2, y2);
        }
        
        if length >= 5.0 {
            // 绘制箭头头部
            Self::draw_arrow_head_antialiased(&mut preview, x1, y1, x2, y2, self.arrow_width);
        }
        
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
    
    pub fn clear_arrow(&mut self) {
        self.arrows.clear();
        self.image_buffer = self.original_buffer.clone();
        self.refresh_display_buffer();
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