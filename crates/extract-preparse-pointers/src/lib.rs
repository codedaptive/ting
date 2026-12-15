//! Batch C function-pointer scans in source order.

use kernel::cfnptr::{scan_file, FileFacts, StructExtent};

/// The source and the line ranges of its struct definitions.
pub struct CfnptrFileIn {
    pub text: String,
    pub structs: Vec<StructExtent>,
}

/// Return one set of kernel facts per input, including files with no struct definitions.
pub fn cfnptr_scan_files(files: Vec<CfnptrFileIn>) -> Vec<FileFacts> {
    files.into_iter().map(|file| scan_file(&file.text, &file.structs)).collect()
}
