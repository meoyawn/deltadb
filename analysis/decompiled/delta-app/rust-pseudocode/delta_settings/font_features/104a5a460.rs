// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::font_features
// Address: 0x104a5a460; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings13font_features(mut a0: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: *mut u64; // x0
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d2
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) != 0 {
    v5 = 0;
    v6 = *((a0 as i64 + 0x3f8) as *mut u64);
    v7 = *((a0 as i64 + 0x3f0) as *mut i64);
    v8 = v6 & 0xc71ac4e68ddd59f2;
    v10 = *((v7 + v8) as *mut u64);
    v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
// label_104a5a4c4:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a5a4c4 */ panic!("kuna: unstructured goto to label_104a5a4c4");
      }
      /* kuna: unstructured goto to label_104a5a558 */ panic!("kuna: unstructured goto to label_104a5a558");
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v9 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5a4c4 */ panic!("kuna: unstructured goto to label_104a5a4c4");
    }
    v5 = *((v9 + -0x10) as *mut i64);
    (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
    if v11 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
    if *((v5 + 0x1ca) as *mut u8) & 1 == 0 {
      __RNvMNtNtCsknDSj2gI8Pz_4gpui11text_system13font_featuresNtB2_12FontFeatures17disable_ligatures(); // tail-call
      return;
    }
  }
// label_104a5a558:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
  if v4 != core::ptr::null_mut__ {
    *v4 = 1;
    v4[1] = 1;
    v4[2] = 0;
    v4[3] = 8;
    v4[4] = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
}
