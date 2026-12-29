// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::custom::CustomProvider>::retire
// Address: 0x102dcf714; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider6retire(mut a0: *mut (), mut a1: *mut struct_20)
{
  let mut v1: i64; // x22
  let mut v2: i64; // tmp_ldxn | x21 | x8
  let mut v3: i64; // x23
  let mut v4: *mut i64; // x25 | x8
  let mut v5: i64; // x26
  let mut v6: *mut u64; // x27
  
  *((a0 as i64 + 0x158) as *mut u8) = 1;
  v2 = *((a0 as i64 + 0x50) as *mut i64);
  v1 = *((a0 as i64 + 0x58) as *mut i64);
  *((a0 as i64 + 0x58) as *mut u64) = 0;
  if v1 != 0 {
    v3 = 0;
    loop {
      v4 = (v2 + v3 * 0x48) as *mut i64;
      if *v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[1],*v4,1);
      }
      v5 = v4[5];
      if v5 != 0 {
        v6 = (v4[4] + 8) as *mut u64;
        loop {
          if v6[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v6,v6[-1],1);
          }
          v6 = &mut v6[3];
          v5 -= 1;
          if !(v5 != 0) {
            break;
          }
        }
      }
      if v4[3] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[4],v4[3] * 0x18,8);
      }
      v3 += 1;
      if !(v3 != v1) {
        break;
      }
    }
  }
  v4 = *(((a0 as i64 + 0xf0) as *mut u64) as *mut *mut i64);
  if v4 != core::ptr::null_mut__ {
    v2 = *v4;
    *v4 = v2 + -1;
    LORelease();
    if v2 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a0 as i64 + 0xf0) as *mut u64);
    }
  }
  *((a0 as i64 + 0xf0) as *mut u64) = 0;
  __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider14rebuild_models(a0);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify((*a1).field_0x0,(*a1).field_0x8,(*a1).field_0xc); // tail-call
  return;
}
