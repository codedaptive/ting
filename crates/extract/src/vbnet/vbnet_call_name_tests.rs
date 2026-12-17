// codechi:test rit
use super::test_support::{first_of_kind, with_tree};
use super::vbnet_call_name;
use ::extract_base::tree_sitter::WalkSource;

/// The callee name of the one call statement `call` in a method body, under an optional `With` block expression.
fn name_of(call: &str, with: Option<&str>) -> Option<String> {
    let body = match with {
        Some(expression) => format!("        With {expression}\n            {call}\n        End With\n"),
        None => format!("        {call}\n"),
    };
    let source = format!("Class C\n    Sub M()\n{body}    End Sub\nEnd Class\n");
    let mut out = None;
    with_tree(&source, |root| {
        let statement = first_of_kind(root, "expression_statement");
        out = vbnet_call_name(statement.named_child(0).unwrap(), &WalkSource::utf8(&source));
    });
    out
}

#[test]
fn zut_bare_and_index_shaped_calls_name_the_identifier() {
    assert_eq!(name_of("Validate()", None).as_deref(), Some("Validate"));
    assert_eq!(name_of("Validate(description)", None).as_deref(), Some("Validate"));
    assert_eq!(name_of("Convert(Of Integer)(x)", None).as_deref(), Some("Convert"));
}

#[test]
fn zut_a_simple_receiver_qualifies_the_member() {
    assert_eq!(name_of("_lines.Add(description)", None).as_deref(), Some("_lines.Add"));
    assert_eq!(name_of("Helpers.Twice(21)", None).as_deref(), Some("Helpers.Twice"));
}

#[test]
fn zut_self_and_complex_receivers_leave_the_member() {
    assert_eq!(name_of("Me.Refresh()", None).as_deref(), Some("Refresh"));
    assert_eq!(name_of("me.Refresh()", None).as_deref(), Some("Refresh"));
    assert_eq!(name_of("Me._h.Reset()", None).as_deref(), Some("Reset"));
}

#[test]
fn zut_a_with_member_call_is_read_through_its_block() {
    assert_eq!(name_of(".Run()", Some("x")).as_deref(), Some("x.Run"));
    assert_eq!(name_of(".Run()", Some("Me._h")).as_deref(), Some("Me._h.Run"));
    assert_eq!(name_of(".Run()", Some("DirectCast(o, Holder)")).as_deref(), Some("{Holder}.Run"));
    assert_eq!(name_of(".Run()", Some("Me")).as_deref(), Some("Run"));
}

#[test]
fn zut_a_with_member_call_through_dotnet_or_no_path_names_nothing() {
    assert_eq!(name_of(".Run()", Some("System.Console")), None);
    assert_eq!(name_of(".Run()", Some("Items(0)")), None);
}

#[test]
fn zut_a_chained_callee_names_nothing() {
    assert_eq!(name_of("GetItems()(0)", None), None);
}
