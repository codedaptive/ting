use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::python::module_scope::{
    python_line_bindings, python_member_lines, python_statement_starts, PythonBinding,
};

pub(crate) fn python_annotation_rebound(
    head: &str,
    path: &str,
    before_text: &str,
    ctx: &dyn ResolutionContext,
) -> bool {
    let imports = |source: &dyn ResolutionContext| {
        let lines = python_member_lines(path, source);
        let starts = python_statement_starts(path, source);
        let mut bindings = Vec::new();
        for (index, (line, &start)) in lines.iter().zip(&starts).enumerate() {
            if !start || !line.contains("import") {
                continue;
            }
            if !matches!(line.split_whitespace().next(), Some("from" | "import")) {
                continue;
            }
            bindings.extend(
                python_line_bindings(&lines, index, &starts, head)
                    .into_iter()
                    .filter(|binding| matches!(binding, PythonBinding::Import { .. } | PythonBinding::Other)),
            );
        }
        bindings
    };
    if ctx.read_file(path).is_none() {
        return true;
    }
    let mut before = MemoryContext::default();
    before.add_file(path, before_text);
    imports(&before) != imports(ctx)
}
