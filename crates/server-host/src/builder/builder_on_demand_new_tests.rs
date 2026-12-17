// codechi:test zit
use super::builder_slot::BuilderSlot;
use super::BuilderOnDemand;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn runs_the_program_as_builder_on_the_state_dir_it_was_given_and_starts_nothing_yet() {
    let builder = BuilderOnDemand::new(Path::new("/bin/ccting"), Path::new("/state"));
    assert_eq!(builder.options.program, Path::new("/bin/ccting"));
    assert_eq!(builder.options.args, [OsString::from("builder")]);
    assert_eq!(
        builder.options.envs,
        [(
            OsString::from("CCTING_STATE_DIR"),
            OsString::from("/state")
        )]
    );
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Idle));
}
