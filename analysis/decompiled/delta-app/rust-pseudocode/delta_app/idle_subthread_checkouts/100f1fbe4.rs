// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::idle_subthread_checkouts::maintain
// Address: 0x100f1fbe4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app24idle_subthread_checkouts8maintain(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: *mut u32, mut a4: *mut ())
{
  let mut v1: u32; // w24
  let mut v2: u32; // w25
  let mut v3: [u8; 16]; // q1 | stack - 0x21a8 | x1:x0
  let mut v4: u64; // d0 | stack - 0x2250
  let mut v5: [u8; 16]; // d0 | q0 | ram 0x10780dc80 | stack - 0x21c0
  let mut v6: [u8; 16]; // q0 | stack - 0x2228
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut [u8; 16]; // x0 | x23
  let mut v9: *mut u64; // x0
  let mut v10: *mut struct_33; // x0 | x28
  let mut v11: *mut struct_34; // x0
  let mut v12: *mut i64; // stack - 0x21c0 | x28
  let mut v13: [u8; 16]; // d0 | q0 | x1:x0
  let mut v14: u64; // q0 | stack - 0x2248
  let mut v15: u64; // d1 | stack - 0x2240
  let mut v16: u64; // q1 | stack - 0x2238
  let mut v17: [u8; 16]; // q2 | stack - 0x2218
  let mut v18: [u8; 16]; // q1 | stack - 0x2208
  let mut v19: u64; // d0 | stack - 0x21f8
  let mut v20: u64; // q0 | stack - 0x21f0
  let mut v21: u64; // d0 | stack - 0x21e8
  let mut v22: u64; // q0 | stack - 0x21e0
  let mut v23: u64; // d2 | stack - 0x21d8
  let mut v24: u64; // q2 | stack - 0x21d0
  let mut v25: u64; // stack - 0x21c8 | x8
  let mut v26: *mut u64; // stack - 0x21b0 | x0
  let mut v27: u64; // stack - 0x21a8
  let mut v28: u64; // stack - 0x2060
  let mut v29: u64; // stack - 0x1060
  let mut v30: [u8; 16]; // q0 | stack - 0x2228 | stack - 0xd0
  let mut v31: [u8; 16]; // q2 | stack - 0x2218 | stack - 0xc0
  let mut v32: [u8; 16]; // q1 | stack - 0x2208 | stack - 0xb0
  let mut v33: u64; // d0 | stack - 0x21f8 | stack - 0xa0
  let mut v34: u64; // q0 | stack - 0x21f0 | stack - 0x98
  let mut v35: u64; // d0 | stack - 0x21e8 | stack - 0x90
  let mut v36: u64; // q0 | stack - 0x21e0 | stack - 0x88
  let mut v37: u64; // d2 | stack - 0x21d8 | stack - 0x80
  let mut v38: u64; // q2 | stack - 0x21d0 | stack - 0x78
  let mut v39: u64; // stack - 0x21c8 | stack - 0x70 | x8
  
  v29 = 0;
  v28 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
  if v8 != core::ptr::null_mut__ { // branch-flip
    v13._8_8_ = 1;
    v13._0_8_ = 1;
    *v8 = v13._0_16_;
    *(v8[1] as *mut u64) = 0;
    *(&mut v8[1][8] as *mut u64) = 0;
    *(v8[3] as *mut u64) = 0;
    *(&mut v8[3][8] as *mut u64) = 0;
    *(&mut v8[2][8] as *mut u64) = 0;
    v8[4][0] = 0;
    v7 = *(*v8 as *mut i64);
    *(*v8 as *mut i64) = v7 + 1;
    if v7 < 0 {
      (*(SoftwareBreakpoint(1,0x100f1fe60) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v1 = *a3;
    v2 = a3[1];
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v5,a3);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
    if v9 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100f1fe38 */ panic!("kuna: unstructured goto to label_100f1fe38");
    }
    v3._8_8_ = v27;
    v3._0_8_ = v26 as u64;
    *v9 = v5._0_8_;
    v9[1] = v5._8_8_;
    *(&mut v9[2] as *mut [u8; 16]) = v3._0_16_;
    v9[4] = v8 as u64;
    v5._0_16_ = dat_10780dc80;
    v26 = v9;
    v27 = 0x1095573f0;
    v13._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App16new_subscription(a4,v1,v2,v5);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v4,a3);
    v7 = **((a4 as i64 + 0x278) as *mut *mut i64);
    **((a4 as i64 + 0x278) as *mut *mut i64) = v7 + 1;
    if v7 < 0 {
      (*(SoftwareBreakpoint(1,0x100f1fe60) as *mut *const ()))();
      return;
    }
    v12 = *(*((a4 as i64 + 0x278) as *mut [u8; 16]) as *mut *mut i64);
    v5._0_16_ = *((a4 as i64 + 0x278) as *mut [u8; 16]);
    v3._0_16_ = (**((*((a4 as i64 + 0x280) as *mut i64) + 0x48) as *mut *mut *const ()))(v12 as i64 + (*((*((a4 as i64 + 0x280) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
    v7 = *v12;
    *v12 = v7 + -1;
    LORelease();
    if v7 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v5);
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v6,a4,0x109568ef0);
    v33 = v19;
    v34 = v20;
    v35 = v21;
    v36 = v22;
    v37 = v23;
    v38 = v24;
    v39 = v25;
    v30._0_16_ = v6._0_16_;
    v31._0_16_ = v17._0_16_;
    v32._0_16_ = v18._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21c0,0x10) as *mut struct_33;
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100f1fe44 */ panic!("kuna: unstructured goto to label_100f1fe44");
    }
    (*v10).field_0x0 = a2;
    (*v10).field_0x8 = v8;
    (*v10).field_0x10 = 0;
    (*v10).field_0x18 = SUB168(v3._0_16_,0);
    (*v10).field_0x20 = SUB168(v3._0_16_,8);
    (*v10).field_0x28 = a1;
    (*v10).field_0x30 = v4;
    (*v10).field_0x38 = v14;
    (*v10).field_0x40 = v15;
    (*v10).field_0x48 = v16;
    (*v10).field_0x50 = SUB168(v13._0_16_,0);
    (*v10).field_0x58 = SUB168(v13._0_16_,8);
    memcpy((*v10).field_0x60,v5,0x2158);
    (*v10).field_0x21b8 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_34;
    if v11 != core::ptr::null_mut__ {
      (*v11).field_0x0 = v10 as *mut u64;
      (*v11).field_0x8 = 0x109561820;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(a0,a4 as i64 + 0x298,v11,0x109561270,0x109568ef0);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_100f1fe38:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_100f1fe44:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x21c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(SoftwareBreakpoint(1,0x100f1fe60) as *mut *const ()))();
  return;
}
