//! The arguments of `foffice`, its help texts with their examples, and the typed values that
//! its options take: the target, the pages and the resolution of page images.

use std::fmt;
use std::io::Write;
use std::num::{NonZeroU32, NonZeroUsize};
use std::path::PathBuf;
use std::str::FromStr;

use clap::builder::{PossibleValuesParser, TypedValueParser as _};
use clap::{Args, Parser, Subcommand, ValueEnum};
use f_office::{Address, Target};

use crate::Environment;
use crate::failure::{ErrorKind, Failure};
use crate::output::Format;

/// The text after the help of `foffice`: the exit codes, the addresses and the examples.
const MAIN_AFTER_HELP: &str = "\
Addresses:
  An address names a paragraph or a table of the body. Each number counts from 1 among the
  paragraphs (p), the tables (t), the rows (r) or the cells (c) of one place:
    p12            the twelfth paragraph of the body
    t2             the second table of the body
    t2/r4/c1       the first cell of the fourth row of that table
    t2/r4/c1/p1    the first paragraph of that cell; a cell holds tables too (t2/r4/c1/t1/r1/c1/p1)
  Grammar: block = \"p\" N | \"t\" N [\"/r\" N [\"/c\" N [\"/\" block]]], with N a number from 1.

Pages count from 1 in every option and output of foffice.

Output (--format):
  human   readable lines; the default when no agent runs the command
  agent   tab-separated values with a header line, nothing cut; the default when one of the
          variables CLAUDECODE, CLAUDE_CODE, CODEX_SANDBOX, GEMINI_CLI or AI_AGENT is set
  json    one JSON value on stdout; warnings and errors as JSON lines on stderr
  quiet   only the names: one address or one written file on each line; no hints or warnings
  Data goes to stdout. Hints, warnings and errors go to stderr. In the text of human and agent
  output, a backslash is written \\\\, a tab \\t, a line break \\n and a carriage return \\r, so
  that each block takes one line.

Fonts:
  The pages are Word's pages only with the target's fonts. foffice adds the fonts of each
  --fonts folder first, then those of the system's font folders, with their subfolders; links
  to folders are not followed. Then it adds the open fonts where the folders lack them, which
  draw Arial, Arial Narrow, Arial Black, Times New Roman, Calibri, Cambria, Cambria Math, Aptos,
  Aptos Display, Courier New, Georgia, Segoe UI and Comic Sans MS with their widths, and the symbol
  fonts with their widths and other symbols. Each font that
  the document asks for and another font draws gives a warning (font-substituted), and so does
  each font file that does not load.

Exit codes:
  0   success
  1   pages-differ: foffice diff found a page that changed, was added or was removed
  2   usage: an unknown option or a wrong value, such as a page range, an address or a key
      of the configuration
  3   input-unreadable: the input file cannot be read
  4   not-docx: the file is not a DOCX package, or its content cannot be laid out
  5   no-fonts: no font file was found in the font folders, in a build without the open fonts
  6   font-folder: a folder of --fonts cannot be read
  7   output-exists: an output file exists, and --force is not given
  8   output-unwritable: an output file or folder cannot be written
  9   page-out-of-range: --pages names a page past the last page
  10  address-not-found: --at names a block that the body does not have
  11  render: the PDF file or a page image cannot be made
  12  target: the target's profile or font environment does not read, a fault of foffice
  13  edit-list: the edit list is not JSON, or an entry of it is not an edit
  14  edit-not-made: an edit does not fit the file, or the edited file does not open in F-Office

Configuration:
  The configuration is the setup of Word's machine that changes its pages: the target, the
  printer, the time zone, the separators of numbers and the fonts. Each value comes from the
  target's profile unless --target, the --config file or a --set changes it, in that order;
  foffice config prints each value and where it comes from, and foffice config --help lists
  the keys.

Examples:
  foffice convert report.docx --to pdf --outdir out
  foffice convert report.docx --to pdf --set printer.dots_per_inch=1200
  foffice convert report.docx --to png --pages 2-3 --dpi 96
  foffice read report.docx
  foffice read report.docx --at t2 --format json
  foffice read report.docx --part word/document.xml --at 'w:body/w:p[3]'
  foffice edit report.docx edits.json --out report-2.docx
  foffice diff report.docx report-2.docx --pages 2-3
  foffice config --config my-office.toml
  foffice skill --outdir .agents/skills";

