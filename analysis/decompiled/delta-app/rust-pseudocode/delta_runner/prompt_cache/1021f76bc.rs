// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::prompt_cache::PromptCacheFingerprint>::new
// Address: 0x1021f76bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs9gzNNEMJy83_12delta_runner12prompt_cacheNtB5_22PromptCacheFingerprint3new(mut a0: *mut [u8; 16], mut a1: *mut u64, mut a2: *mut (), mut a3: u64, mut a4: *mut (), mut a5: u64, mut a6: *mut (), mut a7: u64) // return-dupe x2
{
  let mut v1: u64; // stack - 0x1c0 | x11 | x8
  let mut v2: u64; // x2
  let mut v3: u8; // w1
  let mut v4: [u8; 16]; // b2 | b3 | d2 | d3 | h2 | h3 | s2 | s3
  let mut v5: u64; // d2
  let mut v6: [u8; 16]; // b16 | d16 | h16 | q16 | s16
  let mut v7: [u8; 16]; // q0 | stack - 0x128
  let mut v8: [u8; 16]; // q0 | q17 | q3 | q5 | stack - 0x140 | stack - 0x80 | stack - 0xa8 | x1:x0
  let mut v9: [u8; 16]; // d1 | q0 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x198 | stack - 0x1a0 | stack - 0x90 | stack - 0x97 | stack - 0x98 | w26 | x0 | x1 | x13 | x22 | x23 | x8 | x9
  let mut v10: i64; // stack - 0x158 | x1
  let mut v11: u8; // stack - 0x98 | w8
  let mut v12: i64; // stack - 0xc8 | x1
  let mut v13: u64; // stack - 0x108 | x22 | x24 | x8
  let mut v14: i64; // d0 | stack - 0xc8 | stack - 0xf0 | x1 | x21
  let mut v15: bool; // cy | tmpcy
  let mut v16: *mut (); // stack - 0x178 | x0 | x11 | x25
  let mut v17: *mut (); // x0
  let mut v18: *mut struct_12; // x0 | x21
  let mut v19: u64; // stack - 0x100 | stack - 0x108 | stack - 0x1d8 | x0 | x22 | x24 | x27 | x8
  let mut v20: *mut u64; // x0 | x21 | x23 | x24 | x25
  let mut v21: i64; // stack - 0x138 | stack - 0x1a0 | x1 | x10 | x23 | x8
  let mut v22: u64; // stack - 0x1c8 | x1 | x17 | x7 | x8 | x9
  let mut v23: *mut (); // stack - 0x150 | stack - 0x168 | x0 | x23 | x3 | x8
  let mut v24: i64; // x19 | x4
  let mut v25: *mut (); // x26 | x5
  let mut v26: u64; // stack - 0x160 | stack - 0xf8 | x11 | x13 | x21 | x25 | x28 | x6 | x8
  let mut v27: *mut [u8; 16]; // x8
  let mut v28: *mut u64; // x0 | x15 | x27 | x8
  let mut v29: *mut i64; // x8
  let mut v30: *mut i64; // x8 | x9
  let mut v31: u64; // x8
  let mut v32: i64; // d0 | stack - 0x140 | stack - 0x198 | x0 | x1 | x10 | x13 | x22 | x8 | x9
  let mut v33: u64; // stack - 0x100 | stack - 0x108 | x0 | x10 | x22 | x24 | x27 | x8
  let mut v34: *mut u8; // x10
  let mut v35: *mut u8; // x10
  let mut v36: u64; // stack - 0x160 | x10 | x11 | x12 | x13 | x25 | x28 | x6 | x8
  let mut v37: *mut u8; // x17
  let mut v38: *mut u8; // x17
  let mut v39: u64; // stack - 0x108 | x21 | x22 | x24 | x27 | x8
  let mut v40: *mut u64; // x22
  let mut v41: *mut u64; // x0 | x23 | x24 | x25
  let mut v42: u64; // stack - 0x1b8 | x11 | x21 | x24 | x26 | x9
  let mut v43: u64; // x1 | x22 | x24
  let mut v44: i64; // d0 | stack - 0x140 | stack - 0x198 | stack - 0x90 | stack - 0xf0 | x0 | x1 | x10 | x12 | x13 | x21 | x22 | x23 | x25
  let mut v45: *mut u64; // x15 | x27 | x8
  let mut v46: *mut u64; // x27 | x8
  let mut v47: u64; // stack - 0x148 | stack - 0xf8 | x22 | x24 | x28
  let mut v48: [u8; 16]; // d0 | q0 | stack - 0x140
  let mut v49: i64; // d0 | q0 | stack - 0x90 | x0 | x11 | x12 | x21 | x22 | x27
  let mut v50: i64; // d1 | q0 | stack - 0x90 | x11 | x22 | x27
  let mut v51: [u8; 16]; // d1 | q1
  let mut v52: [u8; 16]; // d1 | q1
  let mut v53: i64; // q0 | q1 | q2
  let mut v54: u8; // b2 | stack - 0x1a4 | w16 | w9
  let mut v55: u8; // h2 | stack - 0x1a8 | w0 | w9
  let mut v56: u8; // s2 | stack - 0x1ac | w1 | w8
  let mut v57: u8; // b2 | s2 | stack - 0x140 | w10 | w26
  let mut v58: u8; // d2 | h2
  let mut v59: u8; // d2 | s2
  let mut v60: u8; // d2
  let mut v61: u8; // d2 | s2
  let mut v62: u8; // d2
  let mut v63: u8; // d2
  let mut v64: u8; // d2
  let mut v65: i64; // d3 | q2
  let mut v66: i64; // d3 | q3
  let mut v67: i64; // d4 | q3
  let mut v68: u64; // d2 | q4
  let mut v69: [u8; 16]; // b5 | d5 | h5 | q5 | s5
  let mut v70: [u8; 16]; // b6 | d6 | h6 | q6 | s6
  let mut v71: [u8; 16]; // b7 | d7 | h7 | q7 | s7
  let mut v72: *mut i64; // stack - 0x130 | stack - 0x1d0 | x17 | x8
  let mut v73: *mut (); // stack - 0x150 | stack - 0x168 | stack - 0x190 | x0 | x14 | x23 | x8
  let mut v74: *mut (); // stack - 0x188 | x0 | x13
  let mut v75: i64; // stack - 0x140 | stack - 0x158 | stack - 0x170 | x1 | x11 | x21 | x9
  let mut v76: *mut (); // stack - 0x150 | stack - 0x168 | x0 | x23 | x8
  let mut v77: u64; // stack - 0x148 | x24 | x28
  let mut v78: *mut i64; // d1 | stack - 0x130 | stack - 0x88 | x8
  let mut v79: u64; // q1 | stack - 0x128 | stack - 0x80
  let mut v80: i64; // stack - 0x120 | w8 | x0 | x24
  let mut v81: i64; // stack - 0x118 | x1 | x28
  let mut v82: u64; // stack - 0x100 | x0 | x27 | x8
  let mut v83: u64; // stack - 0xf8 | x21 | x28
  let mut v84: [u8; 7]; // stack - 0xe8
  let mut v85: u8; // stack - 0xe1
  let mut v86: [u8; 7]; // stack - 0xe0
  let mut v87: u32; // stack - 0xd9
  let mut v88: u32; // stack - 0xd5 | w8
  let mut v89: u64; // stack - 0xc0
  let mut v90: u64; // stack - 0xb8 | stack - 0xe0 | x8
  let mut v91: *mut i64; // d0 | stack - 0x88 | stack - 0xb0
  let mut v92: u64; // q0 | stack - 0x80 | stack - 0xa8
  let mut v93: u8; // stack - 0x78 | stack - 0xa0 | w8 | w9
  let mut v94: [u8; 7]; // stack - 0x97
  let mut v95: i64; // stack - 0x90 | x21 | x22 | x27
  let mut v96: *mut i64; // d0 | d1 | stack - 0x88 | stack - 0xb0 | x9
  let mut v97: u64; // q0 | q1 | stack - 0x80 | stack - 0xa8
  let mut v98: u8; // stack - 0x78 | stack - 0xa0 | w8
  
  v23 = a4;
  v24 = a5;
  v25 = a6;
  v26 = a7;
  if 0 <= (a3 as i64) {
    /* kuna: unstructured goto to label_1021f76f4 */ panic!("kuna: unstructured goto to label_1021f76f4");
  }
  v42 = 0;
  loop {
    v8._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,a3);
    a2 = SUB168(v8._0_16_,8);
    a1 = SUB168(v8._0_16_,0);
    v23 = a4;
    v24 = a5;
    v25 = a6;
    v26 = a7;
    a0 = v27;
// label_1021f76f4:
    if a3 == 0 {
      /* kuna: unstructured goto to label_1021f7750 */ panic!("kuna: unstructured goto to label_1021f7750");
    }
    a4 = v23;
    a5 = v24;
    a6 = v25;
    a7 = v26;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = 1;
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
    if !(v16 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v16,a2,a3);
  loop {
    if 0 <= v24 { // branch-flip
      if v24 == 0 {
        v74 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_1021f7790 */ panic!("kuna: unstructured goto to label_1021f7790");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = 1;
      v74 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v24,1) as *mut ();
      if v74 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1021f7774 */ panic!("kuna: unstructured goto to label_1021f7774");
      }
    }
    else {
      v42 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v24);
// label_1021f7750:
    v16 = 0x1 as *mut ();
  }
