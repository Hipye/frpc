use image::{ImageBuffer, Rgba, open, RgbaImage};
use iced::widget::image::Handle as ImageHandle;
use std::cmp;

#[derive(Clone, Debug)]
pub struct ImageProcessor {
    pub image_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    pub original_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    pub arrow_start: Option<(u32, u32)>,
    pub arrow_end: Option<(u32, u32)>,
}

impl ImageProcessor {
    pub fn new(width: u32, height: u32) -> Self {
        let image_buffer = ImageBuffer::new(width, height);
        let original_buffer = image_buffer.clone();

        Self {
            image_buffer,
            original_buffer,
            arrow_start: None,
            arrow_end: None,
        }
    }

    pub fn load_from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let img = open(path)?;
        let image_buffer = img.to_rgba8();
        let original_buffer = image_buffer.clone();

        Ok(Self {
            image_buffer,
            original_buffer,
            arrow_start: None,
            arrow_end: None,
        })
    }

    /// 根据笔刷路径应用马赛克
    pub fn apply_brush_mosaic(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32) {
        if path.is_empty() {
            return;
        }

        // 确保半径和强度在有效范围内
        let radius = radius.max(1).min(100);
        let intensity = intensity.clamp(0.0, 1.0);

        let (width, height) = self.image_buffer.dimensions();

        // 创建临时缓冲区用于读取原始像素
        let src_buffer = self.image_buffer.clone();

        // 遍历路径上的每个点
        for &(center_x, center_y) in path {
            // 确保坐标在图片范围内
            if center_x >= width || center_y >= height {
                continue;
            }

            // 计算受影响的实际矩形区域
            let start_x = if center_x > radius { center_x - radius } else { 0 };
            let start_y = if center_y > radius { center_y - radius } else { 0 };
            let end_x = (center_x + radius).min(width - 1);
            let end_y = (center_y + radius).min(height - 1);

            // 根据强度调整马赛克块大小
            let base_block_size = 8;
            let block_size = ((base_block_size as f32) * (1.0 + intensity * 2.0)).ceil() as u32;

            // 应用局部马赛克
            for y in (start_y..=end_y).step_by(block_size as usize) {
                for x in (start_x..=end_x).step_by(block_size as usize) {
                    // 计算到中心点的距离
                    let distance_sq = (x as f32 - center_x as f32).powi(2) + (y as f32 - center_y as f32).powi(2);
                    let distance = distance_sq.sqrt();

                    // 使用高斯函数作为衰减函数，实现更平滑的边缘
                    let sigma = radius as f32 / 3.0; // 高斯函数的标准差
                    let gaussian_factor = (-distance.powi(2) / (2.0 * sigma.powi(2))).exp();
                    let blend_factor = intensity * gaussian_factor;

                    if blend_factor <= 0.001 {
                        continue;
                    }

                    // 计算当前块的实际大小
                    let actual_block_width = cmp::min(block_size, end_x - x + 1);
                    let actual_block_height = cmp::min(block_size, end_y - y + 1);

                    // 计算原始区块平均颜色
                    let (mut r_sum, mut g_sum, mut b_sum, mut a_sum, mut count) =
                        (0u32, 0u32, 0u32, 0u32, 0u32);

                    for dy in 0..actual_block_height {
                        for dx in 0..actual_block_width {
                            let pixel_x = x + dx;
                            let pixel_y = y + dy;

                            // 计算像素到中心的距离
                            let pixel_dx = pixel_x as f32 - center_x as f32;
                            let pixel_dy = pixel_y as f32 - center_y as f32;
                            let pixel_distance = (pixel_dx.powi(2) + pixel_dy.powi(2)).sqrt();
                            let pixel_gaussian = (-pixel_distance.powi(2) / (2.0 * sigma.powi(2))).exp();
                            let pixel_blend = intensity * pixel_gaussian;

                            if pixel_blend <= 0.001 {
                                continue;
                            }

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

                        // 混合像素
                        for dy in 0..actual_block_height {
                            for dx in 0..actual_block_width {
                                let pixel_x = x + dx;
                                let pixel_y = y + dy;

                                // 最终混合因子
                                let pixel_dx = pixel_x as f32 - center_x as f32;
                                let pixel_dy = pixel_y as f32 - center_y as f32;
                                let pixel_distance = (pixel_dx.powi(2) + pixel_dy.powi(2)).sqrt();
                                let final_gaussian = (-pixel_distance.powi(2) / (2.0 * sigma.powi(2))).exp();
                                let final_blend = intensity * final_gaussian;

                                if final_blend > 0.001 {
                                    let pixel = src_buffer.get_pixel(pixel_x, pixel_y);
                                    let blended = self.blend_pixels(pixel, &Rgba([avg_r, avg_g, avg_b, avg_a]), final_blend);
                                    self.image_buffer.put_pixel(pixel_x, pixel_y, blended);
                                }
                            }
                        }
                    }
                }
            }
        }

        // 处理路径连接处，确保连续性
        if path.len() >= 2 {
            self.connect_path_segments(path, radius, intensity);
        }
    }

    /// 连接路径段，确保马赛克效果的连续性
    fn connect_path_segments(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32) {
        if path.len() < 2 {
            return;
        }

        let (width, height) = self.image_buffer.dimensions();
        let src_buffer = self.image_buffer.clone();
        let radius = radius as f32;

        // 遍历路径段
        for i in 0..path.len() - 1 {
            let start = path[i];
            let end = path[i + 1];

            // 计算两点之间的距离和方向
            let dx = end.0 as f32 - start.0 as f32;
            let dy = end.1 as f32 - start.1 as f32;
            let distance = (dx.powi(2) + dy.powi(2)).sqrt();

            if distance < 1.0 {
                continue;
            }

            let steps = (distance / (radius / 4.0)).ceil() as i32;

            // 在线段上采样点
            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                let x = start.0 as f32 + dx * t;
                let y = start.1 as f32 + dy * t;

                if x < 0.0 || x >= width as f32 || y < 0.0 || y >= height as f32 {
                    continue;
                }

                let center_x = x as u32;
                let center_y = y as u32;

                // 在线段上的每个点应用马赛克
                let start_x = if center_x > radius as u32 { center_x - radius as u32 } else { 0 };
                let start_y = if center_y > radius as u32 { center_y - radius as u32 } else { 0 };
                let end_x = (center_x + radius as u32).min(width - 1);
                let end_y = (center_y + radius as u32).min(height - 1);

                let base_block_size = 8;
                let block_size = ((base_block_size as f32) * (1.0 + intensity * 2.0)).ceil() as u32;

                for y in (start_y..=end_y).step_by(block_size as usize) {
                    for x in (start_x..=end_x).step_by(block_size as usize) {
                        let distance_sq = (x as f32 - center_x as f32).powi(2) + (y as f32 - center_y as f32).powi(2);
                        let distance = distance_sq.sqrt();

                        let sigma = radius / 3.0;
                        let gaussian_factor = (-distance.powi(2) / (2.0 * sigma.powi(2))).exp();
                        let blend_factor = intensity * gaussian_factor * 0.7; // 稍微降低强度以避免过度重叠

                        if blend_factor <= 0.001 {
                            continue;
                        }

                        let actual_block_width = cmp::min(block_size, end_x - x + 1);
                        let actual_block_height = cmp::min(block_size, end_y - y + 1);

                        let (mut r_sum, mut g_sum, mut b_sum, mut a_sum, mut count) =
                            (0u32, 0u32, 0u32, 0u32, 0u32);

                        for dy in 0..actual_block_height {
                            for dx in 0..actual_block_width {
                                let pixel_x = x + dx;
                                let pixel_y = y + dy;

                                let pixel_dx = pixel_x as f32 - center_x as f32;
                                let pixel_dy = pixel_y as f32 - center_y as f32;
                                let pixel_distance = (pixel_dx.powi(2) + pixel_dy.powi(2)).sqrt();
                                let pixel_gaussian = (-pixel_distance.powi(2) / (2.0 * sigma.powi(2))).exp();
                                let pixel_blend = intensity * pixel_gaussian * 0.7;

                                if pixel_blend <= 0.001 {
                                    continue;
                                }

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

                            for dy in 0..actual_block_height {
                                for dx in 0..actual_block_width {
                                    let pixel_x = x + dx;
                                    let pixel_y = y + dy;

                                    let pixel_dx = pixel_x as f32 - center_x as f32;
                                    let pixel_dy = pixel_y as f32 - center_y as f32;
                                    let pixel_distance = (pixel_dx.powi(2) + pixel_dy.powi(2)).sqrt();
                                    let final_gaussian = (-pixel_distance.powi(2) / (2.0 * sigma.powi(2))).exp();
                                    let final_blend = intensity * final_gaussian * 0.7;

                                    if final_blend > 0.001 {
                                        let pixel = src_buffer.get_pixel(pixel_x, pixel_y);
                                        let blended = self.blend_pixels(pixel, &Rgba([avg_r, avg_g, avg_b, avg_a]), final_blend);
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

    /// 混合两个像素
    fn blend_pixels(&self, original: &Rgba<u8>, mosaic: &Rgba<u8>, factor: f32) -> Rgba<u8> {
        let factor = factor.clamp(0.0, 1.0);
        let inv_factor = 1.0 - factor;

        let [or, og, ob, oa] = original.0;
        let [mr, mg, mb, ma] = mosaic.0;

        // 线性混合
        let r = (or as f32 * inv_factor + mr as f32 * factor).round() as u8;
        let g = (og as f32 * inv_factor + mg as f32 * factor).round() as u8;
        let b = (ob as f32 * inv_factor + mb as f32 * factor).round() as u8;
        let a = (oa as f32 * inv_factor + ma as f32 * factor).round() as u8;

        Rgba([r, g, b, a])
    }

    pub fn draw_arrow(&mut self, start: (u32, u32), end: (u32, u32)) {
        self.arrow_start = Some(start);
        self.arrow_end = Some(end);

        let mut img = self.original_buffer.clone();

        // 绘制箭头线
        self.draw_line(&mut img, start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);

        // 绘制箭头头部
        self.draw_arrow_head(&mut img, start.0 as i32, start.1 as i32, end.0 as i32, end.1 as i32);

        self.image_buffer = img;
    }

    fn draw_line(&self, img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        let line_width = 3;
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x1;
        let mut y = y1;

        while x != x2 || y != y2 {
            // 绘制带宽度的线
            for dx_offset in -line_width/2..=line_width/2 {
                for dy_offset in -line_width/2..=line_width/2 {
                    let px = x + dx_offset;
                    let py = y + dy_offset;

                    if px >= 0 && px < img.width() as i32 && py >= 0 && py < img.height() as i32 {
                        let pixel = img.get_pixel_mut(px as u32, py as u32);
                        *pixel = Rgba([255, 0, 0, 255]); // 红色箭头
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

    fn draw_arrow_head(&self, img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
        let arrow_size = 15.0;
        let angle = (y2 as f32 - y1 as f32).atan2(x2 as f32 - x1 as f32);

        // 箭头头部三个点
        let points = [
            (x2, y2), // 箭头尖
            (
                (x2 as f32 - arrow_size * (angle - 0.5).cos()) as i32,
                (y2 as f32 - arrow_size * (angle - 0.5).sin()) as i32
            ),
            (
                (x2 as f32 - arrow_size * (angle + 0.5).cos()) as i32,
                (y2 as f32 - arrow_size * (angle + 0.5).sin()) as i32
            ),
        ];

        // 绘制箭头头部三角形
        for i in 0..3 {
            let (px1, py1) = points[i];
            let (px2, py2) = points[(i + 1) % 3];
            self.draw_line(img, px1, py1, px2, py2);
        }
    }

    pub fn clear_arrow(&mut self) {
        self.arrow_start = None;
        self.arrow_end = None;
        self.image_buffer = self.original_buffer.clone();
    }

    pub fn reset_to_original(&mut self) {
        self.image_buffer = self.original_buffer.clone();
        self.arrow_start = None;
        self.arrow_end = None;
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
        self.arrow_start.is_some() && self.arrow_end.is_some()
    }
}