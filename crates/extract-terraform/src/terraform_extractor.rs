//! Terraform extraction holds no per-file state: every hook reads the syntax tree and the context.

#[derive(Default)]
pub struct TerraformExtractor;
