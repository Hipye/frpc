use std::time::Instant;

#[derive(Clone, Debug, PartialEq)]
pub enum InputType {
    Mouse,
    Touch,
    Pen,
}

#[derive(Clone, Debug)]
pub struct DeviceConfig {
    pub dpi: f32,
    pub screen_scale: f32,
    pub refresh_rate: f32,
    pub calibration_offset: (f32, f32), // (x, y) offset for manual calibration
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            dpi: 96.0,
            screen_scale: 1.0,
            refresh_rate: 60.0,
            calibration_offset: (0.0, 0.0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MouseEvent {
    pub screen_x: f32,
    pub screen_y: f32,
    pub pressure: f32,
    pub tilt: (f32, f32),
    pub input_type: InputType,
    pub timestamp: Instant,
}

#[derive(Clone, Debug)]
pub struct ImageLayoutInfo {
    pub image_position: (f32, f32),  // 图片在窗口中的位置 (x, y)
    pub image_size: (f32, f32),      // 图片的显示尺寸 (width, height)
    pub image_original_size: (u32, u32),  // 图片的原始像素尺寸
}

#[derive(Clone, Debug)]
pub struct TextAnnotation {
    pub id: usize,
    pub text: String,
    pub x: u32,
    pub y: u32,
    pub size: f32,
    pub color: [f32; 3], // RGB [0.0, 1.0]
}

#[derive(Clone, Debug)]
pub struct TextDialogState {
    pub content: String,
    pub size: f32,
    pub color: [f32; 3],
    pub x: u32,
    pub y: u32,
    pub editing_id: Option<usize>,
}
