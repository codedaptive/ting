# tool-parse-check-syntax

- Parse check reads the cli root or picks in the servers folder → tests/contracts/parse_check_calls_data_folder.rs::zit_parse_check_reads_the_cli_root_or_picks_in_the_servers_folder
- Parse check admits every root → tests/contracts/parse_check_root_admission.rs::zit_parse_check_admits_every_root
- A missing or empty path is refused before parsing → tests/contracts/handle_parse_check.rs::zut_handle_parse_check
- Missing or non-string content is refused → tests/contracts/handle_parse_check.rs::zut_handle_parse_check
- Valid source with no settings ignores the projectPath argument → tests/contracts/handle_parse_check.rs::zut_handle_parse_check
- Clean syntax yields only parses true → tests/contracts/parse_check_json.rs::zut_parse_check_json
- Syntax errors preserve document order and UTF-16 columns → tests/contracts/parse_check_json.rs::zut_parse_check_json
- A missing tree has its own reason and no errors → tests/contracts/parse_check_json.rs::zut_parse_check_json
- An unparsed file and a several-tree file have distinct reasons → tests/contracts/parse_check_json.rs::zut_parse_check_json
- A bare call uses the mapped language without opening a project → tests/contracts/xiu_parse_check.rs::zit_parse_check_tool
- Clean and broken Rust and Python yield the exact success and error JSON → tests/contracts/xiu_parse_check.rs::zit_parse_check_tool
- The tool name and schema match the parse_check registration → tests/contracts/xiu_parse_check.rs::zit_parse_check_tool
- A 10000-unit path and empty Rust input are accepted → tests/contracts/handle_parse_check.rs::path_bound_counts_utf16_units_and_empty_content_is_valid
- A 10001-unit path is refused with the measured length → tests/contracts/handle_parse_check.rs::path_bound_counts_utf16_units_and_empty_content_is_valid
