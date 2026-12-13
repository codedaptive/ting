//! `rust_is_primitive_type`: primitive names have no project type declaration.

pub fn rust_is_primitive_type(name: &str) -> bool {
    "bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64"
        .split_whitespace()
        .any(|n| n == name)
}
