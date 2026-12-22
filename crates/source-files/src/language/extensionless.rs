pub(crate) fn extensionless(file_path: &str) -> bool {
    let name = file_path.rsplit_once('/').map_or(file_path, |(_, name)| name);
    !name.is_empty() && name.rfind('.').filter(|&dot| dot > 0).is_none()
}
