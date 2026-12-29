// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::bm25::GroupedBm25Search>::new
// Address: 0x1038bab24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs5yj3heXl1W2_12delta_common4bm25NtB5_17GroupedBm25Search3new(mut a0: *mut [u8; 16], mut a1: *mut u8, mut a2: i64, mut a3: *mut [u8; 16]) // return-dupe x2
{
  let mut v1: i64; // x0 | x20
  let mut v2: u32; // w10
  let mut v3: i32; // tmp
  let mut v4: u8; // tmp
  let mut v5: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x1b8 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x100 | stack - 0x108
  let mut v7: [u8; 16]; // stack - 0xd8
  let mut v8: u64; // stack - 0xb8 | stack - 0xc0 | x19 | x20 | x22
  let mut v9: u64; // stack - 0xb8 | stack - 0xe8 | x19 | x22 | x23
  let mut v10: u64; // stack - 0xa8 | stack - 0xe8 | x20
  let mut v11: u64; // stack - 0x1c0 | stack - 0xb0 | stack - 0xe0 | x23
  let mut v12: [u8; 16]; // q0 | q1 | ram 0x1097097f0 | stack - 0x208 | stack - 0xc0 | x1 | x19 | x20 | x21 | x22 | x23 | x25 | x9
  let mut v13: [u8; 24]; // stack - 0x168
  let mut v14: *mut i64; // d0 | ram 0x1097097e8 | stack - 0x1a0 | stack - 0x210 | x21 | x22 | x9
  let mut v15: u64; // stack - 0x1b8 | x8
  let mut v16: i64; // stack - 0x150 | x8
  let mut v17: u64; // stack - 0x108 | stack - 0xe0 | x11
  let mut v18: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x1097097e8 | ram 0x1097097f0 | stack - 0x208 | stack - 0x210 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0 | x0 | x20 | x22 | x23 | x24 | x25 | x26 | x27 | x8 | x9
  let mut v19: i64; // stack - 0x138 | x8
  let mut v20: i64; // d0 | stack - 0x120 | x8
  let mut v21: [u8; 16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x108 | stack - 0x1c0 | stack - 0x220 | stack - 0xd8 | stack - 0xe0 | x11 | x21 | x23 | x8
  let mut v22: *mut struct_162; // stack - 0x1f8 | x0 | x19 | x25
  let mut v23: *mut [u8; 16]; // x0 | x20
  let mut v24: *mut (); // x0
  let mut v25: *mut (); // x1
  let mut v26: u64; // x2 | x9
  let mut v27: u64; // x2 | x22 | x25 | x8 | x9
  let mut v28: *mut u64; // x19 | x23 | x8
  let mut v29: u64; // x22 | x25 | x8
  let mut v30: *mut i64; // stack - 0x130 | stack - 0x1e0 | stack - 0x230 | x0 | x21 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v31: i64; // d0 | stack - 0x128 | stack - 0x1c8 | stack - 0xa8 | stack - 0xd8 | x1 | x11 | x19 | x20 | x21 | x8 | x9
  let mut v32: u64; // d0 | x10 | x23
  let mut v33: u64; // d0 | x11 | x12 | x19
  let mut v34: *mut i64; // stack - 0x130 | stack - 0x1e0 | stack - 0xf0 | x19 | x21 | x22 | x24 | x25 | x26 | x27 | x8
  let mut v35: i64; // x19
  let mut v36: bool; // w10 | w20
  let mut v37: bool; // w20
  let mut v38: u32; // w10 | w20
  let mut v39: i64; // x21 | x24
  let mut v40: u64; // stack - 0x1a8 | stack - 0x1d8 | x0 | x19 | x22 | x23 | x25
  let mut v41: *mut i64; // x22 | x25 | x27
  let mut v42: i64; // x22 | x23 | x8
  let mut v43: i64; // d0 | stack - 0x1c0 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0 | x0 | x22 | x8 | x9
  let mut v44: *mut u8; // stack - 0x248 | stack - 0x260 | x21 | x23
  let mut v45: *mut u8; // stack - 0x248 | stack - 0x260 | x19 | x21 | x23
  let mut v46: i64; // x22 | x23 | x8
  let mut v47: *mut u8; // stack - 0x228 | stack - 0x238 | x0 | x24 | x8 | x9
  let mut v48: *mut i64; // d0 | ram 0x1097097e8 | stack - 0x1a0 | stack - 0x210 | stack - 0xf0 | x21 | x22 | x24 | x25
  let mut v49: *mut i64; // x25
  let mut v50: *mut u64; // x26 | x28
  let mut v51: *mut u64; // x20 | x26
  let mut v52: *mut u64; // x27
  let mut v53: i64; // stack - 0x110 | x24 | x27
  let mut v54: u64; // stack - 0x1a8 | stack - 0xa0 | x23 | x25 | x26 | x27 | x28
  let mut v55: i64; // d0 | stack - 0x148 | stack - 0x240 | stack - 0xf0 | x0 | x1 | x11 | x25 | x8 | x9
  let mut v56: [u8; 16]; // d0 | q0
  let mut v57: i64; // d0 | stack - 0x110 | stack - 0xa8 | x1 | x20 | x21 | x22 | x23 | x24 | x27 | x8
  let mut v58: i64; // d0 | stack - 0x118 | stack - 0x1d0 | x8
  let mut v59: i64; // d0 | q0 | ram 0x1097097f0 | stack - 0x198 | stack - 0x208 | stack - 0xd8 | x1 | x19 | x21
  let mut v60: i64; // d0 | stack - 0x140 | stack - 0x188 | stack - 0x268 | x1 | x19 | x20 | x21 | x24
  let mut v61: [u8; 16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x220 | x1:x0
  let mut v62: i64; // stack - 0x138 | stack - 0x270 | x8
  let mut v63: *mut u8; // stack - 0x248 | x23
  let mut v64: *mut i64; // stack - 0x130 | stack - 0x230 | x0 | x24 | x8 | x9
  let mut v65: *mut u8; // stack - 0x228 | stack - 0x238 | x0 | x24 | x8 | x9
  let mut v66: *mut i64; // stack - 0x1f0 | x10 | x8
  let mut v67: i64; // stack - 0x1b0 | x8
  let mut v68: u64; // stack - 0x1a8 | x25 | x28 | x8
  let mut v69: i64; // q0 | ram 0x1097097f0 | stack - 0x198 | stack - 0x208 | x19
  let mut v70: [u8; 16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x190 | stack - 0x220 | x20
  let mut v71: u64; // stack - 0x180 | x0
  let mut v72: u64; // stack - 0x178 | x1
  let mut v73: i64; // stack - 0x148 | stack - 0x240 | x0 | x8 | x9
  let mut v74: i64; // stack - 0x140 | stack - 0x268 | x19 | x21
  let mut v75: *mut i64; // stack - 0x130 | stack - 0x230 | x0 | x24 | x8 | x9
  let mut v76: i64; // stack - 0x128 | x19 | x8
  let mut v77: i64; // q0 | stack - 0x118 | stack - 0x1d0 | x8
  let mut v78: i64; // stack - 0x110 | x24 | x27 | x9
  let mut v79: i64; // stack - 0x100 | stack - 0xe8 | stack - 0xf0 | x10
  let mut v80: i64; // stack - 0xf8 | x8 | x9
  let mut v81: u64; // stack - 0xd0 | x0
  let mut v82: u64; // stack - 0xc8 | x1
  let mut v83: [u8; 16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x220 | stack - 0xb0 | stack - 0xe8 | x0 | x2 | x20 | x23 | x8
  let mut v84: u64; // stack - 0xa0 | x0 | x26
  let mut v85: u64; // stack - 0x98 | x1
  let mut v86: u64; // stack - 0x90
  let mut v87: u64; // stack - 0x88
  let mut v88: u16; // stack - 0x80
  
  v15 = 0;
  v67 = 8;
  v68 = 0;
  v22 = (*dat_1099fcff8)() as *mut struct_162;
  if (*v22).field_0x10 != 0x1 {
    /* kuna: unstructured goto to label_1038bb9c8 */ panic!("kuna: unstructured goto to label_1038bb9c8");
  }
  v71 = (*v22).field_0x0;
  v72 = (*v22).field_0x8;
  loop {
    (*v22).field_0x0 = v71 + 1;
    v61 = dat_1097097f8;
    v59 = dat_1097097f0;
    v48 = dat_1097097e8;
    v14 = dat_1097097e8;
    v69 = dat_1097097f0;
    v70._0_16_ = dat_1097097f8;
    v63 = core::ptr::null_mut__;
    v45 = core::ptr::null_mut__;
    v65 = a1;
    v36 = 0;
// label_1038babcc:
    loop {
      v44 = v45;
      if v36 {
        v60 = *((*a3 as i64 + 8) as *mut i64);
        v55 = *(a3[1] as *mut i64);
        v31 = v55 * 0x30;
        if v55 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,8);
          if v43 != 0 {
            /* kuna: unstructured goto to label_1038bb608 */ panic!("kuna: unstructured goto to label_1038bb608");
          }
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v31);
        }
        v43 = 8;
// label_1038bb608:
        v7._8_8_ = 0;
        v7._0_8_ = v21._8_8_;
        v21._0_16_ = v7._0_16_ << 0x40;
        v83._0_8_ = v43;
        v12._8_8_ = 0;
        v12._0_8_ = v21 as u64;
        v18._0_8_ = v55 as *mut i64;
        v18._8_8_ = v43;
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtNtCs5yj3heXl1W2_12delta_common4bm2514SearchDocumentENCNvMs0_B1p_NtB1p_17GroupedBm25Search3news2_0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB2Z_8for_each4callB1n_NCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB4f_3VecB1n_E14extend_trustedBN_E0E0EB1r_(v60,v60 + v31,v12);
        v9 = v18._8_8_;
        v8 = v18._0_8_ as u64;
        v11 = v21._0_8_;
        v5._8_8_ = v67;
        v5._0_8_ = v15;
        *a0 = v5._0_16_;
        *(a0[1] as *mut u64) = v68;
        if (*v22).field_0x10 != 0x1 { // branch-flip
          v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v82 = SUB168(v5._0_16_,8);
          v81 = SUB168(v5._0_16_,0);
          (*v22).field_0x8 = v82;
          (*v22).field_0x10 = 1;
        }
        else {
          v81 = (*v22).field_0x0;
          v82 = (*v22).field_0x8;
        }
        (*v22).field_0x0 = v81 + 1;
        v18._0_8_ = v48;
        v18._8_8_ = v59;
        v21._0_16_ = v61;
        v83._0_16_ = ZEXT816(1) << 0x40;
        v84 = 0;
        v85 = 1;
        v86 = 1;
        v87 = 0;
        v88 = 1;
        v12._8_8_ = 0;
        v12._0_8_ = v18 as u64;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapIB1S_INtNtNtB20_3str4iter5SplitNCNvNtCs5yj3heXl1W2_12delta_common4bm255words0ENCB3z_s_0ENvMs3_NtB6_3stre12to_lowercaseENCNvB3B_13unique_tokens0EE9from_iterB3D_(&mut v17,v12);
        v10 = v18._8_8_;
        if v18._8_8_ != 0 {
          if v21._8_8_ != 0 {
            v30 = &mut (v18._0_8_ as u64)[1] as *mut i64;
            v31 = *v18._0_8_;
            v40 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
            v34 = v18._0_8_;
            v31 = v21._8_8_;
            loop {
              while v40 == 0 {
                v41 = &mut v30[1];
                v43 = *v30;
                v34 = &mut v34[-0x18];
                v40 = CONCAT17(-(0 <= v43),CONCAT16(-(b'\0' <= (((v43 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v43 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v43 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v43 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v43 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v43 as u64) >> 8) as u8)),-(b'\0' <= (v43 as u8))))))))) & 0x8080808080808080;
                v30 = v41;
              }
              v54 = (v40 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v40 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v3 = ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) as i32;
              if v34[-v3 as i64 * 3 + -3] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[-v3 as i64 * 3 + -2],v34[-v3 as i64 * 3 + -3],1);
              }
              v40 = v40 - 1 & v40;
              v31 -= 1;
              if !(v31 != 0) {
                break;
              }
            }
          }
          v31 = v10 * 0x19 + 0x21;
          if v31 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut (v18._0_8_ as u64)[v10 * -3 + -3] as *mut i64,v31,8);
          }
        }
        v21._8_8_ = v79 + v80 * 0x18;
        v21._0_8_ = v17;
        __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringfEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_fEE9from_iterINtNtNtB1Q_8adapters3map3MapINtNtNtB19_3vec9into_iter8IntoIterB15_ENCNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4d_10Bm25Search3new0EEB4f_(v12,v18);
        __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search16from_query_terms(&mut a0[4][8],v12,v60,v55);
        if (*v22).field_0x10 != 0x1 { // branch-flip
          v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v82 = SUB168(v5._0_16_,8);
          v81 = SUB168(v5._0_16_,0);
          (*v22).field_0x8 = v82;
          (*v22).field_0x10 = 1;
        }
        else {
          v81 = (*v22).field_0x0;
          v82 = (*v22).field_0x8;
        }
        (*v22).field_0x0 = v81 + 1;
        v18._0_8_ = v48;
        v18._8_8_ = v59;
        v21._0_16_ = v61;
        v83._0_16_ = ZEXT816(1) << 0x40;
        v84 = 0;
        v85 = 1;
        v86 = 1;
        v87 = 0;
        v88 = 1;
        v12._8_8_ = 0;
        v12._0_8_ = v18 as u64;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapIB1S_INtNtNtB20_3str4iter5SplitNCNvNtCs5yj3heXl1W2_12delta_common4bm255words0ENCB3z_s_0ENvMs3_NtB6_3stre12to_lowercaseENCNvB3B_13unique_tokens0EE9from_iterB3D_(&mut v17,v12);
        v10 = v18._8_8_;
        if v18._8_8_ != 0 {
          if v21._8_8_ != 0 {
            v34 = &mut (v18._0_8_ as u64)[1] as *mut i64;
            v59 = *v18._0_8_;
            v40 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8))))))))) & 0x8080808080808080;
            v48 = v18._0_8_;
            v59 = v21._8_8_;
            loop {
              while v40 == 0 {
                v30 = &mut v34[1];
                v60 = *v34;
                v48 = &mut v48[-0x18];
                v40 = CONCAT17(-(0 <= v60),CONCAT16(-(b'\0' <= (((v60 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v60 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v60 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v60 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v60 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v60 as u64) >> 8) as u8)),-(b'\0' <= (v60 as u8))))))))) & 0x8080808080808080;
                v34 = v30;
              }
              v54 = (v40 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v40 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v3 = ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) as i32;
              if v48[-v3 as i64 * 3 + -3] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48[-v3 as i64 * 3 + -2],v48[-v3 as i64 * 3 + -3],1);
              }
              v40 = v40 - 1 & v40;
              v59 -= 1;
              if !(v59 != 0) {
                break;
              }
            }
          }
          v59 = v10 * 0x19 + 0x21;
          if v59 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut (v18._0_8_ as u64)[v10 * -3 + -3] as *mut i64,v59,8);
          }
        }
        v21._8_8_ = v79 + v80 * 0x18;
        v21._0_8_ = v17;
        __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringfEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_fEE9from_iterINtNtNtB1Q_8adapters3map3MapINtNtNtB19_3vec9into_iter8IntoIterB15_ENCNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4d_10Bm25Search3new0EEB4f_(v12,v18);
        __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search16from_query_terms(&mut a0[0xb][8],v12,v9,v11);
        v59 = v69;
        *(&mut a0[1][8] as *mut [u8; 16]) = *a3;
        *(&mut a0[2][8] as *mut u64) = *(a3[1] as *mut u64);
        *(a0[3] as *mut u64) = v8;
        *(&mut a0[3][8] as *mut u64) = v9;
        *(a0[4] as *mut u64) = v11;
        if v69 != 0 {
          if v70._8_8_ != 0 {
            v34 = &mut v14[1];
            v60 = *v14;
            v40 = CONCAT17(-(0 <= v60),CONCAT16(-(b'\0' <= (((v60 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v60 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v60 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v60 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v60 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v60 as u64) >> 8) as u8)),-(b'\0' <= (v60 as u8))))))))) & 0x8080808080808080;
            v48 = v14;
            v60 = v70._8_8_;
            loop {
              while v40 == 0 {
                v30 = &mut v34[1];
                v55 = *v34;
                v48 = &mut v48[-0x20];
                v40 = CONCAT17(-(0 <= v55),CONCAT16(-(b'\0' <= (((v55 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v55 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v55 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v55 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v55 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v55 as u64) >> 8) as u8)),-(b'\0' <= (v55 as u8))))))))) & 0x8080808080808080;
                v34 = v30;
              }
              v54 = (v40 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v40 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v54 = LZCOUNT(v54 >> 0x20 | v54 << 0x20) & 0x78;
              v55 = *((v48 as i64 + v54 * -4 + -0x20) as *mut i64);
              if v55 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v48 as i64 + v54 * -4 + -0x18) as *mut u64),v55,1);
              }
              v40 = v40 - 1 & v40;
              v60 -= 1;
              if !(v60 != 0) {
                break;
              }
            }
          }
          v60 = v59 * 0x21 + 0x29;
          if v60 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v14[v59 * -4 + -4],v60,8);
            return;
          }
          return;
        }
        return;
      }
      if v65 != &mut a1[a2] {
        v45 = v63;
        v47 = v65;
        loop {
          v65 = &mut v47[1];
          v38 = *v47 as u32;
          if (*v47 as u8) <= 0xff {
            if 0xe0 <= v38 { // branch-flip
              v2 = v47[2] & 0x3f | (v47[1] & 0x3f) << 6;
              if 0xf0 <= v38 { // branch-flip
                v65 = &mut v47[4];
                v38 = v47[3] & 0x3f | v2 << 6 | (v38 & 7) << 0x12;
              }
              else {
                v65 = &mut v47[3];
                v38 = v2 | (v38 & 0x1f) << 0xc;
              }
            }
            else {
              v65 = &mut v47[2];
              v38 = v47[1] & 0x3f | (v38 & 0x1f) << 6;
            }
          }
          v63 = &mut v65[v45 as i64 - v47 as i64];
          if (0x1a <= (v38 & 0xffffffdf) - 0x41 && 10 <= v38 - 0x30 && ((v38 <= 0xa9 || ((__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data10alphabetic11lookup_slow(v38) & 1 == 0 && ((v38 <= 0xb1 || (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data1n11lookup_slow(v38) == 0)))))))) {
            v36 = 0;
            v37 = 0;
            v60 = v45 as i64 - v44 as i64;
            v45 = v63;
            /* kuna: unstructured goto to label_1038bacb8 */ panic!("kuna: unstructured goto to label_1038bacb8");
          }
          v45 = v63;
          v47 = v65;
          if !(v65 != &mut a1[a2]) {
            break;
          }
        }
      }
      v36 = 1;
      v37 = 1;
      v65 = &mut a1[a2];
      v60 = a2 - v44 as i64;
      v45 = v44;
