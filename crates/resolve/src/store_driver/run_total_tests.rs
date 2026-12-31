// codechi:test zut
use std::cell::Cell;

use super::run_total::run_total;
use ::store::StoreError;

#[test]
fn run_total_reads_only_the_selected_scope() {
    let files = [String::from("a.ts")];
    let scope = Some(files.as_slice());
    for (files, scoped, expected, calls) in [
        (None, Ok(3), Ok(200_000), (false, true)),
        (scope, Ok(3), Ok(3), (true, false)),
        (Some(&[]), Ok(0), Ok(0), (true, false)),
        (scope, Err("a.ts"), Err("a.ts"), (true, false)),
    ] {
        let in_files = Cell::new(false);
        let whole = Cell::new(false);
        let result = run_total(
            files,
            |selected| {
                in_files.set(true);
                assert_eq!(Some(selected), files);
                scoped.map_err(|path| StoreError::NoIndex { path: path.into() })
            },
            || {
                whole.set(true);
                Ok(200_000)
            },
        );
        assert_eq!((in_files.get(), whole.get()), calls, "{files:?} {scoped:?}");
        assert_eq!(
            result.map_err(|error| match error {
                StoreError::NoIndex { path } => path,
                other => panic!("{other:?}"),
            }),
            expected.map_err(std::path::PathBuf::from),
            "{files:?} {scoped:?}"
        );
    }
}
