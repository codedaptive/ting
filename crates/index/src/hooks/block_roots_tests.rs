// codechi:test zut
use super::block_roots::block_roots;

#[test]
fn lists_each_complete_block_with_the_root_it_names() {
    let text = "#!/bin/sh\n# >>> ccting sync hook >>>\n# ccting-root: /a\n# <<< ccting sync hook <<<\n\
                echo x\n  # >>> ccting sync hook >>>\n  # <<< ccting sync hook <<<\n\
                # >>> ccting sync hook >>>\n# ccting-root: /unterminated\n";
    assert_eq!(block_roots(text), vec![Some("/a".to_string()), None]);
    assert!(block_roots("#!/bin/sh\necho x\n").is_empty());
}
