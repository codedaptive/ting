use std::collections::BTreeMap;

const MAX_LINKS_FOLLOWED: usize = 40;

pub(super) fn linked_file(
    link: &str,
    texts: &BTreeMap<String, String>,
    is_file: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let mut rest: Vec<&str> = link.rsplit('/').collect();
    let mut at: Vec<&str> = Vec::new();
    let mut followed = 0;
    while let Some(part) = rest.pop() {
        match part {
            "" | "." => {}
            ".." => {
                at.pop()?;
            }
            _ => {
                at.push(part);
                let Some(text) = texts.get(&at.join("/")) else { continue };
                followed += 1;
                if followed > MAX_LINKS_FOLLOWED || text.starts_with('/') {
                    return None;
                }
                at.pop();
                rest.extend(text.rsplit('/'));
            }
        }
    }
    let file = at.join("/");
    is_file(&file).then_some(file)
}
