//! The layout's target decisions on the variants of their quirks.

use super::{
    ChartUnits, SliceStroke, TableRules, area_share, chart_unit_label, chart_units, end_space_fit,
    inline_picture_cut, kept_end_spaces, play_emf, property_date, share_size,
    shrinks_marks_of_every_line, single_underline, slice_stroke, top_band_rows, vml_metafile_shift,
};
use crate::chart::{
    BarStacking, ChartGroup, Columns, Decimal, DisplayUnits, LineJoin, Series, SeriesFill,
    SeriesLabels, SliceOutline,
};
use crate::dates::DateTime;
use crate::grid::Device;
use crate::lines::EndSpaceFit;
use crate::mode::{CompatibilityMode, ModeRules};
use crate::profile::Profile;
use crate::quirks::{
    AreaShare, CellTopBand, ChartDisplayUnits, ChartSliceOutline, ChartUnitLabel,
    EastAsianUnderline, EmfFrameSpan, InlinePictureClip, MarkShrinkBefore15, PercentCellRounding,
    PropertyDateZone, RightToLeftEndSpace, ShareSize, VmlPictureRoom,
};
use f_office_drawingml::shape::{CompoundLine, Geometry, ShapeLook};
use f_office_drawingml::theme::ShapeTheme;
use f_office_paint::Rgb;
use f_office_units::Length;

/// A red outline of one point's width with the join `join`, dashed or not.
fn red_outline(join: LineJoin, dashed: bool) -> SliceOutline {
    let red = Rgb { r: 255, g: 0, b: 0 };
    SliceOutline {
        look: ShapeLook::plain(
            Geometry::Line,
            None,
            Some((red, Length::from_units(Length::UNITS_PER_POINT))),
        ),
        join,
        dashed,
        solid_fill: true,
    }
}

#[test]
fn strokes_a_solid_slice_outline_with_a_round_join_or_none_where_the_target_does() {
    let round = Profile::base()
        .with_variant(ChartSliceOutline::RoundJoins)
        .quirks();
    let theme = ShapeTheme::default();
    let stroked = SliceStroke::Round {
        color: Rgb { r: 255, g: 0, b: 0 },
        width: Length::from_units(Length::UNITS_PER_POINT),
    };
    for join in [LineJoin::Unwritten, LineJoin::Round] {
        let found = slice_stroke(&round, Some(&red_outline(join, false)), &theme);
        assert_eq!(found, stroked);
    }
    assert_eq!(slice_stroke(&round, None, &theme), SliceStroke::None);
}

#[test]
fn leaves_out_the_other_slice_outlines_and_every_one_where_the_target_does_not_know_them() {
    let base = Profile::base();
    let round = base.with_variant(ChartSliceOutline::RoundJoins).quirks();
    let theme = ShapeTheme::default();
    let mut double = red_outline(LineJoin::Round, false);
    double.look.compound = CompoundLine::Double;
    let mut gradient = red_outline(LineJoin::Round, false);
    gradient.solid_fill = false;
    let mut unresolved = red_outline(LineJoin::Round, false);
    unresolved.look = ShapeLook::plain(Geometry::Line, None, None);
    let others = [
        red_outline(LineJoin::Miter, false),
        red_outline(LineJoin::Bevel, false),
        red_outline(LineJoin::Round, true),
        double,
        gradient,
        unresolved,
    ];
    for outline in &others {
        let found = slice_stroke(&round, Some(outline), &theme);
        assert_eq!(found, SliceStroke::LeftOut, "{outline:?}");
    }
    let unknown = base.with_variant(ChartSliceOutline::Unknown).quirks();
    let plain = red_outline(LineJoin::Round, false);
    let found = slice_stroke(&unknown, Some(&plain), &theme);
    assert_eq!(found, SliceStroke::LeftOut);
}

