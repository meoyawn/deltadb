// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::recorded_agent_profile
// Address: 0x104a5df94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profile(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64, mut a3: *mut ()) // return-dupe x2
{
  let mut v1: u64; // x12
  let mut v2: u32; // stack - 0x170 | w28
  let mut v3: u8; // stack - 0x16c | w27
  let mut v4: u8; // stack - 0x16b | w20
  let mut v5: u64; // tmp
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x108 | stack - 0x110 | stack - 0x238 | stack - 0x240 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x280 | x9
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x98
  let mut v9: [u8; 6]; // tmp
  let mut v10: *mut u64; // stack - 0x160 | stack - 0x2c0 | x8
  let mut v11: [u8; 16]; // q1 | stack - 0x290 | w8 | x8 | x9
  let mut v12: *mut u64; // d1 | q0 | stack - 0x160 | stack - 0x1d8 | x25 | x8
  let mut v13: *mut i64; // stack - 0x2a0 | x8
  let mut v14: i64; // d0 | stack - 0x110 | stack - 0x240 | x8
  let mut v15: u64; // d0 | q1 | stack - 0x228 | stack - 0xf8
  let mut v16: *mut *const (); // d0 | d1 | q1 | stack - 0x158 | stack - 0x1d0 | x9
  let mut v17: u8; // stack - 0x288 | stack - 0x88 | w8
  let mut v18: u64; // d0 | stack - 0x1e0 | stack - 0xb8 | x26
  let mut v19: u64; // q0 | stack - 0x198
  let mut v20: u64; // stack - 0x2b0 | x0
  let mut v21: i64; // tmp_ldxn | x0 | x1 | x21 | x8
  let mut v22: u64; // x9
  let mut v23: i64; // tmp_ldxn | x10 | x8
  let mut v24: u64; // x11
  let mut v25: i64; // x13
  let mut v26: *mut i64; // d0 | stack - 0x180 | x22
  let mut v27: *mut u64; // d1 | stack - 0x160 | stack - 0x1b0 | x25
  let mut v28: u64; // stack - 0xb8 | x26
  let mut v29: u64; // d2 | q0 | stack - 0x178 | stack - 0x2b8 | x0 | x20 | x8
  let mut v30: *mut u64; // q0 | stack - 0x160 | stack - 0x1f8 | stack - 0x2c8 | x8
  let mut v31: *mut u64; // d1 | stack - 0x160 | stack - 0x210 | stack - 0x2c0 | x10 | x8
  let mut v32: u64; // stack - 0x2a8 | x1
  let mut v33: u64; // stack - 0x288 | stack - 0x298 | x9
  let mut v34: i64; // d0 | stack - 0x140 | stack - 0x270 | x9
  let mut v35: i64; // d0 | stack - 0x110 | stack - 0x240 | x8
  let mut v36: *mut u64; // d1 | stack - 0x160 | stack - 0x210 | stack - 0x2c0 | x10 | x8
  let mut v37: u64; // d1 | q1 | stack - 0x208 | stack - 0xe0
  let mut v38: u64; // d0 | q1 | stack - 0x200 | stack - 0xd8
  let mut v39: *mut u64; // q0 | stack - 0x160 | stack - 0x1f8 | stack - 0x2c8 | x8
  let mut v40: u64; // d0 | d1 | stack - 0x1f0 | stack - 0xd0
  let mut v41: u64; // q0 | q1 | stack - 0x1e8 | stack - 0xc8
  let mut v42: u64; // d0 | stack - 0x1e0 | stack - 0xb8 | x26
  let mut v43: *mut u64; // d1 | q0 | stack - 0x160 | stack - 0x1d8 | x8
  let mut v44: *mut *const (); // d1 | q1 | stack - 0x158 | stack - 0x1d0
  let mut v45: u64; // d0 | q0 | q1 | stack - 0x148 | stack - 0x1c0
  let mut v46: i64; // q0 | stack - 0x140 | stack - 0x1b8 | stack - 0x78 | x8
  let mut v47: *mut u64; // d1 | stack - 0x160 | stack - 0x1b0 | x25
  let mut v48: u64; // d1 | stack - 0x190
  let mut v49: u64; // q1 | stack - 0x188
  let mut v50: *mut i64; // d0 | stack - 0x180 | x22
  let mut v51: u64; // q0 | stack - 0x178 | stack - 0x2b8 | x20 | x8
  let mut v52: u32; // stack - 0x170 | w28
  let mut v53: u8; // stack - 0x16c | w27
  let mut v54: u8; // stack - 0x16b | w20
  let mut v55: u16; // stack - 0x16a
  let mut v56: *mut u8; // d0 | d1 | q0 | q1 | stack - 0x150 | stack - 0x1c8 | x8
  let mut v57: *mut *const (); // d0 | q0 | q1 | stack - 0x148 | stack - 0x1c0
  let mut v58: i64; // d0 | q0 | stack - 0x140 | stack - 0x1b8 | stack - 0x270 | stack - 0x78 | x8
  let mut v59: u64; // q0 | stack - 0x108 | stack - 0x238
  let mut v60: u64; // d1 | stack - 0x100 | stack - 0x230 | x8
  let mut v61: u64; // d0 | q0 | stack - 0x220 | stack - 0xf0
  let mut v62: u64; // q0 | stack - 0x218 | stack - 0xe8 | x9
  let mut v63: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x200 | stack - 0x208 | stack - 0xe0
  let mut v64: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1e8 | stack - 0x1f0 | stack - 0xd0
  let mut v65: [u8; 16]; // q0 | stack - 0x160 | stack - 0xb0
  let mut v66: *mut *const (); // d0 | q1 | stack - 0x158 | stack - 0x1a8 | stack - 0xa0
  let mut v67: u64; // d0 | stack - 0x1a0 | stack - 0x98
  let mut v68: [u8; 7]; // stack - 0x87
  let mut v69: u64; // q1 | stack - 0x148 | stack - 0x80
  let mut v70: i64; // stack - 0x140 | stack - 0x78 | x8
  
  v20 = a1;
  v32 = a2;
  __RNvXs0_CshTRkAf01xzq_14agent_profilesNtB5_14AgentProfileIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v11);
  if v11._0_8_ as *mut i64 == core::ptr::null_mut__ {
    v17 = v11[8];
    v12 = &mut v20;
    v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
    v56 = &mut v17;
    v57 = __RNvXsm_CshTRkAf01xzq_14agent_profilesNtB5_16InvalidProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v29 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edcc4,&mut v12);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v29;
    return;
  }
  v13 = v11._0_8_ as *mut i64;
  v33 = v11._8_8_;
  if *((a3 as i64 + 0x408) as *mut i64) != 0 {
    v21 = 0;
    v22 = *((a3 as i64 + 0x3f8) as *mut u64);
    v23 = *((a3 as i64 + 0x3f0) as *mut i64);
    v6._0_16_ = ZEXT816(0x6363636363636363);
    v24 = v22 & 0xc71ac4e68ddd59f2;
    v29 = *((v23 + v24) as *mut u64);
    v1 = CONCAT17(-(((v29 as u64) >> 0x38) as u8 == SUB161(v6._0_16_,7)),CONCAT16(-(((v29 as u64) >> 0x30) as u8 == SUB161(v6._0_16_,6)),CONCAT15(-(((v29 as u64) >> 0x28) as u8 == SUB161(v6._0_16_,5)),CONCAT14(-(((v29 as u64) >> 0x20) as u8 == SUB161(v6._0_16_,4)),CONCAT13(-(((v29 as u64) >> 0x18) as u8 == SUB161(v6._0_16_,3)),CONCAT12(-(((v29 as u64) >> 0x10) as u8 == SUB161(v6._0_16_,2)),CONCAT11(-(((v29 as u64) >> 8) as u8 == SUB161(v6._0_16_,1)),-(v29 as u8 == SUB161(v6._0_16_,0))))))))) & 0x8080808080808080;
    loop {
      if v1 != 0 {
        v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
        v25 = v23 + (v24 + ((LZCOUNT(v5 >> 0x20 | v5 << 0x20) as u64) >> 3) & v22) * -0x20;
        if !(*((v25 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v25 + -0x20) as *mut i64) == -0x2d620ed814110a65) {
          v1 = v1 - 1 & v1;
          continue;
        }
        v21 = *((v25 + -0x10) as *mut i64);
        (**((*((v25 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v12,v21);
        if !(v16 != 0xc71ac4e68ddd59f2 as *mut *const () || v12 != 0xd29df127ebeef59b as *mut u64) {
          __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v12,v21 + 0x198);
          /* kuna: unstructured goto to label_104a5e194 */ panic!("kuna: unstructured goto to label_104a5e194");
        }
        /* kuna: unstructured goto to label_104a5e45c */ panic!("kuna: unstructured goto to label_104a5e45c");
      }
      if NEON_umaxv(CONCAT17(-(((v29 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v29 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v29 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v29 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v29 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v29 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v29 as u64) >> 8) as u8 == 0xff),-(v29 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v21 += 8;
      v24 = v24 + v21 & v22;
      v29 = *((v23 + v24) as *mut u64);
      v1 = CONCAT17(-(((v29 as u64) >> 0x38) as u8 == SUB161(v6._0_16_,7)),CONCAT16(-(((v29 as u64) >> 0x30) as u8 == SUB161(v6._0_16_,6)),CONCAT15(-(((v29 as u64) >> 0x28) as u8 == SUB161(v6._0_16_,5)),CONCAT14(-(((v29 as u64) >> 0x20) as u8 == SUB161(v6._0_16_,4)),CONCAT13(-(((v29 as u64) >> 0x18) as u8 == SUB161(v6._0_16_,3)),CONCAT12(-(((v29 as u64) >> 0x10) as u8 == SUB161(v6._0_16_,2)),CONCAT11(-(((v29 as u64) >> 8) as u8 == SUB161(v6._0_16_,1)),-(v29 as u8 == SUB161(v6._0_16_,0))))))))) & 0x8080808080808080;
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&mut v12);
// label_104a5e194:
  if v12 != 0xffffffffffffffff as *mut u64 { // branch-flip
    v11._8_8_ = v16 as u64;
    v11._0_8_ = v12 as u64;
    v7._8_8_ = v57 as u64;
    v7._0_8_ = v56 as u64;
    v34 = v58;
    v21 = __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet3get(v11,&mut v13);
    if v21 == 0 {
      /* kuna: unstructured goto to label_104a5e1bc */ panic!("kuna: unstructured goto to label_104a5e1bc");
    }
// label_104a5e0d0:
    v26 = *((v21 + 0xc0) as *mut *mut i64);
    v23 = *v26;
    *v26 = v23 + 1;
    if v23 < 0 {
      (*(SoftwareBreakpoint(1,0x104a5e46c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v29 = *((v21 + 200) as *mut u64);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,v21);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,v21 + 0x18);
    if *((v21 + 0x30) as *mut i64) != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(v21 + 0x30) as *mut i64);
      v31 = v12;
      v63._8_8_ = v56 as u64;
      v63._0_8_ = v16 as u64;
      v30 = *((v21 + 0x48) as *mut *mut u64);
      v10 = v31;
      if v30 != 0xffffffffffffffff as *mut u64 {
// label_104a5e13c:
        v31 = v10;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v21 + 0x48);
        v30 = v12;
        v64._8_8_ = v56 as u64;
        v64._0_8_ = v16 as u64;
      }
    }
    else {
      v30 = *((v21 + 0x48) as *mut *mut u64);
      v31 = 0xffffffffffffffff as *mut u64;
      v10 = 0xffffffffffffffff as *mut u64;
      if v30 != 0xffffffffffffffff as *mut u64 {
        /* kuna: unstructured goto to label_104a5e13c */ panic!("kuna: unstructured goto to label_104a5e13c");
      }
    }
    v3 = *((v21 + 0xd4) as *mut u8);
    v2 = *(((v21 + 0xd0) as *mut [u8; 6]) as *mut u32);
    v4 = *((v21 + 0xd5) as *mut u8);
    v9 = *((v21 + 0xd0) as *mut [u8; 6]);
    if *((v21 + 0x60) as *mut i64) != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,(v21 + 0x60) as *mut i64);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,v21 + 0x78);
      if *((v21 + 0x90) as *mut i64) != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(v21 + 0x90) as *mut i64);
        v66 = v16;
        v67 = v56 as u64;
        v27 = v12;
      }
      else {
        v27 = 0xffffffffffffffff as *mut u64;
      }
      v56 = CONCAT71(v68,v17) as u64;
      v57 = v69 as *mut *const ();
      v16 = SUB168(v65._0_16_,8);
      v12 = SUB168(v65._0_16_,0);
      v58 = v70;
      v28 = v18;
      if *((v21 + 0xb8) as *mut i64) == 0 {
        /* kuna: unstructured goto to label_104a5e27c */ panic!("kuna: unstructured goto to label_104a5e27c");
      }
// label_104a5e2ac:
      if *((v21 + 0xa8) as *mut i64) == 0 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109876158);
// label_104a5e45c:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
        (*(SoftwareBreakpoint(1,0x104a5e46c) as *mut *const ()))();
        return;
      }
      __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceNtNtBe_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v19,*((v21 + 0xa8) as *mut i64),*((v21 + 0xb0) as *mut u64));
      v18 = v28;
    }
    else {
      v18 = 0xffffffffffffffff;
      v28 = v18;
      if *((v21 + 0xb8) as *mut i64) != 0 {
        /* kuna: unstructured goto to label_104a5e2ac */ panic!("kuna: unstructured goto to label_104a5e2ac");
      }
// label_104a5e27c:
      v19 = 0;
      v49 = 0;
    }
    v35 = v14;
    v37 = v63._0_8_;
    v38 = v63._8_8_;
    v40 = v64._0_8_;
    v41 = v64._8_8_;
    v43 = v12;
    v44 = v16;
    v45 = v57;
    v39 = v30;
    v36 = v31;
    v46 = v58;
    v8._8_8_ = v67;
    v8._0_8_ = v66 as u64;
    v42 = v18;
    v47 = v27;
    v50 = v26;
    v51 = v29;
    v52 = v2;
    v53 = v3;
    v54 = v4;
    if v14 != -1 {
      *(a0[10] as *mut u64) = v67;
      *(&mut a0[10][8] as *mut u64) = v19;
      *(a0[0xb] as *mut u64) = v48;
      *(&mut a0[0xb][8] as *mut u64) = v49;
      *(a0[0xc] as *mut *mut i64) = v26;
      *(&mut a0[0xc][8] as *mut u64) = v29;
      *(a0[0xd] as *mut u64) = CONCAT26(v55,v9);
      *(a0[6] as *mut u64) = v18;
      *(&mut a0[6][8] as *mut *mut u64) = v12;
      *(a0[7] as *mut *mut *const ()) = v16;
      *(&mut a0[7][8] as *mut *mut u8) = v56;
      *(a0[8] as *mut *mut *const ()) = v57;
      *(&mut a0[8][8] as *mut i64) = v58;
      *(a0[9] as *mut *mut u64) = v27;
      *(&mut a0[9][8] as *mut *mut *const ()) = v66;
      *(a0[2] as *mut u64) = v61;
      *(&mut a0[2][8] as *mut u64) = v62;
      *(a0[3] as *mut *mut u64) = v31;
      *(&mut a0[3][8] as *mut u64) = v63._0_8_;
      *(a0[4] as *mut u64) = v63._8_8_;
      *(&mut a0[4][8] as *mut *mut u64) = v30;
      *(a0[5] as *mut u64) = v64._0_8_;
      *(&mut a0[5][8] as *mut u64) = v64._8_8_;
      v6._8_8_ = v59;
      v6._0_8_ = v14;
      *a0 = v6._0_16_;
      *(a0[1] as *mut u64) = v60;
      *(&mut a0[1][8] as *mut u64) = v15;
      /* kuna: unstructured goto to label_104a5e37c */ panic!("kuna: unstructured goto to label_104a5e37c");
    }
  }
  else {
    __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(v11);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&mut v16);
    v21 = __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet3get(v11,&mut v13);
    if v21 != 0 {
      /* kuna: unstructured goto to label_104a5e0d0 */ panic!("kuna: unstructured goto to label_104a5e0d0");
    }
// label_104a5e1bc:
    v35 = -1;
  }
  __RNCNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profiles_0B3_(&mut v17,a3,&mut v13);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v12);
  v29 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECse8sEpx4w0MC_14delta_settings(&mut v17,&mut v12);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut u64) = v29;
// label_104a5e37c:
  if v34 != 0 {
    v23 = v34 * 8 + 8;
    v21 = v34 + v23 + 9;
    if v21 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_ - v23,v21,8);
    }
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v11);
  if v11._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_ * 0xf0,8);
  }
  v21 = *v13;
  *v13 = v21 + -1;
  LORelease();
  if v21 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v13);
    return;
  }
  return;
}
