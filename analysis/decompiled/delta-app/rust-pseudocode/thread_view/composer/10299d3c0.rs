// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::composer::select_model_error_report
// Address: 0x10299d3c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view8composer25select_model_error_report(mut a0: *mut ())
{
  let mut v1: [u8; 176]; // stack - 0x1a0
  let mut v2: [u8; 16]; // q0 | stack - 0x58
  let mut v3: i64; // stack - 0xf0 | x8
  let mut v4: *mut struct_16; // x0 | x20
  let mut v5: *mut u64; // x8
  let mut v6: i64; // stack - 0xe8 | x8
  let mut v7: i64; // stack - 0xe0 | x22 | x8
  let mut v8: u8; // stack - 0x78
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x58 | stack - 0x70
  let mut v10: u64; // stack - 0x48 | stack - 0x60 | x8 | x9
  let mut v11: u64; // stack - 0x48 | x8
  
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v1,0x107e51b2f as *mut u8,0x28,0x109651478);
  v8 = 0;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v2,0x107e51b57 as *mut u8,0xc);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_16;
  if v4 != core::ptr::null_mut__ {
    (*v4).field_0x0 = 1;
    (*v4).field_0x8 = 1;
    v9._0_16_ = v2._0_16_;
    v10 = v11;
    if v7 == v3 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v3);
    }
    v5 = (v6 + v7 * 0x28) as *mut u64;
    *v5 = v9._0_8_;
    v5[1] = v9._8_8_;
    v5[2] = v10;
    v5[3] = v4 as u64;
    v5[4] = 0x109643b68;
    v7 += 1;
    memcpy(a0,v1,0x130);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
