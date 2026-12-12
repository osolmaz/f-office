//! The changed regions of one page of `foffice diff` (**Changed region**),
//! from the two pages drawn at one resolution, and the region image of each (**Region image**).
//!
//! Both pages come from the same raster, so a part of a page that did not change gives the same
//! pixels: every pixel whose color differs is a change, with no tolerance.

use f_office_raster::{Pixmap, PixmapError, luma};

/// The parts of an inch within which changed pixels form one region: 1/6 in, about one line.
const GAP_PARTS_OF_INCH: u32 = 6;
/// The parts of an inch of the margin around a region: 1/12 in.
const MARGIN_PARTS_OF_INCH: u32 = 12;
/// The white pixels between the two sides of a region image.
const SIDE_GAP: u32 = 16;
/// The color of the frame around each side of a region image.
const FRAME: [u8; 4] = [128, 128, 128, 255];
/// White.
const WHITE: [u8; 4] = [255, 255, 255, 255];
/// The gray below which a changed pixel takes the mark of its side: a lighter pixel, such as a
/// light fill, keeps its own color, so that the marks show the changed text and lines.
const INK_GRAY: u8 = 128;
/// The color of ink that only the first file draws.
const BEFORE_ONLY: [u8; 3] = [220, 30, 30];
/// The color of ink that only the second file draws.
const AFTER_ONLY: [u8; 3] = [20, 150, 40];

/// A box of pixels: the columns from `x0` to `x1` and the rows from `y0` to `y1`, without
/// `x1` and `y1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PixelBox {
    pub(crate) x0: u32,
    pub(crate) y0: u32,
    pub(crate) x1: u32,
    pub(crate) y1: u32,
}

impl PixelBox {
    /// The box of the one pixel at `x`, `y`.
    const fn pixel(x: u32, y: u32) -> Self {
        Self {
            x0: x,
            y0: y,
            x1: x + 1,
            y1: y + 1,
        }
    }

    /// The smallest box that holds both boxes.
    fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    /// Whether the two boxes lie less than `gap` pixels apart across and down, or overlap.
    fn near(self, other: Self, gap: u32) -> bool {
        let across = other
            .x0
            .saturating_sub(self.x1)
            .max(self.x0.saturating_sub(other.x1));
        let down = other
            .y0
            .saturating_sub(self.y1)
            .max(self.y0.saturating_sub(other.y1));
        across < gap && down < gap
    }

    /// The box grown by `margin` on each side, cut at a page of `width` by `height` pixels.
    fn grown(self, margin: u32, width: u32, height: u32) -> Self {
        Self {
            x0: self.x0.saturating_sub(margin),
            y0: self.y0.saturating_sub(margin),
            x1: self.x1.saturating_add(margin).min(width),
            y1: self.y1.saturating_add(margin).min(height),
        }
    }

    /// The box with each edge times `scale`, cut at an image of `width` by `height` pixels.
    fn scaled(self, scale: u32, width: u32, height: u32) -> Self {
        Self {
            x0: self.x0.saturating_mul(scale).min(width),
            y0: self.y0.saturating_mul(scale).min(height),
            x1: self.x1.saturating_mul(scale).min(width),
            y1: self.y1.saturating_mul(scale).min(height),
        }
    }

    const fn width(self) -> u32 {
        self.x1 - self.x0
    }

    const fn height(self) -> u32 {
        self.y1 - self.y0
    }
}

/// The color of the pixel at `x`, `y` of `image`, and white outside it, so that two pages of
/// different sizes compare over the larger.
fn color(image: &Pixmap, x: u32, y: u32) -> [u8; 4] {
    if x >= image.width() || y >= image.height() {
        return WHITE;
    }
    let at = (y as usize * image.width() as usize + x as usize) * 4;
    image
        .data()
        .get(at..at + 4)
        .and_then(|pixel| <[u8; 4]>::try_from(pixel).ok())
        .unwrap_or(WHITE)
}

/// The row `y` of `image` as bytes, or `None` past its last row.
fn row(image: &Pixmap, y: u32) -> Option<&[u8]> {
    let width = image.width() as usize * 4;
    let start = y as usize * width;
    image.data().get(start..start + width)
}

