use image::{ImageBuffer, Rgba, open, RgbaImage};
use iced::widget::image::Handle as ImageHandle;
use std::cmp;

#[derive(Clone, Debug)]
pub struct ImageProcessor {
    pub image_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    pub original_buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
    pub mosaic_size: u32,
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
            mosaic_size: 10,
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
            mosaic_size: 10,
            arrow_start: None,
            arrow_end: None,
        })
    }

    pub fn apply_mosaic(&mut self, size: u32) {
        let size = size.max(2);
        self.mosaic_size = size;

        let mut img = self.original_buffer.clone();
        let (width, height) = img.dimensions();

        // 应用马赛克效果
        for y in (0..height).step_by(size as usize) {
            for x in (0..width).step_by(size as usize) {
                let block_width = cmp::min(size, width - x);
                let block_height = cmp::min(size, height - y);

                // 计算区块平均颜色
                let (mut r_sum, mut g_sum, mut b_sum, mut count) = (0u32, 0u32, 0u32, 0u32);

                for dy in 0..block_height {
                    for dx in 0..block_width {
                        let pixel = img.get_pixel(x + dx, y + dy);
                        let [r, g, b, _] = pixel.0;
                        r_sum += r as u32;
                        g_sum += g as u32;
                        b_sum += b as u32;
                        count += 1;
                    }
                }

                if count > 0 {
                    let avg_r = (r_sum / count) as u8;
                    let avg_g = (g_sum / count) as u8;
                    let avg_b = (b_sum / count) as u8;

                    // 填充区块为平均颜色
                    for dy in 0..block_height {
                        for dx in 0..block_width {
                            let pixel = img.get_pixel_mut(x + dx, y + dy);
                            *pixel = Rgba([avg_r, avg_g, avg_b, pixel.0[3]]);
                        }
                    }
                }
            }
        }

        self.image_buffer = img;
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
        self.mosaic_size = 10;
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