/// The text after the help of `foffice convert`.
const CONVERT_AFTER_HELP: &str = "\
A PDF file holds every page, and its name is the input's name with .pdf unless --out names the
file. Page images are PNG files, one for each page, named NAME-N.png with the page's number from
1, padded with zeros to the digits of the last page. No file is written when one of them exists,
unless --force.

Examples:
  foffice convert report.docx --to pdf --outdir out
  foffice convert report.docx --to pdf --out out/report.pdf
  foffice convert report.docx --to png --pages 3
  foffice convert report.docx --to png --pages 2-4 --dpi 150 --outdir pages --force";

/// The text after the help of `foffice read`.
const READ_AFTER_HELP: &str = "\
Each line is a paragraph or a table of the body, in the order of the document, with its address,
its kind, the pages that its lines lie on, its paragraph style and its text. The paragraphs of a
table's cells follow the table. Tabs show as \\t and line breaks as \\n; a field that Word
computes, such as the page number, shows as {PAGE} or {NUMPAGES}, a note's reference as
{FOOTNOTE} or {ENDNOTE}, and a picture or a drawing as {PICTURE}, {OBJECT} or {DRAWING}.
Headers, footers, notes and text boxes are not listed yet.

With --part, --at is the path of an element in that part, as a raw edit names it, and read
prints the element's XML as the part holds it, which a raw edit can take as its expect.

Examples:
  foffice read report.docx
  foffice read report.docx --at p12
  foffice read report.docx --at t2/r4 --format agent
  foffice read report.docx --format json --fonts fonts --no-system-fonts
  foffice read report.docx --part word/styles.xml --at \"w:style[@w:styleId='Heading1']\"";

/// The text after the help of `foffice edit`.
const EDIT_AFTER_HELP: &str = "\
The edit list is a JSON list of edits, made all or none: when one edit fails, nothing is
written. Each address names the file as it was before the list, so addresses do not move.

