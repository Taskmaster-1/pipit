//! Render the checked-in vector artwork to an iconset for macOS iconutil.
use resvg::{tiny_skia, usvg};
use std::path::Path;

fn main() {
    let dir = Path::new("target/Pinkywing.iconset");
    std::fs::create_dir_all(dir).unwrap();
    let tree =
        usvg::Tree::from_str(include_str!("../native/Pinkywing.svg"), &Default::default()).unwrap();
    for points in [16, 32, 128, 256, 512] {
        for (suffix, scale) in [("", 1), ("@2x", 2)] {
            let px = points * scale;
            let k = px as f32 / tree.size().width();
            let mut pixels = tiny_skia::Pixmap::new(px, px).unwrap();
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(k, k),
                &mut pixels.as_mut(),
            );
            let filename = format!("icon_{points}x{points}{suffix}.png");
            pixels.save_png(dir.join(filename)).unwrap();
        }
    }
}
