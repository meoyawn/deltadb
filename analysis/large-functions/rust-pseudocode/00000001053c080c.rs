// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1053c080c
// Symbol: __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker16frontier_checked
// Demangled: <thread::subthreads::SubthreadMergeTracker>::frontier_checked

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker16frontier_checked(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut i64) // return-dupe
{
  let mut v1: i64; // x19 | x25 | x8
  let mut v2: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x270 | x10 | x24 | x27
  let mut v3: u8; // stack - 0x17f | stack - 0x180 | stack - 0x2f0 | w21 | w9
  let mut v4: [u8; 16]; // q0 | q5 | ram 0x1098b65e0 | ram 0x1098b65e8 | stack - 0x230 | stack - 0x2c8 | stack - 0x2d0
  let mut v5: [u8; 16]; // q0 | stack - 0x100 | stack - 0x180 | stack - 0x290 | stack - 0x2a7 | stack - 0x2a8 | stack - 0xf8 | w8 | x10 | x11 | x8
  let mut v6: [u8; 16]; // q1 | stack - 0x168 | stack - 0x170 | stack - 0x293 | stack - 0x297 | stack - 0x29f | stack - 0x2a0 | stack - 0xe8 | stack - 0xf0 | x9
  let mut v7: [u8; 16]; // q0 | q1 | q2 | q4 | ram 0x1098b65d0 | stack - 0x2a0 | stack - 0x2c0 | stack - 0xf8
  let mut v8: u64; // stack - 0x278 | x21 | x23
  let mut v9: u8; // stack - 0x120 | w26
  let mut v10: u8; // stack - 0x108 | stack - 0x2d8 | w9
  let mut v11: i64; // d1 | stack - 0x2b0 | x17 | x22 | x26
  let mut v12: *mut *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x270 | x10
  let mut v13: [u8; 16]; // q0 | stack - 0x178 | stack - 0x180 | stack - 0x2f0 | stack - 0x308 | stack - 0x328 | stack - 0x90 | stack - 0x98 | w21 | w8 | w9 | x1 | x9
  let mut v14: i64; // stack - 0x218 | stack - 0x338 | x8
  let mut v15: [u8; 16]; // q0 | q1 | q4 | ram 0x1098b65d0 | stack - 0x240 | stack - 0x2c0 | x9
  let mut v16: u64; // d0 | stack - 0xc0
  let mut v17: [u8; 16]; // q0 | stack - 0x200 | stack - 0x290
  let mut v18: u64; // stack - 0x250 | stack - 0x268 | x0 | x15 | x22 | x8 | x9
  let mut v19: *mut i64; // x0 | x1 | x8 | x9
  let mut v20: i64; // stack - 0x180 | stack - 0x2f8 | stack - 0x308 | x1 | x19 | x25 | x9
  let mut v21: u8; // b0 | b8 | d0 | d8 | h0 | h8 | h9 | s0 | s8 | w13 | w8
  let mut v22: i64; // d0 | stack - 0x2b0 | x17 | x22 | x24 | x26 | x8
  let mut v23: u64; // x10 | x8 | x9
  let mut v24: u64; // stack - 0x2e8 | x26 | x8 | x9
  let mut v25: u8; // b8 | d8 | h8 | s8 | stack - 0x2a8 | w1 | w21 | w25 | w9
  let mut v26: i64; // stack - 0x11f | stack - 0x2f8 | stack - 0x300 | stack - 0x308 | x8 | x9
  let mut v27: u64; // x9
  let mut v28: u64; // d0 | stack - 0x2c0 | stack - 0x2f0 | stack - 0x300 | x11 | x14 | x23 | x26 | x3 | x4 | x5 | x8
  let mut v29: i64; // stack - 0x130 | stack - 0x29f | stack - 0x2e8 | stack - 0x2f0 | x10 | x12 | x14 | x19 | x28 | x9
  let mut v30: i64; // stack - 0x128 | stack - 0x2d0 | stack - 0x2e0 | stack - 0x2e8 | x10 | x13 | x16 | x17 | x8 | x9
  let mut v31: u64; // stack - 0x2e0 | stack - 0x2f8 | x13 | x14 | x21 | x25
  let mut v32: bool; // w19
  let mut v33: bool; // stack - 0x330 | w21
  let mut v34: u8; // stack - 0x32c | w23
  let mut v35: u64; // stack - 0x300 | stack - 0x310 | x0 | x19 | x23 | x8
  let mut v36: *mut u64; // x0 | x27
  let mut v37: i64; // stack - 0x117 | stack - 0x2f8 | x10 | x19 | x28 | x9
  let mut v38: *mut u8; // stack - 0x210 | stack - 0x318 | x28 | x9
  let mut v39: u64; // d0 | q1 | ram 0x1098b65e8 | stack - 0x200 | stack - 0x288 | stack - 0x2d0 | stack - 0x2d8 | x11
  let mut v40: u64; // q0 | stack - 0x1f8 | stack - 0x280 | x23 | x24
  let mut v41: [u8; 16]; // d2 | q2
  let mut v42: u64; // d0 | d1 | d9 | ram 0x1098b65e0 | stack - 0x191 | stack - 0x290 | stack - 0x2d8 | stack - 0x2e0 | x12
  let mut v43: u64; // d9
  let mut v44: u64; // d9
  let mut v45: u8; // s9
  let mut v46: u8; // s9
  let mut v47: u8; // d9
  let mut v48: u8; // d9
  let mut v49: u8; // d9
  let mut v50: u8; // d9
  let mut v51: i64; // stack - 0x178 | stack - 0x328 | x9
  let mut v52: i64; // stack - 0x320 | x8
  let mut v53: i64; // stack - 0x310 | x8
  let mut v54: u8; // stack - 0x2a8 | w1 | w21 | w25
  let mut v55: [u8; 7]; // stack - 0x2a7
  let mut v56: u8; // stack - 0x2a0
  let mut v57: i64; // stack - 0x29f | stack - 0x2f0 | x10 | x11 | x14 | x28
  let mut v58: i32; // stack - 0x297 | w12 | w13
  let mut v59: [u8; 3]; // stack - 0x293
  let mut v60: [u8; 16]; // d0 | q0 | q1 | stack - 0x290 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x2e0 | x10 | x11 | x12 | x9
  let mut v61: [u8; 16]; // q0 | stack - 0x280 | x21 | x23 | x24
  let mut v62: u64; // q1 | stack - 0x268 | x9
  let mut v63: i64; // d2 | stack - 0x260
  let mut v64: i64; // q2 | stack - 0x258
  let mut v65: u64; // stack - 0x250 | x8
  let mut v66: [u8; 16]; // d1 | q0 | q1 | q5 | stack - 0x230 | stack - 0x2d0
  let mut v67: *mut u8; // stack - 0x210 | stack - 0x318 | x28 | x9
  let mut v68: i64; // stack - 0x208 | x8
  let mut v69: u64; // d0 | d1 | stack - 0x1f0
  let mut v70: u64; // q0 | q1 | stack - 0x1e8
  let mut v71: u64; // d0 | stack - 0x1e0
  let mut v72: u64; // q0 | stack - 0x1d8
  let mut v73: [u8; 16]; // q0 | q1 | stack - 0x1d0
  let mut v74: u64; // d0 | stack - 0x1c0
  let mut v75: u64; // q0 | stack - 0x1b8
  let mut v76: u64; // d0 | d1 | stack - 0x1b0
  let mut v77: u64; // q0 | q1 | stack - 0x1a8
  let mut v78: u64; // d0 | stack - 0x1a0
  let mut v79: [u8; 7]; // stack - 0x198
  let mut v80: u8; // stack - 0x191
  let mut v81: [u8; 7]; // stack - 0x190
  let mut v82: u64; // q0 | stack - 0x189
  let mut v83: i64; // stack - 0x170 | stack - 0x320 | x8
  let mut v84: u64; // stack - 0x168
  let mut v85: i64; // d0 | stack - 0x160
  let mut v86: u64; // q0 | stack - 0x158
  let mut v87: u64; // stack - 0x150 | stack - 0xd0 | x8
  let mut v88: i64; // stack - 0x130 | stack - 0x2e8 | x9
  let mut v89: i64; // stack - 0x128 | stack - 0x2e0 | x10 | x9
  let mut v90: u8; // stack - 0x120 | w26
  let mut v91: i64; // stack - 0x11f | stack - 0x300 | x8 | x9
  let mut v92: i64; // stack - 0x117 | stack - 0x2f8 | x10
  let mut v93: i32; // stack - 0x10f | w13
  let mut v94: u8; // stack - 0x108 | stack - 0x2d8 | w9
  let mut v95: i64; // d0 | stack - 0x160 | stack - 0x290 | stack - 0xe0 | x8
  let mut v96: u64; // q0 | stack - 0x158 | stack - 0x288 | stack - 0xd8
  let mut v97: [u8; 16]; // q0 | stack - 0x150 | stack - 0x280 | stack - 0xd0 | x8
  let mut v98: u64; // q0 | stack - 0xb8
  let mut v99: u64; // d0 | stack - 0xb0
  let mut v100: u64; // q0 | stack - 0xa8
  let mut v101: u64; // d0 | stack - 0xa0 | x8
  let mut v102: u64; // q0 | stack - 0x98
  let mut v103: u64; // d0 | stack - 0x90
  let mut v104: u64; // q0 | stack - 0x88
  
  v61._0_16_ = *(&mut a2[9] as *mut [u8; 16]);
  v12 = a2[0xb] as *mut *mut *mut *mut *mut *mut *mut u64;
  v62 = a2[0xc];
  v63 = a2[0xd];
  v64 = a2[0xe];
  v65 = a2[0xf];
  v20 = a2[0x10];
  v11 = a2[3];
  v7._0_16_ = *(&mut a2[5] as *mut [u8; 16]);
  v55 = ((a2[4] as u64) >> 8) as [u8; 7];
  v54 = a2[4] as u8;
  v59 = SUB163(v7._0_16_,0xd);
  v58 = SUB164(v7._0_16_,9);
  v57 = SUB168(v7._0_16_,1);
  v56 = SUB161(v7._0_16_,0);
  v60._0_16_ = *(&mut a2[7] as *mut [u8; 16]);
  v35 = a2[0x11];
  v25 = *(&mut a2[0x12] as *mut u8);
  v18 = __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatebNCNvNtBR_10subthreads20is_frontier_attached0EBR_(a1,&mut v11);
  v7._0_16_ = dat_1098b65d0;
  if v18 & 1 != 0 { // branch-flip
    v4._8_8_ = dat_1098b65e8;
    v4._0_8_ = dat_1098b65e0;
    v15._0_16_ = dat_1098b65d0;
    v66._0_16_ = v4._0_16_;
    if *((a1 as i64 + 0x9e8) as *mut i64) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b68f0);
      /* kuna: unstructured goto to label_1053c17ec */ panic!("kuna: unstructured goto to label_1053c17ec");
    }
    *((a1 as i64 + 0x9e8) as *mut u64) = 0xffffffffffffffff;
    if *((a1 as i64 + 0xa88) as *mut i64) != 0 {
      v22 = 0;
      v31 = (v60._8_8_ ^ (((v60._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v60._0_8_ * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v28 = *((a1 as i64 + 0xa78) as *mut u64);
      v29 = *((a1 as i64 + 0xa70) as *mut i64);
      v21 = (v31 >> 0x39) as u8;
      v31 &= v28;
      v41._0_8_ = *((v29 + v31) as *mut u64);
      v41._8_8_ = 0;
      v18 = CONCAT17(-((v41._0_8_ >> 0x38) as u8 == v21),CONCAT16(-((v41._0_8_ >> 0x30) as u8 == v21),CONCAT15(-((v41._0_8_ >> 0x28) as u8 == v21),CONCAT14(-((v41._0_8_ >> 0x20) as u8 == v21),CONCAT13(-((v41._0_8_ >> 0x18) as u8 == v21),CONCAT12(-((v41._0_8_ >> 0x10) as u8 == v21),CONCAT11(-((v41._0_8_ >> 8) as u8 == v21),-(v41._0_8_ as u8 == v21)))))))) & 0x8080808080808080;
      loop {
        if v18 != 0 {
          v24 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
          v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
          v30 = v29 + (v31 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v28) * -0x18;
          if v60._8_8_ != *((v30 + -0x10) as *mut u64) || v60._0_8_ != *((v30 + -0x18) as *mut i64) {
            v18 = v18 - 1 & v18;
            continue;
          }
          v34 = v35 < *((v30 + -8) as *mut u64);
          v19 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyNtBQ_15TrackedFrontierINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a1 as i64 + 0xa30,&mut v11) as *mut i64;
          /* kuna: unstructured goto to label_1053c0b40 */ panic!("kuna: unstructured goto to label_1053c0b40");
        }
        if NEON_umaxv(CONCAT17(-(SUB161(v41._0_16_,7) == 0xff),CONCAT16(-(SUB161(v41._0_16_,6) == 0xff),CONCAT15(-(SUB161(v41._0_16_,5) == 0xff),CONCAT14(-(SUB161(v41._0_16_,4) == 0xff),CONCAT13(-(SUB161(v41._0_16_,3) == 0xff),CONCAT12(-(SUB161(v41._0_16_,2) == 0xff),CONCAT11(-(SUB161(v41._0_16_,1) == 0xff),-(SUB161(v41._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v22 += 8;
        v31 = v31 + v22 & v28;
        v41._0_8_ = *((v29 + v31) as *mut u64);
        v41._8_8_ = 0;
        v18 = CONCAT17(-((v41._0_8_ >> 0x38) as u8 == v21),CONCAT16(-((v41._0_8_ >> 0x30) as u8 == v21),CONCAT15(-((v41._0_8_ >> 0x28) as u8 == v21),CONCAT14(-((v41._0_8_ >> 0x20) as u8 == v21),CONCAT13(-((v41._0_8_ >> 0x18) as u8 == v21),CONCAT12(-((v41._0_8_ >> 0x10) as u8 == v21),CONCAT11(-((v41._0_8_ >> 8) as u8 == v21),-(v41._0_8_ as u8 == v21)))))))) & 0x8080808080808080;
      }
    }
    v34 = 0;
    v19 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyNtBQ_15TrackedFrontierINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a1 as i64 + 0xa30,&mut v11) as *mut i64;
// label_1053c0b40:
    if v19 == core::ptr::null_mut__ {
// label_1053c0b58:
      *a0 = v7._0_16_;
      a0[1] = v4._0_16_;
      *((a1 as i64 + 0x9e8) as *mut i64) = *((a1 as i64 + 0x9e8) as *mut i64) + 1;
      v15._8_8_ = SUB168(v15._0_16_ >> 0x40,0);
      v33 = v15._8_8_ != 0;
      if (v33 && (v20 = v15._8_8_ * 0x81, v20 = v20 + 0x89, v20 != 0)) {
        v22 = v15._8_8_ * -0x80;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15._0_8_ + v22 + -0x80,v20,8);
      }
      v20 = *a2;
      if v20 == -1 || v20 == 0 {
        /* kuna: unstructured goto to label_1053c0d44 */ panic!("kuna: unstructured goto to label_1053c0d44");
      }
      /* kuna: unstructured goto to label_1053c0d38 */ panic!("kuna: unstructured goto to label_1053c0d38");
    }
    if (*((v19 as i64 + 0x30) as *mut i64) != v20 || (*v19 != 0)) {
      /* kuna: unstructured goto to label_1053c0b58 */ panic!("kuna: unstructured goto to label_1053c0b58");
    }
    v20 = *a2;
    if v20 != -1 { // branch-flip
      v32 = 0;
      *v19 = 1;
      v33 = (v25 & (v34 ^ 1)) as bool;
      v51 = a2[1];
      v52 = a2[2];
    }
    else if *(&mut a2[1] as *mut u8) & 1 != 0 { // branch-flip
      v34 = 0;
      v33 = 0;
      v22 = a2[2];
      *v19 = 2;
      *((v19 as i64 + 8) as *mut i64) = v22;
      v32 = 1;
    }
    else {
      v32 = 0;
      *v19 = 1;
      v33 = (v25 & (v34 ^ 1)) as bool;
    }
    v5._0_8_ = *((v19 as i64 + 0x10) as *mut *mut i64);
    v22 = *v5._0_8_;
    v5._8_8_ = CONCAT17(-(0 <= v22),CONCAT16(-(b'\0' <= (((v22 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v22 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v22 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v22 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v22 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v22 as u64) >> 8) as u8)),-(b'\0' <= (v22 as u8))))))))) & 0x8080808080808080;
    v6._8_8_ = v5._0_8_ as i64 + *((v19 as i64 + 0x18) as *mut i64) + 1;
    v6._0_8_ = &mut v5._0_8_[1] as u64;
    v95 = *((v19 as i64 + 0x28) as *mut i64);
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EEE9from_iterCsd3o7nXBhynO_6thread(&mut v14,v5);
    if (v32 && (v68 != 0)) {
      v36 = (v13 as u64 | 1) as *mut u64;
      v38 = v67;
// label_1053c1038:
      v3 = *v38;
      v74 = *(&mut v38[0x41] as *mut u64);
      v75 = *(&mut v38[0x49] as *mut u64);
      v76 = *(&mut v38[0x51] as *mut u64);
      v77 = *(&mut v38[0x59] as *mut u64);
      v78 = *(&mut v38[0x61] as *mut u64);
      v79 = *(&mut v38[0x69] as *mut u64) as [u8; 7];
      v42 = *(&mut v38[0x70] as *mut u64);
      v82 = *(&mut v38[0x78] as *mut u64);
      v81 = ((v42 as u64) >> 8) as [u8; 7];
      v80 = v42 as u8;
      v39 = *(*(&mut v38[1] as *mut [u8; 16]) as *mut u64);
      v40 = *(&mut v38[9] as *mut u64);
      v17._0_16_ = *(&mut v38[1] as *mut [u8; 16]);
      v69 = *(&mut v38[0x11] as *mut u64);
      v70 = *(&mut v38[0x19] as *mut u64);
      v71 = *(*(&mut v38[0x21] as *mut [u8; 16]) as *mut u64);
      v72 = *(&mut v38[0x29] as *mut u64);
      v7._0_16_ = *(&mut v38[0x21] as *mut [u8; 16]);
      v73._0_16_ = *(&mut v38[0x31] as *mut [u8; 16]);
      if v3 != 0xff {
        v13[0] = v3;
        v36[8] = v74;
        v36[9] = v75;
        v36[10] = v76;
        v36[0xb] = v77;
        v36[0xc] = v78;
        v36[0xd] = CONCAT17(v80,v79);
        *((v36 as i64 + 0x6f) as *mut u64) = v42;
        *((v36 as i64 + 0x77) as *mut u64) = v82;
        *v36 = v39;
        v36[1] = v40;
        v36[2] = v69;
        v36[3] = v70;
        *(&mut v36[4] as *mut [u8; 16]) = v7._0_16_;
        *(&mut v36[6] as *mut [u8; 16]) = v73._0_16_;
        if *((a1 as i64 + 0xa08) as *mut i64) != 0 {
          v7._8_8_ = 0;
          v7._0_8_ = v5._8_8_;
          v5._0_16_ = v7._0_16_ << 0x40;
          __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v13,v5);
          v18 = *((a1 as i64 + 0x9f8) as *mut u64);
          v22 = *((a1 as i64 + 0x9f0) as *mut i64);
          v25 = SUB161(v5._0_16_,7) >> 1;
          if v3 != 0x2 { // branch-flip
            v29 = 0;
            v35 = v5._0_8_ as u64;
            loop {
              v35 &= v18;
              v42 = *((v22 + v35) as *mut u64);
              v21 = ((v42 as u64) >> 8) as u8;
              v45 = ((v42 as u64) >> 0x10) as u8;
              v46 = ((v42 as u64) >> 0x18) as u8;
              v47 = ((v42 as u64) >> 0x20) as u8;
              v48 = ((v42 as u64) >> 0x28) as u8;
              v49 = ((v42 as u64) >> 0x30) as u8;
              v50 = ((v42 as u64) >> 0x38) as u8;
              v31 = CONCAT17(-(v50 == v25),CONCAT16(-(v49 == v25),CONCAT15(-(v48 == v25),CONCAT14(-(v47 == v25),CONCAT13(-(v46 == v25),CONCAT12(-(v45 == v25),CONCAT11(-(v21 == v25),-(v42 as u8 == v25)))))))) & 0x8080808080808080;
              while v31 != 0 {
                v28 = (v31 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v31 >> 7 & 0xff00ff00ff00ff) << 8;
                v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
                v28 = v35 + ((LZCOUNT(v28 >> 0x20 | v28 << 0x20) as u64) >> 3) & v18;
                v30 = v22 + v28 * -0x1c8;
                if (*((v30 + -0x1c8) as *mut u8) == v3 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v13[8],v30 + -0x1c0) & 1 != 0)) {
                  /* kuna: unstructured goto to label_1053c0fd0 */ panic!("kuna: unstructured goto to label_1053c0fd0");
                }
                v31 = v31 - 1 & v31;
              }
              if NEON_umaxv(CONCAT17(-(v50 == 0xff),CONCAT16(-(v49 == 0xff),CONCAT15(-(v48 == 0xff),CONCAT14(-(v47 == 0xff),CONCAT13(-(v46 == 0xff),CONCAT12(-(v45 == 0xff),CONCAT11(-(v21 == 0xff),-(v42 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v29 += 8;
              v35 += v29;
            }
          }
          else {
            v10 = v94;
            v37 = v92;
            v26 = v91;
            v9 = v90;
            v30 = v89;
            v29 = v88;
            v53 = 0;
            v3 = v13[1];
            v31 = v5._0_8_ as u64 & v18;
            v42 = *((v22 + v31) as *mut u64);
            v35 = CONCAT17(-(((v42 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v42 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v42 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v42 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v42 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v42 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v42 as u64) >> 8) as u8 == v25),-(v42 as u8 == v25)))))))) & 0x8080808080808080;
// label_1053c1130:
            if v35 != 0 {
              v28 = (v35 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v35 >> 7 & 0xff00ff00ff00ff) << 8;
              v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
              v28 = v31 + ((LZCOUNT(v28 >> 0x20 | v28 << 0x20) as u64) >> 3) & v18;
              v1 = v22 + v28 * -0x1c8;
              if (((*((v1 + -0x1c8) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v13[8],v1 + -0x1c0) != 0)) && (v10 == *((v1 + -0x150) as *mut u8))) && ((v30 == *((v1 + -0x170) as *mut i64) && (v9 == *((v1 + -0x168) as *mut u8))))) {
                if v9 != b'\0' { // branch-flip
                  if !(v37 != *((v1 + -0x15f) as *mut i64) || v26 != *((v1 + -0x167) as *mut i64)) {
// label_1053c11f8:
                    if (v29 == *((v1 + -0x178) as *mut i64) && (v3 == *((v1 + -0x1c7) as *mut u8))) {
                      /* kuna: unstructured goto to label_1053c0fd0 */ panic!("kuna: unstructured goto to label_1053c0fd0");
                    }
                  }
                }
                else if !((v91 != *((v1 + -0x167) as *mut i64) || v92 != *((v1 + -0x15f) as *mut i64)) || v93 != *((v1 + -0x157) as *mut i32)) {
                  /* kuna: unstructured goto to label_1053c11f8 */ panic!("kuna: unstructured goto to label_1053c11f8");
                }
              }
              v35 = v35 - 1 & v35;
              /* kuna: unstructured goto to label_1053c1130 */ panic!("kuna: unstructured goto to label_1053c1130");
            }
            if NEON_umaxv(CONCAT17(-(((v42 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v42 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v42 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v42 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v42 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v42 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v42 as u64) >> 8) as u8 == 0xff),-(v42 as u8 == 0xff)))))))),1) & 1 == 0 {
              v53 += 8;
              v31 = v31 + v53 & v18;
              v42 = *((v22 + v31) as *mut u64);
              v35 = CONCAT17(-(((v42 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v42 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v42 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v42 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v42 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v42 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v42 as u64) >> 8) as u8 == v25),-(v42 as u8 == v25)))))))) & 0x8080808080808080;
              /* kuna: unstructured goto to label_1053c1130 */ panic!("kuna: unstructured goto to label_1053c1130");
            }
          }
        }
        /* kuna: unstructured goto to label_1053c1028 */ panic!("kuna: unstructured goto to label_1053c1028");
      }
      /* kuna: unstructured goto to label_1053c1284 */ panic!("kuna: unstructured goto to label_1053c1284");
    }
