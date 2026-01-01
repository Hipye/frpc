#![windows_subsystem = "windows"]

mod image_processor;
mod state;

use iced::widget::{
    button, column, container, row, text, slider,
    image::Handle as ImageHandle, scrollable, Space, text_input
};
use iced::{Alignment, Application, Command, Element, Length, Settings, Theme, Size, Font};
use image_processor::ImageProcessor;
use state::{ImageEditorState, Message};
use std::path::PathBuf;
use euclid::Point2D;

impl Application for ImageEditorState {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = Message;
    type Theme = Theme;

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (ImageEditorState::new(), Command::none())
    }

    fn title(&self) -> String {
        "图片编辑器 - 马赛克和箭头工具".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        self.update(message)
    }

    fn view(&self) -> Element<Message> {
        // 顶部工具栏 - 使用较小的按钮
        let top_bar: Element<Message> = Element::from(
            container(
                row![
                    text("🖼️ 图片工具").size(16),
                    Space::with_width(Length::Fill),
                    button(
                        if self.is_local_mosaic_active {
                            "结束涂抹"
                        } else {
                            "局部马赛克"
                        }
                    ).on_press(Message::StartLocalMosaicMode).padding([4, 8]).width(Length::Fixed(80.0)),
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

        // 局部马赛克控制面板
        let local_mosaic_controls: Element<Message> = if self.is_local_mosaic_active {
            Element::from(
                container(
                    column![
                        text("局部马赛克").size(14).style(iced::theme::Text::Color(
                            iced::Color::from_rgb(0.2, 0.6, 0.2)
                        )),
                        Space::with_height(8),
                        text("半径:").size(12),
                        slider(5.0..=100.0, self.local_mosaic_radius as f32, |v| 
                            Message::UpdateLocalMosaicRadius(v as u32)
                        ).step(1.0).width(Length::Fixed(150.0)),
                        text(format!("{} 像素", self.local_mosaic_radius)).size(11),
                        Space::with_height(8),
                        text("强度:").size(12),
                        slider(0.1..=1.0, self.local_mosaic_intensity, Message::UpdateLocalMosaicIntensity)
                            .step(0.1).width(Length::Fixed(150.0)),
                        text(format!("{:.1}", self.local_mosaic_intensity)).size(11),
                        Space::with_height(8),
                        text("在图片区域拖动鼠标进行涂抹").size(11),
                    ]
                    .spacing(4)
                    .padding(12)
                )
            )
        } else { Element::from(Space::new(Length::Fixed(0.0), Length::Fixed(0.0))) };

        // 马赛克控制面板
        let mosaic_controls: Element<Message> = Element::from(
            container(
                column![
                    text("马赛克工具").size(14),
                    Space::with_height(8),
                    text("马赛克大小:").size(12),
                    row![
                        slider(2.0..=50.0, self.mosaic_size as f32, |v| Message::ApplyMosaic(v as u32))
                            .step(1.0)
                            .width(Length::Fixed(150.0)),
                        text(format!("{}", self.mosaic_size)).size(12),
                    ]
                    .spacing(8)
                    .align_items(Alignment::Center),
                    Space::with_height(8),
                    row![
                        button("小").on_press(Message::ApplyMosaic(5)).padding([2, 6]).width(Length::Fixed(40.0)),
                        button("中").on_press(Message::ApplyMosaic(10)).padding([2, 6]).width(Length::Fixed(40.0)),
                        button("大").on_press(Message::ApplyMosaic(20)).padding([2, 6]).width(Length::Fixed(40.0)),
                    ]
                    .spacing(4),
                ]
                .spacing(4)
                .padding(12)
            )
            .style(iced::theme::Container::Box)
        );

        // 箭头工具面板
        let arrow_controls: Element<Message> = Element::from(
            container(
                column![
                    text("箭头工具").size(14),
                    Space::with_height(8),
                    if self.is_setting_arrow {
                        column![
                            text("请设置箭头坐标").size(12),
                            Space::with_height(4),
                            text("起点 X:").size(11),
                            text_input("起点X坐标", &self.arrow_start_x)
                                .on_input(|v| Message::UpdateArrowStartX(v))
                                .padding(4)
                                .width(Length::Fixed(100.0)),
                            text("起点 Y:").size(11),
                            text_input("起点Y坐标", &self.arrow_start_y)
                                .on_input(|v| Message::UpdateArrowStartY(v))
                                .padding(4)
                                .width(Length::Fixed(100.0)),
                            Space::with_height(8),
                            text("终点 X:").size(11),
                            text_input("终点X坐标", &self.arrow_end_x)
                                .on_input(|v| Message::UpdateArrowEndX(v))
                                .padding(4)
                                .width(Length::Fixed(100.0)),
                            text("终点 Y:").size(11),
                            text_input("终点Y坐标", &self.arrow_end_y)
                                .on_input(|v| Message::UpdateArrowEndY(v))
                                .padding(4)
                                .width(Length::Fixed(100.0)),
                            Space::with_height(8),
                            row![
                                button("绘制箭头").on_press(Message::DrawArrow).padding([4, 8]).width(Length::Fixed(70.0)),
                                button("取消").on_press(Message::CancelArrow).padding([4, 8]).width(Length::Fixed(70.0)),
                            ].spacing(8),
                        ].spacing(4)
                    } else {
                        column![
                            text("通过坐标绘制箭头").size(12),
                            Space::with_height(4),
                            button("开始绘制").on_press(Message::StartArrowMode).padding([4, 8]).width(Length::Fixed(80.0)),
                            Space::with_height(4),
                            button("清除箭头").on_press(Message::ClearArrow).padding([4, 8]).width(Length::Fixed(80.0)),
                        ].spacing(4)
                    },
                    Space::with_height(4),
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
                ]
                .spacing(4)
                .padding(12)
            )
            .style(iced::theme::Container::Box)
        );

        // 图片显示区域
        let image_display: Element<Message> = if let Some(processor) = &self.processor {
            let handle = processor.to_image_handle();
            
            let image_widget = iced::widget::Image::new(handle);
            
            // 将图片包装在容器中并添加滚动
            let scrollable_image = scrollable(
                container(image_widget)
                    .padding(10)
            )
            .width(Length::Fill)
            .height(Length::Fill);

            // 创建鼠标交互区域
            let mouse_interactive = iced::widget::mouse_area(scrollable_image);

            // 添加鼠标事件处理
            let interactive_with_events = if self.is_local_mosaic_active {
                mouse_interactive
                    .on_press(Message::StartLocalMosaicDrawing)
                    .on_release(Message::EndLocalMosaicDrawing)
            } else {
                mouse_interactive
            };

            Element::from(
                container(interactive_with_events)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x()
                    .center_y()
                    .style(iced::theme::Container::Box)
            )
        } else {
            let empty_state = container(
                column![
                    text("📁 未加载图片").size(14),
                    text("点击'打开'选择图片").size(12),
                    Space::with_height(8),
                    text("支持格式: PNG, JPEG, BMP, GIF").size(10),
                ]
                .spacing(6)
                .align_items(Alignment::Center)
            )
            .width(Length::Fill)
            .center_y()
            .style(iced::theme::Container::Box);

            Element::from(empty_state)
        };

        // 左侧工具面板
        let left_panel: Element<Message> = Element::from(
            container(
                column![
                    local_mosaic_controls,
                    Space::with_height(if self.is_local_mosaic_active { 4 } else { 0 }),
                    mosaic_controls,
                    Space::with_height(12),
                    arrow_controls,
                    Space::with_height(12),
                    // 图片信息
                    Element::from(
                        container(
                            column![
                                text("图片信息").size(14),
                                Space::with_height(4),
                                text(&self.image_info).size(11),
                                if let Some(processor) = &self.processor {
                                    text(format!("尺寸: {}x{}",
                                        processor.image_buffer.width(),
                                        processor.image_buffer.height()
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
                    if self.is_local_mosaic_active {
                        text("🖱️ 局部马赛克模式激活中 - 在图片上拖动鼠标").size(11)
                            .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2)))
                    } else {
                        text("").size(11)
                    },
                    if self.is_setting_arrow {
                        text("🖱️ 正在设置箭头...").size(11)
                            .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2)))
                    } else {
                        text("就绪").size(11)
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
            size: Size::new(900.0, 600.0),
            min_size: Some(Size::new(700.0, 500.0)),
            ..Default::default()
        },
        antialiasing: false,
        default_font: default_font.unwrap_or(Font::default()),
        ..Default::default()
    };

    ImageEditorState::run(settings)
}