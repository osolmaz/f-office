use super::{rgb, ycc};

#[test]
fn converts_gray_to_the_centered_chroma() {
    assert_eq!(ycc([255, 255, 255]), [255, 128, 128]);
    assert_eq!(ycc([0, 0, 0]), [0, 128, 128]);
    assert_eq!(rgb([255, 128, 128]), [255, 255, 255]);
    assert_eq!(rgb([90, 128, 128]), [90, 90, 90]);
}

#[test]
fn rounds_the_chroma_of_a_full_color_half_down() {
    // Pure red gives Cr of 255.9999 before the shift, which rounds down to 255 and not past it.
    assert_eq!(ycc([255, 0, 0]), [76, 85, 255]);
    assert_eq!(ycc([0, 0, 255]), [29, 255, 107]);
}

#[test]
fn converts_back_within_rounding() {
    for p in [[12, 200, 99], [255, 0, 0], [3, 4, 250], [128, 129, 127]] {
        let back = rgb(ycc(p));
        for (b, v) in back.iter().zip(p) {
            assert!(b.abs_diff(v) <= 2, "{p:?} gave {back:?}");
        }
    }
}