// label_1053c1284:
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v14 << 7,8);
    }
    *((a1 as i64 + 0x9e8) as *mut i64) = *((a1 as i64 + 0x9e8) as *mut i64) + 1;
    if v33 == 0 {
      if *((a1 as i64 + 0xab8) as *mut i64) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b68a8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *((a1 as i64 + 0xab8) as *mut u64) = 0xffffffffffffffff;
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1S_E0EBU_(v5,a1 as i64 + 0xac0,__RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEB1T_(a1 as i64 + 0xae0,&mut v11),&mut v11);
      if v5[8] != 0x2 { // branch-flip
        v13._8_8_ = v103;
        v13._0_8_ = v102;
        if 2 <= v101 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v101 << 5,8);
        }
      }
      else {
        v13[0] = 0xff;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(v13);
      *((a1 as i64 + 0xab8) as *mut i64) = *((a1 as i64 + 0xab8) as *mut i64) + 1;
    }
    if v34 as bool != 0 {
      v95 = v60._0_8_;
      v96 = v60._8_8_;
      v97._0_16_ = v61._0_16_;
      v5[8] = v54;
      v5._0_8_ = v11 as *mut i64;
      v5._9_7_ = v55;
      v6._1_8_ = v57;
      v6[0] = v56;
      v6._9_4_ = v58;
      v6._13_3_ = v59;
      __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,&mut v12);
      __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker20start_frontier_check(a1,v5);
    }
    if *((a1 as i64 + 0x9e8) as *mut u64) <= 0x7ffffffffffffffe {
      v22 = *((a1 as i64 + 0x9e8) as *mut u64) + 1;
      *((a1 as i64 + 0x9e8) as *mut i64) = v22;
      if *((a1 as i64 + 0xa48) as *mut i64) != 0 {
        v35 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEB1T_(a1 as i64 + 0xa50,&mut v11);
        v29 = v57;
        v25 = v54;
        v22 = v11;
        v31 = *((a1 as i64 + 0xa38) as *mut u64);
        v30 = *((a1 as i64 + 0xa30) as *mut i64);
        v21 = (v35 >> 0x39) as u8;
        v42 = v60._0_8_;
        v39 = v60._8_8_;
        v40 = v61._0_8_;
        v8 = v61._8_8_;
        v2 = v12;
        v18 = v62;
        if v65 <= 1 {
          v2 = &mut v12 as *mut *mut *mut *mut *mut *mut *mut u64;
          v18 = v65;
        }
        if v54 & 1 != 0 { // branch-flip
          v26 = 0;
          v37 = CONCAT17(v56,v55);
          v35 &= v31;
          v43 = *((v30 + v35) as *mut u64);
          v28 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v43 as u64) >> 8) as u8 == v21),-(v43 as u8 == v21))))))));
          loop {
            v28 &= 0x8080808080808080;
            if v28 != 0 {
              loop {
                v24 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
                v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                v24 = v35 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v31;
                v1 = v30 + v24 * -0xa0;
                if ((v39 == *((v1 + -0x78) as *mut i64) && v42 == *((v1 + -0x80) as *mut i64) && (v8 == *((v1 + -0x68) as *mut i64) && v40 == *((v1 + -0x70) as *mut i64))) && ((v22 == *((v1 + -0xa0) as *mut i64) && ((*((v1 + -0x98) as *mut u8) == v25 && (v29 == *((v1 + -0x8f) as *mut i64) && v37 == *((v1 + -0x97) as *mut i64))))))) {
                  v27 = *((v1 + -0x40) as *mut u64);
                  v23 = *((v1 + -0x58) as *mut u64);
                  if v27 <= 1 {
                    v23 = v27;
                  }
                  if v18 == v23 {
                    v19 = *((v1 + -0x60) as *mut i64) as *mut i64;
                    if v27 <= 1 {
                      v19 = (v1 + -0x60) as *mut i64;
                    }
                    if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v2,v19,v18) & 1 != 0 {
                      /* kuna: unstructured goto to label_1053c16ac */ panic!("kuna: unstructured goto to label_1053c16ac");
                    }
                  }
                }
                v28 = v28 - 1 & v28;
                if !(v28 != 0) {
                  break;
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v26 += 8;
            v35 = v35 + v26 & v31;
            v43 = *((v30 + v35) as *mut u64);
            v28 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v43 as u64) >> 8) as u8 == v21),-(v43 as u8 == v21))))))));
          }
        }
        else {
          v29 = 0;
          v35 &= v31;
          v44 = *((v30 + v35) as *mut u64);
          v28 = CONCAT17(-(((v44 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v44 as u64) >> 8) as u8 == v21),-(v44 as u8 == v21))))))));
          loop {
            v28 &= 0x8080808080808080;
            if v28 != 0 {
              loop {
                v24 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
                v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                v24 = v35 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v31;
                v26 = v30 + v24 * -0xa0;
                if (((v39 == *((v26 + -0x78) as *mut i64) && v42 == *((v26 + -0x80) as *mut i64) && (v8 == *((v26 + -0x68) as *mut i64) && v40 == *((v26 + -0x70) as *mut i64))) && (v22 == *((v26 + -0xa0) as *mut i64))) && ((*((v26 + -0x98) as *mut u8) == v25 && ((CONCAT17(v56,v55) == *((v26 + -0x97) as *mut i64) && v57 == *((v26 + -0x8f) as *mut i64)) && v58 == *((v26 + -0x87) as *mut i32))))) {
                  v27 = *((v26 + -0x40) as *mut u64);
                  v23 = *((v26 + -0x58) as *mut u64);
                  if v27 <= 1 {
                    v23 = v27;
                  }
                  if v18 == v23 {
                    v19 = *((v26 + -0x60) as *mut i64) as *mut i64;
                    if v27 <= 1 {
                      v19 = (v26 + -0x60) as *mut i64;
                    }
                    if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v2,v19,v18) & 1 != 0 {
                      /* kuna: unstructured goto to label_1053c16ac */ panic!("kuna: unstructured goto to label_1053c16ac");
                    }
                  }
                }
                v28 = v28 - 1 & v28;
                if !(v28 != 0) {
                  break;
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v44 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v44 as u64) >> 8) as u8 == 0xff),-(v44 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v29 += 8;
            v35 = v35 + v29 & v31;
            v44 = *((v30 + v35) as *mut u64);
            v28 = CONCAT17(-(((v44 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v44 as u64) >> 8) as u8 == v21),-(v44 as u8 == v21))))))));
          }
        }
        v22 = *((a1 as i64 + 0x9e8) as *mut i64);
      }
      /* kuna: unstructured goto to label_1053c172c */ panic!("kuna: unstructured goto to label_1053c172c");
    }
  }
  else {
    if *((a1 as i64 + 0x9e8) as *mut i64) == 0 {
      *((a1 as i64 + 0x9e8) as *mut u64) = 0xffffffffffffffff;
      if *((a1 as i64 + 0xa48) as *mut i64) != 0 {
        v35 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEB1T_(a1 as i64 + 0xa50,&mut v11);
        v29 = v57;
        v25 = v54;
        v22 = v11;
        v31 = *((a1 as i64 + 0xa38) as *mut u64);
        v30 = *((a1 as i64 + 0xa30) as *mut i64);
        v21 = (v35 >> 0x39) as u8;
        v42 = v60._0_8_;
        v39 = v60._8_8_;
        v40 = v61._0_8_;
        v8 = v61._8_8_;
        v2 = v12;
        v18 = v62;
        if v65 <= 1 {
          v2 = &mut v12 as *mut *mut *mut *mut *mut *mut *mut u64;
          v18 = v65;
        }
        v26 = 0;
        if v54 & 1 != 0 { // branch-flip
          v1 = CONCAT17(v56,v55);
          v35 &= v31;
          v44 = *((v30 + v35) as *mut u64);
          v28 = CONCAT17(-(((v44 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v44 as u64) >> 8) as u8 == v21),-(v44 as u8 == v21))))))));
          loop {
            v28 &= 0x8080808080808080;
            if v28 != 0 {
              loop {
                v24 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
                v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                v37 = v30 + (v35 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v31) * -0xa0;
                if ((v39 == *((v37 + -0x78) as *mut i64) && v42 == *((v37 + -0x80) as *mut i64) && (v8 == *((v37 + -0x68) as *mut i64) && v40 == *((v37 + -0x70) as *mut i64))) && ((v22 == *((v37 + -0xa0) as *mut i64) && ((*((v37 + -0x98) as *mut u8) == v25 && (v29 == *((v37 + -0x8f) as *mut i64) && v1 == *((v37 + -0x97) as *mut i64))))))) {
                  v23 = *((v37 + -0x40) as *mut u64);
                  v24 = *((v37 + -0x58) as *mut u64);
                  if v23 <= 1 {
                    v24 = v23;
                  }
                  if v18 == v24 {
                    v19 = *((v37 + -0x60) as *mut i64) as *mut i64;
                    if v23 <= 1 {
                      v19 = (v37 + -0x60) as *mut i64;
                    }
                    if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v2,v19,v18) & 1 != 0 {
                      /* kuna: unstructured goto to label_1053c0cf4 */ panic!("kuna: unstructured goto to label_1053c0cf4");
                    }
                  }
                }
                v28 = v28 - 1 & v28;
                if !(v28 != 0) {
                  break;
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v44 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v44 as u64) >> 8) as u8 == 0xff),-(v44 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v26 += 8;
            v35 = v35 + v26 & v31;
            v44 = *((v30 + v35) as *mut u64);
            v28 = CONCAT17(-(((v44 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v44 as u64) >> 8) as u8 == v21),-(v44 as u8 == v21))))))));
          }
        }
        else {
          v35 &= v31;
          v44 = *((v30 + v35) as *mut u64);
          v28 = CONCAT17(-(((v44 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v44 as u64) >> 8) as u8 == v21),-(v44 as u8 == v21))))))));
          loop {
            v28 &= 0x8080808080808080;
            if v28 != 0 {
              loop {
                v24 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
                v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
                v37 = v30 + (v35 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v31) * -0xa0;
                if (((v39 == *((v37 + -0x78) as *mut i64) && v42 == *((v37 + -0x80) as *mut i64) && (v8 == *((v37 + -0x68) as *mut i64) && v40 == *((v37 + -0x70) as *mut i64))) && (v22 == *((v37 + -0xa0) as *mut i64))) && ((*((v37 + -0x98) as *mut u8) == v25 && ((CONCAT17(v56,v55) == *((v37 + -0x97) as *mut i64) && v57 == *((v37 + -0x8f) as *mut i64)) && v58 == *((v37 + -0x87) as *mut i32))))) {
                  v23 = *((v37 + -0x40) as *mut u64);
                  v24 = *((v37 + -0x58) as *mut u64);
                  if v23 <= 1 {
                    v24 = v23;
                  }
                  if v18 == v24 {
                    v19 = *((v37 + -0x60) as *mut i64) as *mut i64;
                    if v23 <= 1 {
                      v19 = (v37 + -0x60) as *mut i64;
                    }
                    if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v2,v19,v18) & 1 != 0 {
                      /* kuna: unstructured goto to label_1053c0cf4 */ panic!("kuna: unstructured goto to label_1053c0cf4");
                    }
                  }
                }
                v28 = v28 - 1 & v28;
                if !(v28 != 0) {
                  break;
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v44 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v44 as u64) >> 8) as u8 == 0xff),-(v44 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v26 += 8;
            v35 = v35 + v26 & v31;
            v44 = *((v30 + v35) as *mut u64);
            v28 = CONCAT17(-(((v44 as u64) >> 0x38) as u8 == v21),CONCAT16(-(((v44 as u64) >> 0x30) as u8 == v21),CONCAT15(-(((v44 as u64) >> 0x28) as u8 == v21),CONCAT14(-(((v44 as u64) >> 0x20) as u8 == v21),CONCAT13(-(((v44 as u64) >> 0x18) as u8 == v21),CONCAT12(-(((v44 as u64) >> 0x10) as u8 == v21),CONCAT11(-(((v44 as u64) >> 8) as u8 == v21),-(v44 as u8 == v21))))))));
          }
        }
      }
      /* kuna: unstructured goto to label_1053c0d08 */ panic!("kuna: unstructured goto to label_1053c0d08");
    }
