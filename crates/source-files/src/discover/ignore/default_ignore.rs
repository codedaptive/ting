use ::shared::GitignoreRules;

pub struct DefaultIgnore {
    pub(in crate::discover) rules: GitignoreRules,
    pub(in crate::discover) project_rules: Option<GitignoreRules>,
}
