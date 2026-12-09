use typst::LibraryExt;
use typst::syntax::Source;
use typst_layout::PagedDocument;
use typst_library::Library;
use typst_library::foundations::Bytes;
use typst_library::text::{Font, FontBook};

use crate::error::Error;
use crate::world::MathWorld;

/// The SVG for one formula plus the information the mesh converter needs.
#[cfg(all(feature = "svg-backend", any(not(feature = "frame-backend"), test)))]
pub(crate) struct SvgOutput {
    pub(crate) svg: String,
    /// Distance from the top of the SVG to the math baseline, in Typst points.
    pub(crate) baseline: f32,
}

pub(crate) struct Engine {
    library: Library,
    book: FontBook,
    fonts: Vec<Font>,
    families: Vec<String>,
}

impl Engine {
    pub(crate) fn new<I, F>(fonts: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = F>,
        F: AsRef<[u8]>,
    {
        let mut loaded = Vec::new();
        for data in fonts {
            let data = data.as_ref();
            if data.is_empty() {
                continue;
            }
            // `Bytes` borrows for `'static`, so copy caller-owned font data.
            // Fonts are only loaded once per renderer, so this is cheap
            // compared to the Typst compile itself.
            loaded.extend(Font::iter(Bytes::new(data.to_vec())));
        }
        if loaded.is_empty() {
            return Err(Error::Font("no usable fonts supplied".to_string()));
        }

        // The first font is the base math font. Further fonts are registered
        // with Typst as fallbacks in the order supplied.
        let mut families = Vec::new();
        for font in &loaded {
            let family = font.info().family.clone();
            if !families.contains(&family) {
                families.push(family);
            }
        }

        let book = FontBook::from_fonts(&loaded);
        Ok(Self {
            library: Library::default(),
            book,
            fonts: loaded,
            families,
        })
    }

    pub(crate) fn family(&self) -> &str {
        &self.families[0]
    }

    pub(crate) fn families(&self) -> &[String] {
        &self.families
    }

    /// Compile one equation and return its document plus baseline.
    pub(crate) fn compile(
        &self,
        math: &str,
        size_pt: f32,
        display: bool,
    ) -> Result<(PagedDocument, f32), Error> {
        let source = self.source(math, size_pt, display);
        let world = MathWorld::new(
            self.library.clone(),
            self.book.clone(),
            self.fonts.clone(),
            source,
        );
        let result = typst::compile::<PagedDocument>(&world);
        let document = result.output.map_err(|errors| {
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
        let baseline = page.frame.baseline().to_pt() as f32;
        Ok((document, baseline))
    }

    #[cfg(all(feature = "svg-backend", any(not(feature = "frame-backend"), test)))]
    pub(crate) fn svg(&self, math: &str, size_pt: f32, display: bool) -> Result<SvgOutput, Error> {
        let (document, baseline) = self.compile(math, size_pt, display)?;
        let page = document
            .pages()
            .first()
            .ok_or_else(|| Error::Compile("Typst produced no pages".to_string()))?;
        let svg = typst_svg::svg(page, &typst_svg::SvgOptions::default());
        Ok(SvgOutput { svg, baseline })
    }

    fn source(&self, math: &str, size_pt: f32, display: bool) -> Source {
        let fonts = self.font_list();
        #[cfg(feature = "chemformula")]
        let chemformula = crate::chemformula::prelude();
        #[cfg(not(feature = "chemformula"))]
        let chemformula = "";
        // Typst distinguishes block math from inline math by the whitespace
        // inside the dollar signs (and by `math.equation(block:)`). Keep both
        // in sync so `display: false` really uses inline style and baseline.
        let (style, equation) = if display {
            ("#set math.equation(block: true)\n", format!("$ {math} $"))
        } else {
            ("", format!("${math}$"))
        };
        Source::detached(format!(
            "#set page(width: auto, height: auto, margin: 0pt)\n\
             #set text(font: {fonts}, size: {size_pt}pt)\n\
             #show math.equation: set text(font: {fonts})\n\
             {chemformula}\
             {style}{equation}"
        ))
    }

    fn font_list(&self) -> String {
        if self.families.len() == 1 {
            typst_string(&self.families[0])
        } else {
            let families: Vec<String> = self.families.iter().map(|f| typst_string(f)).collect();
            format!("({})", families.join(", "))
        }
    }
}

/// Quote a string for Typst source.
fn typst_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}
