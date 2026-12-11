//! `foffice read`: the paragraphs and tables of the body with their addresses, paths, pages,
//! styles and text, or the XML of one element of a part.

use std::path::{Path, PathBuf};

use f_office::edit;
use f_office::{Address, CommentInfo, MarkupMode, PageBox, Revision, TextBlock, TextBlockKind};
use serde::Serialize;

use crate::Done;
use crate::args::{PageRange, ReadArgs, ReadAt};
use crate::context::Context;
use crate::document::{self, Opened};
use crate::failure::{Choice, ErrorKind, Failure, Piece, text};
use crate::next::Next;
use crate::output::{Format, Notes, Out, escaped};
use crate::pages::page_span;

/// What `read` is asked for: the blocks of a file, or the XML of one element of a part.
#[derive(Debug)]
pub(crate) struct ReadRequest {
    /// The DOCX file.
    pub(crate) file: PathBuf,
    /// The block or the element that `at` names, or none for every block.
    pub(crate) at: Option<ReadAt>,
    /// Only the blocks with a line on these pages.
    pub(crate) pages: Option<PageRange>,
    /// Print tracked revisions of the document.
    pub(crate) revisions: bool,
    /// Print threaded comments of the document.
    pub(crate) comments: bool,
}

impl ReadRequest {
    /// The request of the arguments `args`.
    ///
    /// # Errors
    ///
    /// A usage failure when `--at` is not an address, or with `--part` not a path.
    pub(crate) fn of_args(args: &ReadArgs) -> Result<Self, Failure> {
        Ok(Self {
            file: args.file.clone(),
            at: args.at()?,
            pages: args.pages,
            revisions: args.revisions,
            comments: args.comments,
        })
    }
}

/// The reply of `read` (**Command reply**): the blocks, the nodes of a part that a path
/// matches, or the tracked revisions and comments of the document.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub(crate) enum ReadReply {
    /// The blocks of the body.
    Blocks(BlocksReply),
    /// The nodes of a part that a path matches.
    Nodes(NodesReply),
    /// The tracked revisions and/or threaded comments of the document.
    Review(ReviewReply),
}

/// Tracked revisions and/or threaded comments of a document.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct ReviewReply {
    /// The pages of the document under `AllMarkup`, or none when the host has no fonts.
    pub(crate) page_count: Option<usize>,
    /// Tracked revisions when requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) revisions: Option<Vec<RevisionItem>>,
    /// Threaded comments when requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) comments: Option<Vec<CommentItem>>,
}

/// One bounding box on a laid-out page, with 1-based page number and coordinates in points.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct BoxItem {
    /// Page number, from 1.
    pub(crate) page: usize,
    /// Left edge in points.
    pub(crate) left_pt: f64,
    /// Top edge in points.
    pub(crate) top_pt: f64,
    /// Width in points.
    pub(crate) width_pt: f64,
    /// Height in points.
    pub(crate) height_pt: f64,
}

impl BoxItem {
    fn of(page_box: &PageBox) -> Self {
        Self {
            page: page_box.page + 1,
            left_pt: page_box.x.points_f64(),
            top_pt: page_box.y.points_f64(),
            width_pt: page_box.width.points_f64(),
            height_pt: page_box.height.points_f64(),
        }
    }
}

/// One tracked revision returned by `read --revisions`.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct RevisionItem {
    /// Revision identifier (`w:id`).
    pub(crate) id: String,
    /// Kind of revision (`insert`, `delete`, `move-from`, `move-to`, etc.).
    pub(crate) kind: &'static str,
    /// Revision author.
    pub(crate) author: String,
    /// Optional ISO 8601 timestamp.
    pub(crate) date: Option<String>,
    /// Body block address when inside the main body.
    pub(crate) address: Option<String>,
    /// Plain text inserted, deleted, or affected.
    pub(crate) text: String,
    /// Bounding boxes on laid-out pages, or none when the host has no fonts.
    pub(crate) boxes: Option<Vec<BoxItem>>,
}

