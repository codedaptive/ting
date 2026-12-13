//! `rust_std_methods`: std inherent functions and wrapper-owned methods precede project trait impls.

const RC: &str = "new new_cyclic new_uninit new_uninit_slice new_zeroed pin try_new try_unwrap into_inner unwrap_or_clone into_raw as_ptr from_raw increment_strong_count decrement_strong_count downgrade weak_count strong_count get_mut make_mut ptr_eq downcast assume_init";
const PIN: &str = "as_ref as_mut as_deref_mut set get_ref get_mut get_unchecked_mut into_ref map_unchecked map_unchecked_mut";
const POINTER: &str = "clone clone_from as_ref borrow deref fmt eq ne partial_cmp lt le gt ge cmp max min clamp hash into try_into to_string";
const INHERENT: &[(&str, &str)] = &[
    ("Rc", RC), ("Arc", RC),
    ("Weak", "new upgrade strong_count weak_count as_ptr into_raw from_raw ptr_eq"),
    ("Box", "new new_uninit new_uninit_slice new_zeroed pin try_new from_raw into_raw from_non_null into_non_null leak into_pin into_boxed_slice into_inner as_ptr as_mut_ptr downcast assume_init write"),
    ("NonNull", "new new_unchecked dangling as_ptr as_ref as_mut cast add sub offset byte_add byte_sub byte_offset offset_from read read_unaligned read_volatile write write_bytes write_unaligned write_volatile replace swap copy_to copy_from copy_to_nonoverlapping copy_from_nonoverlapping drop_in_place from_ref from_mut slice_from_raw_parts len addr with_addr map_addr align_offset is_aligned"),
    ("Pin", "new new_unchecked into_inner into_inner_unchecked static_ref static_mut"),
    ("Cell", "new set swap replace into_inner get update as_ptr get_mut from_mut take"),
    ("RefCell", "new into_inner replace replace_with swap borrow try_borrow borrow_mut try_borrow_mut as_ptr get_mut take"),
    ("Mutex", "new lock try_lock is_poisoned clear_poison into_inner get_mut"),
    ("RwLock", "new read try_read write try_write is_poisoned clear_poison into_inner get_mut"),
    ("Vec", "new with_capacity from_raw_parts capacity reserve reserve_exact try_reserve try_reserve_exact shrink_to_fit shrink_to into_boxed_slice truncate as_slice as_mut_slice as_ptr as_mut_ptr set_len swap_remove insert remove retain retain_mut dedup_by_key dedup_by dedup push pop pop_if append drain clear len is_empty split_off resize_with resize leak spare_capacity_mut extend_from_slice extend_from_within splice extract_if into_flattened"),
    ("String", "new with_capacity from_utf8 from_utf8_lossy from_utf8_unchecked from_utf16 from_utf16_lossy from_raw_parts into_bytes as_str as_mut_str push_str extend_from_within capacity reserve reserve_exact try_reserve try_reserve_exact shrink_to_fit shrink_to push as_bytes truncate pop remove retain insert insert_str as_mut_vec len is_empty split_off clear drain replace_range into_boxed_str leak"),
    ("Option", "is_some is_some_and is_none is_none_or as_ref as_mut as_pin_ref as_pin_mut as_slice as_mut_slice expect unwrap unwrap_or unwrap_or_else unwrap_or_default unwrap_unchecked map inspect map_or map_or_else ok_or ok_or_else as_deref as_deref_mut iter iter_mut and and_then filter or or_else xor insert get_or_insert get_or_insert_default get_or_insert_with take take_if replace zip unzip copied cloned transpose flatten"),
    ("Result", "is_ok is_ok_and is_err is_err_and ok err as_ref as_mut map map_or map_or_else map_err inspect inspect_err as_deref as_deref_mut iter iter_mut expect unwrap unwrap_or_default expect_err unwrap_err into_ok into_err and and_then or or_else unwrap_or unwrap_or_else unwrap_unchecked unwrap_err_unchecked copied cloned transpose flatten"),
];

/// Whether std itself answers `method` on `owner`; `wrapper` asks only what precedes deref.
pub fn rust_std_methods(owner: &str, method: &str, wrapper: bool) -> bool {
    if wrapper {
        return wrapper_has(owner, method);
    }
    INHERENT
        .iter()
        .find(|(n, _)| *n == owner)
        .is_some_and(|(_, names)| has(names, method))
        || (owner == "Pin" && has(PIN, method))
}

fn has(names: &str, method: &str) -> bool {
    names.split_whitespace().any(|n| n == method)
}

/// The methods each wrapper answers itself before deref, as the name lists they are the union of.
const WRAPPED: &[(&[&str], &[&str])] = &[
    (&["Pin"], &[PIN, "deref deref_mut fmt eq ne partial_cmp lt le gt ge cmp max min clamp hash into try_into to_string"]),
    (&["Box"], &[POINTER, "as_mut borrow_mut deref_mut"]),
    (&["Rc", "Arc"], &[POINTER]),
    (&["ManuallyDrop"], &[POINTER, "deref_mut"]),
    (&["Cow"], &[POINTER, "into_owned to_mut is_borrowed is_owned"]),
    (&["MutexGuard", "RwLockWriteGuard", "RefMut"], &["deref deref_mut fmt"]),
    (&["RwLockReadGuard", "Ref"], &["deref fmt"]),
];

fn wrapper_has(owner: &str, method: &str) -> bool {
    WRAPPED
        .iter()
        .find(|(owners, _)| owners.contains(&owner))
        .is_some_and(|(_, lists)| lists.iter().any(|names| has(names, method)))
}
