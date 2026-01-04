use crate::image_processor;
use std::path::PathBuf;
use std::time::{Duration, Instant};

mod message;
pub mod structures;

pub use message::Message;
pub use structures::{MouseEvent, ImageLayoutInfo, InputType, TextAnnotation, TextDialogState};

#[derive(Clone)]
pub struct ImageEditorState {
    pub processor: Option<image_processor::ImageProcessor>,
    pub current_file_path: Option<PathBuf>,
    pub arrow_start: Option<(u32, u32)>,
    pub brush_path: Vec<(u32, u32)>,
    pub is_local_mosaic_active: bool,
    pub is_arrow_mode_active: bool,
    pub brush_radius: u32,
    pub brush_intensity: f32,
    pub arrow_width: f32,
    pub is_drawing_local_mosaic: bool,
    pub is_drawing_arrow: bool,
    pub arrow_end: Option<(u32, u32)>,
    pub temp_arrow_end: Option<(u32, u32)>,
    pub status_message: String,
    pub image_info: String,
    pub is_setting_arrow: bool,
    pub arrow_start_x: String,
    pub arrow_start_y: String,
    pub arrow_end_x: String,
    pub arrow_end_y: String,
    pub cursor_size: f32,
    pub cursor_offset: (f32, f32),
    pub current_scale: f32,
    pub user_zoom: f32,  // 用户自定义缩放因子，1.0 = 原始大小

    pub last_mouse_event: Option<MouseEvent>,
    pub image_layout_info: Option<ImageLayoutInfo>,
    pub input_manager: image_processor::InputManager,

    // Crop State
    pub is_crop_mode_active: bool,
    pub is_selecting_crop: bool,
    pub crop_start: Option<(u32, u32)>,
    pub crop_end: Option<(u32, u32)>,

    // Performance and Animation
    pub arrow_pos: iced::Point,
    pub target_arrow_pos: iced::Point,
    pub last_tick: Instant,
    pub fps: f32,
    pub mosaic_granularity: u32,
    pub performance_warning: bool,
    pub auto_degrade_active: bool,

    // Text Annotation State
    pub is_text_mode_active: bool,
    pub text_annotations: Vec<TextAnnotation>,
    pub text_dialog: Option<TextDialogState>,
    pub dragging_text_id: Option<usize>,
    pub next_text_id: usize,
    pub last_click_info: Option<(Instant, u32, u32)>, // Time and (x, y) for double click
}

impl ImageEditorState {
    pub fn new() -> Self {
        Self {
            processor: Option::None,
            current_file_path: Option::None,
            arrow_start: Option::None,
            brush_path: Vec::new(),
            is_local_mosaic_active: false,
            is_arrow_mode_active: false,
            brush_radius: 20,
            brush_intensity: 0.7,
            arrow_width: 6.0,
            is_drawing_local_mosaic: false,
            is_drawing_arrow: false,
            arrow_end: Option::None,
            temp_arrow_end: Option::None,
            status_message: "就绪".to_string(),
            image_info: "未加载图片".to_string(),
            is_setting_arrow: false,
            arrow_start_x: "100".to_string(),
            arrow_start_y: "100".to_string(),
            arrow_end_x: "200".to_string(),
            arrow_end_y: "200".to_string(),
            cursor_size: 20.0,
            cursor_offset: (0.0, 0.0),
            current_scale: 1.0,
            user_zoom: 1.0,
            last_mouse_event: Option::None,
            image_layout_info: Option::None,
            input_manager: image_processor::InputManager::new(structures::DeviceConfig::default()),

            is_crop_mode_active: false,
            is_selecting_crop: false,
            crop_start: Option::None,
            crop_end: Option::None,

            arrow_pos: iced::Point::ORIGIN,
            target_arrow_pos: iced::Point::ORIGIN,
            last_tick: Instant::now(),
            fps: 0.0,
            mosaic_granularity: 10,
            performance_warning: false,
            auto_degrade_active: false,

            is_text_mode_active: false,
            text_annotations: Vec::new(),
            text_dialog: Option::None,
            dragging_text_id: Option::None,
            next_text_id: 1,
            last_click_info: Option::None,
        }
    }

