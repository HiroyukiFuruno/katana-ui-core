use super::{
    BOUNDED_READ_CHUNK_BYTES, BTreeSet, Digest, LoadedReceipts,
    MAX_VARIABLE_VIEWPORT_ENCODED_PNG_BYTES, MAX_VARIABLE_VIEWPORT_PROVENANCE_BYTES,
    MotionArtifactError, OpaqueRootArtifactReceipt, Path, RGBA_CHANNEL_COUNT, Read, Rgba,
    RgbaImage, Sha256, VariableViewportSourceViewport, decode_receipt_png, expected_stage_name,
    hash_sha256, io_error, validate_normalized_working_set, validate_provenance_bytes,
};

pub(in super::super) fn load_receipts(
    receipts: &[OpaqueRootArtifactReceipt],
) -> Result<LoadedReceipts, MotionArtifactError> {
    validate_normalized_working_set(receipts)?;
    let mut stages = BTreeSet::new();
    let mut images = Vec::with_capacity(receipts.len());
    let mut source_viewports = Vec::with_capacity(receipts.len());
    let mut source_png_sha256 = Vec::with_capacity(receipts.len());
    let mut root_record_hashes = Vec::with_capacity(receipts.len());
    let mut frame_sequence = Sha256::new();
    frame_sequence.update((receipts.len() as u64).to_le_bytes());

    for (index, opaque) in receipts.iter().enumerate() {
        let receipt = opaque.artifact();
        validate_receipt_stage(index, receipt, &mut stages)?;
        let bytes = verified_png_bytes(receipt)?;
        let rgba = decode_receipt_png(receipt, &bytes)?;

        frame_sequence.update((bytes.len() as u64).to_le_bytes());
        frame_sequence.update(&bytes);
        source_viewports.push(VariableViewportSourceViewport {
            width: receipt.width(),
            height: receipt.height(),
        });
        source_png_sha256.push(receipt.png_sha256().to_owned());
        root_record_hashes.push(receipt.root_record_hash().to_owned());
        images.push(rgba);
    }

    Ok(LoadedReceipts {
        images,
        source_viewports,
        source_png_sha256,
        root_record_hashes,
        frame_sequence_sha256: hex::encode(frame_sequence.finalize()),
    })
}

pub(super) fn validate_receipt_stage<'a>(
    index: usize,
    receipt: &'a crate::egui::FullRootArtifact,
    stages: &mut BTreeSet<&'a str>,
) -> Result<(), MotionArtifactError> {
    if !stages.insert(receipt.stage_id()) {
        return Err(MotionArtifactError::DuplicateStage(
            receipt.stage_id().to_owned(),
        ));
    }
    let expected = expected_stage_name(index);
    if receipt.stage_id() != expected {
        return Err(MotionArtifactError::StaleStage {
            expected,
            actual: receipt.stage_id().to_owned(),
        });
    }
    Ok(())
}

pub(super) fn verified_png_bytes(
    receipt: &crate::egui::FullRootArtifact,
) -> Result<Vec<u8>, MotionArtifactError> {
    if !receipt.png_path().is_file() {
        return Err(MotionArtifactError::MissingPng(
            receipt.png_path().to_path_buf(),
        ));
    }
    if !receipt.manifest_path().is_file() {
        return Err(MotionArtifactError::MissingProvenance(
            receipt.manifest_path().to_path_buf(),
        ));
    }
    let bytes = read_bounded_file(receipt.png_path(), MAX_VARIABLE_VIEWPORT_ENCODED_PNG_BYTES)?;
    if hash_sha256(&bytes) != receipt.png_sha256() {
        return Err(MotionArtifactError::BadPngSha {
            path: receipt.png_path().to_path_buf(),
        });
    }
    let provenance = read_bounded_file(
        receipt.manifest_path(),
        MAX_VARIABLE_VIEWPORT_PROVENANCE_BYTES,
    )?;
    validate_provenance_bytes(receipt, &provenance)?;
    Ok(bytes)
}

pub(in super::super) fn read_bounded_file(
    path: &Path,
    maximum_bytes: u64,
) -> Result<Vec<u8>, MotionArtifactError> {
    let file = std::fs::File::open(path).map_err(io_error)?;
    let initial_length = file.metadata().map_err(io_error)?.len();
    if initial_length > maximum_bytes {
        return Err(MotionArtifactError::InvalidSettings);
    }
    read_bounded(file, initial_length, maximum_bytes)
}

pub(in super::super) fn read_bounded(
    reader: impl Read,
    initial_length: u64,
    maximum_bytes: u64,
) -> Result<Vec<u8>, MotionArtifactError> {
    let bounded_limit = maximum_bytes
        .checked_add(1)
        .ok_or(MotionArtifactError::InvalidSettings)?;
    let maximum_bytes =
        usize::try_from(maximum_bytes).map_err(|_| MotionArtifactError::InvalidSettings)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(
            usize::try_from(initial_length).map_err(|_| MotionArtifactError::InvalidSettings)?,
        )
        .map_err(|_| MotionArtifactError::InvalidSettings)?;
    let mut reader = reader.take(bounded_limit);
    let mut chunk = [0_u8; BOUNDED_READ_CHUNK_BYTES];
    loop {
        let count = reader.read(&mut chunk).map_err(io_error)?;
        if count == 0 {
            return Ok(bytes);
        }
        let length = bytes
            .len()
            .checked_add(count)
            .ok_or(MotionArtifactError::InvalidSettings)?;
        if length > maximum_bytes {
            return Err(MotionArtifactError::InvalidSettings);
        }
        bytes
            .try_reserve_exact(count)
            .map_err(|_| MotionArtifactError::InvalidSettings)?;
        bytes.extend_from_slice(&chunk[..count]);
    }
}

pub(super) fn rgba_bytes(width: u32, height: u32) -> Result<u64, MotionArtifactError> {
    u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(RGBA_CHANNEL_COUNT))
        .filter(|bytes| *bytes > 0)
        .ok_or(MotionArtifactError::InvalidSettings)
}

pub(in super::super) fn normalize_frames(
    images: &[RgbaImage],
    width: u32,
    height: u32,
) -> Vec<RgbaImage> {
    images
        .iter()
        .map(|source| {
            let mut canvas = RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, u8::MAX]));
            for (x, y, pixel) in source.enumerate_pixels() {
                canvas.put_pixel(x, y, *pixel);
            }
            canvas
        })
        .collect()
}
