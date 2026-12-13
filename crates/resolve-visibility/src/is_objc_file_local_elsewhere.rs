//! `is_objc_file_local_elsewhere`: is a node a C type or global another Objective-C source file keeps to itself?

use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

use crate::is_c_source_file::is_c_source_file;

/// Whether `n` is a C type or global (a struct, union, enum, type alias, variable or constant) that an Objective-C source
/// file other than the reference's defines, which no other file can name (fork `isObjcFileLocalElsewhere`). It leaves
/// the candidates before one is picked, so a global's declaration in a header (Hammerspoon's
/// `extern NSString *MJConfigFile;` in variables.h) stands for the definition in variables.m.
pub fn is_objc_file_local_elsewhere(n: &Node, r: &UnresolvedRef) -> bool {
    let file_local = matches!(
        n.kind,
        NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Enum
            | NodeKind::TypeAlias
            | NodeKind::Variable
            | NodeKind::Constant
    );
    n.language == Language::Objc && n.file_path != r.file_path && file_local && is_c_source_file(&n.file_path)
}
