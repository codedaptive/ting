//! `scala_package_objects`: what each Scala `package object` extends.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// `package object <name> extends <rest of the line, up to a brace>`.
static PACKAGE_OBJECT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)package\s+object\s+([0-9A-Za-z_$]+)\s+extends\s+([^{\n]+)").ok()
});
/// Type arguments, dropped from the clause.
static TYPE_ARGS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\[[^\]]*\]").ok());
/// The `with` between mixins.
static WITH: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)with(?-u:\b)").ok());

/// Every `package object` in the project's Scala files, by name, with the simple names it extends or mixes in
/// (fork `scalaPackageObjects`, `name-matcher.ts:7862-7877`): the graph holds no node for one, so its source is
/// read. `package object client4 extends SttpApi with Other[F]` gives `client4 → [SttpApi, Other]`; a name declared
/// in several files collects all their supertypes. Each file is read through `memo`; `ExactNameMemo::package_objects`
/// keeps the answer.
pub(crate) fn scala_package_objects(ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    let (Some(object_re), Some(args_re), Some(with_re)) =
        (PACKAGE_OBJECT.as_ref(), TYPE_ARGS.as_ref(), WITH.as_ref())
    else {
        return out;
    };
    for file in ctx.get_all_files().into_iter().filter(|f| f.ends_with(".scala")) {
        let Some(source) = memo.file(ctx, &file).filter(|f| f.text.contains("package object")) else {
            continue;
        };
        for m in object_re.captures_iter(&source.text) {
            let clause = args_re.replace_all(&m[2], "");
            let names = with_re.split(&clause).filter_map(|part| {
                let simple = part.trim().rsplit('.').next().unwrap_or_default();
                let simple = simple.split_once('(').map_or(simple, |(head, _)| head).trim();
                (!simple.is_empty()).then(|| simple.to_owned())
            });
            out.entry(m[1].to_owned()).or_default().extend(names);
        }
    }
    out
}
