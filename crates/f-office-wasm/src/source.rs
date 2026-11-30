//! Zero-`unsafe` random-access JS byte source (`File.slice()` / OPFS) and chunked PDF writer
//! bridge for WebAssembly.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Write};
use std::sync::atomic::{AtomicU64, Ordering};

use f_office::RandomAccessRead;
use js_sys::{Function, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};

/// Default chunk size (64 KiB) emitted to JavaScript during streaming PDF export.
const PDF_CHUNK_BYTES: usize = 64 * 1024;

static NEXT_SOURCE_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// Holds JS `readAt(offset, length) -> Uint8Array` callbacks on the single WASM thread so
    /// [`JsRandomAccessSource`] stays `Send + Sync` with zero `unsafe`.
    static JS_SOURCES: RefCell<HashMap<u64, Function>> = RefCell::new(HashMap::new());
}

/// A `Send + Sync` handle to a JavaScript random-access byte reader (`FileReaderSync` over
/// `Blob.slice()`, OPFS `FileSystemSyncAccessHandle`, or Node `fs.readSync`).
///
/// The handle holds only an opaque slot ID and byte length; dropping the handle releases the
/// underlying JavaScript callback automatically.
pub(crate) struct JsRandomAccessSource {
    id: u64,
    len: u64,
}

impl JsRandomAccessSource {
    /// Registers `read_at` for a byte source of total length `len`.
    pub(crate) fn new(len: u64, read_at: Function) -> Self {
        let id = NEXT_SOURCE_ID.fetch_add(1, Ordering::Relaxed);
        JS_SOURCES.with(|sources| {
            sources.borrow_mut().insert(id, read_at);
        });
        Self { id, len }
    }
}

impl Drop for JsRandomAccessSource {
    fn drop(&mut self) {
        let _ = JS_SOURCES.try_with(|sources| {
            if let Ok(mut map) = sources.try_borrow_mut() {
                map.remove(&self.id);
            }
        });
    }
}

impl RandomAccessRead for JsRandomAccessSource {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        if offset >= self.len || buf.is_empty() {
            return Ok(0);
        }
        let remaining = self.len.saturating_sub(offset);
        let to_read = remaining.min(buf.len() as u64);
        let func = JS_SOURCES
            .with(|sources| sources.borrow().get(&self.id).cloned())
            .ok_or_else(|| io::Error::other("random-access JS source was released"))?;
        #[expect(
            clippy::cast_precision_loss,
            reason = "JS file offsets stay within IEEE-754 safe integer range (2^53 - 1)"
        )]
        let js_offset = JsValue::from_f64(offset as f64);
        #[expect(
            clippy::cast_precision_loss,
            reason = "read chunk sizes stay well below 2^53"
        )]
        let js_len = JsValue::from_f64(to_read as f64);
        let value = func
            .call2(&JsValue::NULL, &js_offset, &js_len)
            .map_err(|err| io::Error::other(format!("JS readAt threw: {err:?}")))?;
        let array = value.dyn_into::<Uint8Array>().map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "readAt must return Uint8Array")
        })?;
        let count = usize::try_from(array.length()).unwrap_or(0).min(buf.len());
        if count == 0 {
            return Ok(0);
        }
        let Some(dst) = buf.get_mut(..count) else {
            return Ok(0);
        };
        let end = u32::try_from(count).unwrap_or(u32::MAX);
        if array.length() == end {
            array.copy_to(dst);
        } else {
            array.subarray(0, end).copy_to(dst);
        }
        Ok(count)
    }
}

/// [`Write`] adapter that streams PDF output to a JavaScript `onChunk(chunk: Uint8Array)` callback
/// in bounded 64 KiB chunks without allocating the complete PDF in WebAssembly linear memory.
pub(crate) struct ChunkCallbackWriter {
    on_chunk: Function,
    buf: Vec<u8>,
}

impl ChunkCallbackWriter {
    /// Creates a new chunked PDF writer delivering chunks to `on_chunk`.
    pub(crate) fn new(on_chunk: Function) -> Self {
        Self {
            on_chunk,
            buf: Vec::with_capacity(PDF_CHUNK_BYTES),
        }
    }

    fn emit_buf(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let chunk = Uint8Array::from(self.buf.as_slice());
        self.buf.clear();
        self.on_chunk
            .call1(&JsValue::NULL, &chunk)
            .map_err(|err| io::Error::other(format!("JS onChunk threw: {err:?}")))?;
        Ok(())
    }
}

impl Write for ChunkCallbackWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        if self.buf.len().saturating_add(data.len()) >= PDF_CHUNK_BYTES {
            self.emit_buf()?;
            if data.len() >= PDF_CHUNK_BYTES {
                let chunk = Uint8Array::from(data);
                self.on_chunk
                    .call1(&JsValue::NULL, &chunk)
                    .map_err(|err| io::Error::other(format!("JS onChunk threw: {err:?}")))?;
                return Ok(data.len());
            }
        }
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.emit_buf()
    }
}
