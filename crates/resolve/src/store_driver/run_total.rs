use ::store::StoreError;

pub(super) fn run_total(
    files: Option<&[String]>,
    in_files: impl FnOnce(&[String]) -> Result<usize, StoreError>,
    whole: impl FnOnce() -> Result<usize, StoreError>,
) -> Result<usize, StoreError> {
    match files {
        Some(files) => in_files(files),
        None => whole(),
    }
}
