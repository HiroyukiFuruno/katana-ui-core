use super::{
    BTreeSet, DEFAULT_GIF_FILENAME, DEFAULT_MP4_FILENAME, Digest, Ffmpeg, FullRootArtifact,
    LoadedFullRootFrames, MotionArtifact, MotionArtifactError, MotionArtifactSettings,
    MotionArtifactWriter, OpaqueMotionReceiptSequence, Path, RgbaImage, Sha256,
    decode_full_root_frame, expected_stage_name, hash_sha256, io_error, validate_provenance,
    validate_settings, verify_decoded_full_root_evidence, write_full_root_manifest, write_gif,
};

impl MotionArtifactWriter {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    pub fn write(
        &self,
        receipts: &[FullRootArtifact],
        output_dir: &Path,
        settings: MotionArtifactSettings,
    ) -> Result<MotionArtifact, MotionArtifactError> {
        self.write_full_root(receipts, output_dir, settings)
    }

    pub fn write_opaque(
        &self,
        sequence: &OpaqueMotionReceiptSequence,
        output_dir: &Path,
    ) -> Result<MotionArtifact, MotionArtifactError> {
        let receipts = sequence
            .receipts()
            .iter()
            .map(|receipt| receipt.artifact().clone())
            .collect::<Vec<_>>();
        let Some(first) = receipts.first() else {
            return Err(MotionArtifactError::EmptySequence);
        };
        let settings = MotionArtifactSettings::new(receipts.len(), first.width(), first.height());
        self.write_full_root(&receipts, output_dir, settings)
    }

    pub(crate) fn write_full_root(
        &self,
        receipts: &[FullRootArtifact],
        output_dir: &Path,
        settings: MotionArtifactSettings,
    ) -> Result<MotionArtifact, MotionArtifactError> {
        validate_full_root_input(receipts, settings)?;
        std::fs::create_dir_all(output_dir).map_err(io_error)?;
        let frames = load_full_root_frames(receipts, settings)?;
        let gif_path = output_dir.join(DEFAULT_GIF_FILENAME);
        write_gif(&frames.images, &gif_path, settings.fps_denominator).map_err(io_error)?;
        let mp4_path = output_dir.join(DEFAULT_MP4_FILENAME);
        let ffmpeg = Ffmpeg::discover()?;
        let source_evidence = ffmpeg.source_evidence(output_dir, frames.images.len(), settings)?;
        ffmpeg.encode(&mp4_path, output_dir, frames.images.len(), settings)?;
        let decoded_evidence = ffmpeg.decode(&mp4_path)?;
        verify_decoded_full_root_evidence(&decoded_evidence, &source_evidence, &frames, settings)?;
        write_full_root_manifest(
            output_dir,
            settings,
            frames,
            gif_path,
            mp4_path,
            ffmpeg,
            source_evidence,
            decoded_evidence,
        )
    }
}

pub(super) fn validate_full_root_input(
    receipts: &[FullRootArtifact],
    settings: MotionArtifactSettings,
) -> Result<(), MotionArtifactError> {
    if receipts.is_empty() {
        return Err(MotionArtifactError::EmptySequence);
    }
    validate_settings(settings)?;
    if receipts.len() != settings.expected_frame_count {
        return Err(MotionArtifactError::FrameCount {
            expected: settings.expected_frame_count,
            actual: receipts.len(),
        });
    }
    Ok(())
}

pub(super) fn load_full_root_frames(
    receipts: &[FullRootArtifact],
    settings: MotionArtifactSettings,
) -> Result<LoadedFullRootFrames, MotionArtifactError> {
    let mut stages = BTreeSet::<String>::new();
    let mut frames = LoadedFullRootFrames {
        images: Vec::with_capacity(receipts.len()),
        root_hashes: Vec::with_capacity(receipts.len()),
        frame_sequence_sha256: String::new(),
    };
    let mut frame_sequence = Sha256::new();
    frame_sequence.update((receipts.len() as u64).to_le_bytes());
    for (index, receipt) in receipts.iter().enumerate() {
        let (image, bytes) = load_full_root_frame(receipt, index, settings, &mut stages)?;
        frame_sequence.update((bytes.len() as u64).to_le_bytes());
        frame_sequence.update(&bytes);
        frames
            .root_hashes
            .push(receipt.root_record_hash().to_owned());
        frames.images.push(image);
    }
    frames.frame_sequence_sha256 = hex::encode(frame_sequence.finalize());
    Ok(frames)
}

pub(super) fn load_full_root_frame(
    receipt: &FullRootArtifact,
    index: usize,
    settings: MotionArtifactSettings,
    stages: &mut BTreeSet<String>,
) -> Result<(RgbaImage, Vec<u8>), MotionArtifactError> {
    if !stages.insert(receipt.stage_id().to_owned()) {
        return Err(MotionArtifactError::DuplicateStage(
            receipt.stage_id().to_owned(),
        ));
    }
    let expected_stage = expected_stage_name(index);
    if receipt.stage_id() != expected_stage {
        return Err(MotionArtifactError::StaleStage {
            expected: expected_stage,
            actual: receipt.stage_id().to_owned(),
        });
    }
    let png = receipt.png_path();
    if !png.is_file() {
        return Err(MotionArtifactError::MissingPng(png.to_path_buf()));
    }
    if !receipt.manifest_path().is_file() {
        return Err(MotionArtifactError::MissingProvenance(
            receipt.manifest_path().to_path_buf(),
        ));
    }
    let bytes = std::fs::read(png).map_err(io_error)?;
    if hash_sha256(&bytes) != receipt.png_sha256() {
        return Err(MotionArtifactError::BadPngSha {
            path: png.to_path_buf(),
        });
    }
    validate_provenance(receipt)?;
    decode_full_root_frame(png, &bytes, settings).map(|image| (image, bytes))
}
