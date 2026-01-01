use crate::image_processor;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use iced::time;

#[derive(Clone, Debug)]
pub enum Message {
    OpenImage,
    SaveImage,
    NewImage,
    ImageLoaded(Result<(PathBuf, image_processor::ImageProcessor), String>),
    ImageSaved(Result<(), String>),
    ApplyMosaic(u32),
    // 局部马赛克相关消息
    StartLocalMosaicMode,
    StartLocalMosaicDrawing,
    EndLocalMosaicDrawing,
    ApplyLocalMosaic(u32, u32),
    UpdateLocalMosaicRadius(u32),
    UpdateLocalMosaicIntensity(f32),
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
    pub mosaic_size: u32,
    pub arrow_start: Option<(u32, u32)>,
    // 局部马赛克相关状态
    pub local_mosaic_points: Vec<(u32, u32)>,
    pub is_local_mosaic_active: bool,
    pub local_mosaic_radius: u32,
    pub local_mosaic_intensity: f32,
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
}

impl ImageEditorState {
    pub fn new() -> Self {
        Self {
            processor: None,
            current_file_path: None,
            mosaic_size: 10,
            arrow_start: None,
            local_mosaic_points: Vec::new(),
            is_local_mosaic_active: false,
            local_mosaic_radius: 20,
            local_mosaic_intensity: 0.5,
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
                self.mosaic_size = 10;
                self.arrow_start = None;
                self.is_local_mosaic_active = false;
                self.local_mosaic_radius = 20;
                self.local_mosaic_intensity = 0.5;
                self.last_mouse_position = None;
                self.is_drawing_local_mosaic = false;
                self.local_mosaic_points.clear();
                self.arrow_end = None;
                self.is_setting_arrow = false;
                self.arrow_start_x = "100".to_string();
                self.arrow_start_y = "100".to_string();
                self.arrow_end_x = "200".to_string();
                self.arrow_end_y = "200".to_string();
                self.image_info = "新建图片 (800x600)".to_string();
                self.status_message = "已创建新图片".to_string();
                Command::none()
            }

            ImageLoaded(result) => {
                match result {
                    Ok((path, processor)) => {
                        self.current_file_path = Some(path.clone());
                        self.processor = Some(processor);
                        self.mosaic_size = 10;
                        self.arrow_start = None;
                        self.is_local_mosaic_active = false;
                        self.local_mosaic_radius = 20;
                        self.local_mosaic_intensity = 0.5;
                        self.last_mouse_position = None;
                        self.is_drawing_local_mosaic = false;
                        self.local_mosaic_points.clear();
                        self.arrow_end = None;
                        self.is_setting_arrow = false;
                        self.arrow_start_x = "100".to_string();
                        self.arrow_start_y = "100".to_string();
                        self.arrow_end_x = "200".to_string();
                        self.arrow_end_y = "200".to_string();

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

            ApplyMosaic(size) => {
                if let Some(processor) = &mut self.processor {
                    processor.apply_mosaic(size);
                    self.mosaic_size = size;
                    self.status_message = format!("已应用马赛克: {}像素", size);
                }
                Command::none()
            }

            StartLocalMosaicMode => {
                self.is_local_mosaic_active = !self.is_local_mosaic_active;
                self.status_message = if self.is_local_mosaic_active {
                    "局部马赛克模式已激活 - 在图片上拖动鼠标".to_string()
                } else {
                    "局部马赛克模式已禁用".to_string()
                };
                Command::none()
            }

            StartLocalMosaicDrawing => {
                self.is_drawing_local_mosaic = true;
                self.local_mosaic_points.clear();
                self.status_message = "开始涂抹马赛克...".to_string();
                // 开始连续的鼠标持有处理
                Command::perform(
                    async {
                        tokio::time::sleep(Duration::from_millis(16)).await; // 约60fps
                    },
                    |_| Message::OnMouseHold
                )
            }

            EndLocalMosaicDrawing => {
                self.is_drawing_local_mosaic = false;
                self.local_mosaic_points.clear();
                self.last_mouse_position = None;
                self.status_message = "涂抹完成".to_string();
                Command::none()
            }

            MouseMoved(x, y) => {
                self.last_mouse_position = Some((x, y));
                self.update_local_mosaic(x, y)
            }

            OnMouseHold => {
                if self.is_local_mosaic_active && self.is_drawing_local_mosaic {
                    if let Some(processor) = &mut self.processor {
                        // 这里我们使用一个简单的方法：在最后记录的鼠标位置应用马赛克
                        if let Some((x, y)) = self.last_mouse_position {
                            // 检查坐标是否在图片范围内
                            let (width, height) = processor.dimensions();
                            if x < width && y < height {
                                processor.apply_local_mosaic(x, y, self.local_mosaic_radius, self.local_mosaic_intensity);
                            }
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

            ApplyLocalMosaic(x, y) => {
                // 存储鼠标位置供 OnMouseHold 使用
                self.last_mouse_position = Some((x, y));
                Command::none()
            }

            ClearArrow => {
                if let Some(processor) = &mut self.processor {
                    processor.clear_arrow();
                    self.local_mosaic_points.clear();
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
                    self.mosaic_size = 10;
                    self.local_mosaic_points.clear();
                    self.is_drawing_local_mosaic = false;
                    self.is_local_mosaic_active = false;
                    self.arrow_start = None;
                    self.arrow_end = None;
                    self.is_setting_arrow = false;
                    self.status_message = "图片已重置".to_string();
                }
                Command::none()
            }

            UpdateLocalMosaicRadius(radius) => {
                self.local_mosaic_radius = radius.clamp(5, 100);
                self.status_message = format!("局部马赛克半径: {}", self.local_mosaic_radius);
                Command::none()
            }

            UpdateLocalMosaicIntensity(intensity) => {
                self.local_mosaic_intensity = intensity.clamp(0.0, 1.0);
                self.status_message = format!("局部马赛克强度: {:.1}", self.local_mosaic_intensity);
                Command::none()
            }

            CancelArrow => {
                self.is_setting_arrow = false;
                self.status_message = "已取消箭头绘制".to_string();
                Command::none()
            }
        }
    }
    
    fn update_local_mosaic(&mut self, x: u32, y: u32) -> iced::Command<Message> {
        use iced::Command;
        
        if !self.is_local_mosaic_active || !self.is_drawing_local_mosaic {
            return Command::none();
        }
        
        if let Some(processor) = &mut self.processor {
            // 检查坐标是否在图片范围内
            let (width, height) = processor.dimensions();
            if x >= width || y >= height {
                return Command::none();
            }
            
            // 添加点到当前绘制路径
            self.local_mosaic_points.push((x, y));
            
            // 每积累一定数量的点就应用一次马赛克
            if self.local_mosaic_points.len() >= 5 {
                processor.apply_batch_local_mosaic(
                    &self.local_mosaic_points,
                    self.local_mosaic_radius,
                    self.local_mosaic_intensity
                );
                self.local_mosaic_points.clear();
            }
        }
        Command::none()
    }
}