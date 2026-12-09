use typst_lean::diag::{FileError, FileResult};
use typst_lean::foundations::{Bytes, Datetime, Duration};
use typst_lean::syntax::{FileId, Source};
use typst_lean::text::{Font, FontBook};
use typst_lean::utils::LazyHash;
use typst_lean::{Library, World};

pub(crate) struct MathWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    source: Source,
}

impl MathWorld {
    pub(crate) fn new(library: Library, book: FontBook, fonts: Vec<Font>, source: Source) -> Self {
        Self {
            library: LazyHash::new(library),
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
            Err(FileError::NotFound("typst-equations-egui".into()))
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
