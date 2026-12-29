// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::global_rules_settings::GlobalRulesSettingsView>::reload_status
// Address: 0x1005ba850; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app21global_rules_settingsNtB2_23GlobalRulesSettingsView13reload_status(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0xd8
  let mut v2: [u8; 16]; // stack - 0xe8
  let mut v3: i64; // tmp_ldxn | x24 | x8
  let mut v4: *mut (); // x0 | x21
  let mut v5: *mut struct_29; // x0 | x25
  let mut v6: *mut struct_30; // x0
  let mut v7: u64; // x19
  let mut v8: *mut (); // x22
  let mut v9: *mut (); // x24
  let mut v10: *mut i64; // x26
  let mut v11: u64; // x27
  let mut v12: u64; // x28
  let mut v13: [u8; 16]; // q0
  let mut v14: u64; // d8
  let mut v15: [u8; 16]; // q2 | stack - 0xc8
  let mut v16: [u8; 16]; // q4 | stack - 0xb8
  let mut v17: [u8; 16]; // q3 | stack - 0xa8
  let mut v18: u64; // d1 | stack - 0x98
  let mut v19: u64; // q1 | stack - 0x90
  let mut v20: u64; // d2 | stack - 0x88
  let mut v21: u64; // q2 | stack - 0x80
  let mut v22: u64; // stack - 0x78 | x8
  
  v10 = *((a0 as i64 + 0x60) as *mut *mut i64);
  v3 = *v10;
  *v10 = v3 + 1;
  if v3 < 0 {
    (*(SoftwareBreakpoint(1,0x1005baa64) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v11 = *((a0 as i64 + 0x68) as *mut u64);
  v7 = *((a0 as i64 + 0x10) as *mut u64);
  if v7 != 0 { // branch-flip
    v8 = *((a0 as i64 + 8) as *mut *mut ());
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1) as *mut ();
    if v4 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v7);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    memcpy(v4,v8,v7);
    if *((a0 as i64 + 0x18) as *mut i64) == -1 {
      /* kuna: unstructured goto to label_1005ba920 */ panic!("kuna: unstructured goto to label_1005ba920");
    }
// label_1005ba8cc:
    v8 = *((a0 as i64 + 0x28) as *mut *mut ());
    if v8 != core::ptr::null_mut__ { // branch-flip
      v9 = *((a0 as i64 + 0x20) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
      if a0 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v8);
      }
      memcpy(a0,v9,v8 as u64);
      v14 = a1[1];
      v12 = a1[2];
    }
    else {
      a0 = 0x1 as *mut ();
      v14 = a1[1];
      v12 = a1[2];
    }
  }
  else {
    v4 = 0x1 as *mut ();
    if *((a0 as i64 + 0x18) as *mut i64) != -1 {
      /* kuna: unstructured goto to label_1005ba8cc */ panic!("kuna: unstructured goto to label_1005ba8cc");
    }
// label_1005ba920:
    v8 = 0xffffffffffffffff as *mut ();
    v14 = a1[1];
    v12 = a1[2];
  }
  if (v12 == 0xffffffffffffffff || (v3 = *((v12 + 8) as *mut i64), *((v12 + 8) as *mut i64) = v3 + 1, 0 <= v3)) {
    v3 = *a1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v1,v3,0x109523308);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8) as *mut struct_29;
    if v5 != core::ptr::null_mut__ { // branch-flip
      (*v5).field_0x40 = v14;
      v13 = *(&mut a1[3] as *mut [u8; 16]);
      *(&mut (*v5).field_0x50[0x40] as *mut [u8; 16]) = v17._0_16_;
      (*v5).field_0xa0 = v18;
      (*v5).field_0xa8 = v19;
      (*v5).field_0xb0 = v20;
      (*v5).field_0xb8 = v21;
      *((*v5).field_0x50 as *mut [u8; 16]) = v13;
      *(&mut (*v5).field_0x50[0x10] as *mut [u8; 16]) = v1._0_16_;
      (*v5).field_0x0 = v7;
      (*v5).field_0x8 = v4;
      (*v5).field_0x10 = v7;
      (*v5).field_0x18 = v8;
      (*v5).field_0x20 = a0;
      (*v5).field_0x28 = v8;
      (*v5).field_0x30 = v10;
      (*v5).field_0x38 = v11;
      (*v5).field_0x48 = v12;
      (*v5).field_0xc0 = v22;
      *(&mut (*v5).field_0x50[0x20] as *mut [u8; 16]) = v15._0_16_;
      *(&mut (*v5).field_0x50[0x30] as *mut [u8; 16]) = v16._0_16_;
      (*v5).field_0x308 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_30;
      if v6 != core::ptr::null_mut__ {
        (*v6).field_0x0 = v5 as *mut u64;
        (*v6).field_0x8 = 0x10951b588;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(v2,v3 + 0x298,v6,0x109519cd8,0x109523308);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(v2);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x310);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(SoftwareBreakpoint(1,0x1005baa64) as *mut *const ()))();
  return;
}
