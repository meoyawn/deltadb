// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1010b4340
// Symbol: __RNvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB2_14Authentication5login
// Demangled: <delta_app::app::authentication::Authentication>::login

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB2_14Authentication5login(mut a0: *mut [u8; 16], mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: u64, mut a4: u32, mut a5: u64, mut a6: u64, mut a7: *mut i64) // return-dupe x6
{
  let mut v1: u8; // tmp_ldwn | w8
  let mut v2: u8; // w8
  let mut v3: u64; // x9
  let mut v4: [u8; 16]; // q1 | ram 0x107bbe149 | ram 0x107bbe157
  let mut v5: [u8; 16]; // q0
  let mut v6: *mut u64; // stack - 0x2c0 | x28 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x2b4 | stack - 0x2b8 | stack - 0x2bc | stack - 0x2c0 | stack - 0x520 | stack - 0x5c0
  let mut v8: [u8; 16]; // q0 | stack - 0x2b4 | stack - 0x2b8
  let mut v9: [u8; 16]; // q1 | stack - 0x2a0 | stack - 0x2a8
  let mut v10: [u8; 16]; // q1 | stack - 0x288 | stack - 0x290
  let mut v11: [u8; 16]; // q0 | stack - 0x278 | stack - 0x280
  let mut v12: [u8; 16]; // q2 | stack - 0x268
  let mut v13: [u8; 16]; // q0 | stack - 0xc8 | stack - 0xd0
  let mut v14: [u8; 16]; // q1 | stack - 0xb8 | stack - 0xc0
  let mut v15: [u8; 16]; // q0 | stack - 0x138 | stack - 0x670 | x1:x0
  let mut v16: [u8; 16]; // stack - 0xe8
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x140 | x0 | x22
  let mut v18: i32; // stack - 0x2c0 | stack - 0xf0 | w8
  let mut v19: [u8; 16]; // d0 | q0 | q2 | stack - 0x2c0 | stack - 0xf0 | w8 | x1 | x28 | x8 | x9
  let mut v20: u64; // d0 | stack - 0x5d8 | stack - 0x660 | stack - 0x678 | x10 | x4 | x5 | x9
  let mut v21: *mut u8; // d0 | stack - 0x108 | x8
  let mut v22: i64; // d0 | stack - 0x120
  let mut v23: u64; // stack - 0x5d8 | stack - 0x660 | stack - 0x678 | x10 | x4 | x5 | x9
  let mut v24: [u8; 16]; // q1 | stack - 0x2c0 | stack - 0x650
  let mut v25: *mut i64; // stack - 0x1b0 | x0 | x22 | x23 | x8
  let mut v26: i64; // q1 | stack - 0x260 | x8
  let mut v27: u32; // stack - 0x2b8
  let mut v28: [u64; 5]; // d0 | d1 | q0 | q1 | stack - 0x250 | stack - 0x258 | x1
  let mut v29: i64; // q2 | stack - 0x2a8 | x1
  let mut v30: u64; // q1 | stack - 0x508
  let mut v31: [u8; 16]; // d1 | q1 | stack - 0x130
  let mut v32: [u8; 376]; // stack - 0x498
  let mut v33: u64; // d0 | stack - 0x2e0
  let mut v34: u64; // d0 | stack - 0x300
  let mut v35: *mut u64; // x0 | x27
  let mut v36: *mut u64; // x0 | x21 | x27
  let mut v37: u64; // d1 | stack - 0xe8 | x0 | x26 | x9
  let mut v38: *mut i64; // stack - 0x1b0 | stack - 0x270 | x0 | x20 | x22 | x23 | x28 | x8
  let mut v39: *mut u32; // x0 | x21
  let mut v40: *mut i64; // d0 | x0 | x20 | x8
  let mut v41: i64; // d8 | stack - 0x268 | stack - 0x538 | tmp_ldxn | x21 | x23 | x24 | x8 | x9
  let mut v42: u64; // x10 | x13 | x22 | x23 | x8 | x9
  let mut v43: *mut u64; // stack - 0x100 | stack - 0x2b8 | stack - 0x698 | stack - 0xe8 | x1 | x9
  let mut v44: u64; // x10 | x12 | x22 | x23 | x8 | x9
  let mut v45: u64; // x1 | x10 | x11 | x9
  let mut v46: u64; // q0 | stack - 0xe8 | x10 | x20 | x28
  let mut v47: i64; // d8 | stack - 0x540 | tmp_ldxn | x10 | x11 | x23 | x24 | x26 | x8 | x9
  let mut v48: i64; // tmp_ldxn | x0 | x11 | x21 | x24 | x8
  let mut v49: i64; // x14 | x20
  let mut v50: *mut u8; // x20
  let mut v51: i64; // q0 | tmp_ldxn | x21 | x22 | x27 | x8
  let mut v52: u8; // wzr
  let mut v53: u64; // q1
  let mut v54: [u8; 16]; // d2 | q0 | q2 | stack - 0x2c0 | stack - 0x530 | stack - 0xf0 | x1:x0
  let mut v55: [u8; 12]; // w1:x0
  let mut v56: u64; // stack - 0x5d0 | stack - 0x658 | stack - 0x670 | x5 | x6 | x8
  let mut v57: [u8; 16]; // q0 | stack - 0x2b0 | stack - 0x640
  let mut v58: u64; // d0 | stack - 0x630
  let mut v59: u64; // q0 | stack - 0x628
  let mut v60: i64; // d1 | stack - 0x620
  let mut v61: u64; // q1 | stack - 0x618
  let mut v62: u8; // stack - 0x610 | w8
  let mut v63: i64; // q0 | stack - 0x608
  let mut v64: *mut i32; // d0 | stack - 0x600 | stack - 0xe0
  let mut v65: *mut u8; // q0 | stack - 0x5f8 | stack - 0xd8
  let mut v66: u64; // d1 | stack - 0x5f0 | stack - 0xd0
  let mut v67: u64; // q1 | stack - 0x5e8 | stack - 0xc8
  let mut v68: u64; // stack - 0x5e0 | stack - 0xc0 | x8 | x9
  let mut v69: u64; // q0 | stack - 0x5d0 | stack - 0x658 | stack - 0x670 | x5 | x6 | x8
  let mut v70: u64; // stack - 0x5c8 | x8
  let mut v71: *mut u8; // d1 | stack - 0x2b0 | stack - 0x510 | stack - 0x5b0 | x8
  let mut v72: u64; // q1 | stack - 0x508 | stack - 0x5a8
  let mut v73: u64; // d0 | stack - 0x500 | stack - 0x5a0
  let mut v74: u64; // q0 | stack - 0x4f8 | stack - 0x598
  let mut v75: [u8; 16]; // q3 | stack - 0x4f0 | stack - 0x590
  let mut v76: u64; // d2 | stack - 0x4e0 | stack - 0x580
  let mut v77: u64; // q2 | stack - 0x4d8 | stack - 0x578
  let mut v78: u64; // d0 | stack - 0x4d0 | stack - 0x570
  let mut v79: u64; // q0 | stack - 0x4c8 | stack - 0x568
  let mut v80: u64; // d1 | stack - 0x4c0 | stack - 0x560
  let mut v81: u64; // q1 | stack - 0x4b8 | stack - 0x558
  let mut v82: u64; // d0 | stack - 0x4b0 | stack - 0x550
  let mut v83: u64; // q0 | stack - 0x4a8 | stack - 0x548
  let mut v84: i64; // d8 | stack - 0x540
  let mut v85: i64; // stack - 0x538 | x21
  let mut v86: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x530
  let mut v87: [u8; 16]; // q0 | stack - 0x520 | stack - 0x5c0
  let mut v88: *mut u8; // d1 | stack - 0x2b0 | stack - 0x510 | x8
  let mut v89: u64; // d0 | stack - 0x500
  let mut v90: u64; // q0 | stack - 0x4f8
  let mut v91: [u8; 16]; // q3 | stack - 0x4f0
  let mut v92: u64; // d2 | stack - 0x4e0
  let mut v93: u64; // q2 | stack - 0x4d8
  let mut v94: u64; // d0 | stack - 0x4d0
  let mut v95: u64; // q0 | stack - 0x4c8
  let mut v96: u64; // d1 | stack - 0x4c0
  let mut v97: u64; // q1 | stack - 0x4b8
  let mut v98: u64; // d0 | stack - 0x4b0
  let mut v99: u64; // q0 | stack - 0x4a8
  let mut v100: u64; // d0 | stack - 0x320 | stack - 0x5d8
  let mut v101: u64; // q0 | stack - 0x318 | stack - 0x5d0
  let mut v102: u64; // stack - 0x310 | stack - 0x5c8 | x8
  let mut v103: u64; // q0 | stack - 0x2f8
  let mut v104: u64; // d1 | stack - 0x2f0
  let mut v105: u64; // q1 | stack - 0x2e8
  let mut v106: u64; // q0 | stack - 0x2d8
  let mut v107: u64; // d1 | stack - 0x2d0
  let mut v108: u64; // q1 | stack - 0x2c8
  let mut v109: u32; // stack - 0x2bc
  let mut v110: u32; // stack - 0x2b4
  let mut v111: *mut u8; // d1 | d2 | stack - 0x2b0 | stack - 0x510 | x11 | x20 | x8
  let mut v112: u64; // d0 | stack - 0x2a0 | stack - 0x630
  let mut v113: u64; // d0 | q0 | stack - 0x298 | stack - 0x628
  let mut v114: i64; // d0 | d1 | q0 | stack - 0x120 | stack - 0x290 | stack - 0x620 | x1
  let mut v115: u64; // d1 | q0 | q1 | stack - 0x118 | stack - 0x288 | stack - 0x618
  let mut v116: u64; // q1 | stack - 0x110 | stack - 0x280 | x8
  let mut v117: i64; // d0 | q0 | stack - 0x278 | stack - 0x608 | x8
  let mut v118: *mut i64; // q0 | stack - 0x270 | x28
  let mut v119: i64; // d1 | stack - 0x268 | x23
  let mut v120: u64; // q0 | stack - 0x230
  let mut v121: u64; // stack - 0x228 | x8
  let mut v122: u64; // stack - 0x1b8 | stack - 0xe8 | x28
  let mut v123: u8; // stack - 0x1a8
  let mut v124: u64; // q0 | stack - 0x118
  let mut v125: u64; // stack - 0x110 | x8
  let mut v126: *mut u64; // q0 | stack - 0x100 | stack - 0x2b8 | stack - 0x698 | stack - 0xe8 | x1 | x9
  let mut v127: *mut i32; // stack - 0xf8 | x20 | x8
  let mut v128: *mut i32; // d0 | d1 | stack - 0xe0 | x20 | x9
  let mut v129: *mut u8; // q0 | q1 | stack - 0xd8 | x8
  let mut v130: u64; // d1 | stack - 0xd0
  let mut v131: u64; // q1 | stack - 0xc8
  let mut v132: u64; // stack - 0xc0 | x8
  let mut v133: u64; // stack - 0xb8
  let mut v134: u64; // d1 | stack - 0xb0
  let mut v135: u64; // q1 | stack - 0xa8
  let mut v136: u64; // d0 | stack - 0xa0
  let mut v137: u64; // q0 | stack - 0x98
  let mut v138: u64; // stack - 0x90 | x9
  
  v23 = a5;
  v56 = a6;
  __RINvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB6_8VecDequeNtNtNtCs8hsSsqM5tuH_9delta_app3app14authentication5LoginE6retainNCNvMB18_NtB18_14Authentication5prune0EB1c_();
  v6 = CONCAT44(v109,v18) as *mut u64;
  v51 = *(*a2 as *mut i64);
  v2 = *(&mut a1[0xe] as *mut u8);
  if v51 != -1 || v2 != 0 {
// label_1010b43a8:
    if v2 & 1 == 0 {
      v109 = ((v6 as u64) >> 0x20) as u32;
      v18 = v6 as i32;
      v42 = a1[3];
      if v42 != 0 { // branch-flip
        v44 = *a1;
        v45 = 0;
        if v44 <= a1[2] {
          v45 = v44;
        }
        v47 = a1[2] - v45;
        v41 = v42 - (v44 - v47);
        if v42 < v44 - v47 || v41 == 0 {
          v41 = 0;
          v44 = v47 + v42;
        }
      }
      else {
        v47 = 0;
        v44 = 0;
        v41 = 0;
      }
      v42 = a1[1];
      v48 = v42 + v47 * 0x120;
      v47 = v47 * -0x120 + v44 * 0x120;
      loop {
        if v47 == 0 {
          v41 *= 0x120;
          /* kuna: unstructured goto to label_1010b4628 */ panic!("kuna: unstructured goto to label_1010b4628");
        }
        v38 = (v48 + 0x60) as *mut i64;
        v48 += 0x120;
        v47 -= 0x120;
        if !(*v38 != -2) {
          break;
        }
      }
    }
    /* kuna: unstructured goto to label_1010b4a30 */ panic!("kuna: unstructured goto to label_1010b4a30");
  }
  v42 = a1[3];
  if v42 != 0 { // branch-flip
    v44 = *a1;
    v45 = 0;
    if v44 <= a1[2] {
      v45 = v44;
    }
    v41 = a1[2] - v45;
    v50 = (v42 - (v44 - v41)) as *mut u8;
    if v42 < v44 - v41 || v50 == core::ptr::null_mut__ {
      v50 = core::ptr::null_mut__;
      v44 = v41 + v42;
    }
  }
  else {
    v41 = 0;
    v44 = 0;
    v50 = core::ptr::null_mut__;
  }
  v42 = a1[1];
  v15._8_8_ = 0;
  v15._0_8_ = v17._8_8_;
  v17._0_16_ = v15._0_16_ << 0x40;
  v110 = ((a7 as u64) >> 0x20) as u32;
  v27 = SUB84(a7,0);
  v111 = v17;
  v19._0_8_ = &mut v18 as u64;
  v47 = v41 * -0x120 + v44 * 0x120;
  v41 = v42 + v41 * 0x120;
  v6 = &mut a1[4];
  loop {
    v109 = ((v6 as u64) >> 0x20) as u32;
    v18 = v6 as i32;
    if v47 == 0 {
      v19._0_8_ = &mut v18 as u64;
      v50 = (v50 as i64 * 0x120) as *mut u8;
      /* kuna: unstructured goto to label_1010b4474 */ panic!("kuna: unstructured goto to label_1010b4474");
    }
    v48 = v41 + 0x120;
    v15._0_16_ = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNvNtNtNtNtBb_4iter6traits8iterator8Iterator8position5checkRNtNtNtCs8hsSsqM5tuH_9delta_app3app14authentication5LoginNCNvMB1S_NtB1S_14Authentication5login0E0INtB7_5FnMutTuB1P_EE8call_mutB1W_(v19,v41);
    v45 = SUB168(v15._0_16_,8);
    v6 = CONCAT44(v109,v18) as *mut u64;
    v47 -= 0x120;
    v41 = v48;
    if !(SUB168(v15._0_16_,0) != 1) {
      break;
    }
  }
  /* kuna: unstructured goto to label_1010b4498 */ panic!("kuna: unstructured goto to label_1010b4498");
  loop {
    v38 = (v42 + 0x60) as *mut i64;
    v42 += 0x120;
    v41 -= 0x120;
    if *v38 == -2 {
      break;
    }
// label_1010b4628:
    if v41 == 0 {
      v41 = *a7;
      if *((v41 + 0x408) as *mut i64) == 0 {
        /* kuna: unstructured goto to label_1010b4920 */ panic!("kuna: unstructured goto to label_1010b4920");
      }
      v47 = 0;
      v45 = *((v41 + 0x3f8) as *mut u64);
      v48 = *((v41 + 0x3f0) as *mut i64);
      v15._0_16_ = ZEXT816(0x7b7b7b7b7b7b7b7b);
      v44 = v45 & 0xf7973ace20336c73;
      v54._0_8_ = *((v48 + v44) as *mut u64);
      v54._8_8_ = 0;
      v42 = CONCAT17(-((v54._0_8_ >> 0x38) as u8 == SUB161(v15._0_16_,7)),CONCAT16(-((v54._0_8_ >> 0x30) as u8 == SUB161(v15._0_16_,6)),CONCAT15(-((v54._0_8_ >> 0x28) as u8 == SUB161(v15._0_16_,5)),CONCAT14(-((v54._0_8_ >> 0x20) as u8 == SUB161(v15._0_16_,4)),CONCAT13(-((v54._0_8_ >> 0x18) as u8 == SUB161(v15._0_16_,3)),CONCAT12(-((v54._0_8_ >> 0x10) as u8 == SUB161(v15._0_16_,2)),CONCAT11(-((v54._0_8_ >> 8) as u8 == SUB161(v15._0_16_,1)),-(v54._0_8_ as u8 == SUB161(v15._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1010b469c */ panic!("kuna: unstructured goto to label_1010b469c");
    }
  }
// label_1010b4a30:
  v109 = ((v6 as u64) >> 0x20) as u32;
  v18 = v6 as i32;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x26,1) as *mut u64;
  if v36 != core::ptr::null_mut__ {
    v4._14_2_ = dat_107bbe157;
    v4._0_14_ = dat_107bbe149;
    *v36 = dat_107bbe139;
    v36[1] = dat_107bbe141;
    *(&mut v36[2] as *mut [u8; 16]) = v4._0_16_;
    *((v36 as i64 + 0x1e) as *mut u64) = CONCAT62(dat_107bbe159,dat_107bbe157);
    *a0 = dat_106fe7080;
    *(a0[1] as *mut u64) = 0x26;
    *(&mut a0[1][8] as *mut *mut u64) = v36;
    *(a0[2] as *mut u64) = 0x26;
    a0[2][8] = 0;
    __RNvXs4_NtNtCs82bWklYMk3w_3std4sync4mpmcINtB5_6SenderNtNtCs8hsSsqM5tuH_9delta_app10ipc_server14CommandMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBS_(&mut v23);
    if v51 == -1 {
      return;
    }
// label_1010b4a88:
    if v51 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),v51,1);
      return;
    }
    return;
  }
// label_1010b5410:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x26);
  (*(SoftwareBreakpoint(1,0x1010b5420) as *mut *const ()))(); // jump-as-call, return-dupe
  return;
// label_1010b469c:
  if v42 == 0 {
    if NEON_umaxv(CONCAT17(-(SUB161(v54._0_16_,7) == 0xff),CONCAT16(-(SUB161(v54._0_16_,6) == 0xff),CONCAT15(-(SUB161(v54._0_16_,5) == 0xff),CONCAT14(-(SUB161(v54._0_16_,4) == 0xff),CONCAT13(-(SUB161(v54._0_16_,3) == 0xff),CONCAT12(-(SUB161(v54._0_16_,2) == 0xff),CONCAT11(-(SUB161(v54._0_16_,1) == 0xff),-(SUB161(v54._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v47 += 8;
      v44 = v44 + v47 & v45;
      v54._0_8_ = *((v48 + v44) as *mut u64);
      v54._8_8_ = 0;
      v42 = CONCAT17(-((v54._0_8_ >> 0x38) as u8 == SUB161(v15._0_16_,7)),CONCAT16(-((v54._0_8_ >> 0x30) as u8 == SUB161(v15._0_16_,6)),CONCAT15(-((v54._0_8_ >> 0x28) as u8 == SUB161(v15._0_16_,5)),CONCAT14(-((v54._0_8_ >> 0x20) as u8 == SUB161(v15._0_16_,4)),CONCAT13(-((v54._0_8_ >> 0x18) as u8 == SUB161(v15._0_16_,3)),CONCAT12(-((v54._0_8_ >> 0x10) as u8 == SUB161(v15._0_16_,2)),CONCAT11(-((v54._0_8_ >> 8) as u8 == SUB161(v15._0_16_,1)),-(v54._0_8_ as u8 == SUB161(v15._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1010b469c */ panic!("kuna: unstructured goto to label_1010b469c");
    }
// label_1010b4920:
    v43 = &mut a1[4];
    v15._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v41 + 0x28,*(v43 as *mut u32),*((a1 as i64 + 0x24) as *mut u32));
    if SUB168(v15._0_16_,0) == 0 {
      /* kuna: unstructured goto to label_1010b5424 */ panic!("kuna: unstructured goto to label_1010b5424");
    }
    (**((SUB168(v15._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18);
    v6 = CONCAT44(v109,v18) as *mut u64;
    if CONCAT44(v110,v27) != 0x22a9e62a4aef519b || v6 != 0x24dcddb6fbfbadb6 as *mut u64 {
      /* kuna: unstructured goto to label_1010b5424 */ panic!("kuna: unstructured goto to label_1010b5424");
    }
    if *((SUB168(v15._0_16_,0) + 0x10) as *mut i64) == 2 {
      /* kuna: unstructured goto to label_1010b4a30 */ panic!("kuna: unstructured goto to label_1010b4a30");
    }
    if (a3 as u32 | a4 ^ 1 == 1 && (v51 != -1)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,1) as *mut u64;
      if v36 != core::ptr::null_mut__ {
        *v36 = dat_107bbe0e0;
        v36[1] = dat_107bbe0e8;
        *(&mut v36[2] as *mut [u8; 16]) = dat_107bbe0f0;
        v36[4] = dat_107bbe100;
        v36[5] = dat_107bbe108;
        v36[6] = dat_107bbe110;
        *a0 = dat_106fe7080;
        *(a0[1] as *mut u64) = 0x38;
        *(&mut a0[1][8] as *mut *mut u64) = v36;
        *(a0[2] as *mut u64) = 0x38;
        a0[2][8] = 3;
        __RNvXs4_NtNtCs82bWklYMk3w_3std4sync4mpmcINtB5_6SenderNtNtCs8hsSsqM5tuH_9delta_app10ipc_server14CommandMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBS_(&mut v23);
        /* kuna: unstructured goto to label_1010b4a88 */ panic!("kuna: unstructured goto to label_1010b4a88");
      }
      /* kuna: unstructured goto to label_1010b5448 */ panic!("kuna: unstructured goto to label_1010b5448");
    }
    if v51 == -1 {
      v15._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,*(&mut a1[4] as *mut u32),*((a1 as i64 + 0x24) as *mut u32));
      if (SUB168(v15._0_16_,0) == 0 || ((**((SUB168(v15._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18), CONCAT44(v110,v27) != 0x22a9e62a4aef519b || CONCAT44(v109,v18) != 0x24dcddb6fbfbadb6)) {
        /* kuna: unstructured goto to label_1010b5424 */ panic!("kuna: unstructured goto to label_1010b5424");
      }
      __RNvMs7_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB5_12CloudSession12current_user(v24,SUB168(v15._0_16_,0));
      if v62 == 0x2 {
        /* kuna: unstructured goto to label_1010b4b1c */ panic!("kuna: unstructured goto to label_1010b4b1c");
      }
      v112 = v58;
      v113 = v59;
      v114 = v60;
      v115 = v61;
      v117 = v63;
      v110 = SUB164(v24._0_16_,0xc);
      v27 = SUB164(v24._0_16_,8);
      v109 = SUB164(v24._0_16_,4);
      v18 = SUB164(v24._0_16_,0);
      v29 = SUB168(v57._0_16_,8);
      v111 = SUB168(v57._0_16_,0);
      v15._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,*(&mut a1[8] as *mut u32),*((a1 as i64 + 0x44) as *mut u32));
      v39 = SUB168(v15._0_16_,0);
      if v39 == core::ptr::null_mut__ {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::app::user_session::UserSession_,0x29,0x10956fe30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      (**((SUB168(v15._0_16_,8) + 0x18) as *mut *mut *const ()))(v19);
      if v19._8_8_ != -0x304ee355a2b5046e || v19._0_8_ != 0x7bb27d988caef5cb {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::app::user_session::UserSession_,0x29,0x10956fe30);
      }
      if *v39 & 1 == 0 {
        __RNvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB2_14Authentication20bind_current_account(a0,a1,v24,a7); // return-dupe
        __RNvXs4_NtNtCs82bWklYMk3w_3std4sync4mpmcINtB5_6SenderNtNtCs8hsSsqM5tuH_9delta_app10ipc_server14CommandMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBS_(&mut v23); // return-dupe
        return;
      }
      if *(&mut v39[6] as *mut i64) == CONCAT44(v110,v27) && *(&mut v39[4] as *mut i64) == CONCAT44(v109,v18) {
        if *(&mut v39[0x10] as *mut i64) == -1 {
          __RNvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB2_14Authentication20bind_current_account(a0,a1,v24,a7);
          __RNvXs4_NtNtCs82bWklYMk3w_3std4sync4mpmcINtB5_6SenderNtNtCs8hsSsqM5tuH_9delta_app10ipc_server14CommandMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBS_(&mut v23);
          return;
        }
        v50 = v19;
        __RNvNtNtCs8hsSsqM5tuH_9delta_app3app14authentication7account(v19,*(&mut a1[4] as *mut u32),*((a1 as i64 + 0x24) as *mut u32),*(&mut a1[8] as *mut u32),*((a1 as i64 + 0x44) as *mut u32),*a7);
        if v19._0_8_ != 1 {
          /* kuna: unstructured goto to label_1010b5378 */ panic!("kuna: unstructured goto to label_1010b5378");
        }
        v64 = v128;
        v65 = v129;
        v66 = v130;
        v67 = v131;
        v68 = v132;
        v46 = 0xffffffffffffffff;
        v37 = v19._8_8_;
        /* kuna: unstructured goto to label_1010b53a0 */ panic!("kuna: unstructured goto to label_1010b53a0");
      }
      __RNvNtNtCs8hsSsqM5tuH_9delta_app3app14authentication16account_conflict(&mut (*a0)[8]);
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      /* kuna: unstructured goto to label_1010b53b4 */ panic!("kuna: unstructured goto to label_1010b53b4");
    }
// label_1010b4b1c:
    v42 = a1[3];
    while 0x10 <= v42 {
      v3 = a1[2];
      v44 = v3 + 1;
      v45 = 0;
      if *a1 <= v44 {
        v45 = *a1;
      }
      a1[2] = v44 - v45;
      a1[3] = v42 - 1;
      memcpy(&mut v18,(a1[1] + v3 * 0x120) as *mut (),0x120);
      if CONCAT44(v109,v18) != 2 {
        if v29 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v112,v29,1);
        }
        if v114 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v115,v114,1);
        }
        v38 = v25;
        if v25 != core::ptr::null_mut__ {
          *((v25 as i64 + 0x42) as *mut u8) = 1;
          LOAcquire();
          v1 = *(&mut v25[4] as *mut u8);
          *(&mut v25[4] as *mut u8) = 0x1;
          LORelease();
          if v1 == b'\0' {
            v41 = v25[2];
            v25[2] = 0;
            *(&mut v25[4] as *mut u8) = v52;
            if v41 != 0 {
              (**((v41 + 8) as *mut *mut *const ()))(v25[3]);
            }
          }
          LOAcquire();
          v1 = *(&mut v38[7] as *mut u8);
          *(&mut v38[7] as *mut u8) = 0x1;
          LORelease();
          if v1 == b'\0' {
            v41 = v38[5];
            v38[5] = 0;
            if v41 != 0 {
              (**((v41 + 0x18) as *mut *mut *const ()))(v38[6]);
            }
            *(&mut v38[7] as *mut u8) = v52;
          }
          v41 = *v25;
          *v25 = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InneruEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&mut v25);
          }
        }
        if v26 != -2 {
          if v26 != -1 { // branch-flip
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs8hsSsqM5tuH_9delta_app(&mut v26);
          }
          else {
            v42 = v28[0] ^ 0x8000000000000000;
            if 0 <= (v28[0] as i64) {
              v42 = 6;
            }
            if 8 <= v42 { // branch-flip
              v41 = 8;
            }
            else {
              if 1 << (v42 & 0x3f) & 0xb3 != 0 {
                /* kuna: unstructured goto to label_1010b4ca4 */ panic!("kuna: unstructured goto to label_1010b4ca4");
              }
              v41 = 8;
              if v42 == 6 {
                if v28[0] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[1],v28[0],1);
                }
                v41 = 0x18;
              }
            }
            if *((v28 as i64 + v41) as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v28 as i64 + v41 + 8) as *mut u64),*((v28 as i64 + v41) as *mut i64),1);
            }
          }
        }
// label_1010b4ca4:
        if CONCAT44(v109,v18) != 0 {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB2A_6option6OptionNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtNtB1X_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEENtNtNtB2A_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v27);
          v38 = CONCAT44(v110,v27) as *mut i64;
          if v38 != core::ptr::null_mut__ {
            v41 = *v38;
            *v38 = v41 + -1;
            LORelease();
            if v41 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtB7_6string6StringEEE9drop_slowCs8hsSsqM5tuH_9delta_app(&mut v27);
            }
          }
        }
        if v119 != 0 {
          v41 = v119;
          v38 = v118;
          loop {
            v47 = *v38;
            *((v47 + 0xe0) as *mut u8) = 1;
            LOAcquire();
            v1 = *((v47 + 0xc0) as *mut u8);
            *((v47 + 0xc0) as *mut u8) = 0x1;
            LORelease();
            if v1 == b'\0' {
              v48 = *((v47 + 0xb0) as *mut i64);
              *((v47 + 0xb0) as *mut u64) = 0;
              *((v47 + 0xc0) as *mut u8) = v52;
              if v48 != 0 {
                (**((v48 + 8) as *mut *mut *const ()))(*((v47 + 0xb8) as *mut u64));
              }
            }
            LOAcquire();
            v1 = *((v47 + 0xd8) as *mut u8);
            *((v47 + 0xd8) as *mut u8) = 0x1;
            LORelease();
            if v1 != b'\0' { // branch-flip
              v47 = *(*v38 as *mut i64);
              *(*v38 as *mut i64) = v47 + -1;
              LORelease();
            }
            else {
              v48 = *((v47 + 200) as *mut i64);
              *((v47 + 200) as *mut u64) = 0;
              if v48 != 0 {
                (**((v48 + 0x18) as *mut *mut *const ()))(*((v47 + 0xd0) as *mut u64));
              }
              *((v47 + 0xd8) as *mut u8) = v52;
              v47 = *(*v38 as *mut i64);
              *(*v38 as *mut i64) = v47 + -1;
              LORelease();
            }
            if v47 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultNtCslVgUnQAawMN_9delta_ipc9IpcResultNtB28_15IpcCommandErrorEEE9drop_slowCs8hsSsqM5tuH_9delta_app(v38);
            }
            v38 = &mut v38[1];
            v41 -= 1;
            if !(v41 != 0) {
              break;
            }
          }
        }
        if v117 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v118,v117 << 3,8);
        }
      }
      v42 = a1[3];
    }
    __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&mut v18);
    __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCsghpBqRFaYSg_4uuid4UuidNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(&mut v20,&mut v18);
    __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v18);
    __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive8datetimeNtB2_13NaiveDateTime18checked_add_signed(v19,&mut v18,900,0);
    if v19._0_4_ == 0 {
      /* kuna: unstructured goto to label_1010b5454 */ panic!("kuna: unstructured goto to label_1010b5454");
    }
    v18 = v19._0_4_;
    v27 = SUB164(v19._0_16_,8);
    v109 = SUB164(v19._0_16_,4);
    __RNvMNtCs77YXHQgQ0SS_6chrono8datetimeINtB2_8DateTimeNtNtNtB4_6offset3utc3UtcE10to_rfc3339Cs8hsSsqM5tuH_9delta_app(&mut v22,&mut v18);
    v17[0] = 1;
    v16._8_8_ = 0;
    v16._0_8_ = v19._8_8_;
    v19._0_16_ = v16._0_16_ << 0x40;
    v109 = ((v17 as u64) >> 0x20) as u32;
    v18 = v17 as i32;
    v110 = ((v43 as u64) >> 0x20) as u32;
    v27 = SUB84(v43,0);
    v111 = v19;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,v43,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x26,&mut v18,0x109578138);
    if v19._0_4_ & 1 != 0 {
      v46 = v19._8_8_;
      v15._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel7oneshot7channeluECs8hsSsqM5tuH_9delta_app();
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,&mut v20);
      v114 = v22;
      v115 = v124;
      v123 = 0;
      v109 = 0;
      v18 = 0;
      v116 = v125;
      v117 = 0;
      v122 = v46;
      v118 = 0x8 as *mut i64;
      v26 = SUB168(dat_107bba600,8);
      v119 = SUB168(dat_107bba600,0);
      v25 = SUB168(v15._0_16_,0);
      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtNtCs8hsSsqM5tuH_9delta_app3app14authentication5LoginE13push_back_mutB1b_(a1,&mut v18);
      if (a4 & 1 != 0 || (v51 != -1)) {
        v47 = a7[1];
        v54._0_16_ = *(&mut a7[3] as *mut [u8; 16]);
        v110 = SUB164(v54._0_16_,0xc);
        v27 = SUB164(v54._0_16_,8);
        v109 = SUB164(v54._0_16_,4);
        v18 = SUB164(v54._0_16_,0);
        v41 = a7[2];
        if (v41 != -1 && (v48 = *((v41 + 8) as *mut i64), *((v41 + 8) as *mut i64) = v48 + 1, v48 < 0)) {
          (*(SoftwareBreakpoint(1,0x1010b5420) as *mut *const ()))();
          return;
        }
        v86._0_16_ = v54._0_16_;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,&mut v20);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8to_async(&mut v30,*a7);
        v88 = v111;
        v76 = v92;
        v77 = v93;
        v78 = v94;
        v79 = v95;
        v80 = v96;
        v81 = v97;
        v82 = v98;
        v83 = v99;
        v73 = v89;
        v74 = v90;
        v75._0_16_ = v91._0_16_;
        v7._4_4_ = v109;
        v7._0_4_ = v18;
        v7._8_4_ = v27;
        v7._12_4_ = v110;
        v71 = v111;
        v72 = v30;
        v84 = v47;
        v85 = v41;
        v87._0_16_ = v7._0_16_;
        if v51 == -1 {
          /* kuna: unstructured goto to label_1010b5014 */ panic!("kuna: unstructured goto to label_1010b5014");
        }
        v17._0_16_ = *a2;
        v31._0_16_ = a2[1];
        v19._0_16_ = *a2;
        v129 = &mut v31[8];
        v128 = *(a2[1] as *mut *mut i32);
        v109 = 0xffffffff;
        v18 = -3;
        v21 = v19;
        v126 = v43;
        v127 = &mut v18;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,v43,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x26,&mut v21,0x1095780c0);
        v51 = CONCAT44(v109,v18);
        if v51 == -3 {
          /* kuna: unstructured goto to label_1010b53f8 */ panic!("kuna: unstructured goto to label_1010b53f8");
        }
        memcpy(v32,(&mut v18 as u64 | 8) as *mut (),0x178);
        if 1 <= (v19._0_8_ as i64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19._8_8_,v19._0_8_,1);
        }
      }
      else {
        v7._0_8_ = 0xfffffffffffffffe;
// label_1010b5014:
        v54._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel7oneshot7channelNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app();
        v37 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCshxvaOLs88l5_5alloc6string6StringEE3newCs8hsSsqM5tuH_9delta_app(SUB168(v54._0_16_,8));
        if a1[3] == 0 {
          /* kuna: unstructured goto to label_1010b5404 */ panic!("kuna: unstructured goto to label_1010b5404");
        }
        v44 = (a1[3] + a1[2]) - 1;
        v42 = 0;
        if *a1 <= v44 {
          v42 = *a1;
        }
        v36 = (a1[1] + (v44 - v42) * 0x120) as *mut u64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared6SharedINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCshxvaOLs88l5_5alloc6string6StringEEEECs8hsSsqM5tuH_9delta_app(v36);
        *v36 = 1;
        v36[1] = v37;
        v36[2] = 0xffffffffffffffff;
        v17._0_8_ = SUB168(v54._0_16_,0);
        v109 = 0xffffffff;
        v18 = -3;
        v19._8_8_ = v43 as u64;
        v19._0_8_ = v17 as u64;
        v128 = &mut v18;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,v43,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x26,v19,0x1095780e8);
        v51 = CONCAT44(v109,v18);
        if v51 == -3 {
          /* kuna: unstructured goto to label_1010b53f8 */ panic!("kuna: unstructured goto to label_1010b53f8");
        }
        memcpy(v32,(&mut v18 as u64 | 8) as *mut (),0x178);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNCNvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB12_14Authentication5logins5_0EEB16_(v17);
      }
      __RINvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB3_14Authentication15subscribe_loginINtNtCs8Mbv00yxnRz_4core6option6OptionINtCs2RRrqaQkyMN_9gpui_util8DeferredNCNvB2_5logins3_0EEEB7_(a0,a1,a1[3] - 1,a3,a4,a5,a6,v7,a7);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v43);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a1[8]);
      v100 = v20;
      v101 = v69;
      v102 = v70;
      v47 = a7[1];
      v54._0_16_ = *(&mut a7[3] as *mut [u8; 16]);
      v110 = SUB164(v54._0_16_,0xc);
      v27 = SUB164(v54._0_16_,8);
      v109 = SUB164(v54._0_16_,4);
      v18 = SUB164(v54._0_16_,0);
      v41 = a7[2];
      if (v41 == -1 || (v48 = *((v41 + 8) as *mut i64), *((v41 + 8) as *mut i64) = v48 + 1, 0 <= v48)) {
        v49 = *a7;
        v19._0_16_ = v54._0_16_;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v18,v49,0x10957c5b0);
        v48 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x10,0x1080);
        *((v48 + 0xe00) as *mut i64) = v47;
        *((v48 + 0xe08) as *mut i64) = v41;
        *((v48 + 0xe10) as *mut u64) = v19._0_8_;
        *((v48 + 0xe18) as *mut u64) = v19._8_8_;
        *((v48 + 0xe20) as *mut i64) = v51;
        memcpy((v48 + 0xe28) as *mut (),v32,0x178);
        *((v48 + 4000) as *mut u64) = v33;
        *((v48 + 0xfa8) as *mut u64) = v106;
        *((v48 + 0xfb0) as *mut u64) = v107;
        *((v48 + 0xfb8) as *mut u64) = v108;
        *((v48 + 0xfc0) as *mut u64) = v34;
        *((v48 + 0xfc8) as *mut u64) = v103;
        *((v48 + 0xfd0) as *mut u64) = v104;
        *((v48 + 0xfd8) as *mut u64) = v105;
        *((v48 + 0xfe0) as *mut u64) = v46;
        *((v48 + 0xfe8) as *mut i64) = SUB168(v15._0_16_,8);
        *((v48 + 0xff0) as *mut u64) = v100;
        *((v48 + 0xff8) as *mut u64) = v101;
        *((v48 + 0x1000) as *mut u64) = v102;
        v10._8_8_ = v115;
        v10._0_8_ = v114;
        *((v48 + 0x1030) as *mut u64) = v112;
        *((v48 + 0x1038) as *mut u64) = v113;
        *((v48 + 0x1020) as *mut *mut u8) = v111;
        *((v48 + 0x1028) as *mut i64) = v29;
        *((v48 + 0x1010) as *mut u64) = CONCAT44(v109,v18);
        *((v48 + 0x1018) as *mut u64) = CONCAT44(v110,v27);
        v11._8_8_ = v117;
        v11._0_8_ = v116;
        v12._8_8_ = v119;
        v12._0_8_ = v118 as u64;
        *((v48 + 0x1070) as *mut i64) = v26;
        *((v48 + 0x1060) as *mut [u8; 16]) = v12._0_16_;
        *((v48 + 0x1050) as *mut [u8; 16]) = v11._0_16_;
        *((v48 + 0x1040) as *mut [u8; 16]) = v10._0_16_;
        *((v48 + 0x1078) as *mut u8) = 0;
        v38 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x10) as *mut i64;
        *v38 = v48;
        v38[1] = 0x1095701a0;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v18,v49 + 0x298,v38,0x10956fb98,0x10957c5b0);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&mut v18);
        return;
      }
      (*(SoftwareBreakpoint(1,0x1010b5420) as *mut *const ()))();
      return;
    }
