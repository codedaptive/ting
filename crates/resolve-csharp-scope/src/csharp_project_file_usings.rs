//! `csharp_project_file_usings`: the usings a `.csproj` or `.props` file declares.

use std::sync::LazyLock;

use regex::Regex;

/// Fork `CSHARP_IMPLICIT_USINGS` (`name-matcher.ts:8137-8139`): what `<ImplicitUsings>enable</ImplicitUsings>` imports
/// into every file (Microsoft.NET.Sdk).
const CSHARP_IMPLICIT_USINGS: [&str; 7] = [
    "System",
    "System.Collections.Generic",
    "System.IO",
    "System.Linq",
    "System.Net.Http",
    "System.Threading",
    "System.Threading.Tasks",
];

// Fork `name-matcher.ts:8037`; `8107`, its `(?![^>]*\bStatic\s*=\s*"true")` read off the captured rest of the tag
// instead (`[^>]*` there is that whole rest); and `8109`. JavaScript's ASCII `\w` and `\b` written as such. A compile
// error finds nothing.
static STATIC_USING: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r#"(?i)<Using\s+Include\s*=\s*"([A-Za-z0-9_.]+)"[^>]*(?-u:\b)Static\s*=\s*"true""#)
});
static USING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"(?i)<Using\s+Include\s*=\s*"([A-Za-z0-9_.]+)"([^>]*)>"#));
static STATIC: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"(?i)(?-u:\b)Static\s*=\s*"true""#));
static IMPLICIT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?i)<ImplicitUsings>\s*(?:enable|true)\s*</ImplicitUsings>"));

/// The `<Using Include="X" … />` names of a project file's `text`. With `statics`, the ones marked `Static="true"` (the
/// types of `csharpProjectStaticUsings`, `name-matcher.ts:8037`); without, the others, then the SDK's implicit
/// namespaces when the file turns them on (`csharpProjectUsings`, `8107-8111`).
pub(crate) fn csharp_project_file_usings(text: &str, statics: bool) -> Vec<String> {
    let (Ok(static_using), Ok(using), Ok(is_static), Ok(implicit)) = (&*STATIC_USING, &*USING, &*STATIC, &*IMPLICIT)
    else {
        return Vec::new();
    };
    if statics {
        return static_using.captures_iter(text).filter_map(|c| Some(c.get(1)?.as_str().to_owned())).collect();
    }
    let mut found: Vec<String> = using
        .captures_iter(text)
        .filter(|c| !c.get(2).is_some_and(|rest| is_static.is_match(rest.as_str())))
        .filter_map(|c| Some(c.get(1)?.as_str().to_owned()))
        .collect();
    if implicit.is_match(text) {
        found.extend(CSHARP_IMPLICIT_USINGS.map(str::to_owned));
    }
    found
}
