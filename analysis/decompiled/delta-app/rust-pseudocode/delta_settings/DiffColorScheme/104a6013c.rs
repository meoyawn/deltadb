// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::DiffColorScheme>::palette_override
// Address: 0x104a6013c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override(mut a0: *mut u32, mut a1: i32, mut a2: *mut (), mut a3: u64, mut a4: *mut ())
{
  let mut v1: *mut i64; // x21
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x80 | x8
  let mut v4: u64; // x0 | x13 | x26
  let mut v5: *mut (); // x1
  let mut v6: u8; // b8 | d8 | h8 | s8 | w8
  let mut v7: u32; // w9
  let mut v8: i64; // x23 | x9
  let mut v9: u64; // x10 | x27
  let mut v10: i64; // x11 | x21
  let mut v11: u64; // x12 | x24
  let mut v12: i64; // x14 | x28
  let mut v13: [u8; 16]; // q0
  let mut v14: u64; // d1
  let mut v15: u64; // q1
  let mut v16: u64; // d2 | d9 | q0
  let mut v17: u8; // h9
  let mut v18: u8; // s9
  let mut v19: u8; // s9
  let mut v20: u8; // d9
  let mut v21: u8; // d9
  let mut v22: u8; // d9
  let mut v23: u8; // d9
  let mut v24: i64; // stack - 0x78 | x9
  
  if a1 != 0 { // branch-flip
    v7 = 0;
    if *((a4 as i64 + 0x408) as *mut i64) != 0 {
      v8 = 0;
      v9 = *((a4 as i64 + 0x3f8) as *mut u64);
      v10 = *((a4 as i64 + 0x3f0) as *mut i64);
      v13 = ZEXT816(0x4b4b4b4b4b4b4b4b);
      v11 = v9 & 0x96d6934e0a865f8e;
      v16 = *((v10 + v11) as *mut u64);
      v4 = CONCAT17(-(((v16 as u64) >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-(((v16 as u64) >> 8) as u8 == SUB161(v13,1)),-(v16 as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
// label_104a601b4:
      loop {
        if v4 == 0 {
          /* kuna: unstructured goto to label_104a601e8 */ panic!("kuna: unstructured goto to label_104a601e8");
        }
        v2 = (v4 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v4 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v12 = v10 + (v11 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x20;
        if *((v12 + -0x18) as *mut i64) == -0x69296cb1f579a072 && *((v12 + -0x20) as *mut i64) == -0x40a64ff8c024039 {
          v1 = *((v12 + -0x10) as *mut *mut i64);
          (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v1);
          if v24 != -0x69296cb1f579a072 || v3 != -0x40a64ff8c024039 {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if v1[3] != 0 {
            v4 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECse8sEpx4w0MC_14delta_settings(&mut v1[4],a2,a3);
            v8 = 0;
            v10 = *v1;
            v11 = v1[1];
            v6 = (v4 >> 0x39) as u8;
            loop {
              v4 &= v11;
              v16 = *((v10 + v4) as *mut u64);
              v17 = ((v16 as u64) >> 8) as u8;
              v18 = ((v16 as u64) >> 0x10) as u8;
              v19 = ((v16 as u64) >> 0x18) as u8;
              v20 = ((v16 as u64) >> 0x20) as u8;
              v21 = ((v16 as u64) >> 0x28) as u8;
              v22 = ((v16 as u64) >> 0x30) as u8;
              v23 = ((v16 as u64) >> 0x38) as u8;
              v9 = CONCAT17(-(v23 == v6),CONCAT16(-(v22 == v6),CONCAT15(-(v21 == v6),CONCAT14(-(v20 == v6),CONCAT13(-(v19 == v6),CONCAT12(-(v18 == v6),CONCAT11(-(v17 == v6),-(v16 as u8 == v6)))))))) & 0x8080808080808080;
              while v9 != 0 {
                v2 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
                v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                v12 = v10 + (v4 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v11) * -0x98;
                if (a3 == *((v12 + -0x88) as *mut u64) && (v5 = *((v12 + -0x90) as *mut *mut ()), memcmp(a2,v5,a3) == 0)) {
                  v16 = *((v12 + -0x38) as *mut u64);
                  v14 = *((v12 + -0x30) as *mut u64);
                  v15 = *((v12 + -0x28) as *mut u64);
                  *(&mut a0[0x11] as *mut u64) = *((v12 + -0x40) as *mut u64);
                  *(&mut a0[0x13] as *mut u64) = v16;
                  *(&mut a0[0x15] as *mut u64) = v14;
                  *(&mut a0[0x17] as *mut u64) = v15;
                  v16 = *((v12 + -0x18) as *mut u64);
                  v14 = *((v12 + -0x10) as *mut u64);
                  v15 = *((v12 + -8) as *mut u64);
                  *(&mut a0[0x19] as *mut u64) = *((v12 + -0x20) as *mut u64);
                  *(&mut a0[0x1b] as *mut u64) = v16;
                  *(&mut a0[0x1d] as *mut u64) = v14;
                  *(&mut a0[0x1f] as *mut u64) = v15;
                  v16 = *((v12 + -0x78) as *mut u64);
                  v14 = *((v12 + -0x70) as *mut u64);
                  v15 = *((v12 + -0x68) as *mut u64);
                  *(&mut a0[1] as *mut u64) = *((v12 + -0x80) as *mut u64);
                  *(&mut a0[3] as *mut u64) = v16;
                  *(&mut a0[5] as *mut u64) = v14;
                  *(&mut a0[7] as *mut u64) = v15;
                  v16 = *((v12 + -0x58) as *mut u64);
                  v14 = *((v12 + -0x50) as *mut u64);
                  v15 = *((v12 + -0x48) as *mut u64);
                  *(&mut a0[9] as *mut u64) = *((v12 + -0x60) as *mut u64);
                  *(&mut a0[0xb] as *mut u64) = v16;
                  v7 = 1;
                  *(&mut a0[0xd] as *mut u64) = v14;
                  *(&mut a0[0xf] as *mut u64) = v15;
                  /* kuna: unstructured goto to label_104a60304 */ panic!("kuna: unstructured goto to label_104a60304");
                }
                v9 = v9 - 1 & v9;
              }
              if NEON_umaxv(CONCAT17(-(v23 == 0xff),CONCAT16(-(v22 == 0xff),CONCAT15(-(v21 == 0xff),CONCAT14(-(v20 == 0xff),CONCAT13(-(v19 == 0xff),CONCAT12(-(v18 == 0xff),CONCAT11(-(v17 == 0xff),-(v16 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v8 += 8;
              v4 += v8;
            }
            /* kuna: unstructured goto to label_104a60300 */ panic!("kuna: unstructured goto to label_104a60300");
          }
          v7 = 0;
          break;
        }
        v4 = v4 - 1 & v4;
      }
    }
  }
  else {
// label_104a60300:
    v7 = 0;
  }
// label_104a60304:
  *a0 = v7;
  return;
// label_104a601e8:
  if NEON_umaxv(CONCAT17(-(((v16 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v16 as u64) >> 8) as u8 == 0xff),-(v16 as u8 == 0xff)))))))),1) & 1 == 0 {
    v8 += 8;
    v11 = v11 + v8 & v9;
    v16 = *((v10 + v11) as *mut u64);
    v4 = CONCAT17(-(((v16 as u64) >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-(((v16 as u64) >> 8) as u8 == SUB161(v13,1)),-(v16 as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_104a601b4 */ panic!("kuna: unstructured goto to label_104a601b4");
  }
  /* kuna: unstructured goto to label_104a60300 */ panic!("kuna: unstructured goto to label_104a60300");
}
