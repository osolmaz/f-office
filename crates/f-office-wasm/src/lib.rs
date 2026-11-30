//! Renders DOCX files in a browser through WebAssembly.
//!
//! [`Renderer`] holds the fonts, [`Renderer::open_docx`] lays out a DOCX file into a
//! [`Document`] for the target of the caller's options, and [`Document::render_page`] draws one
//! page as RGBA pixels with `f-office-raster`. These plain Rust types hold all the logic, and
//! native tests cover them.
//! The JavaScript classes `Renderer`, `Document` and `PageImage` wrap them through
//! `wasm-bindgen` without logic of their own.
//!
//! A browser has no font folder, so the caller passes every font file as bytes.
//! [`Renderer::fonts_needed`] says which fonts a DOCX file asks for before it opens, so that a
//! caller fetches only those. For a viewer, a [`Document`] also gives the sizes of its pages in
//! points, the text runs of a page and the outline of its headings.

mod bindings;
mod content;
mod document;
mod search;
mod source;

pub use crate::bindings::{
    JsDocument, JsFontNeed, JsOutlineEntry, JsRenderer, JsSearchMatch, JsTextRun, PageImage,
};
pub use crate::content::{FontNeed, OutlineEntry, RunGlyph, TextRun};
pub use crate::document::{Document, Error, Renderer, options, options_at};
pub use crate::search::{PageRect, SearchMatch, SearchOptions, SearchRange};
/// Random-access byte source trait for opening DOCX archives without copying them into memory.
pub use f_office::RandomAccessRead;
/// The text map's types, which [`Document::text_map`] and [`Document::story_text`] give.
pub use f_office::{
    Address, CellPlace, EndHyphen, Length, LineTextEnd, LineTurn, LinkTarget, StoryBookmark,
    StoryLink, StoryParagraph, TextCluster, TextLine, TextStory,
};
/// The turn of a [`LineTurn`].
pub use f_office_paint::Turn;

#[cfg(test)]
mod testing;