// label_1038bacb8:
      if !(v60 == 0) {
        break;
      }
    }
    __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(v12,&mut a1[v44 as i64],v60);
    v8 = v12._8_8_;
    __RNvNtCs5yj3heXl1W2_12delta_common4bm2513singular_word(v13,v12._8_8_,v83._0_8_);
    if v12._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v12._0_8_,1);
    }
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringjNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryCs5yj3heXl1W2_12delta_common(v12,&mut v14,v13);
    v8 = v12._0_8_;
    v9 = v12._8_8_;
    v34 = v12._8_8_ as *mut i64;
    if v12._0_8_ != -1 {
      v54 = v84;
      v40 = v68;
      v11 = v83._0_8_;
      v10 = v83._8_8_;
      if v68 == v15 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread8ThreadIdE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v15);
      }
      v28 = (v67 + v40 * 0x30) as *mut u64;
      *v28 = 0;
      v28[1] = 8;
      v28[2] = 0;
      v28[3] = 0;
      v28[4] = 8;
      v28[5] = 0;
      v68 = v40 + 1;
      v34 = *(v10 as *mut *mut i64);
      v27 = *((v10 + 8) as *mut u64);
      v32 = v27 & v54;
      v55 = *((v34 as i64 + v32) as *mut i64);
      v33 = CONCAT17(-(v55 < 0),CONCAT16(-((((v55 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v55 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v55 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v55 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v55 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v55 as u64) >> 8) as u8) < b'\0'),-((v55 as u8) < b'\0'))))))));
      if v33 == 0 {
        v55 = 8;
        loop {
          v32 = v32 + v55 & v27;
          v31 = *((v34 as i64 + v32) as *mut i64);
          v33 = CONCAT17(-(v31 < 0),CONCAT16(-((((v31 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v31 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v31 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v31 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v31 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v31 as u64) >> 8) as u8) < b'\0'),-((v31 as u8) < b'\0'))))))));
          v55 += 8;
          if !(v33 == 0) {
            break;
          }
        }
      }
      v33 = (v33 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v33 & 0x5555555555555555) << 1;
      v33 = (v33 & 0xcccccccccccccccc) >> 2 | (v33 & 0x3333333333333333) << 2;
      v33 = (v33 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v33 & 0xf0f0f0f0f0f0f0f) << 4;
      v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
      v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
      v33 = v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v27;
      v32 = *((v34 as i64 + v33) as *mut u8) as u64;
      if b'\0' <= *((v34 as i64 + v33) as *mut u8) {
        v55 = *v34;
        v32 = CONCAT17(-(v55 < 0),CONCAT16(-((((v55 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v55 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v55 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v55 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v55 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v55 as u64) >> 8) as u8) < b'\0'),-((v55 as u8) < b'\0'))))))));
        v32 = (v32 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v32 & 0x5555555555555555) << 1;
        v32 = (v32 & 0xcccccccccccccccc) >> 2 | (v32 & 0x3333333333333333) << 2;
        v32 = (v32 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v32 & 0xf0f0f0f0f0f0f0f) << 4;
        v32 = (v32 & 0xff00ff00ff00ff00) >> 8 | (v32 & 0xff00ff00ff00ff) << 8;
        v32 = (v32 & 0xffff0000ffff0000) >> 0x10 | (v32 & 0xffff0000ffff) << 0x10;
        v33 = (LZCOUNT(v32 >> 0x20 | v32 << 0x20) as u64) >> 3;
        v32 = *((v34 as i64 + v33) as *mut u8) as u64;
      }
      v4 = (v54 >> 0x38) as u8;
      *((v34 as i64 + v33) as *mut u8) = v4 >> 1;
      *((v34 as i64 + (v33 - 8 & v27) + 8) as *mut u8) = v4 >> 1;
      v34 = &mut v34[v33 * -4];
      v34[-4] = v8;
      v34[-3] = v9;
      v34[-2] = v11;
      v34[-1] = v40;
      v56._0_8_ = *((v10 + 0x10) as *mut i64) - (v32 & 1);
      v56._8_8_ = *((v10 + 0x18) as *mut i64) + 1;
      *((v10 + 0x10) as *mut [u8; 16]) = v56._0_16_;
    }
    v40 = v34[-1];
    __RNvNtCs5yj3heXl1W2_12delta_common4bm2516identifier_words(&mut v16,&mut a1[v44 as i64],v60);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut i64;
    if v64 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v23 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1038bb9bc */ panic!("kuna: unstructured goto to label_1038bb9bc");
      }
      v60 = v74;
      v55 = v73;
      if v74 == 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109709ec0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v73);
      *v23 = v12._0_16_;
      *(v23[1] as *mut u64) = v83._0_8_;
      *v64 = 1;
      v64[1] = v23 as i64;
      v64[2] = 1;
      v19 = 1;
      v75 = v64;
      v76 = 1;
      if v60 != 1 { // branch-flip
        if (*v22).field_0x10 != 0x1 { // branch-flip
          v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v85 = SUB168(v5._0_16_,8);
          v84 = SUB168(v5._0_16_,0);
          (*v22).field_0x8 = v85;
          (*v22).field_0x10 = 1;
        }
        else {
          v84 = (*v22).field_0x0;
          v85 = (*v22).field_0x8;
        }
        (*v22).field_0x0 = v84 + 1;
        v12._8_8_ = v59;
        v12._0_8_ = v48 as u64;
        v83._0_16_ = v61;
        v18._8_8_ = v55 + v60 * 0x18;
        v18._0_8_ = (v55 + 0x18) as *mut i64;
        v21._0_8_ = v12 as u64;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB1W_6filter6FilterINtNtNtB20_5slice4iter4IterB11_ENCNvMs0_NtCs5yj3heXl1W2_12delta_common4bm25NtB3M_17GroupedBm25Search3news_0EEE9from_iterB3O_(&mut v17,v18);
        v31 = v76;
        if v76 == v19 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs43gzWtAWN6D_13language_core(&mut v19);
        }
        v6._8_8_ = v79;
        v6._0_8_ = v17;
        *(&mut v75[v31 * 3] as *mut [u8; 16]) = v6._0_16_;
        *((&mut v75[v31 * 3] as *mut [u8; 16])[1] as *mut i64) = v80;
        v76 = v31 + 1;
        v8 = v12._8_8_;
        if v12._8_8_ != 0 {
          if v83._8_8_ != 0 {
            v30 = (v12._0_8_ + 8) as *mut i64;
            v31 = *(v12._0_8_ as *mut i64);
            v54 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
            v34 = v12._0_8_ as *mut i64;
            v31 = v83._8_8_;
            loop {
              while v54 == 0 {
                v41 = &mut v30[1];
                v43 = *v30;
                v34 = &mut v34[-0x18];
                v54 = CONCAT17(-(0 <= v43),CONCAT16(-(b'\0' <= (((v43 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v43 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v43 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v43 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v43 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v43 as u64) >> 8) as u8)),-(b'\0' <= (v43 as u8))))))))) & 0x8080808080808080;
                v30 = v41;
              }
              v27 = (v54 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v54 >> 7 & 0xff00ff00ff00ff) << 8;
              v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
              v3 = ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) as i32;
              if v34[-v3 as i64 * 3 + -3] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[-v3 as i64 * 3 + -2],v34[-v3 as i64 * 3 + -3],1);
              }
              v54 = v54 - 1 & v54;
              v31 -= 1;
              if !(v31 != 0) {
                break;
              }
            }
          }
          v31 = v8 * 0x19 + 0x21;
          if v31 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._0_8_ + v8 * -0x18 + -0x18,v31,8);
          }
        }
        v62 = v19;
        v66 = &mut v75[v76 * 3];
        v64 = v75;
        v34 = v75;
        if v76 == 0 {
// label_1038bb478:
          if v66 as i64 - v34 as i64 != 0 {
            v31 = 0;
            loop {
              v30 = &mut v34[v31 * 3];
              v43 = v30[2];
              if v43 != 0 {
                v28 = (v30[1] + 8) as *mut u64;
                loop {
                  if v28[-1] != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
                  }
                  v28 = &mut v28[3];
                  v43 -= 1;
                  if !(v43 != 0) {
                    break;
                  }
                }
              }
              if *v30 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[1],*v30 * 0x18,8);
              }
              v31 += 1;
              if !(v31 != (((v66 as i64 - v34 as i64) as u64) >> 3) * -0x5555555555555555) {
                break;
              }
            }
          }
          if v62 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v62 * 0x18,8);
          }
          v28 = (v55 + 8) as *mut u64;
          loop {
            if v28[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
            }
            v28 = &mut v28[3];
            v60 -= 1;
            if !(v60 != 0) {
              break;
            }
          }
          if v16 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v16 * 0x18,8);
          }
          v36 = v37;
          /* kuna: unstructured goto to label_1038babcc */ panic!("kuna: unstructured goto to label_1038babcc");
        }
      }
      else {
        v66 = &mut v64[3];
        v62 = 1;
      }
      v30 = v64;
