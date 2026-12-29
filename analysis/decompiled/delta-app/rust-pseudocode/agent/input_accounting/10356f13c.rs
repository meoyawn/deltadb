// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::input_accounting::hash_bytes
// Address: 0x10356f13c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x100 | stack - 0xf8
  let mut v2: [u8; 16]; // q1 | stack - 0xe8 | stack - 0xf0
  let mut v3: [u8; 16]; // d0 | q0 | ram 0x107eb1388 | stack - 0x170
  let mut v4: u64; // q0 | stack - 0x148
  let mut v5: u64; // q0 | stack - 0x148 | stack - 0xd8
  let mut v6: u64; // d0 | stack - 0x100 | stack - 0x170
  let mut v7: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  let mut v8: *mut u64; // x1 | x20
  let mut v9: u64; // stack - 0x58 | stack - 0xa0 | x21 | x8
  let mut v10: u64; // x1 | x21 | x22
  let mut v11: [u8; 16]; // d1 | q1 | ram 0x107eb1398 | stack - 0x160
  let mut v12: u64; // d0 | stack - 0x150 | stack - 0xe0 | x2 | x8
  let mut v13: u64; // d1 | stack - 0x140
  let mut v14: u64; // q1 | stack - 0x138
  let mut v15: u64; // d0 | stack - 0x130
  let mut v16: u64; // q0 | stack - 0x128
  let mut v17: u64; // d1 | stack - 0x120
  let mut v18: u64; // q1 | stack - 0x118
  let mut v19: u64; // d2 | stack - 0x110
  let mut v20: u8; // stack - 0x108 | stack - 0x98 | w22
  let mut v21: [u8; 7]; // stack - 0x107
  let mut v22: u64; // q0 | stack - 0x168 | stack - 0xf8
  let mut v23: u64; // d1 | stack - 0x160 | stack - 0xf0
  let mut v24: u64; // q1 | stack - 0x158 | stack - 0xe8
  let mut v25: u64; // d0 | stack - 0x150 | stack - 0xe0 | x8
  let mut v26: u64; // d1 | stack - 0x140 | stack - 0xd0
  let mut v27: u64; // q1 | stack - 0x138 | stack - 0xc8
  let mut v28: u64; // d0 | stack - 0x130 | stack - 0xc0
  let mut v29: u64; // q0 | stack - 0x128 | stack - 0xb8
  let mut v30: u64; // d1 | stack - 0x120 | stack - 0xb0
  let mut v31: u64; // q1 | stack - 0x118 | stack - 0xa8
  let mut v32: u64; // d2 | stack - 0x110 | stack - 0x58 | stack - 0xa0 | x21
  let mut v33: u64; // q2 | stack - 0x98
  let mut v34: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  let mut v35: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  let mut v36: u64; // stack - 0x60
  let mut v37: u64; // stack - 0x58 | stack - 0xa0 | x21
  
  v20 = 0;
  v18 = 0;
  v19 = 0;
  v16 = 0;
  v17 = 0;
  v14 = 0;
  v15 = 0;
  v4 = 0;
  v13 = 0;
  v3._0_16_ = dat_107eb1388;
  v11._0_16_ = dat_107eb1398;
  v12 = 0;
  if 0x40 <= a2 { // branch-flip
    v10 = a2 & 0x3f;
    v12 = a2 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v3,a1);
    memcpy(&mut v4,(a1 as i64 + (a2 & 0x7fffffffffffffc0)) as *mut (),v10);
  }
  else {
    memcpy(&mut v4,a1,a2);
    v10 = a2;
  }
  v20 = v10 as u8;
  v25 = v12;
  v5 = v4;
  v26 = v13;
  v27 = v14;
  v28 = v15;
  v29 = v16;
  v30 = v17;
  v31 = v18;
  v32 = v19;
  v6 = v3._0_8_;
  v22 = v3._8_8_;
  v23 = v11._0_8_;
  v24 = v11._8_8_;
  v8 = &mut v5;
  v10 &= 0xff;
  v9 = v12 << 9 | v10 << 3;
  v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
  v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
  v9 = v9 >> 0x20 | v9 << 0x20;
  *((v8 as i64 + v10) as *mut u8) = 0x80;
  v33 = CONCAT71(v21,v20);
  if v20 != b'?' {
    bzero((&mut v5 as i64 + v10 + 1) as *mut (),v10 ^ 0x3f);
    if 7 < v10 ^ 0x38 {
      v32 = v9;
      /* kuna: unstructured goto to label_10356f284 */ panic!("kuna: unstructured goto to label_10356f284");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v6,v8,1);
  v7._0_16_ = ZEXT816(0);
  v36 = 0;
  v8 = v7 as *mut u64;
  v34._0_16_ = v7._0_16_;
  v35._0_16_ = v7._0_16_;
  v37 = v9;
// label_10356f284:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v6,v8,1);
  v1._8_8_ = v22;
  v1._0_8_ = v6;
  v2._8_8_ = v24;
  v2._0_8_ = v23;
  v1._0_16_ = NEON_rev32(v1._0_16_,1);
  v2._0_16_ = NEON_rev32(v2._0_16_,1);
  *a0 = v1._0_16_;
  a0[1] = v2._0_16_;
  return;
}