#[test]
fn counts_kept_rtl_end_spaces_in_the_fit_in_a_left_to_right_paragraph() {
    let base = Profile::base();
    let kept = base
        .with_variant(RightToLeftEndSpace::RunLevelBesideLeftToRight)
        .quirks();
    let paragraph = base
        .with_variant(RightToLeftEndSpace::ParagraphLevel)
        .quirks();
    let fit = |quirks, bidi| end_space_fit(quirks, bidi) == EndSpaceFit::WithRightToLeftSpaces;
    assert!(fit(&kept, false));
    assert!(!fit(&kept, true));
    assert!(!fit(&paragraph, false));
    // The spaces of runs with `w:rtl` keep their level beside left-to-right text only.
    assert_eq!(kept_end_spaces(&kept, || true, [true, true, false]), 2);
    assert_eq!(kept_end_spaces(&kept, || false, [true]), 0);
    assert_eq!(kept_end_spaces(&paragraph, || true, [true]), 0);
}

#[test]
fn writes_a_date_property_in_utc_or_as_its_local_date() {
    // 23:30 UTC on January 15, which is the next day 8 hours east of UTC.
    let late = DateTime {
        year: 2026,
        month: 1,
        day: 15,
        hour: 23,
        minute: 30,
        second: 0,
    };
    let base = Profile::base();
    let utc = base.with_variant(PropertyDateZone::Utc).quirks();
    let local = base.with_variant(PropertyDateZone::LocalDate).quirks();
    let picture = Some("yyyy-MM-dd HH:mm");
    assert_eq!(
        property_date(&utc, 480, late, picture).as_deref(),
        Some("2026-01-15 23:30")
    );
    assert_eq!(property_date(&utc, 480, late, None), None);
    assert_eq!(
        property_date(&local, 480, late, picture).as_deref(),
        Some("2026-01-16 00:00")
    );
    assert_eq!(
        property_date(&local, 480, late, None).as_deref(),
        Some("16/1/2026")
    );
    assert_eq!(
        property_date(&local, -300, late, None).as_deref(),
        Some("15/1/2026")
    );
}

#[test]
fn paints_a_top_band_from_the_line_also_for_a_merged_cell_that_starts_a_page() {
    // A band from the line, (12, 13), and one below the margin, (13, 37), in layout units.
    let pt = Length::from_units;
    let from_line = || Some((pt(12), pt(13)));
    let below_margin = || Some((pt(13), pt(37)));
    let base = Profile::base();
    let margin = base.with_variant(CellTopBand::BelowMargin).quirks();
    let line = base.with_variant(CellTopBand::FromLineEdge).quirks();
    let band = |quirks, merged| top_band_rows(quirks, merged, below_margin, from_line);
    // A cell that continues no merged region.
    assert_eq!(band(&margin, (false, false)), below_margin());
    assert_eq!(band(&line, (false, false)), from_line());
    // A cell that continues one at the top of a page takes its own line, and its band there.
    assert_eq!(band(&margin, (true, false)), None);
    assert_eq!(band(&line, (true, false)), from_line());
    // A cell that continues one on the same page has neither.
    assert_eq!(band(&margin, (true, true)), None);
    assert_eq!(band(&line, (true, true)), None);
}

#[test]
fn paints_no_top_band_of_no_height_and_one_below_the_margin_without_a_top_line() {
    let pt = Length::from_units;
    let below_margin = || Some((pt(13), pt(37)));
    let line = Profile::base()
        .with_variant(CellTopBand::FromLineEdge)
        .quirks();
    // A line whose band has no height, and a cell without a top line.
    let flat = || Some((pt(12), pt(12)));
    assert_eq!(
        top_band_rows(&line, (false, false), below_margin, flat),
        None
    );
    assert_eq!(
        top_band_rows(&line, (false, false), below_margin, || None),
        below_margin()
    );
}

