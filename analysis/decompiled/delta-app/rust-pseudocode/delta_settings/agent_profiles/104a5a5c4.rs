// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::agent_profiles
// Address: 0x104a5a5c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings14agent_profiles(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // d1 | stack - 0x80 | x8
  let mut v4: i64; // q1 | stack - 0x78 | x9
  let mut v5: i64; // x20 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: [u8; 16]; // q0
  let mut v11: u64; // d2
  let mut v12: i64; // d0 | stack - 0x70
  let mut v13: i64; // q0 | stack - 0x68
  let mut v14: i64; // d0 | stack - 0x60
  let mut v15: i64; // q0 | stack - 0x58
  let mut v16: i64; // d1 | stack - 0x50
  let mut v17: i64; // q1 | stack - 0x48
  let mut v18: i64; // stack - 0x40 | x8
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v5 = 0;
    v6 = *((a1 as i64 + 0x3f8) as *mut u64);
    v7 = *((a1 as i64 + 0x3f0) as *mut i64);
    v10 = ZEXT816(0x6363636363636363);
    v8 = v6 & 0xc71ac4e68ddd59f2;
    v11 = *((v7 + v8) as *mut u64);
    v1 = CONCAT17(-(((v11 as u64) >> 0x38) as u8 == SUB161(v10,7)),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == SUB161(v10,6)),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == SUB161(v10,5)),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == SUB161(v10,4)),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == SUB161(v10,3)),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == SUB161(v10,2)),CONCAT11(-(((v11 as u64) >> 8) as u8 == SUB161(v10,1)),-(v11 as u8 == SUB161(v10,0))))))))) & 0x8080808080808080;
// label_104a5a62c:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
      if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v5 = *((v9 + -0x10) as *mut i64);
        (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
        if v4 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v3,v5 + 0x198);
        /* kuna: unstructured goto to label_104a5a6a4 */ panic!("kuna: unstructured goto to label_104a5a6a4");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5a62c */ panic!("kuna: unstructured goto to label_104a5a62c");
    }
    if NEON_umaxv(CONCAT17(-(((v11 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v11 as u64) >> 8) as u8 == 0xff),-(v11 as u8 == 0xff)))))))),1) & 1 == 0 {
      v5 += 8;
      v8 = v8 + v5 & v6;
      v11 = *((v7 + v8) as *mut u64);
      v1 = CONCAT17(-(((v11 as u64) >> 0x38) as u8 == SUB161(v10,7)),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == SUB161(v10,6)),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == SUB161(v10,5)),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == SUB161(v10,4)),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == SUB161(v10,3)),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == SUB161(v10,2)),CONCAT11(-(((v11 as u64) >> 8) as u8 == SUB161(v10,1)),-(v11 as u8 == SUB161(v10,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5a62c */ panic!("kuna: unstructured goto to label_104a5a62c");
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&mut v3);
// label_104a5a6a4:
  if v3 != -1 {
    a0[4] = v14;
    a0[5] = v15;
    a0[6] = v16;
    a0[7] = v17;
    a0[8] = v18;
    *a0 = v3;
    a0[1] = v4;
    a0[2] = v12;
    a0[3] = v13;
    return;
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(a0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&mut v4);
  return;
}
