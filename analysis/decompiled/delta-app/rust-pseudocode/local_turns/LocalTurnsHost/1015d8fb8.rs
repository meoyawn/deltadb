// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::LocalTurnsHost>::build_thread_resolver
// Address: 0x1015d8fb8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21build_thread_resolver(mut a0: i64)
{
  let mut v1: u64; // d0 | stack - 0x50
  let mut v2: *mut u64; // x0
  let mut v3: i64; // tmp_ldxn | x8 | x9
  let mut v4: *mut i64; // x19
  let mut v5: u64; // x20
  let mut v6: *mut i64; // x21
  let mut v7: u64; // q0 | stack - 0x48
  let mut v8: u64; // d1 | stack - 0x40
  let mut v9: u64; // q1 | stack - 0x38
  
  v3 = **((a0 + 0x14a0) as *mut *mut i64);
  **((a0 + 0x14a0) as *mut *mut i64) = v3 + 1;
  if v3 != -1 {
    v5 = *((a0 + 0x14a0) as *mut u64);
    v6 = *((a0 + 0x13f8) as *mut *mut i64);
    v4 = *((a0 + 0x1400) as *mut *mut i64);
    v3 = *v6;
    *v6 = v3 + 1;
    if v3 != -1 {
      if v4 != core::ptr::null_mut__ {
        v3 = *v4;
        *v4 = v3 + 1;
        if v3 < 0 {
          (*(SoftwareBreakpoint(1,0x1015d9088) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
      }
      (**((*((a0 + 0x1500) as *mut i64) + 0x138) as *mut *mut *const ()))(&mut v1,*((a0 + 0x14f8) as *mut i64) + (*((*((a0 + 0x1500) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
      if v2 != core::ptr::null_mut__ {
        *v2 = 1;
        v2[1] = 1;
        v2[2] = v5;
        v2[3] = v6 as u64;
        v2[4] = v4 as u64;
        v2[5] = v1;
        v2[6] = v7;
        v2[7] = v8;
        v2[8] = v9;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  (*(SoftwareBreakpoint(1,0x1015d9088) as *mut *const ()))();
  return;
}