#[test]
fn cuts_an_inline_picture_only_on_a_target_that_clips_it() {
    let base = Profile::base();
    let band = (Length::from_units(254_000), Length::from_units(762_000));
    let clips = base.with_variant(InlinePictureClip::LineBox).quirks();
    assert_eq!(inline_picture_cut(&clips, || Some(band)), Some(band));
    assert_eq!(
        inline_picture_cut(&clips, || None::<(Length, Length)>),
        None
    );
    let whole = base.with_variant(InlinePictureClip::Unknown).quirks();
    assert_eq!(inline_picture_cut(&whole, || Some(band)), None);
}

#[test]
fn places_an_east_asian_underline_from_the_pixel_depth_where_the_target_does() {
    let base = Profile::base();
    let pixels = base.with_variant(EastAsianUnderline::PixelDescent).quirks();
    let post = base.with_variant(EastAsianUnderline::PostTable).quirks();
    let device = Device::per_inch(600).unwrap();
    let dot = device.dots(1);
    let size = Length::from_half_points(21).unwrap();
    let from_post = || (-(dot * 6), dot * 2);
    // 10.5 pt is 87.5 pixels at 600 dpi, 88 rounded; a depth of 36 units of 256 there is 12.375
    // pixels, 12 rounded.
    let depth = |pels: u16| (pels == 88).then_some(12);
    // 0.7 of 12 pixels is 8.4, 8 rounded, and 4 more: 12 dots below the baseline. A twentieth of
    // 10.5 pt is 10.5 twips, 11 rounded, which is 0.55 pt or 4.58 dots: 5 dots.
    assert_eq!(
        single_underline(&pixels, &device, (size, true), from_post, depth),
        (-(dot * 12), dot * 5)
    );
    assert_eq!(
        single_underline(&pixels, &device, (size, false), from_post, depth),
        from_post()
    );
    assert_eq!(
        single_underline(&post, &device, (size, true), from_post, depth),
        from_post()
    );
    // A size whose depth the face does not give keeps the post line.
    assert_eq!(
        single_underline(&pixels, &device, (size, true), from_post, |_| None),
        from_post()
    );
}

#[test]
fn shrinks_the_marks_of_every_line_before_mode_15_only_under_every_line() {
    let base = Profile::base();
    let every = base.with_variant(MarkShrinkBefore15::EveryLine).quirks();
    let justified = base
        .with_variant(MarkShrinkBefore15::JustifiedLines)
        .quirks();
    let rules = |mode| ModeRules::of(mode);
    assert!(shrinks_marks_of_every_line(
        &every,
        rules(CompatibilityMode::Mode14)
    ));
    assert!(shrinks_marks_of_every_line(
        &every,
        rules(CompatibilityMode::Below14)
    ));
    // From mode 15 only a justified line shrinks its marks, on every target.
    assert!(!shrinks_marks_of_every_line(
        &every,
        rules(CompatibilityMode::Mode15)
    ));
    assert!(!shrinks_marks_of_every_line(
        &justified,
        rules(CompatibilityMode::Mode14)
    ));
}

/// A clustered column chart of one series of the value 2,000,000, whose value axis writes the
/// display units `units`.
fn chart_with_units(units: Option<DisplayUnits>) -> Columns {
    let series = Series {
        fill: SeriesFill::Color(f_office_drawingml::color::DrawColor::rgb(Rgb::BLACK)),
        values: vec![Decimal::parse("2000000")],
        name: None,
        labels: SeriesLabels::Hidden,
    };
    let group = ChartGroup::Columns {
        gap: 150,
        overlap: 0,
        stacking: BarStacking::Clustered,
    };
    let mut chart = Columns::plain(vec![series], 1, group, None);
    chart.display_units = units;
    chart
}

