//! `block_end`: where a bracket closes.

use crate::brackets::Brackets;

/// The offset of the bracket that closes bracket `k`, or the end of the code when it never closes (fork `blockEnd`,
/// `dart-local-scope.ts:394-397`).
pub fn block_end(code: &[u8], b: &Brackets, k: usize) -> usize {
    b.partner[k].map_or(code.len(), |close| b.at[close])
}
