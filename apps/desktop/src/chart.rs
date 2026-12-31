use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Pure Rust anti-aliased sparkline + gradient area chart renderer.
pub fn render_sparkline(
    values: &[f32],
    min: f32,
    max: f32,
    stroke: [u8; 3],
    bg: [u8; 3],
    width: u32,
    height: u32,
) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let pixels = buf.make_mut_slice();

    for p in pixels.iter_mut() {
        p.r = bg[0];
        p.g = bg[1];
        p.b = bg[2];
        p.a = 255;
    }

    if values.len() < 2 || width < 4 || height < 4 {
        return Image::from_rgba8(buf);
    }

    let range = (max - min).max(1.0);
    let pad_y = 4.0_f32;
    let usable_h = (height as f32 - pad_y * 2.0).max(1.0);

    // Precompute interpolated Y per X column
    let n = values.len() as f32;
    let mut ys = vec![0.0_f32; width as usize];
    for x in 0..width {
        let t = (x as f32 / (width - 1) as f32) * (n - 1.0);
        let i0 = t.floor() as usize;
        let i1 = (i0 + 1).min(values.len() - 1);
        let frac = t - i0 as f32;
        let v = values[i0] * (1.0 - frac) + values[i1] * frac;
        let norm = ((v - min) / range).clamp(0.0, 1.0);
        ys[x as usize] = height as f32 - pad_y - norm * usable_h;
    }

    for x in 0..width as usize {
        let line_y = ys[x];
        // Compute local slope for consistent anti-aliased thickness
        let dy = if x + 1 < width as usize {
            ys[x + 1] - line_y
        } else if x > 0 {
            line_y - ys[x - 1]
        } else {
            0.0
        };
        let norm_factor = (1.0 + dy * dy).sqrt();

        for y in 0..height as usize {
            let fy = y as f32;
            let idx = y * width as usize + x;
            let dist = (fy - line_y).abs() / norm_factor;

            // Soft area fill below the line
            if fy > line_y {
                let depth = ((fy - line_y) / (height as f32 - line_y).max(1.0)).clamp(0.0, 1.0);
                let fill_alpha = 0.22 * (1.0 - depth * 0.9);
                blend(&mut pixels[idx], stroke, fill_alpha);
            }

            // Smooth 1.8px stroke
            let stroke_alpha = (1.3 - dist).clamp(0.0, 1.0);
            if stroke_alpha > 0.01 {
                blend(&mut pixels[idx], stroke, stroke_alpha);
            }
        }
    }

    Image::from_rgba8(buf)
}

#[inline]
fn blend(dst: &mut Rgba8Pixel, rgb: [u8; 3], alpha: f32) {
    let inv = 1.0 - alpha;
    dst.r = (dst.r as f32 * inv + rgb[0] as f32 * alpha).round().clamp(0.0, 255.0) as u8;
    dst.g = (dst.g as f32 * inv + rgb[1] as f32 * alpha).round().clamp(0.0, 255.0) as u8;
    dst.b = (dst.b as f32 * inv + rgb[2] as f32 * alpha).round().clamp(0.0, 255.0) as u8;
    dst.a = 255;
}