#[test]
fn shows_a_chart_in_its_display_units_only_where_the_target_divides_them() {
    let base = Profile::base();
    let divided = base.with_variant(ChartDisplayUnits::Divided).quirks();
    let unknown = base.with_variant(ChartDisplayUnits::Unknown).quirks();
    let millions = Some(DisplayUnits {
        unit: Decimal::parse("1E6").unwrap(),
        label: false,
    });
    let chart = chart_with_units(millions);
    let ChartUnits::Divided(shown) = chart_units(&divided, &chart) else {
        panic!("the chart is not divided");
    };
    assert_eq!(shown.series[0].values, [Decimal::parse("2")]);
    assert_eq!(chart_units(&unknown, &chart), ChartUnits::LeftOut);
    let plain = chart_with_units(None);
    assert_eq!(chart_units(&divided, &plain), ChartUnits::Whole);
    assert_eq!(chart_units(&unknown, &plain), ChartUnits::Whole);
}

/// A unit label in the theme's minor face at 10 pt, bold, that stands at the top of the axis.
fn unit_label() -> Box<crate::chart::AxisTitle> {
    Box::new(crate::chart::AxisTitle {
        size: 20,
        text: crate::chart::TitleText {
            lines: vec!["Millions".to_owned()],
            font: crate::props::FontRef::MinorLatin,
            bold: true,
            italic: false,
            fill: None,
            styled_lines: None,
        },
        corner: None,
        along: crate::chart::TitleAlong::BelowTop,
        overlay: false,
    })
}

#[test]
fn draws_the_unit_label_as_the_value_axis_title_only_where_the_target_draws_it() {
    use crate::chart::AxisTitles;
    let base = Profile::base();
    let top = base.with_variant(ChartUnitLabel::TopOfAxis).quirks();
    let unknown = base.with_variant(ChartUnitLabel::Unknown).quirks();
    let mut chart = chart_with_units(Some(DisplayUnits {
        unit: Decimal::parse("1E6").unwrap(),
        label: true,
    }));
    chart.unit_label = Some(unit_label());
    let mut left_out = chart.clone();
    let mut drawn = chart.clone();
    let mut titled = chart.clone();
    titled.axis_titles = AxisTitles::Drawn {
        value: Some(unit_label()),
        category: None,
    };
    let mut other = chart.clone();
    other.unit_label = None;
    let mut plain = chart_with_units(None);
    assert_eq!(
        (
            chart_unit_label(&unknown, &mut left_out),
            left_out.draw_unit_labels,
            chart_unit_label(&top, &mut drawn),
            drawn.draw_unit_labels,
            chart_unit_label(&top, &mut titled),
            titled.draw_unit_labels,
            chart_unit_label(&top, &mut other),
            other.draw_unit_labels,
            chart_unit_label(&unknown, &mut plain),
            plain.draw_unit_labels,
        ),
        (
            false, false, true, true, true, true, false, false, true, false
        )
    );
    assert_eq!(drawn.unit_label, Some(unit_label()));
}

#[test]
fn shifts_vml_metafiles_by_half_a_dot_only_under_natural_scale() {
    let base = Profile::base();
    let natural = base.with_variant(VmlPictureRoom::NaturalScale).quirks();
    let as_written = base.with_variant(VmlPictureRoom::AsWritten).quirks();
    let half_dot = Device::per_inch(600).unwrap().dots(1).div_toward_zero(2);
    assert_eq!(half_dot, Length::from_units(1_524));
    assert_eq!(vml_metafile_shift(&natural, half_dot), half_dot);
    assert_eq!(vml_metafile_shift(&as_written, half_dot), Length::ZERO);
}

