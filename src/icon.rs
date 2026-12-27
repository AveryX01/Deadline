//! The Deadline icon: an hourglass with its top half draining, drawn in code.
//!
//! Shared by the app (window icon) and `build.rs`, which bakes it into the exe
//! as a multi-size .ico so Explorer and the taskbar show it too.

const CAP: [f32; 3] = [176.0, 112.0, 60.0];
const WALL: [f32; 3] = [122.0, 150.0, 170.0];
const GLASS: [f32; 3] = [208.0, 226.0, 236.0];
const SAND: [f32; 3] = [240.0, 168.0, 48.0];

/// Colour at a point in 32-unit design space, or `None` outside the hourglass.
fn color_at(x: f32, y: f32) -> Option<[f32; 3]> {
    let dx = (x - 16.0).abs();
    // Wooden caps with rounded corners.
    let (qx, qy) = ((dx - 9.5).max(0.0), ((y - 16.0).abs() - 13.0).abs() - 0.7);
    if (qx * qx + qy.max(0.0).powi(2)).sqrt() < 1.3 {
        return Some(CAP);
    }
    // Two bulbs meeting at a narrow neck.
    let t = (y - 16.0).abs() / 11.5;
    if t > 1.0 {
        return None;
    }
    let half = 2.3 + 6.7 * (1.0 - (1.0 - t).powi(2));
    if dx > half {
        return None;
    }
    if dx > half - 1.4 {
        return Some(WALL);
    }
    // Sand: dipping in the middle up top, a thin stream, a mound below.
    let sand = if y < 16.0 { y > 10.8 - dx * 0.35 } else { dx < 0.8 || y > 20.0 + dx * 0.5 };
    Some(if sand { SAND } else { GLASS })
}

/// Straight-alpha RGBA pixels, `size` x `size`, anti-aliased by 4x4 supersampling.
pub fn rgba(size: u32) -> Vec<u8> {
    const SS: u32 = 4;
    let unit = 32.0 / size as f32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut rgb, mut cover) = ([0.0f32; 3], 0.0f32);
            for s in 0..SS * SS {
                let px = (x as f32 + ((s % SS) as f32 + 0.5) / SS as f32) * unit;
                let py = (y as f32 + ((s / SS) as f32 + 0.5) / SS as f32) * unit;
                if let Some(c) = color_at(px, py) {
                    for i in 0..3 {
                        rgb[i] += c[i];
                    }
                    cover += 1.0;
                }
            }
            let alpha = (cover / (SS * SS) as f32 * 255.0).round() as u8;
            let n = cover.max(1.0);
            out.extend_from_slice(&[(rgb[0] / n) as u8, (rgb[1] / n) as u8, (rgb[2] / n) as u8, alpha]);
        }
    }
    out
}

/// A Windows .ico file containing the icon at each of `sizes` (max 256).
#[allow(dead_code)] // only used by build.rs
pub fn ico(sizes: &[u32]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes.iter().map(|&s| bmp_entry(s)).collect();
    let mut file = Vec::new();
    // ICONDIR: reserved, type 1 = icon, image count.
    file.extend_from_slice(&0u16.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&size, image) in sizes.iter().zip(&images) {
        // ICONDIRENTRY: width/height (0 means 256), palette, reserved, planes, bpp, bytes, offset.
        let dim = if size >= 256 { 0 } else { size as u8 };
        file.extend_from_slice(&[dim, dim, 0, 0]);
        file.extend_from_slice(&1u16.to_le_bytes());
        file.extend_from_slice(&32u16.to_le_bytes());
        file.extend_from_slice(&(image.len() as u32).to_le_bytes());
        file.extend_from_slice(&offset.to_le_bytes());
        offset += image.len() as u32;
    }
    for image in images {
        file.extend(image);
    }
    file
}

/// One 32-bit BMP icon image: header, bottom-up BGRA pixels, then an empty AND mask.
#[allow(dead_code)]
fn bmp_entry(size: u32) -> Vec<u8> {
    let pixels = rgba(size);
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    // BITMAPINFOHEADER; height is doubled because it covers pixels + mask.
    for v in [40u32, size, size * 2] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0u8; 24]);
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            out.extend_from_slice(&[pixels[i + 2], pixels[i + 1], pixels[i], pixels[i + 3]]);
        }
    }
    out.extend(std::iter::repeat_n(0u8, (mask_row * size) as usize));
    out
}