// label_1053c17ec:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6890);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098b68c0);
// label_1053c1804:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098b6860);
  /* kuna: unstructured goto to label_1053c1810 */ panic!("kuna: unstructured goto to label_1053c1810");
// label_1053c0fd0:
  v22 += v28 * -0x1c8;
  v16 = *((v22 + -0x58) as *mut u64);
  v98 = *((v22 + -0x50) as *mut u64);
  v99 = *((v22 + -0x48) as *mut u64);
  v100 = *((v22 + -0x40) as *mut u64);
  v101 = *((v22 + -0x38) as *mut u64);
  v102 = *((v22 + -0x30) as *mut u64);
  v103 = *((v22 + -0x28) as *mut u64);
  v104 = *((v22 + -0x20) as *mut u64);
  v5._0_16_ = *((v22 + -0x98) as *mut [u8; 16]);
  v6._0_16_ = *((v22 + -0x88) as *mut [u8; 16]);
  v95 = *((v22 + -0x78) as *mut i64);
  v96 = *((v22 + -0x70) as *mut u64);
  v97._0_16_ = *((v22 + -0x68) as *mut [u8; 16]);
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(v15,v5);
// label_1053c1028:
  v38 = &mut v38[0x80];
  if v38 == &mut v67[v68 * 0x80] {
    /* kuna: unstructured goto to label_1053c1284 */ panic!("kuna: unstructured goto to label_1053c1284");
  }
  /* kuna: unstructured goto to label_1053c1038 */ panic!("kuna: unstructured goto to label_1053c1038");
