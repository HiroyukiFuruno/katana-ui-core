use super::text_surface::TextSurfacePaintTexture;
use crate::render_model::{RGBA_CHANNEL_COUNT, UiRect};

pub(super) fn texture_tiles(
    bounds: UiRect,
    texture: &TextSurfacePaintTexture,
    max_texture_side: usize,
) -> impl Iterator<Item = (UiRect, TextSurfacePaintTexture)> + '_ {
    rgba_texture_tiles(
        bounds,
        &texture.identity,
        texture.width,
        texture.height,
        &texture.rgba_pixels,
        max_texture_side,
    )
}

pub(super) fn rgba_texture_tiles<'a>(
    bounds: UiRect,
    identity: &'a str,
    texture_width: u32,
    texture_height: u32,
    rgba_pixels: &'a [u8],
    max_texture_side: usize,
) -> impl Iterator<Item = (UiRect, TextSurfacePaintTexture)> + 'a {
    let mut cursor = TileCursor::new(texture_width, texture_height, max_texture_side);
    std::iter::from_fn(move || cursor.next_tile(bounds, identity, rgba_pixels))
}

struct TileCursor {
    width: usize,
    height: usize,
    tile_width: usize,
    tile_height: usize,
    x: usize,
    y: usize,
}

impl TileCursor {
    fn new(texture_width: u32, texture_height: u32, max_texture_side: usize) -> Self {
        let width = usize::try_from(texture_width).unwrap_or_default();
        let height = usize::try_from(texture_height).unwrap_or_default();
        Self {
            width,
            height,
            tile_width: width.min(max_texture_side),
            tile_height: height.min(max_texture_side),
            x: 0,
            y: 0,
        }
    }

    fn next_tile(
        &mut self,
        bounds: UiRect,
        identity: &str,
        rgba_pixels: &[u8],
    ) -> Option<(UiRect, TextSurfacePaintTexture)> {
        if self.width == 0 || self.height == 0 || self.tile_width == 0 || self.y >= self.height {
            return None;
        }
        let current_width = self.tile_width.min(self.width - self.x);
        let current_height = self.tile_height.min(self.height - self.y);
        let tile = self.tile(identity, rgba_pixels, current_width, current_height);
        let tile_bounds = self.tile_bounds(bounds, current_width, current_height);
        self.advance(current_width, current_height);
        Some((tile_bounds, tile))
    }

    fn tile(
        &self,
        identity: &str,
        rgba_pixels: &[u8],
        current_width: usize,
        current_height: usize,
    ) -> TextSurfacePaintTexture {
        let mut pixels = Vec::with_capacity(
            current_width
                .saturating_mul(current_height)
                .saturating_mul(RGBA_CHANNEL_COUNT),
        );
        for row in self.y..self.y + current_height {
            let start = row
                .saturating_mul(self.width)
                .saturating_add(self.x)
                .saturating_mul(RGBA_CHANNEL_COUNT);
            let end = start.saturating_add(current_width.saturating_mul(RGBA_CHANNEL_COUNT));
            pixels.extend_from_slice(&rgba_pixels[start..end]);
        }
        TextSurfacePaintTexture {
            identity: format!(
                "{}:{}:{}:{}x{}",
                identity, self.x, self.y, current_width, current_height
            ),
            width: u32::try_from(current_width).unwrap_or_default(),
            height: u32::try_from(current_height).unwrap_or_default(),
            rgba_pixels: pixels,
        }
    }

    fn tile_bounds(&self, bounds: UiRect, current_width: usize, current_height: usize) -> UiRect {
        UiRect::new(
            bounds
                .x
                .saturating_add((self.x.saturating_mul(bounds.width as usize) / self.width) as i32),
            bounds.y.saturating_add(
                (self.y.saturating_mul(bounds.height as usize) / self.height) as i32,
            ),
            scaled_extent(self.x, current_width, bounds.width, self.width),
            scaled_extent(self.y, current_height, bounds.height, self.height),
        )
    }

    fn advance(&mut self, current_width: usize, current_height: usize) {
        self.x = self.x.saturating_add(current_width);
        if self.x >= self.width {
            self.x = 0;
            self.y = self.y.saturating_add(current_height);
        }
    }
}

fn scaled_extent(offset: usize, length: usize, bounds_extent: u32, texture_extent: usize) -> u32 {
    u32::try_from(
        ((offset + length).saturating_mul(bounds_extent as usize) / texture_extent)
            .saturating_sub(offset.saturating_mul(bounds_extent as usize) / texture_extent),
    )
    .unwrap_or_default()
}
