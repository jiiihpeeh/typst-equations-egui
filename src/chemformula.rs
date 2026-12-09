//! Embedded chemformula prelude.
//!
//! The upstream package is a pure-Typst library. We vendor a modified copy and
//! prepend its definitions to the generated equation source so users can call
//! `ch(...)` directly without package loading or network access.
//!
//! The package's regex-based parser and string helpers have been replaced by
//! the native Rust functions in `vendor/typst-library/src/foundations/
//! chemformula.rs` (mirrored in the lean crate tree).
//!
//! The package is MIT licensed; see
//! `assets/packages/chemformula/LICENSE`, `MODIFICATIONS.md` and its README.

use std::sync::OnceLock;

/// Remove the internal package import, accepting both LF and CRLF checkouts.
fn strip_parser_import(source: &str) -> &str {
    source
        .strip_prefix("#import \"parser.typ\": *\r\n")
        .or_else(|| source.strip_prefix("#import \"parser.typ\": *\n"))
        .unwrap_or(source)
}

/// Concatenated `parser.typ` + `chemformula.typ` source.
///
/// The package's internal `#import "parser.typ": *` is removed because both
/// files are concatenated into one detached source.
pub(crate) fn prelude() -> &'static str {
    static PRELUDE: OnceLock<String> = OnceLock::new();
    PRELUDE
        .get_or_init(|| {
            let parser = include_str!("../assets/packages/chemformula/src/parser.typ");
            let formula = include_str!("../assets/packages/chemformula/src/chemformula.typ");
            let formula = strip_parser_import(formula);

            let mut out = String::with_capacity(parser.len() + formula.len() + 2);
            out.push_str(parser);
            out.push('\n');
            out.push_str(formula);
            out.push('\n');
            out
        })
        .as_str()
}

#[cfg(test)]
mod tests {
    use super::strip_parser_import;

    #[test]
    fn strips_parser_import_with_lf_and_crlf() {
        let body = "#let ch = 1\n";
        assert_eq!(
            strip_parser_import(&format!("#import \"parser.typ\": *\n{body}")),
            body
        );
        assert_eq!(
            strip_parser_import(&format!("#import \"parser.typ\": *\r\n{body}")),
            body
        );
    }
}
