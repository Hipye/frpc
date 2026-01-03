use crate::image_processor;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum Message {
    OpenImage,
    SaveImage,
    NewImage,
    ImageLoaded(Result<(PathBuf, image_processor::ImageProcessor), String>),
    ImageSaved(Result<(), String>),
    ToggleLocalMosaicMode,
    ToggleArrowMode,
    MousePressed,
    MouseReleased,
    UpdateBrushRadius(u32),
    UpdateBrushIntensity(f32),
    UpdateArrowWidth(f32),
    MouseMoved(iced::Point),
    OnMouseHold,
    StartArrowMode,
    UpdateArrowStartX(String),
    UpdateArrowStartY(String),
    UpdateArrowEndX(String),
    UpdateArrowEndY(String),
    DrawArrow,
    ClearArrow,
    ResetImage,
    CancelArrow,
}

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
    
    // 新的坐标追踪字段
    pub last_mouse_event: Option<MouseEvent>,
    pub image_layout_info: Option<ImageLayoutInfo>,
}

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

impl ImageEditorState {
    pub fn new() -> Self {
        Self {
            processor: None,
            current_file_path: None,
            arrow_start: None,
            brush_path: Vec::new(),
            is_local_mosaic_active: false,
            is_arrow_mode_active: false,
            brush_radius: 20,
            brush_intensity: 0.7,
            arrow_width: 6.0,
            is_drawing_local_mosaic: false,
            is_drawing_arrow: false,
            arrow_end: None,
            temp_arrow_end: None,
            status_message: "就绪".to_string(),
            image_info: "未加载图片".to_string(),
            is_setting_arrow: false,
            arrow_start_x: "100".to_string(),
            arrow_start_y: "100".to_string(),
            arrow_end_x: "200".to_string(),
            arrow_end_y: "200".to_string(),
            cursor_size: 20.0,
            last_mouse_event: None,
            image_layout_info: None,
        }
    }

    pub fn update(&mut self, message: Message) -> iced::Command<Message> {
        use Message::*;
        use iced::Command;
        use rfd::AsyncFileDialog;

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
                self.current_file_path = None;
                self.arrow_start = None;
                self.is_local_mosaic_active = false;
                self.is_arrow_mode_active = false;
                self.brush_radius = 20;
                self.brush_intensity = 0.7;
                self.is_drawing_local_mosaic = false;
                self.is_drawing_arrow = false;
                self.brush_path.clear();
                self.arrow_end = None;
                self.temp_arrow_end = None;
                self.is_setting_arrow = false;
                self.arrow_start_x = "100".to_string();
                self.arrow_start_y = "100".to_string();
                self.arrow_end_x = "200".to_string();
                self.arrow_end_y = "200".to_string();
                self.cursor_size = 20.0;
                self.last_mouse_event = None;
                self.image_layout_info = None;
                self.image_info = "新建图片 (800x600)".to_string();
                self.status_message = "已创建新图片".to_string();
                Command::none()
            }

            ImageLoaded(result) => {
                match result {
                    Ok((path, processor)) => {
                        self.current_file_path = Some(path.clone());
                        self.processor = Some(processor);
                        self.arrow_start = None;
                        self.is_local_mosaic_active = false;
                        self.is_arrow_mode_active = false;
                        self.brush_radius = 20;
                        self.brush_intensity = 0.7;
                        self.is_drawing_local_mosaic = false;
                        self.is_drawing_arrow = false;
                        self.brush_path.clear();
                        self.arrow_end = None;
                        self.temp_arrow_end = None;
                        self.is_setting_arrow = false;
                        self.arrow_start_x = "100".to_string();
                        self.arrow_start_y = "100".to_string();
                        self.arrow_end_x = "200".to_string();
                        self.arrow_end_y = "200".to_string();
                        self.cursor_size = 20.0;
                        self.last_mouse_event = None;
                        self.image_layout_info = None;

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
                    self.arrow_start = None;
                    self.arrow_end = None;
                    self.temp_arrow_end = None;
                    self.status_message = "箭头模式已激活 - 按住鼠标拖动绘制箭头".to_string();
                } else {
                    self.is_drawing_arrow = false;
                    self.status_message = "箭头模式已禁用".to_string();
                }
                Command::none()
            }

            MousePressed => {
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
                        } else {
                            self.status_message = "请先启用马赛克或箭头模式".to_string();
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

            MouseReleased => {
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
                        self.arrow_start = None;
                        self.temp_arrow_end = None;
                    }
                }
                Command::none()
            }

            MouseMoved(point) => {
                let screen_x = point.x;
                let screen_y = point.y;
                // 记录鼠标事件
                self.last_mouse_event = Some(MouseEvent {
                    screen_x,
                    screen_y,
                    timestamp: Instant::now(),
                });
                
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
                    }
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
                self.arrow_start = None;
                self.arrow_end = None;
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

            DrawArrow => {
                let start_x = self.arrow_start_x.parse::<u32>().unwrap_or(0);
                let start_y = self.arrow_start_y.parse::<u32>().unwrap_or(0);
                let end_x = self.arrow_end_x.parse::<u32>().unwrap_or(0);
                let end_y = self.arrow_end_y.parse::<u32>().unwrap_or(0);

                if let Some(processor) = &mut self.processor {
                    let (width, height) = processor.dimensions();

                    // 检查坐标是否在图片范围内
                    if start_x < width && start_y < height && end_x < width && end_y < height {
                        processor.draw_arrow((start_x, start_y), (end_x, end_y));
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
                    self.arrow_start = None;
                    self.arrow_end = None;
                    self.temp_arrow_end = None;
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
                    self.arrow_start = None;
                    self.arrow_end = None;
                    self.temp_arrow_end = None;
                    self.is_setting_arrow = false;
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

    /// 将屏幕坐标转换为图片坐标
    fn screen_to_image_coords(&self, screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
        if let Some(layout) = &self.image_layout_info {
            let (img_pos_x, img_pos_y) = layout.image_position;
            let (img_width, img_height) = layout.image_size;
            let (orig_width, orig_height) = layout.image_original_size;
            
            // 计算相对于图片左上角的坐标
            let relative_x = screen_x - img_pos_x;
            let relative_y = screen_y - img_pos_y;
            
            // 检查是否在图片区域内
            if relative_x >= 0.0 && relative_x <= img_width && 
               relative_y >= 0.0 && relative_y <= img_height {
                
                // 计算缩放比例
                let scale_x = orig_width as f32 / img_width;
                let scale_y = orig_height as f32 / img_height;
                
                // 转换为图片像素坐标
                let pixel_x = (relative_x * scale_x).clamp(0.0, orig_width as f32 - 1.0);
                let pixel_y = (relative_y * scale_y).clamp(0.0, orig_height as f32 - 1.0);
                
                Some((pixel_x as u32, pixel_y as u32))
            } else {
                None
            }
        } else if let Some(processor) = &self.processor {
            // 如果没有布局信息，直接使用鼠标坐标作为图片坐标（简化模式）
            let (orig_width, orig_height) = processor.dimensions();
            let pixel_x = screen_x.clamp(0.0, orig_width as f32 - 1.0);
            let pixel_y = screen_y.clamp(0.0, orig_height as f32 - 1.0);
            
            log::warn!("使用简化坐标转换: ({:.1}, {:.1}) -> ({}, {})", 
                      screen_x, screen_y, pixel_x as u32, pixel_y as u32);
            
            Some((pixel_x as u32, pixel_y as u32))
        } else {
            None
        }
    }
}