The named edits change the block of the body at an address, as foffice read prints it:
  {\"op\": \"replace\", \"at\": \"p12\", \"find\": \"30 days\", \"with\": \"45 days\"}
  {\"op\": \"insert-after\", \"at\": \"p12\", \"text\": \"A new paragraph.\"}
  {\"op\": \"insert-before\", \"at\": \"t2\", \"text\": \"Table 2\", \"style\": \"Caption\"}
  {\"op\": \"delete\", \"at\": \"t2/r4\"}
  {\"op\": \"style\", \"at\": \"p3\", \"style\": \"heading 1\"}
  {\"op\": \"set-text\", \"at\": \"t2/r4/c3\", \"text\": \"45\"}
  {\"op\": \"insert-row-after\", \"at\": \"t2/r4\", \"cells\": [\"Total\", \"45\"]}
  {\"op\": \"comment\", \"at\": \"p12\", \"find\": \"30 days\", \"text\": \"Check this.\"}
  {\"op\": \"insert-image-after\", \"at\": \"p4\", \"image\": \"chart.png\", \"alt\": \"Sales\", \"width\": \"12cm\"}
  replace  replaces text that the paragraph holds once, also text across runs; a match across
           a tab, a break, a field code or an equation, or across the edge of a hyperlink, a
           content control or a field, is an error, and the text of an equation, which foffice
           read shows too, takes no replace
  insert-before, insert-after
           add a paragraph of the text: next to a paragraph, with its properties without its
           section break, or with the next style of its style; next to a table, with none; the
           edit's style, an ID or a name, comes first
  delete   removes a paragraph, a table or a row; a paragraph that holds one end of a bookmark,
           comment or permission range whose other end is elsewhere is an error
  style    gives a paragraph a style by its ID or its name
  set-text replaces all the text of a paragraph, with the formatting of its first run, or of a
           cell, which keeps one paragraph with the properties of its first paragraph
  insert-row-before, insert-row-after
           add a row with the properties of the row and of each of its cells, and the texts of
           cells, the first cells first; a new cell continues a vertical merge that goes on
           past it
  comment  adds a comment around the paragraph's content, or around the text find, which
           follows the rules of replace; the author is the edit's author, else --author
  insert-image-before, insert-image-after
           add a paragraph, as an insert does, with one PNG or JPEG picture; image is the
           file's path, read from the current folder, and its format comes from its first
           bytes; alt describes it; width and height are lengths such as 12cm, 4in or 200pt,
           and the other keeps the aspect; with neither, the picture takes its own size at its
           resolution, or 96 pixels per inch, made smaller to the width of the text column
A file with tracked changes takes no named edit. After named edits, the new file must have the
text blocks that they make, or nothing is written.

The raw edit replaces the XML of one element of any XML part:
  {\"op\": \"xml\", \"part\": \"word/document.xml\", \"at\": \"w:body/w:p[3]\", \"expect\": \"...\", \"xml\": \"...\"}
  part     the part's name, such as word/document.xml or word/styles.xml
  at       the path of the element: steps below the part's root element, each a name with an
           optional [N], from 1 among the siblings of that name only, or [@prefix:name='value'];
           the prefixes are those that the root element declares
  expect   the element as the edit expects it; foffice read FILE --part PART --at PATH prints
           it. It must equal the element by namespace: names by their URI, attributes in any
           order, text exactly
  xml      the new XML: one element, several, or none to delete the element; each prefix must
           be declared at the element's place or in the new XML
Two edits of one element, or of an element and an element in it, are an error.

After the edits, foffice lays out the new file and prints the pages whose display list changed,
the pages added and removed, and each new warning. When the new file does not open in F-Office,
nothing is written. --out is written through a temporary file and a rename, and --dry-run makes
the same checks without writing.

Examples:
  foffice read report.docx --part word/document.xml --at 'w:body/w:p[3]'
  foffice edit report.docx edits.json --dry-run
  foffice edit report.docx edits.json --out report-2.docx
  foffice edit report.docx - --out report.docx --force < edits.json";

/// The text after the help of `foffice diff`.
const DIFF_AFTER_HELP: &str = "\
diff lays out both files for one target with the same fonts and pairs their pages by number. A
page changed when its display list differs; the pages past the last page of the shorter file
were added or removed. --pages takes the pages by their numbers in both files.

For each changed page, both pages are drawn at --dpi, and every pixel whose color differs is a
change. A region holds the changes less than 1/6 in apart, with a margin of 1/12 in; regions
whose margins meet are joined. Its box is in points from the page's top left corner. Each
region has an image at twice --dpi, NAME-diff-pN-rM.png with the name of the second file: the
region of the first file on the left and of the second on the right, with the ink that only the
first file draws in red and the ink that only the second draws in green. A run draws at most
--max-regions images and lists the regions past it without one, with the next command for
their pages. An insert moves the lines after it, so its region goes on to the end of the page.

The exit code is 0 when no compared page differs and 1 when one does, as diff(1) gives it;
errors have their own codes from 2.

Examples:
  foffice diff report.docx report-2.docx
  foffice diff report.docx report-2.docx --pages 3 --outdir diff --dpi 150
  foffice diff report.docx report-2.docx --format quiet --max-regions 0";

/// The text after the help of `foffice config`.
const CONFIG_AFTER_HELP: &str = "\
The keys:
  target                  the target whose pages to reproduce, one of those that --target takes
  printer.dots_per_inch   the resolution of the printer that Word lays out for, the same across
                          and down: Word's places move onto that printer's grid; --dpi is the
                          resolution of page images only
  printer.page_offset     the PDF writer's page offset on that printer: none; without it, the
                          target's printer has the target's offset, and another printer none
  zone_minutes            the time zone of Word's machine, in minutes east of UTC, such as 480
                          for UTC+8 or -300 for UTC-5
  number_separators       the decimal and the group separator of the machine's numbers, such
                          as .,
  fonts.installed.FAMILY  true when Word's machine has the family, as Word has the family of a
                          face that a document carries; false when it lacks the family
  fonts.use.FAMILY        the family that draws FAMILY where this computer has no face of
                          FAMILY, before the fonts that can replace FAMILY

Each value comes from the target's profile, then --target, then the --config file, then each
--set in order: a later one wins, key by key. A --config file is TOML with these keys, such as
printer.dots_per_inch = 1200 or [fonts.installed] with \"Comic Sans MS\" = true, and holds at
most 64 KiB. The VALUE of --set reads as a TOML value, else as a text; a family with a space
takes quotes in the key, such as --set 'fonts.installed.\"Comic Sans MS\"=true'.

Each line shows the key, the value and where the value comes from, and, for a value that
another layer changed, the target profile's value.

Examples:
  foffice config
  foffice config --set printer.dots_per_inch=1200 --set zone_minutes=-300
  foffice config --config my-office.toml --format json";

/// The text after the help of `foffice skill`.
const SKILL_AFTER_HELP: &str = "\
The skill is a SKILL.md file for agents that load skills from a folder, made from the commands
of this foffice: each command with its usage, its arguments and its options, its notes and
examples, then the addresses, the output, the fonts and the exit codes. It always agrees with
the binary that prints it, so make it again after an update.

Examples:
  foffice skill
  foffice skill --outdir .agents/skills
  foffice skill --outdir .claude/skills --force";

/// `foffice`: Word's pages and text of a DOCX file, for agents and people.
#[derive(Debug, Parser)]
#[command(
    name = "foffice",
    version,
    about = "Converts DOCX files to PDF files or page images with Word's pages, prints their \
             text with addresses, edits them, and shows where two files' pages differ.",
    after_help = MAIN_AFTER_HELP,
    propagate_version = true
)]
pub(crate) struct Cli {
    /// The command.
    #[command(subcommand)]
    pub(crate) command: Command,
    /// The output: human, agent, json or quiet. Without it, agent when the environment shows
    /// an agent, and human otherwise.
    #[arg(long, value_enum, global = true)]
    format: Option<Format>,
    /// The product whose pages to reproduce, when the --config file and --set name none.
    /// Without any of them, the default target.
    #[arg(long, global = true, value_name = "ID", value_parser = target_parser())]
    pub(crate) target: Option<Target>,
    /// A configuration file in TOML, with the keys that foffice config --help lists. Its values
    /// change those of the target's profile and of --target.
    #[arg(long = "config", global = true, value_name = "FILE")]
    pub(crate) config: Option<PathBuf>,
    /// One key of the configuration and its value, such as `printer.dots_per_inch=1200`, over the
    /// target's profile, --target and the --config file. Give it more than once for more keys; a
    /// later one wins.
    #[arg(long = "set", global = true, value_name = "KEY=VALUE")]
    pub(crate) set: Vec<String>,
    /// A folder of font files to add before the system's font folders, with its subfolders.
    /// Give it more than once for more folders, in the order of their choice.
    #[arg(long = "fonts", global = true, value_name = "DIR")]
    pub(crate) fonts: Vec<PathBuf>,
    /// Add only the fonts of the --fonts folders, not those of the system.
    #[arg(long, global = true)]
    pub(crate) no_system_fonts: bool,
}

impl Cli {
    /// The output format: the one that `--format` chooses, else agent output when an agent runs
    /// the command, else human output.
    pub(crate) fn format(&self, environment: &Environment) -> Format {
        self.format.unwrap_or(if environment.agent {
            Format::Agent
        } else {
            Format::Human
        })
    }
}

/// A command of `foffice`.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Converts a DOCX file to a PDF file, or to a PNG image for each page.
    #[command(after_help = CONVERT_AFTER_HELP)]
    Convert(ConvertArgs),
    /// Prints the paragraphs and tables of the body with their addresses, pages, styles and
    /// text, or the XML of one element of a part.
    #[command(after_help = READ_AFTER_HELP)]
    Read(ReadArgs),
    /// Makes the edits of an edit list, all or none, and prints the pages that changed.
    #[command(after_help = EDIT_AFTER_HELP)]
    Edit(EditArgs),
    /// Prints the pages that differ between two DOCX files, and draws an image of each changed
    /// region of a changed page.
    #[command(after_help = DIFF_AFTER_HELP)]
    Diff(DiffArgs),
    /// Prints each value of the configuration, with where it comes from: the target's profile,
    /// --target, the --config file or a --set.
    #[command(after_help = CONFIG_AFTER_HELP)]
    Config,
    /// Prints the skill of foffice for agents, made from its commands, or writes it into a
    /// folder of skills.
    #[command(after_help = SKILL_AFTER_HELP)]
    Skill(SkillArgs),
}

/// The arguments of `foffice skill`.
#[derive(Debug, Args)]
pub(crate) struct SkillArgs {
    /// The folder of skills, such as .agents/skills or .claude/skills, to write foffice/SKILL.md
    /// into. Without it, the skill goes to stdout.
    #[arg(long, value_name = "DIR")]
    pub(crate) outdir: Option<PathBuf>,
    /// Overwrite foffice/SKILL.md when it exists.
    #[arg(long, requires = "outdir")]
    pub(crate) force: bool,
}

/// The arguments of `foffice diff`.
#[derive(Debug, Args)]
pub(crate) struct DiffArgs {
    /// The DOCX file before.
    pub(crate) before: PathBuf,
    /// The DOCX file after.
    pub(crate) after: PathBuf,
    /// The pages to compare, one page or a range from 1, such as 3 or 2-4, by their numbers in
    /// both files. Without it, every page.
    #[arg(long, value_name = "PAGES")]
    pub(crate) pages: Option<PageRange>,
    /// The folder of the region images, which is made when it does not exist.
    #[arg(long, value_name = "DIR", default_value = ".")]
    pub(crate) outdir: PathBuf,
    /// The resolution at which the pages are compared, in pixels per inch. The region images
    /// have twice it.
    #[arg(long, value_name = "DPI", default_value = "96")]
    pub(crate) dpi: NonZeroU32,
    /// The most region images that one run draws; the regions past it are listed without an
    /// image. 0 draws none.
    #[arg(long, value_name = "N", default_value_t = 20)]
    pub(crate) max_regions: usize,
    /// Overwrite region images that exist.
    #[arg(long)]
    pub(crate) force: bool,
}

/// The arguments of `foffice edit`.
#[derive(Debug, Args)]
pub(crate) struct EditArgs {
    /// The DOCX file.
    pub(crate) file: PathBuf,
    /// The edit list: a JSON file, or - for stdin.
    pub(crate) edits: PathBuf,
    /// The edited DOCX file to write.
    #[arg(long, value_name = "OUT", required_unless_present = "dry_run")]
    pub(crate) out: Option<PathBuf>,
    /// Make the edits and the checks, and write nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Overwrite --out when it exists.
    #[arg(long)]
    pub(crate) force: bool,
    /// The author of each comment of the list that names none.
    #[arg(long, value_name = "NAME")]
    pub(crate) author: Option<String>,
}

/// The arguments of `foffice convert`.
#[derive(Debug, Args)]
pub(crate) struct ConvertArgs {
    /// The DOCX file.
    pub(crate) file: PathBuf,
    /// What to write: a PDF file or PNG page images.
    #[arg(long, value_enum)]
    pub(crate) to: OutputKind,
    /// The folder of the output files, which is made when it does not exist.
    #[arg(long, value_name = "DIR", default_value = ".")]
    pub(crate) outdir: PathBuf,
    /// The PDF file to write directly, instead of NAME.pdf in --outdir. Valid only with --to pdf.
    #[arg(long, value_name = "FILE", conflicts_with = "outdir")]
    pub(crate) out: Option<PathBuf>,
    /// The pages of the page images, one page or a range from 1, such as 3 or 2-4. Without it,
    /// every page.
    #[arg(long, value_name = "PAGES")]
    pub(crate) pages: Option<PageRange>,
    /// The resolution of the page images, in pixels per inch.
    #[arg(long, value_name = "DPI", default_value = "96")]
    pub(crate) dpi: NonZeroU32,
    /// Overwrite output files that exist.
    #[arg(long)]
    pub(crate) force: bool,
}

/// What `foffice convert` writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum OutputKind {
    /// One PDF file of every page.
    Pdf,
    /// One PNG image for each page.
    Png,
}

/// The arguments of `foffice read`.
#[derive(Debug, Args)]
pub(crate) struct ReadArgs {
    /// The DOCX file.
    pub(crate) file: PathBuf,
    /// Print only the block at this address and the blocks in it, such as p12, t2 or t2/r4.
    /// With --part, the path of an element in that part, such as w:body/w:tbl/w:tr.
    #[arg(long, value_name = "ADDRESS")]
    pub(crate) at: Option<String>,
    /// Print the XML of the element at the path of --at in this part, such as word/styles.xml,
    /// as a raw edit's expect takes it.
    #[arg(long, value_name = "PART", requires = "at")]
    pub(crate) part: Option<String>,
}

/// What `foffice read --at` names: a block of the body, or, with `--part`, an element of a
/// part.
#[derive(Debug)]
pub(crate) enum ReadAt {
    /// The block at an address and the blocks in it.
    Block(Address),
    /// The element at a path of a part.
    Element {
        /// The part.
        part: String,
        /// The path.
        path: f_office::edit::Path,
    },
}

impl ReadArgs {
    /// What `--at` and `--part` name, read once.
    ///
    /// # Errors
    ///
    /// A usage failure when `--at` is not an address, or with `--part` not a path.
    pub(crate) fn at(&self) -> Result<Option<ReadAt>, Failure> {
        let Some(at) = &self.at else {
            return Ok(None);
        };
        let usage = |error: &dyn fmt::Display| {
            Failure::new(ErrorKind::Usage, format!("--at {at}: {error}"))
        };
        Ok(Some(match &self.part {
            Some(part) => ReadAt::Element {
                part: part.clone(),
                path: at.parse().map_err(|error| usage(&error))?,
            },
            None => ReadAt::Block(at.parse().map_err(|error| usage(&error))?),
        }))
    }
}

/// The parser of `--target`: the ID of one of the targets, which the help lists.
fn target_parser() -> impl clap::builder::TypedValueParser<Value = Target> {
    PossibleValuesParser::new(Target::all().map(|target| target.to_string()))
        .try_map(|id| Target::from_str(&id))
}

/// The pages from `first` to `last`, each counted from 1, as `--pages` names them: `3` or
/// `2-4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PageRange {
    first: NonZeroUsize,
    last: NonZeroUsize,
}

impl PageRange {
    /// The first page, from 1.
    pub(crate) const fn first(self) -> NonZeroUsize {
        self.first
    }

    /// The last page, from 1.
    pub(crate) const fn last(self) -> NonZeroUsize {
        self.last
    }
}

/// Why a text does not read as a page range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PageRangeError(String);

impl fmt::Display for PageRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a page range: write one page or the first and the last page from 1, \
             such as 3 or 2-4",
            self.0
        )
    }
}

impl std::error::Error for PageRangeError {}

impl FromStr for PageRange {
    type Err = PageRangeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || PageRangeError(text.to_owned());
        let page = |part: &str| {
            if part.starts_with('0') || !part.bytes().all(|b| b.is_ascii_digit()) {
                return Err(bad());
            }
            part.parse::<NonZeroUsize>().map_err(|_| bad())
        };
        let (first, last) = text.split_once('-').unwrap_or((text, text));
        let (first, last) = (page(first)?, page(last)?);
        if first > last {
            return Err(bad());
        }
        Ok(Self { first, last })
    }
}

impl fmt::Display for PageRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.first == self.last {
            write!(f, "{}", self.first)
        } else {
            write!(f, "{}-{}", self.first, self.last)
        }
    }
}

