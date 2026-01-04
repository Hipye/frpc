use std::path::PathBuf;
use crate::image_processor::ImageProcessor;

#[derive(Clone, Debug)]
pub enum Message {
    OpenImage,
    SaveImage,
    NewImage,
    ImageLoaded(Result<(PathBuf, ImageProcessor), String>),
    ImageSaved(Result<(), String>),
    ToggleLocalMosaicMode,
    ToggleArrowMode,
    MousePressed(f32),
    MouseReleased(f32),
    UpdateBrushRadius(u32),
    UpdateBrushIntensity(f32),
    UpdateArrowWidth(f32),
    MouseMoved(iced::Point, f32),
    MouseWheel(f32),  // 滚轮缩放，正值放大，负值缩小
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
    ToggleCropMode,
    PerformCrop,
    CancelCrop,
    Tick(std::time::Instant),
    UpdateMosaicGranularity(u32),
    ToggleAutoDegrade(bool),
}
