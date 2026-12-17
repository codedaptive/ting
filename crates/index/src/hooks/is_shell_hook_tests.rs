// codechi:test zut
use super::is_shell_hook::is_shell_hook;

#[test]
fn shells_directly_or_through_env_and_no_shebang_at_all() {
    for text in ["#!/bin/sh\n", "#!/bin/bash -e\n", "#!/usr/bin/env zsh\n", "#!/usr/bin/env -S dash\n", "echo x\n", ""] {
        assert!(is_shell_hook(text), "{text:?}");
    }
}

#[test]
fn not_other_interpreters() {
    for text in ["#!/usr/bin/env python3\n", "#!/usr/bin/perl\n", "#!/usr/bin/env node\n", "#!\n"] {
        assert!(!is_shell_hook(text), "{text:?}");
    }
}