    pub fn update(&mut self, message: Message) -> iced::Command<Message> {
        use iced::Command;
        use rfd::AsyncFileDialog;
        use Message::*;

        match message {
            OpenImage => {
                self.status_message = "正在打开文件对话框...".to_string();
                Command::perform(
                    async {
                        let file = AsyncFileDialog::new()
                            .add_filter("图片文件", &["png", "jpg", "jpeg", "bmp", "gif"])
                            .pick_file()
                            .await;

                        file.map(|f| {
                            let path = f.path().to_path_buf();
                            let path_str = path.to_string_lossy();
                            image_processor::ImageProcessor::load_from_path(&path_str)
                                .map(|processor| (path, processor))
                                .map_err(|e| format!("加载图片失败: {}", e))
                        })
                        .unwrap_or_else(|| Err("未选择文件".to_string()))
                    },
                    ImageLoaded,
                )
            }

            SaveImage => {
                if let Some(processor) = &self.processor {
                    self.status_message = "正在保存图片...".to_string();
                    let processor_clone = processor.clone();

                    Command::perform(
                        async move {
                            let file = AsyncFileDialog::new()
                                .add_filter("PNG", &["png"])
                                .add_filter("JPEG", &["jpg", "jpeg"])
                                .add_filter("BMP", &["bmp"])
                                .save_file()
                                .await;

                            file.map(|f| {
                                let path_str = f.path().to_string_lossy();
                                processor_clone.save_to_path(&path_str)
                                    .map_err(|e| format!("保存图片失败: {}", e))
                            })
                            .unwrap_or_else(|| Err("取消保存".to_string()))
                        },
                        ImageSaved,
                    )
                } else {
                    self.status_message = "没有图片可保存".to_string();
                    Command::none()
                }
            }

            NewImage => {
                self.processor = Some(image_processor::ImageProcessor::new(800, 600));
                self.current_file_path = Option::None;
                self.arrow_start = Option::None;
                self.is_local_mosaic_active = false;
                self.is_arrow_mode_active = false;
                self.brush_radius = 20;
                self.brush_intensity = 0.7;
                self.is_drawing_local_mosaic = false;
                self.is_drawing_arrow = false;
                self.brush_path.clear();
                self.arrow_end = Option::None;
                self.temp_arrow_end = Option::None;
                self.is_setting_arrow = false;
                self.arrow_start_x = "100".to_string();
                self.arrow_start_y = "100".to_string();
                self.arrow_end_x = "200".to_string();
                self.arrow_end_y = "200".to_string();
                self.cursor_size = 20.0;
                self.cursor_offset = (0.0, 0.0);
                self.current_scale = 1.0;
                self.user_zoom = 1.0;
                self.last_mouse_event = Option::None;
                self.image_layout_info = Option::None;
                self.image_info = "新建图片 (800x600)".to_string();
                self.status_message = "已创建新图片".to_string();
                Command::none()
            }

            ImageLoaded(result) => {
                match result {
                    Ok((path, processor)) => {
                        self.current_file_path = Some(path.clone());
                        self.processor = Some(processor);
                        self.arrow_start = Option::None;
                        self.is_local_mosaic_active = false;
                        self.is_arrow_mode_active = false;
                        self.brush_radius = 20;
                        self.brush_intensity = 0.7;
                        self.is_drawing_local_mosaic = false;
                        self.is_drawing_arrow = false;
                        self.brush_path.clear();
                        self.arrow_end = Option::None;
                        self.temp_arrow_end = Option::None;
                        self.is_setting_arrow = false;
                        self.arrow_start_x = "100".to_string();
                        self.arrow_start_y = "100".to_string();
                        self.arrow_end_x = "200".to_string();
                        self.arrow_end_y = "200".to_string();
                        self.cursor_size = 20.0;
                        self.cursor_offset = (0.0, 0.0);
                        self.current_scale = 1.0;
                        self.user_zoom = 1.0;
                        self.last_mouse_event = Option::None;
                        self.image_layout_info = Option::None;

                        if let Some(proc) = &self.processor {
                            let (width, height) = proc.dimensions();
                            log::info!("图片加载成功: {} ({}x{})", path.display(), width, height);

                            self.image_info = format!(
                                "{} ({}x{})",
                                path.display(),
                                width,
                                height
                            );
                        }

                        self.status_message = "图片加载成功".to_string();
                    }
                    Err(e) => {
                        log::error!("图片加载失败: {}", e);
                        self.status_message = e;
                    }
                }
                Command::none()
            }

            ImageSaved(result) => {
                match result {
                    Ok(()) => self.status_message = "图片保存成功".to_string(),
                    Err(e) => self.status_message = e,
                }
                Command::none()
            }

            ToggleLocalMosaicMode => {
                self.is_local_mosaic_active = !self.is_local_mosaic_active;
                if self.is_local_mosaic_active {
                    self.is_arrow_mode_active = false;
                    self.is_crop_mode_active = false;
                    self.crop_start = Option::None;
                    self.crop_end = Option::None;
                }
                self.status_message = if self.is_local_mosaic_active {
                    "局部马赛克模式已激活 - 在图片上拖动鼠标涂抹".to_string()
                } else {
                    "局部马赛克模式已禁用".to_string()
                };
                Command::none()
            }

            ToggleArrowMode => {
                self.is_arrow_mode_active = !self.is_arrow_mode_active;
                if self.is_arrow_mode_active {
                    self.is_local_mosaic_active = false;
                    self.is_crop_mode_active = false;
                    self.crop_start = Option::None;
                    self.crop_end = Option::None;
                    self.arrow_start = Option::None;
                    self.arrow_end = Option::None;
                    self.temp_arrow_end = Option::None;
                    self.status_message = "箭头模式已激活 - 按住鼠标拖动绘制箭头".to_string();
                } else {
                    self.is_drawing_arrow = false;
                    self.status_message = "箭头模式已禁用".to_string();
                }
                Command::none()
            }

            ToggleCropMode => {
                if self.is_crop_mode_active {
                    // 如果有选区，则执行裁剪
                    if self.crop_start.is_some() && self.crop_end.is_some() {
                        return Command::perform(async {}, |_| Message::PerformCrop);
                    }
                    
                    // 否则直接退出
                    self.is_crop_mode_active = false;
                    self.is_selecting_crop = false;
                    self.crop_start = Option::None;
                    self.crop_end = Option::None;
                    self.status_message = "裁剪模式已禁用".to_string();
                } else {
                    self.is_crop_mode_active = true;
                    self.is_local_mosaic_active = false;
                    self.is_arrow_mode_active = false;
                    self.crop_start = Option::None;
                    self.crop_end = Option::None;
                    self.status_message = "裁剪模式已激活 - 拖动鼠标选择区域".to_string();
                }
                Command::none()
            }

            PerformCrop => {
                if let (Some(start), Some(end)) = (self.crop_start, self.crop_end) {
                    let x = start.0.min(end.0);
                    let y = start.1.min(end.1);
                    let width = (start.0 as i32 - end.0 as i32).abs() as u32;
                    let height = (start.1 as i32 - end.1 as i32).abs() as u32;

                    if width > 0 && height > 0 {
                        if let Some(processor) = &mut self.processor {
                            processor.crop(x, y, width, height);
                            self.status_message = format!("裁剪完成: {}x{}", width, height);
                            
                            // 更新图片信息
                             let (new_w, new_h) = processor.dimensions();
                             if let Some(path) = &self.current_file_path {
                                 self.image_info = format!(
                                     "{} ({}x{})",
                                     path.display(),
                                     new_w,
                                     new_h
                                 );
                             } else {
                                 self.image_info = format!(
                                     "未保存图片 ({}x{})",
                                     new_w,
                                     new_h
                                 );
                             }
                        }
                    }
                }
                self.is_crop_mode_active = false;
                self.crop_start = Option::None;
                self.crop_end = Option::None;
                Command::none()
            }

            CancelCrop => {
                self.is_crop_mode_active = false;
                self.crop_start = Option::None;
                self.crop_end = Option::None;
                self.status_message = "已取消裁剪".to_string();
                Command::none()
            }

            MousePressed(scale) => {
                self.current_scale = scale;
                // Get mouse position from last event
                if let Some(event) = &self.last_mouse_event {
                    let screen_x = event.screen_x;
                    let screen_y = event.screen_y;
                    log::info!("MousePressed - 屏幕坐标: ({:.1}, {:.1})", screen_x, screen_y);

                    // 转换为图片坐标
                    if let Some((img_x, img_y)) = self.screen_to_image_coords(screen_x, screen_y) {
                        log::info!("MousePressed - 图片坐标: ({}, {})", img_x, img_y);

                        if self.is_local_mosaic_active {
                            self.is_drawing_local_mosaic = true;
                            self.brush_path.clear();
                            self.brush_path.push((img_x, img_y)); // 记录起点
                            self.status_message = format!("开始涂抹马赛克... 图片({}, {})", img_x, img_y);

                            Command::perform(
                                async {
                                    tokio::time::sleep(Duration::from_millis(16)).await;
                                },
                                |_| Message::OnMouseHold
                            )
                        } else if self.is_arrow_mode_active {
                            self.is_drawing_arrow = true;
                            self.arrow_start = Some((img_x, img_y));
                            self.temp_arrow_end = Some((img_x, img_y));
                            self.status_message = format!("开始绘制箭头: ({}, {})", img_x, img_y);
                            Command::none()
                        } else if self.is_crop_mode_active {
                            self.is_selecting_crop = true;
                            self.crop_start = Some((img_x, img_y));
                            self.crop_end = Some((img_x, img_y));
                            self.status_message = format!("开始选择区域: ({}, {})", img_x, img_y);
                            Command::none()
                        } else if self.is_text_mode_active {
                            // 检查是否点击了现有文字
                            let mut clicked_text_id: Option<usize> = Option::None;
                            for anno in self.text_annotations.iter().rev() {
                                // 简单的碰撞检测：基于坐标和字号
                                // 假设宽度大约是 字符数 * 字号 * 0.6
                                let width = (anno.text.len() as f32 * anno.size * 0.6) as u32;
                                let height = anno.size as u32;
                                if img_x >= anno.x && img_x <= anno.x + width &&
                                   img_y >= anno.y && img_y <= anno.y + height {
                                    clicked_text_id = Some(anno.id);
                                    break;
                                }
                            }

                            if let Some(id) = clicked_text_id {
                                // 检查双击
                                let now = Instant::now();
                                let is_double_click = if let Some((last_time, last_x, last_y)) = self.last_click_info {
                                    now.duration_since(last_time) < Duration::from_millis(500) &&
                                    (img_x as i32 - last_x as i32).abs() < 5 &&
                                    (img_y as i32 - last_y as i32).abs() < 5
                                } else {
                                    false
                                };

                                self.last_click_info = Some((now, img_x, img_y));

                                if is_double_click {
                                    return Command::perform(async move { id }, Message::EditText);
                                } else {
                                    self.dragging_text_id = Some(id);
                                    self.status_message = "正在拖拽文字...".to_string();
                                    Command::none()
                                }
                            } else {
                                // 点击空白处，打开新文字对话框
                                self.last_click_info = Some((Instant::now(), img_x, img_y));
                                Command::perform(async move { (img_x, img_y) }, |(x, y)| Message::OpenTextDialog(x, y))
                            }
                        } else {
                            self.status_message = "请先启用马赛克、箭头、裁剪或文字模式".to_string();
                            Command::none()
                        }
                    } else {
                        log::warn!("MousePressed - 坐标不在图片范围内");
                        self.status_message = "请点击图片区域".to_string();
                        Command::none()
                    }
                } else {
                    Command::none()
                }
            }

            MouseReleased(scale) => {
                self.current_scale = scale;
                // Get mouse position from last event
                if let Some(event) = &self.last_mouse_event {
                    let screen_x = event.screen_x;
                    let screen_y = event.screen_y;
                    log::info!("MouseReleased - 屏幕坐标: ({:.1}, {:.1})", screen_x, screen_y);

                    if self.is_drawing_local_mosaic {
                        // 添加终点
                        if let Some((img_x, img_y)) = self.screen_to_image_coords(screen_x, screen_y) {
                            self.brush_path.push((img_x, img_y));
                        }

                        self.is_drawing_local_mosaic = false;
                        self.apply_brush_path();
                        self.brush_path.clear();
                        self.status_message = "涂抹完成".to_string();
                    } else if self.is_drawing_arrow {
                        if let Some(end_coords) = self.screen_to_image_coords(screen_x, screen_y) {
                            if let (Some(start), _) = (self.arrow_start, end_coords) {
                                let end = end_coords;
                                if let Some(processor) = &mut self.processor {
                                    processor.add_arrow(start, end);
                                    self.arrow_end = Some(end);
                                    self.status_message = format!("箭头绘制完成: ({}, {}) -> ({}, {})",
                                        start.0, start.1, end.0, end.1);
                                }
                            }
                        }
                        self.is_drawing_arrow = false;
                        self.arrow_start = Option::None;
                        self.temp_arrow_end = Option::None;
                    } else if self.is_selecting_crop {
                        if let Some((img_x, img_y)) = self.screen_to_image_coords(screen_x, screen_y) {
                            self.crop_end = Some((img_x, img_y));
                            self.status_message = "区域选择完成".to_string();
                        }
                        self.is_selecting_crop = false;
                    } else if self.dragging_text_id.is_some() {
                        self.dragging_text_id = Option::None;
                        self.status_message = "文字拖拽完成".to_string();
                    }
                }
                Command::none()
            }

            MouseMoved(point, scale) => {
        let screen_x = point.x;
        let screen_y = point.y;
        self.current_scale = scale;
        
        // 更新目标位置用于平滑跟随
        self.target_arrow_pos = point;

        let raw_event = MouseEvent {
                    screen_x,
                    screen_y,
                    pressure: 1.0,
                    tilt: (0.0, 0.0),
                    input_type: InputType::Mouse,
                    timestamp: Instant::now(),
                };

                // 使用 InputManager 处理坐标（平滑、校准等）
                let processed_event = self.input_manager.process(raw_event);
                
                // 更新坐标为平滑后的值
                let screen_x = processed_event.screen_x;
                let screen_y = processed_event.screen_y;

                // 记录鼠标事件
                self.last_mouse_event = Some(processed_event);

                // 转换为图片坐标
                if let Some((img_x, img_y)) = self.screen_to_image_coords(screen_x, screen_y) {
                    if self.is_local_mosaic_active && self.is_drawing_local_mosaic {
                        // 添加当前点到路径
                        self.brush_path.push((img_x, img_y));

                        // 每积累一定数量的点就处理一次
                        if self.brush_path.len() >= 4 {
                            self.apply_brush_path();
                        }
                    } else if self.is_arrow_mode_active && self.is_drawing_arrow {
                        // 更新临时箭头终点
                        self.temp_arrow_end = Some((img_x, img_y));
                    } else if self.is_crop_mode_active && self.is_selecting_crop {
                        self.crop_end = Some((img_x, img_y));
                    } else if self.dragging_text_id.is_some() {
                        if let Some(id) = self.dragging_text_id {
                            if let Some(anno) = self.text_annotations.iter_mut().find(|a| a.id == id) {
                                anno.x = img_x;
                                anno.y = img_y;
                            }
                        }
                    }
                }

                Command::none()
            }

            MouseWheel(delta) => {
                // 滚轮缩放处理
                // delta > 0: 向上滚动（放大）
                // delta < 0: 向下滚动（缩小）
                // 忽略 delta = 0 的情况（非滚轮事件）
                if delta == 0.0 {
                    return Command::none();
                }

                if let Some(processor) = &self.processor {
                    let (orig_width, orig_height) = processor.dimensions();

                    // 计算新的用户缩放因子
                    // 每次滚动改变 10% 的缩放
                    let zoom_factor = if delta > 0.0 { 1.1 } else { 0.9 };
                    self.user_zoom *= zoom_factor;

                    // 限制缩放范围：0.1x 到 5x
                    self.user_zoom = self.user_zoom.clamp(0.1, 5.0);

                    // 计算显示尺寸
                    let display_scale = processor.display_scale() * self.user_zoom;
                    let display_width = orig_width as f32 * display_scale;
                    let display_height = orig_height as f32 * display_scale;

                    self.status_message = format!(
                        "缩放: {:.0}% (显示: {}x{})",
                        self.user_zoom * 100.0,
                        display_width as u32,
                        display_height as u32
                    );

                    log::info!("滚轮缩放: {:.2}x (display_scale: {:.2}, user_zoom: {:.2})",
                        display_scale, processor.display_scale(), self.user_zoom);
                }

                Command::none()
            }

            OnMouseHold => {
                if self.is_local_mosaic_active && self.is_drawing_local_mosaic {
                    // 使用最后记录的鼠标位置继续绘制
                    if let Some(event) = &self.last_mouse_event {
                        if let Some((img_x, img_y)) = self.screen_to_image_coords(event.screen_x, event.screen_y) {
                            self.brush_path.push((img_x, img_y));

                            // 每积累一定数量的点就处理一次
                            if self.brush_path.len() >= 4 {
                                self.apply_brush_path();
                            }
                        }
                    }
                }

                // 继续请求下一个时间片
                if self.is_drawing_local_mosaic {
                    Command::perform(
                        async {
                            tokio::time::sleep(Duration::from_millis(32)).await; // 约30fps
                        },
                        |_| Message::OnMouseHold
                    )
                } else {
                    Command::none()
                }
            }

            UpdateBrushRadius(radius) => {
                self.brush_radius = radius.clamp(5, 50); // 限制最大半径，减少计算量
                self.status_message = format!("笔刷半径: {}", self.brush_radius);
                Command::none()
            }

            UpdateBrushIntensity(intensity) => {
                self.brush_intensity = intensity.clamp(0.1, 1.0);
                self.status_message = format!("笔刷强度: {:.1}", self.brush_intensity);
                Command::none()
            }

            UpdateArrowWidth(width) => {
                self.arrow_width = width.clamp(1.0, 20.0);
                if let Some(processor) = &mut self.processor {
                    processor.set_arrow_width(self.arrow_width);
                }
                self.status_message = format!("箭头宽度: {:.1}px", self.arrow_width);
                Command::none()
            }

            StartArrowMode => {
                self.is_setting_arrow = true;
                self.arrow_start = Option::None;
                self.arrow_end = Option::None;
                self.status_message = "正在设置箭头坐标...".to_string();
                Command::none()
            }

            UpdateArrowStartX(x) => {
                self.arrow_start_x = x;
                Command::none()
            }

            UpdateArrowStartY(y) => {
                self.arrow_start_y = y;
                Command::none()
            }

            UpdateArrowEndX(x) => {
                self.arrow_end_x = x;
                Command::none()
            }

            UpdateArrowEndY(y) => {
                self.arrow_end_y = y;
                Command::none()
            }

            Tick(now) => {
                let dt = now.duration_since(self.last_tick).as_secs_f32();
                self.last_tick = now;

                if dt > 0.0 {
                    let current_fps = 1.0 / dt;
                    // 指数加权平均，平滑 FPS 显示
                    self.fps = self.fps * 0.9 + current_fps * 0.1;
                }

                // 性能降级策略：如果 FPS 低于 45 且开启了自动降级
                if self.fps < 45.0 && self.fps > 5.0 {
                    self.performance_warning = true;
                    if self.auto_degrade_active && self.mosaic_granularity < 30 {
                        self.mosaic_granularity += 1;
                    }
                } else if self.fps > 55.0 {
                    self.performance_warning = false;
                    if self.auto_degrade_active && self.mosaic_granularity > 10 {
                        self.mosaic_granularity -= 1;
                    }
                }

                // 亚像素级精度的平滑跟随 (Lerp 系数 0.25)
                let lerp_factor = 0.25;
                self.arrow_pos.x = self.arrow_pos.x + (self.target_arrow_pos.x - self.arrow_pos.x) * lerp_factor;
                self.arrow_pos.y = self.arrow_pos.y + (self.target_arrow_pos.y - self.arrow_pos.y) * lerp_factor;

                Command::none()
            }

            UpdateMosaicGranularity(v) => {
                self.mosaic_granularity = v;
                Command::none()
            }

            ToggleAutoDegrade(active) => {
                self.auto_degrade_active = active;
                Command::none()
            }

            // Text Annotation Messages
            ToggleTextMode => {
                self.is_text_mode_active = !self.is_text_mode_active;
                if self.is_text_mode_active {
                    self.is_local_mosaic_active = false;
                    self.is_arrow_mode_active = false;
                    self.is_crop_mode_active = false;
                    self.status_message = "文字注释模式已激活 - 点击图片添加文字".to_string();
                } else {
                    self.status_message = "文字注释模式已禁用".to_string();
                }
                Command::none()
            }

            OpenTextDialog(x, y) => {
                self.text_dialog = Some(TextDialogState {
                    content: "".to_string(),
                    size: 16.0,
                    color: [0.0, 0.0, 0.0], // Black
                    x,
                    y,
                    editing_id: Option::None,
                });
                Command::none()
            }

            CloseTextDialog => {
                self.text_dialog = Option::None;
                Command::none()
            }

            UpdateTextContent(content) => {
                if let Some(dialog) = &mut self.text_dialog {
                    dialog.content = content;
                }
                Command::none()
            }

            UpdateTextSize(size) => {
                if let Some(dialog) = &mut self.text_dialog {
                    dialog.size = size.clamp(8.0, 72.0);
                }
                Command::none()
            }

            UpdateTextColor(color) => {
                if let Some(dialog) = &mut self.text_dialog {
                    dialog.color = color;
                }
                Command::none()
            }

            ConfirmText => {
                if let Some(dialog) = self.text_dialog.take() {
                    if !dialog.content.is_empty() {
                        if let Some(id) = dialog.editing_id {
                            // Update existing
                            if let Some(anno) = self.text_annotations.iter_mut().find(|a| a.id == id) {
                                anno.text = dialog.content;
                                anno.size = dialog.size;
                                anno.color = dialog.color;
                            }
                        } else {
                            // Add new
                            self.text_annotations.push(TextAnnotation {
                                id: self.next_text_id,
                                text: dialog.content,
                                x: dialog.x,
                                y: dialog.y,
                                size: dialog.size,
                                color: dialog.color,
                            });
                            self.next_text_id += 1;
                        }
                    }
                }
                Command::none()
            }

            StartDraggingText(id) => {
                self.dragging_text_id = Some(id);
                Command::none()
            }

            UpdateTextPosition(x, y) => {
                if let Some(id) = self.dragging_text_id {
                    if let Some(anno) = self.text_annotations.iter_mut().find(|a| a.id == id) {
                        anno.x = x;
                        anno.y = y;
                    }
                }
                Command::none()
            }

            StopDraggingText => {
                self.dragging_text_id = Option::None;
                Command::none()
            }

            EditText(id) => {
                if let Some(anno) = self.text_annotations.iter().find(|a| a.id == id) {
                    self.text_dialog = Some(TextDialogState {
                        content: anno.text.clone(),
                        size: anno.size,
                        color: anno.color,
                        x: anno.x,
                        y: anno.y,
                        editing_id: Some(id),
                    });
                }
                Command::none()
            }

            DeleteText(id) => {
                self.text_annotations.retain(|a| a.id != id);
                self.text_dialog = Option::None;
                self.status_message = "已删除文字注释".to_string();
                Command::none()
            }

            Message::None => Command::none(),

            DrawArrow => {
                let start_x = self.arrow_start_x.parse::<u32>().unwrap_or(0);
                let start_y = self.arrow_start_y.parse::<u32>().unwrap_or(0);
                let end_x = self.arrow_end_x.parse::<u32>().unwrap_or(0);
                let end_y = self.arrow_end_y.parse::<u32>().unwrap_or(0);

                if let Some(processor) = &mut self.processor {
                    let (width, height) = processor.dimensions();

                    if start_x < width && start_y < height && end_x < width && end_y < height {
                        processor.add_arrow((start_x, start_y), (end_x, end_y));
                        self.arrow_start = Some((start_x, start_y));
                        self.arrow_end = Some((end_x, end_y));
                        self.is_setting_arrow = false;
                        self.status_message = format!("箭头绘制完成: ({}, {}) -> ({}, {})",
                            start_x, start_y, end_x, end_y);
                    } else {
                        self.status_message = "坐标超出图片范围".to_string();
                    }
                } else {
                    self.status_message = "没有加载图片".to_string();
                }
                Command::none()
            }

            ClearArrow => {
                if let Some(processor) = &mut self.processor {
                    processor.clear_arrow();
                    self.brush_path.clear();
                    self.is_drawing_local_mosaic = false;
                    self.is_drawing_arrow = false;
                    self.arrow_start = Option::None;
                    self.arrow_end = Option::None;
                    self.temp_arrow_end = Option::None;
                    self.is_setting_arrow = false;
                    self.status_message = "已清除箭头".to_string();
                }
                Command::none()
            }

            ResetImage => {
                if let Some(processor) = &mut self.processor {
                    processor.reset_to_original();
                    self.brush_path.clear();
                    self.is_drawing_local_mosaic = false;
                    self.is_drawing_arrow = false;
                    self.is_local_mosaic_active = false;
                    self.is_arrow_mode_active = false;
                    self.arrow_start = Option::None;
                    self.arrow_end = Option::None;
                    self.temp_arrow_end = Option::None;
                    self.is_setting_arrow = false;
                    self.user_zoom = 1.0;  // 重置用户缩放
                    self.status_message = "图片已重置".to_string();
                }
                Command::none()
            }

            CancelArrow => {
                self.is_setting_arrow = false;
                self.status_message = "已取消箭头绘制".to_string();
                Command::none()
            }
        }
    }

