// codechi:test rit
use super::detect_aspnet::detect_aspnet;
use ::resolve_base::context::MemoryContext;

// Fork csharp.ts:20-69.
#[test]
fn zut_detect_aspnet_reads_projects_entry_points_and_sources() {
    let rows: [(&str, &[(&str, &str)], bool); 10] = [
        ("web csproj", &[("src/App/App.csproj", "<PackageReference Include=\"Microsoft.AspNetCore.Components.Web\" />")], true),
        ("plain csproj", &[("src/Lib/Lib.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />")], false),
        ("root Program.cs", &[("Program.cs", "var app = WebApplication.Create(args);")], true),
        ("console Program.cs", &[("Program.cs", "Console.WriteLine(1);")], false),
        ("root Startup.cs", &[("Startup.cs", "")], true),
        ("feature-folder controller", &[("Features/Orders/OrdersController.cs", "[ApiController]\nclass OrdersController {}")], true),
        ("nested Program.cs", &[("src/Web/Program.cs", "builder.Services.AddControllers(); app.MapControllers();")], true),
        ("endpoint group", &[("src/Endpoints/TodoItems.cs", "class TodoItems : IEndpointGroup {}")], true),
        ("attribute outside a scanned file", &[("src/Models/User.cs", "[HttpGet]")], false),
        ("attribute word continues", &[("src/HomeController.cs", "[Routes]")], false),
    ];
    for (label, files, expected) in rows {
        let mut ctx = MemoryContext::default();
        for (path, text) in files {
            ctx.add_file(path, text);
        }
        assert_eq!(detect_aspnet(&ctx), expected, "{label}");
    }
}
