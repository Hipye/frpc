use crate::image_processor;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug)]
pub enum Message {
    OpenImage,
    SaveImage,
    NewImage,
    ImageLoaded(Result<(PathBuf, image_processor::ImageProcessor), String>),
    ImageSaved(Result<(), String>),
    // 局部马赛克相关消息
    ToggleLocalMosaicMode,
    StartLocalMosaicDrawing,
    EndLocalMosaicDrawing,
    UpdateBrushRadius(u32),
    UpdateBrushIntensity(f32),
    MouseMoved(u32, u32),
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
    // 局部马赛克相关状态
    pub brush_path: Vec<(u32, u32)>,       // 存储笔刷路径点
    pub is_local_mosaic_active: bool,
    pub brush_radius: u32,                 // 笔刷半径
    pub brush_intensity: f32,              // 笔刷强度
    pub last_mouse_position: Option<(u32, u32)>,
    pub is_drawing_local_mosaic: bool,
    pub arrow_end: Option<(u32, u32)>,
    pub status_message: String,
    pub image_info: String,
    pub is_setting_arrow: bool,
    pub arrow_start_x: String,
    pub arrow_start_y: String,
    pub arrow_end_x: String,
    pub arrow_end_y: String,
    pub show_brush_preview: bool,          // 是否显示笔刷预览
    pub brush_preview_position: Option<(u32, u32)>, // 笔刷预览位置
}

impl ImageEditorState {
    pub fn new() -> Self {
        Self {
            processor: None,
            current_file_path: None,
            arrow_start: None,
            brush_path: Vec::new(),
            is_local_mosaic_active: false,
            brush_radius: 20,
            brush_intensity: 0.7,
            last_mouse_position: None,
            is_drawing_local_mosaic: false,
            arrow_end: None,
            status_message: "就绪".to_string(),
            image_info: "未加载图片".to_string(),
            is_setting_arrow: false,
            arrow_start_x: "100".to_string(),
            arrow_start_y: "100".to_string(),
            arrow_end_x: "200".to_string(),
            arrow_end_y: "200".to_string(),
            show_brush_preview: false,
            brush_preview_position: None,
        }
    }