/// The changed regions of a page drawn at `dpi` as `before` and as `after`: the changed pixels,
/// grouped where their boxes lie less than 1/6 in apart, each group's box grown by 1/12 in and
/// cut at the page, and boxes that then overlap or touch joined, so that no two region images
/// show the same pixels; in the order of their tops, then their left edges.
pub(crate) fn changed_regions(before: &Pixmap, after: &Pixmap, dpi: u32) -> Vec<PixelBox> {
    let width = before.width().max(after.width());
    let height = before.height().max(after.height());
    let gap = (dpi / GAP_PARTS_OF_INCH).max(1);
    let cells = Cells::of_changes(before, after, gap, (width, height));
    let margin = dpi / MARGIN_PARTS_OF_INCH;
    let grown = cells
        .groups(gap)
        .into_iter()
        .map(|group| group.grown(margin, width, height))
        .collect();
    let mut regions = joined(grown);
    regions.sort_by_key(|region| (region.y0, region.x0));
    regions
}

/// The changed pixels of a page in cells of `gap` pixels: the box of the changed pixels of each
/// cell, row by row.
struct Cells {
    columns: u32,
    boxes: Vec<Option<PixelBox>>,
}

impl Cells {
    /// The cells of the pixels that differ between `before` and `after` on a page of `size`.
    fn of_changes(before: &Pixmap, after: &Pixmap, gap: u32, size: (u32, u32)) -> Self {
        let (width, height) = size;
        let columns = width.div_ceil(gap);
        let rows = height.div_ceil(gap);
        let mut cells = Self {
            columns,
            boxes: vec![None; columns as usize * rows as usize],
        };
        for y in 0..height {
            if row(before, y).is_some() && row(before, y) == row(after, y) {
                continue;
            }
            for x in (0..width).filter(|&x| color(before, x, y) != color(after, x, y)) {
                cells.add(PixelBox::pixel(x, y), gap);
            }
        }
        cells
    }

    /// Adds the changed pixel `pixel` to its cell.
    fn add(&mut self, pixel: PixelBox, gap: u32) {
        let at = (pixel.y0 / gap * self.columns + pixel.x0 / gap) as usize;
        if let Some(cell) = self.boxes.get_mut(at) {
            *cell = Some(cell.map_or(pixel, |held| held.union(pixel)));
        }
    }

    /// The boxes of the groups of cells whose boxes lie less than `gap` apart, joined through
    /// each other. Two cells that are not next to each other lie at least `gap` apart, so only
    /// neighbours are compared.
    fn groups(&self, gap: u32) -> Vec<PixelBox> {
        let mut sets = Sets::new(self.boxes.len());
        for (at, cell) in self.boxes.iter().enumerate() {
            let Some(cell) = *cell else { continue };
            for other in self.later_neighbours(at) {
                if self
                    .boxes
                    .get(other)
                    .copied()
                    .flatten()
                    .is_some_and(|near| cell.near(near, gap))
                {
                    sets.join(at, other);
                }
            }
        }
        let mut groups: Vec<(usize, PixelBox)> = Vec::new();
        for (at, cell) in self.boxes.iter().enumerate() {
            let Some(cell) = *cell else { continue };
            let root = sets.root(at);
            match groups.iter_mut().find(|(held, _)| *held == root) {
                Some((_, group)) => *group = group.union(cell),
                None => groups.push((root, cell)),
            }
        }
        groups.into_iter().map(|(_, group)| group).collect()
    }

    /// The cells after the cell `at` that touch it: the next in its row, and the three below.
    fn later_neighbours(&self, at: usize) -> impl Iterator<Item = usize> {
        let columns = self.columns as usize;
        let (row, column) = (at / columns, at % columns);
        let count = self.boxes.len();
        let right = (column + 1 < columns).then_some(at + 1);
        let below = (column.saturating_sub(1)..=(column + 1).min(columns - 1))
            .map(move |next| (row + 1) * columns + next)
            .filter(move |&next| next < count);
        right.into_iter().chain(below)
    }
}

/// Disjoint sets of the numbers below a count, joined by `join`.
struct Sets {
    parents: Vec<usize>,
}

impl Sets {
    fn new(count: usize) -> Self {
        Self {
            parents: (0..count).collect(),
        }
    }

    /// The number that stands for the set of `at`.
    fn root(&mut self, mut at: usize) -> usize {
        while let Some(&parent) = self.parents.get(at)
            && parent != at
        {
            let grandparent = self.parents.get(parent).copied().unwrap_or(parent);
            if let Some(slot) = self.parents.get_mut(at) {
                *slot = grandparent;
            }
            at = grandparent;
        }
        at
    }

    /// Joins the sets of `a` and `b`.
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        if let Some(slot) = self.parents.get_mut(a.max(b)) {
            *slot = a.min(b);
        }
    }
}

