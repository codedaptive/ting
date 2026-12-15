# extract-xiu

## utf16_column
- The first byte of each line is column zero → tests/contracts/utf16_column.rs::utf16_column_counts_utf16_units_from_the_line_start
- ASCII and accented letters each count as one unit → tests/contracts/utf16_column.rs::utf16_column_counts_utf16_units_from_the_line_start
- An astral character counts as two units → tests/contracts/utf16_column.rs::utf16_column_counts_utf16_units_from_the_line_start
- The newline and end of input have the preceding text’s UTF-16 length → tests/contracts/utf16_column.rs::utf16_column_counts_utf16_units_from_the_line_start

## xiu_tree
- Rust input produces a source_file root → tests/contracts/xiu_tree.rs::xiu_tree_parses_rust_and_python_only
- Python input produces a module root → tests/contracts/xiu_tree.rs::xiu_tree_parses_rust_and_python_only
- An unsupported language gives no tree → tests/contracts/xiu_tree.rs::xiu_tree_parses_rust_and_python_only
