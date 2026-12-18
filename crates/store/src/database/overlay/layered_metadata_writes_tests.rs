// codechi:test zit
use crate::{IndexWrite, LayeredStore};

#[test]
fn layered_store_implements_index_write() {
    fn accepts_index_write<T: IndexWrite>() {}
    accepts_index_write::<LayeredStore>();
}