// label_1021f7774:
  memcpy(v74,v23,v24);
// label_1021f7790:
  v54 = *(&mut a1[0x1a] as *mut u8);
  if a1[0x16] != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut a1[0x16]);
    v75 = v9._0_8_;
    v73 = v9._8_8_ as *mut ();
    v72 = v78;
  }
  else {
    v75 = -1;
  }
  v55 = *((a1 as i64 + 0xd1) as *mut u8);
  v56 = *((a1 as i64 + 0xd2) as *mut u8);
  v42 = *a1;
  v1 = a1[1];
  v32 = a1[5];
  v22 = a1[6];
  v21 = v32 + v22 * 0x28;
  __RINvXs8_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorBz_E9from_iterINtNtNtBS_8adapters3map3MapINtNtB24_6filter6FilterINtNtNtBU_5slice4iter4IterNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENCNvNtCs9gzNNEMJy83_12delta_runner12prompt_cache18system_prompt_text0ENCB4u_s_0EEB4y_(&mut v10,v32,v21);
  v47 = v77;
  if v26 != 0 {
    v44 = v26 << 5;
    v28 = (v25 as i64 + 0x18) as *mut u64;
    v23 = v76;
    v45 = (v25 as i64 + 0x18) as *mut u64;
    loop {
      v46 = &mut v45[4];
      v39 = *v45;
      v15 = v47 < v39;
      v47 -= v39;
      if (v15 || (v17 = v28[-1] as *mut (), memcmp(v17,v23,v39) != 0)) {
        /* kuna: unstructured goto to label_1021f7860 */ panic!("kuna: unstructured goto to label_1021f7860");
      }
      v23 = (v23 as i64 + v39) as *mut ();
      v44 -= 0x20;
      v28 = v46;
      v45 = v46;
      if !(v44 != 0) {
        break;
      }
    }
  }
  if v47 != 0 { // branch-flip
// label_1021f7860:
    if v26 != 0 { // branch-flip
      if 9 <= v26 { // branch-flip
        v22 = 8;
        if v26 & 7 != 0 {
          v22 = v26 & 7;
        }
        v21 = v26 - v22;
        v30 = (v25 as i64 + 0x98) as *mut i64;
        v44 = 0;
        v49 = 0;
        v50 = 0;
        v53 = 0;
        v63 = 0;
        v61 = 0;
        v59 = 0;
        v58 = 0;
        v57 = 0;
        v56 = 0;
        v55 = 0;
        v54 = 0;
        v65 = 0;
        v66 = 0;
        v67 = 0;
        v32 = v21;
        loop {
          v44 = v30[-0x10] + v44;
          v49 = v30[-0xc] + v49;
          v50 = v30[-8] + v50;
          v53 = v30[-4] + v53;
          v68 = *v30 + CONCAT17(v63,CONCAT16(v61,CONCAT15(v59,CONCAT14(v58,CONCAT13(v57,CONCAT12(v56,CONCAT11(v55,v54)))))));
          v63 = (v68 >> 0x38) as u8;
          v61 = (v68 >> 0x30) as u8;
          v59 = (v68 >> 0x28) as u8;
          v58 = (v68 >> 0x20) as u8;
          v57 = (v68 >> 0x18) as u8;
          v56 = (v68 >> 0x10) as u8;
          v55 = (v68 >> 8) as u8;
          v54 = v68 as u8;
          v65 = v30[4] + v65;
          v66 = v30[8] + v66;
          v67 = v30[0xc] + v67;
          v30 = &mut v30[0x20];
          v32 -= 8;
          if !(v32 != 0) {
            break;
          }
        }
        v32 = v66 + v68 + v50 + v44 + v67 + v65 + v53 + v49;
      }
      else {
        v21 = 0;
        v32 = 0;
      }
      v44 = v26 - v21;
      v30 = (v25 as i64 + v21 * 0x20 + 0x18) as *mut i64;
      loop {
        v29 = &mut v30[4];
        v32 = *v30 + v32;
        v44 -= 1;
        v30 = v29;
        if !(v44 != 0) {
          break;
        }
      }
    }
    else {
      v32 = 0;
    }
    *(a0[1] as *mut i64) = v32;
    *(&mut a0[1][8] as *mut u64) = v77;
    *a0 = dat_107397510;
  }
  else {
    v44 = a1[8];
    v47 = a1[9];
    v18 = (*dat_1099fcff8)() as *mut struct_12;
    if (*v18).field_0x10 != 0x1 { // branch-flip
      v8._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v81 = SUB168(v8._0_16_,8);
      v80 = SUB168(v8._0_16_,0);
      (*v18).field_0x8 = v81;
      (*v18).field_0x10 = 1;
    }
    else {
      v80 = (*v18).field_0x0;
      v81 = (*v18).field_0x8;
    }
    (*v18).field_0x0 = v80 + 1;
    __RINvMsa_NtCs3fRkGY2FHAU_9hashbrown3rawNtB6_13RawTableInner22fallible_with_capacityNtNtCshxvaOLs88l5_5alloc5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v11,0x10,8,v47,1);
    v9._1_7_ = v94;
    v9[0] = v11;
    v9._8_8_ = v95;
    v78 = v96;
    v79 = v97;
    v49 = v47 * 0x38;
    if v47 <= 0x249249249249249 {
      /* kuna: unstructured goto to label_1021f7a48 */ panic!("kuna: unstructured goto to label_1021f7a48");
    }
    v43 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v49);
