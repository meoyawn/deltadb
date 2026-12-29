// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::about::open_about_window
// Address: 0x100f1fe60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app5about17open_about_window(mut a0: *mut ()) // return-dupe x4
{
  let mut v1: *mut *const (); // x9
  let mut v2: *mut *const (); // x12
  let mut v3: *mut u32; // x8
  let mut v4: u8; // w8
  let mut v5: u64; // tmp
  let mut v6: [u8; 8]; // q0 | stack - 0x25ac | stack - 0x25b0 | stack - 0x6d20 | w8
  let mut v7: [u8; 16]; // q0 | stack - 0x2588 | stack - 0x258c | stack - 0x2590
  let mut v8: [u8; 16]; // q0 | stack - 0x2570 | stack - 0xf4 | stack - 0xf8
  let mut v9: [u8; 16]; // stack - 0x6d1c | x1:x0
  let mut v10: *mut [u8; 16]; // tmp
  let mut v11: u32; // stack - 0x17c | stack - 0x180 | stack - 0x25ac | stack - 0x25b0 | w1 | w20 | w21 | w8
  let mut v12: u64; // stack - 0x4868 | stack - 0x4870 | stack - 0x6b08 | x0 | x22
  let mut v13: *const (); // stack - 0x6b10
  let mut v14: [u64; 2]; // stack - 0x6c08
  let mut v15: [u8; 24]; // stack - 0x6bc8
  let mut v16: [u8; 20]; // stack - 0x6b34
  let mut v17: [u8; 32]; // stack - 0x310
  let mut v18: [u8; 16]; // q1 | stack - 0x1a0 | stack - 0x2590
  let mut v19: [u8; 8]; // d8 | stack - 0x1c0 | stack - 0x2590
  let mut v20: u32; // stack - 0x180 | stack - 0x25b0 | w1 | w22 | w8
  let mut v21: u64; // stack - 0x160
  let mut v22: *mut u64; // d0 | stack - 0x2f0 | x8
  let mut v23: u64; // d0 | stack - 0x128
  let mut v24: u64; // stack - 0x150
  let mut v25: u64; // d0 | stack - 0x110
  let mut v26: *mut (); // stack - 0x1c8 | x0 | x19
  let mut v27: u32; // stack - 0xf8
  let mut v28: u64; // d0 | stack - 0xd8
  let mut v29: u64; // d0 | stack - 0xb8
  let mut v30: *mut u64; // stack - 0x78 | stack - 0x88 | x22
  let mut v31: u32; // stack - 0x25d0 | w1
  let mut v32: *mut [u8; 16]; // q0 | q1 | stack - 0x25a8 | x0 | x20 | x22 | x8 | x9
  let mut v33: [*mut i64; 2]; // stack - 0x6cb0 | x8
  let mut v34: bool; // tmpzr | w23 | zr
  let mut v35: u64; // x0 | x20
  let mut v36: *mut (); // x0 | x20
  let mut v37: *mut u64; // stack - 0x2540 | x0 | x8 | x9
  let mut v38: u64; // x0 | x12
  let mut v39: i64; // stack - 0x1b8 | tmp_ldxn | x1 | x22 | x27 | x8
  let mut v40: *mut [u8; 16]; // stack - 0x2598 | stack - 0x25a8 | x0 | x20 | x8
  let mut v41: *mut *const (); // x12 | x9
  let mut v42: u64; // x9
  let mut v43: i64; // tmp_ldxn | x10 | x8
  let mut v44: u64; // x11
  let mut v45: i64; // x13
  let mut v46: u32; // stack - 0x17c | stack - 0x25ac | w10 | w20 | w23
  let mut v47: *mut [u8; 16]; // stack - 0x6d18 | x0 | x20 | x8
  let mut v48: u32; // stack - 0x25b0 | w21
  let mut v49: *mut u64; // x21
  let mut v50: *mut u64; // x0 | x22
  let mut v51: *mut u64; // stack - 0x78 | stack - 0x88 | x0 | x22
  let mut v52: *mut (); // x23
  let mut v53: [u8; 16]; // d1 | q0 | q1 | q3 | ram 0x10780c310 | stack - 0x2598 | stack - 0x25a8 | stack - 0x6d30 | x1:x0
  let mut v54: *mut [u8; 16]; // stack - 0x6d18 | x0
  let mut v55: i64; // d1 | stack - 0x25a0 | stack - 0x6d10
  let mut v56: *mut [u8; 16]; // q1 | stack - 0x2598 | stack - 0x6d08
  let mut v57: u64; // stack - 0x6cf8
  let mut v58: u64; // stack - 0x6ce8
  let mut v59: u64; // q0 | stack - 0x6ce0
  let mut v60: u64; // stack - 0x6cd8 | x11
  let mut v61: u64; // stack - 0x6cd0
  let mut v62: u64; // q0 | stack - 0x6cc8
  let mut v63: u64; // stack - 0x6cc0 | x11
  let mut v64: u8; // stack - 0x6cb8 | w8
  let mut v65: i32; // stack - 0x6ca0 | w8
  let mut v66: u8; // stack - 0x6c94
  let mut v67: u64; // stack - 0x6c90
  let mut v68: u32; // stack - 0x6c88
  let mut v69: u8; // stack - 0x6c3a
  let mut v70: u64; // stack - 0x6c38
  let mut v71: u32; // stack - 0x6c30
  let mut v72: u32; // stack - 0x6c2c
  let mut v73: u32; // stack - 0x6c28 | w8
  let mut v74: u32; // stack - 0x6c24
  let mut v75: u64; // d0 | ram 0x107811c20 | stack - 0x6c10
  let mut v76: u64; // stack - 0x6bf8
  let mut v77: u64; // q0 | stack - 0x6bf0 | stack - 0x6ce0
  let mut v78: u64; // stack - 0x6be8 | stack - 0x6cd8 | x11
  let mut v79: u64; // stack - 0x6be0
  let mut v80: u64; // q0 | stack - 0x6bd8 | stack - 0x6cc8
  let mut v81: u64; // stack - 0x6bd0 | stack - 0x6cc0 | x11
  let mut v82: u32; // stack - 0x6bb0
  let mut v83: u64; // d0 | stack - 0x6bac
  let mut v84: u8; // stack - 0x6ba4
  let mut v85: u64; // stack - 0x6ba0
  let mut v86: u32; // stack - 0x6b98
  let mut v87: u8; // stack - 0x6b4a
  let mut v88: u64; // stack - 0x6b48
  let mut v89: i64; // stack - 0x6b40 | x8
  let mut v90: u32; // stack - 0x6b38 | stack - 0x6c28 | w8
  let mut v91: u64; // d0 | ram 0x107811df0 | stack - 0x6b20
  let mut v92: *mut u8; // stack - 0x6b18 | x8
  let mut v93: [u8; 7]; // stack - 0x6b0f
  let mut v94: u64; // stack - 0x6b08 | x22
  let mut v95: u64; // stack - 0x6070
  let mut v96: u64; // stack - 0x4868 | stack - 0x4870 | x0
  let mut v97: [u8; 16]; // q0 | stack - 0x25b0 | stack - 0x2e50
  let mut v98: [u8; 16]; // q1 | stack - 0x25a0 | stack - 0x2e40
  let mut v99: u64; // stack - 0x2590 | stack - 0x2e30 | x8
  let mut v100: [u8; 16]; // stack - 0x2d30
  let mut v101: *mut [u8; 16]; // q0 | stack - 0x2d28
  let mut v102: [u8; 16]; // d1 | q1 | stack - 0x25c0 | stack - 0x2d20
  let mut v103: *mut *const (); // d0 | stack - 0x2590 | stack - 0x2d10
  let mut v104: i64; // q0 | stack - 0x2d08
  let mut v105: u64; // stack - 0x2580 | stack - 0x2d00 | x8
  let mut v106: u32; // stack - 0x25cc | w2
  let mut v107: [u8; 16]; // q1 | stack - 0x25c0
  let mut v108: i64; // d1 | d2 | stack - 0x170 | stack - 0x25a0 | stack - 0x2d20 | x8
  let mut v109: *mut [u8; 16]; // d0 | q1 | q2 | stack - 0x168 | stack - 0x2598 | stack - 0x25a8
  let mut v110: u32; // stack - 0x2590
  let mut v111: u32; // stack - 0x258c
  let mut v112: i64; // q0 | stack - 0x1b8 | stack - 0x2588 | stack - 0x2d08 | x27
  let mut v113: [u8; 16]; // q0 | q1 | q2 | stack - 0x190 | stack - 0x1b0 | stack - 0x2580 | stack - 0x2d00 | x8
  let mut v114: [u8; 16]; // q1 | stack - 0x2560 | stack - 0xe8
  let mut v115: u8; // stack - 0x2550
  let mut v116: *mut u64; // stack - 0x2540 | x0
  let mut v117: u64; // d0 | stack - 0x128 | stack - 0x2538
  let mut v118: u64; // q0 | stack - 0x120 | stack - 0x2530
  let mut v119: u64; // stack - 0x118 | stack - 0x2528 | x8
  let mut v120: u64; // d0 | stack - 0x110 | stack - 0x2520
  let mut v121: u64; // q0 | stack - 0x108 | stack - 0x2518
  let mut v122: u64; // stack - 0x100 | stack - 0x2510 | x8
  let mut v123: u64; // d0 | stack - 0x2508 | stack - 0xd8
  let mut v124: u64; // q0 | stack - 0x2500 | stack - 0xd0
  let mut v125: u64; // d1 | stack - 0x24f8 | stack - 0xc8
  let mut v126: u64; // q1 | stack - 0x24f0 | stack - 0xc0
  let mut v127: u64; // d0 | stack - 0x24e8 | stack - 0xb8
  let mut v128: u64; // q0 | stack - 0x24e0 | stack - 0xb0
  let mut v129: u64; // d1 | stack - 0x24d8 | stack - 0xa8
  let mut v130: u64; // q1 | stack - 0x24d0 | stack - 0xa0
  let mut v131: u64; // d0 | stack - 0x24c8 | stack - 0x98
  let mut v132: u64; // q0 | stack - 0x24c0 | stack - 0x90
  let mut v133: *mut u64; // d0 | stack - 0x24b8 | stack - 0x2f0
  let mut v134: *mut *const (); // q0 | stack - 0x24b0 | stack - 0x2e8
  let mut v135: u64; // d1 | stack - 0x24a8 | stack - 0x2e0
  let mut v136: u64; // q1 | stack - 0x24a0 | stack - 0x2d8
  let mut v137: [u8; 16]; // q2 | stack - 0x2498 | stack - 0x2d0
  let mut v138: *mut *const (); // q0 | stack - 0x2e8 | x9
  let mut v139: u64; // d1 | stack - 0x2e0
  let mut v140: u64; // q1 | stack - 0x2d8
  let mut v141: [u8; 16]; // q2 | stack - 0x2d0
  let mut v142: i64; // stack - 0x1b8 | x0 | x27
  let mut v143: [u8; 16]; // q0 | stack - 0x1b0
  let mut v144: [u8; 16]; // q2 | stack - 0x190
  let mut v145: u32; // stack - 0x17c | stack - 0x25ac | w23
  let mut v146: *mut [u8; 16]; // q0 | stack - 0x178
  let mut v147: i64; // d1 | stack - 0x170
  let mut v148: *mut [u8; 16]; // q1 | stack - 0x168
  let mut v149: u64; // stack - 0x158
  let mut v150: u64; // stack - 0x148
  let mut v151: u64; // stack - 0x140
  let mut v152: u64; // stack - 0x138
  let mut v153: u8; // stack - 0x130
  let mut v154: u64; // q0 | stack - 0x120
  let mut v155: u64; // stack - 0x118 | x8
  let mut v156: u64; // q0 | stack - 0x108
  let mut v157: u64; // stack - 0x100 | x8
  let mut v158: [u8; 12]; // stack - 0xf4
  let mut v159: [u8; 16]; // q1 | stack - 0xe8
  let mut v160: u64; // q0 | stack - 0xd0
  let mut v161: u64; // d1 | stack - 0xc8
  let mut v162: u64; // q1 | stack - 0xc0
  let mut v163: u64; // q0 | stack - 0xb0
  let mut v164: u64; // d1 | stack - 0xa8
  let mut v165: u64; // q1 | stack - 0xa0
  let mut v166: u64; // d0 | stack - 0x98
  let mut v167: u64; // q0 | stack - 0x90
  let mut v168: *mut (); // stack - 0x80 | x0
  let mut v169: *mut u64; // stack - 0x78 | stack - 0x88 | x22
  
  v95 = 0;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&mut v11);
  v47 = v32 as *mut [u8; 16];
  v49 = CONCAT44(v11._4_4_,v11 as u32) as *mut u64;
  if v108 != 0 {
    v41 = &mut (*(v32 as *mut [u8; 16]))[4] as *mut *const ();
    loop {
      if (*(&mut v41[0x1c] as *mut i64) == -0x6a66f02c68f593ee && *(&mut v41[0x14] as *mut i64) == 0x47f26d6570d5cd87) && *(&mut v41[-4] as *mut i32) != 0 {
        v13 = 1;
        v12 = 0;
        v32 = &mut v13 as *mut [u8; 16];
        v11._4_4_ = ((&mut v12 as u64) >> 0x20) as u32;
        v11._0_4_ = &mut v12 as u32;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_window_erased(a0,*(&mut v41[-4] as *mut i32),*(v41 as *mut u32),&mut v11,0x109556530);
        if v12 & 1 == 0 {
          /* kuna: unstructured goto to label_100f20be4 */ panic!("kuna: unstructured goto to label_100f20be4");
        }
        if v96 == 0 {
          /* kuna: unstructured goto to label_100f2007c */ panic!("kuna: unstructured goto to label_100f2007c");
        }
        /* kuna: unstructured goto to label_100f20034 */ panic!("kuna: unstructured goto to label_100f20034");
      }
      v1 = &mut v41[0x28];
      v2 = &mut v41[0x24];
      v41 = v1;
      if !(v2 != (v32 as i64 + v108 * 0x28) as *mut *const ()) {
        break;
      }
    }
  }
  if v49 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,v49 as i64 * 0x28,8);
  }
  if *((a0 as i64 + 0x408) as *mut i64) != 0 {
    v39 = 0;
    v42 = *((a0 as i64 + 0x3f8) as *mut u64);
    v43 = *((a0 as i64 + 0x3f0) as *mut i64);
    v50 = 0xb0f2e2badf1919e0 as *mut u64;
    v44 = v42 & 0x1aab9608dd3a69d;
    v53._0_8_ = *((v43 + v44) as *mut u64);
    v53._8_8_ = 0;
    v38 = CONCAT17(-((v53._0_8_ >> 0x38) as u8 == b'\0'),CONCAT16(-((v53._0_8_ >> 0x30) as u8 == b'\0'),CONCAT15(-((v53._0_8_ >> 0x28) as u8 == b'\0'),CONCAT14(-((v53._0_8_ >> 0x20) as u8 == b'\0'),CONCAT13(-((v53._0_8_ >> 0x18) as u8 == b'\0'),CONCAT12(-((v53._0_8_ >> 0x10) as u8 == b'\0'),CONCAT11(-((v53._0_8_ >> 8) as u8 == b'\0'),-(v53._0_8_ as u8 == b'\0')))))))) & 0x8080808080808080;
// label_100f1ff78:
    if v38 != 0 {
      v5 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
      v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
      v45 = v43 + (v44 + ((LZCOUNT(v5 >> 0x20 | v5 << 0x20) as u64) >> 3) & v42) * -0x20;
      if *((v45 + -0x18) as *mut i64) == 0x1aab9608dd3a69d && *((v45 + -0x20) as *mut i64) == -0x4f0d1d4520e6e620 {
        v35 = *((v45 + -0x10) as *mut u64);
        (**((*((v45 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v11,v35);
        if v32 as *mut [u8; 16] != 0x1aab9608dd3a69d as *mut [u8; 16] || CONCAT44(v11._4_4_,v11 as u32) != -0x4f0d1d4520e6e620 {
          /* kuna: unstructured goto to label_100f20c18 */ panic!("kuna: unstructured goto to label_100f20c18");
        }
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,v35);
        v6._4_4_ = v11._4_4_;
        v6._0_4_ = v11 as u32;
        v54 = v32 as *mut [u8; 16];
        v55 = v108;
        v56 = v109;
        /* kuna: unstructured goto to label_100f200d8 */ panic!("kuna: unstructured goto to label_100f200d8");
      }
      v38 = v38 - 1 & v38;
      /* kuna: unstructured goto to label_100f1ff78 */ panic!("kuna: unstructured goto to label_100f1ff78");
    }
    if NEON_umaxv(CONCAT17(-(SUB161(v53._0_16_,7) == 0xff),CONCAT16(-(SUB161(v53._0_16_,6) == 0xff),CONCAT15(-(SUB161(v53._0_16_,5) == 0xff),CONCAT14(-(SUB161(v53._0_16_,4) == 0xff),CONCAT13(-(SUB161(v53._0_16_,3) == 0xff),CONCAT12(-(SUB161(v53._0_16_,2) == 0xff),CONCAT11(-(SUB161(v53._0_16_,1) == 0xff),-(SUB161(v53._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v39 += 8;
      v44 = v44 + v39 & v42;
      v53._0_8_ = *((v43 + v44) as *mut u64);
      v53._8_8_ = 0;
      v38 = CONCAT17(-((v53._0_8_ >> 0x38) as u8 == b'\0'),CONCAT16(-((v53._0_8_ >> 0x30) as u8 == b'\0'),CONCAT15(-((v53._0_8_ >> 0x28) as u8 == b'\0'),CONCAT14(-((v53._0_8_ >> 0x20) as u8 == b'\0'),CONCAT13(-((v53._0_8_ >> 0x18) as u8 == b'\0'),CONCAT12(-((v53._0_8_ >> 0x10) as u8 == b'\0'),CONCAT11(-((v53._0_8_ >> 8) as u8 == b'\0'),-(v53._0_8_ as u8 == b'\0')))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_100f1ff78 */ panic!("kuna: unstructured goto to label_100f1ff78");
    }
  }
  v9._12_4_ = 0;
  v9._0_12_ = v6._4_12_;
  v6._0_16_ = v9._0_16_ << 0x20;
// label_100f200d8:
  v49 = v14;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v15,0x107bb843f as *mut u8,0xb);
  __RNvMst_NtCsknDSj2gI8Pz_4gpui8platformNtB5_12WindowBounds8centered(v16,a0);
  v64 = 0xff;
  v65 = 0;
  v66 = 0;
  v69 = 2;
  v67 = 0;
  v68 = 0x1fc9f08;
  v57 = 0;
  v58 = 0xffffffffffffffff;
  v74 = 0xffffffff;
  v71 = 0;
  v75 = dat_107811c20;
  v70 = 0;
  v61 = 0xffffffffffffffff;
  v90 = v73;
  v89 = (v72 as u64) << 0x20;
  v81 = v63;
  v76 = 0xffffffffffffffff;
  v77 = v59;
  v79 = 0xffffffffffffffff;
  v80 = v62;
  v78 = v60;
  v14[0] = 0;
  v82 = 1;
  v83 = NEON_fmov(0x41100000,4);
  v84 = 1;
  v85 = 0;
  v86 = 0x1fc9f08;
  v87 = 2;
  v88 = 0;
  v91 = dat_107811df0;
  v92 = v6;
  *((a0 as i64 + 0x568) as *mut i64) = *((a0 as i64 + 0x568) as *mut i64) + 1;
  v47 = *((a0 as i64 + 0x88) as *mut *mut [u8; 16]);
  v40 = (*((a0 as i64 + 0x90) as *mut u32) as u64) as *mut [u8; 16];
  if v47 <= v40 {
    if v47 <= (0xfffffffe as *mut [u8; 16]) {
      if v47 == *((a0 as i64 + 0x78) as *mut *mut [u8; 16]) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(a0 as i64 + 0x78);
      }
      v37 = (*((a0 as i64 + 0x80) as *mut i64) + v47 as i64 * 0x10) as *mut u64;
      *v37 = 0;
      v49 = 0x1 as *mut u64;
      *(&mut v37[1] as *mut u32) = 1;
      *((a0 as i64 + 0x88) as *mut *mut u8) = &mut (*v47)[1];
      *((a0 as i64 + 0x90) as *mut i32) = v47 as i32 + 1;
      /* kuna: unstructured goto to label_100f20254 */ panic!("kuna: unstructured goto to label_100f20254");
    }
// label_100f20bcc:
    __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_full_,0xf,s_109554720);
// label_100f20be4:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v11);
    v96 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10780db60,0x10,&mut v11);
// label_100f20034:
    v11._4_4_ = ((&mut v12 as u64) >> 0x20) as u32;
    v11._0_4_ = &mut v12 as u32;
    v32 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v12 = v96;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568f20,0x107767f3a,&mut v11,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
// label_100f2007c:
    if v49 == core::ptr::null_mut__ {
      return;
    }
    v39 = v49 as i64 * 0x28;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v39,8); // return-dupe
    return;
  }
  v37 = (*((a0 as i64 + 0x80) as *mut i64) + v40 as i64 * 0x10) as *mut u64;
  v46 = *(&mut v37[1] as *mut u32);
  v49 = ((v46 | 1) as u64) as *mut u64;
  *((a0 as i64 + 0x90) as *mut u32) = *(v37 as *mut u32);
  *v37 = 0;
  *(&mut v37[1] as *mut u32) = v46 | 1;
  v47 = v40;
// label_100f20254:
  v53._0_16_ = dat_10780c310;
  *((a0 as i64 + 0x94) as *mut i32) = *((a0 as i64 + 0x94) as *mut i32) + 1;
  v48 = v49 as u32;
  v46 = v47 as u32;
  v32 = 0x107812bd2 as *mut *const ();
  v108 = 0x1d;
  v111 = SUB164(dat_10780c310,0xc);
  v110 = SUB164(dat_10780c310,8);
  v109 = SUB168(dat_10780c310,0);
  v40 = v109;
  v11._0_4_ = v48;
  v11._4_4_ = v46;
  __RNvMst_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window3new(&mut v13,&mut v11,v14,a0);
  if CONCAT71(v93,v13) == 2 {
    if ((v47 as u64 & 0xffffffff < *((a0 as i64 + 0x88) as *mut u64) && (*((a0 as i64 + 0x80) as *mut i64) != 0)) && (v37 = (*((a0 as i64 + 0x80) as *mut i64) + (v47 as u64 & 0xffffffff) * 0x10) as *mut u64, *(&mut v37[1] as *mut u32) == v48)) {
      v35 = *v37;
      *(v37 as *mut u32) = *((a0 as i64 + 0x90) as *mut u32);
      *((a0 as i64 + 0x90) as *mut u32) = v46;
      *((a0 as i64 + 0x94) as *mut i32) = *((a0 as i64 + 0x94) as *mut i32) + -1;
      *(&mut v37[1] as *mut u32) = v48 + 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v35);
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a0);
    v12 = v94;
    v11._4_4_ = ((&mut v12 as u64) >> 0x20) as u32;
    v11._0_4_ = &mut v12 as u32;
    v32 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568f08,0x107767f3a,&mut v11,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
// label_100f20b08:
    if (v64 != 0xff && (0x19 <= v64)) {
      v39 = *v33[0];
      *v33[0] = v39 + -1;
      LORelease();
      if v39 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v33);
      }
    }
// label_100f20b40:
    if v6._0_4_ == 0 {
      return;
    }
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v6);
    if v54 == 0xffffffffffffffff as *mut [u8; 16] {
      return;
    }
    v39 = *(&mut (*v54)[8] as *mut i64);
    *(&mut (*v54)[8] as *mut i64) = v39 + -1;
    LORelease();
    if v39 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    v39 = 0x50;
    v47 = v54;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v39,8);
    return;
  }
  memcpy(&mut v12,&mut v13,0x22a0);
  v39 = *((a0 as i64 + 0x148) as *mut i64);
  if v39 == *((a0 as i64 + 0x138) as *mut i64) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCsknDSj2gI8Pz_4gpui8geometry5PointNtBP_6PixelsEE8grow_oneBR_(a0 as i64 + 0x138);
  }
  v3 = (*((a0 as i64 + 0x140) as *mut i64) + v39 * 8) as *mut u32;
  *v3 = v48;
  v3[1] = v46;
  *((a0 as i64 + 0x148) as *mut i64) = v39 + 1;
  __RNvNtCs8jh2l0cvhm7_16delta_appearance20settings_integration21apply_window_rem_size(&mut v12,a0);
  *((a0 as i64 + 0x568) as *mut i64) = *((a0 as i64 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowEB1a_(v17,a0 as i64 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v19,v17);
  v26 = a0; // branch-flip
  if v6._0_4_ != 0 {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v6);
    v34 = v20 == 0;
  }
  else {
    v20 = 0;
    v34 = 1;
  }
  v21 = 1;
  v149 = 0;
  v24 = 0x107814c3c;
  v150 = 6;
  v151 = 0x107814c42;
  v152 = 0x28;
  v153 = 2;
  v22 = &mut v21;
  v138 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x109366018,&mut v22);
  v10 = v32 as *mut [u8; 16];
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v23,v32,v108);
  if CONCAT44(v11._4_4_,v11 as u32) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,CONCAT44(v11._4_4_,v11 as u32),1);
  }
  __RNvMNtCsf6Ugp14WWaS_9delta_app11auto_updateNtB2_10AppVersion12full_version(&mut v11,&mut v24);
  v10 = v32 as *mut [u8; 16];
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v25,v32,v108);
  if CONCAT44(v11._4_4_,v11 as u32) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,CONCAT44(v11._4_4_,v11 as u32),1);
  }
  v46 = v145;
  v39 = v142;
  if v34 {
    v9._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news_0EBX_(&mut v26);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v9._0_16_,0),SUB168(v9._0_16_,8));
    v27 = 0;
