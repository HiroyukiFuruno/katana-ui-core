use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotionArtifactError {
    EmptySequence,
    FrameCount {
        expected: usize,
        actual: usize,
    },
    DuplicateStage(String),
    StaleStage {
        expected: String,
        actual: String,
    },
    MissingPng(PathBuf),
    MissingProvenance(PathBuf),
    InvalidPng {
        path: PathBuf,
        reason: String,
    },
    WrongDimensions {
        path: PathBuf,
        expected: (u32, u32),
        actual: (u32, u32),
    },
    BadPngSha {
        path: PathBuf,
    },
    EmptyPixels(PathBuf),
    InvalidSettings,
    Encoder(String),
    Io(String),
    Json(String),
}

impl std::fmt::Display for MotionArtifactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptySequence => f.write_str("motion receipt sequence is empty"),
            Self::FrameCount { expected, actual } => {
                write!(f, "expected {expected} frames, got {actual}")
            }
            Self::DuplicateStage(stage) => write!(f, "duplicate stage: {stage}"),
            Self::StaleStage { expected, actual } => {
                write!(f, "stale stage: expected {expected}, got {actual}")
            }
            Self::MissingPng(path) => write!(f, "missing PNG: {}", path.display()),
            Self::MissingProvenance(path) => {
                write!(f, "missing root provenance: {}", path.display())
            }
            Self::InvalidPng { path, reason } => {
                write!(f, "invalid PNG {}: {reason}", path.display())
            }
            Self::WrongDimensions {
                path,
                expected,
                actual,
            } => write!(
                f,
                "wrong dimensions {}: expected {expected:?}, got {actual:?}",
                path.display()
            ),
            Self::BadPngSha { path } => write!(f, "PNG SHA-256 mismatch: {}", path.display()),
            Self::EmptyPixels(path) => write!(f, "PNG has no non-empty pixels: {}", path.display()),
            Self::InvalidSettings => f.write_str("invalid motion artifact settings"),
            Self::Encoder(error) => write!(f, "motion encoder failure: {error}"),
            Self::Io(error) => write!(f, "motion artifact I/O failure: {error}"),
            Self::Json(error) => write!(f, "motion manifest failure: {error}"),
        }
    }
}

impl std::error::Error for MotionArtifactError {}

#[cfg(test)]
mod tests {
    use super::MotionArtifactError;

    #[test]
    fn motion_artifact_error_display_is_covered() {
        let errors = rendered_errors();
        let expected_fragments = [
            "empty",
            "expected 3",
            "duplicate stage",
            "stale stage",
            "missing PNG",
            "missing root provenance",
            "invalid PNG",
            "wrong dimensions",
            "PNG SHA-256 mismatch",
            "PNG has no non-empty pixels",
            "invalid motion artifact settings",
            "motion encoder failure",
            "motion artifact I/O failure",
            "motion manifest failure",
        ];
        for (error, expected) in errors.iter().zip(expected_fragments) {
            assert!(error.contains(expected));
        }
    }

    fn rendered_errors() -> [String; 14] {
        [
            MotionArtifactError::EmptySequence.to_string(),
            MotionArtifactError::FrameCount {
                expected: 3,
                actual: 1,
            }
            .to_string(),
            MotionArtifactError::DuplicateStage("stage-0".to_owned()).to_string(),
            MotionArtifactError::StaleStage {
                expected: "frame-000".to_owned(),
                actual: "frame-001".to_owned(),
            }
            .to_string(),
            MotionArtifactError::MissingPng(std::path::PathBuf::from("/tmp/a")).to_string(),
            MotionArtifactError::MissingProvenance(std::path::PathBuf::from("/tmp/a.json"))
                .to_string(),
            MotionArtifactError::InvalidPng {
                path: "/tmp/a.png".into(),
                reason: "bad".to_owned(),
            }
            .to_string(),
            MotionArtifactError::WrongDimensions {
                path: "/tmp/a.png".into(),
                expected: (1, 1),
                actual: (2, 2),
            }
            .to_string(),
            MotionArtifactError::BadPngSha {
                path: "/tmp/a.png".into(),
            }
            .to_string(),
            MotionArtifactError::EmptyPixels("/tmp/a.png".into()).to_string(),
            MotionArtifactError::InvalidSettings.to_string(),
            MotionArtifactError::Encoder("ffmpeg".to_owned()).to_string(),
            MotionArtifactError::Io("io".to_owned()).to_string(),
            MotionArtifactError::Json("json".to_owned()).to_string(),
        ]
    }
}
