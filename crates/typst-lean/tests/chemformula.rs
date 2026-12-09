//! Proves that the lean crate tree can compile the embedded chemformula
//! prelude with the `minimal` and `chemformula` features enabled.

#![cfg(feature = "chemformula")]

use typst_layout::PagedDocument;
use typst_lean::diag::{FileError, FileResult};
use typst_lean::foundations::{Bytes, Datetime, Duration};
use typst_lean::syntax::{FileId, Source};
use typst_lean::text::{Font, FontBook};
use typst_lean::utils::LazyHash;
use typst_lean::{Library, LibraryExt, World};

const STIX: &[u8] = include_bytes!("../../../assets/STIXTwoMath-Regular.otf");

fn prelude() -> String {
    let parser = include_str!("../../../assets/packages/chemformula/src/parser.typ");
    let formula = include_str!("../../../assets/packages/chemformula/src/chemformula.typ");
    let formula = formula
        .strip_prefix("#import \"parser.typ\": *\r\n")
        .or_else(|| formula.strip_prefix("#import \"parser.typ\": *\n"))
        .unwrap_or(formula);
    format!("{parser}\n{formula}\n")
}

struct MathWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    source: Source,
}

impl MathWorld {
    fn new(source: Source) -> Self {
        let fonts: Vec<Font> = Font::iter(Bytes::new(STIX.to_vec())).collect();
        let book = FontBook::from_fonts(&fonts);
        Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(book),
            fonts,
            source,
        }
    }
}

impl World for MathWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.source.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.source.id() {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound("lean chemformula test".into()))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.source(id)
            .map(|source| Bytes::from_string(source.text().to_owned()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[test]
fn lean_compiles_chemformula() {
    let source = Source::detached(format!(
        "#set page(width: auto, height: auto, margin: 0pt)\n\
         #set text(font: \"STIX Two Math\", size: 24pt)\n\
         #show math.equation: set text(font: \"STIX Two Math\")\n\
         {}\
         $ ch(\"CO2 + C -> 2 CO\") $",
        prelude()
    ));
    let world = MathWorld::new(source);
    let document = typst_lean::compile::<PagedDocument>(&world)
        .output
        .expect("lean chemformula compile");
    let page = document.pages().first().expect("page");
    assert!(page.frame.width().to_pt() > 1.0);
    assert!(page.frame.height().to_pt() > 1.0);
    assert!(page.frame.items().next().is_some());
}