// label_1010b53f8:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109577ae0);
// label_1010b5404:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10957c598);
    /* kuna: unstructured goto to label_1010b5410 */ panic!("kuna: unstructured goto to label_1010b5410");
  }
  v3 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
  v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
  v49 = v48 + (v44 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v45) * -0x20;
  if *((v49 + -0x18) as *mut i64) == -0x868c531dfcc938d && *((v49 + -0x20) as *mut i64) == 0x52349c4c779c2db2 {
    (**((*((v49 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v18,*((v49 + -0x10) as *mut u64));
    v6 = CONCAT44(v109,v18) as *mut u64;
    if CONCAT44(v110,v27) == -0x868c531dfcc938d && v6 == 0x52349c4c779c2db2 as *mut u64 {
      /* kuna: unstructured goto to label_1010b4a30 */ panic!("kuna: unstructured goto to label_1010b4a30");
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
    /* kuna: unstructured goto to label_1010b53f8 */ panic!("kuna: unstructured goto to label_1010b53f8");
  }
  v42 = v42 - 1 & v42;
  /* kuna: unstructured goto to label_1010b469c */ panic!("kuna: unstructured goto to label_1010b469c");
  loop {
    v44 = v42 + 0x120;
    v15._0_16_ = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNvNtNtNtNtBb_4iter6traits8iterator8Iterator8position5checkRNtNtNtCs8hsSsqM5tuH_9delta_app3app14authentication5LoginNCNvMB1S_NtB1S_14Authentication5login0E0INtB7_5FnMutTuB1P_EE8call_mutB1W_(v19,v42);
    v45 = SUB168(v15._0_16_,8);
    v6 = CONCAT44(v109,v18) as *mut u64;
    v50 = &mut v50[-0x120];
    v42 = v44;
    if SUB168(v15._0_16_,0) == 1 {
      break;
    }
// label_1010b4474:
    v109 = ((v6 as u64) >> 0x20) as u32;
    v18 = v6 as i32;
    if v50 == core::ptr::null_mut__ {
      v2 = *(&mut a1[0xe] as *mut u8);
      a3 &= 0xffffffff;
      /* kuna: unstructured goto to label_1010b43a8 */ panic!("kuna: unstructured goto to label_1010b43a8");
    }
  }
// label_1010b4498:
  v20 = a5;
  v69 = a6;
  if a1[3] <= v45 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Out_of_bounds_accessThe_application_stopped_serving_the_login__,0x14,0x10956fb00);
// label_1010b5378:
    v64 = *(&mut v50[8] as *mut *mut i32);
    v65 = *(&mut v50[0x10] as *mut *mut u8);
    v66 = *(&mut v50[0x18] as *mut u64);
    v67 = *(&mut v50[0x20] as *mut u64);
    v68 = *(&mut v50[0x28] as *mut u64);
    v46 = 0x8000000000000009;
    v37 = 0x8000000000000000;
// label_1010b53a0:
    *(*a0 as *mut u64) = v46;
    *(&mut (*a0)[8] as *mut u64) = v37;
    v5._8_8_ = v65 as u64;
    v5._0_8_ = v64 as u64;
    a0[1] = v5._0_16_;
    *(a0[2] as *mut u64) = v66;
    *(&mut a0[2][8] as *mut u64) = v67;
    *(a0[3] as *mut u64) = v68;
    *(&mut a0[3][8] as *mut u64) = v132;
// label_1010b53b4:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread4user4UserECs8hsSsqM5tuH_9delta_app(&mut v18);
    __RNvXs4_NtNtCs82bWklYMk3w_3std4sync4mpmcINtB5_6SenderNtNtCs8hsSsqM5tuH_9delta_app10ipc_server14CommandMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBS_(&mut v23);
    return;
  }
  v42 = 0;
  if *a1 <= a1[2] + v45 {
    v42 = *a1;
  }
  v38 = (a1[1] + ((a1[2] + v45) - v42) * 0x120) as *mut i64;
  __RINvNtNtCs8hsSsqM5tuH_9delta_app3app14authentication18completion_channeluEB6_(&mut v18,a7,_The_application_stopped_serving_the_login__,0x2a);
  *(a0[6] as *mut u64) = v28[0];
  *(&mut a0[6][8] as *mut u64) = v28[1];
  *(a0[7] as *mut u64) = v28[2];
  *(&mut a0[7][8] as *mut u64) = v28[3];
  *(a0[8] as *mut u64) = v28[4];
  *(&mut a0[8][8] as *mut u64) = v120;
  v46 = CONCAT44(v109,v18);
  *(a0[9] as *mut u64) = v121;
  *(a0[2] as *mut u64) = v113;
  *(&mut a0[2][8] as *mut i64) = v114;
  *(a0[3] as *mut u64) = v115;
  *(&mut a0[3][8] as *mut u64) = v116;
  *(a0[4] as *mut i64) = v117;
  *(&mut a0[4][8] as *mut *mut i64) = v118;
  *(a0[5] as *mut i64) = v119;
  *(&mut a0[5][8] as *mut i64) = v26;
  v8._4_4_ = v110;
  v8._0_4_ = v27;
  v8._8_8_ = v111 as u64;
  v9._8_8_ = v112;
  v9._0_8_ = v29;
  *a0 = v8._0_16_;
  a0[1] = v9._0_16_;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtCslVgUnQAawMN_9delta_ipc9IpcResultNtB28_15IpcCommandErrorEEE6retainNCINvMNtNtCs8hsSsqM5tuH_9delta_app3app14authenticationNtB3j_14Authentication15subscribe_loginuE0EB3n_(&mut v38[9]);
  v51 = v38[0xb];
  if v51 == v38[9] {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs6bkl8SmslFi_7open_ai9responses17ContextManagementE8grow_oneCs8hsSsqM5tuH_9delta_app(&mut v38[9]);
  }
  *((v38[10] + v51 * 8) as *mut u64) = v46;
  v38[0xb] = v51 + 1;
  if *v38 != 1 {
    __RNvXs4_NtNtCs82bWklYMk3w_3std4sync4mpmcINtB5_6SenderNtNtCs8hsSsqM5tuH_9delta_app10ipc_server14CommandMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBS_(&mut v20);
    return;
  }
  v40 = v38[1] as *mut i64;
  if v40 != core::ptr::null_mut__ { // branch-flip
    v51 = *v40;
    *v40 = v51 + 1;
    if v51 < 0 {
      (*(SoftwareBreakpoint(1,0x1010b5420) as *mut *const ()))();
      return;
    }
    v40 = v38[1] as *mut i64;
  }
  else {
    v40 = core::ptr::null_mut__;
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut v38[3]);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v22,&mut v38[6]);
  v36 = v38[0x21] as *mut u64;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,&mut a1[4]);
  v41 = a7[1];
  v51 = a7[2];
  if (v51 != -1 && (v47 = *((v51 + 8) as *mut i64), *((v51 + 8) as *mut i64) = v47 + 1, v47 < 0)) {
    (*(SoftwareBreakpoint(1,0x1010b5420) as *mut *const ()))();
    return;
  }
  v47 = *a7;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v19,v47,0x10956fb18);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x558,8) as *mut u64;
  if v35 != core::ptr::null_mut__ { // branch-flip
    v35[2] = v21 as u64;
    v35[3] = v126 as u64;
    v35[5] = v22;
    v35[6] = v124;
    v46 = *(&mut a0[6][8] as *mut u64);
    v37 = *(a0[7] as *mut u64);
    v53 = *(&mut a0[7][8] as *mut u64);
    v35[0x14] = *(a0[6] as *mut u64);
    v35[0x15] = v46;
    v35[0x16] = v37;
    v35[0x17] = v53;
    v46 = *(&mut a0[8][8] as *mut u64);
    v35[0x18] = *(a0[8] as *mut u64);
    v35[0x19] = v46;
    v46 = *(&mut a0[2][8] as *mut u64);
    v37 = *(a0[3] as *mut u64);
    v53 = *(&mut a0[3][8] as *mut u64);
    v35[0xc] = *(a0[2] as *mut u64);
    v35[0xd] = v46;
    v35[0xe] = v37;
    v35[0xf] = v53;
    v46 = *(&mut a0[4][8] as *mut u64);
    v37 = *(a0[5] as *mut u64);
    v53 = *(&mut a0[5][8] as *mut u64);
    v35[0x10] = *(a0[4] as *mut u64);
    v35[0x11] = v46;
    v35[0x12] = v37;
    v35[0x13] = v53;
    v46 = *(&mut (*a0)[8] as *mut u64);
    v37 = *(a0[1] as *mut u64);
    v53 = *(&mut a0[1][8] as *mut u64);
    v35[8] = *(*a0 as *mut u64);
    v35[9] = v46;
    v35[10] = v37;
    v35[0xb] = v53;
    v35[0x1b] = v17._0_8_;
    v35[0x1c] = v17._8_8_;
    *v35 = a5;
    v35[1] = a6;
    v35[4] = v127 as u64;
    v35[7] = v125;
    v35[0x1a] = *(a0[9] as *mut u64);
    v35[0x1d] = v31._0_8_;
    v35[0x1e] = v31._8_8_;
    v35[0x1f] = v40 as u64;
    v35[0x20] = 0xffffffffffffffff;
    v35[0x21] = v36 as u64;
    *(&mut v35[0x22] as *mut u8) = a3 as u8;
    *((v35 as i64 + 0x111) as *mut u8) = a4 as u8;
    v35[0x23] = v41;
    v35[0x24] = v51;
    v51 = a7[4];
    v35[0x25] = a7[3];
    v35[0x26] = v51;
    v35[0x27] = v19._0_8_;
    v35[0x28] = v19._8_8_;
    v35[0x29] = v128 as u64;
    v35[0x2a] = v129 as u64;
    v35[0x33] = v138;
    v35[0x2f] = v134;
    v35[0x30] = v135;
    v35[0x31] = v136;
    v35[0x32] = v137;
    v13._8_8_ = v131;
    v13._0_8_ = v130;
    v14._8_8_ = v133;
    v14._0_8_ = v132;
    *(&mut v35[0x2b] as *mut [u8; 16]) = v13._0_16_;
    *(&mut v35[0x2d] as *mut [u8; 16]) = v14._0_16_;
    *(&mut v35[0xaa] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v38 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010b53d4 */ panic!("kuna: unstructured goto to label_1010b53d4");
    }
    *v38 = v35 as i64;
    v38[1] = 0x109570140;
    v15._0_16_ = *((v47 + 0x2a8) as *mut [u8; 16]);
    v40 = SUB168(v15._0_16_,0);
    v51 = *v40;
    *v40 = v51 + 1;
    if v51 < 0 {
      (*(SoftwareBreakpoint(1,0x1010b5420) as *mut *const ()))();
      return;
    }
    v55 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe8,8) as *mut u64;
    if v36 == core::ptr::null_mut__ {
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort();
// label_1010b5424:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x26,0x10956fe30);
// label_1010b5448:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x38);
// label_1010b5454:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107bbe118,0x21,0x10957c580);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::app::user_session::UserSession_,0x29,0x10956fe30);
    }
    *v36 = s_109524f08 as u64;
    v36[1] = 0x111;
    v36[2] = 0;
    *(&mut v36[4] as *mut u8) = 0;
    v36[5] = 0x10956fb18;
    v36[6] = SUB128(v55,0);
    *(&mut v36[7] as *mut i32) = SUB124(v55,8);
    *(&mut v36[8] as *mut [u8; 16]) = v15._0_16_;
    v35 = (*dat_1099fced8)() as *mut u64;
    v40 = v38;
    if *(&mut v35[1] as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_1010b48ec */ panic!("kuna: unstructured goto to label_1010b48ec");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x558);
// label_1010b53d4:
    v35 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10) as *mut u64;
  }
  v35 = __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECs8hsSsqM5tuH_9delta_app(v35,0) as *mut u64;
// label_1010b48ec:
  v36[10] = *v35;
  v36[0xb] = v40 as u64;
  v36[0xc] = 0x1095700e0;
  v36[0xd] = 0x10956fb18;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v36,0);
  *(*a0 as *mut u64) = 0x800000000000000d;
  *(&mut (*a0)[8] as *mut *mut u64) = v36;
  return;
}