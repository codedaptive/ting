//! `infer_local_receiver_reading`: a receiver's type, read from its declaration, with the line that supplied it and
//! the type as written there.

use resolve_receiver_patterns::cfml_receiver_matcher;
use resolve_receiver_patterns::csharp_receiver_matcher;
use resolve_receiver_patterns::dart_receiver_matcher;
use resolve_receiver_patterns::enclosing_scope_start_line;
use resolve_receiver_patterns::go_receiver_matcher;
use resolve_receiver_patterns::js_receiver_matcher;
use resolve_receiver_patterns::lua_receiver_matcher;
use resolve_receiver_patterns::normalize_inferred_type_name;
use resolve_receiver_patterns::objc_receiver_matcher;
use resolve_receiver_patterns::pascal_local_receiver_reading;
use resolve_receiver_patterns::php_receiver_matcher;
use resolve_receiver_patterns::python_receiver_matcher;
use resolve_receiver_patterns::ruby_receiver_matcher;
use resolve_receiver_patterns::rust_receiver_matcher;
use resolve_receiver_patterns::swift_receiver_matcher;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// Skip lines over 10,000 units to bound regex work on generated statements. Rust, Python, the JS family,
/// Objective-C, CFML, Dart, Lua, Luau, Go, PHP, C# and Ruby count UTF-16 units, matching the fork's source strings (`line.length`,
/// name-matcher.ts:23621); Swift counts bytes.
const MAX_LINE: usize = 10_000;

/// Swift, Rust, Python, TypeScript, JavaScript, TSX, JSX, Objective-C, CFML, CFScript, Dart, Lua, Luau, Go, Pascal,
/// PHP, C# and Ruby (fork `inferLocalReceiverType`'s pattern scan); other languages answer `None`. Pascal bounds its scan by
/// the calling routine's header and nested routines, so it reads through `pascal_local_receiver_reading`
/// (name-matcher.ts:23596-23631, :23706-23709). The answer is the normalized type, the
/// 1-based line that declares it and the capture as that line writes it (the fork's `lastRaw`, name-matcher.ts:
/// 23613-23631: Go's `chi.Mux` says which package declares `Mux`).
/// Scans nearest line first, bounded by the enclosing function (to line one outside any), and then in the language's
/// pattern order. A CFML receiver in a scope (`variables.svc`, `local.svc`) is scanned as its bare name
/// (`cfml_scan_receiver`); a component-scoped one (`variables.`, `this.`) is scanned from line one and, when nothing
/// above the call declares it, on down to the end of the file (fork name-matcher.ts:23592-23594, :23718-23727): a
/// pseudoconstructor's assignment or a `property` may sit below the calling function. A PHP `$this->prop` receiver
/// is read by `php_property_type` instead, through `infer_local_receiver_type`. Every pattern writes the receiver
/// out, so the fork's line prefilter (a substring test for PHP, name-matcher.ts:23606-23617) drops no line a pattern
/// would match and is not needed.
pub fn infer_local_receiver_reading(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<(String, usize, String)> {
    if r.language == Language::Pascal {
        return pascal_local_receiver_reading(receiver, r, ctx);
    }
    let (receiver, component_scoped) = cfml_scan_receiver(receiver, r.language);
    let declares: Box<dyn Fn(&str) -> Vec<String>> = match r.language {
        Language::Swift => Box::new(swift_receiver_matcher(receiver)?),
        Language::Rust => Box::new(rust_receiver_matcher(receiver)?),
        Language::Python => Box::new(python_receiver_matcher(receiver)?),
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx => {
            Box::new(js_receiver_matcher(receiver)?)
        }
        Language::Objc => Box::new(objc_receiver_matcher(receiver)?),
        Language::Cfml | Language::Cfscript => Box::new(cfml_receiver_matcher(receiver)?),
        Language::Dart => Box::new(dart_receiver_matcher(receiver)?),
        Language::Lua | Language::Luau => Box::new(lua_receiver_matcher(receiver)?),
        Language::Go => Box::new(go_receiver_matcher(receiver)?),
        Language::Php => Box::new(php_receiver_matcher(receiver)?),
        Language::Csharp => Box::new(csharp_receiver_matcher(receiver)?),
        Language::Ruby => Box::new(ruby_receiver_matcher(receiver)?),
        _ => return None,
    };
    let lines = file_lines(ctx, &r.file_path)?;
    let call = usize::try_from(r.line.max(1))
        .ok()?
        .saturating_sub(1)
        .min(lines.len().checked_sub(1)?);
    let start = if component_scoped {
        0
    } else {
        usize::try_from(enclosing_scope_start_line(r, ctx).max(1))
            .ok()?
            .saturating_sub(1)
            .min(call)
    };
    let declared = |index: usize, line: &String| {
        let fits = match r.language {
            Language::Swift => line.len() <= MAX_LINE,
            _ => line.encode_utf16().take(MAX_LINE + 1).count() <= MAX_LINE,
        };
        if line.is_empty() || !fits {
            return None;
        }
        declares(line)
            .into_iter()
            .find_map(|raw| normalize_inferred_type_name(&raw).map(|name| (name, index + 1, raw)))
    };
    let below = if component_scoped { &lines[call + 1..] } else { &[] };
    lines[start..=call]
        .iter()
        .enumerate()
        .rev()
        .find_map(|(offset, line)| declared(start + offset, line))
        .or_else(|| {
            below
                .iter()
                .enumerate()
                .find_map(|(offset, line)| declared(call + 1 + offset, line))
        })
}

/// The name a receiver's declaration binds, and whether it is component-scoped (fork name-matcher.ts:23485-23502): a
/// CFML receiver `variables.x`, `this.x`, `local.x` or `arguments.x` (scope case aside) binds `x`, and the first two
/// name a component field; any other receiver binds itself.
fn cfml_scan_receiver(receiver: &str, language: Language) -> (&str, bool) {
    if !matches!(language, Language::Cfml | Language::Cfscript) {
        return (receiver, false);
    }
    match receiver.split_once('.') {
        Some((scope, bare)) if !bare.is_empty() => {
            let component = ["variables", "this"].iter().any(|s| scope.eq_ignore_ascii_case(s));
            let local = ["local", "arguments"].iter().any(|s| scope.eq_ignore_ascii_case(s));
            if component || local {
                (bare, component)
            } else {
                (receiver, false)
            }
        }
        _ => (receiver, false),
    }
}
