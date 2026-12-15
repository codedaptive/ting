# extract-walkers

## non_kernel_walker_extractor
- Each supported native language selects its language hooks → tests/contracts/routes.rs::non_kernel_walker_extractor_picks_the_walker_by_language_path_and_content
- Pascal forms bypass the walker regardless of extension case → tests/contracts/routes.rs::non_kernel_walker_extractor_picks_the_walker_by_language_path_and_content
- Bare CFML and CFScript use script hooks → tests/contracts/routes.rs::non_kernel_walker_extractor_picks_the_walker_by_language_path_and_content
- Tag-based CFML and CFScript bypass script hooks → tests/contracts/routes.rs::non_kernel_walker_extractor_picks_the_walker_by_language_path_and_content
- Kernel, component and file-level languages have no native walker → tests/contracts/routes.rs::non_kernel_walker_extractor_picks_the_walker_by_language_path_and_content
