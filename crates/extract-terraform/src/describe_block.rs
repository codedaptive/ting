//! The symbol each declaring block type becomes, named by the address Terraform code uses to reach it.

use super::BlockDecl;
use ::shared_model::NodeKind;

/// `None` for any other block type, or when a label the type needs is missing or empty (the fork tests each
/// label for truthiness, so `""` counts as missing).
pub(crate) fn describe_block(block_type: &str, labels: &[String]) -> Option<BlockDecl> {
    let label = |i: usize| labels.get(i).filter(|l| !l.is_empty());
    let first = label(0)?;
    let single = |kind, prefix: &str| (kind, first.clone(), format!("{prefix}.{first}"));
    let (kind, name, qualified_name) = match block_type {
        "resource" | "data" => {
            let second = label(1)?;
            let signature = format!("{block_type} \"{first}\" \"{second}\"");
            let address = format!("{first}.{second}");
            let qualified_name = match block_type {
                "data" => format!("data.{address}"),
                _ => address.clone(),
            };
            return Some(BlockDecl { kind: NodeKind::Class, name: address, qualified_name, signature });
        }
        "module" => single(NodeKind::Module, "module"),
        "variable" => single(NodeKind::Variable, "var"),
        "output" => single(NodeKind::Variable, "output"),
        "provider" => single(NodeKind::Namespace, "provider"),
        _ => return None,
    };
    let signature = format!("{block_type} \"{first}\"");
    Some(BlockDecl { kind, name, qualified_name, signature })
}
