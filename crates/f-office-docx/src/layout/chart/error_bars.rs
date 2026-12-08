//! Layout and painting of chart error bars (`<c:errBars>`) on unstacked 2-D Cartesian charts
//! (`Columns`, `Bars`, `Lines`, `Combo`), computed in exact integer [`Decimal`] arithmetic.

use f_office_paint::Item;
use f_office_units::scale::PERCENT;
use f_office_units::{Edges, Length};

use super::bars::{SHARE_EXPONENT, SHARE_SCALE};
use super::{
    Across, BarDirection, Clusters, Layout, ValueAxis, ZERO, decimal_top_power, line_axis_for,
    negated, scale_decimal_to, sum, within_digits,
};
use crate::chart::{ChartGroup, Columns, Decimal, ErrorBarType, ErrorBarValue, ErrorBars, Series};
use crate::params::CHART_ERROR_BAR_CAP_HALF;

/// Plotted extent of one point's error bar in value-axis units.
#[derive(Clone, Copy)]
struct ErrorSpan {
    low: Decimal,
    high: Decimal,
    cap_low: bool,
    cap_high: bool,
}

/// Sample statistics of a series' non-blank values: `(mean, sample_sd, sample_std_err)`.
#[derive(Clone, Copy)]
struct SeriesStats {
    mean: Decimal,
    sd: Decimal,
    std_err: Decimal,
}

fn decimal_from_i128(digits: i128, exponent: i32) -> Option<Decimal> {
    let (digits, exponent) = within_digits(digits, exponent)?;
    Some(Decimal { digits, exponent }.normalized())
}

fn abs_decimal(d: Decimal) -> Option<Decimal> {
    Some(Decimal {
        digits: d.digits.checked_abs()?,
        exponent: d.exponent,
    })
}

fn mul_decimal(a: Decimal, b: Decimal) -> Option<Decimal> {
    let digits = i128::from(a.digits).checked_mul(i128::from(b.digits))?;
    let exponent = a.exponent.checked_add(b.exponent)?;
    decimal_from_i128(digits, exponent)
}

fn scaled_sqrt(sum_sq: u128, denom: u128, scale_sq: u128, exponent: i32) -> Option<Decimal> {
    let radicand = match sum_sq.checked_mul(scale_sq) {
        Some(num) => num / denom,
        None => (sum_sq / denom).checked_mul(scale_sq)?,
    };
    let root = i128::try_from(radicand.isqrt()).ok()?;
    decimal_from_i128(root, exponent)
}

/// Scales all non-blank values of `series` to a common exponent `low`, returning `(low, scaled)`
/// when at least 2 points exist.
fn scaled_series_values(series: &Series) -> Option<(i32, Vec<i128>)> {
    let vals: Vec<Decimal> = series.values.iter().copied().flatten().collect();
    if vals.len() < 2 {
        return None;
    }
    let min_exp = vals.iter().map(|d| d.exponent).min()?;
    let max_top = vals
        .iter()
        .filter(|d| d.digits != 0)
        .map(|&d| decimal_top_power(d))
        .max();
    let low = max_top.map_or(min_exp, |top| {
        min_exp.max(top.saturating_sub(-SHARE_EXPONENT))
    });
    let xs = vals
        .iter()
        .map(|&d| scale_decimal_to(d, low))
        .collect::<Option<Vec<_>>>()?;
    Some((low, xs))
}

fn rounded_mean(sum_x: i128, count: i128, out_exp: i32) -> Option<Decimal> {
    let half = count / 2;
    let scaled_sum = sum_x.checked_mul(SHARE_SCALE)?;
    let mean_digits = if scaled_sum >= 0 {
        scaled_sum.checked_add(half)? / count
    } else {
        scaled_sum.checked_sub(half)? / count
    };
    decimal_from_i128(mean_digits, out_exp)
}

