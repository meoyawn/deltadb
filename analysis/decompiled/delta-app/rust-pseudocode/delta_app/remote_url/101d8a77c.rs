// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::remote_url::remote_url
// Address: 0x101d8a77c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app10remote_url10remote_url(mut a0: *mut [u8; 16])
{
  let mut v1: [u8; 16]; // q0 | ram 0x107dda2ba | ram 0x107dda2bb | ram 0x107dda2bc | ram 0x107dda2bd | ram 0x107dda2be | ram 0x107dda2bf | ram 0x107dda2c0 | ram 0x107dda2c1 | ram 0x107dda2c2 | ram 0x107dda2c3 | ram 0x107dda2c4 | ram 0x107dda2c5 | ram 0x107dda2c6 | ram 0x107dda2c7 | ram 0x107dda2c8 | ram 0x107dda2c9
  let mut v2: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0 | x8
  let mut v3: u64; // q1
  let mut v4: u32; // ram 0x1099eb420 | stack - 0x80 | w13
  let mut v5: u32; // ram 0x1099eb424 | stack - 0x7c | w14
  let mut v6: u16; // ram 0x1099eb428 | stack - 0x78 | w8
  let mut v7: u16; // ram 0x1099eb42a | stack - 0x76 | w9
  let mut v8: u32; // ram 0x1099eb43c | stack - 0x64 | w10
  let mut v9: u64; // d0 | d2 | ram 0x1099eb440 | stack - 0x60
  let mut v10: u64; // q0 | q2 | ram 0x1099eb448 | stack - 0x58
  let mut v11: u8; // ram 0x1099eb450 | stack - 0x50 | w8
  let mut v12: i64; // d0 | stack - 0xa0 | x8
  let mut v13: [u64; 2]; // stack - 0x48
  let mut v14: *mut [u8; 16]; // x0 | x20
  let mut v15: i64; // q0 | stack - 0x98 | x1
  let mut v16: u64; // d1 | stack - 0x90
  let mut v17: u32; // stack - 0x88
  let mut v18: u32; // stack - 0x84
  let mut v19: u32; // stack - 0x80
  let mut v20: u32; // stack - 0x7c
  let mut v21: u16; // stack - 0x78
  let mut v22: u16; // stack - 0x76
  let mut v23: u32; // stack - 0x74
  let mut v24: u32; // stack - 0x70
  let mut v25: u32; // stack - 0x6c
  let mut v26: u32; // stack - 0x68
  let mut v27: u32; // stack - 0x64
  let mut v28: u64; // d0 | stack - 0x60
  let mut v29: u64; // q0 | stack - 0x58
  let mut v30: u8; // stack - 0x50
  let mut v31: [u8; 7]; // stack - 0x4f
  let mut v32: u64; // stack - 0x38
  let mut v33: u64; // stack - 0x28
  
  if dat_1099eb3a0 == 0 && dat_1099eb3a8 != -1 {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,0x1099eb400);
    v11 = dat_1099eb450;
    v10 = dat_1099eb448;
    v9 = dat_1099eb440;
    v8 = dat_1099eb43c;
    v7 = dat_1099eb42a;
    v6 = dat_1099eb428;
    v5 = dat_1099eb424;
    v4 = dat_1099eb420;
    v24 = ((dat_1099eb42c as u64) >> 0x20) as u32;
    v23 = dat_1099eb42c as u32;
    v26 = ((dat_1099eb434 as u64) >> 0x20) as u32;
    v25 = dat_1099eb434 as u32;
    v3 = CONCAT44(dat_1099eb41c,dat_1099eb418);
    *(*a0 as *mut i64) = v12;
    *(&mut (*a0)[8] as *mut i64) = v15;
    *(a0[1] as *mut u64) = v16;
    *(&mut a0[1][8] as *mut u64) = v3;
    *(a0[5] as *mut u64) = CONCAT71(v31,v11);
    *(a0[3] as *mut u64) = CONCAT44(v25,v24);
    *(&mut a0[3][8] as *mut u64) = CONCAT44(v8,v26);
    *(a0[4] as *mut u64) = v9;
    *(&mut a0[4][8] as *mut u64) = v10;
    *(a0[2] as *mut u64) = CONCAT44(v5,v4);
    *(&mut a0[2][8] as *mut u64) = CONCAT44(v23,CONCAT22(v7,v6));
    return;
  }
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&mut v12,0x1078019f0,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
  if v14 != core::ptr::null_mut__ {
    v1[0xd] = s_107dda2b1[0x16];
    v1[0xe] = s_107dda2b1[0x17];
    v1[0xf] = s_107dda2b1[0x18];
    v1[0] = s_107dda2b1[9];
    v1[1] = s_107dda2b1[10];
    v1[2] = s_107dda2b1[0xb];
    v1[3] = s_107dda2b1[0xc];
    v1[4] = s_107dda2b1[0xd];
    v1[5] = s_107dda2b1[0xe];
    v1[6] = s_107dda2b1[0xf];
    v1[7] = s_107dda2b1[0x10];
    v1[8] = s_107dda2b1[0x11];
    v1[9] = s_107dda2b1[0x12];
    v1[10] = s_107dda2b1[0x13];
    v1[0xb] = s_107dda2b1[0x14];
    v1[0xc] = s_107dda2b1[0x15];
    *v14 = v1._0_16_;
    *(&mut (*v14)[0xd] as *mut u64) = CONCAT53(s_107dda2b1._25_5_,s_107dda2b1._22_3_);
    if ((v12 != 1 || (v15 != -1)) && (v15 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v15,1);
    }
    v33 = 0;
    v13[0] = 0;
    v32 = 0;
    __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v12,v13,v14,0x15);
    if v12 != -1 { // branch-flip
      *(a0[2] as *mut u64) = CONCAT44(v20,v19);
      *(&mut a0[2][8] as *mut u64) = CONCAT44(v23,CONCAT22(v22,v21));
      *(a0[3] as *mut u64) = CONCAT44(v25,v24);
      *(&mut a0[3][8] as *mut u64) = CONCAT44(v27,v26);
      *(a0[4] as *mut u64) = v28;
      *(&mut a0[4][8] as *mut u64) = v29;
      *(a0[5] as *mut u64) = CONCAT71(v31,v30);
      v2._8_8_ = v15;
      v2._0_8_ = v12;
      *a0 = v2._0_16_;
      *(a0[1] as *mut u64) = v16;
      *(&mut a0[1][8] as *mut u64) = CONCAT44(v18,v17);
    }
    else {
      *(*a0 as *mut u64) = 0xffffffffffffffff;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x15,1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
