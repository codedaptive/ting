//! `is_rust_assoc_binding`: is a name a trait's associated type bound in the trait's arguments?

/// Whether `name`, at byte `column` of `line`, is a trait's associated type bound in that trait's arguments (the fork's
/// `isRustAssocBinding`): `Iterator<Item = &str>`, `Writable<M: 'static>`. It is followed by `=` (no `==`, `=>`) or a
/// lone `:`, and an unclosed `<` before it on the line, outside parentheses, says it is inside the arguments.
pub fn is_rust_assoc_binding(line: &str, column: usize, name: &str) -> bool {
    let b = line.as_bytes();
    if !line.get(column..).is_some_and(|rest| rest.starts_with(name)) {
        return false;
    }
    let after = line[column + name.len()..].trim_start();
    let binds = (after.starts_with('=') && !after.starts_with("==") && !after.starts_with("=>"))
        || (after.starts_with(':') && !after.starts_with("::"));
    if !binds {
        return false;
    }
    let (mut angles, mut parens) = (0u32, 0u32);
    for i in (0..column).rev() {
        match b[i] {
            b'>' if i == 0 || b[i - 1] != b'-' => angles += 1,
            b'<' if angles == 0 => return parens == 0,
            b'<' => angles -= 1,
            b')' => parens += 1,
            b'(' if parens == 0 => return false,
            b'(' => parens -= 1,
            b'{' | b'}' | b';' => return false,
            _ => {}
        }
    }
    false
}
