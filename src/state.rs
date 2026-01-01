use crate::image_processor;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Message {
    OpenImage,
    SaveImage,
    NewImage,
    ImageLoaded(Result<(PathBuf, image_processor::ImageProcessor), String>),
    ImageSaved(Result<(), String>),
    ApplyMosaic(u32),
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
                self.current_file_path = None;
                self.mosaic_size = 10;
                self.arrow_start = None;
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

            StartArrowMode => {
                self.is_setting_arrow = true;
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
                // 解析坐标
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
}