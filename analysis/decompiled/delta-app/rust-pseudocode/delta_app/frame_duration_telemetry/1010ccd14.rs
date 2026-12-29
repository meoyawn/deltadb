// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::frame_duration_telemetry::start
// Address: 0x1010ccd14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app24frame_duration_telemetry5start(mut a0: *mut u64) // return-dupe x2
{
  let mut v1: u64; // d0 | stack - 0xa8
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut struct_28; // x0 | x22
  let mut v4: *mut u64; // x0 | x1 | x19 | x20
  let mut v5: *mut u64; // x0
  let mut v6: *mut u64; // x0 | x20
  let mut v7: *mut i64; // d0 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0xc0 | x1:x0
  let mut v9: [u8; 12]; // w1:x0
  let mut v10: u64; // q0 | stack - 0xa0
  let mut v11: u64; // d1 | stack - 0x98
  let mut v12: u64; // q1 | stack - 0x90
  let mut v13: [u8; 16]; // q1 | stack - 0x88
  let mut v14: [u8; 16]; // q0 | stack - 0x78
  let mut v15: u64; // d0 | stack - 0x68
  let mut v16: u64; // q0 | stack - 0x60
  let mut v17: u64; // d1 | stack - 0x58
  let mut v18: u64; // q1 | stack - 0x50
  let mut v19: u64; // stack - 0x48 | x8
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v1,a0,0x10957d118);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x98,8) as *mut struct_28;
  if v3 != core::ptr::null_mut__ { // branch-flip
    (*v3).field_0x40 = v15;
    (*v3).field_0x48 = v16;
    (*v3).field_0x50 = v17;
    (*v3).field_0x58 = v18;
    (*v3).field_0x60 = v19;
    (*v3).field_0x0 = v1;
    (*v3).field_0x8 = v10;
    (*v3).field_0x10 = v11;
    (*v3).field_0x18 = v12;
    *((*v3).field_0x20 as *mut [u8; 16]) = v13._0_16_;
    *(&mut (*v3).field_0x20[0x10] as *mut [u8; 16]) = v14._0_16_;
    (*v3).field_0x90 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v4 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010ccea8 */ panic!("kuna: unstructured goto to label_1010ccea8");
    }
    *v4 = v3 as u64;
    v4[1] = 0x109570260;
    v8 = *(&mut a0[0x55] as *mut [u8; 16]);
    v7 = SUB168(v8,0);
    v2 = *v7;
    *v7 = v2 + 1;
    if v2 < 0 {
      (*(SoftwareBreakpoint(1,0x1010ccec4) as *mut *const ()))(); // jump-as-call
      return;
    }
    v9 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if a0 == core::ptr::null_mut__ {
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *a0 = s_109525388 as u64;
    a0[1] = 0x111;
    a0[2] = 0;
    *(&mut a0[4] as *mut u8) = 0;
    a0[5] = 0x10957d118;
    a0[6] = SUB128(v9,0);
    *(&mut a0[7] as *mut i32) = SUB124(v9,8);
    *(&mut a0[8] as *mut [u8; 16]) = v8;
    v5 = (*dat_1099fced8)() as *mut u64;
    v6 = v4;
    if *(&mut v5[1] as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_1010cce30 */ panic!("kuna: unstructured goto to label_1010cce30");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x98);
// label_1010ccea8:
    v5 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10) as *mut u64;
  }
  v5 = __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs8hsSsqM5tuH_9delta_app(v5,0) as *mut u64;
// label_1010cce30:
  a0[10] = *v5;
  a0[0xb] = v6 as u64;
  a0[0xc] = 0x109570280;
  a0[0xd] = 0x10957d118;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs8hsSsqM5tuH_9delta_app(a0,0);
  v8 = __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detachedzECs8hsSsqM5tuH_9delta_app(a0);
  v4 = SUB168(v8,8);
  if SUB168(v8,0) == 0 {
    return;
  }
  if *v4 as *mut *const () != core::ptr::null_mut__ {
    (*(*v4 as *mut *const ()))();
  }
  if v4[1] == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v8,0),v4[1],v4[2]);
  return;
}
