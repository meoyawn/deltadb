// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::external_edits_state::ExternalEditsState>::fallback_version
// Address: 0x1023e1308; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs9gzNNEMJy83_12delta_runner20external_edits_stateNtB2_18ExternalEditsState16fallback_version(mut a0: *mut (), mut a1: *mut struct_72, mut a2: *mut struct_73, mut a3: *mut struct_73) -> i64
{
  let mut v1: i64; // x8
  let mut v2: u64; // x16
  let mut v3: u64; // x10
  let mut v4: i64; // x13
  let mut v5: u64; // x12
  let mut v6: u64; // tmp
  let mut v7: u64; // x15 | x8
  let mut v8: i64; // x8 | x9
  let mut v9: u8; // b0 | d0 | h0 | s0 | w14
  let mut v10: u64; // d2
  
  if *((a0 as i64 + 0x38) as *mut i64) == 0 {
    return 0;
  }
  v8 = 0;
  v3 = (*a1).field_0x0;
  v7 = ((*a1).field_0x8 ^ (((v3 * 0x517cc1b727220a95) as u64) >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v4 = *((a0 as i64 + 0x20) as *mut i64);
  v5 = *((a0 as i64 + 0x28) as *mut u64);
  v9 = (v7 >> 0x39) as u8;
  v7 &= v5;
  v10 = *((v4 + v7) as *mut u64);
  v2 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == v9),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == v9),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == v9),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == v9),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == v9),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == v9),CONCAT11(-(((v10 as u64) >> 8) as u8 == v9),-(v10 as u8 == v9)))))))) & 0x8080808080808080;
  loop {
    if v2 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 != 0 {
        return 0;
      }
      v8 += 8;
      v7 = v7 + v8 & v5;
      v10 = *((v4 + v7) as *mut u64);
      v2 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == v9),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == v9),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == v9),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == v9),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == v9),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == v9),CONCAT11(-(((v10 as u64) >> 8) as u8 == v9),-(v10 as u8 == v9)))))))) & 0x8080808080808080;
      continue;
    }
    v6 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
    v1 = v4 + (v7 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v5) * -0x78;
    if (*a1).field_0x8 == *((v1 + -0x70) as *mut u64) && v3 == *((v1 + -0x78) as *mut i64) {
      if *((v1 + -0x68) as *mut i64) != (*a2).field_0x0 {
        return 0;
      }
      if *((v1 + -0x60) as *mut u8) != (*a2).field_0x8 {
        return 0;
      }
      if *((v1 + -0x60) as *mut u8) != b'\0' { // branch-flip
        if *((v1 + -0x57) as *mut i64) != *((&mut a2[1].field_0x0 as i64 + 1) as *mut i64) || *((v1 + -0x5f) as *mut i64) != *((*a2).field_0x9 as *mut i64) {
          return 0;
        }
      }
      else if (*((v1 + -0x5f) as *mut i64) != *((*a2).field_0x9 as *mut i64) || *((v1 + -0x57) as *mut i64) != *((&mut a2[1].field_0x0 as i64 + 1) as *mut i64)) || *((v1 + -0x4f) as *mut i32) != *(a2[1].field_0x9 as *mut i32) {
        return 0;
      }
      if *((v1 + -0x48) as *mut i64) != (*a3).field_0x0 {
        return 0;
      }
      if *((v1 + -0x40) as *mut u8) != (*a3).field_0x8 {
        return 0;
      }
      if *((v1 + -0x40) as *mut u8) != b'\0' {
        v8 = v1 + -0x28;
        if *((v1 + -0x3f) as *mut i64) != *((*a3).field_0x9 as *mut i64) || *((v1 + -0x37) as *mut i64) != *((&mut a3[1].field_0x0 as i64 + 1) as *mut i64) {
          v8 = 0;
        }
        return v8;
      }
      v8 = v1 + -0x28;
      if (*((v1 + -0x3f) as *mut i64) != *((*a3).field_0x9 as *mut i64) || *((v1 + -0x37) as *mut i64) != *((&mut a3[1].field_0x0 as i64 + 1) as *mut i64)) || *((v1 + -0x2f) as *mut i32) != *(a3[1].field_0x9 as *mut i32) {
        v8 = 0;
      }
      return v8;
    }
    v2 = v2 - 1 & v2;
  }
}
