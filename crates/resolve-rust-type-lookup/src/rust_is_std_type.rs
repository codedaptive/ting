//! `rust_is_std_type`: std types that may have project trait impls, but no project inherent methods.

pub fn rust_is_std_type(name: &str) -> bool {
    "String str Vec VecDeque HashMap HashSet BTreeMap BTreeSet BinaryHeap LinkedList Box Rc Arc Weak Cow Cell RefCell Mutex RwLock Option Result PathBuf Path OsString OsStr CString CStr NonNull Pin Duration Instant SystemTime PhantomData u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64 bool char"
        .split_whitespace().any(|n| n == name)
}
