// codechi:test rit
use super::razor_usings::razor_usings;
use ::resolve_base::context::MemoryContext;

// Fork index.ts:3909-3927: the file's own lines, then each `_Imports.razor` from its folder up to the root, each
// namespace once; `@using static` counts and a mid-line `@using` does not; an alias line gives its alias's name, as
// the fork's pattern reads it.
#[test]
fn zut_razor_usings_reads_the_file_then_each_imports_up_to_the_root() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Pages/Admin/Users.razor", "@using App.Admin\n  @using static App.Tools.Format\n<p>@using Not.This</p>\n@using Grid = App.Grid\n");
    ctx.add_file("App/Pages/Admin/_Imports.razor", "@using App.Admin\n@using App.Shared\n");
    ctx.add_file("App/_Imports.razor", "@using App.Models\n");
    ctx.add_file("_Imports.razor", "@using Root.Wide\n");
    ctx.add_file("Top.razor", "@using Top.Own\n");
    let rows: [(&str, &[&str]); 3] = [
        ("App/Pages/Admin/Users.razor", &["App.Admin", "App.Tools.Format", "Grid", "App.Shared", "App.Models", "Root.Wide"]),
        ("Top.razor", &["Top.Own", "Root.Wide"]),
        ("Missing/Page.razor", &["Root.Wide"]),
    ];
    for (path, expected) in rows {
        assert_eq!(razor_usings(path, &ctx), expected, "{path}");
    }
}
