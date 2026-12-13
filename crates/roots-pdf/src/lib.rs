//! Compiles the Roots Local Typst templates to PDF in-process.
//!
//! The same compiler (Typst 0.15.1) and the same font files are used in tests
//! and in the browser. Nothing is read from disk or fetched by the compiler: the
//! template, the report data, and the fonts handed in are its only inputs.

use std::sync::OnceLock;
use typst::{
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime, Duration},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
    Library, LibraryExt, World,
};
use typst_layout::PagedDocument;

/// The font files the templates use, copied unchanged into `fonts/`: Figtree
/// from its upstream release, DejaVu Sans Mono from `typst-assets` 0.15.1.
/// The web app serves the same files from its own origin.
///
/// The templates set Figtree for text and DejaVu Sans Mono for code.
pub const FONT_FILES: &[&str] = &[
    "Figtree-Regular.ttf",
    "Figtree-Medium.ttf",
    "Figtree-SemiBold.ttf",
    "Figtree-Bold.ttf",
    "Figtree-ExtraBold.ttf",
    "DejaVuSansMono.ttf",
    "DejaVuSansMono-Bold.ttf",
    "DejaVuSansMono-Oblique.ttf",
    "DejaVuSansMono-BoldOblique.ttf",
];

const REPORT: &str = include_str!("../../../report/report.typ");
const PASS: &str = include_str!("../../../report/pass.typ");

/// Fonts loaded once and shared by every compilation.
pub struct Fonts {
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
}

impl Fonts {
    /// Parses font files. Invalid data is skipped.
    pub fn new(files: impl IntoIterator<Item = Vec<u8>>) -> Self {
        let fonts: Vec<Font> = files
            .into_iter()
            .flat_map(|data| Font::iter(Bytes::new(data)))
            .collect();
        Self {
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
        }
    }

    /// The fonts in `fonts/` listed in [`FONT_FILES`], embedded at build time.
    #[cfg(feature = "bundled-fonts")]
    pub fn bundled() -> &'static Self {
        macro_rules! embed {
            ($($name:literal),*) => {
                [$(include_bytes!(concat!("../../../fonts/", $name)).as_slice()),*]
            };
        }
        static FONTS: OnceLock<Fonts> = OnceLock::new();
        FONTS.get_or_init(|| {
            Self::new(
                embed!(
                    "Figtree-Regular.ttf",
                    "Figtree-Medium.ttf",
                    "Figtree-SemiBold.ttf",
                    "Figtree-Bold.ttf",
                    "Figtree-ExtraBold.ttf",
                    "DejaVuSansMono.ttf",
                    "DejaVuSansMono-Bold.ttf",
                    "DejaVuSansMono-Oblique.ttf",
                    "DejaVuSansMono-BoldOblique.ttf"
                )
                .map(<[u8]>::to_vec),
            )
        })
    }

    pub fn len(&self) -> usize {
        self.fonts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }
}

fn library() -> &'static LazyHash<Library> {
    static LIBRARY: OnceLock<LazyHash<Library>> = OnceLock::new();
    LIBRARY.get_or_init(|| LazyHash::new(Library::default()))
}

fn file_id(name: &str) -> FileId {
    RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new(name).expect("valid built-in path"),
    )
    .intern()
}

struct ReportWorld<'a> {
    main: Source,
    data: Bytes,
    data_id: FileId,
    fonts: &'a Fonts,
}

impl World for ReportWorld<'_> {
    fn library(&self) -> &LazyHash<Library> {
        library()
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.fonts.book
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.data_id {
            Ok(self.data.clone())
        } else if id == self.main.id() {
            Ok(Bytes::from_string(self.main.clone()))
        } else {
            Err(FileError::AccessDenied)
        }
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.fonts.get(index).cloned()
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// Compiles the report (or the medicine pass when `pass` is set) from the
/// prepared `report.json` data.
pub fn render(pass: bool, data: Vec<u8>, fonts: &Fonts) -> Result<Vec<u8>, String> {
    let document = compile(pass, data, fonts)?;
    typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
        .map_err(|_| "Der Report konnte nicht gerendert werden.".into())
}

/// Page-flow problems of a laid-out report, for tests: a result unit whose
/// start and end lie on different pages, and a heading whose next unit or
/// heading starts on a later page. The template marks both with
/// `<layout-mark>` metadata ("head", "start", "start-split", "end"). A unit
/// too tall for one page is marked "start-split" and reported as such.
pub fn layout_problems(data: Vec<u8>, fonts: &Fonts) -> Result<Vec<String>, String> {
    use typst::foundations::{Label, Selector, Value};
    use typst::introspection::{Introspector, MetadataElem};
    use typst::utils::PicoStr;
    let document = compile(false, data, fonts)?;
    let introspector = document.introspector();
    let label = Label::new(PicoStr::intern("layout-mark")).ok_or("label")?;
    let marks: Vec<(String, usize, f64)> = introspector
        .query(&Selector::Label(label))
        .iter()
        .filter_map(|mark| {
            let kind = match &mark.to_packed::<MetadataElem>()?.value {
                Value::Str(text) => text.to_string(),
                _ => return None,
            };
            let position = introspector.position(mark.location()?)?;
            Some((kind, position.page.get(), position.point.y.to_mm()))
        })
        .collect();
    let mut problems = Vec::new();
    for pair in marks.windows(2) {
        let ((kind, page, y), (next, next_page, _)) = (&pair[0], &pair[1]);
        match (kind.as_str(), next.as_str()) {
            ("start", "end") if page != next_page => {
                problems.push(format!("unit split across pages {page}-{next_page}"))
            }
            ("start-split", _) => problems.push(format!("unit taller than a page on page {page}")),
            // A heading with less than 30 mm of the page body below it and the
            // next result or heading on a later page stands alone.
            ("head", "start" | "start-split" | "head") if page != next_page && *y > 249.0 => {
                problems.push(format!(
                    "heading alone at the end of page {page} ({y:.0} mm)"
                ))
            }
            _ => {}
        }
    }
    Ok(problems)
}

fn compile(pass: bool, data: Vec<u8>, fonts: &Fonts) -> Result<PagedDocument, String> {
    let template = if pass { PASS } else { REPORT };
    let world = ReportWorld {
        main: Source::new(file_id("/report.typ"), template.to_owned()),
        data: Bytes::new(data),
        data_id: file_id("/report.json"),
        fonts,
    };
    let document: PagedDocument = typst::compile(&world).output.map_err(|errors| {
        // Template errors show up in development builds; users get one plain sentence.
        #[cfg(debug_assertions)]
        for e in errors.iter() {
            eprintln!("typst: {} {:?} {:?}", e.message, e.hints, e.trace);
        }
        let _ = errors;
        "Der Report konnte nicht gerendert werden.".to_string()
    })?;
    Ok(document)
}
