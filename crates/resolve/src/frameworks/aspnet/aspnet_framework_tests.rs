// codechi:test zit
use super::aspnet_framework::AspnetFramework;
use crate::frameworks::FrameworkResolver;
use ::shared::Language;

// Fork csharp.ts:13-18: extraction and detection read C#; resolution reads C# and Razor.
#[test]
fn zut_aspnet_framework_names_its_languages() {
    assert_eq!(AspnetFramework.name(), "aspnet");
    assert_eq!(AspnetFramework.languages(), Some(&[Language::Csharp][..]));
    assert_eq!(AspnetFramework.resolve_languages(), Some(&[Language::Csharp, Language::Razor][..]));
}
