// codechi:test zut
use super::go_file_imports;

fn mappings(text: &str) -> Vec<(String, String)> {
    go_file_imports(text).into_iter().map(|i| (i.local_name, i.source)).collect()
}

#[test]
fn singles_blocks_aliases_dot_blank_and_comments() {
    // Fork import-resolver.ts:2331-2362.
    let text = "package main\nimport \"fmt\" // printing\nimport (\n alias \"example.com/one\"\n . \"example.com/dotpkg\"\n _ \"example.com/side\"\n // misleading\n \"example.com/two\"\n)\n";
    assert_eq!(mappings(text), vec![("fmt".into(), "fmt".into()), ("alias".into(), "example.com/one".into()), ("dotpkg".into(), "example.com/dotpkg".into()), ("_".into(), "example.com/side".into()), ("two".into(), "example.com/two".into())]);
}

#[test]
fn stops_at_each_top_level_declaration_but_not_at_a_block_comment() {
    // Fork import-resolver.ts:2381-2387.
    for decl in ["func f() {}", "type T int", "var x int", "const x = 1"] {
        let text = format!("/*\nfunc fake()\n*/\nimport \"fmt\"\n{decl}\nimport \"example.com/late\"\n");
        assert_eq!(mappings(&text), vec![("fmt".into(), "fmt".into())]);
    }
}

#[test]
fn assumed_names_follow_all_spec_names_in_order() {
    // Fork import-resolver.ts:2363-2374,2396-2402.
    let text = "import (\n \"go.yaml.in/yaml/v3\"\n \"github.com/mattn/go-sqlite3\"\n \"gopkg.in/yaml.v3\"\n)";
    assert_eq!(mappings(text), vec![("v3".into(), "go.yaml.in/yaml/v3".into()), ("go-sqlite3".into(), "github.com/mattn/go-sqlite3".into()), ("yaml.v3".into(), "gopkg.in/yaml.v3".into()), ("sqlite3".into(), "github.com/mattn/go-sqlite3".into())]);
}

#[test]
fn each_unambiguous_assumed_name_is_added() {
    // Fork import-resolver.ts:2365-2373,2396-2402.
    for (path, last, assumed) in [("go.yaml.in/yaml/v3", "v3", "yaml"), ("github.com/mattn/go-sqlite3", "go-sqlite3", "sqlite3"), ("gopkg.in/yaml.v3", "yaml.v3", "yaml")] {
        assert_eq!(mappings(&format!("import \"{path}\"")), vec![(last.into(), path.into()), (assumed.into(), path.into())]);
    }
}

#[test]
fn explicit_alias_claims_name_before_unaliased_import() {
    // Fork import-resolver.ts:2352-2362.
    assert_eq!(mappings("import (\n \"github.com/cheggaaa/pb/v3\"\n v3 \"go.etcd.io/etcd/client/v3\"\n)"), vec![("v3".into(), "go.etcd.io/etcd/client/v3".into()), ("pb".into(), "github.com/cheggaaa/pb/v3".into())]);
}