/// One threaded comment returned by `read --comments`.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct CommentItem {
    /// Comment identifier (`w:id`).
    pub(crate) id: String,
    /// Parent comment ID when this comment is a reply.
    pub(crate) parent_id: Option<String>,
    /// Comment author.
    pub(crate) author: String,
    /// Optional author initials.
    pub(crate) initials: Option<String>,
    /// Optional ISO 8601 timestamp.
    pub(crate) date: Option<String>,
    /// Plain text of the comment.
    pub(crate) text: String,
    /// Whether the comment thread is marked resolved.
    pub(crate) resolved: bool,
    /// Body address of the anchored paragraph, if any.
    pub(crate) anchor_address: Option<String>,
    /// Plain text inside the comment anchor range, if any.
    pub(crate) anchor_text: Option<String>,
    /// Bounding boxes on laid-out pages, or none when the host has no fonts.
    pub(crate) boxes: Option<Vec<BoxItem>>,
}

/// The blocks of the body, with the document's page count.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct BlocksReply {
    /// The pages of the document, or none when the host has no fonts.
    pub(crate) page_count: Option<usize>,
    /// The blocks, in the order of the document.
    pub(crate) blocks: Vec<Block>,
}

/// A paragraph or a table of the body, with its address, the path of its element and its
/// pages.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "lowercase")]
pub(crate) enum Block {
    /// A paragraph.
    Paragraph {
        /// Its address, such as `p12`.
        address: String,
        /// The path of its element in the main document part, such as
        /// `w:document/w:body/w:p[12]`, as a patch operation and `read` with `part` take it, or
        /// none when it has none.
        path: Option<String>,
        /// The pages that its lines lie on, from 1, or none.
        pages: Option<PageRange>,
        /// The ID of its paragraph style, if it has one.
        style: Option<String>,
        /// Its text.
        text: String,
    },
    /// A table.
    Table {
        /// Its address, such as `t2`.
        address: String,
        /// The path of its element in the main document part, such as
        /// `w:document/w:body/w:p[12]`, as a patch operation and `read` with `part` take it, or
        /// none when it has none.
        path: Option<String>,
        /// The pages that the lines of its cells lie on, from 1, or none.
        pages: Option<PageRange>,
        /// The number of its rows.
        rows: usize,
    },
    /// A block of another kind.
    #[serde(untagged)]
    Other {
        /// Its address.
        address: String,
        /// The path of its element in the main document part, such as
        /// `w:document/w:body/w:p[12]`, as a patch operation and `read` with `part` take it, or
        /// none when it has none.
        path: Option<String>,
        /// The pages that its lines lie on, from 1, or none.
        pages: Option<PageRange>,
    },
}

impl Block {
    /// The block of `block`, whose element has the path `path`.
    fn of(block: &TextBlock, path: Option<String>) -> Self {
        let address = block.address.to_string();
        let pages = block.page_indices.as_ref().and_then(PageRange::of_indices);
        match &block.kind {
            TextBlockKind::Paragraph { style, text } => Self::Paragraph {
                address,
                path,
                pages,
                style: style.clone(),
                text: text.clone(),
            },
            TextBlockKind::Table { rows } => Self::Table {
                address,
                path,
                pages,
                rows: *rows,
            },
            _ => Self::Other {
                address,
                path,
                pages,
            },
        }
    }

    /// Its address.
    fn address(&self) -> &str {
        match self {
            Self::Paragraph { address, .. }
            | Self::Table { address, .. }
            | Self::Other { address, .. } => address,
        }
    }

    /// The path of its element.
    fn path(&self) -> Option<&str> {
        match self {
            Self::Paragraph { path, .. } | Self::Table { path, .. } | Self::Other { path, .. } => {
                path.as_deref()
            }
        }
    }

    /// Its pages.
    const fn pages(&self) -> Option<PageRange> {
        match self {
            Self::Paragraph { pages, .. }
            | Self::Table { pages, .. }
            | Self::Other { pages, .. } => *pages,
        }
    }
}

/// The nodes of a part that a path matches, each in the form that an operation's `expect`
/// takes.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct NodesReply {
    /// The part.
    pub(crate) part: String,
    /// The path that the request gave.
    pub(crate) at: String,
    /// Each node that the path matches, in the order of the part.
    pub(crate) nodes: Vec<Node>,
}

