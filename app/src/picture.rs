//! A file shown as a picture on the Files tab (an image a Copilot session keeps in its `files/` folder)
//! instead of as a diff of its text.

use std::path::{Path, PathBuf};

/// The extensions shown as a picture: the raster formats the window can draw.
const EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico"];

/// Whether the file at `path` (a session's path, like `files/visual/home.png`) is shown as a picture.
pub fn is_picture(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
}

impl Picture {
    /// Reads the size from the file's header. `None` when it isn't an image that can be read.
    pub fn read(path: PathBuf) -> Option<Self> {
        let size = imagesize::size(&path).ok()?;
        let (width, height) = (u32::try_from(size.width).ok()?, u32::try_from(size.height).ok()?);
        (width > 0 && height > 0).then_some(Self { path, width, height })
    }

    /// Width over height, which keeps the preview's shape at any width.
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// "1920 × 1080".
    pub fn dimensions(&self) -> String {
        format!("{} × {}", self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_known_by_extension_in_any_case() {
        assert!(is_picture("files/visual/home.png"));
        assert!(is_picture("files/visual/Shot.JPG"));
        assert!(is_picture("files/a.webp"));
        assert!(!is_picture("files/notes.md"));
        assert!(!is_picture("files/png"));
        assert!(!is_picture("files/logo.svg"), "an SVG is text: it shows as a diff");
    }

    #[test]
    fn reads_the_size_from_the_header_and_refuses_what_isnt_an_image() {
        let dir = std::env::temp_dir().join(format!("logbook-picture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("dot.png");
        std::fs::write(&png, tiny_png(3, 2)).unwrap();
        let p = Picture::read(png.clone()).expect("a png");
        assert_eq!((p.width, p.height), (3, 2));
        assert_eq!(p.dimensions(), "3 × 2");
        assert!((p.aspect() - 1.5).abs() < 1e-6);
        let text = dir.join("not.png");
        std::fs::write(&text, "hello").unwrap();
        assert_eq!(Picture::read(text), None);
        assert_eq!(Picture::read(dir.join("missing.png")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A PNG's signature and IHDR chunk: enough for its size to be read.
    pub(crate) fn tiny_png(width: u32, height: u32) -> Vec<u8> {
        let mut b = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
        b.extend_from_slice(b"IHDR");
        b.extend_from_slice(&width.to_be_bytes());
        b.extend_from_slice(&height.to_be_bytes());
        b.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
        b
    }
}
