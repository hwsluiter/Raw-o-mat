// Raw-o-mat: finds the JPEG a camera embeds in its raw file when the regular
// EXIF/TIFF lookup misses it (Panasonic RW2, Olympus ORF, Pentax DNG keep it
// in places that lookup does not read). Thumbnails then come from that JPEG
// instead of a full raw development.

use image::DynamicImage;

const SOI: &[u8] = &[0xFF, 0xD8, 0xFF];
const MAX_CANDIDATES: usize = 32;
const MAX_SEGMENTS: usize = 64;

/// Smallest embedded JPEG still accepted when a raw file has no larger one.
/// Keeps the 160 x 120 EXIF thumbnails out.
pub const SMALL_PREVIEW_MIN: u32 = 480;

/// Size of a baseline or progressive 8-bit JPEG starting at `bytes[0]`.
/// Lossless JPEG (the raw data itself in DNG/CR2) is rejected on purpose.
fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut pos = 2;
    for _ in 0..MAX_SEGMENTS {
        if *bytes.get(pos)? != 0xFF {
            return None;
        }
        let marker = *bytes.get(pos + 1)?;
        if marker == 0xFF {
            pos += 1;
            continue;
        }
        let len = u16::from_be_bytes([*bytes.get(pos + 2)?, *bytes.get(pos + 3)?]) as usize;
        if len < 2 {
            return None;
        }
        match marker {
            0xC0..=0xC2 => {
                let frame = bytes.get(pos + 4..pos + 10)?;
                let height = u16::from_be_bytes([frame[1], frame[2]]) as u32;
                let width = u16::from_be_bytes([frame[3], frame[4]]) as u32;
                let components = frame[5];
                let plausible =
                    frame[0] == 8 && width > 0 && height > 0 && matches!(components, 1 | 3);
                return plausible.then_some((width, height));
            }
            0xE0..=0xEF | 0xDB | 0xC4 | 0xDD | 0xFE => pos += 2 + len,
            _ => return None,
        }
    }
    None
}

