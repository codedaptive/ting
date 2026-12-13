//! Source and queries for the final hard-ceiling test. The file is 324 lines and ends in a newline, so the renderer's
//! `\n` split makes line 325 an empty terminal line. It holds a class whose method is named by 5000 ASCII letters on
//! line 2 (body statements on lines 3 to 11, closing brace on line 12), 300 blank lines, then `freshDelta`, whose marker
//! is line 323. Lines are 1-based. The blank gap exceeds even the central-file limit of 280 lines, ruling out the
//! whole-file render path so it cannot bypass the test's separated source spans.

/// The file the test indexes, relative to its repository root.
pub const PATH: &str = "src/cap.ts";

/// The held method's name: 5000 letters, so a back-reference that names it repeats 5000 characters.
pub fn held_name() -> String {
    "h".repeat(5000)
}

/// The first query: the held method, named through its class.
pub fn held_query(held: &str) -> String {
    format!("Holder.{held}")
}

/// The second query: the held method and the fresh function, padded with trailing spaces to 9900 UTF-16 units. Padding
/// is accepted as given (the input cap is 10000 units) and reaches the answer's query line.
pub fn capped_query(held: &str) -> String {
    let mut query = format!("{} freshDelta", held_query(held));
    query.push_str(&" ".repeat(9900 - query.len()));
    query
}

/// The fresh function's marker line and its number.
pub const FRESH_LINE: u64 = 323;
pub const FRESH_MARKER: &str = "  return input + 'fresh-delta-body';";

/// The 324-line file: the held method, the blank run, and the fresh function.
pub fn cap_source(held: &str) -> String {
    format!(
        "export class Holder {{\n  {held}(input: number): number {{\n{}    return input;\n  }}\n}}\n{}export function freshDelta(input: string): string {{\n{}  return input + 'fresh-delta-body';\n}}\n",
        "    input = input + 1;\n".repeat(8),
        "\n".repeat(300),
        "  input = input + 'delta';\n".repeat(8),
    )
}
