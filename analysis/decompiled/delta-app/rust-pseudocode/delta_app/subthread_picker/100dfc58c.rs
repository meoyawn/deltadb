// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::subthread_picker::entries_for_parent
// Address: 0x100dfc58c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app16subthread_picker18entries_for_parent(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0xb0 | stack - 0xb8
  let mut v2: i64; // stack - 0xa0 | x26
  let mut v3: i64; // stack - 0x98 | x25
  let mut v4: i64; // stack - 0xd8 | x9
  let mut v5: *mut u64; // d0 | stack - 0x80 | x9
  let mut v6: i64; // stack - 0x98 | stack - 0xa0 | x25 | x26
  let mut v7: u64; // stack - 0xa8 | x8
  let mut v8: i64; // x1 | x22
  let mut v9: u64; // x23
  let mut v10: i64; // stack - 0xd0 | x9
  let mut v11: u64; // stack - 0x90 | stack - 0xb8 | x24 | x8
  let mut v12: i64; // stack - 0x70 | stack - 0xb0 | x0
  let mut v13: i64; // stack - 0x98 | x25
  let mut v14: u64; // stack - 0x90 | stack - 0xa0 | x24 | x26 | x8
  let mut v15: i64; // stack - 0x88 | x8
  let mut v16: u64; // q0 | stack - 0x78
  let mut v17: [u8; 16]; // q1 | stack - 0x68 | stack - 0x70 | stack - 0xb0 | x0 | x20
  let mut v18: [u8; 16]; // q0 | stack - 0x60
  
  v5 = *a2 as *mut u64;
  v16 = a2[1];
  v17._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
  v18._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
  __RNvNtCs8hsSsqM5tuH_9delta_app11thread_list26attached_subagent_statuses(&mut v4,a1,&mut v5);
  v5 = *a2 as *mut u64;
  v16 = a2[1];
  v17._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
  v18._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
  __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace26child_threads_newest_first(&mut v6,a1,&mut v5);
  v8 = v14 * 0x90;
  if v14 <= 0xe38e38e38e38e3 {
    /* kuna: unstructured goto to label_100dfc624 */ panic!("kuna: unstructured goto to label_100dfc624");
  }
  v9 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v9,v8);
// label_100dfc624:
    v3 = v13;
    v2 = v6;
    if v8 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = 8;
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,8);
    if v12 != 0 {
      v11 = v14;
// label_100dfc654:
      v15 = v3 + v14 * 0x10;
      v5 = &mut v7;
      v7 = 0;
      v6 = v3;
      v14 = v2;
      v18._8_8_ = &mut v4 as u64;
      v18._0_8_ = a2 as u64;
      v16 = 0;
      v17._8_8_ = a1;
      v17._0_8_ = v12;
      __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCsf6Ugp14WWaS_9delta_app9workspace17StoredChildThreadENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB1Z_8adapters3map8map_foldBX_NtNtCs8IpwkmZUuEM_11thread_view16subthread_picker20SubthreadPickerEntryuNCNvNtCs8hsSsqM5tuH_9delta_app16subthread_picker18entries_for_parent0NCINvNvB1T_8for_each4callB3w_NCINvMsj_B8_INtB8_3VecB3w_E14extend_trustedINtB2Z_3MapBI_B4G_EE0E0E0EB4M_(&mut v6,&mut v5);
      v1._8_8_ = v12;
      v1._0_8_ = v11;
      *a0 = v1._0_16_;
      *(a0[1] as *mut u64) = v7;
      if (v10 != 0 && (v8 = v10 * 0x11 + 0x19, v8 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4 + v10 * -0x10 + -0x10,v8,8);
      }
      return;
    }
  }
  v11 = 0;
  v12 = 8;
  /* kuna: unstructured goto to label_100dfc654 */ panic!("kuna: unstructured goto to label_100dfc654");
}
