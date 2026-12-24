use super::StoreFileVerdict;

impl StoreFileVerdict {
    pub fn is_ting(self) -> bool {
        self == Self::Ting
    }
}
