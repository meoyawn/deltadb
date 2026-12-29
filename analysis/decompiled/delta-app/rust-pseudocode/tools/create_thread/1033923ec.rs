// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::create_thread::CreateThreadRequest>::from_input
// Address: 0x1033923ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsjRfj4QlNGuc_5tools13create_threadNtB2_19CreateThreadRequest10from_input(mut a0: *mut struct_125, mut a1: u128, mut a2: u128, mut a3: [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut [u8; 16], mut a6: *mut struct_126)
{
  let mut v1: [u8; 16]; // d1 | q0 | q1 | stack - 0x148 | stack - 0x150 | stack - 0x198 | stack - 0x1a0 | stack - 0xb8 | stack - 0xc0
  let mut v2: [u8; 16]; // d2 | q2 | stack - 0x100 | stack - 0x108 | stack - 0x1c0
  let mut v3: i64; // stack - 0x110 | x26
  let mut v4: u8; // tmp
  let mut v5: u8; // tmp
  let mut v6: u8; // tmp
  let mut v7: u8; // tmp
  let mut v8: u8; // tmp
  let mut v9: u8; // tmp
  let mut v10: u8; // tmp
  let mut v11: u8; // tmp
  let mut v12: i64; // tmp
  let mut v13: i64; // d0 | stack - 0x110 | x26
  let mut v14: u64; // x0 | x25
  let mut v15: u64; // x1
  let mut v16: i64; // x1 | x21
  let mut v17: i64; // x24
  let mut v18: [u8; 16]; // d0 | q0 | stack - 0x160 | stack - 0x1b0 | stack - 0xc8 | stack - 0xd0
  let mut v19: u64; // d1 | stack - 0x150 | stack - 0x1a0 | stack - 0xc0
  let mut v20: u64; // q1 | stack - 0x148 | stack - 0x198 | stack - 0xb8
  let mut v21: i64; // d0 | stack - 0x140 | stack - 0x190 | stack - 0xf8
  let mut v22: i64; // q0 | stack - 0x138 | stack - 0x188 | stack - 0xf0
  let mut v23: i64; // d1 | stack - 0x130 | stack - 0x180 | stack - 0xe8
  let mut v24: i64; // q1 | stack - 0x128 | stack - 0x178 | stack - 0xe0
  let mut v25: i64; // stack - 0x120 | stack - 0x170 | stack - 0xd8 | x8
  let mut v26: i64; // d2 | q0 | stack - 0x108
  let mut v27: i64; // d1 | stack - 0x100
  let mut v28: i64; // d0 | q1 | stack - 0x140 | stack - 0x190 | stack - 0xf8
  let mut v29: i64; // d0 | q0 | stack - 0x138 | stack - 0x188 | stack - 0xf0
  let mut v30: i64; // d1 | q0 | stack - 0x130 | stack - 0x180 | stack - 0xe8
  let mut v31: i64; // d1 | q1 | stack - 0x128 | stack - 0x178 | stack - 0xe0
  let mut v32: i64; // q1 | stack - 0x120 | stack - 0x170 | stack - 0xd8 | x8
  let mut v33: i64; // d0 | stack - 0xd0
  let mut v34: i64; // q0 | stack - 0xc8
  let mut v35: i64; // d1 | stack - 0x150 | stack - 0x1a0 | stack - 0xc0
  let mut v36: i64; // q1 | stack - 0x148 | stack - 0x198 | stack - 0xb8
  let mut v37: u64; // d0 | stack - 0xb0
  let mut v38: i64; // q0 | stack - 0xa8
  let mut v39: i64; // d1 | stack - 0xa0
  let mut v40: i64; // q1 | stack - 0x98
  let mut v41: [u8; 16]; // q3 | stack - 0x90
  let mut v42: i64; // stack - 0x80 | x8
  let mut v43: i64; // d0 | stack - 0x70
  let mut v44: i64; // q0 | stack - 0x68
  
  v14 = *((*a4 as i64 + 8) as *mut u64);
  v15 = *(a4[1] as *mut u64);
  if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v14,v15),8) == 0 {
    (*a0).field_0x8 = -0x8000000000000000;
// label_10339248c:
    (*a0).field_0x0 = -2;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment18AgentActorMetadataECsjRfj4QlNGuc_5tools(a6);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadInputEBF_(a4); // tail-call
    return;
  }
  v16 = *(a4[3] as *mut i64);
  if v16 != -1 { // branch-flip
    __RNvNtCsjRfj4QlNGuc_5tools9subagents29parse_subagent_model_selector(&mut v13,*(&mut a4[3][8] as *mut u64),*(a4[4] as *mut u64));
    v2._8_8_ = v27;
    v2._0_8_ = v26;
    v18._8_8_ = v34;
    v18._0_8_ = v33;
    if v13 == -3 {
      (*a0).field_0x8 = -0x7fffffffffffffff;
      (*a0).field_0x10 = v26;
      /* kuna: unstructured goto to label_10339248c */ panic!("kuna: unstructured goto to label_10339248c");
    }
    v17 = *(&mut a4[1][8] as *mut i64);
    v3 = v13;
    v19 = v35;
    v20 = v36;
    v21 = v28;
    v22 = v29;
    v23 = v30;
    v24 = v31;
    v25 = v32;
  }
  else {
    v17 = *(&mut a4[1][8] as *mut i64);
    v3 = -2;
  }
  if v17 != -1 {
    v14 = *(a4[2] as *mut u64);
    v15 = *(&mut a4[2][8] as *mut u64);
    if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v14,v15),8) != 0 { // branch-flip
      v43 = *(a4[2] as *mut i64);
      v44 = *(&mut a4[2][8] as *mut i64);
    }
    else {
      if v17 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v17,1);
      }
      v17 = -1;
    }
  }
  v33 = (*a6).field_0x40;
  v34 = (*a6).field_0x48;
  v35 = (*a6).field_0x50;
  v36 = (*a6).field_0x58;
  v37 = *((*a6).field_0x60 as *mut u64);
  v38 = (*a6).field_0x68;
  v4 = (*a6).field_0x60[0];
  v5 = (*a6).field_0x60[1];
  v6 = (*a6).field_0x60[2];
  v7 = (*a6).field_0x60[3];
  v8 = (*a6).field_0x60[4];
  v9 = (*a6).field_0x60[5];
  v10 = (*a6).field_0x60[6];
  v11 = (*a6).field_0x60[7];
  v12 = (*a6).field_0x68;
  v39 = (*a6).field_0x70;
  v40 = (*a6).field_0x78;
  v13 = (*a6).field_0x0;
  v26 = (*a6).field_0x8;
  v27 = (*a6).field_0x10;
  v28 = (*a6).field_0x18;
  v29 = (*a6).field_0x20;
  v30 = (*a6).field_0x28;
  v31 = (*a6).field_0x30;
  v32 = (*a6).field_0x38;
  v41._0_16_ = *a4;
  v42 = *(a4[1] as *mut i64);
  (*a0).field_0x70 = v39;
  (*a0).field_0x78 = v40;
  *&mut (*a0).field_0x80 = v41._0_16_;
  (*a0).field_0x20 = v29;
  (*a0).field_0x28 = v30;
  (*a0).field_0x30 = v31;
  (*a0).field_0x38 = v32;
  (*a0).field_0x40 = v33;
  (*a0).field_0x48 = v34;
  (*a0).field_0x50 = v35;
  (*a0).field_0x58 = v36;
  (*a0).field_0x60[0] = v4;
  (*a0).field_0x60[1] = v5;
  (*a0).field_0x60[2] = v6;
  (*a0).field_0x60[3] = v7;
  (*a0).field_0x60[4] = v8;
  (*a0).field_0x60[5] = v9;
  (*a0).field_0x60[6] = v10;
  (*a0).field_0x60[7] = v11;
  *(&mut (*a0).field_0x60[8] as *mut i64) = v12;
  (*a0).field_0x0 = v13;
  (*a0).field_0x8 = v26;
  (*a0).field_0x10 = v27;
  (*a0).field_0x18 = v28;
  (*a0).field_0x90 = v42;
  (*a0).field_0x98 = v17;
  (*a0).field_0xa0 = v43;
  (*a0).field_0xa8 = v44;
  (*a0).field_0xb0 = v3;
  *&mut (*a0).field_0xb8 = v2._0_16_;
  (*a0).field_0xc8 = v21;
  (*a0).field_0xd0 = v22;
  (*a0).field_0xd8 = v23;
  (*a0).field_0xe0 = v24;
  (*a0).field_0xe8 = v25;
  v1._8_8_ = v20;
  v1._0_8_ = v19;
  (*a0).field_0xf0 = v18._0_8_;
  (*a0).field_0xf8 = v18._8_8_;
  *&mut (*a0).field_0x100 = v1._0_16_;
  (*a0).field_0x110 = 0;
  (*a0).field_0x120 = 0;
  v1._0_16_ = *a5;
  *((&mut a0[1].field_0x0 as i64 + 6) as *mut u64) = *((*a5 as i64 + 0xd) as *mut u64);
  *((*a0).field_0x121 as *mut [u8; 16]) = v1._0_16_;
  if (v16 != -1 && (v16 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[3][8] as *mut u64),v16,1);
  }
  v16 = *(&mut a4[4][8] as *mut i64);
  if (v16 != -1 && (v16 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a4[5] as *mut u64),v16,1); // tail-call
    return;
  }
  return;
}
