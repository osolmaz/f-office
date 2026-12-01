//! From the logical coordinates of records to display list units.
//!
//! GDI maps a logical point in three steps: the world transform (`SetWorldTransform`), then the
//! window and the viewport of the map mode (`SetMapMode`, `SetWindowOrgEx`, `SetViewportExtEx`
//! and their kin) to device pixels, and here last the file's frame in device pixels to the
//! frame on the page.

use f_office_units::Length;

use crate::Frame;
use crate::codes;
use crate::geometry::{Point, Rectangle, Size};

/// An affine transform `[a, b, c, d, e, f]`: `x' = a x + c y + e` and `y' = b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine(pub(crate) [f64; 6]);

impl Affine {
    pub(crate) const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// The transform that applies `self` first and then `after`.
    pub(crate) fn then(self, after: Self) -> Self {
        let [m11, m12, m21, m22, mx, my] = self.0;
        let [n11, n12, n21, n22, nx, ny] = after.0;
        Self([
            m11 * n11 + m12 * n21,
            m11 * n12 + m12 * n22,
            m21 * n11 + m22 * n21,
            m21 * n12 + m22 * n22,
            mx * n11 + my * n21 + nx,
            mx * n12 + my * n22 + ny,
        ])
    }

    /// Maps a point.
    pub(crate) fn apply(self, Point { x, y }: Point) -> Point {
        let [m11, m12, m21, m22, mx, my] = self.0;
        Point::new(m11 * x + m21 * y + mx, m12 * x + m22 * y + my)
    }

    /// How long a unit along x becomes.
    pub(crate) fn scale_x(self) -> f64 {
        let [m11, m12, ..] = self.0;
        m11.hypot(m12)
    }

    /// How long a unit along y becomes.
    pub(crate) fn scale_y(self) -> f64 {
        let [_, _, m21, m22, ..] = self.0;
        m21.hypot(m22)
    }

    /// How long a unit along the direction `(x, y)`, of length 1, becomes.
    pub(crate) fn scale_along(self, direction: (f64, f64)) -> f64 {
        let (x, y) = self.vector(direction);
        x.hypot(y)
    }

    /// What the step `(x, y)` becomes, without the move.
    pub(crate) fn vector(self, (x, y): (f64, f64)) -> (f64, f64) {
        let [m11, m12, m21, m22, ..] = self.0;
        (m11 * x + m21 * y, m12 * x + m22 * y)
    }

    /// The determinant of the transform without its move: the factor of an area, below zero
    /// for a mirror.
    pub(crate) fn determinant(self) -> f64 {
        let [m11, m12, m21, m22, ..] = self.0;
        m11 * m22 - m12 * m21
    }
}

/// What the header says about the file's device and frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Header {
    /// The frame of the picture in device pixels.
    pub(crate) frame: Rectangle,
    /// Device pixels per millimeter, across and down.
    pub(crate) pixels_per_mm: (f64, f64),
    /// The picture's natural size in display list units, from an EMF header's `rclFrame` or a
    /// placeable WMF header's bounding box and units per inch; `None` for a WMF without a
    /// placeable header or with a non-positive size.
    pub(crate) natural_size: Option<(f64, f64)>,
}

/// The map mode of `SetMapMode` (MS-WMF `MapMode`): how page units become device pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MapMode {
    /// One page unit is one device pixel, down the page (`MM_TEXT`).
    Text,
    /// A tenth of a millimeter, up the page (`MM_LOMETRIC`).
    LoMetric,
    /// A hundredth of a millimeter, up the page (`MM_HIMETRIC`).
    HiMetric,
    /// A hundredth of an inch, up the page (`MM_LOENGLISH`).
    LoEnglish,
    /// A thousandth of an inch, up the page (`MM_HIENGLISH`).
    HiEnglish,
    /// A twip, up the page (`MM_TWIPS`).
    Twips,
    /// The window fills the viewport with one scale across and down (`MM_ISOTROPIC`).
    Isotropic,
    /// The window fills the viewport, with a scale across and one down (`MM_ANISOTROPIC`).
    Anisotropic,
}

/// The value of each map mode in a `SetMapMode` record.
const MAP_MODES: [(u32, MapMode); 8] = [
    (codes::MM_TEXT, MapMode::Text),
    (codes::MM_LOMETRIC, MapMode::LoMetric),
    (codes::MM_HIMETRIC, MapMode::HiMetric),
    (codes::MM_LOENGLISH, MapMode::LoEnglish),
    (codes::MM_HIENGLISH, MapMode::HiEnglish),
    (codes::MM_TWIPS, MapMode::Twips),
    (codes::MM_ISOTROPIC, MapMode::Isotropic),
    (codes::MM_ANISOTROPIC, MapMode::Anisotropic),
];