// label_100f205e0:
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v28,a0,0x1095680e8);
    __RNvMNtNtCsEUXNfmgVVH_2ui10components9navigableNtB2_14NavigableEntry9focusable(&mut v29,a0);
    __RNvMNtNtCsEUXNfmgVVH_2ui10components9navigableNtB2_14NavigableEntry9focusable(&mut v22,a0);
    v4 = *((__RNvCse8sEpx4w0MC_14delta_settings7current(a0) + 0x1d9) as *mut u8);
    v51 = *((v4 as u64 * 8 + 0x107bb9790) as *mut *mut u64);
    v52 = *((v4 as u64 * 8 + 0x10956c988) as *mut *mut ());
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1) as *mut ();
    if v36 != core::ptr::null_mut__ {
      v168 = v36;
      v30 = v51;
      memcpy(v36,v52,v51 as u64);
      v169 = v51;
      __RNvMsI_NtCsknDSj2gI8Pz_4gpui8platformNtB5_5Image10from_bytes(&mut v11,0,&mut v30);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
      if v37 != core::ptr::null_mut__ { // branch-flip
        *v37 = 1;
        v37[1] = 1;
        v37[2] = CONCAT44(v11._4_4_,v11 as u32);
        v37[3] = v32 as u64;
        v37[4] = v108;
        v37[5] = v109 as u64;
        v37[6] = CONCAT44(v111,v110);
        v123 = v28;
        v124 = v160;
        v125 = v161;
        v126 = v162;
        v127 = v29;
        v128 = v163;
        v129 = v164;
        v130 = v165;
        v131 = v166;
        v132 = v167;
        v135 = v139;
        v136 = v140;
        v137._0_16_ = v141._0_16_;
        v133 = v22;
        v134 = v138;
        v116 = v37;
        v119 = v155;
        v117 = v23;
        v118 = v154;
        v122 = v157;
        v120 = v25;
        v121 = v156;
        v108 = v147;
        v109 = v148;
        v11._4_4_ = v145;
        v11._0_4_ = v20;
        v32 = v146 as *mut *const ();
        v115 = 0xff;
        v110 = 0;
        v8._4_12_ = v158._0_12_;
        v8._0_4_ = v27;
        v114._0_16_ = v159._0_16_;
        v50 = &mut v11;
        if v20 != 0 {
          v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a0 as i64 + 0x28,v20,v145);
          v50 = SUB168(v9._0_16_,0);
          v51 = &mut v11;
          if (v50 != core::ptr::null_mut__ && ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), v51 = v50, v138 == 0xf8336b6ac8f1f65a as *mut *const () && v22 == 0xacb0b0cdd4f85d52 as *mut u64)) {
            if (v50[1] != 0 || CARRY8(v50[1] - 1,(2 <= *v50) as u64) && (*v50 & 0xe != 6)) {
              /* kuna: unstructured goto to label_100f207b4 */ panic!("kuna: unstructured goto to label_100f207b4");
            }
            /* kuna: unstructured goto to label_100f207c8 */ panic!("kuna: unstructured goto to label_100f207c8");
          }
          /* kuna: unstructured goto to label_100f20c54 */ panic!("kuna: unstructured goto to label_100f20c54");
        }
