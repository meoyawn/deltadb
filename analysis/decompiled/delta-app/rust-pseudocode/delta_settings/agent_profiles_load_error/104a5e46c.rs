// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::agent_profiles_load_error
// Address: 0x104a5e46c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings25agent_profiles_load_error(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: *mut i64; // stack - 0xf0 | x20 | x21
  let mut v3: u64; // tmp
  let mut v4: *mut i64; // stack - 0xf0 | x21 | x8
  let mut v5: i64; // stack - 0xa0 | x8
  let mut v6: i64; // stack - 0x60 | x22
  let mut v7: u8; // stack - 0x41
  let mut v8: i32; // w0
  let mut v9: i64; // d0 | stack - 0x100 | stack - 0x58 | x1 | x21 | x8
  let mut v10: u64; // x9
  let mut v11: i64; // q0 | stack - 0x50 | stack - 0xf8 | x10 | x8
  let mut v12: u64; // x11
  let mut v13: i64; // stack - 0x60 | x13 | x22
  let mut v14: [u8; 16]; // q0
  let mut v15: u64; // d2
  let mut v16: i64; // d0 | stack - 0xa0 | stack - 0xe8 | x9
  let mut v17: u64; // q0 | stack - 0x98 | stack - 0xe0
  let mut v18: i64; // stack - 0xd8 | x9
  let mut v19: i64; // stack - 0xd0 | x9
  let mut v20: i64; // stack - 0x98 | x9
  let mut v21: i64; // d0 | stack - 0x100 | stack - 0x58
  let mut v22: i64; // q0 | stack - 0x50 | stack - 0xf8
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v14 = ZEXT816(0x6363636363636363);
    v12 = v10 & 0xc71ac4e68ddd59f2;
    v15 = *((v11 + v12) as *mut u64);
    v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
// label_104a5e4dc:
    if v1 != 0 {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v9 = *((v13 + -0x10) as *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v5,v9);
        if v20 != -0x38e53b197222a60e || v5 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v4,v9 + 0x198);
        v2 = v4;
        /* kuna: unstructured goto to label_104a5e554 */ panic!("kuna: unstructured goto to label_104a5e554");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5e4dc */ panic!("kuna: unstructured goto to label_104a5e4dc");
    }
    if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v15 = *((v11 + v12) as *mut u64);
      v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5e4dc */ panic!("kuna: unstructured goto to label_104a5e4dc");
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&mut v4);
  v2 = v4;
// label_104a5e554:
  if v2 != 0xffffffffffffffff as *mut i64 { // branch-flip
    v4 = v2;
    if v19 != 0 {
      v11 = v19 * 8 + 8;
      v9 = v19 + v11 + 9;
      if v9 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18 - v11,v9,8);
      }
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v4);
    if v2 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2 as i64 * 0xf0,8);
    }
  }
  else {
    v4 = &mut v6;
    v6 = 0;
    v21 = 1;
    v22 = 0;
    v17 = 0x60000020;
    v16 = 0x1098754d8;
    v8 = __RNvXs1q_CshTRkAf01xzq_14agent_profilesNtB6_20ProfileSettingsErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v5,&mut v4);
    v11 = v22;
    v9 = v21;
    if v8 != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508);
    }
    v13 = v6;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&mut v5);
    if v13 != -1 {
      *a0 = v13;
      a0[1] = v9;
      a0[2] = v11;
      return;
    }
  }
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v14 = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v12 = v10 & 0xdc302396a8f106eb;
    v15 = *((v11 + v12) as *mut u64);
    v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
// label_104a5e6cc:
    if v1 != 0 {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v13 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
        v2 = *((v13 + -0x10) as *mut *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v2);
        if v16 != -0x23cfdc69570ef915 || v4 != 0xf31ebd8273f576b as *mut i64 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508);
        }
        v9 = *v2;
        if v9 != -1 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v2);
          return;
        }
        /* kuna: unstructured goto to label_104a5e738 */ panic!("kuna: unstructured goto to label_104a5e738");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5e6cc */ panic!("kuna: unstructured goto to label_104a5e6cc");
    }
    if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v15 = *((v11 + v12) as *mut u64);
      v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5e6cc */ panic!("kuna: unstructured goto to label_104a5e6cc");
    }
  }
  v9 = -1;
// label_104a5e738:
  *a0 = v9;
  return;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508);
}
