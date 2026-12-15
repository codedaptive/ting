//! The symbol a declaring block (resource, data, module, variable, output, provider) becomes.

use ::shared_model::NodeKind;

pub(crate) struct BlockDecl {
    pub kind: NodeKind,
    pub name: String,
    pub qualified_name: String,
    pub signature: String,
}