// label_1021f7a48:
      if v49 == 0 {
        v39 = 0;
        v19 = 8;
        /* kuna: unstructured goto to label_1021f7a78 */ panic!("kuna: unstructured goto to label_1021f7a78");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v43 = 8;
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,8);
      if !(v19 == 0) {
        break;
      }
    }
    v39 = v47;
// label_1021f7a78:
    v83 = 0;
    v13 = v39; // branch-flip
    v82 = v19;
    if v47 != 0 {
      v49 = v47 << 7;
      loop {
        v43 = *((v44 + 8) as *mut u64);
        v2 = *((v44 + 0x10) as *mut u64);
        if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapReuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs9gzNNEMJy83_12delta_runner(v9,v43,v2) & 1 != 0 {
          v42 = 1;
// label_1021f7b9c:
          if v83 != 0 {
            v20 = (v82 + 8) as *mut u64;
            v26 = v83;
            loop {
              if v20[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v20,v20[-1],1);
              }
              v20 = &mut v20[7];
              v26 -= 1;
              if !(v26 != 0) {
                break;
              }
            }
          }
          if v13 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v13 * 0x38,8);
          }
          if (v9._8_8_ != 0 && (v32 = v9._8_8_ * 0x11 + 0x19, v32 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._0_8_ + v9._8_8_ * -0x10 + -0x10,v32,8);
          }
          *(&mut (*a0)[8] as *mut u64) = v42;
          *(a0[1] as *mut i64) = v49;
          *(*a0 as *mut u64) = 2;
          /* kuna: unstructured goto to label_1021f7948 */ panic!("kuna: unstructured goto to label_1021f7948");
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v44);
        __RINvNtCsdNV5Aq88hmr_5agent16input_accounting17hash_serializableNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolECs9gzNNEMJy83_12delta_runner(&mut v11,v44);
        if v11 == 0x1 {
          if v12 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v12,1);
          }
          v42 = 2;
          v49 = v95;
          /* kuna: unstructured goto to label_1021f7b9c */ panic!("kuna: unstructured goto to label_1021f7b9c");
        }
        v50 = v95;
        v47 = v83;
        v88 = *((((&mut v11 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32);
        v91 = v96;
        v92 = v97;
        v93 = v98;
        v85 = ((v89 as u64) >> 0x38) as u8;
        v84 = v89 as [u8; 7];
        v14 = v12;
        v87._0_1_ = ((v90 as u64) >> 0x38) as u8;
        v87 = CONCAT31(*((&mut v11 as u64 | 1) as *mut u32) as [u8; 3],v87 as u8);
        v86 = v90 as [u8; 7];
        if v83 == v13 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCsdUSM20XaA0S_8indexmap6BucketNtNtB7_6string6StringNtCsiugNVz9J4Up_9redaction9PlaintextEE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v13);
        }
        v44 += 0x80;
        v30 = (v82 + v47 * 0x38) as *mut i64;
        *v30 = v14;
        v30[1] = CONCAT17(v85,v84);
        *((v30 as i64 + 0xf) as *mut u64) = CONCAT71(v86,v85);
        *((v30 as i64 + 0x17) as *mut u64) = CONCAT44(v88,v87);
        *((v30 as i64 + 0x1f) as *mut i64) = v50;
        v8._8_8_ = v92;
        v8._0_8_ = v91 as u64;
        *((v30 as i64 + 0x27) as *mut [u8; 16]) = v8._0_16_;
        *((v30 as i64 + 0x37) as *mut u8) = v93;
        v47 += 1;
        v49 -= 0x80;
        v83 = v47;
        if !(v49 != 0) {
          break;
        }
      }
      v39 = v13;
      v19 = v82;
    }
    else {
      v47 = 0;
    }
    if (v9._8_8_ != 0 && (v44 = v9._8_8_ * 0x11 + 0x19, v44 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._0_8_ + v9._8_8_ * -0x10 + -0x10,v44,8);
    }
    v44 = v26 * 0x21;
    v36 = v26;
    if 0 <= v44 {
      /* kuna: unstructured goto to label_1021f7c7c */ panic!("kuna: unstructured goto to label_1021f7c7c");
    }
    v43 = 0;
    v33 = v19;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v44);
      v36 = v31;
      v19 = v33;
