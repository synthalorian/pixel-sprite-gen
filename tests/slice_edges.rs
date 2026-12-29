use image::{Rgba, RgbaImage};
use spritegen::{
    atlas::Rect,
    slice::{self, Grid, SliceOptions},
};

#[test]
fn alpha_threshold_excludes_pixels_equal_to_the_threshold() {
    let img = RgbaImage::from_fn(2, 1, |x, _| Rgba([9, 9, 9, if x == 0 { 64 } else { 65 }]));
    let area = Rect::new(0, 0, 2, 1);
    assert_eq!(slice::alpha_bounds(&img, area, 63), Some(area));
    assert_eq!(
        slice::alpha_bounds(&img, area, 64),
        Some(Rect::new(1, 0, 1, 1))
    );
    assert_eq!(
        slice::connected_regions(&img, 64, 0, 1),
        vec![Rect::new(1, 0, 1, 1)]
    );
    assert_eq!(slice::alpha_bounds(&img, area, 255), None);
}

#[test]
fn connected_regions_include_diagonally_touching_pixels() {
    let mut img = RgbaImage::new(3, 3);
    img.put_pixel(0, 0, Rgba([1, 2, 3, 255]));
    img.put_pixel(1, 1, Rgba([1, 2, 3, 255]));
    img.put_pixel(2, 2, Rgba([1, 2, 3, 255]));
    assert_eq!(
        slice::connected_regions(&img, 0, 0, 1),
        vec![Rect::new(0, 0, 3, 3)]
    );
}

#[test]
fn merged_regions_are_filtered_by_their_combined_pixel_count() {
    let mut img = RgbaImage::new(7, 1);
    for x in [0, 3, 6] {
        img.put_pixel(x, 0, Rgba([1, 2, 3, 255]));
    }
    assert!(slice::connected_regions(&img, 0, 0, 2).is_empty());
    assert_eq!(
        slice::connected_regions(&img, 0, 2, 2),
        vec![Rect::new(0, 0, 7, 1)]
    );
}

#[test]
fn empty_grid_cells_can_be_kept_with_default_durations() {
    let img = RgbaImage::new(5, 3);
    let grid = Grid {
        cell_w: 2,
        cell_h: 3,
        margin: 0,
        spacing: 1,
    };
    let options = SliceOptions {
        prefix: "empty".into(),
        durations: Vec::new(),
        ..Default::default()
    };
    assert!(slice::slice_grid(&img, "empty.png", &grid, false, false, &options).is_err());

    let atlas = slice::slice_grid(&img, "empty.png", &grid, false, true, &options).unwrap();
    assert_eq!(atlas.frames.len(), 2);
    assert_eq!(atlas.frames[0].name, "empty_0");
    assert_eq!(atlas.frames[0].frame, Rect::new(0, 0, 2, 3));
    assert_eq!(atlas.frames[1].frame, Rect::new(3, 0, 2, 3));
    assert!(atlas.frames.iter().all(|f| f.duration == 100 && !f.trimmed));
    assert_eq!(atlas.extract(&img, 1).unwrap(), RgbaImage::new(2, 3));
}