/// `boxes` with each two that overlap joined into one, until none overlap.
fn joined(mut boxes: Vec<PixelBox>) -> Vec<PixelBox> {
    let mut out: Vec<PixelBox> = Vec::new();
    while let Some(mut next) = boxes.pop() {
        while let Some(at) = out.iter().position(|held| held.near(next, 1)) {
            next = next.union(out.swap_remove(at));
        }
        out.push(next);
    }
    out
}

/// The region image of `region`, a box of the pages drawn at the resolution of the regions, from
/// the pages drawn at `scale` times that resolution as `before` and `after`: the region of
/// `before` on the left and of `after` on the right, each in a frame of one pixel, with
/// [`SIDE_GAP`] white pixels between them. Where the pixels differ, each side shows its pixel
/// in its own color at the pixel's darkness when the pixel is ink, red on the left and green on
/// the right, and as it is when it is lighter, such as a fill, so that a fill shows no trace of
/// the other side's text.
///
/// # Errors
///
/// None in practice: the image's data holds the pixels of its size.
pub(crate) fn region_image(
    before: &Pixmap,
    after: &Pixmap,
    region: PixelBox,
    scale: u32,
) -> Result<Pixmap, PixmapError> {
    let width = before.width().max(after.width());
    let height = before.height().max(after.height());
    let area = region.scaled(scale, width, height);
    let side = area.width() + 2;
    let image_width = side * 2 + SIDE_GAP;
    let image_height = area.height() + 2;
    let mut image = Canvas::new(image_width, image_height);
    image.frame(0, side);
    image.frame(side + SIDE_GAP, side);
    for y in 0..area.height() {
        for x in 0..area.width() {
            let (old, new) = (
                color(before, area.x0 + x, area.y0 + y),
                color(after, area.x0 + x, area.y0 + y),
            );
            let (left, right) = marked(old, new);
            image.set(1 + x, 1 + y, left);
            image.set(side + SIDE_GAP + 1 + x, 1 + y, right);
        }
    }
    image.into_pixmap()
}

/// The two sides' colors of a pixel that is `old` before and `new` after.
fn marked(old: [u8; 4], new: [u8; 4]) -> ([u8; 4], [u8; 4]) {
    if old == new {
        return (old, new);
    }
    (ink_marked(old, BEFORE_ONLY), ink_marked(new, AFTER_ONLY))
}

/// `pixel` in the color `mark` at its darkness when it is ink, and else as it is.
fn ink_marked(pixel: [u8; 4], mark: [u8; 3]) -> [u8; 4] {
    if luma(pixel[0], pixel[1], pixel[2]) < INK_GRAY {
        tinted(darkness(pixel), mark)
    } else {
        pixel
    }
}

/// How dark a color is: 0 for white and 255 for black.
fn darkness(color: [u8; 4]) -> u8 {
    255 - luma(color[0], color[1], color[2])
}

/// The color `mark` at the strength `darkness`, on white.
fn tinted(darkness: u8, mark: [u8; 3]) -> [u8; 4] {
    let mix = |channel: u8| {
        let ink = u16::from(darkness);
        let value = (255 * (255 - ink) + u16::from(channel) * ink) / 255;
        u8::try_from(value).unwrap_or(u8::MAX)
    };
    [mix(mark[0]), mix(mark[1]), mix(mark[2]), 255]
}

/// An image being made, white at first.
struct Canvas {
    width: u32,
    data: Vec<u8>,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            data: WHITE.repeat(width as usize * height as usize),
        }
    }

    fn height(&self) -> u32 {
        u32::try_from(self.data.len() / 4 / self.width as usize).unwrap_or(u32::MAX)
    }

    fn set(&mut self, x: u32, y: u32, color: [u8; 4]) {
        let at = (y as usize * self.width as usize + x as usize) * 4;
        if let Some(pixel) = self.data.get_mut(at..at + 4) {
            pixel.copy_from_slice(&color);
        }
    }

    /// A frame of one pixel around the columns from `x` to `x + width` and every row.
    fn frame(&mut self, x: u32, width: u32) {
        let height = self.height();
        for column in x..x + width {
            self.set(column, 0, FRAME);
            self.set(column, height - 1, FRAME);
        }
        for row in 0..height {
            self.set(x, row, FRAME);
            self.set(x + width - 1, row, FRAME);
        }
    }

    fn into_pixmap(self) -> Result<Pixmap, PixmapError> {
        let height = self.height();
        Pixmap::new(self.width, height, self.data)
    }
}

#[cfg(test)]
mod tests;
