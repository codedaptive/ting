// codechi:test zit
use super::{from_outside, FolderShape};

macro_rules! rows {
    ($(($test:ident, $sparse:expr, $base:expr, $not_held:expr, $crosses:expr, $external:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() {
            let shape = FolderShape { sparse: $sparse, has_base: $base };
            assert_eq!(from_outside(&shape, $not_held, $crosses, $external), $expected);
        })+
    };
}

rows!(
    (zut_outside_full, false, false, false, false, false, false),
    (zut_outside_unheld_no_base, false, false, true, false, false, false),
    (zut_outside_full_base, false, true, false, false, false, false),
    (zut_outside_full_base_unheld, false, true, true, false, false, true),
    (zut_outside_sparse_no_base, true, false, false, false, false, true),
    (zut_outside_sparse_unheld_no_base, true, false, true, false, false, true),
    (zut_outside_sparse_base_held, true, true, false, false, false, false),
    (zut_outside_sparse_base_unheld, true, true, true, false, false, true),
    (zut_outside_runtime_full, false, false, false, false, true, true),
    (zut_outside_runtime_full_unheld, false, false, true, false, true, true),
    (zut_outside_runtime_base, false, true, false, false, true, true),
    (zut_outside_runtime_base_unheld, false, true, true, false, true, true),
    (zut_outside_runtime_sparse, true, false, false, false, true, true),
    (zut_outside_runtime_sparse_unheld, true, false, true, false, true, true),
    (zut_outside_runtime_sparse_base, true, true, false, false, true, true),
    (zut_outside_runtime_sparse_base_unheld, true, true, true, false, true, true),
    (zut_outside_crosses_full, false, false, false, true, false, true),
    (zut_outside_crosses_unheld_no_base, false, false, true, true, false, true),
    (zut_outside_crosses_full_base, false, true, false, true, false, true),
    (zut_outside_crosses_sparse_base_held, true, true, false, true, false, true),
);
