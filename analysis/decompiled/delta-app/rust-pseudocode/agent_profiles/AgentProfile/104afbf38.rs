// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::AgentProfile>::layered_with_file
// Address: 0x104afbf38; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_CshTRkAf01xzq_14agent_profilesNtB5_12AgentProfile17layered_with_file(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut [u8; 16])
{
  let mut v1: [u64; 3]; // stack - 0x58 | stack - 0x68 | stack - 0x78 | stack - 0x88 | x9
  let mut v2: i64; // stack - 0x58 | stack - 0x78 | x1 | x9
  let mut v3: u64; // d0 | q0
  let mut v4: u64; // d1 | q0
  let mut v5: u64; // d1 | q1
  let mut v6: u64; // q1
  let mut v7: u64; // d2 | q2
  let mut v8: u64; // d3 | q2
  let mut v9: u64; // q3
  let mut v10: u64; // stack - 0x50 | stack - 0x70 | x10
  let mut v11: u64; // stack - 0x68 | stack - 0x88 | x9
  let mut v12: u64; // stack - 0x60
  let mut v13: i64; // stack - 0x58 | stack - 0x78 | x9
  let mut v14: u64; // stack - 0x50 | stack - 0x70 | x10
  let mut v15: u64; // stack - 0x48 | x8
  
  if *(*a2 as *mut i64) != -1 {
    if *(*a1 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a1 as i64 + 8) as *mut u64),*(*a1 as *mut i64),1);
    }
    *a1 = *a2;
    *(a1[1] as *mut u64) = *(a2[1] as *mut u64);
  }
  if *(*(&mut a2[1][8] as *mut [u8; 16]) as *mut i64) != -1 {
    v2 = *(*(&mut a1[1][8] as *mut [u8; 16]) as *mut i64);
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[2] as *mut u64),v2,1);
    }
    *(&mut a1[1][8] as *mut [u8; 16]) = *(&mut a2[1][8] as *mut [u8; 16]);
    *(&mut a1[2][8] as *mut u64) = *(&mut a2[2][8] as *mut u64);
  }
  if *(*(&mut a2[4][8] as *mut [u8; 16]) as *mut i64) != -1 {
    v2 = *(a1[3] as *mut i64);
    if v2 != -1 && v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[3][8] as *mut u64),v2,1);
    }
    a1[3] = *(&mut a2[4][8] as *mut [u8; 16]);
    *(a1[4] as *mut u64) = *(&mut a2[5][8] as *mut u64);
  }
  if *(a2[3] as *mut i64) != -1 {
    v2 = *(*(&mut a1[4][8] as *mut [u8; 16]) as *mut i64);
    if (v2 != -1 && (v2 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[5] as *mut u64),v2,1);
    }
    *(&mut a1[4][8] as *mut [u8; 16]) = a2[3];
    *(&mut a1[5][8] as *mut u64) = *(a2[4] as *mut u64);
  }
  if a2[0xc][0] != 0x2 {
    a1[0xd][4] = a2[0xc][0];
  }
  v2 = *(a1[6] as *mut i64);
  if v2 != -1 {
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[6][8] as *mut u64),v2,1);
    }
    if *(&mut a1[7][8] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[8] as *mut u64),*(&mut a1[7][8] as *mut i64),1);
    }
    v2 = *(a1[9] as *mut i64);
    if (v2 != -1 && (v2 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[9][8] as *mut u64),v2,1);
    }
  }
  v2 = *(&mut a1[10][8] as *mut i64);
  if v2 == 0 {
    v15 = 0;
  }
  else {
    v10 = *(a1[0xb] as *mut u64);
    v15 = *(&mut a1[0xb][8] as *mut u64);
    v1[1] = 0;
    v12 = 0;
    v1[2] = v2;
    v13 = v2;
    v14 = v10;
  }
  v1[0] = (v2 != 0) as u64;
  v11 = v1[0];
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1u_(v1);
  v5 = *(&mut a2[6][8] as *mut u64);
  v3 = *(a2[7] as *mut u64);
  v4 = *(&mut a2[7][8] as *mut u64);
  *(a1[6] as *mut u64) = *(a2[6] as *mut u64);
  *(&mut a1[6][8] as *mut u64) = v5;
  *(a1[7] as *mut u64) = v3;
  *(&mut a1[7][8] as *mut u64) = v4;
  v5 = *(&mut a2[8][8] as *mut u64);
  v3 = *(a2[9] as *mut u64);
  v4 = *(&mut a2[9][8] as *mut u64);
  *(a1[8] as *mut u64) = *(a2[8] as *mut u64);
  *(&mut a1[8][8] as *mut u64) = v5;
  *(a1[9] as *mut u64) = v3;
  *(&mut a1[9][8] as *mut u64) = v4;
  v3 = *(&mut a2[10][8] as *mut u64);
  v4 = *(a2[0xb] as *mut u64);
  v5 = *(&mut a2[0xb][8] as *mut u64);
  *(a1[10] as *mut u64) = *(a2[10] as *mut u64);
  *(&mut a1[10][8] as *mut u64) = v3;
  *(a1[0xb] as *mut u64) = v4;
  *(&mut a1[0xb][8] as *mut u64) = v5;
  v3 = *((*a1 as i64 + 8) as *mut u64);
  v4 = *(a1[1] as *mut u64);
  v5 = *(&mut a1[1][8] as *mut u64);
  *a0 = *(*a1 as *mut u64);
  a0[1] = v3;
  a0[2] = v4;
  a0[3] = v5;
  v3 = *(a1[2] as *mut u64);
  v4 = *(&mut a1[2][8] as *mut u64);
  v5 = *(a1[3] as *mut u64);
  v6 = *(&mut a1[3][8] as *mut u64);
  v7 = *(&mut a1[4][8] as *mut u64);
  v8 = *(a1[5] as *mut u64);
  v9 = *(&mut a1[5][8] as *mut u64);
  a0[8] = *(a1[4] as *mut u64);
  a0[9] = v7;
  a0[10] = v8;
  a0[0xb] = v9;
  a0[4] = v3;
  a0[5] = v4;
  a0[6] = v5;
  a0[7] = v6;
  v3 = *(a1[6] as *mut u64);
  v4 = *(&mut a1[6][8] as *mut u64);
  v5 = *(a1[7] as *mut u64);
  v6 = *(&mut a1[7][8] as *mut u64);
  v7 = *(&mut a1[8][8] as *mut u64);
  v8 = *(a1[9] as *mut u64);
  v9 = *(&mut a1[9][8] as *mut u64);
  a0[0x10] = *(a1[8] as *mut u64);
  a0[0x11] = v7;
  a0[0x12] = v8;
  a0[0x13] = v9;
  a0[0xc] = v3;
  a0[0xd] = v4;
  a0[0xe] = v5;
  a0[0xf] = v6;
  v3 = *(a1[10] as *mut u64);
  v4 = *(&mut a1[10][8] as *mut u64);
  v5 = *(a1[0xb] as *mut u64);
  v6 = *(&mut a1[0xb][8] as *mut u64);
  v7 = *(a1[0xc] as *mut u64);
  v8 = *(&mut a1[0xc][8] as *mut u64);
  a0[0x1a] = *(a1[0xd] as *mut u64);
  a0[0x16] = v5;
  a0[0x17] = v6;
  a0[0x18] = v7;
  a0[0x19] = v8;
  a0[0x14] = v3;
  a0[0x15] = v4;
  return;
}
