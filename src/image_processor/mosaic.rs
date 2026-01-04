use image::{ImageBuffer, Rgba};
use rayon::prelude::*;
use std::sync::{Arc, Mutex};
use crate::image_processor::rect::Rect;

pub const MULTI_THREAD_THRESHOLD: u32 = 1_000_000;

/// 马赛克计算缓存，避免重复计算
#[derive(Debug, Clone)]
pub struct MosaicCache {
    pub block_size: u32,
    pub average_colors: Vec<Rgba<u8>>,
    pub region: Rect,
}

impl MosaicCache {
    pub fn new(region: Rect, block_size: u32) -> Self {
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

/// 马赛克处理相关函数
pub struct MosaicProcessor;

impl MosaicProcessor {
    /// 计算马赛克块大小
    pub fn calculate_block_size(intensity: f32) -> u32 {
        4 + (intensity * 8.0) as u32
    }

    /// 计算受影响的矩形区域
    pub fn calculate_affected_rect(center_x: u32, center_y: u32, radius: u32, width: u32, height: u32) -> Rect {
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
    pub fn union_rects(a: &Rect, b: &Rect) -> Rect {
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
    pub fn fill_mosaic_cache(
        cache: &mut MosaicCache,
        src_buffer: &ImageBuffer<Rgba<u8>, Vec<u8>>,
        img_width: u32,
        img_height: u32,
    ) {
        let block_size = cache.block_size;
        let region = cache.region;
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

    /// 静态版本的像素混合，用于并行处理
    pub fn blend_pixels_static(original: &Rgba<u8>, mosaic: &Rgba<u8>, factor: f32) -> Rgba<u8> {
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

    /// 优化的大规模马赛克应用
    pub fn apply_mosaic_path_optimized(
        image_buffer: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
        cache: &MosaicCache,
        path: &[(u32, u32)],
        radius: u32,
        intensity: f32,
        img_width: u32,
        img_height: u32,
    ) {
        let block_size = cache.block_size;
        let region = cache.region;
        let use_multi_thread = (img_width * img_height) > MULTI_THREAD_THRESHOLD;

        let block_count_x = (region.width + block_size - 1) / block_size;
        let block_count_y = (region.height + block_size - 1) / block_size;
        let radius_f32 = radius as f32;

        // 将路径点转换为 f32 以减少循环内的开销
        let path_f32: Vec<(f32, f32)> = path.iter()
            .map(|&(x, y)| (x as f32, y as f32))
            .collect();

        if use_multi_thread {
            let buffer_arc = Arc::new(Mutex::new(image_buffer));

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
                            let pixel = image_buffer.get_pixel(x, y);
                            let blended = Self::blend_pixels_static(pixel, avg_color, max_blend);
                            image_buffer.put_pixel(x, y, blended);
                        }
                    }
                }
            }
        }
    }
}
