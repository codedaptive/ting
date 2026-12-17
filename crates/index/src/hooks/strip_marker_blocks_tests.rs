// codechi:test rit
use super::block_owner::BlockOwner;
use super::hooks_test_support::repo_vcs;
use super::strip_marker_blocks::strip_marker_blocks;
use ::repo_state::git::temp_dir;

#[test]
fn removes_its_block_and_the_blank_line_after_keeping_the_rest() {
    let top = temp_dir("strip");
    let git = repo_vcs(top.to_path_buf());
    let owner = BlockOwner::new(&git, &top);
    let text = format!(
        "#!/bin/sh\n# >>> ccting sync hook >>>\n# ccting-root: {}\n# <<< ccting sync hook <<<\n\n\
         # >>> ccting sync hook >>>\n# ccting-root: /other\n# <<< ccting sync hook <<<\necho user\n",
        top.display()
    );
    assert_eq!(
        strip_marker_blocks(&text, &owner),
        "#!/bin/sh\n# >>> ccting sync hook >>>\n# ccting-root: /other\n# <<< ccting sync hook <<<\necho user\n"
    );
    let text = "#!/bin/sh\n# >>> ccting sync hook >>>\nccting sync\n# <<< ccting sync hook <<<\n\n# >>> codegraph sync hook >>>\n# codegraph-root: /project\ncodegraph sync\n# <<< codegraph sync hook <<<\n";
    assert_eq!(
        strip_marker_blocks(text, &owner),
        "#!/bin/sh\n# >>> codegraph sync hook >>>\n# codegraph-root: /project\ncodegraph sync\n# <<< codegraph sync hook <<<\n"
    );
}

#[test]
fn an_unterminated_block_runs_to_the_end() {
    let top = temp_dir("strip-open");
    let git = repo_vcs(top.to_path_buf());
    let owner = BlockOwner::new(&git, &top);
    let text = format!("#!/bin/sh\necho a\n# >>> ccting sync hook >>>\n# ccting-root: {}\necho b", top.display());
    assert_eq!(strip_marker_blocks(&text, &owner), "#!/bin/sh\necho a");
}
