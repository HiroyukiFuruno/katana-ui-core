use super::super::model::PlatformTextRasterError;
use std::collections::HashSet;

pub(super) fn collect_face_line_heights(
    database: &cosmic_text::fontdb::Database,
    glyph_metrics: Vec<(cosmic_text::fontdb::ID, f32)>,
) -> Result<Vec<f32>, PlatformTextRasterError> {
    let mut seen_faces = HashSet::new();
    glyph_metrics
        .into_iter()
        .filter(|(font_id, glyph_size)| seen_faces.insert((*font_id, glyph_size.to_bits())))
        .map(|(font_id, glyph_size)| face_line_height_for_id(database, font_id, glyph_size))
        .collect()
}

fn face_line_height_for_id(
    database: &cosmic_text::fontdb::Database,
    font_id: cosmic_text::fontdb::ID,
    glyph_size: f32,
) -> Result<f32, PlatformTextRasterError> {
    database
        .with_face_data(font_id, |data, face_index| {
            face_line_height(data, face_index, glyph_size)
        })
        .ok_or(PlatformTextRasterError::CatalogAccess)?
}

fn face_line_height(
    data: &[u8],
    face_index: u32,
    glyph_size: f32,
) -> Result<f32, PlatformTextRasterError> {
    use cosmic_text::skrifa::{MetadataProvider, instance::Size};
    let font = cosmic_text::skrifa::FontRef::from_index(data, face_index)
        .map_err(|_| PlatformTextRasterError::CatalogAccess)?;
    let metrics = font.metrics(
        Size::unscaled(),
        &[] as &[cosmic_text::skrifa::instance::NormalizedCoord],
    );
    let units = f32::from(metrics.units_per_em).max(1.0);
    Ok((metrics.ascent - metrics.descent + metrics.leading) * glyph_size / units)
}

#[cfg(test)]
pub(super) fn invalid_face_data() -> Result<f32, PlatformTextRasterError> {
    face_line_height(&[0, 1, 2, 3], 0, 16.0)
}
