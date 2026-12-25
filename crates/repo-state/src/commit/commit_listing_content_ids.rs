use std::collections::BTreeMap;

use super::commit_listing::CommitListing;

impl CommitListing {
    pub fn content_ids(&self) -> BTreeMap<String, String> {
        let links = self.links.iter().filter_map(|(link, file)| Some((link, self.files.get(file)?)));
        links.chain(&self.files).map(|(path, file)| (path.clone(), file.id.clone())).collect()
    }
}
