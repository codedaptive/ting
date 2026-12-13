//! C# member calls through their receivers (fork matchMethodCall, name-matcher.ts:24374-25546) over a real index:
//! the files on disk under a root, extracted into a temp-folder store and resolved by `resolve_store_references`
//! (`support::store_index`). A chained receiver (`Guard.Against`) is guessed by the method's name, a field's declared
//! type decides its call, and a receiver of a C# built-in type reaches only an extension method.

use crate::support::store_index::store_index;

/// The call edges out of methods in `from` that reach a method named `method`: the target's qualified name, its
/// confidence and how it was resolved.
fn calls_to(files: &[(&str, &str)], from: &str, method: &str) -> Vec<(String, f64, String)> {
    let index = store_index(files, false, 10_000);
    let node = |id: &str| index.nodes.iter().find(|n| n.id == id);
    index
        .edges
        .iter()
        .filter(|e| node(&e.source).is_some_and(|n| n.file_path == from))
        .filter_map(|e| {
            let target = node(&e.target).filter(|n| n.name == method)?;
            let metadata = e.metadata.as_ref()?;
            Some((
                target.qualified_name.clone(),
                metadata.get("confidence").and_then(|v| v.as_f64())?,
                metadata.get("resolvedBy").and_then(|v| v.as_str())?.to_owned(),
            ))
        })
        .collect()
}

const GUARD: &str = "namespace Ardalis.GuardClauses\n{\n    public interface IGuardClause\n    {\n    }\n\n    public class Guard : IGuardClause\n    {\n        public static IGuardClause Against { get; } = new Guard();\n\n        private Guard() { }\n    }\n}\n";

const GUARD_EXTENSIONS: &str = "namespace Ardalis.GuardClauses\n{\n    public static partial class GuardClauseExtensions\n    {\n        public static string NullOrWhiteSpace(this IGuardClause guardClause, string input, string parameterName)\n        {\n            return input;\n        }\n    }\n}\n";

const GUARD_TESTS: &str = "using Ardalis.GuardClauses;\n\nnamespace Ardalis.GuardClauses.UnitTests\n{\n    public class GuardAgainstNullOrWhiteSpace\n    {\n        public void Rejects(string x)\n        {\n            Guard.Against.NullOrWhiteSpace(x, \"x\");\n        }\n    }\n}\n";

const USER: &str = "namespace Text\n{\n    public class User\n    {\n        public string Run()\n        {\n            string s = \"a\";\n            return s.Trim2();\n        }\n    }\n}\n";

pub(crate) const CASES: &[crate::Case] = &[
    // Fork :25314-25436: `Guard.Against.NullOrWhiteSpace(x)` takes the one method of the name, an extension on
    // `IGuardClause`: 0.7, instance-method.
    ("rit_a_chained_receiver_reaches_the_one_extension_method_of_the_name", || {
        let files = [
            ("src/Guard.cs", GUARD),
            ("src/GuardAgainstNullExtensions.cs", GUARD_EXTENSIONS),
            ("test/GuardAgainstNullOrWhiteSpace.cs", GUARD_TESTS),
        ];
        assert_eq!(
            calls_to(&files, "test/GuardAgainstNullOrWhiteSpace.cs", "NullOrWhiteSpace"),
            [("Ardalis.GuardClauses::GuardClauseExtensions::NullOrWhiteSpace".to_owned(), 0.7, "instance-method".to_owned())]
        );
    }),
    // Fork :24560-24900: a field `private readonly ToastService _sut` types `_sut.ShowInfo("m")`: 0.9, instance-method.
    ("rit_a_field_of_a_project_type_decides_its_call", || {
        let files = [
            ("src/ToastService.cs", "namespace Blazored.Toast\n{\n    public class ToastService\n    {\n        public void ShowInfo(string message)\n        {\n        }\n    }\n}\n"),
            ("test/ToastServiceTests.cs", "namespace Blazored.Toast.Tests\n{\n    public class ToastServiceTests\n    {\n        private readonly ToastService _sut;\n\n        public void ShowsInfo()\n        {\n            _sut.ShowInfo(\"m\");\n        }\n    }\n}\n"),
        ];
        assert_eq!(
            calls_to(&files, "test/ToastServiceTests.cs", "ShowInfo"),
            [("Blazored.Toast::ToastService::ShowInfo".to_owned(), 0.9, "instance-method".to_owned())]
        );
    }),
    // Fork :24833 and :25340: a local of the built-in `string` type reaches only an extension method: a lone instance
    // method of the name gets no edge, an extension `Trim2(this string s)` gets the lone guess (0.7).
    ("rit_a_built_in_typed_local_reaches_only_an_extension_method", || {
        let instance = [
            ("src/Cleaner.cs", "namespace Text\n{\n    public class Cleaner\n    {\n        public string Trim2()\n        {\n            return \"\";\n        }\n    }\n}\n"),
            ("src/User.cs", USER),
        ];
        assert_eq!(calls_to(&instance, "src/User.cs", "Trim2"), []);
        let extension = [
            ("src/StringExtensions.cs", "namespace Text\n{\n    public static class StringExtensions\n    {\n        public static string Trim2(this string s)\n        {\n            return s;\n        }\n    }\n}\n"),
            ("src/User.cs", USER),
        ];
        assert_eq!(
            calls_to(&extension, "src/User.cs", "Trim2"),
            [("Text::StringExtensions::Trim2".to_owned(), 0.7, "instance-method".to_owned())]
        );
    }),
];
