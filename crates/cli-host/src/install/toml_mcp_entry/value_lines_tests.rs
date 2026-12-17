// codechi:test zut
use super::value_lines::value_lines;

fn check(lines: &[&str], expected: &[bool]) {
    assert_eq!(value_lines(lines.iter().copied()), expected, "{lines:?}");
}

#[test]
fn zut_open_array_and_inline_table_continue_until_closed() {
    check(&["x = [", "  [\"a\"],", "]", "[a]"], &[false, true, true, false]);
    check(&["t = {", "[a]", "}", "y = 1"], &[false, true, true, false]);
    check(&["x = [[1], [", "2]]", "[a]"], &[false, true, false]);
}

#[test]
fn zut_closed_values_continue_nothing() {
    check(&["x = [1, 2]", "[a]"], &[false, false]);
    check(&["[a]", "[b]", "y = 1"], &[false, false, false]);
    check(&["  ", "# x = [", "[a]"], &[false, false, false]);
}

#[test]
fn zut_brackets_in_strings_and_comments_do_not_count() {
    check(&["x = \"[\"", "[a]"], &[false, false]);
    check(&["x = '['", "[a]"], &[false, false]);
    check(&["x = \"\\\"[\"", "[a]"], &[false, false]);
    check(&["x = 'a\\' # [", "[a]"], &[false, false]);
    check(&["x = 1 # [", "[a]"], &[false, false]);
    check(&["x = [\"]\",", "]", "[a]"], &[false, true, false]);
    check(&["x = [ # ]", "1]", "[a]"], &[false, true, false]);
}

#[test]
fn zut_multi_line_strings_continue_until_closed() {
    check(&["s = \"\"\"", "[a]", "\\\"\"\" still", "\"\"\"", "[b]"], &[false, true, true, true, false]);
    check(&["s = '''", "[a]", "'''", "[b]"], &[false, true, true, false]);
    check(&["s = '''a'''''", "[a]"], &[false, false]);
    check(&["s = \"\"\"a\"\"\"", "[a]"], &[false, false]);
    check(&["x = [\"\"\"", "]", "\"\"\"]", "[a]"], &[false, true, true, false]);
    check(&["s = \"\"", "[a]"], &[false, false]);
}
