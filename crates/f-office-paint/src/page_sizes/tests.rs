use f_office_units::binary32::Binary32;

use super::{GivenSize, PageSizes};
use crate::paper_forms::{ClassRule, FormSide, PaperForm, entry_steps, page_entry};
use crate::{Fraction, Offset, OffsetProduct, Orientation};

/// Word for Windows's writer: 16 parts of a step, 3,000 steps and 600 dots to the inch.
const WRITER: (i64, i64, i64) = (16, 3_000, 600);

const LETTER: PaperForm = PaperForm::inches("LETTER", 8_500, 11_000);
const A3: PaperForm = PaperForm::millimetres("A3", 297, 420);
const A4: PaperForm = PaperForm::millimetres("A4", 210, 297);

const RULE: ClassRule = ClassRule {
    forms: &[
        LETTER,
        A3,
        A4,
        PaperForm::millimetres("A4_ROTATED", 297, 210).rotated(),
    ],
    reach: 100,
    holding: &[A4, A3],
    last: LETTER,
};

/// Steps of hundred-thousandths.
const fn steps(count: i64) -> Fraction {
    (count, 100_000)
}

/// A page with a size of A4 across given for landscape sections, Letter for every section, and
/// Letter across given across only, for every section.
fn sizes() -> PageSizes {
    PageSizes::new(
        WRITER,
        OffsetProduct::Exact,
        vec![
            GivenSize {
                dots: (7_016, 4_961),
                orientation: Some(Orientation::Landscape),
                steps: (Some(steps(472_891)), Some(steps(472_838))),
            },
            GivenSize {
                dots: (5_100, 6_600),
                orientation: None,
                steps: (Some(steps(472_515)), Some(steps(473_073))),
            },
            GivenSize {
                dots: (6_600, 5_100),
                orientation: None,
                steps: (Some(steps(473_073)), None),
            },
        ],
        &RULE,
    )
}

/// A side of `dots` written dots in half-EMUs.
const fn side(dots: i64) -> i64 {
    dots * 3_048
}

/// The page form of the offset with `steps`.
const fn page(steps: Fraction) -> Offset {
    Offset::Page {
        steps,
        parts: 16,
        per_inch: 3_000,
        product: OffsetProduct::Exact,
    }
}

/// The page form of the offset with the steps of the page entry of a side of `dots` written
/// dots for the form side `form_side`.
fn entry_page(dots: i64, form_side: FormSide) -> Offset {
    let entry = page_entry(dots, form_side, WRITER).unwrap_or(Binary32::ZERO);
    entry_steps(entry, dots, WRITER).map_or(Offset::None, page)
}

#[test]
fn a_given_size_takes_its_steps_in_its_orientation() {
    let sizes = sizes();
    let landscape = Orientation::Landscape;
    let portrait = Orientation::Portrait;
    assert_eq!(
        sizes.offsets(side(7_016), side(4_961), landscape),
        (page(steps(472_891)), page(steps(472_838)))
    );
    // A side half a dot short still rounds to the given size, a half up.
    assert_eq!(
        sizes.offsets(side(7_016) - 1_524, side(4_961), landscape).0,
        page(steps(472_891))
    );
    // Letter's steps hold in every orientation.
    for orientation in [portrait, landscape] {
        assert_eq!(
            sizes.offsets(side(5_100), side(6_600), orientation),
            (page(steps(472_515)), page(steps(473_073)))
        );
    }
}

#[test]
fn a_size_given_on_one_axis_takes_its_paper_form_on_the_other() {
    // Letter across keeps its steps across, and down takes the entry of its paper form: A3 in a
    // portrait section, which takes no rotated form, and in a landscape section Letter turned,
    // the form of its upright page, whose width side lies down.
    let a3_down = A3.down.form_side(600);
    let letter_across = LETTER.across.form_side(600);
    for (orientation, down) in [
        (Orientation::Portrait, a3_down),
        (Orientation::Landscape, letter_across),
    ] {
        assert_eq!(
            sizes().offsets(side(6_600), side(5_100), orientation),
            (page(steps(473_073)), entry_page(5_100, down))
        );
    }
}

#[test]
fn a_given_size_in_the_other_orientation_takes_its_paper_form() {
    // A page across in a portrait section takes no rotated form: A3 holds it.
    let a3 = (A3.across.form_side(600), A3.down.form_side(600));
    assert_eq!(
        sizes().offsets(side(7_016), side(4_961), Orientation::Portrait),
        (entry_page(7_016, a3.0), entry_page(4_961, a3.1))
    );
}

#[test]
fn every_other_page_takes_the_entries_of_its_paper_form() {
    let a4 = (A4.across.form_side(600), A4.down.form_side(600));
    let offsets = sizes().offsets(side(4_962), side(7_014), Orientation::Portrait);
    assert_eq!(offsets, (entry_page(4_962, a4.0), entry_page(7_014, a4.1)));
    // The page's entries, as binary32 steps of 2^-17.
    let entry = |dots, form_side| page_entry(dots, form_side, WRITER);
    assert_eq!(
        entry(4_962, a4.0),
        Some(Binary32::nearest(10_487_874, 1 << 17))
    );
    assert_eq!(
        entry(7_014, a4.1),
        Some(Binary32::nearest(10_487_361, 1 << 17))
    );
    assert_ne!(offsets.0, page(steps(473_073)));
}

#[test]
fn a_side_of_one_dot_or_a_writer_with_no_dots_moves_no_place() {
    let sizes = sizes();
    let (across, down) = sizes.offsets(side(1), side(7_014), Orientation::Portrait);
    assert_eq!(across, Offset::None);
    assert_ne!(down, Offset::None);
    let none = PageSizes::new((16, 3_000, 0), OffsetProduct::Exact, Vec::new(), &RULE);
    assert_eq!(
        none.offsets(side(4_961), side(7_016), Orientation::Portrait),
        (Offset::None, Offset::None)
    );
}

#[test]
fn gives_each_page_offset_the_product_of_the_sizes() {
    let binary32 = OffsetProduct::Binary32 { dots_per_inch: 600 };
    let sizes = PageSizes::new(WRITER, binary32, Vec::new(), &RULE);
    let (across, down) = sizes.offsets(side(4_961), side(7_016), Orientation::Portrait);
    for offset in [across, down] {
        assert!(matches!(offset, Offset::Page { product, .. } if product == binary32));
    }
}
