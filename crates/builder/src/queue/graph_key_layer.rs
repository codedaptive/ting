use sha2::{Digest, Sha256};

use super::GraphKey;

impl GraphKey {
    pub fn layer(&self) -> String {
        let mut hasher = Sha256::new();
        for field in [Some(&self.repository), Some(&self.commit), self.parent.as_ref(), Some(&self.scope_digest)] {
            match field {
                None => hasher.update([0u8]),
                Some(text) => {
                    hasher.update([1u8]);
                    hasher.update(u64::try_from(text.len()).unwrap_or(u64::MAX).to_be_bytes());
                    hasher.update(text.as_bytes());
                }
            }
        }
        let digest: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
        format!("graph:{digest}")
    }
}
