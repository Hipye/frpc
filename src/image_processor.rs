use image::{ImageBuffer, Rgba, open, RgbaImage};
use iced::widget::image::Handle as ImageHandle;
use std::cmp;

#[derive(Clone, Debug)]
pub struct ImageProcessor {
    pub image_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    pub original_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    pub arrows: Vec<((u32, u32), (u32, u32))>,
}

impl ImageProcessor {
    pub fn new(width: u32, height: u32) -> Self {
        let image_buffer = ImageBuffer::new(width, height);
        let original_buffer = image_buffer.clone();

        Self {
            image_buffer,
            original_buffer,
            arrows: Vec::new(),
        }
    }

    pub fn load_from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let img = open(path)?;
        let image_buffer = img.to_rgba8();
        let original_buffer = image_buffer.clone();

        Ok(Self {
            image_buffer,
            original_buffer,
            arrows: Vec::new(),
        })
    }

    /// 优化的马赛克应用函数（性能优化版）
    pub fn apply_brush_mosaic(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32) {
        if path.is_empty() {
            return;
        }

        // 限制参数范围，提高性能
        let radius = radius.max(1).min(50); // 限制最大半径
        let intensity = intensity.clamp(0.0, 1.0);

        let (width, height) = self.image_buffer.dimensions();
        
        // 创建临时缓冲区用于读取原始像素
        let src_buffer = self.image_buffer.clone();

        // 预计算所有受影响像素
        let mut affected_pixels = Vec::new();
        
        for &(center_x, center_y) in path {
            if center_x >= width || center_y >= height {
                continue;
            }

            // 计算受影响区域
            let start_x = if center_x > radius { center_x - radius } else { 0 };
            let start_y = if center_y > radius { center_y - radius } else { 0 };
            let end_x = (center_x + radius).min(width - 1);
            let end_y = (center_y + radius).min(height - 1);

            // 简化的马赛克块大小计算
            let block_size = 4 + (intensity * 8.0) as u32;
            
            // 应用局部马赛克（简化的平均算法）
            for y in (start_y..=end_y).step_by(block_size as usize) {
                for x in (start_x..=end_x).step_by(block_size as usize) {
                    let actual_block_width = cmp::min(block_size, end_x - x + 1);
                    let actual_block_height = cmp::min(block_size, end_y - y + 1);

                    // 简化的距离计算（不使用高斯函数）
                    let center_distance = (((x as i32 - center_x as i32).pow(2) + 
                                          (y as i32 - center_y as i32).pow(2)) as f32).sqrt();
                    
                    // 线性衰减，提高性能
                    let distance_factor = 1.0 - (center_distance / radius as f32).min(1.0);
                    let blend_factor = intensity * distance_factor;

                    if blend_factor <= 0.01 {
                        continue;
                    }

                    // 计算区块平均颜色
                    let (mut r_sum, mut g_sum, mut b_sum, mut a_sum, mut count) =
                        (0u32, 0u32, 0u32, 0u32, 0u32);

                    for dy in 0..actual_block_height {
                        for dx in 0..actual_block_width {
                            let pixel_x = x + dx;
                            let pixel_y = y + dy;
                            
                            let pixel = src_buffer.get_pixel(pixel_x, pixel_y);
                            let [r, g, b, a] = pixel.0;
                            r_sum += r as u32;
                            g_sum += g as u32;
                            b_sum += b as u32;
                            a_sum += a as u32;
                            count += 1;
                        }
                    }

                    if count > 0 {
                        let avg_r = (r_sum / count) as u8;
                        let avg_g = (g_sum / count) as u8;
                        let avg_b = (b_sum / count) as u8;
                        let avg_a = (a_sum / count) as u8;

                        // 批量处理像素
                        for dy in 0..actual_block_height {
                            for dx in 0..actual_block_width {
                                let pixel_x = x + dx;
                                let pixel_y = y + dy;
                                
                                // 简化的像素距离计算
                                let pixel_dx = pixel_x as i32 - center_x as i32;
                                let pixel_dy = pixel_y as i32 - center_y as i32;
                                let pixel_distance = ((pixel_dx * pixel_dx + pixel_dy * pixel_dy) as f32).sqrt();
                                let pixel_factor = 1.0 - (pixel_distance / radius as f32).min(1.0);
                                let final_blend = intensity * pixel_factor;

                                if final_blend > 0.01 {
                                    let pixel = src_buffer.get_pixel(pixel_x, pixel_y);
                                    let blended = self.blend_pixels_fast(pixel, &Rgba([avg_r, avg_g, avg_b, avg_a]), final_blend);
                                    self.image_buffer.put_pixel(pixel_x, pixel_y, blended);
                                    affected_pixels.push((pixel_x, pixel_y));
                                }
                            }
                        }
                    }
                }
            }
        }

        // 可选：对受影响区域边缘进行轻微模糊，平滑过渡
        if !affected_pixels.is_empty() && intensity > 0.3 {
            self.blur_edges(&affected_pixels, 1);
        }
    }

    /// 连接路径段，确保马赛克效果的连续性（简化版）
    fn connect_path_segments(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32) {
        if path.len() < 2 {
            return;
        }

        let (width, height) = self.image_buffer.dimensions();
        let radius = radius as f32;

        // 简化的连接处理
        for i in 0..path.len() - 1 {
            let start = path[i];
            let end = path[i + 1];

            let dx = end.0 as f32 - start.0 as f32;
            let dy = end.1 as f32 - start.1 as f32;
            let distance = (dx.powi(2) + dy.powi(2)).sqrt();

            if distance < 1.0 {
                continue;
            }

            // 减少采样点，提高性能
            let steps = (distance / (radius / 2.0)).ceil() as i32;
            if steps <= 0 {
                continue;
            }

            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                let x = start.0 as f32 + dx * t;
                let y = start.1 as f32 + dy * t;

                if x < 0.0 || x >= width as f32 || y < 0.0 || y >= height as f32 {
                    continue;
                }

                // 简化的处理：直接应用马赛克到路径点
                let center_x = x as u32;
                let center_y = y as u32;

                // 应用简化马赛克到单个点
                let start_x = if center_x > radius as u32 { center_x - radius as u32 } else { 0 };
                let start_y = if center_y > radius as u32 { center_y - radius as u32 } else { 0 };
                let end_x = (center_x + radius as u32).min(width - 1);
                let end_y = (center_y + radius as u32).min(height - 1);

                let block_size = 6 + (intensity * 6.0) as u32;

                // 简化的区块处理
                for y in (start_y..=end_y).step_by(block_size as usize) {
                    for x in (start_x..=end_x).step_by(block_size as usize) {
                        let actual_block_width = cmp::min(block_size, end_x - x + 1);
                        let actual_block_height = cmp::min(block_size, end_y - y + 1);

                        // 计算平均颜色
                        let (mut r_sum, mut g_sum, mut b_sum, mut a_sum, mut count) =
                            (0u32, 0u32, 0u32, 0u32, 0u32);

                        for dy in 0..actual_block_height {
                            for dx in 0..actual_block_width {
                                let pixel_x = x + dx;
                                let pixel_y = y + dy;
                                let pixel = self.image_buffer.get_pixel(pixel_x, pixel_y);
                                let [r, g, b, a] = pixel.0;
                                r_sum += r as u32;
                                g_sum += g as u32;
                                b_sum += b as u32;
                                a_sum += a as u32;
                                count += 1;
                            }
                        }

                        if count > 0 {
                            let avg_r = (r_sum / count) as u8;
                            let avg_g = (g_sum / count) as u8;
                            let avg_b = (b_sum / count) as u8;
                            let avg_a = (a_sum / count) as u8;

                            // 应用平均颜色
                            for dy in 0..actual_block_height {
                                for dx in 0..actual_block_width {
                                    let pixel_x = x + dx;
                                    let pixel_y = y + dy;
                                    
                                    // 简化的混合因子
                                    let distance = (((pixel_x as i32 - center_x as i32).pow(2) + 
                                                   (pixel_y as i32 - center_y as i32).pow(2)) as f32).sqrt();
                                    let factor = 1.0 - (distance / radius).min(1.0);
                                    let blend = intensity * factor * 0.7;

                                    if blend > 0.05 {
                                        let pixel = self.image_buffer.get_pixel(pixel_x, pixel_y);
                                        let blended = self.blend_pixels_fast(pixel, &Rgba([avg_r, avg_g, avg_b, avg_a]), blend);
                                        self.image_buffer.put_pixel(pixel_x, pixel_y, blended);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// 边缘模糊处理（简化版）
    fn blur_edges(&mut self, modified_pixels: &[(u32, u32)], blur_radius: u32) {
        if modified_pixels.is_empty() || blur_radius == 0 {
            return;
        }

        let (width, height) = self.image_buffer.dimensions();
        let src_buffer = self.image_buffer.clone();
        let blur_radius = blur_radius as i32;

        // 只处理修改过的像素
        for &(x, y) in modified_pixels {
            let mut r_sum = 0u32;
            let mut g_sum = 0u32;
            let mut b_sum = 0u32;
            let mut a_sum = 0u32;
            let mut count = 0u32;

            // 简化的邻域平均
            let start_x = (x as i32 - blur_radius).max(0) as u32;
            let start_y = (y as i32 - blur_radius).max(0) as u32;
            let end_x = (x as u32 + blur_radius as u32).min(width - 1);
            let end_y = (y as u32 + blur_radius as u32).min(height - 1);

            for ny in start_y..=end_y {
                for nx in start_x..=end_x {
                    let pixel = src_buffer.get_pixel(nx, ny);
                    let [r, g, b, a] = pixel.0;
                    r_sum += r as u32;
                    g_sum += g as u32;
                    b_sum += b as u32;
                    a_sum += a as u32;
                    count += 1;
                }
            }

            if count > 0 {
                let avg_r = (r_sum / count) as u8;
                let avg_g = (g_sum / count) as u8;
                let avg_b = (b_sum / count) as u8;
                let avg_a = (a_sum / count) as u8;

                // 应用轻微模糊
                let original = src_buffer.get_pixel(x, y);
                let blended = self.blend_pixels_fast(original, &Rgba([avg_r, avg_g, avg_b, avg_a]), 0.3);
                self.image_buffer.put_pixel(x, y, blended);
            }
        }
    }

    /// 优化的像素混合（使用整数运算）
    fn blend_pixels_fast(&self, original: &Rgba<u8>, mosaic: &Rgba<u8>, factor: f32) -> Rgba<u8> {
        let factor = factor.clamp(0.0, 1.0);
        let inv_factor = 1.0 - factor;

        let [or, og, ob, oa] = original.0;
        let [mr, mg, mb, ma] = mosaic.0;

        // 使用整数运算提高性能
        let r = ((or as f32 * inv_factor + mr as f32 * factor) as u8).min(255);
        let g = ((og as f32 * inv_factor + mg as f32 * factor) as u8).min(255);
        let b = ((ob as f32 * inv_factor + mb as f32 * factor) as u8).min(255);
        let a = ((oa as f32 * inv_factor + ma as f32 * factor) as u8).min(255);

        Rgba([r, g, b, a])
    }

    /// 保留原始混合函数用于兼容性
    fn blend_pixels(&self, original: &Rgba<u8>, mosaic: &Rgba<u8>, factor: f32) -> Rgba<u8> {
        self.blend_pixels_fast(original, mosaic, factor)
    }

    pub fn add_arrow(&mut self, start: (u32, u32), end: (u32, u32)) {
        self.arrows.push((start, end));
        self.redraw_all_arrows();
    }

    fn redraw_all_arrows(&mut self) {
        self.image_buffer = self.original_buffer.clone();
        
        for &(start, end) in &self.arrows {
            Self::draw_arrow_to_image(&mut self.image_buffer, start, end);
        }
    }

    pub fn draw_arrow(&mut self, start: (u32, u32), end: (u32, u32)) {
        self.arrows.push((start, end));
        self.redraw_all_arrows();
    }

    fn draw_arrow_to_image(img: &mut RgbaImage, start: (u32, u32), end: (u32, u32)) {
        Self::draw_line_static(img, start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);
        Self::draw_arrow_head_static(img, start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);
    }

    fn draw_arrow_internal(&self, img: &mut RgbaImage, start: (u32, u32), end: (u32, u32)) {
        Self::draw_line_static(img, start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);
        Self::draw_arrow_head_static(img, start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);
    }

    fn draw_line_static(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        let line_width = 3;
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x1;
        let mut y = y1;

        while x != x2 || y != y2 {
            for dx_offset in -line_width/2..=line_width/2 {
                for dy_offset in -line_width/2..=line_width/2 {
                    let px = x + dx_offset;
                    let py = y + dy_offset;

                    if px >= 0 && px < img.width() as i32 && py >= 0 && py < img.height() as i32 {
                        let pixel = img.get_pixel_mut(px as u32, py as u32);
                        *pixel = Rgba([255, 0, 0, 255]);
                    }
                }
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn draw_line(&self, img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        Self::draw_line_static(img, x1, y1, x2, y2);
    }

    fn draw_arrow_head_static(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        let arrow_size = 15.0;
        let angle = (y2 as f32 - y1 as f32).atan2(x2 as f32 - x1 as f32);

        let points = [
            (x2, y2),
            (
                (x2 as f32 - arrow_size * (angle - 0.5).cos()) as i32,
                (y2 as f32 - arrow_size * (angle - 0.5).sin()) as i32
            ),
            (
                (x2 as f32 - arrow_size * (angle + 0.5).cos()) as i32,
                (y2 as f32 - arrow_size * (angle + 0.5).sin()) as i32
            ),
        ];

        Self::draw_line_static(img, points[0].0, points[0].1, points[1].0, points[1].1);
        Self::draw_line_static(img, points[1].0, points[1].1, points[2].0, points[2].1);
        Self::draw_line_static(img, points[2].0, points[2].1, points[0].0, points[0].1);

        Self::fill_triangle_static(img, points[0], points[1], points[2], Rgba([255, 0, 0, 255]));
    }

    fn draw_arrow_head(&self, img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        Self::draw_arrow_head_static(img, x1, y1, x2, y2);
    }

    fn fill_triangle_static(img: &mut RgbaImage, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), color: Rgba<u8>) {
        let (width, height) = (img.width() as i32, img.height() as i32);
        
        let min_x = p0.0.min(p1.0).min(p2.0).max(0);
        let max_x = p0.0.max(p1.0).max(p2.0).min(width - 1);
        let min_y = p0.1.min(p1.1).min(p2.1).max(0);
        let max_y = p0.1.max(p1.1).max(p2.1).min(height - 1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if Self::point_in_triangle_static((x, y), p0, p1, p2) {
                    img.put_pixel(x as u32, y as u32, color);
                }
            }
        }
    }

    fn fill_triangle(&self, img: &mut RgbaImage, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), color: Rgba<u8>) {
        Self::fill_triangle_static(img, p0, p1, p2, color);
    }

    fn point_in_triangle_static(p: (i32, i32), p0: (i32, i32), p1: (i32, i32), p2: (i32, i32)) -> bool {
        let sign = |p1: (i32, i32), p2: (i32, i32), p3: (i32, i32)| -> i32 {
            (p1.0 - p3.0) * (p2.1 - p3.1) - (p2.0 - p3.0) * (p1.1 - p3.1)
        };

        let d1 = sign(p, p0, p1);
        let d2 = sign(p, p1, p2);
        let d3 = sign(p, p2, p0);

        let has_neg = (d1 < 0) || (d2 < 0) || (d3 < 0);
        let has_pos = (d1 > 0) || (d2 > 0) || (d3 > 0);

        !(has_neg && has_pos)
    }

    pub fn clear_arrow(&mut self) {
        self.arrows.clear();
        self.image_buffer = self.original_buffer.clone();
    }

    pub fn reset_to_original(&mut self) {
        self.image_buffer = self.original_buffer.clone();
        self.arrows.clear();
    }

    pub fn save_to_path(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.image_buffer.save(path)?;
        Ok(())
    }

    pub fn to_image_handle(&self) -> ImageHandle {
        let (width, height) = self.dimensions();

        // 确保图片数据不为空
        if width == 0 || height == 0 {
            return ImageHandle::from_pixels(1, 1, vec![255, 255, 255, 255]); // 返回一个白色像素
        }

        let rgba = self.image_buffer.clone().into_raw();

        // 检查数据长度是否正确
        if rgba.len() != (width * height * 4) as usize {
            log::error!("Image data length mismatch! Expected {}, got {}",
                       width * height * 4, rgba.len());
            // 创建一个白色占位图片
            let placeholder = vec![255; (width * height * 4) as usize];
            return ImageHandle::from_pixels(width, height, placeholder);
        }

        ImageHandle::from_pixels(width, height, rgba)
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.image_buffer.width(), self.image_buffer.height())
    }

    pub fn has_arrow(&self) -> bool {
        !self.arrows.is_empty()
    }

    pub fn get_preview_with_arrow(&self, start: (u32, u32), end: (u32, u32)) -> ImageHandle {
        let mut preview = self.image_buffer.clone();
        self.draw_arrow_internal(&mut preview, start, end);
        
        let (width, height) = (preview.width(), preview.height());
        
        if width == 0 || height == 0 {
            return ImageHandle::from_pixels(1, 1, vec![255, 255, 255, 255]);
        }

        let rgba = preview.into_raw();

        if rgba.len() != (width * height * 4) as usize {
            let placeholder = vec![255; (width * height * 4) as usize];
            return ImageHandle::from_pixels(width, height, placeholder);
        }

        ImageHandle::from_pixels(width, height, rgba)
    }
}