// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::landed_change::LandResultDecoder>::finish
// Address: 0x1052021dc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCsd3o7nXBhynO_6thread13landed_changeNtB5_17LandResultDecoder6finish(mut a0: *mut i64, mut a1: *mut struct_101)
{
  let mut v1: *mut u64; // tmp
  let mut v2: i64; // stack - 0xb8 | x22
  let mut v3: i64; // d0 | stack - 0xc8 | x8
  let mut v4: [u8; 16]; // b0 | d0 | h0 | q0 | s0 | stack - 0x90
  let mut v5: [u8; 16]; // b1 | d1 | h1 | q1 | s1 | stack - 0x80
  let mut v6: i64; // q0 | stack - 0xc0 | x8
  let mut v7: i64; // stack - 0xb8 | x22 | x8
  let mut v8: i64; // d0 | stack - 0xb0
  let mut v9: i64; // q0 | stack - 0xa8
  let mut v10: i64; // d1 | stack - 0xa0
  let mut v11: i64; // q1 | stack - 0x98
  let mut v12: i64; // d0 | stack - 0x70
  let mut v13: i64; // q0 | stack - 0x68
  let mut v14: i64; // d1 | stack - 0x60
  let mut v15: i64; // q1 | stack - 0x58
  let mut v16: i64; // d0 | stack - 0x50
  let mut v17: i64; // q0 | stack - 0x48
  let mut v18: i64; // d1 | stack - 0x40
  let mut v19: i64; // q1 | stack - 0x38
  
  v3 = 0;
  v6 = 8;
  v7 = 0;
  __RNvMs0_NtCsd3o7nXBhynO_6thread13landed_changeNtB5_17LandResultDecoder5drain(a1,1,&mut v3);
  if *((&mut (*a1).field_0xc2 as i64 + 1) as *mut u8) & 1 != 0 {
    v2 = v7;
    if v7 == v3 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread13landed_change15LandResultChunkE8grow_oneBQ_(&mut v3);
    }
    v1 = (v6 + v2 * 0xd0) as *mut u64;
    *v1 = dat_10774e6b0;
    v1[1] = dat_10774e6b8;
    v7 = v2 + 1;
  }
  v12 = (*a1).field_0x70;
  v13 = (*a1).field_0x78;
  v14 = (*a1).field_0x80;
  v15 = (*a1).field_0x88;
  v16 = (*a1).field_0x90;
  v17 = (*a1).field_0x98;
  v18 = (*a1).field_0xa0;
  v19 = (*a1).field_0xa8;
  v8 = (*a1).field_0x30;
  v9 = (*a1).field_0x38;
  v10 = (*a1).field_0x40;
  v11 = (*a1).field_0x48;
  v4[0] = (*a1).field_0x50[0];
  v4[1] = (*a1).field_0x50[1];
  v4[2] = (*a1).field_0x50[2];
  v4[3] = (*a1).field_0x50[3];
  v4[4] = (*a1).field_0x50[4];
  v4[5] = (*a1).field_0x50[5];
  v4[6] = (*a1).field_0x50[6];
  v4[7] = (*a1).field_0x50[7];
  v4._8_8_ = (*a1).field_0x58;
  v5[0] = (*a1).field_0x60[0];
  v5[1] = (*a1).field_0x60[1];
  v5[2] = (*a1).field_0x60[2];
  v5[3] = (*a1).field_0x60[3];
  v5[4] = (*a1).field_0x60[4];
  v5[5] = (*a1).field_0x60[5];
  v5[6] = (*a1).field_0x60[6];
  v5[7] = (*a1).field_0x60[7];
  v5._8_8_ = (*a1).field_0x68;
  *(&mut (*a1).field_0x30 as *mut u8) = 0xff;
  if (*a1).field_0x0 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x8,(*a1).field_0x0,1);
  }
  if (*a1).field_0x18 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x20,(*a1).field_0x18,1);
  }
  (*a1).field_0x0 = 0;
  (*a1).field_0x8 = 1;
  (*a1).field_0x10 = 0;
  (*a1).field_0x18 = 0;
  (*a1).field_0x20 = 1;
  (*a1).field_0x28 = 0;
  (*a1).field_0x70 = v12;
  (*a1).field_0x78 = v13;
  (*a1).field_0x80 = v14;
  (*a1).field_0x88 = v15;
  (*a1).field_0x90 = v16;
  (*a1).field_0x98 = v17;
  (*a1).field_0xa0 = v18;
  (*a1).field_0xa8 = v19;
  (*a1).field_0x30 = v8;
  (*a1).field_0x38 = v9;
  (*a1).field_0x40 = v10;
  (*a1).field_0x48 = v11;
  *((*a1).field_0x50 as *mut u64) = v4._0_8_;
  (*a1).field_0x58 = v4._8_8_;
  *((*a1).field_0x60 as *mut u64) = v5._0_8_;
  (*a1).field_0x68 = v5._8_8_;
  (*a1).field_0xc2 = 0;
  (*a1).field_0xb0 = 0;
  (*a1).field_0xb8 = 0;
  (*a1).field_0xc0 = 0;
  *a0 = v3;
  a0[1] = v6;
  a0[2] = v7;
  return;
}
