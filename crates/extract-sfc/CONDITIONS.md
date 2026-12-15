# extract-sfc

## extract_script_block
- Extracts the block with the kernel at block relative lines → tests/contracts/extract_script_block.rs::extracts_the_block_with_the_kernel_at_block_relative_lines
- A block the kernel declines gives a warning only → tests/contracts/extract_script_block.rs::a_block_the_kernel_declines_gives_a_warning_only

## fold_script_result
- Drops the block file and moves the rest down into the component → tests/contracts/fold_script_result.rs::drops_the_block_file_and_moves_the_rest_down_into_the_component
- A module level block keeps its calls on the file → tests/contracts/fold_script_result.rs::a_module_level_block_keeps_its_calls_on_the_file
- A per instance block gives its top level doing to the component → tests/contracts/fold_script_result.rs::a_per_instance_block_gives_its_top_level_doing_to_the_component

## script_blocks
- Finds each block with its attributes and content line → tests/contracts/script_blocks.rs::finds_each_block_with_its_attributes_and_content_line
- Needs a space before attributes and takes whitespace before the closing bracket → tests/contracts/script_blocks.rs::needs_a_space_before_attributes_and_takes_whitespace_before_the_closing_bracket
- A self closing script is no block and does not run on to the next close → tests/contracts/script_blocks.rs::a_self_closing_script_is_no_block_and_does_not_run_on_to_the_next_close

## covered_lines
- Body ranges include both ends and skip empty tags → tests/markup.rs::body_ranges_include_both_ends_and_skip_empty_tags

## expression_calls
- Expressions keep offsets and dotted names → tests/markup.rs::expressions_keep_offsets_and_dotted_names

## markup_ref
- Markup references carry the origin → tests/markup.rs::markup_references_carry_the_origin

## pascal_tag_refs
- Tags skip builtins closing tags and covered lines → tests/markup.rs::tags_skip_builtins_closing_tags_and_covered_lines

## sfc_skeleton
- Empty component starts with one containment edge → tests/markup.rs::empty_component_starts_with_one_containment_edge