/// Computes `(mean, sample_sd, sample_std_err)` of `series`' non-blank values using `n - 1`
/// sample variance and integer `u128::isqrt`; `None` when fewer than 2 non-blank points exist.
fn series_stats(series: &Series) -> Option<SeriesStats> {
    let (low, xs) = scaled_series_values(series)?;
    let n_i = i128::try_from(xs.len()).ok()?;
    let n_u = u128::try_from(xs.len()).ok()?;
    let sum_x = xs.iter().try_fold(0_i128, |a, &x| a.checked_add(x))?;
    let out_exp = low.checked_add(SHARE_EXPONENT)?;
    let sum_sq = xs.iter().try_fold(0_u128, |acc, &x| {
        let dev = n_i.checked_mul(x)?.checked_sub(sum_x)?.unsigned_abs();
        acc.checked_add(dev.checked_mul(dev)?)
    })?;
    let variance_div = n_u.checked_mul(n_u)?.checked_mul(n_u - 1)?;
    let std_err_div = variance_div.checked_mul(n_u)?;
    let scale_u = u128::try_from(SHARE_SCALE).ok()?;
    let scale_sq = scale_u.checked_mul(scale_u)?;
    Some(SeriesStats {
        mean: rounded_mean(sum_x, n_i, out_exp)?,
        sd: scaled_sqrt(sum_sq, variance_div, scale_sq, out_exp)?,
        std_err: scaled_sqrt(sum_sq, std_err_div, scale_sq, out_exp)?,
    })
}

/// Computes per-point [`ErrorSpan`] values for `series` under `eb`, indexed by category.
fn series_spans(series: &Series, eb: &ErrorBars) -> Vec<Option<ErrorSpan>> {
    let stats = match eb.value {
        ErrorBarValue::StdErr | ErrorBarValue::StdDev(_) => series_stats(series),
        _ => None,
    };
    series
        .values
        .iter()
        .enumerate()
        .map(|(idx, val)| point_span(*val.as_ref()?, idx, eb, stats))
        .collect()
}

fn raw_offsets(
    value: Decimal,
    idx: usize,
    eb: &ErrorBars,
    stats: Option<SeriesStats>,
) -> Option<(Decimal, Decimal, Decimal)> {
    match &eb.value {
        ErrorBarValue::Fixed(v) => {
            let d = abs_decimal(*v)?;
            Some((value, d, d))
        }
        ErrorBarValue::Percentage(p) => {
            let prod = mul_decimal(abs_decimal(value)?, abs_decimal(*p)?)?;
            let pct_exp = i32::try_from(PERCENT.ilog10()).ok()?;
            let d = Decimal {
                digits: prod.digits,
                exponent: prod.exponent.checked_sub(pct_exp)?,
            }
            .normalized();
            Some((value, d, d))
        }
        ErrorBarValue::StdErr => {
            let d = stats?.std_err;
            Some((value, d, d))
        }
        ErrorBarValue::StdDev(mult) => {
            let st = stats?;
            let d = mul_decimal(abs_decimal(*mult)?, st.sd)?;
            Some((st.mean, d, d))
        }
        ErrorBarValue::Custom { plus, minus } => {
            let side = |list: &[Option<Decimal>]| {
                list.get(idx)
                    .copied()
                    .flatten()
                    .and_then(abs_decimal)
                    .unwrap_or(ZERO)
            };
            Some((value, side(plus), side(minus)))
        }
    }
}

fn point_span(
    value: Decimal,
    idx: usize,
    eb: &ErrorBars,
    stats: Option<SeriesStats>,
) -> Option<ErrorSpan> {
    let (center, plus, minus) = raw_offsets(value, idx, eb, stats)?;
    let (p, m, cap_high, cap_low) = match eb.bar_type {
        ErrorBarType::Both => (plus, minus, plus.digits > 0, minus.digits > 0),
        ErrorBarType::Plus => (plus, ZERO, plus.digits > 0, false),
        ErrorBarType::Minus => (ZERO, minus, false, minus.digits > 0),
    };
    if p.digits <= 0 && m.digits <= 0 {
        return None;
    }
    Some(ErrorSpan {
        low: sum(center, negated(m)?)?,
        high: sum(center, p)?,
        cap_low,
        cap_high,
    })
}

/// Returns all error-bar endpoint values (`low` and `high`) across `series` paired with
/// `error_bars`, so automatic [`ValueAxis`] scaling accommodates error-bar tips.
pub(super) fn error_bar_axis_values(
    series: &[Series],
    error_bars: &[Option<ErrorBars>],
) -> Vec<Decimal> {
    let mut out = Vec::new();
    for (one, slot) in series.iter().zip(error_bars) {
        let Some(eb) = slot.as_ref() else {
            continue;
        };
        for span in series_spans(one, eb).into_iter().flatten() {
            out.push(span.low);
            out.push(span.high);
        }
    }
    out
}

