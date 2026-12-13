use std::process::Command;

use crate::support::temp_tree;
use crate::test_child::TestChild;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("a_child_is_killed_and_reaped_before_its_tree_on_success_and_unwind", move || {
        for panics in [false, true] {
            let (send, take) = std::sync::mpsc::channel();
            let outcome = std::panic::catch_unwind(move || {
                let tree = temp_tree("cleanup-child");
                let child = TestChild(Command::new("sleep").arg("60").current_dir(&tree.root).spawn().unwrap());
                send.send((tree.root.clone(), child.0.id())).unwrap();
                if panics {
                    panic!("exercise child cleanup");
                }
            });
            assert_eq!(outcome.is_err(), panics);
            let (path, pid) = take.recv().unwrap();
            assert!(!path.exists());
            let alive = Command::new("kill").args(["-0", &pid.to_string()]).output().unwrap();
            assert!(!alive.status.success(), "child {pid} was not reaped");
        }
    });
}