// label_1038bb014:
      v34 = &mut v30[3];
      v31 = *v30;
      if v31 != -1 {
        v43 = v30[1];
        v39 = v30[2];
        if (*v22).field_0x10 != 0x1 { // branch-flip
          v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v85 = SUB168(v5._0_16_,8);
          v84 = SUB168(v5._0_16_,0);
          (*v22).field_0x8 = v85;
          (*v22).field_0x10 = 1;
        }
        else {
          v84 = (*v22).field_0x0;
          v85 = (*v22).field_0x8;
        }
        (*v22).field_0x0 = v84 + 1;
        v12._8_8_ = v59;
        v12._0_8_ = v48 as u64;
        v83._0_16_ = v61;
        v18._8_8_ = v43 + v39 * 0x18;
        v18._0_8_ = v43 as *mut i64;
        v21._0_8_ = v12 as u64;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapINtNtNtB20_5slice4iter4IterB11_ENCNvMs0_NtCs5yj3heXl1W2_12delta_common4bm25NtB3G_17GroupedBm25Search3news0_0ENCB3A_s1_0EE9from_iterB3I_(&mut v20,v18);
        v54 = v68;
        if v40 < v68 {
          v51 = (v67 + v40 * 0x30) as *mut u64;
          v27 = v51[1];
          v32 = v51[2];
          if v32 != 0 {
            v33 = v27 + v32 * 0x18;
            if v39 != 0 { // branch-flip
              v29 = v27;
              loop {
                if *((v29 + 0x10) as *mut i64) == v39 {
                  v50 = (*((v29 + 8) as *mut i64) + 0x10) as *mut u64;
                  v52 = (v43 + 0x10) as *mut u64;
                  v57 = v39;
                  while  {
                    v26 = *v50;
                    (v26 == *v52 && (v25 = v52[-1] as *mut (), v24 = v50[-1] as *mut (), memcmp(v24,v25,v26) == 0))
                  } {
                    v52 = &mut v52[3];
                    v50 = &mut v50[3];
                    v57 -= 1;
                    if v57 == 0 {
                      /* kuna: unstructured goto to label_1038bb110 */ panic!("kuna: unstructured goto to label_1038bb110");
                    }
                  }
                }
                v29 += 0x18;
                if !(v29 != v33) {
                  break;
                }
              }
            }
            else {
              v26 = v32 & 3;
              v29 = v27;
              if v26 != 0 {
                loop {
                  if *((v29 + 0x10) as *mut i64) == 0 {
                    /* kuna: unstructured goto to label_1038bb110 */ panic!("kuna: unstructured goto to label_1038bb110");
                  }
                  v29 += 0x18;
                  v26 -= 1;
                  if !(v26 != 0) {
                    break;
                  }
                }
              }
              if 3 <= v32 - 1 & 0x1fffffffffffffff {
                loop {
                  if (((*((v29 + 0x10) as *mut i64) == 0 || (*((v29 + 0x28) as *mut i64) == 0)) || (*((v29 + 0x40) as *mut i64) == 0)) || (*((v29 + 0x58) as *mut i64) == 0)) {
                    /* kuna: unstructured goto to label_1038bb110 */ panic!("kuna: unstructured goto to label_1038bb110");
                  }
                  v29 += 0x60;
                  if !(v29 != v33) {
                    break;
                  }
                }
              }
            }
          }
          if v32 == *v51 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs43gzWtAWN6D_13language_core(v51);
            v27 = v51[1];
          }
          v36 = 0;
          v30 = (v27 + v32 * 0x18) as *mut i64;
          *v30 = v31;
          v30[1] = v43;
          v30[2] = v39;
          v51[2] = v32 + 1;
          v54 = v68;
          /* kuna: unstructured goto to label_1038bb188 */ panic!("kuna: unstructured goto to label_1038bb188");
        }
        v40 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v68,0x109709ed8);
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v54,0x109709ef0); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109709ec0);
      }
      /* kuna: unstructured goto to label_1038bb478 */ panic!("kuna: unstructured goto to label_1038bb478");
    }
