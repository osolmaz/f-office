//! Bounded LRU cache of decoded, scaled image pixmaps shared across pages and viewport tiles.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use f_office_paint::{
    Image, ImageColor, ImageFormat, ImageKey as SourceKey, InkConversion, Opacity,
};

/// Default decoded-image cache byte budget: 64 MiB.
pub const DEFAULT_IMAGE_CACHE_BYTES: usize = 64 * 1024 * 1024;

/// Cache key for one decoded, scaled use of an image.
///
/// Inline entries retain an `Arc<[u8]>` clone of the source image bytes so no other buffer can
/// reuse the same pointer address while the entry stays cached. Lazy [`f_office_paint::ImageRef`]
/// handles are keyed by stable [`f_office_paint::ImageId`] without pinning raw bytes.
pub(crate) type ImageKey = (
    SourceKey,
    ImageFormat,
    ImageColor,
    InkConversion,
    Opacity,
    (u32, u32),
);

struct Entry {
    _source: Option<Arc<[u8]>>,
    pixmap: Arc<vello_cpu::Pixmap>,
    bytes: usize,
    last_used: u64,
}

/// Bounded least-recently-used cache of decoded and scaled `vello_cpu::Pixmap` values.
pub(crate) struct ImageCache {
    max_bytes: usize,
    used_bytes: usize,
    clock: u64,
    entries: HashMap<ImageKey, Entry>,
}

impl fmt::Debug for ImageCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImageCache")
            .field("max_bytes", &self.max_bytes)
            .field("used_bytes", &self.used_bytes)
            .field("entries", &self.entries.len())
            .finish_non_exhaustive()
    }
}

impl ImageCache {
    pub(crate) fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            used_bytes: 0,
            clock: 0,
            entries: HashMap::new(),
        }
    }

    pub(crate) fn key(image: &Image, size: (u32, u32)) -> ImageKey {
        (
            image.cache_key(),
            image.format,
            image.color.clone(),
            image.inks,
            image.opacity,
            size,
        )
    }

    pub(crate) fn get(&mut self, key: &ImageKey) -> Option<Arc<vello_cpu::Pixmap>> {
        let entry = self.entries.get_mut(key)?;
        self.clock = self.clock.wrapping_add(1);
        entry.last_used = self.clock;
        Some(Arc::clone(&entry.pixmap))
    }

    /// Inserts `pixmap` when its pixel buffer fits within `max_bytes`, returning `true` when
    /// cached and `false` when it exceeds the budget.
    pub(crate) fn insert(
        &mut self,
        key: ImageKey,
        source: Option<Arc<[u8]>>,
        pixmap: Arc<vello_cpu::Pixmap>,
    ) -> bool {
        let bytes = pixmap_bytes(&pixmap);
        if bytes == 0 || bytes > self.max_bytes {
            return false;
        }
        if let Some(previous) = self.entries.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(previous.bytes);
        }
        self.evict_for(bytes);
        self.clock = self.clock.wrapping_add(1);
        self.used_bytes += bytes;
        self.entries.insert(
            key,
            Entry {
                _source: source,
                pixmap,
                bytes,
                last_used: self.clock,
            },
        );
        true
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
        self.clock = 0;
    }

    #[cfg(test)]
    pub(crate) fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    fn evict_for(&mut self, needed: usize) {
        while self.used_bytes.saturating_add(needed) > self.max_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.used_bytes = self.used_bytes.saturating_sub(removed.bytes);
            }
        }
    }
}

fn pixmap_bytes(pixmap: &vello_cpu::Pixmap) -> usize {
    usize::from(pixmap.width())
        .saturating_mul(usize::from(pixmap.height()))
        .saturating_mul(4)
}
