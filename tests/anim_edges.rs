use image::{Rgba, RgbaImage};
use spritegen::anim::{self, AnimFrame, AnimOptions, Format};
use std::io::Cursor;

fn frame(image: RgbaImage) -> AnimFrame {
    AnimFrame {
        image,
        duration_ms: 100,
    }
}

fn decode_single_gif(bytes: &[u8], width: u32, height: u32) -> RgbaImage {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = options.read_info(Cursor::new(bytes)).unwrap();
    let image = {
        let frame = decoder.read_next_frame().unwrap().unwrap();
        RgbaImage::from_raw(width, height, frame.buffer.to_vec()).unwrap()
    };
    assert!(decoder.read_next_frame().unwrap().is_none());
    image
}

#[test]
fn gif_uses_the_documented_alpha_cutoff() {
    let src = RgbaImage::from_fn(3, 1, |x, _| match x {
        0 => Rgba([10, 20, 30, 127]),
        1 => Rgba([40, 50, 60, 128]),
        _ => Rgba([70, 80, 90, 255]),
    });
    let bytes = anim::encode_gif(&[frame(src)], &AnimOptions::default()).unwrap();
    let decoded = decode_single_gif(&bytes, 3, 1);
    assert_eq!(decoded.get_pixel(0, 0).0, [0, 0, 0, 0]);
    assert_eq!(decoded.get_pixel(1, 0).0, [40, 50, 60, 255]);
    assert_eq!(decoded.get_pixel(2, 0).0, [70, 80, 90, 255]);
}

#[test]
fn gif_supports_frames_with_no_opaque_colours() {
    let src = RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 0]));
    let bytes = anim::encode_gif(&[frame(src)], &AnimOptions::default()).unwrap();
    let decoded = decode_single_gif(&bytes, 2, 2);
    assert!(decoded.pixels().all(|p| p[3] == 0));
}

#[test]
fn webp_round_trip_preserves_partial_alpha() {
    let alpha = [1, 127, 128, 254];
    let src = RgbaImage::from_fn(4, 1, |x, _| Rgba([10 + x as u8, 20, 30, alpha[x as usize]]));
    let bytes = anim::encode_webp(&[frame(src.clone())], &AnimOptions::default()).unwrap();
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).unwrap();
    let mut buffer = vec![0; decoder.output_buffer_size().unwrap()];
    assert_eq!(decoder.read_frame(&mut buffer).unwrap(), 100);
    assert_eq!(RgbaImage::from_raw(4, 1, buffer).unwrap(), src);
}

#[test]
fn webp_enforces_the_24_bit_duration_limit() {
    let image = RgbaImage::from_pixel(1, 1, Rgba([1, 2, 3, 255]));
    let mut frame = frame(image);
    frame.duration_ms = (1 << 24) - 1;
    let bytes = anim::encode_webp(&[frame.clone()], &AnimOptions::default()).unwrap();
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).unwrap();
    let mut buffer = vec![0; decoder.output_buffer_size().unwrap()];
    assert_eq!(decoder.read_frame(&mut buffer).unwrap(), (1 << 24) - 1);

    frame.duration_ms += 1;
    let err = anim::encode_webp(&[frame], &AnimOptions::default()).unwrap_err();
    assert!(err.contains("duration"), "{err}");
}

#[test]
fn encoders_reject_zero_area_frames() {
    for (width, height) in [(0, 1), (1, 0), (0, 0)] {
        let frames = [frame(RgbaImage::new(width, height))];
        for format in [Format::Gif, Format::Webp] {
            let err = anim::encode(&frames, &AnimOptions::default(), format).unwrap_err();
            assert!(err.contains("must not be empty"), "{format:?}: {err}");
        }
    }
}
