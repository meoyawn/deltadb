// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::model_fallback_info_banner
// Address: 0x1025fdaec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view26model_fallback_info_banner(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q1
  let mut v2: [u8; 16]; // q0 | stack - 0xa8 | stack - 0xb0
  let mut v3: [u8; 8]; // stack - 0xf0 | w8
  let mut v4: [u8; 8]; // stack - 0xd8 | w8
  let mut v5: *mut u8; // d0 | d1 | sp | stack - 0x60 | stack - 0x90 | x1
  let mut v6: *mut u8; // stack - 0x50 | stack - 0xc0 | x23
  let mut v7: u64; // stack - 0xa8
  let mut v8: i64; // stack - 0x78 | x1
  let mut v9: [*mut i64; 2]; // stack - 0xd0 | x8
  let mut v10: [*mut i64; 2]; // stack - 0xe8 | x8
  let mut v11: i64; // tmp_ldxn | x8
  let mut v12: *mut *const (); // stack - 0xb8
  let mut v13: u64; // stack - 0xb0
  let mut v14: u64; // d0 | stack - 0xa0
  let mut v15: u64; // q0 | stack - 0x98
  let mut v16: *mut u8; // d0 | d1 | stack - 0x60 | stack - 0x90
  let mut v17: *mut *const (); // q0 | q1 | stack - 0x58 | stack - 0x88
  let mut v18: *mut u8; // stack - 0x50 | stack - 0x80 | x8
  let mut v19: u64; // stack - 0x70 | x20
  let mut v20: u64; // stack - 0x68 | x1
  let mut v21: *mut *const (); // q0 | q1 | stack - 0x58 | stack - 0x88 | x20
  let mut v22: *mut u8; // stack - 0x50 | stack - 0x80 | stack - 0xc0 | x1 | x23 | x8
  let mut v23: *mut *const (); // stack - 0x48
  
  __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector22abbreviated_model_name(v3,a1);
  __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector22abbreviated_model_name(v4,a2);
  v12 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v6 = v4;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x109397868,&mut v6);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7,v21,v22);
  if v5 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v5,1);
  }
  v6 = core::ptr::null_mut__;
  v12 = 0x8 as *mut *const ();
  v13 = 0;
  v21 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v23 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = v3;
  v22 = v4;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x109397877,&mut v5);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v5,v19,v20);
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v8,1);
  }
  v16 = v5;
  v17 = v21;
  v18 = v22;
  *(a0[2] as *mut u64) = v14;
  *(&mut a0[2][8] as *mut u64) = v15;
  *(a0[3] as *mut *mut u8) = v5;
  *(&mut a0[3][8] as *mut *mut *const ()) = v21;
  *(a0[4] as *mut *mut u8) = v22;
  v1._8_8_ = v12 as u64;
  v1._0_8_ = v6 as u64;
  v2._8_8_ = v7;
  v2._0_8_ = v13;
  *a0 = v1._0_16_;
  a0[1] = v2._0_16_;
  if 0x19 <= v4[0] {
    v11 = *v9[0];
    *v9[0] = v11 + -1;
    LORelease();
    if v11 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v9);
    }
  }
  if v3[0] <= 0x18 {
    return;
  }
  v11 = *v10[0];
  *v10[0] = v11 + -1;
  LORelease();
  if v11 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v10);
  return;
}