/// One node of a part that a path matches.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct Node {
    /// The node's own path, which an operation's `at` takes: from the root element, with `[N]`
    /// where the parent holds more than one element of the name, such as
    /// `w:document/w:body/w:p[3]`. None when an element on the way is in a namespace that the
    /// root element declares no prefix for.
    pub(crate) path: Option<String>,
    /// The node: an element's XML as the bytes of its span, an attribute's value or an
    /// element's text.
    pub(crate) xml: String,
}

/// Runs `foffice read`.
///
/// # Errors
///
/// When the request does not read, or [`execute`] fails.
pub(crate) fn run(args: &ReadArgs, context: &Context, out: &mut Out<'_>) -> Result<(), Failure> {
    let request = ReadRequest::of_args(args)?;
    let done = execute(&request, context, out)?;
    print(&done.reply, out);
    if let Some(next) = &done.next {
        out.next(next.command_line());
    }
    Ok(())
}

/// Reads the blocks of `request`, or the nodes of a part that its path matches, with the
/// warnings on `notes`.
///
/// # Errors
///
/// When the document does not open, or `at` names a block that the body does not have, or a
/// path that matches no node of the part.
pub(crate) fn execute(
    request: &ReadRequest,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Done<ReadReply>, Failure> {
    context.files().check_allowed(&request.file)?;
    if let Some(ReadAt::Nodes { part, path }) = &request.at {
        if request.revisions || request.comments {
            return Err(Failure::new(
                ErrorKind::Usage,
                "--revisions and --comments inspect the body review model and cannot be combined with --part",
            ));
        }
        if request.pages.is_some() {
            return Err(Failure::of(
                ErrorKind::Usage,
                vec![
                    Piece::Choice(Choice::Pages),
                    text(
                        " chooses blocks of the body, and an element of a part has no pages: leave out ",
                    ),
                    Piece::Choice(Choice::Pages),
                ],
            ));
        }
        return nodes(&request.file, (part, path), context);
    }
    if request.revisions || request.comments {
        return read_review(request, context, notes);
    }
    let document = match request.pages {
        // Only the layout gives the pages that the filter reads.
        Some(_) => Opened::laid(document::open(&request.file, context, notes)?),
        None => document::open_for_text(&request.file, MarkupMode::NoMarkup, context, notes)?,
    };
    let all = document.text_blocks();
    let paths = paths(&request.file, all, context)?;
    let blocks: Vec<(&TextBlock, Option<String>)> = match &request.at {
        Some(ReadAt::Block(at)) => {
            let within: Vec<_> = (all.iter().zip(paths))
                .filter(|(block, _)| holds(at, &block.address))
                .collect();
            if within.is_empty() {
                return Err(not_found(at, all, &request.file));
            }
            within
        }
        _ => all.iter().zip(paths).collect(),
    };
    let blocks: Vec<(&TextBlock, Option<String>)> = match (request.pages, document.page_count()) {
        (Some(pages), Some(count)) => {
            let span = page_span(Some(pages), count)?;
            let (first, last) = (span.start().saturating_sub(1), span.end().saturating_sub(1));
            (blocks.into_iter())
                .filter(|(block, _)| {
                    (block.page_indices.as_ref())
                        .is_some_and(|indices| *indices.start() <= last && *indices.end() >= first)
                })
                .collect()
        }
        _ => blocks,
    };
    let blocks: Vec<Block> = (blocks.into_iter())
        .map(|(block, path)| Block::of(block, path))
        .collect();
    let next = span(&blocks).map(|pages| Next::PageImages {
        file: request.file.clone(),
        pages,
    });
    Ok(Done {
        reply: ReadReply::Blocks(BlocksReply {
            page_count: document.page_count(),
            blocks,
        }),
        next,
    })
}

/// The path of the element of each block of `blocks`, the blocks of `file`, in the main
/// document part.
fn paths(
    file: &Path,
    blocks: &[TextBlock],
    context: &Context,
) -> Result<Vec<Option<String>>, Failure> {
    let bytes = document::read(file, context)?;
    let layered = context.layered()?;
    f_office::text_block_paths(&bytes, blocks, &f_office::Limits::default())
        .map_err(|error| Failure::of_document(file, &error, layered))
}

/// Each node of `part` that `path` matches, with its own path, which an operation can take as
/// its `expect`: an element's XML as the bytes of its span, an attribute's value or an
/// element's text.
fn nodes(
    file: &Path,
    (part, path): (&str, &edit::Path),
    context: &Context,
) -> Result<Done<ReadReply>, Failure> {
    let bytes = document::read(file, context)?;
    let found = edit::node_texts(&bytes, part, path, &context.limits)
        .map_err(|error| crate::edit::failure_of_edit(file, &error))?;
    let nodes: Vec<Node> = (found.into_iter())
        .map(|node| Node {
            path: node.path,
            xml: node.text,
        })
        .collect();
    let first =
        (nodes.first().and_then(|node| node.path.clone())).unwrap_or_else(|| path.to_string());
    Ok(Done {
        reply: ReadReply::Nodes(NodesReply {
            part: part.to_owned(),
            at: path.to_string(),
            nodes,
        }),
        next: Some(Next::ReplaceNode {
            file: file.to_path_buf(),
            part: part.to_owned(),
            at: first,
        }),
    })
}

/// Writes the reply in the format of `out`.
fn print(reply: &ReadReply, out: &mut Out<'_>) {
    match (reply, out.format) {
        (_, Format::Json) => out.reply(reply),
        (ReadReply::Nodes(reply), Format::Agent) => {
            out.data("part\tpath\txml");
            for node in &reply.nodes {
                out.data(format_args!(
                    "{}\t{}\t{}",
                    escaped(&reply.part),
                    escaped(node.path.as_deref().unwrap_or("")),
                    escaped(&node.xml)
                ));
            }
        }
        (ReadReply::Nodes(reply), Format::Quiet) => {
            for node in &reply.nodes {
                out.data(node.path.as_deref().unwrap_or("-"));
            }
        }
        (ReadReply::Nodes(reply), Format::Human) => match reply.nodes.as_slice() {
            [one] => out.data(&one.xml),
            many => {
                let p = out.palette();
                for node in many {
                    out.data(p.dim(node.path.as_deref().unwrap_or("-")));
                    out.data(&node.xml);
                }
            }
        },
        (ReadReply::Blocks(blocks), Format::Quiet) => {
            for block in &blocks.blocks {
                out.data(block.address());
            }
        }
        (ReadReply::Blocks(blocks), Format::Agent) => {
            out.data("address\tpath\tkind\tpages\tstyle\ttext");
            for block in &blocks.blocks {
                let row = Row::of(block);
                out.data(format_args!(
                    "{}\t{}\t{}\t{}\t{}\t{}",
                    row.address, row.path, row.kind, row.pages, row.style, row.text
                ));
            }
        }
        (ReadReply::Blocks(blocks), Format::Human) => human(&blocks.blocks, out),
        (ReadReply::Review(review), format) => print_review(review, format, out),
    }
}

/// Reads tracked revisions and/or threaded comments of `request.file`.
fn read_review(
    request: &ReadRequest,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Done<ReadReply>, Failure> {
    let document = match request.pages {
        // Only the layout gives the boxes that the filter of pages reads.
        Some(_) => Opened::laid(document::open_with_markup(
            &request.file,
            MarkupMode::AllMarkup,
            context,
            notes,
        )?),
        None => document::open_for_text(&request.file, MarkupMode::AllMarkup, context, notes)?,
    };
    let filter_at = match &request.at {
        Some(ReadAt::Block(at)) => Some(at),
        _ => None,
    };
    let page_filter = (request.pages.zip(document.page_count()))
        .map(|(pages, count)| page_span(Some(pages), count))
        .transpose()?;
    let laid = document.pages().is_some();
    let revisions = request.revisions.then(|| {
        document
            .revisions()
            .iter()
            .filter(|rev| {
                matches_review_filters(
                    rev.address.as_ref(),
                    &rev.boxes,
                    filter_at,
                    page_filter.as_ref(),
                )
            })
            .map(|revision| revision_item(revision, laid))
            .collect()
    });
    let comments = request.comments.then(|| {
        document
            .comments()
            .iter()
            .filter(|c| {
                matches_review_filters(
                    c.anchor_address.as_ref(),
                    &c.boxes,
                    filter_at,
                    page_filter.as_ref(),
                )
            })
            .map(|comment| comment_item(comment, laid))
            .collect()
    });
    Ok(Done {
        reply: ReadReply::Review(ReviewReply {
            page_count: document.page_count(),
            revisions,
            comments,
        }),
        next: None,
    })
}

fn matches_review_filters(
    address: Option<&Address>,
    boxes: &[PageBox],
    filter_at: Option<&Address>,
    page_filter: Option<&std::ops::RangeInclusive<usize>>,
) -> bool {
    if let Some(at) = filter_at
        && !address.is_some_and(|addr| holds(at, addr))
    {
        return false;
    }
    if let Some(span) = page_filter {
        let (first, last) = (span.start().saturating_sub(1), span.end().saturating_sub(1));
        if !boxes.iter().any(|b| b.page >= first && b.page <= last) {
            return false;
        }
    }
    true
}

/// The item of the revision `rev`, with its boxes when the document was `laid` out.
fn revision_item(rev: &Revision, laid: bool) -> RevisionItem {
    RevisionItem {
        id: rev.id.clone(),
        kind: rev.kind.name(),
        author: rev.author.clone(),
        date: rev.date.clone(),
        address: rev.address.as_ref().map(ToString::to_string),
        text: rev.text.clone(),
        boxes: laid.then(|| rev.boxes.iter().map(BoxItem::of).collect()),
    }
}

/// The item of the comment `comment`, with its boxes when the document was `laid` out.
fn comment_item(comment: &CommentInfo, laid: bool) -> CommentItem {
    CommentItem {
        id: comment.id.clone(),
        parent_id: comment.parent_id.clone(),
        author: comment.author.clone(),
        initials: comment.initials.clone(),
        date: comment.date.clone(),
        text: comment.text.clone(),
        resolved: comment.resolved,
        anchor_address: comment.anchor_address.as_ref().map(ToString::to_string),
        anchor_text: comment.anchor_text.clone(),
        boxes: laid.then(|| comment.boxes.iter().map(BoxItem::of).collect()),
    }
}

fn print_review(review: &ReviewReply, format: Format, out: &mut Out<'_>) {
    match format {
        Format::Json => out.reply(review),
        Format::Quiet => print_review_quiet(review, out),
        Format::Agent => print_review_agent(review, out),
        Format::Human => print_review_human(review, out),
    }
}

fn print_review_quiet(review: &ReviewReply, out: &mut Out<'_>) {
    if let Some(revisions) = &review.revisions {
        for rev in revisions {
            out.data(format_args!("revision:{}", rev.id));
        }
    }
    if let Some(comments) = &review.comments {
        for comment in comments {
            out.data(format_args!("comment:{}", comment.id));
        }
    }
}

fn print_review_agent(review: &ReviewReply, out: &mut Out<'_>) {
    if let Some(revisions) = &review.revisions {
        out.data("id\tkind\tauthor\tdate\taddress\ttext");
        for rev in revisions {
            out.data(format_args!(
                "{}\t{}\t{}\t{}\t{}\t{}",
                escaped(&rev.id),
                rev.kind,
                escaped(&rev.author),
                escaped(rev.date.as_deref().unwrap_or("")),
                escaped(rev.address.as_deref().unwrap_or("")),
                escaped(&rev.text)
            ));
        }
    }
    if let Some(comments) = &review.comments {
        out.data("id\tparent_id\tauthor\tresolved\tanchor_address\tanchor_text\ttext");
        for comment in comments {
            out.data(format_args!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                escaped(&comment.id),
                escaped(comment.parent_id.as_deref().unwrap_or("")),
                escaped(&comment.author),
                comment.resolved,
                escaped(comment.anchor_address.as_deref().unwrap_or("")),
                escaped(comment.anchor_text.as_deref().unwrap_or("")),
                escaped(&comment.text)
            ));
        }
    }
}

fn print_review_human(review: &ReviewReply, out: &mut Out<'_>) {
    let p = out.palette();
    if let Some(revisions) = &review.revisions {
        for rev in revisions {
            let at = rev.address.as_deref().unwrap_or("-");
            let kind = match rev.kind {
                "ins" | "insertion" => p.success(rev.kind),
                "del" | "deletion" => p.error(rev.kind),
                _ => p.warning(rev.kind),
            };
            out.data(format_args!(
                "{}  {kind}  {}  {}  {}",
                p.accent(format_args!("revision:{}", rev.id)),
                p.dim(escaped(&rev.author)),
                p.dim(at),
                escaped(&rev.text)
            ));
        }
    }
    if let Some(comments) = &review.comments {
        for comment in comments {
            let state = if comment.resolved {
                p.success("resolved")
            } else {
                p.warning("open")
            };
            let at = comment.anchor_address.as_deref().unwrap_or("-");
            out.data(format_args!(
                "{}  {state}  {}  {}  {}",
                p.accent(format_args!("comment:{}", comment.id)),
                p.dim(escaped(&comment.author)),
                p.dim(at),
                escaped(&comment.text)
            ));
        }
    }
}

/// Whether the block at `address` is the block at `at` or lies in it.
fn holds(at: &Address, address: &Address) -> bool {
    address.steps().starts_with(at.steps())
}

/// The failure of an address that names no block, with the blocks that the body has.
fn not_found(at: &Address, all: &[TextBlock], file: &Path) -> Failure {
    let top = |kind: fn(&TextBlockKind) -> bool| {
        all.iter()
            .filter(|block| block.address.steps().len() == 1 && kind(&block.kind))
            .count()
    };
    let paragraphs = top(|kind| matches!(kind, TextBlockKind::Paragraph { .. }));
    let tables = top(|kind| matches!(kind, TextBlockKind::Table { .. }));
    Failure::of(
        ErrorKind::AddressNotFound,
        vec![
            text(format!(
                "the body has no block at {at}: it has {paragraphs} paragraphs (p1 to \
                 p{paragraphs}) and {tables} tables at its top; `"
            )),
            Piece::Read(file.to_path_buf()),
            text("` lists every address"),
        ],
    )
}

/// The fields of a block as text output writes them, each on one line.
struct Row<'b> {
    address: String,
    path: std::borrow::Cow<'b, str>,
    kind: &'static str,
    pages: String,
    style: std::borrow::Cow<'b, str>,
    text: std::borrow::Cow<'b, str>,
}

