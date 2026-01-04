use image::{Rgba, RgbaImage};

/// 抗锯齿绘制相关函数
pub struct DrawingProcessor;

impl DrawingProcessor {
    /// 绘制抗锯齿像素
    pub fn plot_pixel_antialiased(img: &mut RgbaImage, x: i32, y: i32, intensity: f32, color: &Rgba<u8>) {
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

    /// 检查点是否在三角形内（重心坐标法）
    pub fn is_point_in_triangle(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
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

    /// 填充抗锯齿三角形
    pub fn fill_triangle_antialiased(img: &mut RgbaImage, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), color: Rgba<u8>) {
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

    /// 绘制抗锯齿直线（Bresenham算法改进版）
    pub fn draw_line_antialiased(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32) {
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
    pub fn draw_arrow_head_antialiased(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32, line_width: f32) {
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

    /// 绘制粗线（使用三角形填充）
    pub fn draw_thick_line_antialiased(img: &mut RgbaImage, x1: i32, y1: i32, x2: i32, y2: i32, width: f32) {
        if width <= 1.0 {
            Self::draw_line_antialiased(img, x1, y1, x2, y2);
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
        Self::fill_triangle_antialiased(img,
            (p1.0 as i32, p1.1 as i32),
            (p2.0 as i32, p2.1 as i32),
            (p3.0 as i32, p3.1 as i32),
            color);
        Self::fill_triangle_antialiased(img,
            (p1.0 as i32, p1.1 as i32),
            (p3.0 as i32, p3.1 as i32),
            (p4.0 as i32, p4.1 as i32),
            color);
    }
}