// label_1053c16ac:
  v22 = *((a1 as i64 + 0x9e8) as *mut i64);
  if *((v30 + v24 * -0xa0 + -0x38) as *mut i64) != 1 { // branch-flip
// label_1053c172c:
    *((a1 as i64 + 0x9e8) as *mut i64) = v22 + -1;
  }
  else {
    *((a1 as i64 + 0x9e8) as *mut i64) = v22 + -1;
    __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker21worktree_for_frontier(v13,a1,&mut v11);
    if v13[8] != 0x2 {
      v6._8_8_ = v84;
      v6._0_8_ = v83;
      v5._0_16_ = v13._0_16_;
      v95 = v85;
      v96 = v86;
      v97._0_8_ = v87;
      v17._0_16_ = v60._0_16_;
      __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker24ensure_worktree_observer(a1,v17,v5);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb6client7ReplicaNtNtBG_8worktree8WorktreeEECsd3o7nXBhynO_6thread(v5);
    }
  }
  v5._0_16_ = v60._0_16_;
  __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker23prune_worktree_observer(a1,v5);
  if v20 != -1 {
    v13._8_8_ = v51;
    v13._0_8_ = v20;
    v83 = v52;
    if 2 <= dat_109a3e0f8 {
      v17._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
      v17._0_8_ = v13 as u64;
      v5._8_8_ = 0x12;
      v5._0_8_ = 0x1090f9446 as *mut i64;
      v6._8_8_ = 0x12;
      v6._0_8_ = 0x1090f9446;
      v95 = 0x1098b68d8;
      __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECsd3o7nXBhynO_6thread(0x10940dd6e,v17,2,v5,0);
      v20 = v13._0_8_;
    }
    if v20 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,v20,1);
    }
  }
  *a0 = v15._0_16_;
  *(a0[1] as *mut u64) = v66._0_8_;
  *(&mut a0[1][8] as *mut u64) = v66._8_8_;
  /* kuna: unstructured goto to label_1053c0d44 */ panic!("kuna: unstructured goto to label_1053c0d44");
