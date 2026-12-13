use extract_base::tree_sitter::WalkSource;
use extract_terraform_expressions::{collect_references, provider_selection_from_expr, terraform_grammar};

/// Parses `source` and hands `f` the first named node of `kind` in pre-order.
fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&terraform_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}

fn names(source: &str) -> Vec<String> {
    with_first(source, "expression", |expr| {
        collect_references(expr, &WalkSource::utf8(source)).into_iter().map(|(_, name)| name).collect()
    })
}

#[test]
fn references_come_in_breadth_first_order() {
    // var.shallow sits two levels above var.deep, so the fork's queue reaches it first.
    assert_eq!(names("x = [[var.deep], var.shallow]\n"), ["var.shallow", "var.deep"]);
}

#[test]
fn function_arguments_conditionals_templates_and_for_expressions_are_scanned() {
    assert_eq!(names("x = merge(local.a, { k = data.t.n.id })\n"), ["local.a", "data.t.n"]);
    assert_eq!(names("x = var.on ? aws_x.a.id : aws_x.b.id\n"), ["var.on", "aws_x.a", "aws_x.b"]);
    assert_eq!(names("x = \"${local.prefix}-app\"\n"), ["local.prefix"]);
    assert_eq!(names("x = [for n in var.names : upper(n)]\n"), ["var.names"]);
}

#[test]
fn each_reference_is_positioned_on_its_variable_expression() {
    let source = "x = f(var.a)\n";
    let start = with_first(source, "expression", |expr| {
        collect_references(expr, &WalkSource::utf8(source)).into_iter().map(|(n, _)| n.start_byte()).collect::<Vec<_>>()
    });
    assert_eq!(start, [6]);
}

fn selection(source: &str) -> Option<String> {
    with_first(source, "expression", |expr| provider_selection_from_expr(expr, &WalkSource::utf8(source)))
}

#[test]
fn a_provider_name_or_a_name_and_alias_is_a_selection() {
    assert_eq!(selection("p = aws\n").as_deref(), Some("aws"));
    assert_eq!(selection("p = aws.east\n").as_deref(), Some("aws.east"));
    assert_eq!(selection("p = google-beta\n").as_deref(), Some("google-beta"));
}

#[test]
fn longer_chains_indexes_calls_conditionals_and_for_expressions_are_dynamic() {
    for source in [
        "p = var.x.y\n",
        "p = aws[0]\n",
        "p = aws.east[0]\n",
        "p = lookup(m, k)\n",
        "p = c ? aws.a : aws.b\n",
        "p = [for x in y : x]\n",
        "p = \"aws\"\n",
    ] {
        assert_eq!(selection(source), None, "{source}");
    }
}

#[test]
fn address_chains_ignore_indexes_splats_and_extra_attributes() {
    assert_eq!(
        names("x = [aws_x.y[0].z, aws_x.all[*].arn, aws_x.legacy.*.id, data.t[0].n, local.k.v, var.x.y]\n"),
        ["aws_x.y", "aws_x.all", "aws_x.legacy", "data.t.n", "local.k", "var.x"]
    );
    assert!(names("x = [data.t, var, local, module, upper, true, null]\n").is_empty());
}

#[test]
fn only_an_outputs_member_adds_a_remote_output_candidate() {
    assert_eq!(names("x = module.m.outputs.x\n"), ["module.m", "module.m:output.outputs", "module.m:remote-output.x"]);
    assert_eq!(names("x = module.m.value\n"), ["module.m", "module.m:output.value"]);
    assert_eq!(names("x = module.m\n"), ["module.m"]);
}
