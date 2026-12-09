#import "parser.typ": *

#let build-bond(
  length: 2.5em,
  n: 1,
  sep: 0.3em,
  baseline: 0.2em,
  stroke: 1pt,
  inset: (x: 0.1em),
  ..styles,
) = box(
  baseline: baseline,
  height: 1em,
  inset: inset,
  align(horizon, stack(
    dir: ttb,
    spacing: sep,
    ..(box(line(length: length, stroke: stroke, ..styles)),) * n,
  )),
)


#let recursive-parse(chem, mode: "Inline", skip: 0) = {
  let tokens = parsing-reaction(chem + EOT, mode: mode)
  let recursive-parse = recursive-parse.with(mode: mode)

  let peek = peek.with(arr: tokens)
  let positions = (:)
  let attach-mode = "r"
  let scripts = ("Superscript", "Subscript", "Above", "Below")

  let results = ("",)
  let _type = std.type
  for (i, toks) in tokens.enumerate() {
    if skip > 0 {
      skip -= 1
      continue
    }
    let (type, expr) = toks
    let out = if type in ("Digits", "None") {
      clean-digits(expr, mode: mode)
    } else if type == "Elem" {
      let braces = (
        "(": ")",
        "{": "}",
        "[": "]",
      )
      for (l, r) in braces.pairs() {
        if _type(expr) == str and expr.starts-with(l) and expr.ends-with(r) {
          let inner = trim-chars(expr, l + r, repeat: false)
          // Handle states of aggregation - make them upright
          let states-of-aggregation = ("s", "l", "g", "aq")
          if inner in states-of-aggregation {
            inner = "upright(" + inner + ")"
          } else {
            inner = recursive-parse(inner)
          }
          expr = (l, r).join(inner)
        }
      }
      quote-elements(expr)
    } else if type in scripts {
      let recursive-parse = recursive-parse.with(mode: "Scripts")

      // check if nothing is here.
      if positions.len() == 0 {
        // Start of a string, escaped from space -> attach to the right
        if i == 0 or peek(i - 1).type == "Space" {
          attach-mode = "l"
        } else {
          positions.inline = results.pop()
          attach-mode = "r"
        }
      }

      // put the current type
      positions.insert(type, expr)

      let next = peek(i + 1)
      if next.type in scripts {
        if not next.type in positions {
          continue
        }
      } else {
        // This will be executed once all of the scripts are collected
        // if `inline` is presented, then skip this step.
        if "inline" not in positions and next.type not in scripts {
          // If the next token is space, then look for another, if it is space, then this will attach to nothing, if it is not, the attachment will attach to them
          if next.type == "Space" and peek(i + 2).type not in scripts {
            positions.inline = recursive-parse(peek(i + 2).expr)
            skip = 2
          } else {
            positions.inline = "\"\""
          }
        }
      }

      let formats = (
        "Superscript": (pos: "t" + attach-mode, rem: "^;@ \t\n\r"),
        "Subscript": (pos: "b" + attach-mode, rem: "_;@ \t\n\r"),
        "Above": (pos: "t", rem: "^;@ \t\n\r"),
        "Below": (pos: "b", rem: "_;@ \t\n\r"),
      )

      let base = positions.remove("inline")
      let args = (:)

      for (mode, expr) in positions.pairs() {
        let (pos, rem) = formats.at(mode)
        expr = trim-chars(expr, rem)
        // stripping the parenthesis
        if expr.starts-with("(") and expr.ends-with(")") {
          expr = trim-chars(expr, "()", repeat: false)
        }
        expr = trim-chars(recursive-parse(trim-chars(expr, rem)), rem)
        args.insert(pos, expr)
      }
      (
        "#math.attach(math.limits($"
          + base
          + "$), "
          + {
            args.pairs().map(((k, v)) => k + ": $" + v + "$").join(", ") + ");"
          }
      )
      positions = (:)
    } else if type == "Space" {
      if peek(i - 1).type == "Digits" and peek(i + 1).type == "Elem" {
        if expr.len() > 1 { " space " } else { " thin " }
      } else if peek(i - 1).type in scripts {
        if expr.len() > 1 { " space " } else { "" }
      } else {
        if expr.len() > 1 { " space " } else { " " }
      }
    } else if type == "Symbol" {
      char-replace(char-remove(expr, "@;"), "*.", str(sym.dot))
    } else if type == "Arrow" {
      let arrow-toks = parse-arrow(expr)
      let args = ()
      let arrow = ""
      for atok in arrow-toks {
        if atok.type == "Args" { args.push(trim-chars(atok.expr, "[]")) } else {
          arrow = atok.expr.replace("<=>", sym.harpoons.rtlb)
        }
      }
      args = args.map(txt => "#$" + recursive-parse(txt) + "$")
      let above = args.at(0, default: none)
      let below = args.at(1, default: none)
      let size = "100% + 1em"
      if args.len() == 0 {
        size = "2em"
      }
      " stretch(" + arrow + ", size: #{" + size + "})"
      if above != none { "^(" + above + ")" }
      if below != none { "_(" + below + ")" }
    } else if type == "Gaseous" {
      char-remove(expr.replace("^", str(sym.arrow.t)), "@;")
    } else if type == "Precipitation" {
      char-remove(expr.replace("v", str(sym.arrow.b)), "@;")
    } else if type in ("SingleBond", "DoubleBond", "TripleBond") {
      if type == "SingleBond" {
        trim-chars(expr, "-") + "#_single-bond"
      } else if type == "DoubleBond" {
        trim-substring(expr, "==") + "#_double-bond"
      } else if type == "TripleBond" {
        trim-substring(expr, "~~") + "#_triple-bond"
      }
    } else if type == "Text" {
      expr
    } else if type == "Math" {
      expr.trim("$")
    } else {
      expr
    }
    results.push(out)
  }
  results.sum()
}

#let ch(
  chem,
  scope: (:),
  mode: "Inline",
  scale-paren: true,
  bond-length: 1em,
  bond-sep: 0.3em,
  bond-baseline: 0.15em,
  bond-styles: (:),
  bond-inset: 0.1em,
  bond-stroke: 1pt,
  alt: auto,
) = {
  if type(chem) == content {
    if chem.func() == raw {
      chem = chem.text
    } else if chem.func() == text {
      chem = chem.text
    }
  }
  let build-bond = build-bond.with(
    length: bond-length,
    baseline: bond-baseline,
    sep: bond-sep,
    inset: bond-inset,
    stroke: bond-stroke,
    ..bond-styles,
  )
  let result = eval(
    mode: "math",
    recursive-parse(chem, mode: mode),
    scope: (
      aq: $upright(a q)$,
      "_single-bond": build-bond(n: 1),
      "_double-bond": build-bond(n: 2),
      "_triple-bond": build-bond(n: 3),
    )
      + scope,
  )

  if alt == auto {
    alt = chem
  }

  if alt != none {
    math.equation(alt: alt, result.body)
  } else {
    result 
  }
}

#let ch = ch.with(scope: (ch: ch))