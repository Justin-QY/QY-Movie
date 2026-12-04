//! Generates `assets/qy-movie.ico` and `assets/icon.png` from `assets/icon-source.jpg`.
//! Run: cargo run --example make-icon

use image::imageops::FilterType;
use std::fs::File;

fn main() {
    let src = image::open("assets/icon-source.jpg").expect("assets/icon-source.jpg");
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in sizes {
        let rgba = src
            .resize_exact(size, size, FilterType::Lanczos3)
            .to_rgba8();
        let image = ico::IconImage::from_rgba_data(size, size, rgba.into_raw());
        let entry = if size >= 256 {
            ico::IconDirEntry::encode_as_png(&image).expect("encode png entry")
        } else {
            ico::IconDirEntry::encode(&image).expect("encode bmp entry")
        };
        dir.add_entry(entry);
    }
    let file = File::create("assets/qy-movie.ico").expect("create ico");
    dir.write(file).expect("write ico");

    let png = src.resize_exact(512, 512, FilterType::Lanczos3).to_rgba8();
    png.save("assets/icon.png").expect("write png");
    println!("generated assets/qy-movie.ico and assets/icon.png");
}
