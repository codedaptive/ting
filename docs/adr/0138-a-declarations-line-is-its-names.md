# 0138. A declaration's line is its name's, and operator functions are not listed

- Date of the decision: 2026-12-18
- Decided by: the designer, keeping Coord-extract's two picks (#28549) while Bob was away. Rule 72 says that a
  change to what the crate answers is a change to the rule, so the rule now states both answers. Ting 1.1.4 item 11.

## What changed in the spec

- **Rule 72, `declarations`.**
  - Each declaration's line is the line its name is on. Before, the rule said only "its line".
  - A new sentence: an operator function, such as Swift's `func ==`, has no name a runner gives a test and is never
    listed.

## Why

- **The two lines can differ.** A declaration can put its `fn` or `func` keyword and its name on different lines.
  A caller looks up a declaration by its name, and Ting gives a definition at its name (rule 57, `definition`).
- **Runners name tests by identifier.** Cargo and Swift name a test by its function's identifier. No runner names
  a test by an operator, so listing operator functions would answer for names that no caller gives.

## Choices the designer made

- **The rule says what the crate answers.** Jin links the crate, and rule 72 is its contract. A later change to
  either answer shows as a change to the rule.
- **The operator line is narrow on purpose.** It leaves out operators only. A quoted or raw identifier (Swift
  backticks, Rust `r#`) is still an identifier, and the rule does not say how one is matched.
