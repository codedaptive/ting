//! `cfnptr_scan_files`: the cfnptr extraction sweep over a batch of C files (upstream's `cfnptr_scan_files`).

use super::{CfnptrFacts, CfnptrField, CfnptrFileIn, CfnptrStructOut};
use ::kernel::cfnptr::scan_file;
use ::kernel::cfnptr::StructExtent;

/// The sweep facts for each file, in input order: the kernel's `scan_file` over the file's raw text and struct
/// extents, its output carried field for field into `CfnptrFacts`, as upstream's Node wrapper does.
pub fn cfnptr_scan_files(files: Vec<CfnptrFileIn>) -> Vec<CfnptrFacts> {
    files
        .into_iter()
        .map(|file| {
            let structs: Vec<StructExtent> = file
                .structs
                .into_iter()
                .map(|s| StructExtent { id: s.id, start_line: s.start_line, end_line: s.end_line })
                .collect();
            let facts = scan_file(&file.text, &structs);
            CfnptrFacts {
                fn_ptr_typedefs: facts.fn_ptr_typedefs,
                fn_type_typedefs: facts.fn_type_typedefs,
                structs: facts
                    .structs
                    .into_iter()
                    .map(|s| CfnptrStructOut {
                        id: s.id,
                        parsed: s.parsed,
                        fields: s
                            .fields
                            .into_iter()
                            .map(|f| CfnptrField { name: f.name, index: f.index, ptr: f.ptr, ty: f.ty })
                            .collect(),
                    })
                    .collect(),
                inline_ptr: facts.inline_ptr,
                inline_types: facts.inline_types,
                inline_tags: facts.inline_tags,
                init_tokens: facts.init_tokens,
                array_elems: facts.array_elems,
                alias_names: facts.alias_names,
                d_pairs: facts.d_pairs,
                dispatch_fields: facts.dispatch_fields,
                array_dispatch_names: facts.array_dispatch_names,
                includes: facts.includes,
            }
        })
        .collect()
}