#[test]
fn plays_plain_drawingml_emf_with_inclusive_span_only_under_rule() {
    let record = |kind: u32, words: &[i32]| {
        let size = u32::try_from(8 + words.len() * 4).unwrap();
        let mut out = Vec::with_capacity(size as usize);
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        for w in words {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    };
    let mut emf = record(
        1,
        &[
            0,
            0,
            99,
            99,
            0,
            0,
            1000,
            1000,
            0x464D_4520,
            0x10000,
            0,
            0,
            0,
            0,
            0,
            0,
            100,
            100,
            10,
            10,
        ],
    );
    emf.extend(record(39, &[1, 0, 0, 0])); // EMR_CREATEBRUSHINDIRECT
    emf.extend(record(37, &[1])); // EMR_SELECTOBJECT
    emf.extend(record(37, &[0x8000_0008u32.cast_signed()])); // NULL_PEN
    emf.extend(record(43, &[50, 50, 100, 100])); // EMR_RECTANGLE
    emf.extend(record(14, &[0, 0, 0])); // EMR_EOF

    let frame = f_office_emf::Frame {
        x: Length::ZERO,
        y: Length::ZERO,
        width: Length::from_points(100).unwrap(),
        height: Length::from_points(100).unwrap(),
    };
    let base = Profile::base();
    let span_frame = base.with_variant(EmfFrameSpan::Frame).quirks();
    let span_inc = base
        .with_variant(EmfFrameSpan::InclusivePlainDrawingMl)
        .quirks();

    let drawn_frame = play_emf(&span_frame, false, &emf, frame).unwrap().value;
    let drawn_drawingml = play_emf(&span_inc, false, &emf, frame).unwrap().value;
    let drawn_vml = play_emf(&span_inc, true, &emf, frame).unwrap().value;
    assert_eq!(drawn_vml, drawn_frame);
    assert_ne!(drawn_drawingml, drawn_frame);
}

#[test]
fn cuts_a_share_of_an_area_toward_zero_to_whole_tenths_only_where_the_target_does() {
    let base = Profile::base();
    let tenths = base.with_variant(AreaShare::WholeTenths).quirks();
    assert_eq!(area_share(&tenths, 12_628), 12_600);
    assert_eq!(area_share(&tenths, -10_257), -10_200);
    assert_eq!(area_share(&tenths, 45_500), 45_500);
    let written = base.with_variant(AreaShare::AsWritten).quirks();
    assert_eq!(area_share(&written, 12_628), 12_628);
    assert_eq!(area_share(&written, -10_257), -10_257);
}

#[test]
fn puts_a_size_from_a_share_on_the_nearest_whole_twip_only_where_the_target_does() {
    let twips = |hundredths: i64| Length::from_units(hundredths * Length::UNITS_PER_TWIP / 100);
    let base = Profile::base();
    let nearest = base.with_variant(ShareSize::NearestTwip).quirks();
    assert_eq!(share_size(&nearest, twips(130_968)), twips(131_000));
    assert_eq!(share_size(&nearest, twips(128_520)), twips(128_500));
    let exact = base.with_variant(ShareSize::Exact).quirks();
    assert_eq!(share_size(&exact, twips(130_968)), twips(130_968));
}

#[test]
fn spreads_the_rounding_residual_of_percent_cells_from_the_first_column_where_the_target_does() {
    let base = Profile::base();
    let each = TableRules::of(&base.with_variant(PercentCellRounding::EachCell).quirks());
    let spread = TableRules::of(
        &base
            .with_variant(PercentCellRounding::SpreadFromFirst)
            .quirks(),
    );
    // 16 %, 16 % and 7 % of 10,221 twips: 1,635.36, 1,635.36 and 715.47, 3,986.19 in all.
    let sixteens = [800, 800, 350];
    assert_eq!(
        each.percent_twips(10_221, &sixteens, 5000),
        [1635, 1635, 715]
    );
    assert_eq!(
        spread.percent_twips(10_221, &sixteens, 5000),
        [1636, 1635, 715]
    );
    // Four quarters of 9,002 twips, 2,250.5 each: rounded alone they ask for two twips more.
    let quarters = [1250; 4];
    assert_eq!(each.percent_twips(9002, &quarters, 5000), [2251; 4]);
    assert_eq!(
        spread.percent_twips(9002, &quarters, 5000),
        [2250, 2250, 2251, 2251]
    );
    assert_eq!(spread.percent_twips(9004, &quarters, 5000), [2251; 4]);
    assert_eq!(spread.percent_twips(9004, &[], 5000), Vec::<i64>::new());
}
