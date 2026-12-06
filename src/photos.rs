use image::{DynamicImage, ImageDecoder, ImageReader, RgbaImage};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const MAX_PHOTOS: usize = 200;

pub fn supported(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        ["jpg", "jpeg", "png"]
            .iter()
            .any(|ext| s.eq_ignore_ascii_case(ext))
    })
}

// Only immediate folder contents; never traverse a drive or linked directory tree.
pub fn collect(inputs: Vec<PathBuf>, existing: &[PathBuf]) -> (Vec<PathBuf>, usize) {
    let mut known: HashSet<PathBuf> = existing.iter().cloned().collect();
    let mut found = Vec::new();
    let mut skipped = 0;
    for input in inputs {
        let candidates: Box<dyn Iterator<Item = PathBuf>> = if input.is_dir() {
            match std::fs::read_dir(&input) {
                Ok(entries) => Box::new(entries.filter_map(Result::ok).map(|entry| entry.path())),
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            }
        } else {
            Box::new(std::iter::once(input))
        };
        for path in candidates {
            if !path.is_file() || !supported(&path) {
                skipped += 1;
                continue;
            }
            let Ok(path) = path.canonicalize() else {
                skipped += 1;
                continue;
            };
            if known.contains(&path) {
                continue;
            }
            if known.len() >= MAX_PHOTOS {
                skipped += 1;
                continue;
            }
            known.insert(path.clone());
            found.push(path);
        }
    }
    found.sort();
    (found, skipped)
}

pub fn decode(path: &Path, edge: u32) -> Result<(RgbaImage, (u32, u32)), String> {
    let mut reader = ImageReader::open(path).map_err(|_| "文件无法读取")?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(256 * 1024 * 1024);
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| "图片格式无法读取")?;
    let orientation = decoder.orientation().map_err(|_| "图片方向信息无法读取")?;
    let mut decoded = DynamicImage::from_decoder(decoder).map_err(|_| "图片损坏或超过解码限制")?;
    decoded.apply_orientation(orientation);
    let dimensions = (decoded.width(), decoded.height());
    let bitmap = decoded.thumbnail(edge, edge).into_rgba8();
    Ok((bitmap, dimensions))
}

#[cfg(test)]
mod tests {
    use super::{collect, decode, supported};
    use std::path::Path;
    #[test]
    fn supported_formats_are_explicit() {
        assert!(supported(Path::new("IMG_001.JPG")));
        assert!(!supported(Path::new("IMG_001.CR3")));
    }
    #[test]
    fn import_deduplicates_and_preview_does_not_change_original() {
        let dir = std::env::temp_dir().join(format!("photo-workbench-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sample.png");
        image::RgbaImage::from_pixel(80, 40, image::Rgba([20, 40, 90, 255]))
            .save(&path)
            .unwrap();
        let before = std::fs::read(&path).unwrap();
        let (paths, _) = collect(vec![path.clone(), path.clone()], &[]);
        assert_eq!(paths.len(), 1);
        assert!(collect(vec![path.clone()], &paths).0.is_empty());
        let (preview, dimensions) = decode(&path, 20).unwrap();
        assert_eq!(dimensions, (80, 40));
        assert_eq!(preview.dimensions(), (20, 10));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
