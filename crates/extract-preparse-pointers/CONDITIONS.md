# extract-preparse-pointers

## cfnptr_scan_files
- Each input yields its own kernel facts in the original order → tests/contracts/cfnptr_scan_files.rs::each_file_gives_the_kernels_facts_in_input_order
- Function pointer facts preserve the detected struct fields and references → tests/contracts/cfnptr_scan_files.rs::the_facts_carry_what_the_sweep_finds
- An empty input list returns no facts → tests/contracts/cfnptr_scan_files.rs::no_files_give_no_facts
