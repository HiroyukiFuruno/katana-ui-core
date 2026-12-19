use super::{
    ALPHA_CHANNEL, EXPECTED_SCALARS, NativeImeEvidenceArtifact, NativeImeVerificationError,
    NativeImeVerificationExpectations, RgbaCropObservation, SCHEMA_VERSION, contains_japanese,
    digest_json, is_sha256,
};

impl RgbaCropObservation {
    pub fn seal(mut self) -> Result<Self, serde_json::Error> {
        self.has_colored_pixels = self
            .pixels
            .iter()
            .any(|p| p[ALPHA_CHANNEL] > 0 && (p[0] != p[1] || p[1] != p[2]));
        self.rgba_sha256 = digest_json(&(self.width, self.height, &self.pixels))?;
        self.control_rgba_sha256 = digest_json(&(
            self.control_width,
            self.control_height,
            &self.control_pixels,
        ))?;
        Ok(self)
    }
}

impl NativeImeEvidenceArtifact {
    pub fn computed_sha256(&self) -> Result<String, serde_json::Error> {
        let mut c = self.clone();
        c.artifact_sha256.clear();
        digest_json(&c)
    }

    pub fn has_valid_digest(&self) -> Result<bool, serde_json::Error> {
        Ok(self.artifact_sha256 == self.computed_sha256()?)
    }

    pub fn seal(mut self) -> Result<Self, serde_json::Error> {
        self.artifact_sha256 = self.computed_sha256()?;
        Ok(self)
    }

    pub fn verify(
        &self,
        e: &NativeImeVerificationExpectations,
    ) -> Result<(), NativeImeVerificationError> {
        self.verify_binding(e)?;
        self.verify_transcript()?;
        self.verify_crop()?;
        self.verify_observations()?;
        if !is_sha256(&self.artifact_sha256) || !self.has_valid_digest().map_err(serialization)? {
            return Err(NativeImeVerificationError::InvalidHash("artifact_sha256"));
        }
        Ok(())
    }

    pub(super) fn verify_binding(
        &self,
        e: &NativeImeVerificationExpectations,
    ) -> Result<(), NativeImeVerificationError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(NativeImeVerificationError::InvalidSchema);
        }
        if !matches!(self.platform.as_str(), "macos" | "windows" | "linux") {
            return Err(NativeImeVerificationError::UnsupportedPlatform);
        }
        for (n, v) in [
            ("revision", &self.revision),
            ("platform", &self.platform),
            ("run_id", &self.run.run_id),
            ("challenge", &self.run.challenge),
            ("producer_id", &self.run.producer_id),
            ("runner_id", &self.run.runner_id),
            ("input_method", &self.run.input_method),
            ("artifact_sha256", &self.artifact_sha256),
        ] {
            if v.trim().is_empty() {
                return Err(NativeImeVerificationError::MissingField(n));
            }
        }
        for (n, a, w) in [
            ("revision", &self.revision, &e.revision),
            ("platform", &self.platform, &e.platform),
            ("run_id", &self.run.run_id, &e.run_id),
            ("challenge", &self.run.challenge, &e.challenge),
            ("producer_id", &self.run.producer_id, &e.producer_id),
            ("runner_id", &self.run.runner_id, &e.runner_id),
        ] {
            if a != w {
                return Err(NativeImeVerificationError::BindingMismatch(n));
            }
        }
        if e.attested_artifact_sha256 != self.artifact_sha256 {
            return Err(NativeImeVerificationError::DigestMismatch);
        }
        Ok(())
    }

    pub(super) fn verify_transcript(&self) -> Result<(), NativeImeVerificationError> {
        if self.run.origin != "os-native" {
            return Err(NativeImeVerificationError::InvalidOrigin);
        }
        if self.ime.preedit.trim().is_empty()
            || self.ime.commit.trim().is_empty()
            || !contains_japanese(&self.ime.preedit)
            || !contains_japanese(&self.ime.commit)
            || self.ime.preedit_sequence >= self.ime.commit_sequence
            || self.ime.commit != self.frame_observations.committed_text
            || self.frame_observations.committed_range_start
                >= self.frame_observations.committed_range_end
            || self.frame_observations.final_text.get(
                self.frame_observations.committed_range_start as usize
                    ..self.frame_observations.committed_range_end as usize,
            ) != Some(self.ime.commit.as_str())
        {
            return Err(NativeImeVerificationError::InvalidTranscript);
        }
        if self.scalar_sequence != EXPECTED_SCALARS
            || !self.frame_observations.final_text.contains("⭐️")
            || !self.frame_observations.final_text.contains('☆')
        {
            return Err(NativeImeVerificationError::InvalidScalars);
        }
        Ok(())
    }

    pub(super) fn verify_crop(&self) -> Result<(), NativeImeVerificationError> {
        let c = &self.rgba_crop;
        let count = c
            .width
            .checked_mul(c.height)
            .ok_or(NativeImeVerificationError::InvalidCrop)? as usize;
        let control_count = c
            .control_width
            .checked_mul(c.control_height)
            .ok_or(NativeImeVerificationError::InvalidCrop)? as usize;
        if c.width == 0
            || c.height == 0
            || c.pixels.len() != count
            || c.control_width == 0
            || c.control_height == 0
            || c.control_pixels.len() != control_count
        {
            return Err(NativeImeVerificationError::InvalidCrop);
        }
        let colored = c
            .pixels
            .iter()
            .any(|p| p[ALPHA_CHANNEL] > 0 && (p[0] != p[1] || p[1] != p[2]));
        if colored != c.has_colored_pixels
            || !colored
            || c.pixels == c.control_pixels
            || digest_json(&(c.width, c.height, &c.pixels))
                .map_err(|_| NativeImeVerificationError::InvalidCrop)?
                != c.rgba_sha256
            || digest_json(&(c.control_width, c.control_height, &c.control_pixels))
                .map_err(|_| NativeImeVerificationError::InvalidCrop)?
                != c.control_rgba_sha256
        {
            return Err(NativeImeVerificationError::InvalidCrop);
        }
        Ok(())
    }
}

pub(super) fn serialization(e: serde_json::Error) -> NativeImeVerificationError {
    NativeImeVerificationError::Serialization(e.to_string())
}
