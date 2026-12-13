# Conditions

- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- Super self and class sends: tests/objc_call_shape.rs::super_self_and_class_sends
- C call syntax outside a message: tests/objc_call_shape.rs::c_call_syntax_outside_a_message
- Another receiver another language or kind has no shape: tests/objc_call_shape.rs::another_receiver_another_language_or_kind_has_no_shape
- Each shape admits what it can mean: tests/objc_site_admits.rs::each_shape_admits_what_it_can_mean
- Any site drops another source files global: tests/objc_site_admits.rs::any_site_drops_another_source_files_global
