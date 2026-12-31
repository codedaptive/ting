// codechi:test zit
use super::{python_receiver_binding, PythonReceiverBinding};
use crate::context::MemoryContext;
use crate::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn binding(content: &str, receiver: &str, line: u32) -> PythonReceiverBinding {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", content);
    let mut function = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    function.end_line = content.lines().count() as u32;
    ctx.add_node(function);
    let r = uref("run", "ledger.append", EdgeKind::Calls.into(), "main.py", Language::Python, line);
    python_receiver_binding(receiver, &r, &ctx)
}

// Fork name-matcher.ts:766-777, 800-817, 824-840: the header is not split on semicolons.
#[test]
fn zut_stage3_inline_header_body_is_not_a_scope_statement() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", "from pkg import ledger\ndef run(): ledger = []; ledger.append(1)\n");
    let mut function = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 2);
    function.end_line = 2;
    ctx.add_node(function);
    let r = uref("run", "ledger.append", EdgeKind::Calls.into(), "main.py", Language::Python, 2);
    assert!(matches!(python_receiver_binding("ledger", &r, &ctx), PythonReceiverBinding::Module));
    assert!(matches!(binding("def run():\n    ledger = []; ledger.append(1)\n", "ledger", 2), PythonReceiverBinding::Local));
}

// Fork name-matcher.ts:800-817: differently bound local imports are ambiguous.
#[test]
fn zut_stage3_disagreeing_function_imports_are_local() {
    assert!(matches!(binding("def run():\n    from pkg import ledger\n    from other import ledger\n    ledger.append(1)\n", "ledger", 4), PythonReceiverBinding::Local));
    assert!(matches!(binding("def run():\n    from pkg import ledger\n    from pkg import ledger\n    ledger.append(1)\n", "ledger", 4), PythonReceiverBinding::Import { source, exported_name } if source == "pkg" && exported_name == "ledger"));
}

#[test]
fn zut_gap3_unbound_receiver_reads_module() {
    assert!(matches!(binding("def run():\n    ledger.append(1)\n", "ledger", 2), PythonReceiverBinding::Module));
}

#[test]
fn zut_gap3_parameter_receiver_is_local() {
    assert!(matches!(binding("def run(ledger):\n    ledger.append(1)\n", "ledger", 2), PythonReceiverBinding::Local));
}

#[test]
fn zut_gap3_assignment_receiver_is_local() {
    assert!(matches!(binding("def run():\n    ledger = []\n    ledger.append(1)\n", "ledger", 3), PythonReceiverBinding::Local));
}

#[test]
fn zut_gap3_global_receiver_reads_module() {
    assert!(matches!(binding("def run():\n    global ledger\n    ledger = x\n    ledger.append(1)\n", "ledger", 4), PythonReceiverBinding::Module));
}

#[test]
fn zut_gap3_local_from_import_records_source_and_export() {
    assert!(matches!(binding("def run():\n    from pkg import ledger as lg\n    lg.append(1)\n", "lg", 3), PythonReceiverBinding::Import { source, exported_name } if source == "pkg" && exported_name == "ledger"));
}

#[test]
fn zut_gap3_local_namespace_import_records_module() {
    assert!(matches!(binding("def run():\n    import pkg.ledger as lg\n    lg.append(1)\n", "lg", 3), PythonReceiverBinding::Namespace { module } if module == "pkg.ledger"));
}

#[test]
fn zut_gap3_for_with_except_and_nested_def_bind_locally() {
    for body in ["for ledger in xs:", "with open(p) as ledger:", "try:\n        pass\n    except E as ledger:", "def ledger():"] {
        let content = format!("def run():\n    {body}\n        pass\n    ledger.append(1)\n");
        let line = content.lines().count() as u32;
        assert!(matches!(binding(&content, "ledger", line), PythonReceiverBinding::Local), "{body}");
    }
}