/// Writes the help, the version or the usage error of a parse that did not give arguments, and
/// returns the exit code: 0 for the help and the version, which go to `stdout`, and the code of
/// [`ErrorKind::Usage`] for an error, which goes to `stderr`. When `json` is set, a usage error
/// is written as a JSON line matching [`crate::output::Out::error`].
pub(crate) fn report_parse_error(
    error: &clap::Error,
    json: bool,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    let text = error.render().to_string();
    if error.use_stderr() {
        if json {
            let line = serde_json::json!({
                "error": ErrorKind::Usage.name(),
                "code": ErrorKind::Usage.code(),
                "message": text.trim_end(),
            });
            let _ = writeln!(stderr, "{line}");
        } else {
            // A failed write to stderr leaves nothing else to tell.
            let _ = stderr.write_all(text.as_bytes());
        }
        ErrorKind::Usage.code()
    } else {
        let _ = stdout.write_all(text.as_bytes());
        0
    }
}

/// Whether raw command-line arguments ask for `--format json` before argument parsing succeeds.
pub(crate) fn wants_json(args: &[std::ffi::OsString]) -> bool {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(text) = arg.to_str() else {
            continue;
        };
        if text == "--" {
            break;
        }
        if text == "--format=json" {
            return true;
        }
        if text == "--format" && iter.next().and_then(|next| next.to_str()) == Some("json") {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests;
