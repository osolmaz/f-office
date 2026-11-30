//! The pixels of a vertically reflected shape or text run: rasterizes its outlines with 8-sample
//! antialiasing, clips coverage above `clip_y`, applies the linear vertical opacity fade from
//! `fade_start_y` to `fade_end_y`, blurs with a separable Gaussian, and paints in one color.

use crate::shadow::{MOST_BLUR_PIXELS, alpha, blur, pixels, rasterize_outlines};
use crate::{DrawError, Reflection, WHOLE};

/// The RGBA pixels of `reflection` in a picture of `size`.
#[expect(
    clippy::cast_precision_loss,
    reason = "row indices of an effect picture are far below 2^52"
)]
pub(crate) fn draw(
    (width, height): (u32, u32),
    reflection: &Reflection,
) -> Result<Vec<u8>, DrawError> {
    let columns = usize::try_from(width).map_err(|_| DrawError::Limit)?;
    let rows = usize::try_from(height).map_err(|_| DrawError::Limit)?;
    let sigma = pixels(reflection.blur.0);
    if !(0.0..=MOST_BLUR_PIXELS).contains(&sigma) {
        return Err(DrawError::Unfit);
    }
    let mut raw = rasterize_outlines((columns, rows), &reflection.outlines)?;
    let clip_y = pixels(reflection.clip_y.0);
    let fade_start = pixels(reflection.fade_start_y.0);
    let fade_end = pixels(reflection.fade_end_y.0);
    let start_op = f64::from(reflection.start_opacity.0.min(WHOLE)) / f64::from(WHOLE);
    let end_op = f64::from(reflection.end_opacity.0.min(WHOLE)) / f64::from(WHOLE);
    let fade_span = fade_end - fade_start;
    for (row, slice) in raw.chunks_mut(columns.max(1)).enumerate() {
        let y_bot = (row + 1) as f64;
        let clip_frac = (y_bot - clip_y).clamp(0.0, 1.0);
        let y = row as f64 + 0.5;
        let t = if fade_span <= 0.0 {
            if y <= fade_start { 0.0 } else { 1.0 }
        } else {
            ((y - fade_start) / fade_span).clamp(0.0, 1.0)
        };
        let weight = clip_frac * (start_op + (end_op - start_op) * t);
        for cover in slice {
            *cover *= weight;
        }
    }
    let covers = blur(raw, (columns, rows), sigma);
    let [red, green, blue] = reflection.color;
    let whole = u64::from(WHOLE);
    Ok(covers
        .into_iter()
        .flat_map(|cover| [red, green, blue, alpha(cover, whole)])
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FillRule, Outline, Picture, PixelLength, Place, SUBPIXELS, Scene, Segment, Share};

    fn px(v: i64) -> PixelLength {
        PixelLength(v * SUBPIXELS)
    }

    #[test]
    fn clips_above_clip_y_and_fades_linearly_downward() {
        let rect = Outline {
            rule: FillRule::NonZero,
            stroke: PixelLength::ZERO,
            segments: vec![
                Segment::MoveTo(Place { x: px(0), y: px(0) }),
                Segment::LineTo(Place { x: px(4), y: px(0) }),
                Segment::LineTo(Place {
                    x: px(4),
                    y: px(10),
                }),
                Segment::LineTo(Place {
                    x: px(0),
                    y: px(10),
                }),
                Segment::Close,
            ],
        };
        let pic = Picture {
            width: 4,
            height: 10,
            scene: Scene::Reflection(Reflection {
                outlines: vec![rect],
                blur: PixelLength::ZERO,
                clip_y: px(2),
                fade_start_y: px(2),
                fade_end_y: px(10),
                start_opacity: Share(WHOLE),
                end_opacity: Share(0),
                color: [200, 10, 20],
            }),
        };
        let encoded = pic.encode();
        let rgba = crate::draw(&encoded, 1 << 20).unwrap();
        let alpha_at = |row: usize| rgba.pixels[(row * 4 + 1) * 4 + 3];
        assert_eq!(alpha_at(0), 0);
        assert_eq!(alpha_at(1), 0);
        assert!(alpha_at(2) > 220);
        assert!(alpha_at(5) > alpha_at(7));
        assert!(alpha_at(9) < 30);
    }
}
