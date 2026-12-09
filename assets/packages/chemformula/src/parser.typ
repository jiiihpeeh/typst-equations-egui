// Thin wrappers around the Rust-side regex-free chemformula parser.
//
// The heavy scanning and string processing live in
// `vendor/typst-library/src/foundations/chemformula.rs` and are exposed only
// when the `chemformula` feature is enabled.

#let peek(arr: (), i) = {
  if i >= arr.len() or i < 0 {
    return (type: "None", expr: "@")
  } else {
    arr.at(i)
  }
}

#let EOT = "@"

#let parsing-chem(chem) = chem-parse-chem(chem)

#let position-chem(chem, mode: "Inline") = chem-position-chem(chem, mode)

#let parsing-reaction(chem, mode: "Inline") = chem-parse-reaction(chem, mode)

#let parse-arrow(txt) = chem-parse-arrow(txt)

#let char-replace(s, chars, replacement) = chem-char-replace(s, chars, replacement)

#let char-remove(s, chars) = chem-char-replace(s, chars, "")

#let trim-chars(s, chars, repeat: true) = chem-trim-chars(s, chars, repeat)

#let trim-substring(s, needle, repeat: true) = chem-trim-substring(s, needle, repeat)

#let quote-elements(s) = chem-quote-elements(s)

#let clean-digits(expr, mode: "Inline") = chem-clean-digits(expr, mode)
