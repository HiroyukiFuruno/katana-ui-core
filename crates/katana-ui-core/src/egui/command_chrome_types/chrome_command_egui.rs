use super::{
    EguiCommandChromeError, EguiTextSurfaceError, LogicalRasterExtent, PlatformTextRasterError,
    RenderedRaster, UiSvgRasterError,
};

impl From<PlatformTextRasterError> for EguiCommandChromeError {
    fn from(value: PlatformTextRasterError) -> Self {
        Self::Text(value)
    }
}

impl From<UiSvgRasterError> for EguiCommandChromeError {
    fn from(value: UiSvgRasterError) -> Self {
        Self::Svg(value)
    }
}

impl From<EguiTextSurfaceError> for EguiCommandChromeError {
    fn from(value: EguiTextSurfaceError) -> Self {
        Self::TextSurface(value)
    }
}

impl std::fmt::Display for EguiCommandChromeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(error) => write!(formatter, "command chrome text raster failed: {error}"),
            Self::Svg(error) => write!(formatter, "command chrome SVG raster failed: {error:?}"),
            Self::TextSurface(error) => {
                write!(formatter, "command chrome text surface failed: {error}")
            }
            Self::ArtifactSerialization(error) => {
                write!(
                    formatter,
                    "command chrome artifact serialization failed: {error}"
                )
            }
        }
    }
}

impl std::error::Error for EguiCommandChromeError {}

impl RenderedRaster {
    pub(in super::super) fn new(
        identity: String,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        scale: f32,
    ) -> Self {
        Self {
            identity,
            width: LogicalRasterExtent::from_physical(width as usize, scale),
            height: LogicalRasterExtent::from_physical(height as usize, scale),
            physical_width: width,
            physical_height: height,
            pixels,
        }
    }
}

pub(in super::super) fn logical_to_physical(value: u32, scale: f32) -> u32 {
    ((value as f32 * scale).round().max(1.0)) as u32
}