// label_1053c0cf4:
  if (*((v37 + -8) as *mut i64) != v20 || (*((v37 + -0x38) as *mut i64) != 0)) {
// label_1053c0d08:
    v39 = dat_1098b65e8;
    v42 = dat_1098b65e0;
    *a0 = dat_1098b65d0;
    *(a0[1] as *mut u64) = v42;
    *(&mut a0[1][8] as *mut u64) = v39;
    *((a1 as i64 + 0x9e8) as *mut i64) = *((a1 as i64 + 0x9e8) as *mut i64) + 1;
    v20 = *a2;
    if v20 == -1 || v20 == 0 {
      /* kuna: unstructured goto to label_1053c0d44 */ panic!("kuna: unstructured goto to label_1053c0d44");
    }
// label_1053c0d38:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v20,1);
// label_1053c0d44:
    if v65 > 1 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v65 << 5,8);
      return;
    }
    return;
  }
  v20 = *((a1 as i64 + 0xa98) as *mut i64) + 1;
  *((a1 as i64 + 0xa98) as *mut i64) = v20;
  v36 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyNtBQ_15TrackedFrontierINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a1 as i64 + 0xa30,&mut v11) as *mut u64;
  if v36 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1053c1804 */ panic!("kuna: unstructured goto to label_1053c1804");
  }
  v36[6] = v20;
  *v36 = 1;
  *((a1 as i64 + 0x9e8) as *mut i64) = *((a1 as i64 + 0x9e8) as *mut i64) + 1;
  if *((a1 as i64 + 0xab8) as *mut i64) == 0 {
    *((a1 as i64 + 0xab8) as *mut u64) = 0xffffffffffffffff;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1S_E0EBU_(v5,a1 as i64 + 0xac0,__RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEB1T_(a1 as i64 + 0xae0,&mut v11),&mut v11);
    if v5[8] != 0x2 { // branch-flip
      v13._8_8_ = v103;
      v13._0_8_ = v102;
      if 2 <= v101 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v101 << 5,8);
      }
    }
    else {
      v13[0] = 0xff;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(v13);
    *((a1 as i64 + 0xab8) as *mut i64) = *((a1 as i64 + 0xab8) as *mut i64) + 1;
    v39 = dat_1098b65e8;
    v42 = dat_1098b65e0;
    *a0 = dat_1098b65d0;
    *(a0[1] as *mut u64) = v42;
    *(&mut a0[1][8] as *mut u64) = v39;
    v20 = *a2;
    if v20 == -1 || v20 == 0 {
      /* kuna: unstructured goto to label_1053c0d44 */ panic!("kuna: unstructured goto to label_1053c0d44");
    }
    /* kuna: unstructured goto to label_1053c0d38 */ panic!("kuna: unstructured goto to label_1053c0d38");
  }
// label_1053c1810:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6878);
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b68a8);
}