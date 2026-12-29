use image::{Rgba, RgbaImage};
use spritegen::{
    dither::{quantize, Dither},
    generate::{generate, Kind},
    Palette,
};

#[test]
fn palette_normalization_deduplicates_and_rejects_one_colour() {
    let pal = Palette::parse_hex(
        "deduplicated",
        "// comment\n010203\n#010203\nFF040506\n040506\n",
    )
    .unwrap();
    assert_eq!(pal.colors, vec![[1, 2, 3], [4, 5, 6]]);

    let err = Palette::new("one", vec![[1, 2, 3], [1, 2, 3]]).unwrap_err();
    assert!(err.contains("at least 2 distinct"), "{err}");
    assert!(Palette::new("empty", Vec::new()).is_err());
}

#[test]
fn gpl_rejects_missing_and_out_of_range_channels() {
    for line in ["1 2", "1 2 nope", "256 0 0", "1 -1 2"] {
        let err = Palette::parse_gpl("bad", &format!("GIMP Palette\n{line}\n")).unwrap_err();
        assert!(err.contains("bad gpl line"), "{line}: {err}");
    }
}

#[test]
fn transparent_pixels_are_valid_regardless_of_rgb() {
    let pal = Palette::builtin("gb4").unwrap();
    let img = RgbaImage::from_pixel(2, 1, Rgba([1, 2, 3, 0]));
    assert!(pal.off_palette(&img).is_empty());
    assert!(pal.check_image(&img).is_ok());
}

#[test]
fn quantize_applies_the_alpha_cutoff_for_every_dither_mode() {
    let pal = Palette::new("mono", vec![[0, 0, 0], [255, 255, 255]]).unwrap();
    let alpha = [0, 127, 128, 255];
    let src = RgbaImage::from_fn(4, 1, |x, _| Rgba([17, 34, 51, alpha[x as usize]]));

    for mode in [Dither::None, Dither::Bayer, Dither::Floyd] {
        let out = quantize(&src, &pal, mode);
        for x in 0..2 {
            assert_eq!(out.get_pixel(x, 0).0, [0, 0, 0, 0], "{mode:?} x={x}");
        }
        for x in 2..4 {
            assert_eq!(out.get_pixel(x, 0).0, [0, 0, 0, 255], "{mode:?} x={x}");
        }
    }
}

#[test]
fn generation_supports_a_two_colour_palette() {
    let pal = Palette::new("two", vec![[0, 0, 0], [255, 255, 255]]).unwrap();
    for kind in [Kind::Creature, Kind::Item, Kind::Tile] {
        let img = generate(kind, 8, 7, &pal).unwrap();
        pal.check_image(&img).unwrap();
        assert!(img.pixels().any(|p| p[3] == 255), "{kind:?} is empty");
        if kind == Kind::Tile {
            assert!(img.pixels().all(|p| p[3] == 255));
        } else {
            for y in 0..8 {
                for x in 0..8 {
                    assert_eq!(
                        img.get_pixel(x, y)[3],
                        img.get_pixel(7 - x, y)[3],
                        "{kind:?} alpha is not mirrored"
                    );
                }
            }
        }
    }
}