/// Orientation (EXIF tag 0x0112) from the first IFD of a TIFF-like block.
/// The magic number is not checked, so RW2 ("IIU") and ORF ("IIRO") work too.
fn tiff_orientation(tiff: &[u8]) -> Option<u32> {
    let le = match tiff.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let rd16 = |o: usize| -> Option<u32> {
        let b: [u8; 2] = tiff.get(o..o + 2)?.try_into().ok()?;
        Some(if le {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        } as u32)
    };
    let rd32 = |o: usize| -> Option<u32> {
        let b: [u8; 4] = tiff.get(o..o + 4)?.try_into().ok()?;
        Some(if le {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    };
    let ifd = rd32(4)? as usize;
    let count = rd16(ifd)? as usize;
    for i in 0..count.min(512) {
        let entry = ifd + 2 + i * 12;
        if rd16(entry)? == 0x0112 {
            return rd16(entry + 8).filter(|o| (1..=8).contains(o));
        }
    }
    None
}

/// Orientation stored in the JPEG's own EXIF block, if it has one.
fn jpeg_orientation(jpeg: &[u8]) -> Option<u32> {
    let mut pos = 2;
    for _ in 0..MAX_SEGMENTS {
        if *jpeg.get(pos)? != 0xFF {
            return None;
        }
        let marker = *jpeg.get(pos + 1)?;
        let len = u16::from_be_bytes([*jpeg.get(pos + 2)?, *jpeg.get(pos + 3)?]) as usize;
        if len < 2 || marker == 0xDA {
            return None;
        }
        let body = jpeg.get(pos + 4..pos + 2 + len)?;
        if marker == 0xE1 && body.starts_with(b"Exif\0\0") {
            return tiff_orientation(&body[6..]);
        }
        pos += 2 + len;
    }
    None
}

fn oriented(img: DynamicImage, orientation: u32) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

/// Offset and size of the first embedded JPEG whose longer side reaches
/// `min_size`. Stops at the first hit so the rest of the file is not read.
fn locate(file: &[u8], min_size: u32) -> Option<(usize, (u32, u32))> {
    memchr::memmem::find_iter(file, SOI)
        .filter_map(|offset| jpeg_size(&file[offset..]).map(|size| (offset, size)))
        .take(MAX_CANDIDATES)
        .find(|(_, (w, h))| (*w).max(*h) >= min_size)
}

pub fn find_embedded_jpeg(file: &[u8], min_size: u32) -> Option<DynamicImage> {
    load(file, min_size, false)
}

/// Fallback for raw files without a large JPEG: takes the first one of at
/// least `SMALL_PREVIEW_MIN` and cuts off the black bars such previews carry.
pub fn find_small_embedded_jpeg(file: &[u8], wanted: u32) -> Option<DynamicImage> {
    load(file, SMALL_PREVIEW_MIN.min(wanted), true)
}

fn load(file: &[u8], min_size: u32, trim: bool) -> Option<DynamicImage> {
    let (offset, _) = locate(file, min_size)?;
    let jpeg = &file[offset..];
    let mut img = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).ok()?;
    if img.width().max(img.height()) < min_size {
        return None;
    }
    if trim {
        img = without_black_bars(img);
    }
    let orientation = jpeg_orientation(jpeg)
        .or_else(|| tiff_orientation(file))
        .unwrap_or(1);
    Some(oriented(img, orientation))
}

/// Removes equal black bars above and below (a 3:2 picture stored in a 4:3
/// preview). Leaves the image alone unless both bars exist and match.
fn without_black_bars(img: DynamicImage) -> DynamicImage {
    const DARK: u8 = 16;
    const MIN_BAR: u32 = 8;
    let luma = img.to_luma8();
    let (width, height) = luma.dimensions();
    let limit = height / 4;
    let dark_row = |y: u32| (0..width).all(|x| luma.get_pixel(x, y).0[0] <= DARK);
    let top = (0..limit).take_while(|&y| dark_row(y)).count() as u32;
    let bottom = (0..limit).take_while(|&i| dark_row(height - 1 - i)).count() as u32;
    if top < MIN_BAR
        || bottom < MIN_BAR
        || top >= limit
        || bottom >= limit
        || top.abs_diff(bottom) > 4
    {
        return img;
    }
    img.crop_imm(0, top, width, height - top - bottom)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(width: u32, height: u32) -> Vec<u8> {
        let img = DynamicImage::new_rgb8(width, height);
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        out.into_inner()
    }

    fn tiff_header(orientation: u16) -> Vec<u8> {
        let mut t = b"IIU\0".to_vec();
        t.extend_from_slice(&8u32.to_le_bytes());
        t.extend_from_slice(&1u16.to_le_bytes());
        t.extend_from_slice(&0x0112u16.to_le_bytes());
        t.extend_from_slice(&3u16.to_le_bytes());
        t.extend_from_slice(&1u32.to_le_bytes());
        t.extend_from_slice(&(orientation as u32).to_le_bytes());
        t.extend_from_slice(&0u32.to_le_bytes());
        t
    }

    #[test]
    fn skips_small_thumbnail_and_takes_large_preview() {
        let mut file = tiff_header(1);
        file.extend_from_slice(&jpeg(160, 120));
        file.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0x00, 0x12, 0x34]);
        file.extend_from_slice(&jpeg(1920, 1280));
        file.extend_from_slice(&[7u8; 4096]);
        let found = find_embedded_jpeg(&file, 1216).unwrap();
        assert_eq!((found.width(), found.height()), (1920, 1280));
    }

    #[test]
    fn turns_preview_by_container_orientation() {
        let mut file = tiff_header(8);
        file.extend_from_slice(&jpeg(1600, 1200));
        let found = find_embedded_jpeg(&file, 1216).unwrap();
        assert_eq!((found.width(), found.height()), (1200, 1600));
    }

    #[test]
    fn none_when_only_small_previews_exist() {
        let mut file = tiff_header(1);
        file.extend_from_slice(&jpeg(640, 480));
        assert!(find_embedded_jpeg(&file, 1216).is_none());
    }

    #[test]
    fn small_preview_is_used_and_loses_its_black_bars() {
        let mut picture = image::RgbImage::from_pixel(640, 480, image::Rgb([200, 180, 160]));
        for y in (0..27).chain(453..480) {
            for x in 0..640 {
                picture.put_pixel(x, y, image::Rgb([0, 0, 0]));
            }
        }
        let mut out = std::io::Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(picture)
            .write_to(&mut out, image::ImageFormat::Jpeg)
            .unwrap();
        let mut file = tiff_header(1);
        file.extend_from_slice(&jpeg(160, 120));
        file.extend_from_slice(&out.into_inner());
        assert!(find_embedded_jpeg(&file, 1216).is_none());
        let found = find_small_embedded_jpeg(&file, 1216).unwrap();
        assert_eq!(found.width(), 640);
        assert!((424..=428).contains(&found.height()), "{}", found.height());
    }

    #[test]
    fn dark_picture_without_bars_is_not_cut() {
        let img = DynamicImage::new_rgb8(640, 480);
        assert_eq!(without_black_bars(img).height(), 480);
    }

    #[test]
    fn ignores_lossless_jpeg_raw_data() {
        let mut data = vec![
            0xFF, 0xD8, 0xFF, 0xC3, 0x00, 0x0E, 14, 0x10, 0x00, 0x10, 0x00, 2,
        ];
        data.extend_from_slice(&[0u8; 64]);
        assert!(jpeg_size(&data).is_none());
    }
}
