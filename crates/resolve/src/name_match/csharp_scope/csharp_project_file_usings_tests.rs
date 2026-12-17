// codechi:test zut
//! The project-file usings of fork `name-matcher.ts:8037`, `8107-8111`.

use super::csharp_project_file_usings::csharp_project_file_usings;

const PROJECT: &str = r#"<Project Sdk="Microsoft.NET.Sdk">
  <ItemGroup>
    <Using Include="AutoMapper.Internal" />
    <using include="Shared.Helpers"></using>
    <Using Include="AutoMapper.Execution.ExpressionBuilder" Static="true" />
    <Using Include="Xunit.Assert" static = "TRUE"/>
  </ItemGroup>
</Project>"#;

#[test]
fn csharp_project_file_static_usings() {
    assert_eq!(
        csharp_project_file_usings(PROJECT, true),
        ["AutoMapper.Execution.ExpressionBuilder", "Xunit.Assert"]
    );
}

#[test]
fn csharp_project_file_namespace_usings() {
    assert_eq!(csharp_project_file_usings(PROJECT, false), ["AutoMapper.Internal", "Shared.Helpers"]);
}

#[test]
fn csharp_project_file_implicit_usings() {
    let text = "<PropertyGroup><ImplicitUsings> enable </ImplicitUsings></PropertyGroup><Using Include=\"Own\" />";
    assert_eq!(
        csharp_project_file_usings(text, false),
        [
            "Own",
            "System",
            "System.Collections.Generic",
            "System.IO",
            "System.Linq",
            "System.Net.Http",
            "System.Threading",
            "System.Threading.Tasks",
        ]
    );
    assert!(csharp_project_file_usings("<ImplicitUsings>disable</ImplicitUsings>", false).is_empty());
}