// label_1021f7c7c:
      if v36 == 0 {
        v20 = 0x1 as *mut u64;
        /* kuna: unstructured goto to label_1021f7cfc */ panic!("kuna: unstructured goto to label_1021f7cfc");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v43 = 1;
      v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v44,1) as *mut u64;
      v33 = v39;
      if !(v20 == core::ptr::null_mut__) {
        break;
      }
    }
    v40 = (v25 as i64 + 0x18) as *mut u64;
    v41 = v20;
    v36 = v26;
    loop {
      v57 = *(&mut v40[-3] as *mut u8);
      __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(&mut v9[1],v40[-1],*v40);
      v8._0_16_ = v9._0_16_;
      v9[0] = v57;
      v48._0_16_ = v9._0_16_;
      *(&mut v41[4] as *mut u8) = v80 as u8;
      v9._8_8_ = SUB168(v8._0_16_,8);
      v7._8_8_ = v79;
      v7._0_8_ = v78 as u64;
      *v41 = v9._0_8_;
      v41[1] = v9._8_8_;
      *(&mut v41[2] as *mut [u8; 16]) = v7._0_16_;
      v41 = (v41 as i64 + 0x21) as *mut u64;
      v40 = &mut v40[4];
      v36 -= 1;
      v9._0_16_ = v48._0_16_;
      if !(v36 != 0) {
        break;
      }
    }
