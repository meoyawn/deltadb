// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::file_editor_base_style
// Address: 0x104a5d808; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22file_editor_base_style(mut a0: *mut [u8; 16], mut a1: u8, mut a2: *mut ()) // return-dupe
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160
  let mut v4: i64; // stack - 0x160 | x8
  let mut v5: [*mut i64; 2]; // stack - 0x100 | x8
  let mut v6: [*mut i64; 3]; // stack - 0xf0 | x8
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x90
  let mut v8: *mut [u8; 16]; // x0 | x22
  let mut v9: i64; // tmp_ldxn | x22 | x23 | x8
  let mut v10: u64; // x9
  let mut v11: i64; // x10
  let mut v12: u64; // x11
  let mut v13: i64; // x13
  let mut v14: u64; // x24
  let mut v15: u64; // d0 | q0
  let mut v16: [u8; 16]; // d0 | q0
  let mut v17: [u8; 16]; // d2 | q0 | q2
  let mut v18: [u8; 16]; // d2 | q0 | q2
  let mut v19: [u8; 16]; // d2 | q0 | q2 | x1:x0
  let mut v20: [u8; 16]; // d2 | q2
  let mut v21: f32; // s0 | s1 | stack - 0x170
  let mut v22: i64; // stack - 0x158 | x9
  let mut v23: [u8; 16]; // q0 | stack - 0x150
  let mut v24: [u8; 16]; // q2 | stack - 0x140
  let mut v25: u64; // d0 | stack - 0x120
  let mut v26: u64; // q0 | stack - 0x118
  let mut v27: u64; // stack - 0x110 | x8
  let mut v28: u8; // stack - 0x108 | w8
  let mut v29: u64; // stack - 0xd8 | x8
  let mut v30: u64; // d0 | stack - 0xd0
  let mut v31: u64; // q0 | stack - 0xc8
  let mut v32: u32; // stack - 0xc0 | w8
  let mut v33: u64; // d0 | stack - 0xbc
  let mut v34: u32; // stack - 0xb4
  let mut v35: u32; // stack - 0xb0
  let mut v36: u32; // stack - 0xac
  let mut v37: u64; // q0 | stack - 0xa8
  let mut v38: u32; // s0 | stack - 0xa0
  let mut v39: u8; // stack - 0x9b | w8
  let mut v40: u8; // stack - 0x9a | w8
  let mut v41: u64; // stack - 0x80 | x8
  
  v14 = 0xc71ac4e68ddd59f2;
  v19._0_16_ = __RNvNtCsl6pDUPZQ0oq_5theme23theme_settings_provider14theme_settings(a2);
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a2 as i64 + 0x3f8) as *mut u64);
    v11 = *((a2 as i64 + 0x3f0) as *mut i64);
    v17._0_16_ = ZEXT816(0x6363636363636363);
    v12 = v10 & 0xc71ac4e68ddd59f2;
    v18._0_8_ = *((v11 + v12) as *mut u64);
    v18._8_8_ = 0;
    v1 = CONCAT17(-((v18._0_8_ >> 0x38) as u8 == SUB161(v17._0_16_,7)),CONCAT16(-((v18._0_8_ >> 0x30) as u8 == SUB161(v17._0_16_,6)),CONCAT15(-((v18._0_8_ >> 0x28) as u8 == SUB161(v17._0_16_,5)),CONCAT14(-((v18._0_8_ >> 0x20) as u8 == SUB161(v17._0_16_,4)),CONCAT13(-((v18._0_8_ >> 0x18) as u8 == SUB161(v17._0_16_,3)),CONCAT12(-((v18._0_8_ >> 0x10) as u8 == SUB161(v17._0_16_,2)),CONCAT11(-((v18._0_8_ >> 8) as u8 == SUB161(v17._0_16_,1)),-(v18._0_8_ as u8 == SUB161(v17._0_16_,0))))))))) & 0x8080808080808080;
    loop {
      if v1 == 0 {
        if NEON_umaxv(CONCAT17(-(SUB161(v18._0_16_,7) == 0xff),CONCAT16(-(SUB161(v18._0_16_,6) == 0xff),CONCAT15(-(SUB161(v18._0_16_,5) == 0xff),CONCAT14(-(SUB161(v18._0_16_,4) == 0xff),CONCAT13(-(SUB161(v18._0_16_,3) == 0xff),CONCAT12(-(SUB161(v18._0_16_,2) == 0xff),CONCAT11(-(SUB161(v18._0_16_,1) == 0xff),-(SUB161(v18._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          v9 += 8;
          v12 = v12 + v9 & v10;
          v18._0_8_ = *((v11 + v12) as *mut u64);
          v18._8_8_ = 0;
          v1 = CONCAT17(-((v18._0_8_ >> 0x38) as u8 == SUB161(v17._0_16_,7)),CONCAT16(-((v18._0_8_ >> 0x30) as u8 == SUB161(v17._0_16_,6)),CONCAT15(-((v18._0_8_ >> 0x28) as u8 == SUB161(v17._0_16_,5)),CONCAT14(-((v18._0_8_ >> 0x20) as u8 == SUB161(v17._0_16_,4)),CONCAT13(-((v18._0_8_ >> 0x18) as u8 == SUB161(v17._0_16_,3)),CONCAT12(-((v18._0_8_ >> 0x10) as u8 == SUB161(v17._0_16_,2)),CONCAT11(-((v18._0_8_ >> 8) as u8 == SUB161(v17._0_16_,1)),-(v18._0_8_ as u8 == SUB161(v17._0_16_,0))))))))) & 0x8080808080808080;
          continue;
        }
        v9 = 0;
        /* kuna: unstructured goto to label_104a5d980 */ panic!("kuna: unstructured goto to label_104a5d980");
      }
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v9 = *((v13 + -0x10) as *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v9);
        if v22 != -0x38e53b197222a60e || v4 != -0x2d620ed814110a65 {
          /* kuna: unstructured goto to label_104a5de08 */ panic!("kuna: unstructured goto to label_104a5de08");
        }
        /* kuna: unstructured goto to label_104a5d980 */ panic!("kuna: unstructured goto to label_104a5d980");
      }
      v1 = v1 - 1 & v1;
    }
  }
  v9 = 0;
// label_104a5d980:
  if a1 & 1 == 0 {
    if v9 != 0 { // branch-flip
      v15 = NEON_ucvtf(NEON_umin(NEON_umax(CONCAT44(*((v9 + 0x1bc) as *mut u32),*((v9 + 0x1c4) as *mut u32)),0x600000006,4),0x6400000064,4),4);
      v21 = v15 as f32 / ((v15 as u64) >> 0x20) as f32;
    }
    else {
      v21 = 0.9375;
    }
    v8 = (**((SUB168(v19._0_16_,8) + 0x20) as *mut *mut *const ()))(SUB168(v19._0_16_,0),a2) as *mut [u8; 16];
    if (*v8)[0] == 0x19 {
      /* kuna: unstructured goto to label_104a5de20 */ panic!("kuna: unstructured goto to label_104a5de20");
    }
    v7._0_16_ = *v8;
    v41 = *(v8[1] as *mut u64);
    if *((a2 as i64 + 0x408) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
    }
    /* kuna: unstructured goto to label_104a5dbb8 */ panic!("kuna: unstructured goto to label_104a5dbb8");
  }
  if v9 != 0 { // branch-flip
    v15 = NEON_ucvtf(NEON_umin(NEON_umax(*((v9 + 0x1bc) as *mut u64),0x600000006,4),0x6400000064,4),4);
    v21 = ((v15 as u64) >> 0x20) as f32 / v15 as f32;
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  else {
    v21 = 0.9375;
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  if v9 != 0 {
    v9 = 0;
    v10 = *((a2 as i64 + 0x3f8) as *mut u64);
    v11 = *((a2 as i64 + 0x3f0) as *mut i64);
    v18._0_16_ = ZEXT816(0x7e7e7e7e7e7e7e7e);
    v12 = v10 & 0xfd395474feef476b;
    v17._0_8_ = *((v11 + v12) as *mut u64);
    v17._8_8_ = 0;
    v1 = CONCAT17(-((v17._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v17._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v17._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v17._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v17._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v17._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v17._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v17._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
// label_104a5da0c:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x2c6ab8b0110b895 && *((v13 + -0x20) as *mut i64) == -0x4a972f88a701e5d8 {
        v8 = *((v13 + -0x10) as *mut *mut [u8; 16]);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v8);
        if v22 != -0x2c6ab8b0110b895 || v4 != -0x4a972f88a701e5d8 {
          /* kuna: unstructured goto to label_104a5de08 */ panic!("kuna: unstructured goto to label_104a5de08");
        }
        /* kuna: unstructured goto to label_104a5daac */ panic!("kuna: unstructured goto to label_104a5daac");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5da0c */ panic!("kuna: unstructured goto to label_104a5da0c");
    }
    if NEON_umaxv(CONCAT17(-(SUB161(v17._0_16_,7) == 0xff),CONCAT16(-(SUB161(v17._0_16_,6) == 0xff),CONCAT15(-(SUB161(v17._0_16_,5) == 0xff),CONCAT14(-(SUB161(v17._0_16_,4) == 0xff),CONCAT13(-(SUB161(v17._0_16_,3) == 0xff),CONCAT12(-(SUB161(v17._0_16_,2) == 0xff),CONCAT11(-(SUB161(v17._0_16_,1) == 0xff),-(SUB161(v17._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v17._0_8_ = *((v11 + v12) as *mut u64);
      v17._8_8_ = 0;
      v1 = CONCAT17(-((v17._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v17._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v17._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v17._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v17._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v17._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v17._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v17._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5da0c */ panic!("kuna: unstructured goto to label_104a5da0c");
    }
  }
  v8 = (**((SUB168(v19._0_16_,8) + 0x18) as *mut *mut *const ()))(SUB168(v19._0_16_,0),a2) as *mut [u8; 16];
// label_104a5daac:
  if (*v8)[0] != 0x19 { // branch-flip
    v7._0_16_ = *v8;
    v41 = *(v8[1] as *mut u64);
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  else {
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v7,v8);
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  if v9 == 0 {
    /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
  }
  v9 = 0;
  v10 = *((a2 as i64 + 0x3f8) as *mut u64);
  v11 = *((a2 as i64 + 0x3f0) as *mut i64);
  v18._0_16_ = ZEXT816(0x6363636363636363);
  v12 = v10 & 0xc71ac4e68ddd59f2;
  v19._0_8_ = *((v11 + v12) as *mut u64);
  v19._8_8_ = 0;
  v1 = CONCAT17(-((v19._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v19._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v19._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v19._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v19._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v19._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v19._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v19._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
  loop {
    while v1 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v19._0_16_,7) == 0xff),CONCAT16(-(SUB161(v19._0_16_,6) == 0xff),CONCAT15(-(SUB161(v19._0_16_,5) == 0xff),CONCAT14(-(SUB161(v19._0_16_,4) == 0xff),CONCAT13(-(SUB161(v19._0_16_,3) == 0xff),CONCAT12(-(SUB161(v19._0_16_,2) == 0xff),CONCAT11(-(SUB161(v19._0_16_,1) == 0xff),-(SUB161(v19._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
      }
      v9 += 8;
      v14 = v12 + v9;
      v12 = v14 & v10;
      v19._0_8_ = *((v11 + v12) as *mut u64);
      v19._8_8_ = 0;
      v1 = CONCAT17(-((v19._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v19._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v19._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v19._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v19._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v19._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v19._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v19._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
    if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      break;
    }
    v1 = v1 - 1 & v1;
  }
// label_104a5dc68:
  v9 = *((v13 + -0x10) as *mut i64);
  (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v9);
  if v22 != -0x38e53b197222a60e || v4 != -0x2d620ed814110a65 { // branch-flip
// label_104a5de08:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
    loop {
      v8 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28) as *mut [u8; 16];
// label_104a5de20:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v7,v8);
      if *((a2 as i64 + 0x408) as *mut i64) != 0 {
// label_104a5dbb8:
        v9 = 0;
        v10 = *((a2 as i64 + 0x3f8) as *mut u64);
        v11 = *((a2 as i64 + 0x3f0) as *mut i64);
        v19._0_16_ = ZEXT816(0x6363636363636363);
        v12 = v14 & v10;
        v20._0_8_ = *((v11 + v12) as *mut u64);
        v20._8_8_ = 0;
        v1 = CONCAT17(-((v20._0_8_ >> 0x38) as u8 == SUB161(v19._0_16_,7)),CONCAT16(-((v20._0_8_ >> 0x30) as u8 == SUB161(v19._0_16_,6)),CONCAT15(-((v20._0_8_ >> 0x28) as u8 == SUB161(v19._0_16_,5)),CONCAT14(-((v20._0_8_ >> 0x20) as u8 == SUB161(v19._0_16_,4)),CONCAT13(-((v20._0_8_ >> 0x18) as u8 == SUB161(v19._0_16_,3)),CONCAT12(-((v20._0_8_ >> 0x10) as u8 == SUB161(v19._0_16_,2)),CONCAT11(-((v20._0_8_ >> 8) as u8 == SUB161(v19._0_16_,1)),-(v20._0_8_ as u8 == SUB161(v19._0_16_,0))))))))) & 0x8080808080808080;
// label_104a5dc00:
        if v1 != 0 {
          v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
          v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
          v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
          if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
            /* kuna: unstructured goto to label_104a5dc68 */ panic!("kuna: unstructured goto to label_104a5dc68");
          }
          v1 = v1 - 1 & v1;
          /* kuna: unstructured goto to label_104a5dc00 */ panic!("kuna: unstructured goto to label_104a5dc00");
        }
        if NEON_umaxv(CONCAT17(-(SUB161(v20._0_16_,7) == 0xff),CONCAT16(-(SUB161(v20._0_16_,6) == 0xff),CONCAT15(-(SUB161(v20._0_16_,5) == 0xff),CONCAT14(-(SUB161(v20._0_16_,4) == 0xff),CONCAT13(-(SUB161(v20._0_16_,3) == 0xff),CONCAT12(-(SUB161(v20._0_16_,2) == 0xff),CONCAT11(-(SUB161(v20._0_16_,1) == 0xff),-(SUB161(v20._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          v9 += 8;
          v14 = v12 + v9;
          v12 = v14 & v10;
          v20._0_8_ = *((v11 + v12) as *mut u64);
          v20._8_8_ = 0;
          v1 = CONCAT17(-((v20._0_8_ >> 0x38) as u8 == SUB161(v19._0_16_,7)),CONCAT16(-((v20._0_8_ >> 0x30) as u8 == SUB161(v19._0_16_,6)),CONCAT15(-((v20._0_8_ >> 0x28) as u8 == SUB161(v19._0_16_,5)),CONCAT14(-((v20._0_8_ >> 0x20) as u8 == SUB161(v19._0_16_,4)),CONCAT13(-((v20._0_8_ >> 0x18) as u8 == SUB161(v19._0_16_,3)),CONCAT12(-((v20._0_8_ >> 0x10) as u8 == SUB161(v19._0_16_,2)),CONCAT11(-((v20._0_8_ >> 8) as u8 == SUB161(v19._0_16_,1)),-(v20._0_8_ as u8 == SUB161(v19._0_16_,0))))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_104a5dc00 */ panic!("kuna: unstructured goto to label_104a5dc00");
        }
      }
// label_104a5dc94:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if !(v8 == core::ptr::null_mut__) {
        break;
      }
    }
    v16._8_8_ = 1;
    v16._0_8_ = 1;
    *v8 = v16._0_16_;
    *(v8[1] as *mut u64) = 0;
    *(&mut v8[1][8] as *mut u64) = 8;
    *(v8[2] as *mut u64) = 0;
  }
  else {
    if *((v9 + 0x1ca) as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
    }
    v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui11text_system13font_featuresNtB2_12FontFeatures17disable_ligatures() as *mut [u8; 16];
  }
  v9 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a2) as *mut i64);
  v15 = *((v9 + 0x4b4) as *mut u64);
  *(&mut a0[7][8] as *mut u64) = *((v9 + 0x4ac) as *mut u64);
  *(a0[8] as *mut u64) = v15;
  __RNvXs2_NtCsknDSj2gI8Pz_4gpui5styleNtB5_9TextStyleNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v4);
  *(&mut a0[5][8] as *mut u64) = v7._0_8_;
  *(a0[6] as *mut u64) = v7._8_8_;
  *(&mut a0[6][8] as *mut u64) = v41;
  *(a0[7] as *mut *mut [u8; 16]) = v8;
  *(&mut a0[8][8] as *mut u64) = v29;
  *(a0[3] as *mut u32) = 1;
  *(&mut a0[3][4] as *mut f32) = v21;
  *(&mut a0[3][8] as *mut u32) = 1;
  *(&mut a0[3][0xc] as *mut f32) = v21 * 1.4;
  *(a0[0xc] as *mut u32) = v38;
  a0[0xc][5] = v39;
  *(a0[9] as *mut u64) = v30;
  *(&mut a0[9][8] as *mut u64) = v31;
  *(a0[10] as *mut u32) = v32;
  *(&mut a0[10][4] as *mut u64) = v33;
  *(&mut a0[10][0xc] as *mut u64) = CONCAT44(v35,v34);
  *(a0[0xb] as *mut u64) = CONCAT44(v36,v35);
  *(&mut a0[0xb][8] as *mut u64) = v37;
  *(a0[4] as *mut u64) = v25;
  *(&mut a0[4][8] as *mut u64) = v26;
  *(a0[5] as *mut u64) = v27;
  a0[0xc][4] = a1 ^ 1;
  a0[0xc][6] = v40;
  v3._8_8_ = v22;
  v3._0_8_ = v4;
  a0[1] = v23._0_16_;
  a0[2] = v24._0_16_;
  *a0 = v3._0_16_;
  if 0x19 <= v28 {
    v9 = *v5[0];
    *v5[0] = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v5);
    }
  }
  v9 = *v6[0];
  *v6[0] = v9 + -1;
  LORelease();
  if v9 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtB7_3vec3VecTNtNtB7_6string6StringmEEE9drop_slowCsknDSj2gI8Pz_4gpui(v6);
    return;
  }
  return;
}
