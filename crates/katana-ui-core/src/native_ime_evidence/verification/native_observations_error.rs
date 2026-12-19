use super::{
    Digest, Error, NativeFrameObservations, NativeImeEvidenceArtifact, NativeImeVerificationError,
    SHA256_HEX_LEN, Serialize, Sha256, fmt, serialization,
};

impl NativeFrameObservations {
    pub fn observation_hashes(
        &self,
    ) -> Result<(String, String, String, String), serde_json::Error> {
        Ok((
            digest_json(&(self.measurement_width, self.measurement_height))?,
            digest_json(&self.caret)?,
            digest_json(&self.hit_tests)?,
            digest_json(&self.accesskit)?,
        ))
    }
}

impl fmt::Display for NativeImeVerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native IME evidence verification failed: {self:?}")
    }
}

impl Error for NativeImeVerificationError {}

impl NativeImeEvidenceArtifact {
    pub(super) fn verify_observations(&self) -> Result<(), NativeImeVerificationError> {
        if self.has_invalid_frame_observations() {
            return Err(NativeImeVerificationError::InvalidObservation(
                "frame observations",
            ));
        }
        if !self.has_valid_hit_tests() {
            return Err(NativeImeVerificationError::InvalidObservation("hit tests"));
        }
        self.verify_observation_hashes()
    }

    pub(super) fn has_valid_hit_tests(&self) -> bool {
        let f = &self.frame_observations;
        let crop = &self.rgba_crop;
        let text_len = f.final_text.len() as u32;
        !f.hit_tests.iter().any(|hit| {
            let target_right = hit.target_bounds.x.checked_add(hit.target_bounds.width);
            let target_bottom = hit.target_bounds.y.checked_add(hit.target_bounds.height);
            hit.range_start >= hit.range_end
                || hit.range_end > text_len
                || !f.final_text.is_char_boundary(hit.range_start as usize)
                || !f.final_text.is_char_boundary(hit.range_end as usize)
                || !matches!(hit.target.as_str(), "⭐️" | "☆")
                || f.final_text[hit.range_start as usize..hit.range_end as usize] != hit.target
                || hit.target_bounds.width == 0
                || hit.target_bounds.height == 0
                || target_right.is_none()
                || target_bottom.is_none()
                || target_right.unwrap_or(u32::MAX) > f.measurement_width
                || target_bottom.unwrap_or(u32::MAX) > f.measurement_height
                || hit.query_x >= f.measurement_width
                || hit.query_y >= f.measurement_height
                || hit.query_x < hit.target_bounds.x
                || hit.query_y < hit.target_bounds.y
                || hit.query_x >= target_right.unwrap_or(0)
                || hit.query_y >= target_bottom.unwrap_or(0)
                || (hit.target == "⭐️"
                    && (hit.target_bounds.width != crop.width
                        || hit.target_bounds.height != crop.height))
                || (hit.target == "☆"
                    && (hit.target_bounds.width != crop.control_width
                        || hit.target_bounds.height != crop.control_height))
        }) && f.hit_tests.iter().any(|hit| hit.target == "⭐️")
            && f.hit_tests.iter().any(|hit| hit.target == "☆")
    }

    pub(super) fn verify_observation_hashes(&self) -> Result<(), NativeImeVerificationError> {
        let f = &self.frame_observations;
        let h = f.observation_hashes().map_err(serialization)?;
        for (n, a, v) in [
            (
                "measurement_sha256",
                &self.observations.measurement_sha256,
                &h.0,
            ),
            ("caret_sha256", &self.observations.caret_sha256, &h.1),
            ("hit_test_sha256", &self.observations.hit_test_sha256, &h.2),
            (
                "accesskit_sha256",
                &self.observations.accesskit_sha256,
                &h.3,
            ),
        ] {
            if !is_sha256(a) || a != v {
                return Err(NativeImeVerificationError::InvalidHash(n));
            }
        }
        for (n, v) in [
            ("frame_sha256", &self.observations.frame_sha256),
            ("root_sha256", &self.observations.root_sha256),
            ("receipt_sha256", &self.observations.receipt_sha256),
            ("font_file_sha256", &self.observations.font_file_sha256),
            (
                "font_catalog_sha256",
                &self.observations.font_catalog_sha256,
            ),
        ] {
            if !is_sha256(v) {
                return Err(NativeImeVerificationError::InvalidHash(n));
            }
        }
        Ok(())
    }
}

pub(super) fn digest_json<T: Serialize>(v: &T) -> Result<String, serde_json::Error> {
    Ok(Sha256::digest(serde_json::to_vec(v)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

pub(super) fn is_sha256(v: &str) -> bool {
    v.len() == SHA256_HEX_LEN && v.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn contains_japanese(v: &str) -> bool {
    v.chars().any(|c| {
        ('\u{3040}'..='\u{30ff}').contains(&c)
            || ('\u{3400}'..='\u{4dbf}').contains(&c)
            || ('\u{4e00}'..='\u{9fff}').contains(&c)
    })
}