// label_1021f7cfc:
    v14 = 0;
    v9._8_8_ = v21;
    v9._0_8_ = v32;
    v78 = &mut v14;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecAhj20_EINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1r_3map3MapINtNtB1r_6filter6FilterINtNtNtB1v_5slice4iter4IterNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENCNvMs1_NtCs9gzNNEMJy83_12delta_runner12prompt_cacheNtB4I_22PromptCacheFingerprint3news0_0ENvNtCsdNV5Aq88hmr_5agent16input_accounting19message_fingerprintEINtNtB1v_6result6ResultNtNtB1v_7convert10InfallibleNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEEE9from_iterB4K_(&mut v11,v9);
    v44 = v14;
    if v14 != 0 { // branch-flip
      if CONCAT71(v94,v11) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,CONCAT71(v94,v11) << 5,1);
      }
    }
    else {
      v44 = v95;
      if CONCAT71(v94,v11) != -1 {
        if v22 != 0 { // branch-flip
          if 0x10 <= v22 { // branch-flip
            if 0x40 <= v22 { // branch-flip
              v33 = v22 & 0xffffffffffffffc0;
              v49 = 0;
              v50 = 0;
              v51[8] = 1;
              v51._0_8_ = 0x101010101010101;
              v51[9] = 1;
              v51[10] = 1;
              v51[0xb] = 1;
              v51[0xc] = 1;
              v51[0xd] = 1;
              v51[0xe] = 1;
              v51[0xf] = 1;
              v36 = v22 & 0xffffffffffffffc0;
              v64 = 0;
              v62 = 0;
              v60 = 0;
              v63 = 0;
              v61 = 0;
              v59 = 0;
              v58 = 0;
              v57 = 0;
              v53 = 0;
              v65 = 0;
              v66 = 0;
              v67 = 0;
              v68 = 0;
              v44 = v32;
              loop {
                Hint_Prefetch(v44 + 0xa20,0,0,0);
                Hint_Prefetch(v44 + 0xa70,0,0,0);
                v69[0] = *((v44 + 0x20) as *mut u8);
                v69[1] = *((v44 + 0x48) as *mut u8);
                Hint_Prefetch(v44 + 0xac0,0,0,0);
                v69[2] = *((v44 + 0x70) as *mut u8);
                v69[3] = *((v44 + 0x98) as *mut u8);
                Hint_Prefetch(v44 + 0xb10,0,0,0);
                v69[4] = *((v44 + 0xc0) as *mut u8);
                v69[5] = *((v44 + 0xe8) as *mut u8);
                Hint_Prefetch(v44 + 0xb60,0,0,0);
                v69[6] = *((v44 + 0x110) as *mut u8);
                v69[7] = *((v44 + 0x138) as *mut u8);
                Hint_Prefetch(v44 + 0xbb0,0,0,0);
                v69[8] = *((v44 + 0x160) as *mut u8);
                v69[9] = *((v44 + 0x188) as *mut u8);
                Hint_Prefetch(v44 + 0xc00,0,0,0);
                v69[10] = *((v44 + 0x1b0) as *mut u8);
                v69[0xb] = *((v44 + 0x1d8) as *mut u8);
                Hint_Prefetch(v44 + 0xc50,0,0,0);
                v69[0xc] = *((v44 + 0x200) as *mut u8);
                v69[0xd] = *((v44 + 0x228) as *mut u8);
                v69[0xe] = *((v44 + 0x250) as *mut u8);
                v69[0xf] = *((v44 + 0x278) as *mut u8);
                Hint_Prefetch(v44 + 0xca0,0,0,0);
                Hint_Prefetch(v44 + 0xcf0,0,0,0);
                v70[0] = *((v44 + 0x2a0) as *mut u8);
                v70[1] = *((v44 + 0x2c8) as *mut u8);
                Hint_Prefetch(v44 + 0xd40,0,0,0);
                v70[2] = *((v44 + 0x2f0) as *mut u8);
                v70[3] = *((v44 + 0x318) as *mut u8);
                Hint_Prefetch(v44 + 0xd90,0,0,0);
                v70[4] = *((v44 + 0x340) as *mut u8);
                v70[5] = *((v44 + 0x368) as *mut u8);
                Hint_Prefetch(v44 + 0xde0,0,0,0);
                v70[6] = *((v44 + 0x390) as *mut u8);
                v70[7] = *((v44 + 0x3b8) as *mut u8);
                Hint_Prefetch(v44 + 0xe30,0,0,0);
                v70[8] = *((v44 + 0x3e0) as *mut u8);
                v70[9] = *((v44 + 0x408) as *mut u8);
                Hint_Prefetch(v44 + 0xe80,0,0,0);
                v70[10] = *((v44 + 0x430) as *mut u8);
                v70[0xb] = *((v44 + 0x458) as *mut u8);
                Hint_Prefetch(v44 + 0xed0,0,0,0);
                v70[0xc] = *((v44 + 0x480) as *mut u8);
                v70[0xd] = *((v44 + 0x4a8) as *mut u8);
                v70[0xe] = *((v44 + 0x4d0) as *mut u8);
                v70[0xf] = *((v44 + 0x4f8) as *mut u8);
                Hint_Prefetch(v44 + 0xf20,0,0,0);
                Hint_Prefetch(v44 + 0xf70,0,0,0);
                v71[0] = *((v44 + 0x520) as *mut u8);
                v71[1] = *((v44 + 0x548) as *mut u8);
                Hint_Prefetch(v44 + 0xfc0,0,0,0);
                v71[2] = *((v44 + 0x570) as *mut u8);
                v71[3] = *((v44 + 0x598) as *mut u8);
                Hint_Prefetch(v44 + 0x1010,0,0,0);
                v71[4] = *((v44 + 0x5c0) as *mut u8);
                v71[5] = *((v44 + 0x5e8) as *mut u8);
                Hint_Prefetch(v44 + 0x1060,0,0,0);
                v71[6] = *((v44 + 0x610) as *mut u8);
                v71[7] = *((v44 + 0x638) as *mut u8);
                Hint_Prefetch(v44 + 0x10b0,0,0,0);
                v71[8] = *((v44 + 0x660) as *mut u8);
                v71[9] = *((v44 + 0x688) as *mut u8);
                Hint_Prefetch(v44 + 0x1100,0,0,0);
                v71[10] = *((v44 + 0x6b0) as *mut u8);
                v71[0xb] = *((v44 + 0x6d8) as *mut u8);
                Hint_Prefetch(v44 + 0x1150,0,0,0);
                v71[0xc] = *((v44 + 0x700) as *mut u8);
                v71[0xd] = *((v44 + 0x728) as *mut u8);
                v71[0xe] = *((v44 + 0x750) as *mut u8);
                v71[0xf] = *((v44 + 0x778) as *mut u8);
                Hint_Prefetch(v44 + 0x11a0,0,0,0);
                Hint_Prefetch(v44 + 0x11f0,0,0,0);
                Hint_Prefetch(v44 + 0x1240,0,0,0);
                Hint_Prefetch(v44 + 0x1290,0,0,0);
                Hint_Prefetch(v44 + 0x12e0,0,0,0);
                Hint_Prefetch(v44 + 0x1330,0,0,0);
                Hint_Prefetch(v44 + 0x1380,0,0,0);
                Hint_Prefetch(v44 + 0x13d0,0,0,0);
                v8._0_16_ = NEON_udot(v69._0_16_,v51._0_16_,1);
                v49 = v49 + SUB164(v8._0_16_,0) as u64 + (SUB168(v8._0_16_,8) & 0xffffffff);
                v50 = v50 + SUB164(v8._0_16_,4) as u64 + (SUB168(v8._0_16_,8) >> 0x20);
                v8._0_16_ = NEON_udot(v70._0_16_,v51._0_16_,1);
                v5 = CONCAT17(v64,CONCAT16(v62,CONCAT15(v60,CONCAT14(v63,CONCAT13(v61,CONCAT12(v59,CONCAT11(v58,v57))))))) + SUB164(v8._0_16_,0) as u64 + (SUB168(v8._0_16_,8) & 0xffffffff);
                v64 = (v5 >> 0x38) as u8;
                v62 = (v5 >> 0x30) as u8;
                v60 = (v5 >> 0x28) as u8;
                v63 = (v5 >> 0x20) as u8;
                v61 = (v5 >> 0x18) as u8;
                v59 = (v5 >> 0x10) as u8;
                v58 = (v5 >> 8) as u8;
                v57 = v5 as u8;
                v53 = v53 + SUB164(v8._0_16_,4) as u64 + (SUB168(v8._0_16_,8) >> 0x20);
                v8._0_16_ = NEON_udot(v71._0_16_,v51._0_16_,1);
                v65 = v65 + SUB164(v8._0_16_,0) as u64 + (SUB168(v8._0_16_,8) & 0xffffffff);
                v66 = v66 + SUB164(v8._0_16_,4) as u64 + (SUB168(v8._0_16_,8) >> 0x20);
                v6[1] = *((v44 + 0x7c8) as *mut u8);
                v6[0] = *((v44 + 0x7a0) as *mut u8);
                v6[2] = *((v44 + 0x7f0) as *mut u8);
                v6[3] = *((v44 + 0x818) as *mut u8);
                v6[4] = *((v44 + 0x840) as *mut u8);
                v6[5] = *((v44 + 0x868) as *mut u8);
                v6[6] = *((v44 + 0x890) as *mut u8);
                v6[7] = *((v44 + 0x8b8) as *mut u8);
                v6[8] = *((v44 + 0x8e0) as *mut u8);
                v6[9] = *((v44 + 0x908) as *mut u8);
                v6[10] = *((v44 + 0x930) as *mut u8);
                v6[0xb] = *((v44 + 0x958) as *mut u8);
                v6[0xc] = *((v44 + 0x980) as *mut u8);
                v6[0xd] = *((v44 + 0x9a8) as *mut u8);
                v6[0xe] = *((v44 + 0x9d0) as *mut u8);
                v6[0xf] = *((v44 + 0x9f8) as *mut u8);
                v8._0_16_ = NEON_udot(v6._0_16_,v51._0_16_,1);
                v67 = v67 + SUB164(v8._0_16_,0) as u64 + (SUB168(v8._0_16_,8) & 0xffffffff);
                v68 = v68 + SUB164(v8._0_16_,4) as u64 + SUB164(v8._0_16_,0xc) as u64;
                v44 += 0xa00;
                v36 -= 0x40;
                if !(v36 != 0) {
                  break;
                }
              }
              v44 = v67 + v65 + v5 + v49 + v68 + v66 + v53 + v50;
              if v22 != v33 {
                v36 = v33;
                if v22 & 0x30 == 0 {
                  /* kuna: unstructured goto to label_1021f81d4 */ panic!("kuna: unstructured goto to label_1021f81d4");
                }
                /* kuna: unstructured goto to label_1021f810c */ panic!("kuna: unstructured goto to label_1021f810c");
              }
            }
            else {
              v44 = 0;
              v36 = 0;
// label_1021f810c:
              v33 = v22 & 0xfffffffffffffff0;
              v53 = 0;
              v50 = v36 - v33;
              v49 = v32 + v36 * 0x28;
              v52[8] = 1;
              v52._0_8_ = 0x101010101010101;
              v52[9] = 1;
              v52[10] = 1;
              v52[0xb] = 1;
              v52[0xc] = 1;
              v52[0xd] = 1;
              v52[0xe] = 1;
              v52[0xf] = 1;
              loop {
                v4[9] = *((v49 + 0x188) as *mut u8);
                v4[8] = *((v49 + 0x160) as *mut u8);
                v4[10] = *((v49 + 0x1b0) as *mut u8);
                v4[0xb] = *((v49 + 0x1d8) as *mut u8);
                v4[0xc] = *((v49 + 0x200) as *mut u8);
                v4[0xd] = *((v49 + 0x228) as *mut u8);
                v4[0xe] = *((v49 + 0x250) as *mut u8);
                v4[0xf] = *((v49 + 0x278) as *mut u8);
                v4[1] = *((v49 + 0x48) as *mut u8);
                v4[0] = *((v49 + 0x20) as *mut u8);
                v4[2] = *((v49 + 0x70) as *mut u8);
                v4[3] = *((v49 + 0x98) as *mut u8);
                v4[4] = *((v49 + 0xc0) as *mut u8);
                v4[5] = *((v49 + 0xe8) as *mut u8);
                v4[6] = *((v49 + 0x110) as *mut u8);
                v4[7] = *((v49 + 0x138) as *mut u8);
                v8._0_16_ = NEON_udot(v4._0_16_,v52._0_16_,1);
                v44 = v44 + SUB164(v8._0_16_,0) as u64 + (SUB168(v8._0_16_,8) & 0xffffffff);
                v53 = v53 + SUB164(v8._0_16_,4) as u64 + (SUB168(v8._0_16_,8) >> 0x20);
                v49 += 0x280;
                v50 += 0x10;
                if !(v50 != 0) {
                  break;
                }
              }
              v44 += v53;
              if v22 != v33 {
                /* kuna: unstructured goto to label_1021f81d4 */ panic!("kuna: unstructured goto to label_1021f81d4");
              }
            }
          }
          else {
            v33 = 0;
            v44 = 0;
// label_1021f81d4:
            v49 = v22 - v33;
            v35 = (v32 + v33 * 0x28 + 0x20) as *mut u8;
            loop {
              v34 = &mut v35[0x28];
              v44 += *v35 as u64;
              v49 -= 1;
              v35 = v34;
              if !(v49 != 0) {
                break;
              }
            }
          }
          loop {
            if *((v32 + 0x10) as *mut i64) != 0 {
              v28 = *((v32 + 8) as *mut *mut u64);
              loop {
                v45 = &mut v28[0x14];
                v22 = *v28 ^ 0x8000000000000000;
                if 0 <= (*v28 as i64) {
                  v22 = 4;
                }
                if 1 << (v22 & 0x3f) & 0x57 == 0 {
                  if v22 != 5 {
// label_1021f8278:
                    v57 = 1;
                    /* kuna: unstructured goto to label_1021f8280 */ panic!("kuna: unstructured goto to label_1021f8280");
                  }
                  v49 = v28[3] * 0x18;
                  v37 = v28[2] as *mut u8;
                  while v49 != 0 {
                    v38 = &mut v37[0x18];
                    v3 = *v37;
                    v49 -= 0x18;
                    v37 = v38;
                    if v3 != 0xff {
                      /* kuna: unstructured goto to label_1021f8278 */ panic!("kuna: unstructured goto to label_1021f8278");
                    }
                  }
                }
                v28 = v45;
                if !(v45 != &mut (*((v32 + 8) as *mut *mut u64))[*((v32 + 0x10) as *mut i64) * 0x14]) {
                  break;
                }
              }
            }
            v32 += 0x28;
            if !(v32 != v21) {
              break;
            }
          }
          v57 = 0;
        }
        else {
          v44 = 0;
          v57 = 0;
        }
// label_1021f8280:
        *(*a0 as *mut u64) = v42;
        *(&mut (*a0)[8] as *mut u64) = v1;
        *(a0[1] as *mut u64) = a3;
        *(&mut a0[1][8] as *mut *mut ()) = v16;
        *(a0[2] as *mut u64) = a3;
        *(&mut a0[2][8] as *mut u64) = v24;
        *(a0[3] as *mut *mut ()) = v74;
        *(&mut a0[3][8] as *mut u64) = v24;
        *(a0[4] as *mut i64) = v75;
        *(&mut a0[4][8] as *mut *mut ()) = v73;
        *(a0[5] as *mut *mut i64) = v72;
        a0[5][8] = v54;
        a0[5][9] = v55;
        a0[5][10] = v56;
        *(a0[6] as *mut u64) = v39;
        *(&mut a0[6][8] as *mut u64) = v19;
        *(a0[7] as *mut u64) = v47;
        *(&mut a0[7][8] as *mut u64) = v26;
        *(a0[8] as *mut *mut u64) = v20;
        *(&mut a0[8][8] as *mut u64) = v26;
        *(a0[9] as *mut i64) = CONCAT71(v94,v11);
        *(&mut a0[9][8] as *mut i64) = v95;
        *(a0[10] as *mut *mut i64) = v96;
        *(&mut a0[10][8] as *mut i64) = v44;
        a0[0xb][0] = v57;
        if v10 == 0 {
          return;
        }
        v73 = v76;
        v75 = v10;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v75,1); // return-dupe
        return;
      }
    }
    *(a0[1] as *mut i64) = v44;
    v48._8_8_ = 2;
    v48._0_8_ = 2;
    *a0 = v48._0_16_;
    if v26 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v26 * 0x21,1);
    }
    if v47 != 0 {
      v20 = (v19 + 8) as *mut u64;
      loop {
        if v20[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v20,v20[-1],1);
        }
        v20 = &mut v20[7];
        v47 -= 1;
        if !(v47 != 0) {
          break;
        }
      }
    }
    if v39 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v39 * 0x38,8);
    }
  }
// label_1021f7948:
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v10,1);
  }
  if a3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,a3,1);
  }
  if v24 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v24,1);
  }
  if 0xfffffffffffffffd < ((v75 - 1) as u64) {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v75,1);
  return;
}
