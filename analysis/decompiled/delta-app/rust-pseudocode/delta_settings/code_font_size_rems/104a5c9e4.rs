// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::code_font_size_rems
// Address: 0x104a5c9e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings19code_font_size_rems(mut a0: *mut ()) -> u64 // early-return x2
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: f32; // d0 | d1 | s1
  let mut v10: u64; // d0 | d3
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 0x3f700000;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v10 = *((v6 + v7) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v4 += 8;
        v7 = v7 + v4 & v5;
        v10 = *((v6 + v7) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0x3f700000;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v8 = v6 + (v7 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v5) * -0x20;
    if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v4 = *((v8 + -0x10) as *mut i64);
      (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,0x3f700000,v4);
      if v11 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
        v10 = NEON_ucvtf(NEON_umin(NEON_umax(CONCAT44(*((v4 + 0x1bc) as *mut u32),*((v4 + 0x1c4) as *mut u32)),0x600000006,4),0x6400000064,4),4);
        v9 = ((v10 as u64) >> 0x20) as f32;
        return CONCAT44(v9 / v9,v10 as f32 / v9);
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}
