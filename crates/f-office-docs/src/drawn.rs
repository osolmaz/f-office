//! Which pages to draw, at which resolution, and which drawings to keep.

/// The most pixels of drawn pages that the viewer keeps, about 256 MB of RGBA: some 5 to 16
/// `HiDPI` pages stay hot so scrolling back never drops recent pages.
pub const PIXEL_BUDGET: u64 = 64_000_000;

/// The largest pixel width or height of one drawn page, kept within mobile and desktop GPU
/// texture limits (4096 px) so zoomed pages never blank out on mobile Chrome.
pub(crate) const MAX_PAGE_SIDE: u32 = 4_096;

/// The most pixels in one drawn page (~48 MB of RGBA, ~358 DPI on Letter/A4), keeping deep
/// zoom fast and well below `f_office_raster::MAX_PIXELS` even on 3x mobile displays.
pub(crate) const MAX_PAGE_PIXELS: u32 = 12_000_000;

/// Fast draft resolution requested first for uncached `HiDPI` pages when progressive draft is on.
pub(crate) const DRAFT_DPI: u32 = 96;

/// Target DPI at or above which uncached pages request a [`DRAFT_DPI`] pass before full sharpness.
pub(crate) const DRAFT_THRESHOLD_DPI: u32 = 160;

/// Caps `raw_dpi` for a page of `width` by `height` points so its drawn image stays within
/// [`MAX_PAGE_SIDE`] on each side and [`MAX_PAGE_PIXELS`] total pixels.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "capped DPI values are small positive integers"
)]
pub(crate) fn capped_dpi(width: f64, height: f64, raw_dpi: u32) -> u32 {
    let mut dpi = raw_dpi.max(1);
    let longest = width.max(height);
    if longest > 0.0 {
        let side_cap = ((f64::from(MAX_PAGE_SIDE) * 72.0) / longest).floor();
        if side_cap >= 1.0 && side_cap < f64::from(u32::MAX) {
            dpi = dpi.min(side_cap as u32);
        }
    }
    let area = width * height;
    if area > 0.0 {
        let area_cap = ((f64::from(MAX_PAGE_PIXELS) / area).sqrt() * 72.0).floor();
        if area_cap >= 1.0 && area_cap < f64::from(u32::MAX) {
            dpi = dpi.min(area_cap as u32);
        }
    }
    dpi.max(1)
}

/// A page that the shell should draw, at `dpi` pixels per inch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawRequest {
    /// The page's index, counted from 0.
    pub page: usize,
    /// The resolution, in device pixels per inch.
    pub dpi: u32,
}

/// The state of one page's drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PageDrawing {
    /// The resolution of the drawing that the shell holds.
    drawn: Option<u32>,
    /// The resolution of the drawing that the shell was asked for and has not given yet.
    asked: Option<u32>,
}

/// The drawings of the pages: those that the shell holds and those that it was asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Drawings {
    pages: Vec<PageDrawing>,
    /// The size of each page in points, which gives a drawing's pixels.
    sizes: Vec<(f64, f64)>,
    budget: u64,
    /// When enabled, uncached `HiDPI` pages ask for [`DRAFT_DPI`] first before full sharpness.
    progressive_draft: bool,
}

impl Drawings {
    /// No drawings of pages of `sizes` in points, which keeps drawings up to `budget` pixels.
    pub(crate) fn new(sizes: &[(f64, f64)], budget: u64) -> Self {
        Self {
            pages: vec![PageDrawing::default(); sizes.len()],
            sizes: sizes.to_vec(),
            budget,
            progressive_draft: false,
        }
    }

    /// Enables or disables two-pass progressive drawing (`DRAFT_DPI` before full `HiDPI`).
    pub(crate) const fn set_progressive_draft(&mut self, enabled: bool) {
        self.progressive_draft = enabled;
    }

    /// The resolution of the drawing of `page` that the shell holds.
    pub(crate) fn drawn(&self, page: usize) -> Option<u32> {
        self.pages.get(page).and_then(|drawing| drawing.drawn)
    }

