use image::{Rgba, RgbaImage};
use spritegen::atlas::{Atlas, Rect};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pixel-sprite-gen-cli-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sprite() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sprite"))
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn palette_command_lists_builtins_and_exact_colours() {
    let output = sprite().arg("palette").output().unwrap();
    assert_success(&output);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "blackshield\ngb4\npico8\n"
    );

    let output = sprite().args(["palette", "gb4"]).output().unwrap();
    assert_success(&output);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "0f380f\n306230\n8bac0f\n9bbc0f\n"
    );
}

#[test]
fn quantize_max_size_downscales_but_does_not_upscale() {
    let dir = TestDir::new();
    let input = dir.path().join("input.png");
    let src = RgbaImage::from_fn(8, 4, |x, y| Rgba([(x * 30) as u8, (y * 60) as u8, 40, 255]));
    src.save(&input).unwrap();

    let smaller = dir.path().join("smaller.png");
    let output = sprite()
        .arg("quantize")
        .arg(&input)
        .args(["--palette", "gb4", "--dither", "none", "--max-size", "4"])
        .arg("-o")
        .arg(&smaller)
        .output()
        .unwrap();
    assert_success(&output);
    let image = image::open(&smaller).unwrap().to_rgba8();
    assert_eq!(image.dimensions(), (4, 2));
    spritegen::Palette::builtin("gb4")
        .unwrap()
        .check_image(&image)
        .unwrap();

    let unchanged = dir.path().join("unchanged.png");
    let output = sprite()
        .arg("quantize")
        .arg(&input)
        .args(["--palette", "gb4", "--dither", "none", "--max-size", "16"])
        .arg("-o")
        .arg(&unchanged)
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        image::open(&unchanged).unwrap().to_rgba8().dimensions(),
        (8, 4)
    );
}

#[test]
fn verify_limit_truncates_listing_and_zero_lists_everything() {
    let dir = TestDir::new();
    let input = dir.path().join("bad.png");
    let src = RgbaImage::from_fn(3, 1, |x, _| {
        Rgba([1 + x as u8 * 3, 2 + x as u8 * 3, 3 + x as u8 * 3, 255])
    });
    src.save(&input).unwrap();

    let output = sprite()
        .arg("verify")
        .arg(&input)
        .args(["--palette", "gb4", "--limit", "1"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("3 off-palette pixel(s), 3 distinct colour(s)"),
        "{stdout}"
    );
    assert!(stdout.contains("(0,0)"), "{stdout}");
    assert!(!stdout.contains("(1,0)"), "{stdout}");
    assert!(stdout.contains("... 2 more"), "{stdout}");

    let output = sprite()
        .arg("verify")
        .arg(&input)
        .args(["--palette", "gb4", "--limit", "0"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    for point in ["(0,0)", "(1,0)", "(2,0)"] {
        assert!(stdout.contains(point), "missing {point}: {stdout}");
    }
    assert!(!stdout.contains("... "), "{stdout}");
}

#[test]
fn slice_grid_accepts_uppercase_rectangular_cell_sizes() {
    let dir = TestDir::new();
    let input = dir.path().join("rectangles.png");
    let output_path = dir.path().join("rectangles.json");
    let pal = spritegen::Palette::builtin("gb4").unwrap();
    let src = RgbaImage::from_fn(4, 3, |x, _| pal.rgba(if x < 2 { 1 } else { 2 }));
    src.save(&input).unwrap();

    let output = sprite()
        .args(["slice", "grid"])
        .arg(&input)
        .args(["--cell", "2X3", "-o"])
        .arg(&output_path)
        .output()
        .unwrap();
    assert_success(&output);
    let atlas = Atlas::from_json(&std::fs::read_to_string(output_path).unwrap()).unwrap();
    assert_eq!(
        atlas.frames.iter().map(|f| f.frame).collect::<Vec<_>>(),
        vec![Rect::new(0, 0, 2, 3), Rect::new(2, 0, 2, 3)]
    );
}