    /// 设置图片布局信息（应该在布局计算后调用）
    pub fn set_image_layout_info(&mut self, position: (f32, f32), size: (f32, f32)) {
        if let Some(processor) = &self.processor {
            let original_size = processor.dimensions();
            self.image_layout_info = Some(ImageLayoutInfo {
                image_position: position,
                image_size: size,
                image_original_size: original_size,
            });

            log::info!("图片布局信息: 位置({:.1}, {:.1}), 尺寸({:.1}x{:.1}), 原始尺寸({}x{})",
                      position.0, position.1, size.0, size.1, original_size.0, original_size.1);
        }
    }

    /// 应用当前的笔刷路径到图片
    fn apply_brush_path(&mut self) {
        if self.brush_path.is_empty() {
            return;
        }

        // 累积足够多的点再处理，减少频繁更新
        if self.brush_path.len() < 3 {
            return;
        }

        if let Some(processor) = &mut self.processor {
            // 应用整个路径
            processor.apply_brush_mosaic(
                &self.brush_path,
                self.brush_radius,
                self.brush_intensity
            );

            // 保留最近几个点以确保连续性
            if self.brush_path.len() > 4 {
                let last_points = self.brush_path.split_off(self.brush_path.len() - 2);
                self.brush_path = last_points;
            } else {
                self.brush_path.clear();
            }
        }
    }

    fn screen_to_image_coords(&self, screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
        if let Some(processor) = &self.processor {
            let (orig_width, orig_height) = processor.dimensions();

            // 实际显示缩放 = 图片内部缩放(display_scale) * 用户缩放(user_zoom)
            // current_scale 是从鼠标事件传递过来的，但我们需要考虑用户缩放
            // 重新计算实际的显示缩放
            let actual_scale = processor.display_scale() * self.user_zoom;

            let adjusted_x = screen_x + self.cursor_offset.0;
            let adjusted_y = screen_y + self.cursor_offset.1;

            let pixel_x = (adjusted_x / actual_scale).clamp(0.0, orig_width as f32 - 1.0);
            let pixel_y = (adjusted_y / actual_scale).clamp(0.0, orig_height as f32 - 1.0);

            log::info!("坐标转换: 屏幕({:.1}, {:.1}) -> 图片({}, {}) [实际缩放:{:.3} (内部:{:.3} * 用户:{:.3})]",
                      screen_x, screen_y,
                      pixel_x as u32, pixel_y as u32,
                      actual_scale, processor.display_scale(), self.user_zoom);

            Some((pixel_x as u32, pixel_y as u32))
        } else {
            None
        }
    }
}
