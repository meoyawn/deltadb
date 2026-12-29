// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::diff_stat_colors
// Address: 0x104a5be08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings16diff_stat_colors(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: *mut i64; // x23
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x80 | x8
  let mut v4: *mut i64; // x0 | x20
  let mut v5: *mut (); // x1
  let mut v6: u8; // b8 | d8 | h8 | s8 | w8
  let mut v7: i64; // x21 | x24 | x8
  let mut v8: *mut u64; // x8
  let mut v9: u64; // x11 | x25 | x9
  let mut v10: u64; // x0 | x27 | x9
  let mut v11: i64; // x10 | x23
  let mut v12: u64; // x11 | x12 | x28
  let mut v13: i64; // x13 | x26 | x9
  let mut v14: u64; // x12 | x21
  let mut v15: *mut (); // x22
  let mut v16: [u8; 16]; // q0
  let mut v17: u64; // d2 | d9 | q0
  let mut v18: i64; // stack - 0x78 | x9
  
  v4 = __RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme() as *mut i64;
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v7 = 0;
    v9 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v16 = ZEXT816(0x6363636363636363);
    v12 = v9 & 0xc71ac4e68ddd59f2;
    v17 = *((v11 + v12) as *mut u64);
    v14 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
    loop {
      if v14 == 0 {
        if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
          v7 += 8;
          v12 = v12 + v7 & v9;
          v17 = *((v11 + v12) as *mut u64);
          v14 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
          continue;
        }
        /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
      }
      v10 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
      v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v10 >> 0x20 | v10 << 0x20) as u64) >> 3) & v9) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v7 = *((v13 + -0x10) as *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v7);
        if v18 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
        }
        v13 = *v4;
        v14 = *((v13 + 0xc40) as *mut u8) as u64;
        v11 = v14 - 0x17;
        if *((v13 + 0xc40) as *mut u8) <= 0x17 {
          v11 = 0;
        }
        if v11 != 0 { // branch-flip
          if v11 != 1 { // branch-flip
            v14 = *((v13 + 0xc50) as *mut u64);
            v15 = (*((v13 + 0xc48) as *mut i64) + 0x10) as *mut ();
          }
          else {
            v15 = *((v13 + 0xc48) as *mut *mut ());
            v14 = *((v13 + 0xc50) as *mut u64);
          }
        }
        else {
          v15 = (v13 + 0xc41) as *mut ();
        }
        if (*((v7 + 0x1d3) as *mut u8) != b'\0' && (*((a1 as i64 + 0x408) as *mut i64) != 0)) {
          v7 = 0;
          v10 = *((a1 as i64 + 0x3f8) as *mut u64);
          v11 = *((a1 as i64 + 0x3f0) as *mut i64);
          v16 = ZEXT816(0x4b4b4b4b4b4b4b4b);
          v9 = v10 & 0x96d6934e0a865f8e;
          v17 = *((v11 + v9) as *mut u64);
          v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_104a5bfb8 */ panic!("kuna: unstructured goto to label_104a5bfb8");
        }
        /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
      }
      v14 = v14 - 1 & v14;
    }
  }
  /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
// label_104a5bfb8:
  if v12 == 0 {
    if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
      v7 += 8;
      v9 = v9 + v7 & v10;
      v17 = *((v11 + v9) as *mut u64);
      v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5bfb8 */ panic!("kuna: unstructured goto to label_104a5bfb8");
    }
    /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
  }
  v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
  v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
  v13 = v11 + (v9 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
  if *((v13 + -0x18) as *mut i64) != -0x69296cb1f579a072 || *((v13 + -0x20) as *mut i64) != -0x40a64ff8c024039 {
    v12 = v12 - 1 & v12;
    /* kuna: unstructured goto to label_104a5bfb8 */ panic!("kuna: unstructured goto to label_104a5bfb8");
  }
  v1 = *((v13 + -0x10) as *mut *mut i64);
  (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v1);
  if v18 != -0x69296cb1f579a072 || v3 != -0x40a64ff8c024039 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  }
  if v1[3] != 0 {
    v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECse8sEpx4w0MC_14delta_settings(&mut v1[4],v15,v14);
    v7 = 0;
    v11 = *v1;
    v9 = v1[1];
    v6 = (v10 >> 0x39) as u8;
    v10 &= v9;
    v17 = *((v11 + v10) as *mut u64);
    v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == v6),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == v6),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == v6),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == v6),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == v6),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == v6),CONCAT11(-(((v17 as u64) >> 8) as u8 == v6),-(v17 as u8 == v6)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_104a5c088 */ panic!("kuna: unstructured goto to label_104a5c088");
  }
  /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
// label_104a5c088:
  if v12 != 0 {
    v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v10 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x98;
    if (v14 == *((v13 + -0x88) as *mut u64) && (v5 = *((v13 + -0x90) as *mut *mut ()), memcmp(v15,v5,v14) == 0)) {
      v17 = *((v13 + -0x18) as *mut u64);
      *a0 = *((v13 + -0x20) as *mut u64);
      a0[1] = v17;
      v8 = (v13 + -0x10) as *mut u64;
      /* kuna: unstructured goto to label_104a5c120 */ panic!("kuna: unstructured goto to label_104a5c120");
    }
    v12 = v12 - 1 & v12;
    /* kuna: unstructured goto to label_104a5c088 */ panic!("kuna: unstructured goto to label_104a5c088");
  }
  if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
    v7 += 8;
    v10 = v10 + v7 & v9;
    v17 = *((v11 + v10) as *mut u64);
    v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == v6),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == v6),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == v6),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == v6),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == v6),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == v6),CONCAT11(-(((v17 as u64) >> 8) as u8 == v6),-(v17 as u8 == v6)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_104a5c088 */ panic!("kuna: unstructured goto to label_104a5c088");
  }
// label_104a5c10c:
  v7 = *v4;
  v17 = *((v7 + 0x2b0) as *mut u64);
  *a0 = *((v7 + 0x2a8) as *mut u64);
  a0[1] = v17;
  v8 = (v7 + 0x128) as *mut u64;
// label_104a5c120:
  v17 = v8[1];
  a0[2] = *v8;
  a0[3] = v17;
  return;
}
