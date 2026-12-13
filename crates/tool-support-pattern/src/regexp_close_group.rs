use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `CreateNamedCaptureAtIndex`, checked on closing a grep pattern group.
    pub(super) fn close_group(&mut self) -> Result<bool, &'static str> {
        if self.groups.len() == 1 {
            return Err("Unmatched ')'");
        }
        let index = self.groups.len() - 1;
        if let Some(name) = &self.groups[index].name {
            if self.groups[..index].iter().any(|g| g.name.as_ref() == Some(name)) {
                return Err("Duplicate capture group name");
            }
            if self.names.get(name).is_some_and(|indices| {
                indices
                    .iter()
                    .any(|i| !self.groups[index].excluded.iter().any(|(start, end)| start <= i && i <= end))
            }) {
                return Err("Duplicate capture group name");
            }
            self.names.entry(name.clone()).or_default().push(self.groups[index].capture_index);
        }
        let lookbehind = self.groups[index].lookbehind;
        self.groups.pop();
        self.position += 1;
        Ok(lookbehind)
    }
}
