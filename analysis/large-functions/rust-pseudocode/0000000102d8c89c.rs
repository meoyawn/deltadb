// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102d8c89c
// Symbol: __RNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery12parse_models
// Demangled: delta_model_providers::custom::discovery::parse_models

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery12parse_models(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u8, mut a3: u32) // return-dupe x3
{
  let mut v1: u32; // w8
  let mut v2: *mut u8; // stack - 0x1f8 | stack - 0x200 | x1 | x10 | x9
  let mut v3: *mut [u8; 16]; // stack - 0x1f0 | x21 | x26
  let mut v4: u16; // w9
  let mut v5: u32; // w8 | w9
  let mut v6: [u8; 16]; // d0 | q0 | ram 0x106fed4e0 | stack - 0x168 | stack - 0x1e0 | stack - 0x1e8 | stack - 0x220 | x1:x0 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x170 | stack - 0x188 | stack - 0x1a0 | x8
  let mut v8: *mut [u8; 16]; // stack - 0x238 | stack - 0x258 | x0 | x24 | x9
  let mut v9: *mut [u8; 16]; // stack - 0x238 | stack - 0x258 | x0 | x24 | x9
  let mut v10: [u8; 16]; // q1 | ram 0x10966f3f0 | stack - 0x1d0 | x10 | x8
  let mut v11: u64; // stack - 0x188 | x8
  let mut v12: u64; // stack - 0x188 | stack - 0x1a0 | x8
  let mut v13: u64; // d0 | stack - 0x170 | stack - 0x188 | stack - 0x1a0 | x21 | x8
  let mut v14: i64; // d0 | stack - 0x1e8 | x8
  let mut v15: u32; // w0 | w8 | w9
  let mut v16: *mut i64; // stack - 0x298 | x0 | x22 | x24 | x8
  let mut v17: *mut i64; // x0 | x19 | x24 | x25 | x27
  let mut v18: *mut u8; // x0 | x1 | x10 | x11 | x12 | x8 | x9
  let mut v19: u64; // x0 | x1
  let mut v20: *mut (); // x0 | x26 | x28
  let mut v21: *mut (); // stack - 0x290 | x0 | x24 | x25
  let mut v22: *mut u8; // x1
  let mut v23: i64; // x1 | x8
  let mut v24: i64; // x14 | x8
  let mut v25: i64; // stack - 0x1d8 | x19 | x22 | x26 | x8 | x9
  let mut v26: i64; // x11 | x14 | x24 | x8 | x9
  let mut v27: u64; // q0 | stack - 0x178 | stack - 0x190 | stack - 0x278 | x0 | x10 | x11 | x12 | x28 | x8 | x9
  let mut v28: *mut u64; // stack - 0x180 | x21 | x8 | x9
  let mut v29: u8; // b0 | d0 | h0 | s0 | w12 | w9
  let mut v30: i32; // w8 | w9
  let mut v31: *mut u8; // x9
  let mut v32: *mut u8; // stack - 0x1f8 | x10 | x9
  let mut v33: u64; // stack - 0x250 | x10 | x13 | x8 | x9
  let mut v34: *mut u8; // x9
  let mut v35: *mut u8; // x9
  let mut v36: *mut u8; // x9
  let mut v37: *mut u64; // stack - 0x180 | stack - 0x288 | x10 | x19 | x21 | x24 | x8 | x9
  let mut v38: u64; // stack - 0x170 | stack - 0x178 | stack - 0x188 | stack - 0x1a0 | stack - 0x278 | x0 | x10 | x11 | x12 | x13 | x14 | x21 | x28 | x8 | x9
  let mut v39: *mut u8; // x11
  let mut v40: *mut u8; // stack - 0x248 | x10 | x11 | x9
  let mut v41: *mut u8; // x11
  let mut v42: *mut u8; // x11
  let mut v43: *mut u8; // x11
  let mut v44: *mut u8; // x11
  let mut v45: *mut i64; // x11 | x12 | x14 | x25 | x27
  let mut v46: i64; // x14
  let mut v47: *mut u64; // stack - 0x180 | stack - 0x198 | stack - 0x288 | x19 | x21 | x8 | x9
  let mut v48: *mut u8; // x19
  let mut v49: u32; // w21
  let mut v50: *mut u8; // stack - 0x228 | stack - 0x248 | x1 | x10 | x11 | x21 | x9
  let mut v51: u64; // stack - 0x178 | stack - 0x278 | x12 | x22
  let mut v52: *mut i64; // x25 | x27
  let mut v53: *mut [u8; 16]; // stack - 0x280 | x26 | x28 | x8
  let mut v54: *mut i64; // x25 | x27
  let mut v55: *mut (); // x0 | x11 | x26 | x28
  let mut v56: [u8; 16]; // d1 | q1 | x1:x0
  let mut v57: [u8; 16]; // d1 | q1
  let mut v58: [u8; 16]; // d1 | q1
  let mut v59: [u8; 16]; // d1 | q1
  let mut v60: [u8; 16]; // d1 | q1
  let mut v61: [u8; 16]; // d1 | q1
  let mut v62: *mut (); // stack - 0x298 | x0 | x24
  let mut v63: *mut i64; // stack - 0x270 | x11
  let mut v64: *mut i64; // stack - 0x268 | x0 | x9
  let mut v65: *mut (); // stack - 0x260 | x0 | x11 | x28
  let mut v66: *mut [u8; 16]; // stack - 0x238 | stack - 0x258 | x0 | x24 | x9
  let mut v67: *mut [u8; 16]; // stack - 0x1f0 | stack - 0x238 | stack - 0x258 | stack - 0x280 | x0 | x21 | x24 | x26 | x28 | x8 | x9
  let mut v68: *mut (); // stack - 0x230 | x2 | x8 | x9
  let mut v69: *mut u8; // stack - 0x228 | stack - 0x248 | x10 | x11 | x21 | x9
  let mut v70: *mut u8; // stack - 0x1f8 | stack - 0x200 | x1 | x10 | x9
  let mut v71: i64; // q0 | stack - 0x1e0 | x8
  let mut v72: i64; // stack - 0x1d8 | x19 | x8 | x9
  let mut v73: u64; // d0 | ram 0x10966f400 | stack - 0x1c0
  let mut v74: u64; // q0 | ram 0x10966f408 | stack - 0x1b8
  let mut v75: i64; // stack - 0x1b0 | x0 | x8
  let mut v76: i64; // stack - 0x1a8 | x1
  let mut v77: *mut u64; // stack - 0x180 | stack - 0x198 | x21 | x8
  let mut v78: u64; // stack - 0x178 | stack - 0x190 | stack - 0x278 | x12 | x28 | x8 | x9
  let mut v79: *mut u64; // stack - 0x180 | x21 | x8
  let mut v80: u64; // stack - 0x178 | stack - 0x278 | x12 | x28 | x8 | x9
  let mut v81: *mut u64; // q0 | stack - 0x168 | stack - 0x180 | stack - 0x198 | x21 | x8
  let mut v82: u64; // stack - 0x160 | stack - 0x178 | stack - 0x190 | stack - 0x278 | x10 | x12 | x28 | x8 | x9
  let mut v83: *mut u8; // stack - 0x158
  let mut v84: u64; // stack - 0x150
  let mut v85: *mut u8; // stack - 0x148
  let mut v86: u64; // stack - 0x140
  let mut v87: *mut u8; // stack - 0x138
  let mut v88: u64; // stack - 0x130
  let mut v89: *mut u8; // stack - 0x128
  let mut v90: u64; // stack - 0x120
  let mut v91: *mut u8; // stack - 0x118
  let mut v92: u64; // stack - 0x110
  
  v50 = (a2 as u64) as *mut u8;
  v19 = 6;
  if a3 == 0 {
    v19 = 4;
  }
  v18 = _modelsmodel_discovery_response_did_not_contain_a_model_listcontext_windowmax_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_;
  if a3 == 0 {
    v18 = _data_;
  }
  v16 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(v18,v19,a1) as *mut i64;
  if (v16 == core::ptr::null_mut__ || (v55 = 0x8000000000000004 as *mut (), *v16 != -0x7ffffffffffffffc)) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v13);
    v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECshdRJxU4jLHg_21delta_model_providers(_model_discovery_response_did_not_contain_a_model_listcontext_windowmax_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0x35,&mut v13);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v19;
    return;
  }
  v14 = 0;
  v71 = 8;
  v72 = 0;
  v17 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v17[2] as *mut u8) != 0x1 {
    /* kuna: unstructured goto to label_102d8e210 */ panic!("kuna: unstructured goto to label_102d8e210");
  }
  v75 = *v17;
  v76 = v17[1];
  v53 = a0;
  loop {
    v6._0_16_ = dat_106fed4e0;
    *v17 = v75 + 1;
    v10._0_16_ = dat_10966f3f0;
    v73 = dat_10966f400;
    v74 = dat_10966f408;
    v23 = v16[3];
    if v23 == 0 {
      *(*v53 as *mut i64) = v14;
      *(&mut (*v53)[8] as *mut i64) = v71;
      *(v53[1] as *mut i64) = v72;
      return;
    }
    v52 = v16[2] as *mut i64;
    v49 = v50 as u32;
    v17 = v52;
    v45 = v52;
// label_102d8c9ac:
    v16 = 0x8000000000000003 as *mut i64;
    v54 = &mut v45[9];
    if 0 > *v45 {
      /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
    }
    if a3 & 1 != 0 {
      v50 = v17[2] as *mut u8;
      if v50 != core::ptr::null_mut__ {
        if v50 != 0x1 as *mut u8 {
          v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_slug_,4);
          v25 = 0;
          v24 = v17[1];
          v26 = v17[3];
          v38 = v17[4];
          v29 = (v27 >> 0x39) as u8;
          v27 &= v38;
          v56._0_8_ = *((v26 + v27) as *mut u64);
          v56._8_8_ = 0;
          v33 = CONCAT17(-((v56._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v56._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v56._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v56._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v56._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v56._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v56._0_8_ >> 8) as u8 == v29),-(v56._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
// label_102d8cb94:
          if v33 == 0 {
            if NEON_umaxv(CONCAT17(-(SUB161(v56._0_16_,7) == 0xff),CONCAT16(-(SUB161(v56._0_16_,6) == 0xff),CONCAT15(-(SUB161(v56._0_16_,5) == 0xff),CONCAT14(-(SUB161(v56._0_16_,4) == 0xff),CONCAT13(-(SUB161(v56._0_16_,3) == 0xff),CONCAT12(-(SUB161(v56._0_16_,2) == 0xff),CONCAT11(-(SUB161(v56._0_16_,1) == 0xff),-(SUB161(v56._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
              /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
            }
            v25 += 8;
            v27 = v27 + v25 & v38;
            v56._0_8_ = *((v26 + v27) as *mut u64);
            v56._8_8_ = 0;
            v33 = CONCAT17(-((v56._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v56._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v56._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v56._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v56._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v56._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v56._0_8_ >> 8) as u8 == v29),-(v56._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_102d8cb94 */ panic!("kuna: unstructured goto to label_102d8cb94");
          }
          v51 = (v33 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v33 >> 7 & 0xff00ff00ff00ff) << 8;
          v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
          v18 = *((v26 + (v27 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v38) * -8 + -8) as *mut *mut u8);
          if v50 <= v18 {
            /* kuna: unstructured goto to label_102d8e230 */ panic!("kuna: unstructured goto to label_102d8e230");
          }
          v46 = v24 + v18 as i64 * 0x68;
          if (*((v46 + 0x10) as *mut i64) != 4 || (**((v46 + 8) as *mut *mut i32) != 0x67756c73)) {
            v33 = v33 - 1 & v33;
            /* kuna: unstructured goto to label_102d8cb94 */ panic!("kuna: unstructured goto to label_102d8cb94");
          }
          /* kuna: unstructured goto to label_102d8ca3c */ panic!("kuna: unstructured goto to label_102d8ca3c");
        }
        v24 = v17[1];
        if *((v24 + 0x10) as *mut i64) == 4 {
          v15 = (**((v24 + 8) as *mut *mut u32) & 0xff00ff00) >> 8 | (**((v24 + 8) as *mut *mut u32) & 0xff00ff) << 8;
          v5 = v15 >> 0x10 | v15 << 0x10;
          v15 = (v5 < 0x736c7567) as u32;
          if 0x736c7568 <= v5 {
            v15 = 0xffffffff;
          }
          if v15 == 0 {
            /* kuna: unstructured goto to label_102d8ca38 */ panic!("kuna: unstructured goto to label_102d8ca38");
          }
        }
      }
      /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
    }
    v50 = v17[2] as *mut u8;
    if v50 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
    }
    if v50 != 0x1 as *mut u8 { // branch-flip
      v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_idnamecontext_lengthsupported_parametersarchitecturetop_providerreasoning_,2);
      v25 = 0;
      v24 = v17[1];
      v26 = v17[3];
      v38 = v17[4];
      v29 = (v27 >> 0x39) as u8;
      v27 &= v38;
      v57._0_8_ = *((v26 + v27) as *mut u64);
      v57._8_8_ = 0;
      v33 = CONCAT17(-((v57._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v57._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v57._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v57._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v57._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v57._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v57._0_8_ >> 8) as u8 == v29),-(v57._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
// label_102d8cc0c:
      if v33 == 0 {
        if NEON_umaxv(CONCAT17(-(SUB161(v57._0_16_,7) == 0xff),CONCAT16(-(SUB161(v57._0_16_,6) == 0xff),CONCAT15(-(SUB161(v57._0_16_,5) == 0xff),CONCAT14(-(SUB161(v57._0_16_,4) == 0xff),CONCAT13(-(SUB161(v57._0_16_,3) == 0xff),CONCAT12(-(SUB161(v57._0_16_,2) == 0xff),CONCAT11(-(SUB161(v57._0_16_,1) == 0xff),-(SUB161(v57._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
          /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
        }
        v25 += 8;
        v27 = v27 + v25 & v38;
        v57._0_8_ = *((v26 + v27) as *mut u64);
        v57._8_8_ = 0;
        v33 = CONCAT17(-((v57._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v57._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v57._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v57._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v57._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v57._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v57._0_8_ >> 8) as u8 == v29),-(v57._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_102d8cc0c */ panic!("kuna: unstructured goto to label_102d8cc0c");
      }
      v51 = (v33 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v33 >> 7 & 0xff00ff00ff00ff) << 8;
      v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
      v18 = *((v26 + (v27 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v38) * -8 + -8) as *mut *mut u8);
      if v50 <= v18 {
        /* kuna: unstructured goto to label_102d8e230 */ panic!("kuna: unstructured goto to label_102d8e230");
      }
      v46 = v24 + v18 as i64 * 0x68;
      if (*((v46 + 0x10) as *mut i64) != 2 || (**((v46 + 8) as *mut *mut i16) != 0x6469)) {
        v33 = v33 - 1 & v33;
        /* kuna: unstructured goto to label_102d8cc0c */ panic!("kuna: unstructured goto to label_102d8cc0c");
      }
    }
    else {
      v24 = v17[1];
      if (*((v24 + 0x10) as *mut i64) != 2 || ((**((v24 + 8) as *mut *mut u16) >> 8 | **((v24 + 8) as *mut *mut u16) << 8) as u16 != 0x6964)) {
        /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
      }
// label_102d8ca38:
      v18 = core::ptr::null_mut__;
    }
// label_102d8ca3c:
    v24 += v18 as i64 * 0x68;
    if *((v24 + 0x18) as *mut i64) != -0x7ffffffffffffffd {
      /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
    }
    v21 = *((v24 + 0x28) as *mut *mut ());
    v3 = *((v24 + 0x30) as *mut *mut [u8; 16]);
    if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(v21,v3),8) == 0 || (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapReuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCshdRJxU4jLHg_21delta_model_providers(v10,v21,v3) & 1 != 0)) {
      /* kuna: unstructured goto to label_102d8c9a0 */ panic!("kuna: unstructured goto to label_102d8c9a0");
    }
    v50 = v17[2] as *mut u8;
    v32 = v31; // branch-flip
    v40 = v39;
    if v50 != core::ptr::null_mut__ {
      if v50 != 0x1 as *mut u8 {
        v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_context_windowmax_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0xe);
        v32 = core::ptr::null_mut__;
        v25 = v17[1];
        v40 = v17[3] as *mut u8;
        v38 = v17[4];
        v29 = (v27 >> 0x39) as u8;
        v27 &= v38;
        v58._0_8_ = *(&mut v40[v27] as *mut u64);
        v58._8_8_ = 0;
        v33 = CONCAT17(-((v58._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v58._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v58._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v58._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v58._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v58._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v58._0_8_ >> 8) as u8 == v29),-(v58._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
        loop {
          if v33 == 0 {
            if NEON_umaxv(CONCAT17(-(SUB161(v58._0_16_,7) == 0xff),CONCAT16(-(SUB161(v58._0_16_,6) == 0xff),CONCAT15(-(SUB161(v58._0_16_,5) == 0xff),CONCAT14(-(SUB161(v58._0_16_,4) == 0xff),CONCAT13(-(SUB161(v58._0_16_,3) == 0xff),CONCAT12(-(SUB161(v58._0_16_,2) == 0xff),CONCAT11(-(SUB161(v58._0_16_,1) == 0xff),-(SUB161(v58._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
              v32 = &mut v32[8];
              v27 = &mut v32[v27] as u64 & v38;
              v58._0_8_ = *(&mut v40[v27] as *mut u64);
              v58._8_8_ = 0;
              v33 = CONCAT17(-((v58._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v58._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v58._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v58._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v58._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v58._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v58._0_8_ >> 8) as u8 == v29),-(v58._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
              continue;
            }
            v40 = 0x636f6e746578745f as *mut u8;
            if v50 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d8d0a0 */ panic!("kuna: unstructured goto to label_102d8d0a0");
            }
            if v50 == 0x1 as *mut u8 {
              v32 = *((v25 + 0x10) as *mut *mut u8);
              /* kuna: unstructured goto to label_102d8ce90 */ panic!("kuna: unstructured goto to label_102d8ce90");
            }
            v56._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECshdRJxU4jLHg_21delta_model_providers(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_max_context_windowmax_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,0x12),_max_context_windowmax_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,0x12);
            v18 = SUB168(v56._0_16_,8);
            v40 = v41;
            if SUB168(v56._0_16_,0) & 1 == 0 {
              v50 = v17[2] as *mut u8;
              v40 = 0x636f6e746578745f as *mut u8;
              v32 = v34;
              if v50 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_102d8e154 */ panic!("kuna: unstructured goto to label_102d8e154");
              }
              if v50 == 0x1 as *mut u8 {
                v25 = v17[1];
                v32 = *((v25 + 0x10) as *mut *mut u8);
                /* kuna: unstructured goto to label_102d8cf80 */ panic!("kuna: unstructured goto to label_102d8cf80");
              }
              v56._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECshdRJxU4jLHg_21delta_model_providers(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],0x107e5b030,0x10),0x107e5b030,0x10);
              v18 = SUB168(v56._0_16_,8);
              v40 = v42;
              if SUB168(v56._0_16_,0) & 1 != 0 {
                /* kuna: unstructured goto to label_102d8cf0c */ panic!("kuna: unstructured goto to label_102d8cf0c");
              }
              v50 = v17[2] as *mut u8;
              v32 = v35;
              if v50 != core::ptr::null_mut__ {
                if v50 != 0x1 as *mut u8 {
                  v56._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECshdRJxU4jLHg_21delta_model_providers(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_context_lengthsupported_parametersarchitecturetop_providerreasoning_,0xe),_context_lengthsupported_parametersarchitecturetop_providerreasoning_,0xe);
                  v18 = SUB168(v56._0_16_,8);
                  v32 = v36;
                  v40 = v44;
                  if SUB168(v56._0_16_,0) & 1 != 0 {
                    /* kuna: unstructured goto to label_102d8cf0c */ panic!("kuna: unstructured goto to label_102d8cf0c");
                  }
                  /* kuna: unstructured goto to label_102d8e154 */ panic!("kuna: unstructured goto to label_102d8e154");
                }
                v25 = v17[1];
                v32 = *((v25 + 0x10) as *mut *mut u8);
                /* kuna: unstructured goto to label_102d8d028 */ panic!("kuna: unstructured goto to label_102d8d028");
              }
// label_102d8e154:
              v15 = 0;
              /* kuna: unstructured goto to label_102d8d0a4 */ panic!("kuna: unstructured goto to label_102d8d0a4");
            }
// label_102d8cf0c:
            if v50 > v18 {
              v25 = v17[1];
              /* kuna: unstructured goto to label_102d8d07c */ panic!("kuna: unstructured goto to label_102d8d07c");
            }
            /* kuna: unstructured goto to label_102d8e250 */ panic!("kuna: unstructured goto to label_102d8e250");
          }
          v51 = (v33 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v33 >> 7 & 0xff00ff00ff00ff) << 8;
          v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
          v18 = *(&mut v40[(v27 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v38) * -8 + -8] as *mut *mut u8);
          if v50 <= v18 {
            /* kuna: unstructured goto to label_102d8e230 */ panic!("kuna: unstructured goto to label_102d8e230");
          }
          v26 = v25 + v18 as i64 * 0x68;
          if (*((v26 + 0x10) as *mut i64) == 0xe && (v45 = *((v26 + 8) as *mut *mut i64), *v45 == 0x5f747865746e6f63 && *((v45 as i64 + 6) as *mut i64) == 0x776f646e69775f74)) {
            /* kuna: unstructured goto to label_102d8cec0 */ panic!("kuna: unstructured goto to label_102d8cec0");
          }
          v33 = v33 - 1 & v33;
        }
      }
      v25 = v17[1];
      v32 = *((v25 + 0x10) as *mut *mut u8);
      v40 = 0x636f6e746578745f as *mut u8;
      if v32 != 0xe as *mut u8 {
// label_102d8ce90:
        if v32 != 0x12 as *mut u8 {
// label_102d8cf80:
          if v32 == 0x10 as *mut u8 {
            v33 = **((v25 + 8) as *mut *mut u64);
            v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
            v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
            v33 = v33 >> 0x20 | v33 << 0x20;
            if v33 != 0x6d61785f696e7075 { // branch-flip
              v38 = 0x6d61785f696e7075;
            }
            else {
              v33 = (*((v25 + 8) as *mut *mut u64))[1];
              v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
              v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
              v33 = v33 >> 0x20 | v33 << 0x20;
              if v33 == 0x745f746f6b656e73 {
                /* kuna: unstructured goto to label_102d8d054 */ panic!("kuna: unstructured goto to label_102d8d054");
              }
              v38 = 0x745f746f6b656e73;
            }
            /* kuna: unstructured goto to label_102d8d068 */ panic!("kuna: unstructured goto to label_102d8d068");
          }
// label_102d8d028:
          v40 = 0x636f6e746578745f as *mut u8;
          if v32 != 0xe as *mut u8 {
            /* kuna: unstructured goto to label_102d8d0a0 */ panic!("kuna: unstructured goto to label_102d8d0a0");
          }
          /* kuna: unstructured goto to label_102d8d030 */ panic!("kuna: unstructured goto to label_102d8d030");
        }
        v38 = 0x6d61785f636f6e74;
        v37 = *((v25 + 8) as *mut *mut u64);
        v33 = (*v37 & 0xff00ff00ff00ff00) >> 8 | (*v37 & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v33 = v33 >> 0x20 | v33 << 0x20;
        if v33 != 0x6d61785f636f6e74 {
          /* kuna: unstructured goto to label_102d8d068 */ panic!("kuna: unstructured goto to label_102d8d068");
        }
        v33 = (v37[1] & 0xff00ff00ff00ff00) >> 8 | (v37[1] & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v33 = v33 >> 0x20 | v33 << 0x20;
        if v33 != 0x6578745f77696e64 {
          v38 = 0x6578745f77696e64;
          /* kuna: unstructured goto to label_102d8d068 */ panic!("kuna: unstructured goto to label_102d8d068");
        }
        v15 = (*(&mut v37[2] as *mut u16) >> 8) as u32 | (*(&mut v37[2] as *mut u16) & 0xff00ff) << 8;
        v33 = v15 as u64;
        if v15 != 0x6f77 {
          v38 = 0x6f77;
          /* kuna: unstructured goto to label_102d8d068 */ panic!("kuna: unstructured goto to label_102d8d068");
        }
// label_102d8d054:
        v32 = core::ptr::null_mut__;
// label_102d8d074:
        v40 = 0x636f6e746578745f as *mut u8;
        if v32 as i32 == 0 {
          v18 = core::ptr::null_mut__;
// label_102d8d07c:
          v25 += v18 as i64 * 0x68;
          v32 = *((v25 + 0x18) as *mut *mut u8);
          if v32 == (v55 as i64 + -2) as *mut u8 {
            /* kuna: unstructured goto to label_102d8d098 */ panic!("kuna: unstructured goto to label_102d8d098");
          }
        }
        /* kuna: unstructured goto to label_102d8d0a0 */ panic!("kuna: unstructured goto to label_102d8d0a0");
      }
      v33 = **((v25 + 8) as *mut *mut u64);
      v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
      v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
      v50 = (v33 >> 0x20 | v33 << 0x20) as *mut u8;
      if v50 != 0x636f6e746578745f as *mut u8 { // branch-flip
        v18 = v40;
// label_102d8ceac:
        v30 = 1;
        if v18 < v50 {
          v30 = -1;
        }
      }
      else {
        v33 = *((*((v25 + 8) as *mut *mut u64) as i64 + 6) as *mut u64);
        v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v50 = (v33 >> 0x20 | v33 << 0x20) as *mut u8;
        if v50 != 0x745f77696e646f77 as *mut u8 {
          v18 = 0x745f77696e646f77 as *mut u8;
          /* kuna: unstructured goto to label_102d8ceac */ panic!("kuna: unstructured goto to label_102d8ceac");
        }
        v30 = 0;
      }
      if v30 != 0 {
// label_102d8d030:
        v33 = **((v25 + 8) as *mut *mut u64);
        v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v33 = v33 >> 0x20 | v33 << 0x20;
        if v33 != 0x636f6e746578745f { // branch-flip
          v38 = 0x636f6e746578745f;
        }
        else {
          v33 = *((*((v25 + 8) as *mut *mut u64) as i64 + 6) as *mut u64);
          v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v33 = v33 >> 0x20 | v33 << 0x20;
          if v33 == 0x745f6c656e677468 {
            /* kuna: unstructured goto to label_102d8d054 */ panic!("kuna: unstructured goto to label_102d8d054");
          }
          v38 = 0x745f6c656e677468;
        }
// label_102d8d068:
        v15 = 1;
        if v38 < v33 {
          v15 = 0xffffffff;
        }
        v32 = (v15 as u64) as *mut u8;
        /* kuna: unstructured goto to label_102d8d074 */ panic!("kuna: unstructured goto to label_102d8d074");
      }
      v18 = core::ptr::null_mut__;
// label_102d8cec0:
      v25 += v18 as i64 * 0x68;
      v32 = *((v25 + 0x18) as *mut *mut u8);
      if v32 != (v55 as i64 + -2) as *mut u8 {
        /* kuna: unstructured goto to label_102d8d0a0 */ panic!("kuna: unstructured goto to label_102d8d0a0");
      }
// label_102d8d098:
      v32 = *((v25 + 0x20) as *mut *mut u8);
      if v32 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d8d0a0 */ panic!("kuna: unstructured goto to label_102d8d0a0");
      }
      v32 = *((v25 + 0x28) as *mut *mut u8);
      v15 = 1;
    }
    else {
// label_102d8d0a0:
      v15 = 0;
    }
// label_102d8d0a4:
    v5 = 0;
    if v32 != core::ptr::null_mut__ {
      v5 = v15;
    }
    v50 = v17[2] as *mut u8;
    if v50 != core::ptr::null_mut__ { // branch-flip
      if v50 != 0x1 as *mut u8 {
        v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_max_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0x11);
        v25 = 0;
        v26 = v17[1];
        v40 = v17[3] as *mut u8;
        v38 = v17[4];
        v29 = (v27 >> 0x39) as u8;
        v27 &= v38;
        v59._0_8_ = *(&mut v40[v27] as *mut u64);
        v59._8_8_ = 0;
        v33 = CONCAT17(-((v59._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v59._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v59._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v59._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v59._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v59._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v59._0_8_ >> 8) as u8 == v29),-(v59._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
        loop {
          if v33 == 0 {
            v16 = 0x8000000000000004 as *mut i64;
            if NEON_umaxv(CONCAT17(-(SUB161(v59._0_16_,7) == 0xff),CONCAT16(-(SUB161(v59._0_16_,6) == 0xff),CONCAT15(-(SUB161(v59._0_16_,5) == 0xff),CONCAT14(-(SUB161(v59._0_16_,4) == 0xff),CONCAT13(-(SUB161(v59._0_16_,3) == 0xff),CONCAT12(-(SUB161(v59._0_16_,2) == 0xff),CONCAT11(-(SUB161(v59._0_16_,1) == 0xff),-(SUB161(v59._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
              v25 += 8;
              v27 = v27 + v25 & v38;
              v59._0_8_ = *(&mut v40[v27] as *mut u64);
              v59._8_8_ = 0;
              v33 = CONCAT17(-((v59._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v59._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v59._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v59._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v59._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v59._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v59._0_8_ >> 8) as u8 == v29),-(v59._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
              continue;
            }
            if v50 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d8d12c */ panic!("kuna: unstructured goto to label_102d8d12c");
            }
            if v50 == 0x1 as *mut u8 {
              v25 = *((v26 + 0x10) as *mut i64);
              /* kuna: unstructured goto to label_102d8d26c */ panic!("kuna: unstructured goto to label_102d8d26c");
            }
            v56._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECshdRJxU4jLHg_21delta_model_providers(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_max_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,10),_max_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,10);
            v18 = SUB168(v56._0_16_,8);
            v40 = v43;
            if SUB168(v56._0_16_,0) & 1 == 0 {
              v15 = 0;
              /* kuna: unstructured goto to label_102d8d3cc */ panic!("kuna: unstructured goto to label_102d8d3cc");
            }
            if v50 > v18 {
              v26 = v17[1];
              /* kuna: unstructured goto to label_102d8d3a8 */ panic!("kuna: unstructured goto to label_102d8d3a8");
            }
            /* kuna: unstructured goto to label_102d8e250 */ panic!("kuna: unstructured goto to label_102d8e250");
          }
          v51 = (v33 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v33 >> 7 & 0xff00ff00ff00ff) << 8;
          v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
          v18 = *(&mut v40[(v27 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v38) * -8 + -8] as *mut *mut u8);
          if v50 <= v18 {
            /* kuna: unstructured goto to label_102d8e230 */ panic!("kuna: unstructured goto to label_102d8e230");
          }
          v16 = 0x8000000000000004 as *mut i64;
          v24 = v26 + v18 as i64 * 0x68;
          if (*((v24 + 0x10) as *mut i64) == 0x11 && (v45 = *((v24 + 8) as *mut *mut i64), (*v45 == 0x7074756f5f78616d && v45[1] == 0x6e656b6f745f7475) && *(&mut v45[2] as *mut u8) == b's')) {
            /* kuna: unstructured goto to label_102d8d310 */ panic!("kuna: unstructured goto to label_102d8d310");
          }
          v33 = v33 - 1 & v33;
        }
      }
      v26 = v17[1];
      v25 = *((v26 + 0x10) as *mut i64);
      v40 = 0x6d61785f6f757470 as *mut u8;
      if v25 != 0x11 { // branch-flip
// label_102d8d26c:
        v40 = 0x6d61785f746f6b65 as *mut u8;
        if v25 == 10 {
          v33 = **((v26 + 8) as *mut *mut u64);
          v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v50 = (v33 >> 0x20 | v33 << 0x20) as *mut u8;
          if v50 != 0x6d61785f746f6b65 as *mut u8 { // branch-flip
            v18 = v40;
// label_102d8d388:
            v30 = 1;
            if v18 < v50 {
              v30 = -1;
            }
          }
          else {
            v4 = *(&mut (*((v26 + 8) as *mut *mut u64))[1] as *mut u16);
            v15 = (v4 >> 8) as u32 | (v4 & 0xff00ff) << 8;
            v50 = (v15 as u64) as *mut u8;
            if v15 != 0x6e73 {
              v18 = 0x6e73 as *mut u8;
              /* kuna: unstructured goto to label_102d8d388 */ panic!("kuna: unstructured goto to label_102d8d388");
            }
            v30 = 0;
          }
          if v30 == 0 {
            v18 = core::ptr::null_mut__;
// label_102d8d3a8:
            v26 += v18 as i64 * 0x68;
            v25 = *((v26 + 0x18) as *mut i64);
            /* kuna: unstructured goto to label_102d8d328 */ panic!("kuna: unstructured goto to label_102d8d328");
          }
        }
      }
      else {
        v37 = *((v26 + 8) as *mut *mut u64);
        v33 = (*v37 & 0xff00ff00ff00ff00) >> 8 | (*v37 & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v50 = (v33 >> 0x20 | v33 << 0x20) as *mut u8;
        if v50 != 0x6d61785f6f757470 as *mut u8 { // branch-flip
          v18 = v40;
// label_102d8d2f0:
          v30 = 1;
          if v18 < v50 {
            v30 = -1;
          }
        }
        else {
          v33 = (v37[1] & 0xff00ff00ff00ff00) >> 8 | (v37[1] & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v50 = (v33 >> 0x20 | v33 << 0x20) as *mut u8;
          if v50 != 0x75745f746f6b656e as *mut u8 {
            v18 = 0x75745f746f6b656e as *mut u8;
            /* kuna: unstructured goto to label_102d8d2f0 */ panic!("kuna: unstructured goto to label_102d8d2f0");
          }
          v30 = 0x73 - *(&mut v37[2] as *mut u8) as u32;
        }
        if v30 == 0 {
          v18 = core::ptr::null_mut__;
// label_102d8d310:
          v26 += v18 as i64 * 0x68;
          v25 = *((v26 + 0x18) as *mut i64);
// label_102d8d328:
          if v25 == -0x7ffffffffffffffe {
            if *((v26 + 0x20) as *mut i64) == 0 {
              v40 = *((v26 + 0x28) as *mut *mut u8);
              v15 = 1;
              /* kuna: unstructured goto to label_102d8d3cc */ panic!("kuna: unstructured goto to label_102d8d3cc");
            }
          }
          v15 = 0;
          /* kuna: unstructured goto to label_102d8d3cc */ panic!("kuna: unstructured goto to label_102d8d3cc");
        }
      }
      v15 = 0;
    }
    else {
// label_102d8d12c:
      v15 = 0;
    }
// label_102d8d3cc:
    v16 = 0x8000000000000003 as *mut i64;
    v19 = 0;
    v1 = 0;
    if v40 != core::ptr::null_mut__ {
      v1 = v15;
    }
    v2 = v32;
    v50 = v40;
    if v1 & v5 == 0 {
      v2 = v70;
      v50 = v69;
    }
    v69 = v50;
    v33 = 0;
    if v69 <= v2 || v1 & v5 == 0 {
      v33 = v1 as u64;
    }
    v50 = v69;
    if (v3 as i64) < 0 {
// label_102d8e248:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v19,v67);
      v18 = v22;
// label_102d8e250:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v18,v50,0x10966f3c0);
// label_102d8e264:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v16);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v50); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    if v3 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
      v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v3,1) as *mut [u8; 16];
      v67 = v3;
      if v66 == core::ptr::null_mut__ {
// label_102d8e240:
        v19 = 1;
        /* kuna: unstructured goto to label_102d8e248 */ panic!("kuna: unstructured goto to label_102d8e248");
      }
      memcpy(v66,v21,v3 as u64);
      v67 = v66;
      v8 = v66;
      v9 = v67;
    }
    else {
      v66 = 0x1 as *mut [u8; 16];
      v67 = 0x1 as *mut [u8; 16];
      v8 = v66;
      v9 = v67;
    }
    v70 = v2;
    if a3 & 1 == 0 {
      v67 = v9;
      v66 = v8;
      if v49 & 0xff != 2 {
        v50 = v17[2] as *mut u8;
        if v50 != core::ptr::null_mut__ {
          if v50 != 0x1 as *mut u8 {
            v56._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECshdRJxU4jLHg_21delta_model_providers(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_effortJoinHandle_polled_after_completioninternal_error__entered_unreachable_code__unexpected_stagehttps___openrouter_ai_api_v1Authorizationhttp_refererhttps___delta_devx_openrouter_titleDeltax_openrouter_categoriesprogramming_app_cloud_agentdelta_openrouter_session_v1OpenRouter_request_did_not_serialize_to_an_objecthttps___api_anthropic_commax_context_windowmax_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,6),_effortJoinHandle_polled_after_completioninternal_error__entered_unreachable_code__unexpected_stagehttps___openrouter_ai_api_v1Authorizationhttp_refererhttps___delta_devx_openrouter_titleDeltax_openrouter_categoriesprogramming_app_cloud_agentdelta_openrouter_session_v1OpenRouter_request_did_not_serialize_to_an_objecthttps___api_anthropic_commax_context_windowmax_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,6);
            v18 = SUB168(v56._0_16_,8);
            if SUB168(v56._0_16_,0) & 1 != 0 { // branch-flip
              if v50 <= v18 {
                /* kuna: unstructured goto to label_102d8e250 */ panic!("kuna: unstructured goto to label_102d8e250");
              }
              v25 = v17[1];
// label_102d8d980:
              v25 += v18 as i64 * 0x68;
              v16 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107e5f4b0,0x10,v25 + 0x18) as *mut i64;
              if v16 != core::ptr::null_mut__ { // branch-flip
                v64 = &mut v16[1];
                if *v16 != -0x7ffffffffffffffc {
                  v64 = core::ptr::null_mut__;
                }
              }
              else {
                v64 = core::ptr::null_mut__;
              }
              v16 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_default_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0xd,v25 + 0x18) as *mut i64;
              if v16 == core::ptr::null_mut__ {
                v21 = core::ptr::null_mut__;
                /* kuna: unstructured goto to label_102d8d9fc */ panic!("kuna: unstructured goto to label_102d8d9fc");
              }
              if *v16 == -0x7ffffffffffffffd {
                v21 = v16[2] as *mut ();
                v68 = v16[3] as *mut ();
                /* kuna: unstructured goto to label_102d8d9fc */ panic!("kuna: unstructured goto to label_102d8d9fc");
              }
            }
            else {
              v64 = core::ptr::null_mut__;
            }
            v21 = core::ptr::null_mut__;
            /* kuna: unstructured goto to label_102d8d9fc */ panic!("kuna: unstructured goto to label_102d8d9fc");
          }
          v25 = v17[1];
          if *((v25 + 0x10) as *mut i64) == 6 {
            v38 = (**((v25 + 8) as *mut *mut [u8; 6]) as u64 & 0xff00ff00ff00ff00) >> 8 | (**((v25 + 8) as *mut *mut [u8; 6]) as u64 & 0xff00ff00ff00ff) << 8;
            v27 = v38 & 0xffff0000ffff;
            v38 = v27 >> 0x10 | ((v38 & 0xffff0000ffff0000) >> 0x10 | v27 << 0x10) << 0x20;
            v15 = (v38 < 0x6566666f72740000) as u32;
            if 0x6566666f72740001 <= v38 {
              v15 = 0xffffffff;
            }
            if v15 == 0 {
              v18 = core::ptr::null_mut__;
              /* kuna: unstructured goto to label_102d8d980 */ panic!("kuna: unstructured goto to label_102d8d980");
            }
          }
        }
        v64 = core::ptr::null_mut__;
        v21 = core::ptr::null_mut__;
// label_102d8d9fc:
        v51 = 0;
        v17 = core::ptr::null_mut__;
        v11 = 0;
        v79 = 0x8 as *mut u64;
        loop {
          v55 = (v51 * 0x18) as *mut ();
          v37 = &mut v79[2];
          v80 = v51;
// label_102d8da2c:
          loop {
            v28 = v79;
            v16 = v17; // branch-flip
            if v17 != core::ptr::null_mut__ {
              loop {
                if v16 == v63 {
                  /* kuna: unstructured goto to label_102d8da50 */ panic!("kuna: unstructured goto to label_102d8da50");
                }
                v17 = &mut v16[9];
                v25 = *v16;
                v16 = v17;
                if !(v25 != -0x7ffffffffffffffd) {
                  break;
                }
              }
            }
            else {
// label_102d8da50:
              if v64 == core::ptr::null_mut__ {
// label_102d8db84:
                v38 = v11;
                v47 = v79;
                v27 = v80;
                if v21 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_102d8e0ac */ panic!("kuna: unstructured goto to label_102d8e0ac");
                }
                v38 = v11;
                v47 = v79;
                v27 = v80;
                if v51 == 0 {
                  /* kuna: unstructured goto to label_102d8e0ac */ panic!("kuna: unstructured goto to label_102d8e0ac");
                }
                v51 = 0;
                v25 = 0;
                /* kuna: unstructured goto to label_102d8dbb8 */ panic!("kuna: unstructured goto to label_102d8dbb8");
              }
              v25 = v64[2] * 0x48;
              v63 = &mut (v64[1] as *mut i64)[v64[2] * 9];
              v16 = v64[1] as *mut i64;
              loop {
                if v25 == 0 {
                  /* kuna: unstructured goto to label_102d8db84 */ panic!("kuna: unstructured goto to label_102d8db84");
                }
                v17 = &mut v16[9];
                v26 = *v16;
                v25 -= 0x48;
                v16 = v17;
                if !(v26 != -0x7ffffffffffffffd) {
                  break;
                }
              }
              v64 = core::ptr::null_mut__;
            }
            v16 = v17[-7] as *mut i64;
            v50 = v17[-6] as *mut u8;
            v56._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(v16,v50);
            v38 = SUB168(v56._0_16_,0);
            if !(SUB168(v56._0_16_,8) == 0) {
              break;
            }
          }
          a0 = v53;
          if v51 != 0 {
            v47 = v37;
            v20 = v55;
            loop {
              if *v47 as *mut u8 == v50 {
                v15 = memcmp(v47[-1] as *mut (),v16,v50 as u64);
                v38 = v15 as u64;
                if v15 == 0 {
                  /* kuna: unstructured goto to label_102d8da2c */ panic!("kuna: unstructured goto to label_102d8da2c");
                }
              }
              v47 = &mut v47[3];
              v20 = (v20 as i64 + -0x18) as *mut ();
              a0 = core::ptr::null_mut__;
              if v20 == core::ptr::null_mut__ {
                break;
              }
            }
          }
          if (v50 as i64) < 0 {
            /* kuna: unstructured goto to label_102d8e204 */ panic!("kuna: unstructured goto to label_102d8e204");
          }
          if v50 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v38);
            v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v50,1) as *mut ();
            if v65 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v50);
            }
            memcpy(v65,v16,v50 as u64);
            v51 = v80;
            v55 = v65;
          }
          else {
            v55 = 0x1 as *mut ();
            v65 = 0x1 as *mut ();
          }
          if v51 == v11 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v11);
          }
          v37 = &mut v79[v51 * 3];
          *v37 = v50 as u64;
          v37[1] = v55 as u64;
          v37[2] = v50 as u64;
          v51 += 1;
        }
      }
      v50 = v17[2] as *mut u8;
      if v50 != core::ptr::null_mut__ { // branch-flip
        if v50 != 0x1 as *mut u8 { // branch-flip
          v56._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECshdRJxU4jLHg_21delta_model_providers(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_capabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0xc),_capabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0xc);
          v18 = SUB168(v56._0_16_,8);
          if SUB168(v56._0_16_,0) & 1 == 0 {
            /* kuna: unstructured goto to label_102d8dd50 */ panic!("kuna: unstructured goto to label_102d8dd50");
          }
          if v50 <= v18 {
            /* kuna: unstructured goto to label_102d8e250 */ panic!("kuna: unstructured goto to label_102d8e250");
          }
          v25 = v17[1];
        }
        else {
          v25 = v17[1];
          if *((v25 + 0x10) as *mut i64) != 0xc {
            /* kuna: unstructured goto to label_102d8dd50 */ panic!("kuna: unstructured goto to label_102d8dd50");
          }
          v38 = **((v25 + 8) as *mut *mut u64);
          v38 = (v38 & 0xff00ff00ff00ff00) >> 8 | (v38 & 0xff00ff00ff00ff) << 8;
          v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
          v38 = v38 >> 0x20 | v38 << 0x20;
          v27 = 0x6361706162696c69;
          if v38 != 0x6361706162696c69 { // branch-flip
// label_102d8dc2c:
            v30 = 1;
            if v27 < v38 {
              v30 = -1;
            }
          }
          else {
            v15 = *(&mut (*((v25 + 8) as *mut *mut u64))[1] as *mut u32);
            v15 = (v15 & 0xff00ff00) >> 8 | (v15 & 0xff00ff) << 8;
            v15 = v15 >> 0x10 | v15 << 0x10;
            v38 = v15 as u64;
            if v15 != 0x74696573 {
              v27 = 0x74696573;
              /* kuna: unstructured goto to label_102d8dc2c */ panic!("kuna: unstructured goto to label_102d8dc2c");
            }
            v30 = 0;
          }
          if v30 != 0 {
            /* kuna: unstructured goto to label_102d8dd50 */ panic!("kuna: unstructured goto to label_102d8dd50");
          }
          v18 = core::ptr::null_mut__;
        }
        v38 = v25 + v18 as i64 * 0x68 + 0x18;
        v16 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(v38,__thinking_supported_thinking_types_adaptive_supported_effort_supportedparametersstruct_OpenRouterCatalogModelstruct_OpenRouterTopProviderstruct_OpenRouterReasoningstruct_ModelsResponsestruct_OpenRouterResponsestruct_OpenRouterResponseChoicestruct_OpenRouterResponseMessagestruct_OpenRouterArchitecturea_Display_implementation_returned_an_error_unexpectedlyError_,0x13) as *mut i64;
        if (((((v16 == core::ptr::null_mut__ || (*v16 != -0x7fffffffffffffff)) || (*(&mut v16[1] as *mut u8) != 0x1)) || ((v16 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(v38,__thinking_types_adaptive_supported_effort_supportedparametersstruct_OpenRouterCatalogModelstruct_OpenRouterTopProviderstruct_OpenRouterReasoningstruct_ModelsResponsestruct_OpenRouterResponsestruct_OpenRouterResponseChoicestruct_OpenRouterResponseMessagestruct_OpenRouterArchitecturea_Display_implementation_returned_an_error_unexpectedlyError_,0x22) as *mut i64, v16 == core::ptr::null_mut__ || (*v16 != -0x7fffffffffffffff)))) || ((*(&mut v16[1] as *mut u8) != 0x1 || ((v16 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(v38,__effort_supportedparametersstruct_OpenRouterCatalogModelstruct_OpenRouterTopProviderstruct_OpenRouterReasoningstruct_ModelsResponsestruct_OpenRouterResponsestruct_OpenRouterResponseChoicestruct_OpenRouterResponseMessagestruct_OpenRouterArchitecturea_Display_implementation_returned_an_error_unexpectedlyError_,0x11) as *mut i64, v16 == core::ptr::null_mut__ || (*v16 != -0x7fffffffffffffff)))))) || (*(&mut v16[1] as *mut u8) != 0x1)) {
          /* kuna: unstructured goto to label_102d8dd50 */ panic!("kuna: unstructured goto to label_102d8dd50");
        }
        v82 = SUB168(v6._0_16_,8);
        v81 = SUB168(v6._0_16_,0);
        v83 = _highBackName_;
        v84 = 4;
        v85 = _lownone_;
        v86 = 3;
        v87 = _mediumopenai_gpt_6_1_sollownone_;
        v88 = 6;
        v89 = _xhighminimal_;
        v90 = 5;
        v91 = _maxxhighminimal_;
        v92 = 3;
        v13 = v38;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1W_6filter6FilterINtNtNtB20_5array4iter8IntoIterReKj5_ENCNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery27anthropic_reasoning_efforts0ENvYeNtNtB6_6borrow7ToOwned8to_ownedEE9from_iterB3M_(&mut v12,&mut v13);
        v38 = v12;
        v47 = v77;
        v27 = v78;
      }
      else {
// label_102d8dd50:
        v12 = 0;
        v77 = 0x8 as *mut u64;
        v78 = 0;
        v38 = v12;
        v47 = v77;
        v27 = v78;
      }
      /* kuna: unstructured goto to label_102d8e0ac */ panic!("kuna: unstructured goto to label_102d8e0ac");
    }
    v48 = _slug_;
    v50 = v17[2] as *mut u8;
    if v50 != core::ptr::null_mut__ { // branch-flip
      if v50 != 0x1 as *mut u8 {
        v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_supported_reasoning_levelsdefault_reasoning_level_thinking_default_,0x1a);
        v25 = 0;
        v16 = v17[1] as *mut i64;
        v26 = v17[3];
        v48 = v17[4] as *mut u8;
        v29 = (v27 >> 0x39) as u8;
        v27 &= v48 as u64;
        v60._0_8_ = *((v26 + v27) as *mut u64);
        v60._8_8_ = 0;
        v38 = CONCAT17(-((v60._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v60._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v60._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v60._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v60._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v60._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v60._0_8_ >> 8) as u8 == v29),-(v60._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
        loop {
          if v38 == 0 {
            if NEON_umaxv(CONCAT17(-(SUB161(v60._0_16_,7) == 0xff),CONCAT16(-(SUB161(v60._0_16_,6) == 0xff),CONCAT15(-(SUB161(v60._0_16_,5) == 0xff),CONCAT14(-(SUB161(v60._0_16_,4) == 0xff),CONCAT13(-(SUB161(v60._0_16_,3) == 0xff),CONCAT12(-(SUB161(v60._0_16_,2) == 0xff),CONCAT11(-(SUB161(v60._0_16_,1) == 0xff),-(SUB161(v60._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
              v25 += 8;
              v27 = v27 + v25 & v48 as u64;
              v60._0_8_ = *((v26 + v27) as *mut u64);
              v60._8_8_ = 0;
              v38 = CONCAT17(-((v60._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v60._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v60._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v60._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v60._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v60._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v60._0_8_ >> 8) as u8 == v29),-(v60._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
              continue;
            }
            v64 = core::ptr::null_mut__;
// label_102d8d7b8:
            v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECshdRJxU4jLHg_21delta_model_providers(&mut v17[7],_default_reasoning_level_thinking_default_,0x17);
            v25 = 0;
            v29 = (v27 >> 0x39) as u8;
            v27 &= v48 as u64;
            v61._0_8_ = *((v26 + v27) as *mut u64);
            v61._8_8_ = 0;
            v38 = CONCAT17(-((v61._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v61._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v61._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v61._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v61._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v61._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v61._0_8_ >> 8) as u8 == v29),-(v61._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
            loop {
              if v38 == 0 {
                if NEON_umaxv(CONCAT17(-(SUB161(v61._0_16_,7) == 0xff),CONCAT16(-(SUB161(v61._0_16_,6) == 0xff),CONCAT15(-(SUB161(v61._0_16_,5) == 0xff),CONCAT14(-(SUB161(v61._0_16_,4) == 0xff),CONCAT13(-(SUB161(v61._0_16_,3) == 0xff),CONCAT12(-(SUB161(v61._0_16_,2) == 0xff),CONCAT11(-(SUB161(v61._0_16_,1) == 0xff),-(SUB161(v61._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
                  v25 += 8;
                  v27 = v27 + v25 & v48 as u64;
                  v61._0_8_ = *((v26 + v27) as *mut u64);
                  v61._8_8_ = 0;
                  v38 = CONCAT17(-((v61._0_8_ >> 0x38) as u8 == v29),CONCAT16(-((v61._0_8_ >> 0x30) as u8 == v29),CONCAT15(-((v61._0_8_ >> 0x28) as u8 == v29),CONCAT14(-((v61._0_8_ >> 0x20) as u8 == v29),CONCAT13(-((v61._0_8_ >> 0x18) as u8 == v29),CONCAT12(-((v61._0_8_ >> 0x10) as u8 == v29),CONCAT11(-((v61._0_8_ >> 8) as u8 == v29),-(v61._0_8_ as u8 == v29)))))))) & 0x8080808080808080;
                  continue;
                }
                /* kuna: unstructured goto to label_102d8de08 */ panic!("kuna: unstructured goto to label_102d8de08");
              }
              v51 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
              v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
              v18 = *((v26 + (v27 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v48 as u64) * -8 + -8) as *mut *mut u8);
              if v50 <= v18 {
// label_102d8e230:
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v18,v50,0x1096736a8);
                v67 = v53;
                /* kuna: unstructured goto to label_102d8e240 */ panic!("kuna: unstructured goto to label_102d8e240");
              }
              if (v16[v18 as i64 * 0xd + 2] == 0x17 && (v45 = v16[v18 as i64 * 0xd + 1] as *mut i64, (*v45 == 0x5f746c7561666564 && v45[1] == 0x6e696e6f73616572) && *((v45 as i64 + 0xf) as *mut i64) == 0x6c6576656c5f676e)) {
                v16 = &mut v16[v18 as i64 * 0xd];
                v25 = v16[3];
                /* kuna: unstructured goto to label_102d8d8c8 */ panic!("kuna: unstructured goto to label_102d8d8c8");
              }
              v38 = v38 - 1 & v38;
            }
          }
          v51 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
          v18 = *((v26 + (v27 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v48 as u64) * -8 + -8) as *mut *mut u8);
          if v50 <= v18 {
            /* kuna: unstructured goto to label_102d8e230 */ panic!("kuna: unstructured goto to label_102d8e230");
          }
          if (v16[v18 as i64 * 0xd + 2] == 0x1a && (v45 = v16[v18 as i64 * 0xd + 1] as *mut i64, ((*v45 == 0x6574726f70707573 && v45[1] == 0x6e6f736165725f64) && v45[2] == 0x6576656c5f676e69) && *(&mut v45[3] as *mut i16) == 0x736c)) {
            v64 = &mut v16[v18 as i64 * 0xd + 4];
            if v16[v18 as i64 * 0xd + 3] != -0x7ffffffffffffffc {
              v64 = core::ptr::null_mut__;
            }
            /* kuna: unstructured goto to label_102d8d7b8 */ panic!("kuna: unstructured goto to label_102d8d7b8");
          }
          v38 = v38 - 1 & v38;
        }
      }
      v16 = v17[1] as *mut i64;
      if v16[2] == 0x17 {
        v37 = v16[1] as *mut u64;
        v38 = (*v37 & 0xff00ff00ff00ff00) >> 8 | (*v37 & 0xff00ff00ff00ff) << 8;
        v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
        v27 = v38 >> 0x20 | v38 << 0x20;
        v38 = 0x64656661756c745f;
        if v27 != 0x64656661756c745f { // branch-flip
// label_102d8ddc0:
          v30 = 1;
          if v38 < v27 {
            v30 = -1;
          }
        }
        else {
          v38 = (v37[1] & 0xff00ff00ff00ff00) >> 8 | (v37[1] & 0xff00ff00ff00ff) << 8;
          v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
          v27 = v38 >> 0x20 | v38 << 0x20;
          if v27 != 0x726561736f6e696e {
            v38 = 0x726561736f6e696e;
            /* kuna: unstructured goto to label_102d8ddc0 */ panic!("kuna: unstructured goto to label_102d8ddc0");
          }
          v38 = (*((v37 as i64 + 0xf) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v37 as i64 + 0xf) as *mut u64) & 0xff00ff00ff00ff) << 8;
          v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
          v27 = v38 >> 0x20 | v38 << 0x20;
          if v27 != 0x6e675f6c6576656c {
            v38 = 0x6e675f6c6576656c;
            /* kuna: unstructured goto to label_102d8ddc0 */ panic!("kuna: unstructured goto to label_102d8ddc0");
          }
          v30 = 0;
        }
        if v30 != 0 {
          /* kuna: unstructured goto to label_102d8de04 */ panic!("kuna: unstructured goto to label_102d8de04");
        }
        v64 = core::ptr::null_mut__;
        v25 = v16[3];
// label_102d8d8c8:
        if v25 == -0x7ffffffffffffffd {
          v68 = v16[5] as *mut ();
          v17 = v16[6] as *mut i64;
          /* kuna: unstructured goto to label_102d8de0c */ panic!("kuna: unstructured goto to label_102d8de0c");
        }
        /* kuna: unstructured goto to label_102d8de08 */ panic!("kuna: unstructured goto to label_102d8de08");
      }
      if v16[2] != 0x1a {
        /* kuna: unstructured goto to label_102d8de04 */ panic!("kuna: unstructured goto to label_102d8de04");
      }
      v37 = v16[1] as *mut u64;
      v38 = (*v37 & 0xff00ff00ff00ff00) >> 8 | (*v37 & 0xff00ff00ff00ff) << 8;
      v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
      v27 = v38 >> 0x20 | v38 << 0x20;
      v38 = 0x737570706f727465;
      if v27 != 0x737570706f727465 { // branch-flip
// label_102d8ddf4:
        v30 = 1;
        if v38 < v27 {
          v30 = -1;
        }
      }
      else {
        v38 = (v37[1] & 0xff00ff00ff00ff00) >> 8 | (v37[1] & 0xff00ff00ff00ff) << 8;
        v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
        v27 = v38 >> 0x20 | v38 << 0x20;
        if v27 != 0x645f726561736f6e {
          v38 = 0x645f726561736f6e;
          /* kuna: unstructured goto to label_102d8ddf4 */ panic!("kuna: unstructured goto to label_102d8ddf4");
        }
        v38 = (v37[2] & 0xff00ff00ff00ff00) >> 8 | (v37[2] & 0xff00ff00ff00ff) << 8;
        v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
        v27 = v38 >> 0x20 | v38 << 0x20;
        if v27 != 0x696e675f6c657665 {
          v38 = 0x696e675f6c657665;
          /* kuna: unstructured goto to label_102d8ddf4 */ panic!("kuna: unstructured goto to label_102d8ddf4");
        }
        v15 = (*(&mut v37[3] as *mut u16) >> 8) as u32 | (*(&mut v37[3] as *mut u16) & 0xff00ff) << 8;
        v27 = v15 as u64;
        if v15 != 0x6c73 {
          v38 = 0x6c73;
          /* kuna: unstructured goto to label_102d8ddf4 */ panic!("kuna: unstructured goto to label_102d8ddf4");
        }
        v30 = 0;
      }
      if v30 != 0 {
        /* kuna: unstructured goto to label_102d8de04 */ panic!("kuna: unstructured goto to label_102d8de04");
      }
      v68 = core::ptr::null_mut__;
      v64 = &mut v16[4];
      if v16[3] != -0x7ffffffffffffffc {
        v64 = core::ptr::null_mut__;
      }
    }
    else {
// label_102d8de04:
      v64 = core::ptr::null_mut__;
// label_102d8de08:
      v68 = core::ptr::null_mut__;
    }
// label_102d8de0c:
    v80 = 0;
    v50 = core::ptr::null_mut__;
    v11 = 0;
    v79 = 0x8 as *mut u64;
// label_102d8de20:
    loop {
      if v50 != core::ptr::null_mut__ {
        while v50 != v48 {
          v16 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_effortJoinHandle_polled_after_completioninternal_error__entered_unreachable_code__unexpected_stagehttps___openrouter_ai_api_v1Authorizationhttp_refererhttps___delta_devx_openrouter_titleDeltax_openrouter_categoriesprogramming_app_cloud_agentdelta_openrouter_session_v1OpenRouter_request_did_not_serialize_to_an_objecthttps___api_anthropic_commax_context_windowmax_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,6,v50) as *mut i64;
          if (v16 != core::ptr::null_mut__ && (*v16 == -0x7ffffffffffffffd)) {
            /* kuna: unstructured goto to label_102d8deb8 */ panic!("kuna: unstructured goto to label_102d8deb8");
          }
          v50 = &mut v50[0x48];
        }
      }
      if (v64 == core::ptr::null_mut__ || (v64[2] == 0)) {
        /* kuna: unstructured goto to label_102d8dfa4 */ panic!("kuna: unstructured goto to label_102d8dfa4");
      }
      v50 = v64[1] as *mut u8;
      v25 = v64[2] * 0x48;
      v48 = &mut v50[v25];
      while  {
        v16 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_effortJoinHandle_polled_after_completioninternal_error__entered_unreachable_code__unexpected_stagehttps___openrouter_ai_api_v1Authorizationhttp_refererhttps___delta_devx_openrouter_titleDeltax_openrouter_categoriesprogramming_app_cloud_agentdelta_openrouter_session_v1OpenRouter_request_did_not_serialize_to_an_objecthttps___api_anthropic_commax_context_windowmax_tokenssupportedmodel_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,6,v50) as *mut i64;
        (v16 == core::ptr::null_mut__ || (*v16 != -0x7ffffffffffffffd))
      } {
        v50 = &mut v50[0x48];
        v25 -= 0x48;
        if v25 == 0 {
          /* kuna: unstructured goto to label_102d8dfa4 */ panic!("kuna: unstructured goto to label_102d8dfa4");
        }
      }
      v64 = core::ptr::null_mut__;
// label_102d8deb8:
      v50 = &mut v50[0x48];
      v55 = v16[2] as *mut ();
      v16 = v16[3] as *mut i64;
      v56._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(v55,v16);
      v38 = v80;
      v27 = SUB168(v56._0_16_,0);
      if !(SUB168(v56._0_16_,8) == 0) {
        break;
      }
    }
    a0 = v53;
    if v80 != 0 {
      v25 = v80 * 0x18;
      v37 = &mut v79[2];
      loop {
        if *v37 as *mut i64 == v16 {
          v15 = memcmp(v37[-1] as *mut (),v55,v16 as u64);
          v27 = v15 as u64;
          if v15 == 0 {
            /* kuna: unstructured goto to label_102d8de20 */ panic!("kuna: unstructured goto to label_102d8de20");
          }
        }
        v37 = &mut v37[3];
        v25 -= 0x18;
        a0 = core::ptr::null_mut__;
        if !(v25 != 0) {
          break;
        }
      }
    }
    if (v16 as i64) > -1 {
      if v16 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v27);
        v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,1) as *mut ();
        if v21 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102d8e264 */ panic!("kuna: unstructured goto to label_102d8e264");
        }
        memcpy(v21,v55,v16 as u64);
        v62 = v21;
        v38 = v80;
      }
      else {
        v21 = 0x1 as *mut ();
        v62 = 0x1 as *mut ();
      }
      if v38 == v11 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v11);
      }
      v37 = &mut v79[v38 * 3];
      *v37 = v16 as u64;
      v37[1] = v21 as u64;
      v37[2] = v16 as u64;
      v80 = v38 + 1;
      /* kuna: unstructured goto to label_102d8de20 */ panic!("kuna: unstructured goto to label_102d8de20");
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v62);
// label_102d8e204:
    v17 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v65) as *mut i64;
// label_102d8e210:
    v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v76 = SUB168(v6._0_16_,8);
    v75 = SUB168(v6._0_16_,0);
    v17[1] = v76;
    *(&mut v17[2] as *mut u8) = 1;
    v53 = a0;
  }
// label_102d8dfa4:
  v37 = v79;
  v38 = v11;
  v47 = v79;
  v27 = v80;
  if v68 != core::ptr::null_mut__ {
    v38 = v11;
    v47 = v79;
    v27 = v80;
    if v80 != 0 {
      v51 = 0;
      v25 = 0;
      v26 = v80 * 0x18;
      loop {
        if (*((v37 as i64 + v51 + 0x10) as *mut *mut i64) == v17 && (v55 = *((v37 as i64 + v51 + 8) as *mut *mut ()), memcmp(v55,v68,v17 as u64) == 0)) {
          v38 = v11;
          v47 = v79;
          v27 = v80;
          if v25 != 0 {
            v28 = (v37 as i64 + v51) as *mut u64;
            v47 = &mut v37[3];
            if v25 != 1 { // branch-flip
              v13 = *v28;
              v81 = v28[1] as u64;
              v82 = v28[2];
              memmove(&mut v37[3],v37,v51);
            }
            else {
              v13 = *v37;
              v81 = v37[1] as u64;
              v82 = v37[2];
              v38 = v28[2];
              v27 = v28[1];
              *v37 = *v28;
              v37[1] = v27;
              v37[2] = v38;
              v37 = v47;
            }
            *v37 = v13;
            v37[1] = v81 as u64;
            v37[2] = v82;
            v38 = v11;
            v47 = v79;
            v27 = v80;
          }
          /* kuna: unstructured goto to label_102d8e0ac */ panic!("kuna: unstructured goto to label_102d8e0ac");
        }
        v25 += 1;
        v51 += 0x18;
        v38 = v11;
        v47 = v79;
        v27 = v80;
        if !(v26 - v51 != 0) {
          break;
        }
      }
    }
  }
  /* kuna: unstructured goto to label_102d8e0ac */ panic!("kuna: unstructured goto to label_102d8e0ac");
  loop {
    v25 += 1;
    v51 += 0x18;
    v38 = v11;
    v47 = v79;
    v27 = v80;
    if v55 as i64 - v51 == 0 {
      break;
    }
// label_102d8dbb8:
    if (*((v28 as i64 + v51 + 0x10) as *mut *mut ()) == v68 && (v20 = *((v28 as i64 + v51 + 8) as *mut *mut ()), memcmp(v20,v21,v68 as u64) == 0)) {
      v38 = v11;
      v47 = v79;
      v27 = v80;
      if v25 != 0 {
        v47 = (v28 as i64 + v51) as *mut u64;
        v37 = &mut v28[3];
        if v25 != 1 { // branch-flip
          v13 = *v47;
          v81 = v47[1] as u64;
          v82 = v47[2];
          memmove(&mut v28[3],v28,v51);
        }
        else {
          v13 = *v28;
          v81 = v28[1] as u64;
          v82 = v28[2];
          v38 = v47[2];
          v27 = v47[1];
          *v28 = *v47;
          v28[1] = v27;
          v28[2] = v38;
          v28 = v37;
        }
        *v28 = v13;
        v28[1] = v81 as u64;
        v28[2] = v82;
        v38 = v11;
        v47 = v79;
        v27 = v80;
      }
      /* kuna: unstructured goto to label_102d8e0ac */ panic!("kuna: unstructured goto to label_102d8e0ac");
    }
  }
// label_102d8e0ac:
  v78 = v27;
  v77 = v47;
  v12 = v38;
  v25 = v72;
  v55 = 0x8000000000000004 as *mut ();
  v81 = v77;
  v13 = v12;
  v82 = v78;
  if v72 == v14 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery15DiscoveredModelE8grow_oneBS_(&mut v14);
  }
  v37 = (v71 + v25 * 0x50) as *mut u64;
  *v37 = v5 as u64;
  v37[1] = v32 as u64;
  v37[2] = v33;
  v37[3] = v40 as u64;
  v37[4] = v3 as u64;
  v37[5] = v66 as u64;
  v37[6] = v3 as u64;
  v7._8_8_ = v81 as u64;
  v7._0_8_ = v13;
  *(&mut v37[7] as *mut [u8; 16]) = v7._0_16_;
  v37[9] = v82;
  v72 = v25 + 1;
// label_102d8c9a0:
  v17 = v54;
  v45 = v54;
  if v54 == &mut v52[v23 * 9] {
    v6._8_8_ = v71;
    v6._0_8_ = v14;
    *v53 = v6._0_16_;
    *(v53[1] as *mut i64) = v72;
    v23 = v10._8_8_ * 0x11 + 0x19;
    if !(v10._8_8_ != 0 && v23 != 0) {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10._0_8_ + v10._8_8_ * -0x10 + -0x10,v23,8);
    return;
  }
  /* kuna: unstructured goto to label_102d8c9ac */ panic!("kuna: unstructured goto to label_102d8c9ac");
}