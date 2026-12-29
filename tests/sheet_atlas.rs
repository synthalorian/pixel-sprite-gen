use image::{Rgba, RgbaImage};
use serde_json::Value;
use spritegen::{
    atlas::{Atlas, AtlasFrame, Pivot, Rect, Size},
    sheet::{self, Frame},
};

fn solid(name: &str, width: u32, height: u32, rgba: [u8; 4]) -> Frame {
    Frame {
        name: name.into(),
        image: RgbaImage::from_pixel(width, height, Rgba(rgba)),
    }
}

#[test]
fn pack_places_pixels_and_clamps_column_count() {
    let frames = vec![
        solid("a", 2, 1, [10, 0, 0, 255]),
        solid("b", 2, 1, [20, 0, 0, 255]),
        solid("c", 2, 1, [30, 0, 0, 255]),
    ];
    let (img, json) = sheet::pack(&frames, 2, 1, "sprites.png").unwrap();
    assert_eq!(img.dimensions(), (5, 3));
    assert_eq!(img.get_pixel(0, 0).0, [10, 0, 0, 255]);
    assert_eq!(img.get_pixel(3, 0).0, [20, 0, 0, 255]);
    assert_eq!(img.get_pixel(0, 2).0, [30, 0, 0, 255]);
    assert_eq!(img.get_pixel(2, 0).0, [0, 0, 0, 0]);
    assert_eq!(img.get_pixel(0, 1).0, [0, 0, 0, 0]);

    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["frames"]["b"]["frame"]["x"], 3);
    assert_eq!(value["frames"]["c"]["frame"]["y"], 2);
    assert_eq!(value["meta"]["count"], 3);

    let (vertical, vertical_json) = sheet::pack(&frames, 0, 0, "vertical.png").unwrap();
    assert_eq!(vertical.dimensions(), (2, 3));
    assert_eq!(vertical.get_pixel(0, 2).0, [30, 0, 0, 255]);
    assert!(vertical_json.contains("\"count\": 3"));

    let (horizontal, _) = sheet::pack(&frames, 99, 1, "horizontal.png").unwrap();
    assert_eq!(horizontal.dimensions(), (8, 1));
    assert_eq!(horizontal.get_pixel(6, 0).0, [30, 0, 0, 255]);
}

#[test]
fn pack_rejects_mismatched_frame_dimensions() {
    let frames = [
        solid("wide", 2, 1, [1, 2, 3, 255]),
        solid("narrow", 1, 1, [1, 2, 3, 255]),
    ];
    let err = sheet::pack(&frames, 2, 0, "x.png").unwrap_err();
    assert!(err.contains("same size"), "{err}");
}

#[test]
fn pack_escapes_frame_and_image_names_as_json() {
    let name = "quote\" backslash\\ newline\n";
    let image_name = "sheet\"\\\t.png";
    let frames = [solid(name, 1, 1, [1, 2, 3, 255])];
    let (_, json) = sheet::pack(&frames, 1, 0, image_name).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert!(value["frames"].get(name).is_some());
    assert_eq!(value["meta"]["image"].as_str(), Some(image_name));
}

fn atlas_frame(name: &str, duration: u32) -> AtlasFrame {
    AtlasFrame {
        name: name.into(),
        frame: Rect::new(0, 0, 1, 1),
        trimmed: false,
        sprite_source_size: Rect::new(0, 0, 1, 1),
        source_size: Size { w: 1, h: 1 },
        pivot: Pivot::default(),
        duration,
    }
}

fn durations(atlas: &Atlas) -> Vec<u32> {
    atlas.frames.iter().map(|f| f.duration).collect()
}

#[test]
fn duration_updates_broadcast_and_leave_atlas_unchanged_on_error() {
    let mut atlas = Atlas::new(
        "x.png",
        (2, 1),
        vec![atlas_frame("a", 10), atlas_frame("b", 20)],
    );
    atlas.set_durations(&[]).unwrap();
    assert_eq!(durations(&atlas), vec![10, 20]);

    atlas.set_durations(&[75]).unwrap();
    assert_eq!(durations(&atlas), vec![75, 75]);
    assert!(atlas.set_durations(&[1, 2, 3]).is_err());
    assert_eq!(durations(&atlas), vec![75, 75]);

    atlas.set_durations(&[5, 6]).unwrap();
    assert_eq!(durations(&atlas), vec![5, 6]);
}

#[test]
fn pivot_parser_accepts_endpoints_and_rejects_non_finite_values() {
    assert_eq!(
        " 0 , 1 ".parse::<Pivot>().unwrap(),
        Pivot { x: 0.0, y: 1.0 }
    );
    for text in ["NaN,0", "0,NaN", "inf,0", "-inf,0", "0,1,2"] {
        assert!(text.parse::<Pivot>().is_err(), "accepted {text}");
    }
}
