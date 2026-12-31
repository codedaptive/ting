pub fn owner_only_folder_sddl(sid: &str) -> String {
    format!("O:{sid}D:P(A;OICI;GA;;;{sid})")
}
