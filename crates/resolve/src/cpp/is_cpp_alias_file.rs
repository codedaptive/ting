const EXTENSIONS: [&str; 9] = ["h", "hh", "hpp", "hxx", "inl", "c", "cc", "cpp", "cxx"];

pub(crate) fn is_cpp_alias_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}
