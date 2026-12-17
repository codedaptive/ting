// codechi:test zit
//! `compare_parameter_types` (4fdda779, override-parameters.ts:95-101, :107-155).

use std::collections::HashSet;

use super::compare_parameter_types::compare_parameter_types;
use super::fit::Fit;

#[test]
fn compare_parameter_types_tells_same_maybe_and_differs() {
    let long = "X".repeat(201);
    let rows: [(&[&str], &[&str], &[&str], Fit); 13] = [
        (&["string"], &["string"], &[], Fit::Same),
        (&["string", "int"], &["string", "int"], &["T"], Fit::Same),
        (&[], &[], &[], Fit::Same),
        (&["List<string>"], &["List"], &[], Fit::Maybe),
        (&["string?"], &["string"], &[], Fit::Maybe),
        (&["T"], &["string"], &["T"], Fit::Maybe),
        (
            &["IList<T>", "bool"],
            &["IList<string>", "bool"],
            &["T"],
            Fit::Maybe,
        ),
        (&["K[]"], &["string[]"], &["K"], Fit::Maybe),
        (&["K[]"], &["string"], &["K"], Fit::Differs),
        (&["T"], &["string"], &[], Fit::Differs),
        (&["string"], &["RenderFragment"], &[], Fit::Differs),
        (
            &["List<string>", "int"],
            &["List", "long"],
            &[],
            Fit::Differs,
        ),
        (&["T", "int"], &["string", "int"], &["TOther"], Fit::Differs),
    ];
    for (want, have, scope, expected) in rows {
        let scope: HashSet<String> = scope.iter().map(ToString::to_string).collect();
        let want: Vec<String> = want.iter().map(ToString::to_string).collect();
        let have: Vec<String> = have.iter().map(ToString::to_string).collect();
        assert_eq!(
            compare_parameter_types(&want, &have, &|| &scope),
            expected,
            "{want:?} {have:?}"
        );
    }
    // Past 200 characters a type naming a type parameter fits whatever stands in its place.
    let scope = HashSet::from(["T".to_string()]);
    for (want, expected) in [
        (format!("{long}<T>"), Fit::Maybe),
        (long.clone(), Fit::Differs),
    ] {
        assert_eq!(
            compare_parameter_types(&[want.clone()], &["Y".into()], &|| &scope),
            expected,
            "{want}"
        );
    }
}
