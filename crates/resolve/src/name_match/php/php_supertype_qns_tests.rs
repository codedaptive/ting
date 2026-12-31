// codechi:test zit
//! A PHP type's used traits, then what it extends (fork `name-matcher.ts:9316-9347`).

use super::php_fixture::{php, project};
use super::php_supertype_qns::php_supertype_qns;
use ::shared::NodeKind;

const POST: &str = "<?php\nnamespace App;\nuse Base\\Model;\n#[Attr(\n    'class Other'\n)]\nclass Post extends Model implements J\n{\n    use HasFactory,\n        Notifiable;\n    use \\Other\\Tr;\n    public function save() {}\n    use NotATrait;\n}\n";
const SHAPE: &str = "<?php\ninterface Shape extends A, \\B\\C {\n}\n";
/// Twelve attribute lines push `extends` past a head read from the start line: only the line found by its
/// case-insensitive name reads it.
const LOWER: &str = "<?php\nnamespace N;\n#[A(\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n    1,\n)]\nCLASS post extends Base {\n}\n";
const MISNAMED: &str = "<?php\nclass Other extends Base {\n}\n";

/// Each row: the declaration (qualified name, file, lines) and its supertypes' qualified names in order.
#[test]
fn used_traits_then_extended_types_resolved_in_the_file() {
    let rows: [(&str, &str, u32, u32, &[&str]); 4] = [
        // Attribute lines above `class` (one naming another class) are passed over to the declaration line; a trait
        // list runs across lines; a `use` after the first `function` is not read.
        ("App::Post", "post.php", 4, 14, &["App::HasFactory", "App::Notifiable", "Other::Tr", "Base::Model"]),
        ("Shape", "shape.php", 2, 3, &["A", "B::C"]),
        ("N::Post", "lower.php", 3, 18, &["N::Base"]),
        // No line names the declaration: its start line is read.
        ("Missing", "misnamed.php", 2, 3, &["Base"]),
    ];
    let files = [("post.php", POST), ("shape.php", SHAPE), ("lower.php", LOWER), ("misnamed.php", MISNAMED)];
    let ctx = project(&files, vec![]);
    for (qn, file, start, end, expected) in rows {
        let decl = php(NodeKind::Class, qn, file, start, end);
        assert_eq!(php_supertype_qns(&decl, &ctx), expected.to_vec(), "{qn}");
    }
}
