pub(super) use super::metadata_types::{
    FrameRootMetadata, FullRootArtifact, FullRootArtifactError, FullRootArtifactManifest,
};
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

impl FullRootArtifact {
    pub(super) fn from_metadata(metadata: FrameRootMetadata<'_>, png_sha256: String) -> Self {
        Self {
            stage_id: metadata.stage_id.to_owned(),
            png_path: metadata.png_path,
            manifest_path: metadata.manifest_path,
            width: metadata.width,
            height: metadata.height,
            root_record_hash: metadata.root_record_hash.to_owned(),
            pixel_hash: metadata.pixel_hash,
            png_sha256,
        }
    }

    #[must_use]
    pub fn stage_id(&self) -> &str {
        &self.stage_id
    }

    #[must_use]
    pub fn png_path(&self) -> &Path {
        &self.png_path
    }

    #[must_use]
    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[must_use]
    pub fn root_record_hash(&self) -> &str {
        &self.root_record_hash
    }

    #[must_use]
    pub fn pixel_hash(&self) -> &str {
        &self.pixel_hash
    }

    #[must_use]
    pub fn png_sha256(&self) -> &str {
        &self.png_sha256
    }

    #[must_use]
    #[cfg(test)]
    pub(crate) fn from_test_parts(
        stage_id: String,
        png_path: PathBuf,
        manifest_path: PathBuf,
        width: u32,
        height: u32,
        root_record_hash: String,
        pixel_hash: String,
        png_sha256: String,
    ) -> Self {
        Self {
            stage_id,
            png_path,
            manifest_path,
            width,
            height,
            root_record_hash,
            pixel_hash,
            png_sha256,
        }
    }
}

impl<'a> FullRootArtifactManifest<'a> {
    #[cfg(test)]
    pub(super) const fn from_test_parts(
        width: u32,
        height: u32,
        root_record_hash: &'a str,
        pixel_hash: &'a str,
        png_sha256: &'a str,
        png_path: &'a Path,
    ) -> Self {
        Self {
            width,
            height,
            root_record_hash,
            pixel_hash,
            png_sha256,
            png_path,
        }
    }
}

impl FrameRootMetadata<'_> {
    #[must_use]
    pub(super) fn manifest<'a>(&'a self, png_sha256: &'a str) -> FullRootArtifactManifest<'a> {
        FullRootArtifactManifest {
            width: self.width,
            height: self.height,
            root_record_hash: self.root_record_hash,
            pixel_hash: &self.pixel_hash,
            png_sha256,
            png_path: &self.png_path,
        }
    }
}

impl std::fmt::Display for FullRootArtifactError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPath(reason) => {
                write!(formatter, "invalid artifact output path: {reason}")
            }
            Self::InvalidStageId => formatter.write_str("invalid artifact stage id"),
            Self::ZeroDimensions => formatter.write_str("root frame dimensions must be non-zero"),
            Self::DimensionOverflow => {
                formatter.write_str("root frame dimensions overflow RGBA size")
            }
            Self::RgbaLength { expected, actual } => {
                write!(
                    formatter,
                    "root frame has {actual} RGBA bytes; expected {expected}"
                )
            }
            Self::EmptyPixels => formatter.write_str("root frame pixels are empty"),
            Self::FrameHashMismatch => {
                formatter.write_str("root frame pixel hash does not match its record")
            }
            Self::EmptyPng => formatter.write_str("encoded root PNG is empty"),
            Self::CreateDirectory(error) => {
                write!(formatter, "artifact directory creation failed: {error}")
            }
            Self::Encode(error) => write!(formatter, "root PNG encoding failed: {error}"),
            Self::ManifestEncode(error) => {
                write!(formatter, "root manifest encoding failed: {error}")
            }
            Self::Write { path, source } => {
                write!(
                    formatter,
                    "artifact write failed for {}: {source}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for FullRootArtifactError {}

#[cfg(test)]
#[path = "metadata/tests.rs"]
mod tests;
