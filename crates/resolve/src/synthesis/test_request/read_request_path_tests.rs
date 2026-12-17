// codechi:test zut
//! `read_request_path` (4fdda779 tier-synthesizer.ts:956-1041). In the expected paths `~` stands for a HOLE.

use super::read_request_path;
use ::shared::Language::{self, Java, Kotlin, Php};

#[test]
fn zut_read_request_path_reads_literals_and_holes() {
    let rows: [(&str, Language, Option<&str>); 17] = [
        (r#""/owners/new")"#, Java, Some("/owners/new")),
        (
            r#"  "/owners/" + id + "/edit")"#,
            Java,
            Some("/owners/~/edit"),
        ),
        (r#""/owners/" + owner.getId(), 1)"#, Java, Some("/owners/~")),
        (r#""/owners/{ownerId}", 1)"#, Java, Some("/owners/~")),
        (r#""/a/$id")"#, Java, Some("/a/$id")),
        (r#""/a\"b")"#, Java, Some("/a\"b")),
        (r#""/owners/$id/pets")"#, Kotlin, Some("/owners/~/pets")),
        (r#""/x/${a.b}/y")"#, Kotlin, Some("/x/~/y")),
        (r#"'/x/$id')"#, Kotlin, Some("/x/$id")),
        ("'api/songs/' . $song->id)", Php, Some("api/songs/~")),
        (r#""api/users/{$user->id}/x")"#, Php, Some("api/users/~/x")),
        (r#""api/users/$user->id/x")"#, Php, Some("api/users/~/x")),
        ("'/a/{id}')", Php, Some("/a/{id}")),
        // `.5` is a number, not a concatenation: the path ends with the literal.
        ("'/v'.5)", Php, Some("/v")),
        ("url)", Java, None),
        ("route('songs.index'))", Php, None),
        (r#""/never"#, Java, None),
    ];
    for (source, lang, expected) in rows {
        let expected = expected.map(|path| path.replace('~', "\0"));
        assert_eq!(read_request_path(source, 0, lang), expected, "{source}");
    }
}
