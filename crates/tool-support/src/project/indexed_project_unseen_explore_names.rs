use super::IndexedProject;
use ::search::search::js_length;

impl IndexedProject {
    pub fn unseen_explore_names(&self, names: &[String]) -> Result<Vec<String>, String> {
        let mut checked = Vec::new();
        for name in names.iter().filter(|n| !n.is_empty() && js_length(n) <= 128) {
            if !checked.contains(name) {
                checked.push(name.clone());
            }
            if checked.len() >= 16 {
                break;
            }
        }
        let mut unseen = Vec::new();
        for name in checked {
            let member = name.split("::").flat_map(|s| s.split('.')).last().unwrap_or("");
            let phrase = member.replace('"', "");
            if phrase.is_empty() {
                continue;
            }
            let exact = {
                let catalog = self.catalog()?;
                catalog.has_lower_name(member)
            };
            if exact {
                continue;
            }
            if self.indexed_word_matches(&phrase, false, 1)?.is_some_and(|matches| matches.is_empty()) {
                unseen.push(name);
            }
        }
        Ok(unseen)
    }
}
