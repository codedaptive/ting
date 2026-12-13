# Source dependencies after consolidation

Of the 80 original source-files dependents, 46 now use only data or pure helpers and 1 had no use.
The remaining 33 imports (30 regular, 3 test-only) need disk access, environment settings or timed parsing.
The table also includes direct micro-library users in the integration suites.
Dependency columns omit the source- prefix. A dash means no dependency in that section.
The last column lists only the operations still requiring an implementation.

ScanConfig is defined once in source-data. Its source-model alias fixes the generic parameter to
shared-model's Language. The index and watcher options use the data type directly.
The content, cpp, js, liquid and pascal packages retain their original integration suites only.

| Package | Regular | Test-only | Implementation operations |
|---|---|---|---|
| cli-index-actions | files | — | find_unindexed_ignored_repos, load_scan_config |
| cli-index-offers | data, files, model | — | add_include_ignored_patterns |
| cli-nav-support | model | — | — |
| extract-astro | model | — | — |
| extract-base-commonjs | model | — | — |
| extract-base-cpp | model | — | — |
| extract-base-imports | model | — | — |
| extract-base-lua | model | — | — |
| extract-base-markup | model | — | — |
| extract-base-pascal | model | — | — |
| extract-base-records | data, model | — | — |
| extract-base-walker | files, model | — | parse_timeout_ms |
| extract-cfml-tags | files, model | — | parse_timeout_ms, parse_within_budget |
| extract-check | files | — | detect_language |
| extract-cobol | model | — | — |
| extract-discovery | — | data, files, model | add_include_ignored_patterns, build_default_ignore, build_scope_ignore, clear_project_config_cache, discover_embedded_repo_roots, find_unindexed_ignored_repos, load_exclude_patterns, load_extension_overrides, load_include_ignored_patterns, load_include_patterns, load_scan_config, scan_directory, scan_directory_with_options |
| extract-erlang-walker | model | — | — |
| extract-kernel | files, model | — | detect_language, is_source_file, load_scan_config, parse_timeout_ms, scan_directory |
| extract-liquid | data, model | — | — |
| extract-mybatis | model | — | — |
| extract-nix-imports | model | — | — |
| extract-nix-walker | model | — | — |
| extract-pascal-forms | model | — | — |
| extract-pascal-walker | model | — | — |
| extract-preparse-c | model | — | — |
| extract-preparse-common | model | — | — |
| extract-preparse-cpp | model | — | — |
| extract-preparse-methods | model | — | — |
| extract-preparse-text | model | — | — |
| extract-razor | model | — | — |
| extract-sfc | model | — | — |
| extract-solidity | model | — | — |
| extract-svelte | model | — | — |
| extract-vbnet | model | — | — |
| extract-vue | model | — | — |
| extract-vue-template | model | — | — |
| index-build | data, files, model | — | scan_directory_with_options |
| index-changes | data, files, model | — | is_source_file, read_bounded_source, stat_of |
| index-engine | data, files, model | — | build_scope_ignore, scan_directory_with_options |
| index-extract | data, files, model | — | detect_language, read_bounded_source |
| index-frameworks | files | — | read_bounded_source |
| index-git | data, model | — | — |
| index-overlay | data, files, model | — | scan_directory_with_options |
| index-project | files | — | build_scope_ignore |
| index-stamps | data | — | — |
| index-types | data | — | — |
| repo-state-candidates | data, files, model | — | scan_directory |
| repo-state-freshness | files, model | — | read_bounded_source, scan_directory |
| resolve-cpp-macros | model | — | — |
| resolve-driver | — | model | — |
| resolve-swift-calls | — | model | — |
| tessera-cli-server-validation | — | data, files, model | stat_of |
| tessera-resolve | — | model | — |
| tessera-sync | — | data, files-config, files-discovery, model | load_scan_config, scan_directory |
| tessera-tools | — | data, files-config, files-limits, model | load_scan_config, stat_of |
| tool-explore-controller | — | model | — |
| tool-explore-dedup | model | — | — |
| tool-explore-delivery | — | model | — |
| tool-explore-flow | files | model | stat_of |
| tool-explore-summary | model | — | — |
| tool-grep-index | data, model | — | — |
| tool-orphans-freshness | files, model | — | read_bounded_source |
| tool-orphans-parse | files, model | — | parse_within_budget |
| tool-orphans-run | files | — | load_scan_config |
| tool-parse-check-paths | files | — | detect_language |
| tool-parse-check-syntax | data, files | — | load_extension_overrides |
| tool-status-facts | files | data | load_scan_config |
| tool-support-answers | — | model | — |
| tool-support-arguments | model | — | — |
| tool-support-checkpoint | files, model | data | load_scan_config |
| tool-support-completeness | files | — | load_scan_config |
| tool-support-folder | files, model | — | is_source_file, load_scan_config |
| tool-support-project | files | data | load_deprioritize_patterns |
| tool-support-revision | files, model | — | stat_of |
| tool-support-xiu | data, files | — | build_scope_ignore, is_source_file, load_scan_config, would_index |
| tool-symbol | — | — | — |
| watch-sync-driver | model | — | — |
| watch-sync-metadata | data, files | — | stat_of |
| watch-sync-store | model | files | build_scope_ignore |
| watcher-events | model | data | — |
| watcher-policy | data | — | — |
| watcher-runtime | model | data | — |
| watcher-scope | data, files, model | — | build_scope_ignore, is_source_file, load_scan_config |