    /// The pages of `near`, nearest first, whose drawing at `dpi` (capped per page to safe GPU
    /// and raster limits) the shell neither holds nor was asked for, which it is asked for now.
    pub(crate) fn ask(&mut self, near: &[usize], dpi: u32) -> Vec<DrawRequest> {
        let mut asked = Vec::new();
        for &page in near {
            let (Some(drawing), Some(&(width, height))) =
                (self.pages.get_mut(page), self.sizes.get(page))
            else {
                continue;
            };
            let target_dpi = capped_dpi(width, height, dpi);
            let page_dpi = if self.progressive_draft
                && drawing.drawn.is_none()
                && target_dpi >= DRAFT_THRESHOLD_DPI
            {
                DRAFT_DPI
            } else {
                target_dpi
            };
            if drawing.drawn != Some(page_dpi) && drawing.asked != Some(page_dpi) {
                drawing.asked = Some(page_dpi);
                asked.push(DrawRequest {
                    page,
                    dpi: page_dpi,
                });
            }
        }
        asked
    }

    /// Takes the shell's drawing of `page` at `dpi`, which replaces its earlier drawing. A
    /// drawing at another resolution than the last one asked for is still kept, until the
    /// asked one comes.
    pub(crate) fn take(&mut self, page: usize, dpi: u32) {
        if let Some(drawing) = self.pages.get_mut(page) {
            drawing.drawn = Some(dpi);
            if drawing.asked == Some(dpi) {
                drawing.asked = None;
            }
        }
    }

    /// Drops drawings until the kept ones fit the budget, and returns the dropped pages. `order`
    /// gives the pages by their distance from the viewport, nearest first, and the farthest
    /// goes first; a page of `keep` never goes.
    pub(crate) fn drop_over_budget(&mut self, order: &[usize], keep: &[usize]) -> Vec<usize> {
        let mut total: u64 = (0..self.pages.len()).map(|page| self.pixels(page)).sum();
        let mut dropped = Vec::new();
        for &page in order.iter().rev() {
            if total <= self.budget {
                break;
            }
            if keep.contains(&page) || self.drawn(page).is_none() {
                continue;
            }
            total -= self.pixels(page);
            if let Some(drawing) = self.pages.get_mut(page) {
                drawing.drawn = None;
            }
            dropped.push(page);
        }
        dropped
    }

    /// Forgets what the shell was asked for, after the shell dropped those requests.
    pub(crate) fn forget_asked(&mut self) {
        for drawing in &mut self.pages {
            drawing.asked = None;
        }
    }

    /// Synchronizes page count and sizes while incremental layout streams or finalizes:
    /// preserves already-drawn pages unless their index is in `invalidated` or their size changed.
    pub(crate) fn sync_pages(&mut self, new_sizes: &[(f64, f64)], invalidated: &[usize]) {
        let old_len = self.pages.len();
        let new_len = new_sizes.len();
        if new_len > old_len {
            self.pages.resize(new_len, PageDrawing::default());
        } else if new_len < old_len {
            self.pages.truncate(new_len);
        }
        for (idx, (&old_size, &new_size)) in self.sizes.iter().zip(new_sizes).enumerate() {
            if old_size != new_size
                && let Some(slot) = self.pages.get_mut(idx)
            {
                slot.drawn = None;
                slot.asked = None;
            }
        }
        for &idx in invalidated {
            if let Some(slot) = self.pages.get_mut(idx) {
                slot.drawn = None;
                slot.asked = None;
            }
        }
        self.sizes = new_sizes.to_vec();
    }

    /// The pixels of the drawing of `page` that the shell holds, 0 without one.
    fn pixels(&self, page: usize) -> u64 {
        let (Some(dpi), Some(&(width, height))) = (self.drawn(page), self.sizes.get(page)) else {
            return 0;
        };
        pixels_of(width, height, dpi)
    }
}

/// The pixels of a page of `width` by `height` points drawn at `dpi`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a page's pixels are positive and far below 2^64"
)]
fn pixels_of(width: f64, height: f64, dpi: u32) -> u64 {
    let scale = f64::from(dpi) / 72.0;
    ((width * scale).floor() * (height * scale).floor()).max(0.0) as u64
}

