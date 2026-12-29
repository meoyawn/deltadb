// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::skills_settings::SkillsSettingsPage>::open_path_in_zed
// Address: 0x1010afa64; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app15skills_settingsNtB2_18SkillsSettingsPage16open_path_in_zed(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut u64, mut a3: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x77 | stack - 0x78
  let mut v2: [u8; 16]; // q1 | stack - 0xe0
  let mut v3: u8; // stack - 0x78
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut [u8; 16]; // x0 | x21
  let mut v6: *mut struct_157; // x0 | x24
  let mut v7: *mut struct_156; // x0 | x25
  let mut v8: *mut u64; // x0 | x20
  let mut v9: *mut u64; // x0
  let mut v10: *mut u64; // stack - 0x70 | x0 | x19
  let mut v11: *mut u8; // x21
  let mut v12: *mut i64; // x24
  let mut v13: i64; // tmp_ldxn | x26 | x8
  let mut v14: u64; // d8 | x25
  let mut v15: [u8; 12]; // w1:x0
  let mut v16: [u8; 16]; // q2 | stack - 0xd0
  let mut v17: [u8; 16]; // q4 | stack - 0xc0
  let mut v18: [u8; 16]; // q3 | stack - 0xb0
  let mut v19: u64; // d1 | stack - 0xa0
  let mut v20: u64; // q1 | stack - 0x98
  let mut v21: u64; // d2 | stack - 0x90
  let mut v22: u64; // q2 | stack - 0x88
  let mut v23: u64; // stack - 0x80 | x8
  let mut v24: [u8; 7]; // stack - 0x77
  let mut v25: *mut u64; // stack - 0x70 | x0 | x19
  let mut v26: u64; // stack - 0x68 | x8
  
  v10 = *a3 as *mut u64;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
  if v5 != core::ptr::null_mut__ { // branch-flip
    *v5 = *a0;
    *(v5[1] as *mut u64) = *(a0[1] as *mut u64);
    v5[1][8] = 0;
    __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v3,&mut v10[0x4f],2);
    v15 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut struct_157;
    if v6 == core::ptr::null_mut__ {
// label_1010afcf0:
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort();
      (*(SoftwareBreakpoint(1,0x1010afcf8) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    (*v6).field_0x0 = 0x109525948;
    (*v6).field_0x8 = 0x111;
    (*v6).field_0x10 = 0;
    (*v6).field_0x20 = 0;
    (*v6).field_0x28 = 0x10957c320;
    (*v6).field_0x30 = SUB128(v15,0);
    (*v6).field_0x38 = SUB124(v15,8);
    v1._1_7_ = v24;
    v1[0] = v3;
    v1._8_8_ = v25 as u64;
    *(&mut (*v6).field_0x3c[4] as *mut [u8; 16]) = v1._0_16_;
    (*v6).field_0x50 = v26;
    (*v6).field_0x58 = v5;
    (*v6).field_0x60 = 0x10957c300;
    __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v6,0);
    v14 = a3[1];
    v13 = a3[2];
    if (v13 != -1 && (v4 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v4 + 1, v4 < 0)) {
      (*(SoftwareBreakpoint(1,0x1010afcf8) as *mut *const ()))();
      return;
    }
    v11 = s_10957c338;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v2,v10,s_10957c338);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x188,8) as *mut struct_156;
    if v7 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010afccc */ panic!("kuna: unstructured goto to label_1010afccc");
    }
    (*v7).field_0x20 = v14;
    v1._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
    *(&mut (*v7).field_0x30[0x40] as *mut [u8; 16]) = v18._0_16_;
    (*v7).field_0x80 = v19;
    (*v7).field_0x88 = v20;
    (*v7).field_0x90 = v21;
    (*v7).field_0x98 = v22;
    *((*v7).field_0x30 as *mut [u8; 16]) = v1._0_16_;
    *(&mut (*v7).field_0x30[0x10] as *mut [u8; 16]) = v2._0_16_;
    (*v7).field_0x0 = 3;
    (*v7).field_0x8 = v6 as *mut u64;
    (*v7).field_0x10 = a1;
    (*v7).field_0x18 = a2;
    (*v7).field_0x28 = v13;
    (*v7).field_0xa0 = v23;
    *(&mut (*v7).field_0x30[0x20] as *mut [u8; 16]) = v16._0_16_;
    *(&mut (*v7).field_0x30[0x30] as *mut [u8; 16]) = v17._0_16_;
    (*v7).field_0x180 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v8 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010afcd8 */ panic!("kuna: unstructured goto to label_1010afcd8");
    }
    *v8 = v7 as u64;
    v8[1] = 0x10956ff20;
    v12 = v10[0x55] as *mut i64;
    v13 = *v12;
    *v12 = v13 + 1;
    if v13 < 0 {
      (*(SoftwareBreakpoint(1,0x1010afcf8) as *mut *const ()))();
      return;
    }
    v14 = v10[0x56];
    v15 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010afcf0 */ panic!("kuna: unstructured goto to label_1010afcf0");
    }
    *v10 = s_109525358 as u64;
    v10[1] = 0x111;
    v10[2] = 0;
    *(&mut v10[4] as *mut u8) = 0;
    v10[5] = s_10957c338 as u64;
    v10[6] = SUB128(v15,0);
    *(&mut v10[7] as *mut i32) = SUB124(v15,8);
    v10[8] = v12 as u64;
    v10[9] = v14;
    v9 = (*dat_1099fced8)() as *mut u64;
    a2 = v8;
    if *(&mut v9[1] as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_1010afc6c */ panic!("kuna: unstructured goto to label_1010afc6c");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_1010afccc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x188);
// label_1010afcd8:
    v9 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10) as *mut u64;
  }
  v9 = __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs8hsSsqM5tuH_9delta_app(v9,0) as *mut u64;
// label_1010afc6c:
  v10[10] = *v9;
  v10[0xb] = a2 as u64;
  v10[0xc] = 0x10956fb98;
  v10[0xd] = v11 as u64;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v10,0);
  v3 = 1;
  v25 = v10;
  __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&mut v3);
  return;
}
