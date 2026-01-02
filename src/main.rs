#![windows_subsystem = "windows"]

mod image_processor;
mod state;

use iced::widget::{
    button, column, container, row, text, slider,
    scrollable, Space, text_input,
};
use iced::{Alignment, Application, Command, Element, Length, Settings, Theme, Size, Font, Color, Point, Rectangle, Renderer};
use iced::mouse;
use iced::widget::canvas::{self};

use state::{ImageEditorState, Message};



impl Application for ImageEditorState {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = Message;
    type Theme = Theme;

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (ImageEditorState::new(), Command::none())
    }

    fn title(&self) -> String {
        "图片编辑器 - 局部马赛克和箭头工具".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        self.update(message)
    }

    fn view(&self) -> Element<Message> {
        // 顶部工具栏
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
                    )
                    .on_press(Message::ToggleLocalMosaicMode)
                    .padding([4, 8])
                    .width(Length::Fixed(100.0))
                    .style(if self.is_local_mosaic_active {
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
                        slider(5.0..=100.0, self.brush_radius as f32, |v|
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


                    container(
                        canvas::Canvas::new(BrushSizePreview {
                            radius: self.brush_radius,
                            intensity: self.brush_intensity,
                        })
                        .width(Length::Fixed(180.0))
                        .height(Length::Fixed(40.0))
                    )
                    .padding([5, 0]),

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
                            if self.show_brush_preview {
                                text("✅ 笔刷览已开启").size(11)
                                    .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2)))
                            } else {
                                text("笔刷览已关闭").size(11)
                            },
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
                            Space::with_height(4),
                            text("💡 提示: 鼠标悬停可查看笔刷大小").size(10),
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

        let image_display: Element<Message> = if let Some(processor) = &self.processor {
            let handle = processor.to_image_handle();

            let image_widget = iced::widget::Image::new(handle);

            let interactive = iced::widget::mouse_area(image_widget)
                .on_press(Message::StartLocalMosaicDrawing)
                .on_release(Message::EndLocalMosaicDrawing)
                .on_move(|pos| Message::MouseMoved(pos.x as u32, pos.y as u32));

            let scrollable_content = scrollable(
                container(interactive)
                    .center_x()
                    .center_y()
            )
            .width(Length::Fill)
            .height(Length::Fill);

            Element::from(
                container(scrollable_content)
                    .width(Length::Fill)
                    .height(Length::Fill)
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
            .height(Length::Fill)
            .center_x()
            .center_y()
            .style(iced::theme::Container::Box);

            Element::from(empty_state)
        };

        // 左侧工具板
        let left_panel: Element<Message> = Element::from(
            container(
                column![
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
                                Space::with_height(4),
                                text("当前状态:").size(11),
                                if self.is_local_mosaic_active {
                                    Element::from(
                                        row![
                                            text("局部马赛克模式").size(11)
                                                .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))),
                                            Space::with_width(4),
                                            if self.show_brush_preview {
                                                text("(览中)").size(10)
                                            } else {
                                                text("").size(10)
                                            },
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
                                text("🖱️ 局部马赛克模式").size(11)
                                    .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))),
                                Space::with_width(8),
                                text(format!("半径:{}px 强度:{:.1}",
                                    self.brush_radius,
                                    self.brush_intensity)).size(11),
                                if self.show_brush_preview {
                                    text(" (览中)").size(11)
                                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2)))
                                } else {
                                    text("").size(11)
                                },
                            ]
                            .align_items(Alignment::Center)
                        )
                    } else if self.is_setting_arrow {
                        Element::from(
                            text("🖱️ 正在设置箭头...").size(11)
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
}

// 笔刷大小览组件
struct BrushSizePreview {
    radius: u32,
    intensity: f32,
}

impl<Message> canvas::Program<Message> for BrushSizePreview {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let center_x = bounds.width / 2.0;
        let center_y = bounds.height / 2.0;
        let center = Point::new(center_x, center_y);

        // 计算览半径（限制在边界内）
        let preview_radius = (self.radius as f32).min(bounds.width / 2.5);

        // 绘制背景
        let bg_color = Color::from_rgba(0.9, 0.9, 0.9, 0.5);
        frame.fill_rectangle(Point::new(0.0, 0.0), bounds.size(), bg_color);

        // 绘制笔刷览
        let outer_color = Color::from_rgba(0.2, 0.6, 0.2, 0.5);
        frame.fill(
            &canvas::Path::circle(center, preview_radius),  // 添加 &
            outer_color,
        );

        // 根据强度绘制内圈
        let inner_alpha = 0.3 + self.intensity * 0.4;
        let inner_color = Color::from_rgba(0.2, 0.8, 0.2, inner_alpha);
        let inner_radius = preview_radius * 0.7;
        frame.fill(
            &canvas::Path::circle(center, inner_radius),  // 添加 &
            inner_color,
        );

        // 绘制中心点
        let center_color = Color::from_rgb(0.0, 0.5, 0.0);
        frame.fill(
            &canvas::Path::circle(center, 2.0),  // 添加 &
            center_color,
        );

        // 绘制直径线
        let line_color = Color::from_rgb(0.0, 0.5, 0.0);
        let line_path = canvas::Path::new(|path| {
            path.move_to(Point::new(center.x - preview_radius, center.y));
            path.line_to(Point::new(center.x + preview_radius, center.y));
        });
        frame.stroke(&line_path, canvas::Stroke::default().with_color(line_color).with_width(1.0));

        // 绘制半径标注
        let text_color = Color::from_rgb(0.0, 0.5, 0.0);
        let text_content = format!("直径: {}px", self.radius * 2);
        let text_point = Point::new(center_x, bounds.height - 5.0);
        frame.fill_text(canvas::Text {
            content: text_content,
            position: text_point,
            color: text_color,
            size: 10.0.into(),
            horizontal_alignment: iced::alignment::Horizontal::Center,
            vertical_alignment: iced::alignment::Vertical::Bottom,
            ..canvas::Text::default()
        });

        vec![frame.into_geometry()]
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
            size: Size::new(1000.0, 700.0),  // 稍微加大窗口以适应笔刷览
            min_size: Some(Size::new(800.0, 600.0)),
            ..Default::default()
        },
        antialiasing: true,  // 开启抗锯齿以获得更好的笔刷览效果
        default_font: default_font.unwrap_or(Font::default()),
        ..Default::default()
    };

    ImageEditorState::run(settings)
}