impl<'b> Row<'b> {
    fn of(block: &'b Block) -> Self {
        let (kind, style, text) = match block {
            Block::Paragraph { style, text, .. } => (
                "paragraph",
                escaped(style.as_deref().unwrap_or("")),
                escaped(text),
            ),
            Block::Table { rows, .. } => (
                "table",
                escaped(""),
                std::borrow::Cow::Owned(format!("{rows} rows")),
            ),
            Block::Other { .. } => ("block", escaped(""), escaped("")),
        };
        Self {
            address: block.address().to_owned(),
            path: escaped(block.path().unwrap_or("")),
            kind,
            pages: block
                .pages()
                .map_or_else(String::new, |pages| pages.to_string()),
            style,
            text,
        }
    }
}

/// Writes the blocks as readable lines: the address, the path, the pages and the style in
/// columns as wide as their widest value, then the text.
fn human(blocks: &[Block], out: &mut Out<'_>) {
    let rows: Vec<Row<'_>> = blocks.iter().map(Row::of).collect();
    let width = |field: fn(&Row<'_>) -> usize| rows.iter().map(field).max().unwrap_or(0);
    let address = width(|row| row.address.chars().count());
    let path = width(|row| row.path.chars().count()).max("-".len());
    let pages = width(|row| row.pages.chars().count()).max("page".len());
    let style = width(|row| row.style.chars().count());
    let p = out.palette();
    for row in &rows {
        let page = if row.pages.is_empty() {
            "-"
        } else {
            &row.pages
        };
        let at = if row.path.is_empty() { "-" } else { &row.path };
        let text = if row.kind == "table" {
            p.dim(format!("[table, {}]", row.text)).to_string()
        } else {
            row.text.to_string()
        };
        out.data(format_args!(
            "{}  {}  {}  {}  {text}",
            p.accent(format_args!("{:address$}", row.address)),
            p.dim(format_args!("{at:path$}")),
            p.dim(format_args!("{page:>pages$}")),
            p.dim(format_args!("{:style$}", row.style))
        ));
    }
}

/// The first and the last page of the blocks, from 1, if any block has pages.
fn span(blocks: &[Block]) -> Option<PageRange> {
    let mut spans = blocks.iter().filter_map(Block::pages);
    let first = spans.next()?;
    let (start, end) = spans.fold((first.first(), first.last()), |(start, end), pages| {
        (start.min(pages.first()), end.max(pages.last()))
    });
    PageRange::new(start.get(), end.get())
}
