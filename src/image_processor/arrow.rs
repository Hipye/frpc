use image::{ImageBuffer, Rgba};
use crate::image_processor::drawing::DrawingProcessor;

/// 箭头处理相关函数
pub struct ArrowProcessor;

impl ArrowProcessor {
    /// 在图像上绘制箭头 (内部调用)
    pub fn draw_arrow_to_image_internal(
        image_buffer: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
        start: (u32, u32),
        end: (u32, u32),
        arrow_width: f32,
    ) {
        let (x1, y1) = (start.0 as i32, start.1 as i32);
        let (x2, y2) = (end.0 as i32, end.1 as i32);

        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let length = (dx * dx + dy * dy).sqrt();

        if length < 5.0 {
            return;
        }

        // 箭头大小根据线宽动态调整
        let arrow_size = (arrow_width * 3.0).max(10.0).min(length * 0.4).min(40.0);

        // 缩短线条，使其不超出箭头头部
        // 线条结束在箭头头部的 1/3 处，这样可以被箭头头部完美覆盖
        let shorten_len = arrow_size * 0.5;
        let line_end_x = x2 as f32 - (dx / length) * shorten_len;
        let line_end_y = y2 as f32 - (dy / length) * shorten_len;

        // 绘制粗线
        DrawingProcessor::draw_thick_line_antialiased(image_buffer, x1, y1, line_end_x as i32, line_end_y as i32, arrow_width);

        // 绘制箭头头部
        DrawingProcessor::draw_arrow_head_antialiased(image_buffer, x1, y1, x2, y2, arrow_width);
    }

    /// 获取带箭头的预览图像
    pub fn get_preview_with_arrow(
        image_buffer: &ImageBuffer<Rgba<u8>, Vec<u8>>,
        start: (u32, u32),
        end: (u32, u32),
        arrow_width: f32,
    ) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        let mut preview = image_buffer.clone();

        let (x1, y1) = (start.0 as i32, start.1 as i32);
        let (x2, y2) = (end.0 as i32, end.1 as i32);

        let dx = (x2 - x1) as f32;
        let dy = (y2 - y1) as f32;
        let length = (dx * dx + dy * dy).sqrt();

        if length >= 5.0 {
            // 箭头大小根据线宽动态调整
            let arrow_size = (arrow_width * 3.0).max(10.0).min(length * 0.4).min(40.0);

            // 缩短线条，使其不超出箭头头部
            let shorten_len = arrow_size * 0.5;
            let line_end_x = x2 as f32 - (dx / length) * shorten_len;
            let line_end_y = y2 as f32 - (dy / length) * shorten_len;

            let nx = -dy / length;
            let ny = dx / length;
            let half_width = arrow_width / 2.0;

            // 使用缩短后的终点
            let p1 = (x1 as f32 + nx * half_width, y1 as f32 + ny * half_width);
            let p2 = (x1 as f32 - nx * half_width, y1 as f32 - ny * half_width);
            let p3 = (line_end_x - nx * half_width, line_end_y - ny * half_width);
            let p4 = (line_end_x + nx * half_width, line_end_y + ny * half_width);
            let color = Rgba([255, 0, 0, 255]);

            DrawingProcessor::fill_triangle_antialiased(&mut preview,
                (p1.0 as i32, p1.1 as i32),
                (p2.0 as i32, p2.1 as i32),
                (p3.0 as i32, p3.1 as i32),
                color);
            DrawingProcessor::fill_triangle_antialiased(&mut preview,
                (p1.0 as i32, p1.1 as i32),
                (p3.0 as i32, p3.1 as i32),
                (p4.0 as i32, p4.1 as i32),
                color);
        } else if length >= 1.0 {
            // 太短的线，不画箭头头部
            DrawingProcessor::draw_line_antialiased(&mut preview, x1, y1, x2, y2);
        }

        if length >= 5.0 {
            // 绘制箭头头部
            DrawingProcessor::draw_arrow_head_antialiased(&mut preview, x1, y1, x2, y2, arrow_width);
        }

        preview
    }
}
