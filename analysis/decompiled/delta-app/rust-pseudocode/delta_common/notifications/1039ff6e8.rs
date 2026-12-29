// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::notifications::Notifications>::mark_notifications_read
// Address: 0x1039ff6e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs5yj3heXl1W2_12delta_common13notificationsNtB5_13Notifications23mark_notifications_read(mut a0: *mut struct_166, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut u64)
{
  let mut v1: u64; // d0 | stack - 0x268
  let mut v2: [u8; 272]; // stack - 0x200
  let mut v3: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v4: i64; // q0 | tmp_ldxn | x8
  let mut v5: *mut struct_165; // x0 | x24
  let mut v6: *mut u64; // x0
  let mut v7: *mut u64; // x0 | x21
  let mut v8: i64; // x25
  let mut v9: *mut i64; // x25
  let mut v10: *mut i64; // x0 | x22 | x26
  let mut v11: u64; // x26
  let mut v12: i64; // x28
  let mut v13: i64; // d1
  let mut v14: i64; // q1
  let mut v15: i64; // d8
  let mut v16: [u8; 12]; // w1:x0
  let mut v17: u64; // q0 | stack - 0x260
  let mut v18: u64; // d1 | stack - 0x258
  let mut v19: u64; // q1 | stack - 0x250
  let mut v20: [u8; 16]; // q1 | stack - 0x248
  let mut v21: [u8; 16]; // q0 | stack - 0x238
  let mut v22: u64; // d0 | stack - 0x228
  let mut v23: u64; // q0 | stack - 0x220
  let mut v24: u64; // d1 | stack - 0x218
  let mut v25: u64; // q1 | stack - 0x210
  let mut v26: u64; // stack - 0x208 | x8
  let mut v27: u64; // d0 | stack - 0x268 | stack - 0xf0
  let mut v28: u64; // q0 | stack - 0x260 | stack - 0xe8
  let mut v29: u64; // d1 | stack - 0x258 | stack - 0xe0
  let mut v30: u64; // q1 | stack - 0x250 | stack - 0xd8
  let mut v31: [u8; 16]; // q1 | stack - 0x248 | stack - 0xd0
  let mut v32: [u8; 16]; // q0 | stack - 0x238 | stack - 0xc0
  let mut v33: u64; // d0 | stack - 0x228 | stack - 0xb0
  let mut v34: u64; // q0 | stack - 0x220 | stack - 0xa8
  let mut v35: u64; // d1 | stack - 0x218 | stack - 0xa0
  let mut v36: u64; // q1 | stack - 0x210 | stack - 0x98
  let mut v37: u64; // stack - 0x208 | stack - 0x90 | x8
  
  if *((a1 as i64 + 0xb8) as *mut u8) & 1 == 0 {
    (*a0).field_0x0 = 1;
    (*a0).field_0x8 = core::ptr::null_mut__;
    if *a2 != 0 {
      return;
    }
    if a2[1] == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[2],a2[1] << 4,0x10); // tail-call
    return;
  }
  v8 = *((a1 as i64 + 0xb0) as *mut i64);
  v10 = *((a1 as i64 + 0x60) as *mut *mut i64);
  v3 = *v10;
  *v10 = v3 + 1;
  if v3 < 0 {
    (*(SoftwareBreakpoint(1,0x1039ff948) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v12 = *((a1 as i64 + 0x68) as *mut i64);
  v15 = a3[1];
  v3 = a3[2];
  if (v3 != -1 && (v4 = *((v3 + 8) as *mut i64), *((v3 + 8) as *mut i64) = v4 + 1, v4 < 0)) {
    (*(SoftwareBreakpoint(1,0x1039ff948) as *mut *const ()))();
    return;
  }
  v7 = *a3 as *mut u64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v1,v7,0x10975a838);
  v33 = v22;
  v34 = v23;
  v35 = v24;
  v36 = v25;
  v37 = v26;
  v27 = v1;
  v28 = v17;
  v29 = v18;
  v30 = v19;
  v31._0_16_ = v20._0_16_;
  v32._0_16_ = v21._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e0,0x10) as *mut struct_165;
  if v5 != core::ptr::null_mut__ { // branch-flip
    v4 = a2[1];
    v13 = a2[2];
    v14 = a2[3];
    (*v5).field_0x0 = *a2;
    (*v5).field_0x8 = v4;
    (*v5).field_0x10 = v13;
    (*v5).field_0x18 = v14;
    (*v5).field_0x20 = v10;
    (*v5).field_0x28 = v12;
    (*v5).field_0x30 = v8;
    (*v5).field_0x40 = v15;
    (*v5).field_0x48 = v3;
    v3 = a3[4];
    (*v5).field_0x50 = a3[3];
    (*v5).field_0x58 = v3;
    memcpy((*v5).field_0x60,v2,0x178);
    (*v5).field_0x1d8 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1039ff92c */ panic!("kuna: unstructured goto to label_1039ff92c");
    }
    *v10 = v5 as i64;
    v10[1] = 0x109759c58;
    v9 = v7[0x55] as *mut i64;
    v3 = *v9;
    *v9 = v3 + 1;
    if v3 < 0 {
      (*(SoftwareBreakpoint(1,0x1039ff948) as *mut *const ()))();
      return;
    }
    v11 = v7[0x56];
    v16 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if v7 == core::ptr::null_mut__ {
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v7 = 0x109756538;
    v7[1] = 0x111;
    v7[2] = 0;
    *(&mut v7[4] as *mut u8) = 0;
    v7[5] = 0x10975a838;
    v7[6] = SUB128(v16,0);
    *(&mut v7[7] as *mut i32) = SUB124(v16,8);
    v7[8] = v9 as u64;
    v7[9] = v11;
    v6 = (*dat_1099fced8)() as *mut u64;
    a2 = v10;
    if *(&mut v6[1] as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_1039ff888 */ panic!("kuna: unstructured goto to label_1039ff888");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x1e0);
// label_1039ff92c:
    v6 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10) as *mut u64;
  }
  v6 = __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs5yj3heXl1W2_12delta_common(v6,0) as *mut u64;
// label_1039ff888:
  v7[10] = *v6;
  v7[0xb] = a2 as u64;
  v7[0xc] = 0x109759c18;
  v7[0xd] = 0x10975a838;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs5yj3heXl1W2_12delta_common(v7,0);
  (*a0).field_0x0 = 2;
  (*a0).field_0x8 = v7;
  return;
}