impl Layout<'_> {
    /// Emits error bars for the bar/column series of `chart`, painted after bars and before the
    /// category axis line.
    pub(super) fn bar_error_bars(
        &self,
        chart: &Columns,
        (gap, overlap): (i64, i64),
        (axis, direction): (&ValueAxis, BarDirection),
        plot: Edges<Length>,
    ) -> Vec<Item> {
        if chart.series_error_bars.is_empty() {
            return Vec::new();
        }
        let Some(clusters) = Clusters::of(chart, (gap, overlap), direction.run(plot)) else {
            return Vec::new();
        };
        let reversed = chart.axis_forms.is_reversed();
        let mut items = Vec::new();
        for (index, one) in chart.bar_series().iter().enumerate() {
            let Some(eb) = chart.series_error_bars.get(index).and_then(Option::as_ref) else {
                continue;
            };
            let Ok(series_i64) = i64::try_from(index) else {
                continue;
            };
            for (category, span) in (0_i64..).zip(series_spans(one, eb)) {
                let Some(span) = span else {
                    continue;
                };
                let Some(start) = clusters.start((category, series_i64)) else {
                    continue;
                };
                let (first, last) = direction.part_in(plot, start, clusters.thickness, reversed);
                let exact = first + (last - first).div_toward_zero(2);
                self.push_error_bar(
                    eb,
                    direction,
                    (self.device.snap(exact), exact),
                    (axis, plot),
                    span,
                    &mut items,
                );
            }
        }
        items
    }

    /// Emits error bars for the line series of `chart` (`Lines` or `Combo`), painted after the
    /// category axis line and before the series lines and markers.
    pub(super) fn line_error_bars(
        &self,
        chart: &Columns,
        (axis, secondary, across): (&ValueAxis, Option<&ValueAxis>, Across<'_>),
        plot: Edges<Length>,
    ) -> Vec<Item> {
        if chart.series_error_bars.is_empty() {
            return Vec::new();
        }
        let offset = match chart.group {
            ChartGroup::Combo { bar_count, .. } => bar_count,
            _ => 0,
        };
        let mut items = Vec::new();
        for (local_idx, one) in chart.line_series().iter().enumerate() {
            let Some(eb) = chart
                .series_error_bars
                .get(offset + local_idx)
                .and_then(Option::as_ref)
            else {
                continue;
            };
            let series_axis = line_axis_for(chart, local_idx, axis, secondary);
            for (category, span) in (0_i64..).zip(series_spans(one, eb)) {
                let Some(span) = span else {
                    continue;
                };
                let Some(centers) = self.point_across(chart, across, plot, (local_idx, category))
                else {
                    continue;
                };
                self.push_error_bar(
                    eb,
                    BarDirection::Up,
                    centers,
                    (series_axis, plot),
                    span,
                    &mut items,
                );
            }
        }
        items
    }

    /// Paints one error bar's stem and active end caps into `items`.
    fn push_error_bar(
        &self,
        eb: &ErrorBars,
        direction: BarDirection,
        (snapped_center, exact_center): (Length, Length),
        (axis, plot): (&ValueAxis, Edges<Length>),
        span: ErrorSpan,
        items: &mut Vec<Item>,
    ) {
        let val_span = direction.values(plot);
        let (Some(low_px), Some(high_px)) = (
            axis.along(val_span, span.low),
            axis.along(val_span, span.high),
        ) else {
            return;
        };
        let (lo, hi) = (low_px.min(high_px), low_px.max(high_px));
        if hi <= lo {
            return;
        }
        let cap = (
            exact_center - CHART_ERROR_BAR_CAP_HALF,
            exact_center + CHART_ERROR_BAR_CAP_HALF,
        );
        match direction {
            BarDirection::Up => {
                items.extend(self.chart_upright(&eb.look, (lo, hi), snapped_center));
                if eb.end_cap {
                    if span.cap_low {
                        items.extend(self.chart_rule(&eb.look, cap, low_px));
                    }
                    if span.cap_high {
                        items.extend(self.chart_rule(&eb.look, cap, high_px));
                    }
                }
            }
            BarDirection::Right => {
                items.extend(self.chart_rule(&eb.look, (lo, hi), snapped_center));
                if eb.end_cap {
                    if span.cap_low {
                        items.extend(self.chart_upright(&eb.look, cap, low_px));
                    }
                    if span.cap_high {
                        items.extend(self.chart_upright(&eb.look, cap, high_px));
                    }
                }
            }
        }
    }
}
