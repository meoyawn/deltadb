// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::background_terminals::BackgroundTerminals>::output_store
// Address: 0x10296b750; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8IpwkmZUuEM_11thread_view20background_terminalsNtB4_19BackgroundTerminals12output_store(mut a0: *mut struct_107)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut i64; // x1
  
  v2 = (*a0).field_0x8;
  v1 = *(*a0).field_0x0;
  *(*a0).field_0x0 = v1 + 1;
  if 0 <= v1 {
    v1 = *v2;
    *v2 = v1 + 1;
    if 0 <= v1 {
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x10296b77c) as *mut *const ()))(); // jump-as-call
  return;
}
