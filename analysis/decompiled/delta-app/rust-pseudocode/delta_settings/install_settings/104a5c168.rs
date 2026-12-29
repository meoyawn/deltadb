// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::install_settings
// Address: 0x104a5c168; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings16install_settings(mut a0: *mut (), mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: *mut u8; // stack - 0x4b0 | x0 | x8 | x9
  let mut v3: u64; // tmp
  let mut v4: [u64; 25]; // stack - 0x580
  let mut v5: u8; // stack - 0x2d0 | w20
  let mut v6: *mut i64; // stack - 0x300 | x8
  let mut v7: *mut u64; // x0
  let mut v8: i64; // tmp_ldxn | x20 | x8
  let mut v9: u64; // x9
  let mut v10: i64; // x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: u8; // stack - 0x2d0 | stack - 0x308 | w20
  let mut v14: [u8; 16]; // d0 | q0
  let mut v15: u64; // d2 | stack - 0x4a8 | x1 | x10
  let mut v16: i64; // stack - 0x4b8 | x8
  let mut v17: *mut u8; // stack - 0x4b0 | x9
  let mut v18: u64; // stack - 0x4a8 | x10
  let mut v19: u8; // stack - 0x2d0 | stack - 0x308 | w20 | w8
  let mut v20: [u8; 7]; // stack - 0x307
  let mut v21: u8; // stack - 0x2c0 | stack - 0x2e1 | stack - 0x2f8
  let mut v22: [u8; 7]; // stack - 0x2bf | stack - 0x2e0 | stack - 0x2f7
  let mut v23: u64; // d0 | stack - 0x2f0
  let mut v24: [u8; 7]; // stack - 0x2c7 | stack - 0x2e8
  let mut v25: u8; // stack - 0x2c0 | stack - 0x2e1
  let mut v26: [u8; 7]; // stack - 0x2bf | stack - 0x2e0
  let mut v27: [u8; 7]; // stack - 0x2cf
  let mut v28: u8; // stack - 0x2c8
  let mut v29: [u8; 7]; // stack - 0x2c7
  let mut v30: u8; // stack - 0x2c0
  let mut v31: [u8; 7]; // stack - 0x2bf
  let mut v32: *mut [u8; 16]; // stack - 0x2b8 | x0
  let mut v33: u64; // stack - 0x2b0
  let mut v34: u32; // stack - 0x2a8
  let mut v35: u8; // stack - 0x2a4
  
  v4[0] = 0;
  memcpy(v4,a0,0x290);
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v8 = 0;
    v9 = *((a1 as i64 + 0x3f8) as *mut u64);
    v10 = *((a1 as i64 + 0x3f0) as *mut i64);
    v14._0_16_ = ZEXT816(0x6363636363636363);
    v11 = v9 & 0xc71ac4e68ddd59f2;
    v15 = *((v10 + v11) as *mut u64);
    v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14._0_16_,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14._0_16_,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14._0_16_,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14._0_16_,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14._0_16_,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14._0_16_,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14._0_16_,1)),-(v15 as u8 == SUB161(v14._0_16_,0))))))))) & 0x8080808080808080;
// label_104a5c1ec:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
        v8 += 8;
        v11 = v11 + v8 & v9;
        v15 = *((v10 + v11) as *mut u64);
        v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14._0_16_,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14._0_16_,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14._0_16_,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14._0_16_,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14._0_16_,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14._0_16_,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14._0_16_,1)),-(v15 as u8 == SUB161(v14._0_16_,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a5c1ec */ panic!("kuna: unstructured goto to label_104a5c1ec");
      }
      /* kuna: unstructured goto to label_104a5c288 */ panic!("kuna: unstructured goto to label_104a5c288");
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v12 = v10 + (v11 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v12 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v12 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5c1ec */ panic!("kuna: unstructured goto to label_104a5c1ec");
    }
    v8 = *((v12 + -0x10) as *mut i64);
    (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v5,v8);
    if CONCAT71(v29,v28) != -0x38e53b197222a60e || CONCAT71(v27,v5) != -0x2d620ed814110a65 {
      /* kuna: unstructured goto to label_104a5c3d4 */ panic!("kuna: unstructured goto to label_104a5c3d4");
    }
    if *((v8 + 0x278) as *mut u8) != 0xff {
      v7 = (v8 + 0x278) as *mut u64;
      if *((v8 + 0x278) as *mut u8) == 0x19 {
        /* kuna: unstructured goto to label_104a5c3e0 */ panic!("kuna: unstructured goto to label_104a5c3e0");
      }
      v27 = ((*v7 as u64) >> 8) as [u8; 7];
      v5 = *v7 as u8;
      v29 = ((*((v8 + 0x280) as *mut u64) as u64) >> 8) as [u8; 7];
      v28 = *((v8 + 0x280) as *mut u64) as u8;
      v31 = ((*((v8 + 0x288) as *mut u64) as u64) >> 8) as [u8; 7];
      v30 = *((v8 + 0x288) as *mut u64) as u8;
      /* kuna: unstructured goto to label_104a5c37c */ panic!("kuna: unstructured goto to label_104a5c37c");
    }
  }
// label_104a5c288:
  v13 = 0xff;
  if v19 != 0xff && 0x18 < v19 {
    /* kuna: unstructured goto to label_104a5c3a0 */ panic!("kuna: unstructured goto to label_104a5c3a0");
  }
  loop {
    v6 = CONCAT71(v24,((v23 as u64) >> 0x38) as u8) as *mut i64;
    v20 = v23 as [u8; 7];
    v22 = v26;
    v21 = v25;
    v15 = 0xd;
    if v16 != -1 {
      v15 = v18;
    }
    v2 = _IBM_Plex_Sanssettings_persistence_is_unavailable_;
    if v16 != -1 {
      v2 = v17;
    }
    v19 = v13;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v5,v2,v15);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v32 != core::ptr::null_mut__ {
      break;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_104a5c3d4:
    v7 = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968) as *mut u64;
// label_104a5c3e0:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v5,v7);
// label_104a5c37c:
    v23 = CONCAT17(v28,v27);
    v24 = v29;
    v26 = v31;
    v25 = v30;
    v13 = v5;
    if v19 != 0xff && 0x19 <= v19 {
// label_104a5c3a0:
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
      if v8 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v6);
      }
    }
  }
  v14._8_8_ = 1;
  v14._0_8_ = 1;
  *v32 = v14._0_16_;
  *(v32[1] as *mut u64) = 0;
  *(&mut v32[1][8] as *mut u64) = 8;
  *(v32[2] as *mut u64) = 0;
  v33 = 0;
  v34 = 0x43c80000;
  v35 = 0;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings16AppliedProseFontEBS_(a1,&mut v5);
  memcpy(&mut v5,v4,0x290);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings8SettingsEBS_(a1,&mut v5);
  return;
}
