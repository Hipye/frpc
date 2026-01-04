#![windows_subsystem = "windows"]

mod image_processor;
mod state;

use iced::widget::{
    button, column, container, row, text, slider,
    Space, mouse_area, canvas, checkbox, text_input,
};
use iced::{Alignment, Application, Command, Element, Length, Settings, Subscription, Theme, Size, Font};
use iced::event::Event;
use iced::mouse;

use std::time::{Duration, Instant};

use state::{ImageEditorState, Message, TextAnnotation};

/// 自定义颜色按钮样式
#[derive(Clone, Copy)]
struct ColorButtonStyle {
    color: [f32; 3],
    is_selected: bool,
}

impl button::StyleSheet for ColorButtonStyle {
    type Style = Theme;

    fn active(&self, _style: &Self::Style) -> button::Appearance {
        let mut style = button::Appearance::default();
        style.background = Some(iced::Color::from_rgb(self.color[0], self.color[1], self.color[2]).into());
        style.border = iced::Border {
            color: if self.is_selected { iced::Color::BLACK } else { iced::Color::TRANSPARENT },
            width: if self.is_selected { 2.0 } else { 1.0 },
            radius: 2.0.into(),
        };
        style
    }

    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        self.active(style)
    }

    fn pressed(&self, style: &Self::Style) -> button::Appearance {
        self.active(style)
    }
}



struct EditorCanvasProgram<'a> {
    mouse_pos: iced::Point,
    mosaic_radius: f32,
    mosaic_granularity: u32,
    mosaic_active: bool,
    text_annotations: &'a [TextAnnotation],
    scale: f32,
}

