// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::SystemPromptPreparation>::resolve
// Address: 0x1015d8a00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsaMBZRxWanwt_11local_turnsNtB2_23SystemPromptPreparation7resolve(mut a0: *mut struct_89, mut a1: *mut struct_88, mut a2: *mut i32, mut a3: i64)
{
  let mut v1: u8; // tmp
  let mut v2: u8; // tmp
  let mut v3: u8; // tmp
  let mut v4: u8; // tmp
  let mut v5: u8; // tmp
  let mut v6: u8; // tmp
  let mut v7: u8; // tmp
  let mut v8: u64; // d0 | stack - 0xc8
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: *mut struct_87; // x0 | x23
  let mut v11: *mut struct_90; // x0
  let mut v12: u64; // d0 | q0 | x27 | x8
  let mut v13: i64; // x0 | x24
  let mut v14: u64; // q1 | x25
  let mut v15: [u8; 16]; // q0
  let mut v16: u64; // d0 | d1 | q0 | x26
  let mut v17: u64; // d1 | q0 | q1
  let mut v18: u64; // q1
  let mut v19: u64; // q0 | stack - 0xc0
  let mut v20: u64; // d1 | stack - 0xb8
  let mut v21: u64; // q1 | stack - 0xb0
  let mut v22: [u8; 16]; // q1 | stack - 0xa8
  let mut v23: [u8; 16]; // q0 | stack - 0x98
  let mut v24: u64; // d0 | stack - 0x88
  let mut v25: u64; // q0 | stack - 0x80
  let mut v26: u64; // d1 | stack - 0x78
  let mut v27: u64; // q1 | stack - 0x70
  let mut v28: u64; // stack - 0x68 | x9
  
  v13 = (*a1).field_0xb8;
  if v13 == 0 {
    v12 = (*a1).field_0x98;
    v16 = (*a1).field_0xa0;
    v14 = (*a1).field_0xa8;
    (*a0).field_0x80 = (*a1).field_0x90;
    (*a0).field_0x88 = v12;
    (*a0).field_0x90 = v16;
    (*a0).field_0x98 = v14;
    (*a0).field_0xa0 = (*a1).field_0xb0;
    v12 = (*a1).field_0x58;
    v16 = (*a1).field_0x60;
    v14 = (*a1).field_0x68;
    (*a0).field_0x40 = (*a1).field_0x50;
    (*a0).field_0x48 = v12;
    (*a0).field_0x50 = v16;
    (*a0).field_0x58 = v14;
    v14 = (*a1).field_0x78;
    v12 = (*a1).field_0x80;
    v16 = (*a1).field_0x88;
    (*a0).field_0x60 = (*a1).field_0x70;
    (*a0).field_0x68 = v14;
    (*a0).field_0x70 = v12;
    (*a0).field_0x78 = v16;
    v12 = (*a1).field_0x18;
    v16 = (*a1).field_0x20;
    v14 = (*a1).field_0x28;
    (*a0).field_0x0 = (*a1).field_0x10;
    (*a0).field_0x8 = v12;
    (*a0).field_0x10 = v16;
    (*a0).field_0x18 = v14;
    v1 = (*a1).field_0x30[1];
    v2 = (*a1).field_0x30[2];
    v3 = (*a1).field_0x30[3];
    v4 = (*a1).field_0x30[4];
    v5 = (*a1).field_0x30[5];
    v6 = (*a1).field_0x30[6];
    v7 = (*a1).field_0x30[7];
    v12 = (*a1).field_0x38;
    v15 = *((*a1).field_0x40 as *mut [u8; 16]);
    (*a0).field_0x20[0] = (*a1).field_0x30[0];
    (*a0).field_0x20[1] = v1;
    (*a0).field_0x20[2] = v2;
    (*a0).field_0x20[3] = v3;
    (*a0).field_0x20[4] = v4;
    (*a0).field_0x20[5] = v5;
    (*a0).field_0x20[6] = v6;
    (*a0).field_0x20[7] = v7;
    *(&mut (*a0).field_0x20[8] as *mut u64) = v12;
    *(&mut (*a0).field_0x20[0x10] as *mut [u8; 16]) = v15;
    if (*a2 != 0 && (v13 = *(&mut a2[2] as *mut i64), v13 != -1)) {
      v9 = *((v13 + 8) as *mut i64);
      *((v13 + 8) as *mut i64) = v9 + -1;
      LORelease();
      if v9 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8); // tail-call
        return;
      }
    }
    return;
  }
  v14 = (*a1).field_0xc0;
  v12 = (*a1).field_0x0;
  v16 = (*a1).field_0x8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v8,a3,0x1095a6ad0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x268,8) as *mut struct_87;
  if v10 != core::ptr::null_mut__ { // branch-flip
    (*v10).field_0x0 = v12;
    (*v10).field_0x8 = v16;
    v12 = (*a1).field_0x98;
    v16 = (*a1).field_0xa0;
    v17 = (*a1).field_0xa8;
    (*v10).field_0x90 = (*a1).field_0x90;
    (*v10).field_0x98 = v12;
    (*v10).field_0xa0 = v16;
    (*v10).field_0xa8 = v17;
    v12 = (*a1).field_0xb0;
    v16 = (*a1).field_0x58;
    v17 = (*a1).field_0x60;
    v18 = (*a1).field_0x68;
    (*v10).field_0x50 = (*a1).field_0x50;
    (*v10).field_0x58 = v16;
    (*v10).field_0x60 = v17;
    (*v10).field_0x68 = v18;
    v18 = (*a1).field_0x78;
    v16 = (*a1).field_0x80;
    v17 = (*a1).field_0x88;
    (*v10).field_0x70 = (*a1).field_0x70;
    (*v10).field_0x78 = v18;
    (*v10).field_0x80 = v16;
    (*v10).field_0x88 = v17;
    v16 = (*a1).field_0x18;
    v17 = (*a1).field_0x20;
    v18 = (*a1).field_0x28;
    (*v10).field_0x10 = (*a1).field_0x10;
    (*v10).field_0x18 = v16;
    (*v10).field_0x20 = v17;
    (*v10).field_0x28 = v18;
    v18 = (*a1).field_0x38;
    v16 = *((*a1).field_0x40 as *mut u64);
    v17 = (*a1).field_0x48;
    (*v10).field_0x30 = *((*a1).field_0x30 as *mut u64);
    (*v10).field_0x38 = v18;
    (*v10).field_0x40 = v16;
    (*v10).field_0x48 = v17;
    (*v10).field_0xb0 = v12;
    (*v10).field_0xb8 = v13;
    (*v10).field_0xc0 = v14;
    v12 = *(&mut a2[2] as *mut u64);
    v16 = *(&mut a2[4] as *mut u64);
    v14 = *(&mut a2[6] as *mut u64);
    (*v10).field_0xc8 = *(a2 as *mut u64);
    (*v10).field_0xd0 = v12;
    (*v10).field_0xd8 = v16;
    (*v10).field_0xe0 = v14;
    (*v10).field_0x128 = v24;
    (*v10).field_0x130 = v25;
    (*v10).field_0x138 = v26;
    (*v10).field_0x140 = v27;
    (*v10).field_0x148 = v28;
    (*v10).field_0xe8 = v8;
    (*v10).field_0xf0 = v19;
    (*v10).field_0xf8 = v20;
    (*v10).field_0x100 = v21;
    *((*v10).field_0x108 as *mut [u8; 16]) = v22._0_16_;
    *(&mut (*v10).field_0x108[0x10] as *mut [u8; 16]) = v23._0_16_;
    (*v10).field_0x260 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_90;
    if v11 != core::ptr::null_mut__ {
      (*v11).field_0x0 = v10 as *mut u64;
      (*v11).field_0x8 = 0x1095a4ab8;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputNtNtCs9gzNNEMJy83_12delta_runner16turn_environment18SystemPromptInputsEL_EEECsaMBZRxWanwt_11local_turns(a0,a3 + 0x298,v11,0x1095a4ad8,0x1095a6ad0);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x268);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
