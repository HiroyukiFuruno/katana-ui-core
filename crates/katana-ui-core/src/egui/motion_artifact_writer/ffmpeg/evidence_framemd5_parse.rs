use super::{
    DEFAULT_PIXEL_FORMAT, FRAME_MD5_HEX_LENGTH, Ffmpeg, FrameEvidence, MotionArtifactError,
    MotionArtifactSettings, Path, ProcessService, ROOT_IMAGE_PATTERN, STAGE_DIMENSIONS_PREFIX,
    process_detail,
};

impl Ffmpeg {
    pub(in super::super) fn source_evidence(
        &self,
        dir: &Path,
        count: usize,
        settings: MotionArtifactSettings,
    ) -> Result<FrameEvidence, MotionArtifactError> {
        let pattern = dir.join(ROOT_IMAGE_PATTERN);
        self.frame_evidence([
            "-framerate",
            &format!("{}/{}", settings.fps_numerator, settings.fps_denominator),
            "-start_number",
            "0",
            "-i",
            pattern.to_str().unwrap_or_default(),
            "-frames:v",
            &count.to_string(),
            "-map",
            "0:v:0",
            "-pix_fmt",
            DEFAULT_PIXEL_FORMAT,
            "-f",
            "framemd5",
            "-",
        ])
    }

    pub(in super::super) fn decode(
        &self,
        path: &Path,
    ) -> Result<FrameEvidence, MotionArtifactError> {
        self.frame_evidence([
            "-i",
            path.to_str().unwrap_or_default(),
            "-map",
            "0:v:0",
            "-pix_fmt",
            DEFAULT_PIXEL_FORMAT,
            "-f",
            "framemd5",
            "-",
        ])
    }

    pub(super) fn frame_evidence<const N: usize>(
        &self,
        body_args: [&str; N],
    ) -> Result<FrameEvidence, MotionArtifactError> {
        let service = ProcessService;
        let mut args = vec!["-hide_banner", "-loglevel", "error"];
        args.extend(body_args);
        let result = service
            .run_output(&self.path, args)
            .map_err(|error| MotionArtifactError::Encoder(format!("ffmpeg decode: {error}")))?;
        if !result.status.success() {
            return Err(MotionArtifactError::Encoder(process_detail(&result)));
        }
        let text = String::from_utf8_lossy(&result.stdout);
        let dimensions = parse_framemd5_dimensions(&text)?;
        let frame_hashes = text
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .map(parse_framemd5_hash)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(FrameEvidence {
            frame_hashes,
            width: dimensions.0,
            height: dimensions.1,
        })
    }
}

pub(super) fn parse_framemd5_dimensions(text: &str) -> Result<(u32, u32), MotionArtifactError> {
    let dimensions = text
        .lines()
        .find_map(|line| line.strip_prefix(STAGE_DIMENSIONS_PREFIX))
        .and_then(|value| {
            let mut parts = value.trim().split('x');
            Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
        })
        .ok_or_else(|| MotionArtifactError::Encoder("decoder omitted dimensions".into()))?;
    Ok(dimensions)
}

pub(super) fn parse_framemd5_hash(line: &str) -> Result<String, MotionArtifactError> {
    let hash = line
        .rsplit(',')
        .next()
        .map(str::trim)
        .filter(|hash| {
            hash.len() == FRAME_MD5_HEX_LENGTH && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .ok_or_else(|| {
            MotionArtifactError::Encoder("decoder emitted an invalid frame hash".into())
        })?;
    Ok(hash.to_ascii_lowercase())
}
