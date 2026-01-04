use std::time::Instant;

#[derive(Clone, Debug)]
pub struct MouseEvent {
    pub screen_x: f32,
    pub screen_y: f32,
    pub timestamp: Instant,
}

#[derive(Clone, Debug)]
pub struct ImageLayoutInfo {
    pub image_position: (f32, f32),  // 图片在窗口中的位置 (x, y)
    pub image_size: (f32, f32),      // 图片的显示尺寸 (width, height)
    pub image_original_size: (u32, u32),  // 图片的原始像素尺寸
}
