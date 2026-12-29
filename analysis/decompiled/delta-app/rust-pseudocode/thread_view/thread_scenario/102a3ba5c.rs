// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_scenario::rendering::populate_thread_scenario
// Address: 0x102a3ba5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs8IpwkmZUuEM_11thread_view15thread_scenario9rendering24populate_thread_scenario(mut a0: *mut [u8; 16], mut a1: i64, mut a2: u64, mut a3: *mut struct_20) // return-dupe
{
  let mut v1: i64; // d0 | stack - 0x170 | stack - 0xb0 | x8
  let mut v2: i64; // d0 | stack - 0x170 | stack - 0xb0 | x8
  let mut v3: [u8; 16]; // q0 | stack - 0xf8
  let mut v4: u64; // q0 | stack - 0x168 | stack - 0xa8
  let mut v5: u64; // d1 | stack - 0x160 | stack - 0xa0
  let mut v6: u64; // q1 | stack - 0x158 | stack - 0x98
  let mut v7: [u8; 16]; // q0 | stack - 0x150 | stack - 0x90
  let mut v8: u64; // d1 | stack - 0x140 | stack - 0x80
  let mut v9: u64; // q1 | stack - 0x138 | stack - 0x78
  let mut v10: u64; // d0 | stack - 0x130 | stack - 0x70
  let mut v11: u64; // q0 | stack - 0x128 | stack - 0x68
  let mut v12: u64; // d1 | stack - 0x120 | stack - 0x60
  let mut v13: u64; // q1 | stack - 0x118 | stack - 0x58
  let mut v14: u64; // d0 | stack - 0x110 | stack - 0x50
  let mut v15: u64; // q0 | stack - 0x108 | stack - 0x48
  let mut v16: u64; // stack - 0x100 | stack - 0x40 | x8
  let mut v17: u64; // stack - 0xe8 | x8
  let mut v18: i64; // stack - 0xe0 | x8
  let mut v19: u64; // stack - 0xd8
  let mut v20: i64; // stack - 0xc8 | x8
  let mut v21: u64; // stack - 0xc0
  let mut v22: u64; // q0 | stack - 0x168 | stack - 0xa8
  let mut v23: u64; // d1 | stack - 0x160 | stack - 0xa0
  let mut v24: u64; // q1 | stack - 0x158 | stack - 0x98
  let mut v25: [u8; 16]; // q0 | stack - 0x150 | stack - 0x90
  let mut v26: [u8; 16]; // d1 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x80
  let mut v27: u64; // d0 | stack - 0x130 | stack - 0x70
  let mut v28: u64; // q0 | stack - 0x128 | stack - 0x68
  let mut v29: u64; // d1 | stack - 0x120 | stack - 0x60
  let mut v30: u64; // q1 | stack - 0x118 | stack - 0x58
  let mut v31: u64; // d0 | stack - 0x110 | stack - 0x50
  let mut v32: u64; // q0 | stack - 0x108 | stack - 0x48
  let mut v33: u64; // stack - 0x100 | stack - 0x40 | x8
  
  __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator3new(&mut v2,a1 + 0x290);
  if v2 == -1 {
    *(*a0 as *mut u64) = 0;
    *((*a0 as i64 + 8) as *mut u64) = 8;
    *(a0[1] as *mut u64) = 0;
    return;
  }
  v10 = v27;
  v11 = v28;
  v12 = v29;
  v13 = v30;
  v14 = v31;
  v15 = v32;
  v16 = v33;
  v1 = v2;
  v4 = v22;
  v5 = v23;
  v6 = v24;
  v7._0_16_ = v25._0_16_;
  v8 = v26._0_8_;
  v9 = v26._8_8_;
  loop {
    if !(__RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator11append_next(&mut v1,a1 + 0x290) & 1 != 0) {
      break;
    }
  }
  v27 = v10;
  v28 = v11;
  v29 = v12;
  v30 = v13;
  v31 = v14;
  v32 = v15;
  v33 = v16;
  v2 = v1;
  v22 = v4;
  v23 = v5;
  v24 = v6;
  v26._8_8_ = v9;
  v26._0_8_ = v8;
  v25._0_16_ = v7._0_16_;
  __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator6finish(v3,&mut v2,a1 + 0x290);
  *a0 = v3._0_16_;
  *(a0[1] as *mut u64) = v17;
  __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView28move_cursor_to_end_of_thread(a1,a3);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify((*a3).field_0x0,(*a3).field_0x8,(*a3).field_0xc);
  if v18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v18 * 0x88,8);
  }
  if v20 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v20 * 0x88,8);
  return;
}