// label_100f207b4:
        __RNvMNtCs8hsSsqM5tuH_9delta_app5aboutNtB2_11AboutWindow17check_for_updates(&mut v11,&mut v26);
// label_100f207c8:
        memcpy(&mut v22,&mut v11,0x128);
        if v142 != -1 {
          v39 = *((v142 + 8) as *mut i64);
          *((v142 + 8) as *mut i64) = v39 + -1;
          LORelease();
          if v39 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,0x50,8);
          }
        }
        if *((a0 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
          v109 = *((*((a0 as i64 + 0x140) as *mut i64) + *((a0 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut *mut [u8; 16]);
        }
        else {
          v109 = core::ptr::null_mut__;
        }
        v112 = SUB168(v18._0_16_,8);
        v111 = SUB164(v18._0_16_,4);
        v110 = SUB164(v18._0_16_,0);
        v113._0_16_ = v144._0_16_;
        v108 = SUB168(v53._0_16_,8);
        v11._0_4_ = 5;
        v32 = v40 as *mut *const ();
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a0,&mut v11);
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowEB19_(&mut v31,a0 as i64 + 0x28,v17,&mut v22);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a0);
        v53._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a0 as i64 + 0x28,v31,v106);
        v51 = SUB168(v53._0_16_,0);
        if (v51 == core::ptr::null_mut__ || ((**((SUB168(v53._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v11), v50 = v51, v32 as *mut [u8; 16] != 0x95990fd3970a6c12 as *mut [u8; 16] || CONCAT44(v11._4_4_,v11 as u32) != 0x47f26d6570d5cd87)) {
          /* kuna: unstructured goto to label_100f20c24 */ panic!("kuna: unstructured goto to label_100f20c24");
        }
        __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,&mut v51[0x1b]);
        __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(&mut v12);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut v11,&mut v12,a0);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v11);
        v39 = *(*(v32 as *mut [u8; 16]) as *mut i64);
        *(*(v32 as *mut [u8; 16]) as *mut i64) = v39 + -1;
        LORelease();
        if v39 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v32);
        }
        if *((a0 as i64 + 0x148) as *mut i64) != 0 {
          *((a0 as i64 + 0x148) as *mut i64) = *((a0 as i64 + 0x148) as *mut i64) + -1;
        }
        v11._4_4_ = SUB164(v100,4);
        v11._0_4_ = SUB164(v100,0);
        v32 = v101 as *mut *const ();
        v108 = v102._0_8_;
        v109 = v102._8_8_ as *mut [u8; 16];
        v111 = ((v103 as u64) >> 0x20) as u32;
        v110 = SUB84(v103,0);
        v112 = v104;
        v113._0_8_ = v105;
        v102._0_16_ = v107._0_16_;
        v103 = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowEBO_;
        v104 = 0x107812bd2;
        v105 = 0x1d;
        if (v11 as u32 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v11), v32 as *mut [u8; 16] != 0xffffffffffffffff as *mut [u8; 16])) {
          v39 = *(&mut (*(v32 as *mut [u8; 16]))[8] as *mut i64);
          *(&mut (*(v32 as *mut [u8; 16]))[8] as *mut i64) = v39 + -1;
          LORelease();
          if v39 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x50,8);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
        if v40 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100f20bb4 */ panic!("kuna: unstructured goto to label_100f20bb4");
        }
        *v40 = v97._0_16_;
        v40[1] = v98._0_16_;
        *(v40[2] as *mut u64) = v99;
        v32 = v40 as *mut *const ();
        v108 = 0x109558830;
        v11._0_4_ = 4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a0,&mut v11);
        __RNvMs3_NtCsknDSj2gI8Pz_4gpui6windowNtB5_16ArenaClearNeeded5clear(__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window4draw(&mut v12,a0),a0);
        v32 = SUB168(v97._0_16_,8);
        v11._4_4_ = SUB164(v97._0_16_,4);
        v11._0_4_ = SUB164(v97._0_16_,0);
        v109 = SUB168(v98._0_16_,8);
        v108 = SUB168(v98._0_16_,0);
        v111 = ((v99 as u64) >> 0x20) as u32;
        v110 = v99 as u32;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsknDSj2gI8Pz_4gpui6window8WindowIdNtBP_15AnyWindowHandleNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs8hsSsqM5tuH_9delta_app(&mut v22,a0 as i64 + 0x2e8,v49,v47,&mut v11);
        if (*((a0 as i64 + 0x88) as *mut u64) <= v47 as u64 & 0xffffffff || (v51 = (*((a0 as i64 + 0x80) as *mut i64) + (v47 as u64 & 0xffffffff) * 0x10) as *mut u64, *(&mut v51[1] as *mut u32) != v48)) {
          /* kuna: unstructured goto to label_100f20c48 */ panic!("kuna: unstructured goto to label_100f20c48");
        }
        memcpy(&mut v11,&mut v12,0x22a0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22a0,8) as *mut ();
        if v36 != core::ptr::null_mut__ {
          memcpy(v36,&mut v11,0x22a0);
          v38 = *v51;
          *v51 = v36 as u64;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v38);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a0);
          if v65 != 2 {
            /* kuna: unstructured goto to label_100f20b08 */ panic!("kuna: unstructured goto to label_100f20b08");
          }
          /* kuna: unstructured goto to label_100f20b40 */ panic!("kuna: unstructured goto to label_100f20b40");
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
// label_100f20bb4:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x22a0);
      /* kuna: unstructured goto to label_100f20bcc */ panic!("kuna: unstructured goto to label_100f20bcc");
    }
  }
  else {
    if (v142 != -1 && (v43 = *((v142 + 8) as *mut i64), *((v142 + 8) as *mut i64) = v43 + 1, v43 < 0)) {
      (*(SoftwareBreakpoint(1,0x100f20c88) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v50 = (v20 as u64) as *mut u64;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v11,&mut v20);
    v111 = SUB84(v19._0_8_,4);
    v110 = SUB84(v19._0_8_,0);
    v112 = v39;
    v113._0_16_ = v143._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
    if v37 != core::ptr::null_mut__ {
      *v37 = CONCAT44(v11._4_4_,v11 as u32);
      v37[1] = v32 as u64;
      v37[2] = v108;
      v37[3] = v109 as u64;
      v7._4_4_ = v111;
      v7._0_4_ = v110;
      v7._8_8_ = v112;
      *(&mut v37[4] as *mut [u8; 16]) = v7._0_16_;
      *(&mut v37[6] as *mut [u8; 16]) = v113._0_16_;
      v9._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(a0,v50,v46,v37,0x109555360);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v9._0_16_,0),SUB168(v9._0_16_,8));
      v9._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news_0EBX_(&mut v26);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v9._0_16_,0),SUB168(v9._0_16_,8));
      __RNvMNtCs8hsSsqM5tuH_9delta_app5aboutNtB2_11AboutWindow13restart_error(&mut v27,&mut v20,&mut v26);
      /* kuna: unstructured goto to label_100f205e0 */ panic!("kuna: unstructured goto to label_100f205e0");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
// label_100f20c18:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
// label_100f20c24:
    v51 = v50;
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107812925,4,0x107812bd2,0x1d,0x109561360);
// label_100f20c48:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095655f8);
// label_100f20c54:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107812925,4,0x107812c22,0x23,0x109561360);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v51);
  (*(SoftwareBreakpoint(1,0x100f20c88) as *mut *const ()))();
  return;
}
