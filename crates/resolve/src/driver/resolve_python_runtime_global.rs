use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::module_scope::{
    python_line_bindings, python_member_lines, python_statement_starts, PythonBinding,
};
use ::resolve_base::python::text::PYTHON_IDENTIFIER;
use ::resolve_base::types::{AlsoTarget, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

use crate::python::builtins::PYTHON_BUILT_IN_TYPES;

const BUILT_INS_BESIDE_TYPES: &str = "
    abs aiter all anext any ascii bin breakpoint callable chr classmethod compile complex delattr dir divmod
    enumerate eval exec filter format getattr globals hasattr hash help hex id input isinstance issubclass iter
    len locals map max memoryview min next oct open ord pow print property range repr reversed round setattr
    slice sorted staticmethod sum type vars zip
    False None True NotImplemented Ellipsis copyright credits exit license quit
    ArithmeticError AssertionError AttributeError BaseException BaseExceptionGroup BlockingIOError
    BrokenPipeError BufferError BytesWarning ChildProcessError ConnectionAbortedError ConnectionError
    ConnectionRefusedError ConnectionResetError DeprecationWarning EOFError EncodingWarning EnvironmentError
    Exception ExceptionGroup FileExistsError FileNotFoundError FloatingPointError FutureWarning GeneratorExit
    IOError ImportError ImportWarning IndentationError IndexError InterruptedError IsADirectoryError KeyError
    KeyboardInterrupt LookupError MemoryError ModuleNotFoundError NameError NotADirectoryError
    NotImplementedError OSError OverflowError PendingDeprecationWarning PermissionError ProcessLookupError
    PythonFinalizationError RecursionError ReferenceError ResourceWarning RuntimeError RuntimeWarning
    StopAsyncIteration StopIteration SyntaxError SyntaxWarning SystemError SystemExit TabError TimeoutError
    TypeError UnboundLocalError UnicodeDecodeError UnicodeEncodeError UnicodeError UnicodeTranslateError
    UnicodeWarning UserWarning ValueError Warning WindowsError ZeroDivisionError";

pub(super) fn resolve_python_runtime_global(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Python || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let (name, function) = r.reference_name.split_once('.')?;
    let identifier = |text: &str| PYTHON_IDENTIFIER.as_ref().is_some_and(|re| re.is_match(text));
    if !identifier(name) || !identifier(function) || matches!(name, "self" | "cls") || is_built_in(name) {
        return None;
    }
    ctx.read_file(&r.file_path)?;
    (!file_binds(name, &r.file_path, ctx)).then(|| every_file_named_function(function, r, ctx))
}

fn is_built_in(name: &str) -> bool {
    (name.starts_with("__") && name.ends_with("__"))
        || PYTHON_BUILT_IN_TYPES.contains(&name)
        || BUILT_INS_BESIDE_TYPES.split_ascii_whitespace().any(|built_in| built_in == name)
}

fn file_binds(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    let declared = ctx.get_nodes_in_file(file_path).iter().any(|n| match n.kind {
        NodeKind::Class => n.name == name,
        NodeKind::Function => n.name == name || takes_parameter(n, name),
        NodeKind::Method => takes_parameter(n, name),
        _ => false,
    });
    if declared {
        return true;
    }
    let lines = python_member_lines(file_path, ctx);
    let statements = python_statement_starts(file_path, ctx);
    (0..lines.len())
        .flat_map(|i| python_line_bindings(&lines, i, &statements, name))
        .any(|binding| match binding {
            PythonBinding::Global => false,
            PythonBinding::Assign { value, .. } => !value.is_empty(),
            PythonBinding::Import { .. } | PythonBinding::Other => true,
        })
}

fn takes_parameter(function: &Node, name: &str) -> bool {
    function.signature.as_deref().is_some_and(|signature| {
        strip_comments_for_regex(signature, CommentLang::Python)
            .split(['(', ','])
            .filter_map(|part| part.trim_start().trim_start_matches('*').split([':', '=', ')']).next())
            .any(|parameter| parameter.trim() == name)
    })
}

fn every_file_named_function(
    function: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let file_name = format!("{function}.py");
    let mut found: Vec<Node> = ctx
        .get_nodes_by_name(function)
        .into_iter()
        .filter(|n| {
            n.language == Language::Python
                && n.kind == NodeKind::Function
                && n.file_path.rsplit('/').next() == Some(file_name.as_str())
                && is_module_level(n, ctx)
        })
        .collect();
    found.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    found.dedup_by(|a, b| a.id == b.id);
    let mut ids = found.into_iter().map(|n| n.id);
    let mut answer = ResolvedRef::new(r, &ids.next()?, 0.7, ResolvedBy::InstanceMethod);
    answer.by_name = true;
    answer.also_targets = ids
        .map(|target_node_id| AlsoTarget { target_node_id, metadata: None })
        .collect();
    Some(answer)
}

fn is_module_level(function: &Node, ctx: &dyn ResolutionContext) -> bool {
    !ctx.get_nodes_in_file(&function.file_path).iter().any(|n| {
        matches!(n.kind, NodeKind::Class | NodeKind::Function | NodeKind::Method)
            && n.start_line < function.start_line
            && n.end_line >= function.start_line
    })
}
