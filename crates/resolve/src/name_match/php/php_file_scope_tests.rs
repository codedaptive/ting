// codechi:test zit
//! A PHP file's namespace and imports (fork `name-matcher.ts:9275-9300`).

use super::php_file_scope::php_file_scope;
use super::php_fixture::project;

/// Each row: the file's text, then its namespace and its imports in order.
#[test]
fn namespace_and_imports_before_the_first_type() {
    let rows: [(&str, &str, &[(&str, &str)]); 6] = [
        (
            "<?php\nnamespace App\\Http;\nuse App\\Models\\User;\nuse \\Foo\\Bar as Baz;\nuse function App\\helper;\n\nclass C {\n    use SomeTrait;\n}\n",
            "App\\Http",
            &[("User", "App\\Models\\User"), ("Baz", "Foo\\Bar"), ("helper", "App\\helper")],
        ),
        (
            "<?php\nnamespace X;\nuse App\\Models\\{User, Post as Article};\nfinal class Y {}\n",
            "X",
            &[("User", "App\\Models\\User"), ("Article", "App\\Models\\Post")],
        ),
        (
            "<?php\nuse App\\{User};\nuse Other\\Thing;\nclass Z {}\n",
            "",
            &[("Thing", "Other\\Thing"), ("User", "App\\User")],
        ),
        ("<?php\nuse A\\User;\nuse B\\Thing;\nuse C\\User;\nclass Z {}\n", "", &[("User", "C\\User"), ("Thing", "B\\Thing")]),
        // A declaration at the very start leaves the whole text as the header, imports after it included.
        ("class Z {}\nuse A\\B;\n", "", &[("B", "A\\B")]),
        ("<?php\nnamespace Lib { }\nabstract readonly class K {}\nuse Late\\One;\n", "Lib", &[]),
    ];
    for (text, namespace, uses) in rows {
        let ctx = project(&[("f.php", text)], vec![]);
        let scope = php_file_scope("f.php", &ctx);
        let want: Vec<(String, String)> = uses.iter().map(|(a, f)| (a.to_string(), f.to_string())).collect();
        assert_eq!((scope.namespace.as_str(), scope.uses), (namespace, want), "{text}");
    }
    let missing = php_file_scope("none.php", &project(&[], vec![]));
    assert_eq!((missing.namespace.as_str(), missing.uses.len()), ("", 0));
}