impl MapMode {
    /// Whether a `SetMapMode` value is one of `MapMode`.
    pub(crate) fn names(value: u32) -> bool {
        MAP_MODES.iter().any(|(code, _)| *code == value)
    }

    /// The mode of the value of a `SetMapMode` record. A value outside `MapMode` draws as
    /// `MM_TEXT`.
    pub(crate) fn from_value(value: u32) -> Self {
        MAP_MODES
            .iter()
            .find(|(code, _)| *code == value)
            .map_or(Self::Text, |&(_, mode)| mode)
    }
}

/// The extent of the window and of the viewport until a record sets it: one unit across and
/// down.
const UNIT: Size = Size::new(1.0, 1.0);

/// The mapping state of the device context.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mapping {
    pub(crate) mode: MapMode,
    pub(crate) window_origin: Point,
    pub(crate) window_extent: Size,
    pub(crate) viewport_origin: Point,
    pub(crate) viewport_extent: Size,
    pub(crate) world: Affine,
}

impl Default for Mapping {
    fn default() -> Self {
        Self {
            mode: MapMode::Text,
            window_origin: Point::ORIGIN,
            window_extent: UNIT,
            viewport_origin: Point::ORIGIN,
            viewport_extent: UNIT,
            world: Affine::IDENTITY,
        }
    }
}

impl Mapping {
    /// The scale from page units to device pixels of the map mode, across and down.
    fn scale(&self, header: &Header) -> (f64, f64) {
        let (px, py) = header.pixels_per_mm;
        // The millimeters of one page unit of the fixed modes, which count up the page.
        let mm = match self.mode {
            MapMode::Text => return (1.0, 1.0),
            MapMode::Isotropic | MapMode::Anisotropic => return self.window_scale(),
            MapMode::LoMetric => 0.1,
            MapMode::HiMetric => 0.01,
            MapMode::LoEnglish => 0.254,
            MapMode::HiEnglish => 0.0254,
            MapMode::Twips => 25.4 / 1440.0,
        };
        (mm * px, -mm * py)
    }

    /// The scale from page units to device pixels with which the window fills the viewport,
    /// across and down.
    fn window_scale(&self) -> (f64, f64) {
        let ratio = |viewport: f64, window: f64| {
            if window == 0.0 {
                1.0
            } else {
                viewport / window
            }
        };
        let sx = ratio(self.viewport_extent.width, self.window_extent.width);
        let sy = ratio(self.viewport_extent.height, self.window_extent.height);
        if self.mode == MapMode::Isotropic {
            let both = sx.abs().min(sy.abs());
            (both.copysign(sx), both.copysign(sy))
        } else {
            (sx, sy)
        }
    }

    /// The transform from logical coordinates to display list units in `frame`.
    pub(crate) fn page_transform(&self, header: &Header, frame: Frame) -> Affine {
        self.device_transform(header)
            .then(device_place(header, frame))
    }

    /// The transform from logical coordinates to the device pixels of the header's device.
    pub(crate) fn device_transform(&self, header: &Header) -> Affine {
        let (sx, sy) = self.scale(header);
        let (window, viewport) = (self.window_origin, self.viewport_origin);
        let device = Affine([
            sx,
            0.0,
            0.0,
            sy,
            viewport.x - window.x * sx,
            viewport.y - window.y * sy,
        ]);
        self.world.then(device)
    }
}

/// The transform from the device pixels of the header's device to display list units in
/// `frame`: the header's frame fills `frame`.
pub(crate) fn device_place(header: &Header, frame: Frame) -> Affine {
    let Rectangle {
        left,
        top,
        right,
        bottom,
    } = header.frame;
    let fit = |size: Length, span: f64| {
        if span == 0.0 {
            0.0
        } else {
            units_f64(size) / span
        }
    };
    let (fx, fy) = (
        fit(frame.width, right - left),
        fit(frame.height, bottom - top),
    );
    Affine([
        fx,
        0.0,
        0.0,
        fy,
        units_f64(frame.x) - left * fx,
        units_f64(frame.y) - top * fy,
    ])
}

/// A length in display list units as a float.
#[expect(
    clippy::cast_precision_loss,
    reason = "page lengths stay far below 2^52 units"
)]
pub(crate) fn units_f64(length: Length) -> f64 {
    length.units() as f64
}

/// A float in display list units, rounded to a whole unit; `None` for a value that is not a
/// number or that lies beyond [`Length::FILE_LIMIT`], which no page reaches.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "the limit is a power of two, which a float holds exactly, and the rounded value \
              lies inside it"
)]
pub(crate) fn units(value: f64) -> Option<i64> {
    let rounded = value.round();
    (rounded.abs() <= Length::FILE_LIMIT as f64).then_some(rounded as i64)
}