impl<'a, Message> canvas::Program<Message> for EditorCanvasProgram<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        // 1. 绘制马赛克预览
        if self.mosaic_active {
            let g = self.mosaic_granularity as f32;
            let r = self.mosaic_radius;
            let center = self.mouse_pos;

            for x in ((center.x - r) as i32..(center.x + r) as i32).step_by(self.mosaic_granularity as usize) {
                for y in ((center.y - r) as i32..(center.y + r) as i32).step_by(self.mosaic_granularity as usize) {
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
        }

        // 2. 绘制文字注释
        // 画布尺寸 = 图片显示尺寸，所以直接使用存储的坐标（已经是图片像素坐标）
        // 需要乘以 scale 转换为显示坐标
        for anno in self.text_annotations {
            let x = anno.x as f32 * self.scale;
            let y = anno.y as f32 * self.scale;
            let size = anno.size * self.scale;
            let color = iced::Color::from_rgb(anno.color[0], anno.color[1], anno.color[2]);

            frame.fill_text(canvas::Text {
                content: anno.text.clone(),
                position: iced::Point::new(x, y),
                color,
                size: size.into(),
                vertical_alignment: iced::alignment::Vertical::Top,
                ..canvas::Text::default()
            });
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
        // Build the main view content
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
                    button(
                        if self.is_text_mode_active {
                            "结束文字"
                        } else {
                            "添加文字"
                        }
                    )
                    .on_press(Message::ToggleTextMode)
                    .padding([4, 8])
                    .width(Length::Fixed(100.0))
                    .style(if self.is_text_mode_active {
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

            let editor_canvas = canvas(EditorCanvasProgram {
                mouse_pos,
                mosaic_radius: self.brush_radius as f32 * final_scale,
                mosaic_granularity: self.mosaic_granularity,
                mosaic_active: self.is_local_mosaic_active && self.is_drawing_local_mosaic,
                text_annotations: &self.text_annotations,
                scale: final_scale,
            })
            .width(Length::Fixed(display_width))
            .height(Length::Fixed(display_height));

            // 使用 column 让图片和画布垂直排列，然后通过容器限制高度
            // 画布会尝试填充剩余空间，但由于容器高度限制，会覆盖图片
            let image_with_canvas = container(
                column![
                    image_widget,
                    editor_canvas.height(Length::Fill),
                ]
            )
            .width(Length::Fixed(display_width))
            .height(Length::Fixed(display_height));

            let interactive = mouse_area(image_with_canvas)
            .on_press(Message::MousePressed(final_scale))
            .on_release(Message::MouseReleased(final_scale))
            .on_move(move |point| Message::MouseMoved(point, final_scale));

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

        // 文字工具板
        let text_controls: Element<Message> = Element::from(
            container(
                column![
                    text("文字工具").size(14)
                        .style(if self.is_text_mode_active {
                            iced::theme::Text::Color(iced::Color::from_rgb(0.2, 0.6, 0.2))
                        } else {
                            iced::theme::Text::Default
                        }),
                    Space::with_height(8),
                    if self.is_text_mode_active {
                        column![
                            text("使用说明:").size(12),
                            text("1. 点击图片空白处添加文字").size(10),
                            text("2. 拖拽文字调整位置").size(10),
                            text("3. 双击文字进行编辑").size(10),
                        ]
                        .spacing(2)
                    } else {
                        column![
                            text("点击'添加文字'按钮").size(12),
                            text("启用文字注释模式").size(10),
                        ]
                        .spacing(2)
                    },
                    Space::with_height(8),
                    text(format!("已有注释: {} 个", self.text_annotations.len())).size(11),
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
                    text_controls,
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
        let content = column![
            top_bar,
            main_content,
            status_bar,
        ]
        .spacing(0)
        .into();

        // 如果有对话框，叠加显示
        if let Some(dialog) = &self.text_dialog {
            let preset_color_button = |color: [f32; 3], current_color: [f32; 3]| {
                let is_selected = (color[0] - current_color[0]).abs() < 0.01 &&
                                 (color[1] - current_color[1]).abs() < 0.01 &&
                                 (color[2] - current_color[2]).abs() < 0.01;
                
                button(container(Space::with_width(Length::Fixed(20.0))).height(Length::Fixed(20.0)))
                    .on_press(Message::UpdateTextColor(color))
                    .style(iced::theme::Button::Custom(Box::new(ColorButtonStyle { color, is_selected })))
            };

            let dialog_content = container(
                column![
                    text(if dialog.editing_id.is_some() { "编辑文字" } else { "添加文字" })
                        .size(18)
                        .width(Length::Fill)
                        .horizontal_alignment(iced::alignment::Horizontal::Center),
                    Space::with_height(12),
                    text_input("请输入文字...", &dialog.content)
                        .on_input(Message::UpdateTextContent)
                        .padding(10),
                    Space::with_height(12),
                    row![
                        text("字号:").size(14),
                        slider(8.0..=72.0, dialog.size, Message::UpdateTextSize)
                            .width(Length::Fill),
                        text(format!("{:.0}px", dialog.size)).size(14),
                    ].spacing(10).align_items(Alignment::Center),
                    Space::with_height(12),
                    text("预设颜色:").size(14),
                    row![
                        preset_color_button([0.0, 0.0, 0.0], dialog.color), // Black
                        preset_color_button([1.0, 1.0, 1.0], dialog.color), // White
                        preset_color_button([1.0, 0.0, 0.0], dialog.color), // Red
                        preset_color_button([0.0, 1.0, 0.0], dialog.color), // Green
                        preset_color_button([0.0, 0.0, 1.0], dialog.color), // Blue
                        preset_color_button([1.0, 1.0, 0.0], dialog.color), // Yellow
                        preset_color_button([1.0, 0.5, 0.0], dialog.color), // Orange
                        preset_color_button([0.5, 0.0, 0.5], dialog.color), // Purple
                    ].spacing(8),
                    Space::with_height(12),
                    row![
                        column![
                            text("HEX:").size(12),
                            text_input("#RRGGBB", &format!("#{:02X}{:02X}{:02X}", 
                                (dialog.color[0] * 255.0) as u8,
                                (dialog.color[1] * 255.0) as u8,
                                (dialog.color[2] * 255.0) as u8))
                                .on_input(|s| {
                                    if s.starts_with('#') && s.len() == 7 {
                                        if let Ok(r) = u8::from_str_radix(&s[1..3], 16) {
                                            if let Ok(g) = u8::from_str_radix(&s[3..5], 16) {
                                                if let Ok(b) = u8::from_str_radix(&s[5..7], 16) {
                                                    return Message::UpdateTextColor([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]);
                                                }
                                            }
                                        }
                                    }
                                     Message::None
                                 })
                                .width(Length::Fixed(100.0))
                                .padding(5),
                        ],
                        Space::with_width(20),
                        column![
                            text("自定义 (RGB):").size(12),
                            row![
                                column![
                                    text("R").size(10),
                                    slider(0.0..=1.0, dialog.color[0], |v| {
                                        let mut c = dialog.color;
                                        c[0] = v;
                                        Message::UpdateTextColor(c)
                                    }).width(Length::Fixed(60.0)),
                                ],
                                column![
                                    text("G").size(10),
                                    slider(0.0..=1.0, dialog.color[1], |v| {
                                        let mut c = dialog.color;
                                        c[1] = v;
                                        Message::UpdateTextColor(c)
                                    }).width(Length::Fixed(60.0)),
                                ],
                                column![
                                    text("B").size(10),
                                    slider(0.0..=1.0, dialog.color[2], |v| {
                                        let mut c = dialog.color;
                                        c[2] = v;
                                        Message::UpdateTextColor(c)
                                    }).width(Length::Fixed(60.0)),
                                ],
                            ].spacing(5)
                        ],
                        {
                            let color_preview = dialog.color;
                            container(Space::with_width(Length::Fixed(30.0)))
                                .width(Length::Fixed(30.0))
                                .height(Length::Fixed(30.0))
                                .style(move |_theme: &Theme| {
                                    container::Appearance {
                                        background: Some(iced::Color::from_rgb(color_preview[0], color_preview[1], color_preview[2]).into()),
                                        border: iced::Border {
                                            color: iced::Color::BLACK,
                                            width: 1.0,
                                            radius: 2.0.into(),
                                        },
                                        ..Default::default()
                                    }
                                })
                        },
                    ].align_items(Alignment::End),
                    Space::with_height(20),
                    row![
                        if let Some(id) = dialog.editing_id {
                            button("删除").on_press(Message::DeleteText(id)).style(iced::theme::Button::Destructive).padding([8, 16])
                        } else {
                            button("取消").on_press(Message::CloseTextDialog).padding([8, 16])
                        },
                        Space::with_width(Length::Fill),
                        button("确认").on_press(Message::ConfirmText).padding([8, 16]),
                    ]
                ]
                .padding(20)
                .width(Length::Fixed(350.0))
            )
            .style(iced::theme::Container::Box);

            // 使用 column 实现模态对话框叠加
            container(
                column![
                    content,
                    container(dialog_content)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .center_x()
                        .center_y()
                        .style(|_theme: &Theme| container::Appearance {
                            background: Some(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.4).into()),
                            ..Default::default()
                        })
                ]
            ).into()
        } else {
            content
        }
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
