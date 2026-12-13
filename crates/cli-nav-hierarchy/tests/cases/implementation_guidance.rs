use super::*;

#[test]
fn zit_an_unknown_symbol_is_an_info_answer_with_the_searchs_names() {
    let p = project();
    let line = format!("{} Symbol \"Squar\" not found in the index — did you mean: Square?", G.info);
    assert_eq!(run_on(&p, "Squar", &[]), (0, format!("{line}{}", index(&p))));
    let (status, text) = run_on(&p, "Squar", &[("--json", "true")]);
    assert_eq!((status, masked(&text, p.root())), (0, guidance(&p, &line)));
}

#[test]
fn zit_a_symbol_that_is_not_a_type_says_so() {
    let p = project();
    let line = format!(
        "{} \"measure\" is function measure (typescript) — shapes.ts:4 — not a type something \
         can implement or extend.",
        G.info
    );
    assert_eq!(run_on(&p, "measure", &[]), (0, format!("{line}{}", index(&p))));
    let (status, text) = run_on(&p, "measure", &[("--json", "true")]);
    assert_eq!((status, masked(&text, p.root())), (0, guidance(&p, &line)));
}

#[test]
fn zit_a_file_no_definition_matches_prints_the_note_and_every_definition() {
    let (status, text) = run("Shape", &[("--file", "nope.ts")]);
    assert_eq!(status, 0);
    assert!(text.starts_with(&format!(
        "{} no definition of \"Shape\" matches file \"nope.ts\" — showing all definitions instead.\n",
        G.warn
    )), "{text}");
    assert!(text.contains(
        "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\n  class     Square  implements  shapes.ts:2\n\n"
    ), "{text}");
    assert!(text.contains(
        "\nImplementations of interface Shape (typescript) — other.ts:1 — 0 direct:\n\n  (none in the index)\n\n"
    ), "{text}");
}

#[test]
fn zit_the_text_answer_lists_the_implementor() {
    let p = project();
    assert_eq!(
        run_on(&p, "Shape", &[("--file", "shapes.ts")]),
        (
            0,
            format!(
                "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\
                 \n  class     Square  implements  shapes.ts:2{}",
                index(&p)
            )
        )
    );
}