#[cfg(test)]
mod tests {
    use super::{DrawRequest, Drawings, pixels_of};

    const LETTER: (f64, f64) = (612.0, 792.0);

    #[test]
    fn asks_once_for_each_near_page_that_lacks_its_drawing() {
        let mut drawings = Drawings::new(&[LETTER; 4], u64::MAX);
        let request = |page| DrawRequest { page, dpi: 192 };
        assert_eq!(
            drawings.ask(&[2, 1, 3], 192),
            [request(2), request(1), request(3)]
        );
        assert_eq!(drawings.ask(&[2, 1, 3], 192), []);
        drawings.take(2, 192);
        assert_eq!(drawings.drawn(2), Some(192));
        // At a new resolution, every near page is asked for again; the old drawing stays
        // until the new one comes.
        assert_eq!(drawings.ask(&[2], 288), [DrawRequest { page: 2, dpi: 288 }]);
        assert_eq!(drawings.drawn(2), Some(192));
        assert_eq!(drawings.ask(&[9], 192), []);
    }

    #[test]
    fn drops_the_farthest_drawings_over_the_budget_but_never_one_to_keep() {
        let page = pixels_of(LETTER.0, LETTER.1, 96);
        let mut drawings = Drawings::new(&[LETTER; 5], 2 * page);
        for index in 0..5 {
            drawings.take(index, 96);
        }
        // Nearest first: page 2, then 1 and 3, then 0 and 4.
        let order = [2, 1, 3, 0, 4];
        assert_eq!(drawings.drop_over_budget(&order, &[2, 4]), [0, 3, 1]);
        assert_eq!(drawings.drawn(4), Some(96));
        assert_eq!(drawings.drawn(2), Some(96));
        assert_eq!(
            drawings.drop_over_budget(&order, &[2, 4]),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn counts_a_drawings_pixels_as_the_raster_sizes_it() {
        assert_eq!(pixels_of(612.0, 792.0, 72), 612 * 792);
        assert_eq!(pixels_of(199.92, 300.0, 144), 399 * 600);
    }

    #[test]
    fn caps_dpi_so_deep_zoom_on_hidpi_never_exceeds_gpu_or_pixel_limits() {
        // Normal Retina reading (192 DPI) is untouched.
        assert_eq!(super::capped_dpi(LETTER.0, LETTER.1, 192), 192);
        // Pixel 3x at 300% (864 DPI) would exceed 4096px and MAX_PIXELS; capped cleanly.
        let capped = super::capped_dpi(LETTER.0, LETTER.1, 864);
        assert!(capped < 400);
        assert!(pixels_of(LETTER.0, LETTER.1, capped) <= u64::from(super::MAX_PAGE_PIXELS));
        assert!((LETTER.1 * f64::from(capped) / 72.0).floor() <= f64::from(super::MAX_PAGE_SIDE));
    }

    #[test]
    fn progressive_draft_draws_fast_pass_before_hidpi_sharp_pass() {
        let mut drawings = Drawings::new(&[LETTER], super::PIXEL_BUDGET);
        drawings.set_progressive_draft(true);
        // Uncached HiDPI page asks for 96 DPI draft first.
        assert_eq!(drawings.ask(&[0], 288), [DrawRequest { page: 0, dpi: 96 }]);
        // Repeating ask before draft arrives is a no-op.
        assert_eq!(drawings.ask(&[0], 288), []);
        // Once draft lands, the next ask upgrades straight to crisp 288 DPI.
        drawings.take(0, 96);
        assert_eq!(drawings.ask(&[0], 288), [DrawRequest { page: 0, dpi: 288 }]);
        drawings.take(0, 288);
        assert_eq!(drawings.ask(&[0], 288), []);
        // Low DPI below threshold skips draft completely.
        let mut low = Drawings::new(&[LETTER], super::PIXEL_BUDGET);
        low.set_progressive_draft(true);
        assert_eq!(low.ask(&[0], 120), [DrawRequest { page: 0, dpi: 120 }]);
    }
}
