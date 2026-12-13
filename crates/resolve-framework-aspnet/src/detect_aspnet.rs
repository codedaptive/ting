//! Whether a project uses ASP.NET (fork 4fdda779 src/resolution/frameworks/csharp.ts:20-69).

use ::resolve_base_model::context::ResolutionContext;
use regex::Regex;
use std::sync::LazyLock;

/// What an ASP.NET `.csproj` holds (csharp.ts:26-30).
const PROJECT_MARKERS: &[&str] = &["Microsoft.AspNetCore", "Microsoft.NET.Sdk.Web", "System.Web.Mvc"];
/// What a root `Program.cs` holds (csharp.ts:37-41).
const PROGRAM_MARKERS: &[&str] = &["WebApplication", "CreateHostBuilder", "UseStartup"];
/// What a controller, entry point or endpoint-group source holds besides `SOURCE_ATTRIBUTE` (csharp.ts:62-65).
const SOURCE_MARKERS: &[&str] = &[
    "ControllerBase",
    ": Controller",
    "MapControllers",
    "WebApplication",
    "Microsoft.AspNetCore",
    "IEndpointGroup",
    "EndpointGroupBase",
    "RouteGroupBuilder",
];

/// The sources scanned (csharp.ts:58): a `*Controller.cs`, `*Program.cs`, `*Startup.cs`, `*Endpoint(s).cs` or
/// `*Extensions.cs` file, or any `.cs` file directly in an `Endpoints/` folder.
static SOURCE_FILE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?:Controller|Program|Startup|Endpoints?|Extensions)\.cs$|(?:^|/)Endpoints/[^/]+\.cs$")
});

/// An ASP.NET attribute in a source (csharp.ts:61).
static SOURCE_ATTRIBUTE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\[(?:ApiController|Route|Http(?:Get|Post|Put|Patch|Delete))(?-u:\b)"));

/// An indexed `.csproj` naming ASP.NET; else a root `Program.cs` building a web host; else a root `Startup.cs`; else
/// an indexed controller, entry point or endpoint-group source carrying an ASP.NET attribute or marker, which covers
/// feature-folder apps and a `Program.cs` below the root.
pub(crate) fn detect_aspnet(ctx: &dyn ResolutionContext) -> bool {
    let holds = |text: Option<String>, markers: &[&str]| {
        text.is_some_and(|text| markers.iter().any(|marker| text.contains(marker)))
    };
    let files = ctx.get_all_files();
    if files.iter().filter(|f| f.ends_with(".csproj")).any(|f| holds(ctx.read_file(f), PROJECT_MARKERS)) {
        return true;
    }
    if holds(ctx.read_file("Program.cs"), PROGRAM_MARKERS) || ctx.file_exists("Startup.cs") {
        return true;
    }
    let (Ok(source_file), Ok(attribute)) = (SOURCE_FILE.as_ref(), SOURCE_ATTRIBUTE.as_ref()) else {
        return false;
    };
    files.iter().filter(|f| source_file.is_match(f)).any(|f| {
        ctx.read_file(f)
            .is_some_and(|text| attribute.is_match(&text) || SOURCE_MARKERS.iter().any(|m| text.contains(m)))
    })
}
