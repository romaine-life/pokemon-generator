//! The sprite as a PNG.

use super::Sprite;

impl Sprite {
    /// The sprite drawn `scale` times its size, each pixel a `scale`-by-`scale` block.
    pub fn png(&self, scale: usize) -> Result<Vec<u8>, png::EncodingError> {
        let (w, h) = (self.width * scale, self.height * scale);
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header()?;
        writer.write_image_data(&self.rgba(scale))?;
        writer.finish()?;
        Ok(out)
    }

    /// The sprite's pixels as RGBA, `scale` times its size.
    pub fn rgba(&self, scale: usize) -> Vec<u8> {
        let colors: Vec<[u8; 4]> = self.palette.iter().map(|p| parse_hex(p)).collect();
        let (w, h) = (self.width * scale, self.height * scale);
        let mut data = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                data.extend_from_slice(&colors[self.pixels[(y / scale) * self.width + x / scale]]);
            }
        }
        data
    }
}

/// `#rrggbb` or `#rrggbbaa`; anything else is transparent.
fn parse_hex(s: &str) -> [u8; 4] {
    let digits = s.strip_prefix('#').unwrap_or("");
    if !digits.is_ascii() || !digits.len().is_multiple_of(2) || digits.len() < 6 {
        return [0; 4];
    }
    let bytes: Option<Vec<u8>> = (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).ok())
        .collect();
    match bytes.as_deref() {
        Some([r, g, b]) => [*r, *g, *b, 255],
        Some([r, g, b, a]) => [*r, *g, *b, *a],
        // Go's reading took the first three bytes of a longer string as opaque.
        Some([r, g, b, ..]) => [*r, *g, *b, 255],
        _ => [0; 4],
    }
}