// label_1038bb9bc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_1038bb9c8:
    v61 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v72 = SUB168(v61,8);
    v71 = SUB168(v61,0);
    (*v22).field_0x8 = v72;
    (*v22).field_0x10 = 1;
  }
// label_1038bb110:
  v36 = 1;
// label_1038bb188:
  v57 = v78;
  v58 = v77;
  if v54 <= v40 {
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v54,0x109709ef0);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109709ec0);
  }
  v1 = v67 + v40 * 0x30;
  v42 = *((v1 + 0x20) as *mut i64);
  v54 = *((v1 + 0x28) as *mut u64);
  if v54 != 0 {
    v35 = v42 + v54 * 0x18;
    if v78 != 0 { // branch-flip
      v46 = v42;
      loop {
        if *((v46 + 0x10) as *mut i64) == v57 {
          v51 = (*((v46 + 8) as *mut i64) + 0x10) as *mut u64;
          v50 = (v58 + 0x10) as *mut u64;
          v53 = v57;
          while  {
            v27 = *v51;
            (v27 == *v50 && (v25 = v50[-1] as *mut (), v24 = v51[-1] as *mut (), memcmp(v24,v25,v27) == 0))
          } {
            v50 = &mut v50[3];
            v51 = &mut v51[3];
            v53 -= 1;
            if v53 == 0 {
              v28 = (v58 + 8) as *mut u64;
              loop {
                if v28[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
                }
                v28 = &mut v28[3];
                v57 -= 1;
                if !(v57 != 0) {
                  break;
                }
              }
              /* kuna: unstructured goto to label_1038bb338 */ panic!("kuna: unstructured goto to label_1038bb338");
            }
          }
        }
        v46 += 0x18;
        if !(v46 != v35) {
          break;
        }
      }
    }
    else {
      v27 = v54 & 3;
      v57 = v42;
      if v27 != 0 {
        loop {
          if *((v57 + 0x10) as *mut i64) == 0 {
            /* kuna: unstructured goto to label_1038bb338 */ panic!("kuna: unstructured goto to label_1038bb338");
          }
          v57 += 0x18;
          v27 -= 1;
          if !(v27 != 0) {
            break;
          }
        }
      }
      if 3 <= v54 - 1 & 0x1fffffffffffffff {
        loop {
          if ((*((v57 + 0x10) as *mut i64) == 0 || (*((v57 + 0x28) as *mut i64) == 0)) || ((*((v57 + 0x40) as *mut i64) == 0 || (*((v57 + 0x58) as *mut i64) == 0)))) {
            /* kuna: unstructured goto to label_1038bb338 */ panic!("kuna: unstructured goto to label_1038bb338");
          }
          v57 += 0x60;
          if !(v57 != v35) {
            break;
          }
        }
      }
    }
  }
  if v54 == *((v1 + 0x18) as *mut u64) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs43gzWtAWN6D_13language_core((v1 + 0x18) as *mut u64);
    v42 = *((v1 + 0x20) as *mut i64);
  }
  v30 = (v42 + v54 * 0x18) as *mut i64;
  *v30 = v20;
  v30[1] = v77;
  v30[2] = v78;
  *((v1 + 0x28) as *mut u64) = v54 + 1;
