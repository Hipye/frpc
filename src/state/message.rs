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
    ToggleCropMode,
    PerformCrop,
    CancelCrop,
}
