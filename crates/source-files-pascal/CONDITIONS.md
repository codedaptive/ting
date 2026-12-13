# Source pascal

- is_pascal_system_name accepts intrinsics, library routines and types → tests/intrinsics.rs::intrinsics_sysutils_routines_and_typecast_types_are_system_names
- is_pascal_system_name rejects mixed case and unknown names → tests/intrinsics.rs::a_name_not_lowercased_or_not_listed_is_not_a_system_name
