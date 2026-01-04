#![windows_subsystem = "windows"]

mod image_processor;
mod state;

use iced::widget::{
    button, column, container, row, text, slider,
    Space, mouse_area, canvas, checkbox,
};
use iced::{Alignment, Application, Command, Element, Length, Settings, Subscription, Theme, Size, Font};
use iced::event::Event;
use iced::mouse;

use std::time::{Duration, Instant};

use state::{ImageEditorState, Message};



struct MosaicProgram {
    mouse_pos: iced::Point,
    radius: f32,
    granularity: u32,
    active: bool,
}

impl<Message> canvas::Program<Message> for MosaicProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        if !self.active {
            return vec![];
        }

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        
        let g = self.granularity as f32;
        let r = self.radius;
        let center = self.mouse_pos;

        // 模拟 GPU 着色器：在鼠标周围绘制马赛克块
        // 这里我们由于拿不到底层像素数据，先画一个半透明的示意效果
        // 真正的马赛克效果在 MouseReleased 时应用到图片上
        // 或者我们可以通过采样图片数据来实现更真实的预览
        
        for x in ((center.x - r) as i32..(center.x + r) as i32).step_by(self.granularity as usize) {
            for y in ((center.y - r) as i32..(center.y + r) as i32).step_by(self.granularity as usize) {
                let dx = x as f32 - center.x;
                let dy = y as f32 - center.y;
                if dx*dx + dy*dy < r*r {
                    frame.fill_rectangle(
                        iced::Point::new(x as f32, y as f32),
                        iced::Size::new(g, g),
                        iced::Color::from_rgba(0.5, 0.5, 0.5, 0.4),
                    );
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

impl Application for ImageEditorState {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = Message;
    type Theme = Theme;

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (ImageEditorState::new(), Command::none())
    }

    fn title(&self) -> String {
        "图片编辑器 - 实时 GPU 马赛克和平滑箭头".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        self.update(message)
    }

    fn view(&self) -> Element<Message> {
        // 顶部工具栏
        let top_bar: Element<Message> = Element::from(
            container(
                row![
                    text("图片工具").size(16),
                    Space::with_width(Length::Fill),
                    button(
                        if self.is_local_mosaic_active {
                            "结束涂抹"
                        } else {
                            "局部马赛克"
                        }
                    )
                    .on_press(Message::ToggleLocalMosaicMode)
                    .padding([4, 8])
                    .width(Length::Fixed(100.0))
                    .style(if self.is_local_mosaic_active {
                        iced::theme::Button::Primary
                    } else {
                        iced::theme::Button::Secondary
                    }),
                    button(
                        if self.is_arrow_mode_active {
                            "结束箭头"
                        } else {
                            "箭头工具"
                        }
                    )
                    .on_press(Message::ToggleArrowMode)
                    .padding([4, 8])
                    .width(Length::Fixed(100.0))
                    .style(if self.is_arrow_mode_active {
                        iced::theme::Button::Primary
                    } else {
                        iced::theme::Button::Secondary
                    }),
                    button(
                        if self.is_crop_mode_active {
                            "结束裁剪"
                        } else {
                            "区域裁剪"
                        }
                    )
                    .on_press(Message::ToggleCropMode)
                    .padding([4, 8])
                    .width(Length::Fixed(100.0))
                    .style(if self.is_crop_mode_active {
                        iced::theme::Button::Primary
                    } else {
                        iced::theme::Button::Secondary
                    }),
                    button("新建").on_press(Message::NewImage).padding([4, 8]).width(Length::Fixed(60.0)),
                    button("打开").on_press(Message::OpenImage).padding([4, 8]).width(Length::Fixed(60.0)),
                    button("保存").on_press(Message::SaveImage).padding([4, 8]).width(Length::Fixed(60.0)),
                    button("重置").on_press(Message::ResetImage).padding([4, 8]).width(Length::Fixed(60.0)),
                ]
                .spacing(8)
                .align_items(Alignment::Center)
            )
            .padding([8, 16])
        );


        let mosaic_controls: Element<Message> = Element::from(
            container(
                column![
                    text("马赛克笔刷").size(14)
                        .style(if self.is_local_mosaic_active {
                            iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))
                        } else {
                            iced::theme::Text::Default
                        }),
                    Space::with_height(8),

                    // 笔刷半径控制
                    text("笔刷半径:").size(12),
                    row![
                        slider(5.0..=50.0, self.brush_radius as f32, |v|
                            Message::UpdateBrushRadius(v as u32)
                        )
                        .step(1.0)
                        .width(Length::Fixed(180.0)),
                        text(format!("{}px", self.brush_radius)).size(12),
                    ]
                    .spacing(8)
                    .align_items(Alignment::Center),

                    // 笔刷半径视觉指示器
                    container(
                        row![
                            text("小").size(10),
                            Space::with_width(Length::Fill),
                            text("中").size(10),
                            Space::with_width(Length::Fill),
                            text("大").size(10),
                        ]
                        .width(Length::Fixed(180.0))
                    ),

                    Space::with_height(8),

                    // 笔刷强度控制
                    text("笔刷强度:").size(12),
                    row![
                        slider(0.1..=1.0, self.brush_intensity, Message::UpdateBrushIntensity)
                            .step(0.1)
                            .width(Length::Fixed(180.0)),
                        text(format!("{:.1}", self.brush_intensity)).size(12),
                    ]
                    .spacing(8)
                    .align_items(Alignment::Center),

                    Space::with_height(12),

                    // 笔刷信息显示
                    container(
                        column![
                            text("当前笔刷:").size(12),
                            text(format!("半径: {} 像素", self.brush_radius)).size(11),
                            text(format!("强度: {:.1}", self.brush_intensity)).size(11),
                        ]
                        .spacing(2)
                    ),

                    Space::with_height(12),

                    // 使用说明
                    if self.is_local_mosaic_active {
                        column![
                            text("使用说明:").size(12),
                            text("1. 在图片上按下鼠标").size(10),
                            text("2. 拖动鼠标进行涂抹").size(10),
                            text("3. 松开鼠标结束").size(10),
                        ]
                        .spacing(2)
                    } else {
                        column![
                            text("点击'局部马赛克'按钮").size(12),
                            text("启用涂抹模式").size(10),
                        ]
                        .spacing(2)
                    },
                ]
                .spacing(6)
                .padding(12)
            )
            .style(iced::theme::Container::Box)
        );

        // 箭头工具板
        let arrow_controls: Element<Message> = Element::from(
            container(
                column![
                    text("箭头信息").size(14)
                        .style(if self.is_arrow_mode_active {
                            iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))
                        } else {
                            iced::theme::Text::Default
                        }),
                    Space::with_height(8),
                    if self.is_arrow_mode_active {
                        column![
                            text("使用说明:").size(12),
                            text("1. 在图片上按下鼠标").size(10),
                            text("2. 拖动到终点位置").size(10),
                            text("3. 松开鼠标完成箭头").size(10),
                        ]
                        .spacing(2)
                    } else {
                        column![
                            text("点击'箭头工具'按钮").size(12),
                            text("启用箭头模式").size(10),
                        ]
                        .spacing(2)
                    },
                    Space::with_height(8),
                    if let Some(start) = self.arrow_start {
                        text(format!("起点: ({}, {})", start.0, start.1)).size(11)
                    } else {
                        text("起点: 未设置").size(11)
                    },
                    if let Some(end) = self.arrow_end {
                        text(format!("终点: ({}, {})", end.0, end.1)).size(11)
                    } else {
                        text("终点: 未设置").size(11)
                    },
                    Space::with_height(8),
                    
                    // 箭头宽度控制
                    text("箭头宽度:").size(12),
                    row![
                        slider(1.0..=20.0, self.arrow_width, Message::UpdateArrowWidth)
                            .step(1.0)
                            .width(Length::Fixed(180.0)),
                        text(format!("{:.0}px", self.arrow_width)).size(12),
                    ]
                    .spacing(8)
                    .align_items(Alignment::Center),

                    Space::with_height(8),
                    button("清除箭头").on_press(Message::ClearArrow).padding([4, 8]).width(Length::Fixed(100.0)),
                ]
                .spacing(4)
                .padding(12)
            )
            .style(iced::theme::Container::Box)
        );

        // 裁剪工具板
        let crop_controls: Element<Message> = Element::from(
            container(
                column![
                    text("裁剪工具").size(14)
                        .style(if self.is_crop_mode_active {
                            iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))
                        } else {
                            iced::theme::Text::Default
                        }),
                    Space::with_height(8),
                    if self.is_crop_mode_active {
                        column![
                            text("使用说明:").size(12),
                            text("1. 在图片上按下鼠标").size(10),
                            text("2. 拖动选择区域").size(10),
                            text("3. 点击确认或结束裁剪以完成").size(10),
                        ]
                        .spacing(2)
                    } else {
                        column![
                            text("点击'区域裁剪'按钮").size(12),
                            text("启用裁剪模式").size(10),
                        ]
                        .spacing(2)
                    },
                    Space::with_height(8),
                    if let (Some(start), Some(end)) = (self.crop_start, self.crop_end) {
                         let width = (start.0 as i32 - end.0 as i32).abs();
                         let height = (start.1 as i32 - end.1 as i32).abs();
                         column![
                             text(format!("选区: {}x{}", width, height)).size(11),
                             Space::with_height(4),
                             row![
                                 button("确认裁剪").on_press(Message::PerformCrop).padding([4, 8]),
                                 button("取消").on_press(Message::CancelCrop).padding([4, 8]),
                             ].spacing(8)
                         ].spacing(4)
                    } else {
                        column![
                            text("未选择区域").size(11)
                        ].spacing(4)
                    }
                ]
                .spacing(4)
                .padding(12)
            )
            .style(iced::theme::Container::Box)
        );

        let image_display: Element<Message> = if let Some(processor) = &self.processor {
            let handle = if self.is_drawing_arrow {
                if let (Some(start), Some(end)) = (self.arrow_start, self.temp_arrow_end) {
                    processor.get_preview_with_arrow(start, end)
                } else {
                    processor.to_image_handle()
                }
            } else if self.is_crop_mode_active {
                 if let (Some(start), Some(end)) = (self.crop_start, self.crop_end) {
                     processor.get_preview_with_crop(start, end)
                 } else {
                     processor.to_image_handle()
                 }
            } else {
                processor.to_image_handle()
            };

            let (orig_width, orig_height) = processor.dimensions();
            let final_scale = processor.display_scale() * self.user_zoom;
            let display_width = orig_width as f32 * final_scale;
            let display_height = orig_height as f32 * final_scale;

            let image_widget = iced::widget::Image::new(handle.clone())
                .width(Length::Fixed(display_width))
                .height(Length::Fixed(display_height));

            let mouse_pos = self.last_mouse_event.as_ref().map(|e| iced::Point::new(e.screen_x, e.screen_y)).unwrap_or(iced::Point::ORIGIN);

            let mosaic_canvas = canvas(MosaicProgram {
                mouse_pos,
                radius: self.brush_radius as f32 * final_scale,
                granularity: self.mosaic_granularity,
                active: self.is_local_mosaic_active && self.is_drawing_local_mosaic,
            })
            .width(Length::Fixed(display_width))
            .height(Length::Fixed(display_height));

            // For Iced 0.12, we use container to overlay widgets
            // The mosaic canvas is drawn on top of the image
            let interactive = mouse_area(
                container(
                    column
![                        image_widget,
                        mosaic_canvas,
                    ]
                )
            )
            .on_press(Message::MousePressed(final_scale))
            .on_release(Message::MouseReleased(final_scale))
            .on_move(move |point| Message::MouseMoved(point, final_scale));

            // For the arrow indicator, we'll use a container with padding to position it
            // Note: In Iced 0.12, true overlay requires a different approach
            // For now, we'll show the image area with interactive mouse handling
            let image_content = container(interactive)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x()
                .center_y();

            Element::from(
                container(image_content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(iced::theme::Container::Box)
            )
        } else {
            let empty_state = container(
                column![
                    text("未加载图片").size(14),
                    text("点击'打开'选择图片").size(12),
                    Space::with_height(8),
                    text("支持格式: PNG, JPEG, BMP, GIF").size(10),
                ]
                .spacing(6)
                .align_items(Alignment::Center)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .style(iced::theme::Container::Box);

            Element::from(empty_state)
        };

        // 性能监控面板
        let performance_panel: Element<Message> = Element::from(
            container(
                column![
                    text("性能监控").size(14),
                    text(format!("FPS: {:.1}", self.fps)).size(12)
                        .style(if self.performance_warning {
                            iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.2, 0.2))
                        } else {
                            iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.8, 0.2))
                        }),
                    if self.performance_warning {
                        text("警告: 性能不足，已自动降级").size(10)
                            .style(iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.2, 0.2)))
                    } else {
                        text("状态: 运行良好").size(10)
                    },
                    text(format!("马赛克粒度: {}px", self.mosaic_granularity)).size(11),
                    Space::with_height(4),
                    checkbox("自动降级策略", self.auto_degrade_active)
                        .on_toggle(Message::ToggleAutoDegrade)
                        .size(14)
                        .text_size(11),
                ]
                .spacing(4)
                .padding(12)
            )
            .style(iced::theme::Container::Box)
        );

        // 左侧工具板
        let left_panel: Element<Message> = Element::from(
            container(
                column![
                    mosaic_controls,
                    Space::with_height(12),
                    arrow_controls,
                    Space::with_height(12),
                    crop_controls,
                    Space::with_height(12),
                    performance_panel,
                    Space::with_height(12),
                    // 图片信息
                    Element::from(
                        container(
                            column![
                                text("图片信息").size(14),
                                Space::with_height(4),
                                text(&self.image_info).size(11),
                                if let Some(processor) = &self.processor {
                                    let (width, height) = processor.dimensions();
                                    text(format!("尺寸: {}x{}",
                                        width,
                                        height
                                    )).size(11)
                                } else {
                                    text("尺寸: -").size(11)
                                },
                                if let Some(processor) = &self.processor {
                                    if processor.has_arrow() {
                                        text("包含箭头标记").size(11)
                                            .style(iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.2, 0.2)))
                                    } else {
                                        text("无箭头标记").size(11)
                                    }
                                } else {
                                    text("").size(11)
                                },
                                Space::with_height(4),
                                text("当前状态:").size(11),
                                if self.is_local_mosaic_active {
                                    Element::from(
                                        row![
                                            text("局部马赛克模式").size(11)
                                                .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))),
                                        ]
                                        .align_items(Alignment::Center)
                                    )
                                } else {
                                    Element::from(text("查看模式").size(11))
                                }
                            ]
                            .spacing(4)
                            .padding(8)
                        )
                        .style(iced::theme::Container::Box)
                    ),
                ]
                .spacing(8)
                .padding([12, 8])
            )
            .width(Length::Fixed(250.0))
            .height(Length::Fill)
            .style(iced::theme::Container::Box)
        );

        // 状态栏
        let status_bar: Element<Message> = Element::from(
            container(
                row![
                    text(&self.status_message).size(11),
                    Space::with_width(Length::Fill),
                    // 使用 Element::from 包装，确保所有分支都返回 Element 类型
                    if self.is_local_mosaic_active {
                        Element::from(
                            row![
                                text("局部马赛克模式").size(11)
                                    .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))),
                                Space::with_width(8),
                                text(format!("半径:{}px 强度:{:.1}",
                                    self.brush_radius,
                                    self.brush_intensity)).size(11),
                            ]
                            .align_items(Alignment::Center)
                        )
                    } else if self.is_arrow_mode_active {
                        Element::from(
                            text("箭头模式").size(11)
                                .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2)))
                        )
                    } else if self.is_setting_arrow {
                        Element::from(
                            text("正在设置箭头...").size(11)
                                .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2)))
                        )
                    } else {
                        Element::from(text("就绪").size(11))
                    },
                ]
                .align_items(Alignment::Center)
            )
            .padding([4, 12])
            .style(iced::theme::Container::Box)
        );

        // 主内容区域
        let main_content = row![
            left_panel,
            image_display,
        ]
        .height(Length::Fill);

        // 整体布局
        column![
            top_bar,
            main_content,
            status_bar,
        ]
        .spacing(0)
        .into()
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }

    fn subscription(&self) -> Subscription<Message> {
        // 组合两个订阅：鼠标滚轮和定时器
        let tick_subscription = iced::time::every(Duration::from_millis(8)).map(|_| Message::Tick(Instant::now()));

        let wheel_subscription = iced::event::listen().map(|event| {
            if let Event::Mouse(mouse::Event::WheelScrolled { delta }) = event {
                match delta {
                    mouse::ScrollDelta::Lines { y, .. } => {
                        // y > 0: 向上滚动（放大）
                        // y < 0: 向下滚动（缩小）
                        Message::MouseWheel(y)
                    }
                    mouse::ScrollDelta::Pixels { y, .. } => {
                        // 像素滚动需要转换，除以 10 得到类似 lines 的效果
                        Message::MouseWheel(y / 10.0)
                    }
                }
            } else {
                // 对于非滚轮事件，返回一个 delta=0 的消息
                // 在 update 函数中会忽略 delta=0 的情况
                Message::MouseWheel(0.0)
            }
        });

        Subscription::batch(vec![tick_subscription, wheel_subscription])
    }

}


fn main() -> iced::Result {
    // 初始化日志
    env_logger::init();

    // 根据操作系统设置默认字体，以支持中文显示
    let default_font = if cfg!(target_os = "windows") {
        // Windows 上的中文字体
        Some(Font::with_name("Microsoft YaHei"))
    } else if cfg!(target_os = "linux") {
        // Linux 上的中文字体
        Some(Font::with_name("WenQuanYi Micro Hei"))
    } else if cfg!(target_os = "macos") {
        // macOS 上的中文字体
        Some(Font::with_name("PingFang SC"))
    } else {
        // 其他系统，使用默认字体
        None
    };

    let settings = Settings {
        window: iced::window::Settings {
            size: Size::new(1200.0, 700.0),  // 增加默认宽度以提供更好的工作空间
            min_size: Some(Size::new(800.0, 600.0)),
            ..Default::default()
        },
        antialiasing: true,  // 开启抗锯齿以获得更好的笔刷览效果
        default_font: default_font.unwrap_or(Font::default()),
        ..Default::default()
    };

    ImageEditorState::run(settings)
}