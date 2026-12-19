use super::{
    DEFAULT_ENCODER, DEFAULT_MUXER, DEFAULT_PIXEL_FORMAT, Ffmpeg, MotionArtifactError,
    MotionArtifactSettings, Output, Path, PathBuf, ProcessService, ROOT_IMAGE_PATTERN,
};

impl Ffmpeg {
    pub(in super::super) fn discover() -> Result<Self, MotionArtifactError> {
        let path = find_executable("ffmpeg")
            .ok_or(MotionArtifactError::Encoder("ffmpeg was not found".into()))?;
        Self::discover_at(&path)
    }

    pub(in super::super) fn discover_at(path: &Path) -> Result<Self, MotionArtifactError> {
        let service = ProcessService;
        let version = discover_version(path, &service)?;

        let encoders = service
            .run_output(path, ["-hide_banner", "-loglevel", "error", "-encoders"])
            .map_err(|error| MotionArtifactError::Encoder(format!("ffmpeg -encoders: {error}")))?;
        if !encoders.status.success() {
            return Err(MotionArtifactError::Encoder(process_detail(&encoders)));
        }
        if !String::from_utf8_lossy(&encoders.stdout)
            .lines()
            .any(|line| {
                let mut fields = line.split_whitespace();
                fields.next().is_some_and(|flags| flags.contains('V'))
                    && fields.next() == Some(DEFAULT_ENCODER)
            })
        {
            return Err(MotionArtifactError::Encoder(
                "required video encoder is unavailable".into(),
            ));
        }

        let formats = service
            .run_output(path, ["-hide_banner", "-loglevel", "error", "-formats"])
            .map_err(|error| MotionArtifactError::Encoder(format!("ffmpeg -formats: {error}")))?;
        if !formats.status.success() {
            return Err(MotionArtifactError::Encoder(process_detail(&formats)));
        }
        if !String::from_utf8_lossy(&formats.stdout)
            .lines()
            .any(|line| {
                let mut fields = line.split_whitespace();
                fields.next().is_some_and(|flags| flags.contains('E'))
                    && fields.next() == Some(DEFAULT_MUXER)
            })
        {
            return Err(MotionArtifactError::Encoder(
                "required video muxer is unavailable".into(),
            ));
        }
        Ok(Self {
            path: path.to_path_buf(),
            version,
        })
    }

    pub(in super::super) fn encode(
        &self,
        output: &Path,
        dir: &Path,
        count: usize,
        settings: MotionArtifactSettings,
    ) -> Result<(), MotionArtifactError> {
        let pattern = dir.join(ROOT_IMAGE_PATTERN);
        let args = [
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-framerate",
            &format!("{}/{}", settings.fps_numerator, settings.fps_denominator),
            "-start_number",
            "0",
            "-i",
            pattern.to_str().unwrap_or_default(),
            "-frames:v",
            &count.to_string(),
            "-an",
            "-c:v",
            DEFAULT_ENCODER,
            "-crf",
            "0",
            "-pix_fmt",
            DEFAULT_PIXEL_FORMAT,
            "-f",
            DEFAULT_MUXER,
            output.to_str().unwrap_or_default(),
        ];
        let service = ProcessService;
        let result = service
            .run_output(&self.path, args)
            .map_err(|error| MotionArtifactError::Encoder(format!("ffmpeg encode: {error}")))?;
        if !result.status.success()
            || !output.is_file()
            || !std::fs::metadata(output).is_ok_and(|metadata| metadata.len() > 0)
        {
            return Err(MotionArtifactError::Encoder(process_detail(&result)));
        }
        Ok(())
    }
}

pub(super) fn discover_version(
    path: &Path,
    service: &ProcessService,
) -> Result<String, MotionArtifactError> {
    let output = service
        .run_output(path, ["-version"])
        .map_err(|error| MotionArtifactError::Encoder(format!("ffmpeg -version: {error}")))?;
    if !output.status.success() {
        return Err(MotionArtifactError::Encoder(process_detail(&output)));
    }
    let version = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    if version.is_empty() {
        Err(MotionArtifactError::Encoder(
            "ffmpeg version is empty".into(),
        ))
    } else {
        Ok(version)
    }
}

pub(super) fn find_executable(name: &str) -> Option<PathBuf> {
    let names = executable_names(name, std::env::consts::EXE_SUFFIX);
    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
            .find(|path| path.is_file())
            .and_then(|path| std::fs::canonicalize(path).ok())
    })
}

pub(super) fn executable_names(name: &str, suffix: &str) -> Vec<String> {
    let mut names = vec![name.to_owned()];
    if !suffix.is_empty() {
        names.push(format!("{name}{suffix}"));
    }
    names
}

pub(super) fn process_detail(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if stderr.is_empty() {
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if stdout.is_empty() {
            output.status.to_string()
        } else {
            stdout
        }
    } else {
        stderr
    }
}
