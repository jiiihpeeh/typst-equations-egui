use typst::foundations::Bytes;
use typst::syntax::Source;
use typst::text::{Font, FontBook};
use typst::{Library, LibraryExt};
use typst_layout::PagedDocument;

use crate::error::Error;
use crate::world::MathWorld;

pub(crate) struct Engine {
    library: Library,
    book: FontBook,
    fonts: Vec<Font>,
    family: String,
}

impl Engine {
    pub(crate) fn new(fonts: impl IntoIterator<Item = &'static [u8]>) -> Result<Self, Error> {
        let mut loaded = Vec::new();
        for data in fonts {
            loaded.extend(Font::iter(Bytes::new(data)));
        }
        if loaded.is_empty() {
            return Err(Error::Font("no usable fonts supplied".to_string()));
        }

        // The first font is the base math font. This keeps the crate generic:
        // callers can supply STIX, New Computer Modern or another MATH font.
        let family = loaded[0].info().family.clone();
        let book = FontBook::from_fonts(&loaded);
        Ok(Self {
            library: Library::default(),
            book,
            fonts: loaded,
            family,
        })
    }

    pub(crate) fn family(&self) -> &str {
        &self.family
    }

    pub(crate) fn svg(&self, math: &str, size_pt: f32, display: bool) -> Result<String, Error> {
        let source = self.source(math, size_pt, display);
        let world = MathWorld::new(
            self.library.clone(),
            self.book.clone(),
            self.fonts.clone(),
            source,
        );
        let warned = typst::compile::<PagedDocument>(&world);
        let document = warned.output.map_err(|errors| {
            let messages: Vec<String> = errors
                .iter()
                .map(|diagnostic| diagnostic.message.to_string())
                .collect();
            if messages.is_empty() {
                Error::Compile("unknown Typst error".to_string())
            } else {
                Error::Compile(messages.join("; "))
            }
        })?;
        let page = document
            .pages()
            .first()
            .ok_or_else(|| Error::Compile("Typst produced no pages".to_string()))?;
        Ok(typst_svg::svg(page, &typst_svg::SvgOptions::default()))
    }

    fn source(&self, math: &str, size_pt: f32, display: bool) -> Source {
        let block = if display {
            "#set math.equation(block: true)\n"
        } else {
            ""
        };
        let family = self.family.replace('\\', "\\\\").replace('"', "\\\"");
        Source::detached(format!(
            "#set page(width: auto, height: auto, margin: 0pt)\n\
             #set text(font: \"{family}\", size: {size_pt}pt)\n\
             #show math.equation: set text(font: \"{family}\")\n\
             {block}$ {math} $"
        ))
    }
}
