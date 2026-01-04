use thiserror::Error;

/// 图像处理器错误类型
#[derive(Debug, Error)]
pub enum ImageProcessorError {
    #[error("加载图片失败: {0}")]
    LoadError(String),
    #[error("保存图片失败: {0}")]
    SaveError(String),
    #[error("图片尺寸无效: {0}x{1}")]
    InvalidDimensions(u32, u32),
    #[error("坐标超出范围: ({0}, {1})")]
    OutOfBounds(u32, u32),
}
