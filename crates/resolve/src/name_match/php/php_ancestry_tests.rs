// codechi:test zit
//! Every type a PHP type set reaches (fork `name-matcher.ts:9248-9269`).

use super::php_ancestry::php_ancestry;
use super::php_fixture::{php, project};
use ::shared::NodeKind;

const PAGE: &str = "<?php\nnamespace App;\nclass Page extends Entity {\n}\n";
const ENTITY: &str =
    "<?php\nnamespace App;\nuse Illuminate\\Database\\Model;\nabstract class Entity extends Model {\n    use HasTags;\n}\n";
const TAGS: &str = "<?php\nnamespace App;\ntrait HasTags {\n}\n";

/// Each row: the starting qualified names, the names reached (sorted) and whether the walk left the repository.
#[test]
fn breadth_first_through_extends_and_traits() {
    let ctx = project(
        &[("page.php", PAGE), ("entity.php", ENTITY), ("tags.php", TAGS)],
        vec![
            php(NodeKind::Class, "App::Page", "page.php", 3, 4),
            php(NodeKind::Class, "App::Entity", "entity.php", 4, 6),
            php(NodeKind::Trait, "App::HasTags", "tags.php", 3, 4),
        ],
    );
    let rows: [(&[&str], &[&str], bool); 4] = [
        (&["App::Page"], &["App::Entity", "App::HasTags", "App::Page", "Illuminate\\Database::Model"], true),
        (&["App::HasTags"], &["App::HasTags"], false),
        (&["Nope"], &["Nope"], true),
        (&[], &[], false),
    ];
    for (start, expected, leaves) in rows {
        let start: Vec<String> = start.iter().map(|s| s.to_string()).collect();
        let found = php_ancestry(&start, &ctx);
        let mut qns: Vec<&str> = found.qns.iter().map(String::as_str).collect();
        qns.sort_unstable();
        assert_eq!((qns, found.leaves_repo), (expected.to_vec(), leaves), "{start:?}");
    }
}

#[test]
fn the_walk_stops_at_eighty_names() {
    let parents: Vec<String> = (0..100).map(|i| format!("P{i}")).collect();
    let text = format!("<?php\nclass Wide extends {} {{\n}}\n", parents.join(", "));
    let ctx = project(&[("wide.php", &text)], vec![php(NodeKind::Class, "Wide", "wide.php", 2, 3)]);
    assert_eq!(php_ancestry(&["Wide".to_string()], &ctx).qns.len(), 80);
}