// label_1038bb358:
  v8 = v12._8_8_;
  if v12._8_8_ != 0 {
    if v83._8_8_ != 0 {
      v41 = (v12._0_8_ + 8) as *mut i64;
      v57 = *(v12._0_8_ as *mut i64);
      v54 = CONCAT17(-(0 <= v57),CONCAT16(-(b'\0' <= (((v57 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v57 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v57 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v57 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v57 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v57 as u64) >> 8) as u8)),-(b'\0' <= (v57 as u8))))))))) & 0x8080808080808080;
      v30 = v12._0_8_ as *mut i64;
      v57 = v83._8_8_;
      loop {
        while v54 == 0 {
          v49 = &mut v41[1];
          v58 = *v41;
          v30 = &mut v30[-0x18];
          v54 = CONCAT17(-(0 <= v58),CONCAT16(-(b'\0' <= (((v58 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v58 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v58 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v58 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v58 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v58 as u64) >> 8) as u8)),-(b'\0' <= (v58 as u8))))))))) & 0x8080808080808080;
          v41 = v49;
        }
        v27 = (v54 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v54 >> 7 & 0xff00ff00ff00ff) << 8;
        v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
        v3 = ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) as i32;
        if v30[-v3 as i64 * 3 + -3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[-v3 as i64 * 3 + -2],v30[-v3 as i64 * 3 + -3],1);
        }
        v54 = v54 - 1 & v54;
        v57 -= 1;
        if !(v57 != 0) {
          break;
        }
      }
    }
    v57 = v8 * 0x19 + 0x21;
    if v57 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._0_8_ + v8 * -0x18 + -0x18,v57,8);
    }
  }
  if v36 {
    if v39 != 0 {
      v28 = (v43 + 8) as *mut u64;
      loop {
        if v28[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
        }
        v28 = &mut v28[3];
        v39 -= 1;
        if !(v39 != 0) {
          break;
        }
      }
    }
    if v31 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v31 * 0x18,8);
    }
  }
  v30 = v34;
  if v34 == v66 {
    /* kuna: unstructured goto to label_1038bb478 */ panic!("kuna: unstructured goto to label_1038bb478");
  }
  /* kuna: unstructured goto to label_1038bb014 */ panic!("kuna: unstructured goto to label_1038bb014");
// label_1038bb338:
  if v20 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v20 * 0x18,8);
  }
  /* kuna: unstructured goto to label_1038bb358 */ panic!("kuna: unstructured goto to label_1038bb358");
}
