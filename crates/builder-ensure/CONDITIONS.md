# Conditions

- automatic seeding off → no cold build: tests/automatic.rs::disabling_automatic_seeding_prevents_cold_builds_but_explicit_seed_checks_the_chosen_folder
- explicit seed → check selected folder: tests/automatic.rs::disabling_automatic_seeding_prevents_cold_builds_but_explicit_seed_checks_the_chosen_folder
- same root and folder → share work: tests/automatic.rs::repeated_requests_share_the_build_but_another_folder_gets_its_own_job
- different folder → separate job: tests/automatic.rs::repeated_requests_share_the_build_but_another_folder_gets_its_own_job
