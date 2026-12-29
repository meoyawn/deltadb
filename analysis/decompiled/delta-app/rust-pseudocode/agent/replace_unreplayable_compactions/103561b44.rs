// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::replace_unreplayable_compactions
// Address: 0x103561b44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent32replace_unreplayable_compactions(mut a0: *mut ()) // return-dupe
{
  let mut v1: *mut i64; // stack - 0x90 | x8
  let mut v2: [u8; 16]; // q0 | stack - 0x88
  let mut v3: *mut u8; // sp | stack - 0x70 | x23
  let mut v4: *mut i64; // x20 | x26 | x27
  let mut v5: i64; // x21
  let mut v6: *mut i64; // x20 | x26
  let mut v7: *mut i64; // x20 | x26
  let mut v8: i64; // stack - 0x78 | x8
  let mut v9: *mut *const (); // stack - 0x68
  
  if *((a0 as i64 + 0x10) as *mut i64) == 0 {
    return;
  }
  v5 = *((a0 as i64 + 0x10) as *mut i64) * 0xa0;
  v4 = *((a0 as i64 + 8) as *mut *mut i64);
  v6 = *((a0 as i64 + 8) as *mut *mut i64);
  loop {
    v7 = &mut v6[0x14];
    if (*v6 == -0x7ffffffffffffffa && ((*(&mut v4[1] as *mut [u8; 16]))[0] != 0xfe)) {
      v1 = &mut v4[9];
      v9 = __RNvXs1j_NtCs8Mbv00yxnRz_4core3fmtQINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_7Display3fmtCsdNV5Aq88hmr_5agent;
      v3 = &mut v1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10938f911,&mut v3);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v4);
      *v4 = -0x8000000000000000;
      *(&mut v4[1] as *mut [u8; 16]) = v2._0_16_;
      v4[3] = v8;
    }
    v5 -= 0xa0;
    v4 = v7;
    v6 = v7;
    if !(v5 != 0) {
      break;
    }
  }
  return;
}