    pub fn update(&mut self, message: Message) -> iced::Command<Message> {
        use Message::*;
        use iced::Command;
        use rfd::AsyncFileDialog;

        match message {
            OpenImage => {
                self.status_message = "正在打开文件对话框...".to_string();
                self.show_brush_preview = false;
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
                self.brush_radius = 20;
                self.brush_intensity = 0.7;
                self.last_mouse_position = None;
                self.is_drawing_local_mosaic = false;
                self.brush_path.clear();
                self.arrow_end = None;
                self.is_setting_arrow = false;
                self.arrow_start_x = "100".to_string();
                self.arrow_start_y = "100".to_string();
                self.arrow_end_x = "200".to_string();
                self.arrow_end_y = "200".to_string();
                self.show_brush_preview = false;
                self.brush_preview_position = None;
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
                        self.brush_radius = 20;
                        self.brush_intensity = 0.7;
                        self.last_mouse_position = None;
                        self.is_drawing_local_mosaic = false;
                        self.brush_path.clear();
                        self.arrow_end = None;
                        self.is_setting_arrow = false;
                        self.arrow_start_x = "100".to_string();
                        self.arrow_start_y = "100".to_string();
                        self.arrow_end_x = "200".to_string();
                        self.arrow_end_y = "200".to_string();
                        self.show_brush_preview = false;
                        self.brush_preview_position = None;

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
                self.show_brush_preview = self.is_local_mosaic_active;
                self.status_message = if self.is_local_mosaic_active {
                    "局部马赛克模式已激活 - 在图片上拖动鼠标涂抹".to_string()
                } else {
                    self.show_brush_preview = false;
                    "局部马赛克模式已禁用".to_string()
                };
                Command::none()
            }

            StartLocalMosaicDrawing => {
                if self.is_local_mosaic_active {
                    self.is_drawing_local_mosaic = true;
                    self.brush_path.clear();
                    self.status_message = "开始涂抹马赛克...".to_string();
                    // 开始连续的鼠标持有处理
                    Command::perform(
                        async {
                            tokio::time::sleep(Duration::from_millis(16)).await; // 约60fps
                        },
                        |_| Message::OnMouseHold
                    )
                } else {
                    self.status_message = "请先启用局部马赛克模式".to_string();
                    Command::none()
                }
            }

            EndLocalMosaicDrawing => {
                self.is_drawing_local_mosaic = false;
                // 应用最终的路径
                self.apply_brush_path();
                self.brush_path.clear();
                self.last_mouse_position = None;
                self.status_message = "涂抹完成".to_string();
                Command::none()
            }

            MouseMoved(x, y) => {
                // 更新笔刷预览位置
                if self.is_local_mosaic_active {
                    self.show_brush_preview = true;
                    self.brush_preview_position = Some((x, y));
                }

                if self.is_local_mosaic_active && self.is_drawing_local_mosaic {
                    // 添加点到笔刷路径
                    self.brush_path.push((x, y));
                    self.last_mouse_position = Some((x, y));

                    // 如果路径较长，可以插值以获得更平滑的效果
                    if self.brush_path.len() >= 2 {
                        let last_point = self.brush_path[self.brush_path.len() - 2];
                        let current_point = (x, y);

                        // 计算两点之间的距离
                        let dx = current_point.0 as i32 - last_point.0 as i32;
                        let dy = current_point.1 as i32 - last_point.1 as i32;
                        let distance = ((dx * dx + dy * dy) as f32).sqrt();

                        // 如果距离较大，添加插值点
                        if distance > self.brush_radius as f32 / 2.0 {
                            let steps = (distance / (self.brush_radius as f32 / 4.0)).ceil() as i32;
                            for i in 1..steps {
                                let t = i as f32 / steps as f32;
                                let interp_x = last_point.0 as f32 + dx as f32 * t;
                                let interp_y = last_point.1 as f32 + dy as f32 * t;
                                self.brush_path.push((interp_x as u32, interp_y as u32));
                            }
                        }
                    }

                    // 每积累一定数量的点就应用一次马赛克
                    if self.brush_path.len() >= 10 {
                        self.apply_brush_path();
                    }
                }

                Command::none()
            }

            OnMouseHold => {
                if self.is_local_mosaic_active && self.is_drawing_local_mosaic {
                    // 继续收集鼠标位置
                    if let Some((x, y)) = self.last_mouse_position {
                        self.brush_path.push((x, y));

                        // 每积累一定数量的点就应用一次马赛克
                        if self.brush_path.len() >= 8 {
                            self.apply_brush_path();
                        }
                    }
                }

                // 继续请求下一个时间片
                if self.is_drawing_local_mosaic {
                    Command::perform(
                        async {
                            tokio::time::sleep(Duration::from_millis(16)).await; // 约60fps
                        },
                        |_| Message::OnMouseHold
                    )
                } else {
                    Command::none()
                }
            }

            UpdateBrushRadius(radius) => {
                self.brush_radius = radius.clamp(5, 100);
                self.status_message = format!("笔刷半径: {}", self.brush_radius);
                Command::none()
            }

            UpdateBrushIntensity(intensity) => {
                self.brush_intensity = intensity.clamp(0.0, 1.0);
                self.status_message = format!("笔刷强度: {:.1}", self.brush_intensity);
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
                    self.arrow_start = None;
                    self.arrow_end = None;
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
                    self.is_local_mosaic_active = false;
                    self.show_brush_preview = false;
                    self.arrow_start = None;
                    self.arrow_end = None;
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

    /// 应用当前的笔刷路径到图片
    fn apply_brush_path(&mut self) {
        if self.brush_path.is_empty() {
            return;
        }

        if let Some(processor) = &mut self.processor {
            // 应用整个路径
            processor.apply_brush_mosaic(
                &self.brush_path,
                self.brush_radius,
                self.brush_intensity
            );

            // 保留最近几个点以确保连续性，但清除大部分点以保持性能
            if self.brush_path.len() > 5 {
                let last_points = self.brush_path.split_off(self.brush_path.len() - 3);
                self.brush_path = last_points;
            } else {
                self.brush_path.clear();
            }
        }
    }
}