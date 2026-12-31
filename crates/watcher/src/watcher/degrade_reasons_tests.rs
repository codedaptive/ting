// codechi:test zut
use super::degrade_reasons::{exhaustion_reason, inotify_limit_reason, root_gone_reason};
use ::shared::PROGRAM_NAME;

#[test]
fn each_reason_names_the_programs_sync_command() {
    let command = format!("Run `{PROGRAM_NAME} sync`");
    let inotify = format!("run `{PROGRAM_NAME} sync`");
    assert!(exhaustion_reason().contains(&command), "{}", exhaustion_reason());
    assert!(root_gone_reason().contains(&command), "{}", root_gone_reason());
    assert!(inotify_limit_reason().contains(&inotify), "{}", inotify_limit_reason());
}

#[test]
fn the_words_around_the_command_are_the_forks() {
    assert_eq!(
        exhaustion_reason(),
        format!(
            "OS watch/file limit exhausted; auto-sync disabled. Run `{PROGRAM_NAME} sync` (or install git sync hooks) \
             to refresh the graph after changes."
        )
    );
    assert_eq!(
        root_gone_reason(),
        format!(
            "The project folder was deleted or moved away while watched; auto-sync disabled. Run `{PROGRAM_NAME} \
             sync` once it is back to refresh the graph."
        )
    );
    assert!(inotify_limit_reason().starts_with("Linux inotify watch limit reached (fs.inotify.max_user_watches); "));
    assert!(inotify_limit_reason().contains(" Raise the limit (e.g. `sudo sysctl fs.inotify.max_user_watches=1048576`, "));
    assert!(inotify_limit_reason().ends_with("(or install git sync hooks) to refresh."));
}
