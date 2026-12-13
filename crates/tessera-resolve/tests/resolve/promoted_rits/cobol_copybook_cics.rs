//! COBOL copybook and CICS resolution through real extraction, indexing and storage.

use super::fixture::Indexed;
use ::shared_model::{EdgeKind, NodeKind};

const COPYBOOK: &str = "       01 BOOK-RECORD PIC X(10).\n";
const PCB: &str = "       01 PAUTBPCB PIC X(10).\n";

fn copybook_case(statement: &str, files: &[(&str, &str)], target: Option<&str>) {
    let program = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SOURCE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n"
    );
    let mut sources = vec![("app/cbl/SOURCE.cbl", program.as_str())];
    sources.extend_from_slice(files);
    let index = Indexed::new("cobol-copybook", &sources);
    let edges = index.edges("app/cbl/SOURCE.cbl", EdgeKind::Imports);
    match target {
        Some(path) => {
            assert_eq!(edges.len(), 1, "{statement}: {edges:?}");
            let (edge, node) = &edges[0];
            assert_eq!((node.kind, node.file_path.as_str()), (NodeKind::File, path), "{statement}");
            let metadata = edge.metadata.as_ref().unwrap();
            assert_eq!(metadata["resolvedBy"], "import", "{statement}");
            assert_eq!(metadata["confidence"], 0.9, "{statement}");
        }
        None => assert!(edges.is_empty(), "{statement}: {edges:?}"),
    }
}

macro_rules! copybook_rows {
    ($($name:ident: ($statement:expr, $files:expr, $target:expr)),+ $(,)?) => {
        pub(crate) const COPYBOOK_ROWS: &[crate::Case] = &[
            $((stringify!($name), || { copybook_case($statement, $files, $target); }),)+
        ];
    };
}

copybook_rows! {
    cobol_copybook_other_directory: ("COPY COCOM01Y.", &[("app/cpy/cocom01y.cpy", COPYBOOK)], Some("app/cpy/cocom01y.cpy")),
    cobol_copybook_uppercase_extension: ("COPY COSGN00.", &[("app/cpy-bms/COSGN00.CPY", COPYBOOK)], Some("app/cpy-bms/COSGN00.CPY")),
    cobol_copybook_preferred_to_program: ("COPY SHARED.", &[("app/cbl/SHARED.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SHARED.\n       PROCEDURE DIVISION.\n           STOP RUN.\n"), ("app/cpy/SHARED.cpy", COPYBOOK)], Some("app/cpy/SHARED.cpy")),
    cobol_copybook_sql_include: ("EXEC SQL INCLUDE SQLAREA END-EXEC.", &[("app/cpy/SQLAREA.cpy", COPYBOOK)], Some("app/cpy/SQLAREA.cpy")),
    cobol_copybook_unknown: ("COPY DFHAID.", &[], None),
    cobol_copybook_unknown_with_namesakes: ("COPY PAUTBPCB.", &[("app/cpy/OTHER.cpy", PCB), ("app/cpy/ANOTHER.cpy", "       COPY PAUTBPCB.\n")], None),
    cobol_copybook_file_not_namesake_variable: ("COPY PAUTBPCB.", &[("app/cpy/PAUTBPCB.CPY", PCB)], Some("app/cpy/PAUTBPCB.CPY")),
    cobol_copybook_local_directory_tiebreak: ("COPY LOCALBK.", &[("app/cbl/LOCALBK.cpy", COPYBOOK), ("app/cpy/LOCALBK.cpy", COPYBOOK)], Some("app/cbl/LOCALBK.cpy")),
    cobol_copybook_sorted_path_tiebreak: ("COPY SORTED.", &[("app/cpy/z/SORTED.cpy", COPYBOOK), ("app/cpy/a/SORTED.cpy", COPYBOOK)], Some("app/cpy/a/SORTED.cpy")),
}

fn cics_case(transid: &str, target: Option<&str>) {
    let caller = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CALLER.\n       PROCEDURE DIVISION.\n           EXEC CICS RETURN TRANSID('{transid}') END-EXEC.\n           STOP RUN.\n"
    );
    let owner = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. OWNER.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-VARIABLES.\n          05 WS-TRANID PIC X(04) VALUE 'CB01'.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let index = Indexed::new("cobol-cics", &[("app/cbl/CALLER.cbl", &caller), ("app/cbl/OWNER.cbl", owner)]);
    let edges = index.outgoing("app/cbl/CALLER.cbl", "CALLER", EdgeKind::Calls);
    match target {
        Some(path) => {
            assert_eq!(edges.len(), 1, "{transid}: {edges:?}");
            let (edge, node) = &edges[0];
            assert_eq!((node.kind, node.file_path.as_str(), node.name.as_str()), (NodeKind::Module, path, "OWNER"));
            let metadata = edge.metadata.as_ref().unwrap();
            assert_eq!(metadata["resolvedBy"], "framework");
            assert_eq!(metadata["framework"], "cics");
            assert_eq!(metadata["confidence"], 0.85);
        }
        None => assert!(edges.is_empty(), "{transid}: {edges:?}"),
    }
}

macro_rules! cics_rows {
    ($($name:ident: ($transid:expr, $target:expr)),+ $(,)?) => {
        pub(crate) const CICS_ROWS: &[crate::Case] = &[
            $((stringify!($name), || { cics_case($transid, $target); }),)+
        ];
    };
}

cics_rows! {
    cobol_copybook_cics_owned: ("CB01", Some("app/cbl/OWNER.cbl")),
    cobol_copybook_cics_unknown: ("ZZZZ", None),
}
