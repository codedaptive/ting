use super::KeptIndexReason;
use ::store::location::KeptReason;

impl From<KeptReason> for KeptIndexReason {
    fn from(reason: KeptReason) -> Self {
        match reason {
            KeptReason::Foreign => Self::Foreign,
            KeptReason::EditedGitignore => Self::EditedGitignore,
            KeptReason::Link => Self::Link,
            KeptReason::Lock => Self::Lock,
            KeptReason::KeyHeld => Self::KeyHeld,
        }
    }
}
