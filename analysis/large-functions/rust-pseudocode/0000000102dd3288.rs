// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102dd3288
// Symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom9reconcile
// Demangled: delta_model_providers::custom::reconcile

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom9reconcile(mut a0: u64, mut a1: *mut [u8; 16], mut a2: *mut u64, mut a3: *mut i64)
{
  let mut v1: *mut u8; // stack - 0x628 | x27
  let mut v2: *mut u8; // stack - 0x618 | x21
  let mut v3: u64; // d8 | ram 0x107397c78 | x24
  let mut v4: u64; // tmp
  let mut v5: [u8; 8]; // q0 | stack - 0x220 | stack - 0x2bc | stack - 0x2c0 | stack - 0x470 | stack - 0x4ec | stack - 0x4f0 | stack - 0xa1 | stack - 0xa8 | w8
  let mut v6: [u8; 16]; // q0 | stack - 0x4a8 | stack - 0x510 | x24
  let mut v7: [u8; 16]; // d1 | q0 | stack - 0x21c | stack - 0x220 | stack - 0x278
  let mut v8: [u8; 16]; // q0 | stack - 0x99 | stack - 0xa0 | stack - 0xa1 | stack - 0xa8 | stack - 0xf7
  let mut v9: [u8; 15]; // stack - 0x90 | stack - 0x91 | stack - 0x98 | stack - 0xe7
  let mut v10: [u8; 16]; // tmp
  let mut v11: [u8; 16]; // q0 | q1 | q3 | stack - 0x46f | stack - 0x558 | stack - 0x5e0 | x1:x0
  let mut v12: [u8; 16]; // stack - 0x2bf
  let mut v13: [u8; 16]; // stack - 0x458
  let mut v14: [u8; 16]; // stack - 0x60f
  let mut v15: *mut *mut u8; // d0 | ram 0x1073975a0 | stack - 0x670
  let mut v16: *mut u8; // q0 | ram 0x1073975a8 | stack - 0x668
  let mut v17: *mut *mut u8; // q0 | ram 0x107e60708 | stack - 0x678
  let mut v18: u32; // stack - 0x4ec | w25
  let mut v19: *mut u32; // stack - 0x468 | x23
  let mut v20: *mut *mut u8; // stack - 0x210 | x20
  let mut v21: u32; // stack - 0x220 | stack - 0x4f0 | w8
  let mut v22: *mut *mut u8; // stack - 0x590 | x23 | x28 | x8
  let mut v23: [[u8; 16]; 21]; // q0 | q1 | stack - 0x2b0 | stack - 0x460 | x8 | x9
  let mut v24: *mut u8; // stack - 0x218 | stack - 0x308 | stack - 0x4a0 | stack - 0x688 | x0 | x22 | x25 | x8
  let mut v25: [u8; 8]; // d0 | q0 | stack - 0x220 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x470 | w8 | x1 | x8
  let mut v26: [u8; 17]; // stack - 0x81
  let mut v27: u32; // stack - 0x2c0 | stack - 0x4f0 | w24
  let mut v28: [u8; 16]; // q0 | stack - 0x650 | x10 | x9
  let mut v29: i64; // stack - 0x4a8 | x24
  let mut v30: [u8; 32]; // stack - 0x490
  let mut v31: *mut u8; // d1 | stack - 0x2e0
  let mut v32: [u8; 8]; // stack - 0x300
  let mut v33: [u8; 7]; // stack - 0xa8
  let mut v34: i64; // d1 | stack - 0x578 | stack - 0x600 | x1
  let mut v35: i64; // q1 | stack - 0x530 | stack - 0x5b8 | x1 | x8
  let mut v36: *mut *mut u8; // d1 | stack - 0x290
  let mut v37: i64; // d0 | stack - 0x548 | stack - 0x5d0 | x8
  let mut v38: i64; // stack - 0x238 | x23
  let mut v39: [u8; 16]; // d0 | q0 | stack - 0xc0
  let mut v40: [u8; 24]; // stack - 0x188
  let mut v41: [u8; 16]; // stack - 0x4d0
  let mut v42: *mut u8; // d0 | q0 | ram 0x1073975a8 | stack - 0x208 | stack - 0x668
  let mut v43: *mut *mut u8; // d1 | q0 | ram 0x107e60708 | stack - 0x1f0 | stack - 0x290 | stack - 0x678
  let mut v44: *mut u8; // stack - 0x218 | stack - 0x628 | stack - 0x630 | x27
  let mut v45: [u8; 8]; // d0 | q0 | stack - 0x610 | w8
  let mut v46: bool; // stack - 0x200 | stack - 0x220 | tmpzr | w11 | w20 | zr
  let mut v47: u8; // stack - 0x1d0 | stack - 0x518 | w0 | w19 | w25
  let mut v48: u32; // stack - 0x4f0 | stack - 0x6c8 | w0 | w24 | w8
  let mut v49: *mut u8; // stack - 0x218 | stack - 0x308 | stack - 0x4a0 | stack - 0x688 | x0 | x22 | x25 | x8
  let mut v50: *mut (); // x0
  let mut v51: *mut (); // x1
  let mut v52: u64; // stack - 0x280 | x0 | x12 | x19 | x2 | x24 | x8
  let mut v53: u16; // stack - 0x1ce | stack - 0x6c4 | w19 | w8 | w9
  let mut v54: i64; // stack - 0x1a0 | stack - 0x538 | stack - 0x690 | x1 | x19 | x8 | x9
  let mut v55: *mut *mut u8; // stack - 0x210 | stack - 0x590 | x19 | x23 | x8
  let mut v56: u64; // stack - 0x230 | x22 | x8
  let mut v57: u64; // x9
  let mut v58: i64; // stack - 0x238 | stack - 0x288 | stack - 0x4a8 | stack - 0x540 | tmp_ldxn | x0 | x10 | x22 | x23 | x24 | x26 | x8
  let mut v59: u64; // x11
  let mut v60: i64; // tmp_ldxn | x13 | x19 | x20 | x26 | x8
  let mut v61: *mut u64; // x20 | x22 | x25
  let mut v62: *mut u64; // x22
  let mut v63: *mut u8; // stack - 0x260 | stack - 0x588 | x22
  let mut v64: *mut u64; // x23 | x24
  let mut v65: *mut i64; // x23
  let mut v66: *mut u64; // x23 | x24
  let mut v67: i64; // stack - 0x210 | stack - 0x468 | x0 | x24
  let mut v68: *mut u8; // stack - 0x218 | stack - 0x308 | stack - 0x4a0 | x0 | x22 | x25
  let mut v69: u64; // d0 | ram 0x107e60700 | stack - 0x680 | x25
  let mut v70: *mut u8; // stack - 0x218 | stack - 0x628 | stack - 0x630 | x27 | x9
  let mut v71: *mut i64; // d0 | stack - 0x158 | stack - 0x6a0 | stack - 0x6b0 | x8
  let mut v72: u64; // q0 | stack - 0x150 | stack - 0x6a8
  let mut v73: [u8; 16]; // d2 | q0 | q2 | stack - 0x568 | stack - 0x5f0
  let mut v74: u8; // stack - 0x1cf | stack - 0x6c8 | w8
  let mut v75: u16; // stack - 0x6c4 | w19
  let mut v76: u64; // stack - 0x640 | x10 | x8
  let mut v77: *mut u8; // stack - 0x218 | stack - 0x628 | stack - 0x630 | x27
  let mut v78: u64; // stack - 0x620 | x9
  let mut v79: *mut u8; // stack - 0x618 | x21
  let mut v80: *mut u8; // q0 | stack - 0x608
  let mut v81: i64; // d1 | stack - 0x578 | stack - 0x600
  let mut v82: *mut (); // q1 | stack - 0x570 | stack - 0x5f8
  let mut v83: [u8; 16]; // q0 | q2 | stack - 0x568 | stack - 0x5f0
  let mut v84: [u8; 16]; // q1 | q3 | stack - 0x558 | stack - 0x5e0
  let mut v85: i64; // d0 | stack - 0x548 | stack - 0x5d0
  let mut v86: i64; // q0 | stack - 0x540 | stack - 0x5c8
  let mut v87: i64; // d1 | stack - 0x538 | stack - 0x5c0
  let mut v88: i64; // q1 | stack - 0x530 | stack - 0x5b8
  let mut v89: u64; // d0 | d2 | stack - 0x528 | stack - 0x5b0
  let mut v90: u64; // q0 | q2 | stack - 0x520 | stack - 0x5a8
  let mut v91: u64; // stack - 0x518 | stack - 0x5a0 | x10 | x8
  let mut v92: *mut u8; // stack - 0x588 | x20 | x22
  let mut v93: *mut u8; // q0 | stack - 0x580 | stack - 0x608 | x19
  let mut v94: *mut (); // q1 | stack - 0x570 | stack - 0x5f8 | x0
  let mut v95: i64; // stack - 0x558 | x8
  let mut v96: i64; // stack - 0x550 | x19 | x8
  let mut v97: i64; // q0 | stack - 0x540 | stack - 0x5c8 | x22
  let mut v98: i64; // d1 | stack - 0x538 | stack - 0x5c0 | x19
  let mut v99: u64; // d0 | d2 | stack - 0x528 | stack - 0x5b0
  let mut v100: u64; // q0 | q2 | stack - 0x520 | stack - 0x5a8
  let mut v101: u64; // stack - 0x518 | stack - 0x5a0 | w19 | w8 | x10 | x8
  let mut v102: *mut *mut u8; // stack - 0x210 | stack - 0x500 | x19
  let mut v103: u32; // stack - 0x2bc | stack - 0x4ec | w25
  let mut v104: *mut u8; // stack - 0x4e8
  let mut v105: [u8; 16]; // q1 | stack - 0x210 | stack - 0x4e0
  let mut v106: u64; // d1 | stack - 0x2b0 | stack - 0x4c0
  let mut v107: u64; // q1 | stack - 0x2a8 | stack - 0x4b8
  let mut v108: *mut u8; // stack - 0x218 | stack - 0x4a0 | x0 | x22
  let mut v109: *mut *mut u8; // stack - 0x210 | stack - 0x498 | x19
  let mut v110: *mut u32; // q0 | stack - 0x468 | x0 | x23 | x8
  let mut v111: i64; // stack - 0x2f8 | x0
  let mut v112: u64; // q1 | stack - 0x2d8
  let mut v113: [u8; 16]; // q2 | stack - 0x1f0 | stack - 0x2d0
  let mut v114: *mut *const (); // q0 | stack - 0x2b8 | stack - 0x99 | stack - 0xa0
  let mut v115: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x210 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x460 | stack - 0x470 | stack - 0x4e0 | stack - 0x91 | stack - 0x98 | x8
  let mut v116: u64; // d0 | stack - 0x2a0
  let mut v117: u64; // q0 | stack - 0x298 | stack - 0x460 | x8
  let mut v118: i64; // q1 | stack - 0x288 | x24
  let mut v119: u64; // d0 | stack - 0x280 | x19 | x8
  let mut v120: *mut *mut u8; // q1 | stack - 0x210 | stack - 0x268 | x8
  let mut v121: *mut u8; // d0 | stack - 0x260 | x22
  let mut v122: u64; // d0 | q0 | stack - 0x258 | stack - 0xc0
  let mut v123: u64; // d1 | q0 | stack - 0x250 | stack - 0xb8
  let mut v124: u8; // stack - 0x248 | stack - 0x518 | w19
  let mut v125: [u8; 7]; // stack - 0x247
  let mut v126: u64; // stack - 0x230 | x22
  let mut v127: u64; // stack - 0x228
  let mut v128: u32; // stack - 0x21c | stack - 0x4ec
  let mut v129: *mut u8; // stack - 0x218 | stack - 0x4a0 | stack - 0x4e8 | stack - 0x688 | x0 | x22 | x25 | x26 | x27 | x8 | x9
  let mut v130: *mut *mut u8; // d0 | ram 0x1073975a0 | stack - 0x210 | stack - 0x220 | stack - 0x670 | x19 | x20 | x23 | x8
  let mut v131: *mut u8; // d1 | stack - 0x200 | stack - 0x220 | stack - 0x2e0 | x11
  let mut v132: u64; // d0 | q0 | q1 | ram 0x107e60700 | stack - 0x1f8 | stack - 0x298 | stack - 0x2d8 | stack - 0x680
  let mut v133: *mut u8; // stack - 0x1e8
  let mut v134: u64; // d0 | stack - 0x1e0 | stack - 0x280 | stack - 0x640 | x8
  let mut v135: u64; // d8 | q0 | ram 0x107397c78 | stack - 0x1d8 | stack - 0x278
  let mut v136: u64; // d1 | stack - 0x1d0 | stack - 0x270
  let mut v137: *mut *mut u8; // q1 | stack - 0x1c8 | stack - 0x268
  let mut v138: *mut u8; // d0 | stack - 0x1c0 | stack - 0x260 | x19
  let mut v139: u64; // q0 | stack - 0x1b8 | stack - 0x258
  let mut v140: u64; // d1 | stack - 0x1b0 | stack - 0x250
  let mut v141: u64; // q1 | stack - 0x1a8
  let mut v142: i64; // stack - 0x1a0 | stack - 0x690 | x1 | x8 | x9
  let mut v143: *mut u8; // stack - 0x198 | stack - 0x218 | stack - 0x688 | x0 | x25 | x8
  let mut v144: *mut *mut u8; // stack - 0x190 | stack - 0x210 | x20
  let mut v145: u64; // d0 | stack - 0x170 | stack - 0xc0
  let mut v146: u64; // q0 | stack - 0x168 | stack - 0xb8
  let mut v147: u64; // stack - 0x160 | stack - 0xb0 | x8
  let mut v148: *mut i64; // d0 | stack - 0x158 | stack - 0x6a0 | stack - 0x6b0 | x8
  let mut v149: u64; // q0 | stack - 0x150 | stack - 0x6a8
  let mut v150: u64; // stack - 0x148 | x0 | x24
  let mut v151: u64; // stack - 0x140 | x1 | x26
  let mut v152: u64; // stack - 0x138 | x0
  let mut v153: u64; // stack - 0x130
  let mut v154: u32; // stack - 0x120
  let mut v155: u64; // stack - 0x100
  let mut v156: u8; // stack - 0xf8
  let mut v157: u8; // stack - 0x89 | stack - 0xd8
  let mut v158: [u8; 7]; // stack - 0x88 | stack - 0xd7
  let mut v159: u64; // stack - 0xd0
  let mut v160: u8; // stack - 0xc8
  let mut v161: u64; // stack - 0xb0 | x8
  let mut v162: u8; // stack - 0xa1
  let mut v163: [u8; 7]; // stack - 0xa0
  let mut v164: u8; // stack - 0x99
  let mut v165: [u8; 7]; // stack - 0x98
  let mut v166: u8; // stack - 0x91
  let mut v167: [u8; 7]; // stack - 0x90
  let mut v168: u8; // stack - 0x89
  let mut v169: [u8; 7]; // stack - 0x88 | stack - 0xd7
  
  v58 = *a3;
  if *((v58 + 0x408) as *mut i64) != 0 {
    v54 = 0;
    v57 = *((v58 + 0x3f8) as *mut u64);
    v58 = *((v58 + 0x3f0) as *mut i64);
    v11._0_16_ = ZEXT816(0x6363636363636363);
    v59 = v57 & 0xc71ac4e68ddd59f2;
    v73._0_8_ = *((v58 + v59) as *mut u64);
    v73._8_8_ = 0;
    v52 = CONCAT17(-((v73._0_8_ >> 0x38) as u8 == SUB161(v11._0_16_,7)),CONCAT16(-((v73._0_8_ >> 0x30) as u8 == SUB161(v11._0_16_,6)),CONCAT15(-((v73._0_8_ >> 0x28) as u8 == SUB161(v11._0_16_,5)),CONCAT14(-((v73._0_8_ >> 0x20) as u8 == SUB161(v11._0_16_,4)),CONCAT13(-((v73._0_8_ >> 0x18) as u8 == SUB161(v11._0_16_,3)),CONCAT12(-((v73._0_8_ >> 0x10) as u8 == SUB161(v11._0_16_,2)),CONCAT11(-((v73._0_8_ >> 8) as u8 == SUB161(v11._0_16_,1)),-(v73._0_8_ as u8 == SUB161(v11._0_16_,0))))))))) & 0x8080808080808080;
    loop {
      if v52 == 0 {
        if NEON_umaxv(CONCAT17(-(SUB161(v73._0_16_,7) == 0xff),CONCAT16(-(SUB161(v73._0_16_,6) == 0xff),CONCAT15(-(SUB161(v73._0_16_,5) == 0xff),CONCAT14(-(SUB161(v73._0_16_,4) == 0xff),CONCAT13(-(SUB161(v73._0_16_,3) == 0xff),CONCAT12(-(SUB161(v73._0_16_,2) == 0xff),CONCAT11(-(SUB161(v73._0_16_,1) == 0xff),-(SUB161(v73._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          v54 += 8;
          v59 = v59 + v54 & v57;
          v73._0_8_ = *((v58 + v59) as *mut u64);
          v73._8_8_ = 0;
          v52 = CONCAT17(-((v73._0_8_ >> 0x38) as u8 == SUB161(v11._0_16_,7)),CONCAT16(-((v73._0_8_ >> 0x30) as u8 == SUB161(v11._0_16_,6)),CONCAT15(-((v73._0_8_ >> 0x28) as u8 == SUB161(v11._0_16_,5)),CONCAT14(-((v73._0_8_ >> 0x20) as u8 == SUB161(v11._0_16_,4)),CONCAT13(-((v73._0_8_ >> 0x18) as u8 == SUB161(v11._0_16_,3)),CONCAT12(-((v73._0_8_ >> 0x10) as u8 == SUB161(v11._0_16_,2)),CONCAT11(-((v73._0_8_ >> 8) as u8 == SUB161(v11._0_16_,1)),-(v73._0_8_ as u8 == SUB161(v11._0_16_,0))))))))) & 0x8080808080808080;
          continue;
        }
        v78 = 0;
        v55 = core::ptr::null_mut__;
        v44 = 0x8 as *mut u8;
        /* kuna: unstructured goto to label_102dd33d4 */ panic!("kuna: unstructured goto to label_102dd33d4");
      }
      v4 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v60 = v58 + (v59 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v57) * -0x20;
      if *((v60 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v60 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v58 = *((v60 + -0x10) as *mut i64);
        (**((*((v60 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v21,v58);
        if v129 != 0xc71ac4e68ddd59f2 as *mut u8 || CONCAT44(v128,v21) != -0x2d620ed814110a65 {
          /* kuna: unstructured goto to label_102dd4270 */ panic!("kuna: unstructured goto to label_102dd4270");
        }
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCshdRJxU4jLHg_21delta_model_providers(&mut v21,v58 + 0x1e0);
        v78 = CONCAT44(v128,v21);
        v55 = v130;
        v44 = v129;
        /* kuna: unstructured goto to label_102dd33d4 */ panic!("kuna: unstructured goto to label_102dd33d4");
      }
      v52 = v52 - 1 & v52;
    }
  }
  v78 = 0;
  v44 = 0x8 as *mut u8;
  v55 = core::ptr::null_mut__;
// label_102dd33d4:
  v17 = dat_107e60708;
  v69 = dat_107e60700;
  v3 = dat_107397c78;
  v16 = dat_1073975a8;
  v15 = dat_1073975a0;
  v28._0_16_ = *a1;
  v76 = *(a1[1] as *mut u64);
  *(*a1 as *mut u64) = 0;
  *(a1[1] as *mut u64) = 0;
  v2 = &mut v44[v55 as i64 * 0x80];
  v77 = v44;
  v79 = v2;
  if v55 != core::ptr::null_mut__ {
    v71 = *a2 as *mut i64;
    v72 = a2[1];
    v70 = v44;
    loop {
      loop {
        v1 = &mut v70[0x80];
        v91 = *(&mut v70[0x78] as *mut u64);
        v85 = *(&mut v70[0x48] as *mut i64);
        v86 = *(&mut v70[0x50] as *mut i64);
        v87 = *(&mut v70[0x58] as *mut i64);
        v88 = *(&mut v70[0x60] as *mut i64);
        v89 = *(&mut v70[0x68] as *mut u64);
        v90 = *(&mut v70[0x70] as *mut u64);
        v45._0_16_ = *(&mut v70[8] as *mut [u8; 16]);
        v81 = *(&mut v70[0x18] as *mut i64);
        v82 = *(&mut v70[0x20] as *mut *mut ());
        v73._0_16_ = *(&mut v70[0x28] as *mut [u8; 16]);
        v11._0_16_ = *(&mut v70[0x38] as *mut [u8; 16]);
        v77 = v1;
        v83._0_16_ = v73._0_16_;
        v84._0_16_ = v11._0_16_;
        if *(v70 as *mut *mut *mut u8) == 0xffffffffffffffff as *mut *mut u8 {
          /* kuna: unstructured goto to label_102dd40bc */ panic!("kuna: unstructured goto to label_102dd40bc");
        }
        v92 = v45._0_8_ as *mut u8;
        v93 = v80;
        v22 = *(v70 as *mut *mut *mut u8);
        v34 = v81;
        v94 = v82;
        v37 = v85;
        v97 = v86;
        v98 = v87;
        v35 = v88;
        v99 = v89;
        v100 = v90;
        v101 = v91;
        v49 = __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings8validate(&mut v22) as *mut u8;
        v70 = v1;
        if v49 == core::ptr::null_mut__ {
          break;
        }
// label_102dd34ec:
        v24 = v49;
        if dat_109a3e0f8 != 0 {
          v114 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v5._0_8_ = &mut v24 as [u8; 8];
          v10._8_8_ = 0;
          v10._0_8_ = v110 as u64;
          v25._0_16_ = v10._0_16_ << 0x40;
          v134 = 0x1d;
          v136 = 0x107e60e82;
          v128 = 0;
          v21 = 0;
          v129 = _delta_model_providers::customgemini_3_1_pro_previewgemini_3_5_flash_lite_;
          v42 = v16;
          v130 = v15;
          v133 = _delta_model_providers::customgemini_3_1_pro_previewgemini_3_5_flash_lite_;
          v131 = _crates_delta_model_providers_src_custom_rs_;
          v43 = v17;
          v132 = v69;
          v135 = v3;
          v139 = 0x1096743e0;
          v137 = v5 as *mut *mut u8;
          v138 = v25;
          __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v26,&mut v21);
        }
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v24);
// label_102dd3578:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsECshdRJxU4jLHg_21delta_model_providers(&mut v22);
        if v1 == v2 {
          /* kuna: unstructured goto to label_102dd40bc */ panic!("kuna: unstructured goto to label_102dd40bc");
        }
      }
      __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings11provider_id(&mut v21,&mut v22);
      v68 = v129;
      v58 = CONCAT44(v128,v21);
      v49 = v129;
      if v58 == -1 {
        /* kuna: unstructured goto to label_102dd34ec */ panic!("kuna: unstructured goto to label_102dd34ec");
      }
      v55 = v130;
      __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings19normalized_base_url(&mut v21,&mut v22);
      v20 = v130;
      v49 = v129;
      v54 = CONCAT44(v128,v21);
      if v54 == -1 {
        if v58 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v58,1);
        }
        /* kuna: unstructured goto to label_102dd34ec */ panic!("kuna: unstructured goto to label_102dd34ec");
      }
      v108 = v68;
      v109 = v55;
      v6._8_8_ = v68 as u64;
      v6._0_8_ = v58;
      v102 = v55;
      v29 = v58;
      __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEE6removeB18_EB2k_(&mut v27,v28,v6);
      v48 = v27;
      v95 = SUB168(v11._0_16_,0);
      v96 = SUB168(v11._0_16_,8);
      if v27 != 0 {
        v18 = v103;
        v11._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,v27,v103);
        v58 = SUB168(v11._0_16_,0);
        if (v58 == 0 || ((**((SUB168(v11._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), v129 != 0x16f3657d22907d6d as *mut u8 || CONCAT44(v128,v21) != -0xbb8f7d80ecf296f)) {
          /* kuna: unstructured goto to label_102dd427c */ panic!("kuna: unstructured goto to label_102dd427c");
        }
        v52 = *((v58 + 0x28) as *mut u64);
        v50 = *((v58 + 0x20) as *mut *mut ());
        if memcmp(v50,v94,v52) == 0 {
          v11._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,v48,v18);
          v58 = SUB168(v11._0_16_,0);
          if (v58 != 0 && ((**((SUB168(v11._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), v129 == 0x16f3657d22907d6d as *mut u8 && CONCAT44(v128,v21) == -0xbb8f7d80ecf296f)) {
            v60 = *((v58 + 0x40) as *mut i64);
            if v60 != v96 {
              /* kuna: unstructured goto to label_102dd38ec */ panic!("kuna: unstructured goto to label_102dd38ec");
            }
            if v60 != 0 {
              v61 = (v95 + 0x20) as *mut u64;
              v64 = (*((v58 + 0x38) as *mut i64) + 0x28) as *mut u64;
              loop {
                v52 = v64[-3];
                if (v52 != v61[-2] || (v51 = v61[-3] as *mut (), v50 = v64[-4] as *mut (), memcmp(v50,v51,v52) != 0)) {
                  /* kuna: unstructured goto to label_102dd38ec */ panic!("kuna: unstructured goto to label_102dd38ec");
                }
                v66 = &mut v64[6];
                v52 = *v64;
                if v52 != v61[1] {
                  /* kuna: unstructured goto to label_102dd38ec */ panic!("kuna: unstructured goto to label_102dd38ec");
                }
                v62 = &mut v61[6];
                v51 = *v61 as *mut ();
                v50 = v64[-1] as *mut ();
                if memcmp(v50,v51,v52) != 0 {
                  /* kuna: unstructured goto to label_102dd38ec */ panic!("kuna: unstructured goto to label_102dd38ec");
                }
                v60 -= 1;
                v61 = v62;
                v64 = v66;
                if !(v60 != 0) {
                  break;
                }
              }
            }
            v5._4_4_ = v103;
            v5._0_4_ = v27;
            v114 = v104 as *mut *const ();
            v115._0_16_ = v105._0_16_;
            v11._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,v27,v103);
            if (SUB168(v11._0_16_,0) != 0 && ((**((SUB168(v11._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), v129 == 0x16f3657d22907d6d as *mut u8 && CONCAT44(v128,v21) == -0xbb8f7d80ecf296f)) {
              v52 = __RNvXs45_Cse8sEpx4w0MC_14delta_settingsNtB6_22CustomProviderSettingsNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(SUB168(v11._0_16_,0),&mut v22);
              v24 = CONCAT71(v24._1_7_,1) as *mut u8;
              v11[0xf] = 0;
              v11._0_15_ = v25._1_15_;
              v25._0_16_ = v11._0_16_ << 8;
              v128 = ((&mut v24 as u64) >> 0x20) as u32;
              v21 = &mut v24 as u32;
              v129 = v5;
              v130 = v25 as *mut *mut u8;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,v5,_delta_model_providers::custom::CustomProviderentity_releasedinternal_error__entered_unreachable_codename_,0x2d,&mut v21,0x109673c40);
              if v25[0] & 1 != 0 {
                if v52 & 1 != 0 {
                  v129 = SUB168(v5._0_16_,8);
                  v128 = SUB164(v5._0_16_,4);
                  v21 = SUB164(v5._0_16_,0);
                  v42 = SUB168(v115._0_16_,8);
                  v130 = SUB168(v115._0_16_,0);
                  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEE6insertB2j_(v25,a1,&mut v29,&mut v21);
                  if v25._0_4_ != 0 {
                    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v25);
                    if v110 != 0xffffffffffffffff as *mut u32 {
                      v58 = *((v110 as i64 + 8) as *mut i64);
                      *((v110 as i64 + 8) as *mut i64) = v58 + -1;
                      LORelease();
                      if v58 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110,0x50,8);
                      }
                    }
                  }
                  if v54 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v54,1);
                  }
                  /* kuna: unstructured goto to label_102dd3578 */ panic!("kuna: unstructured goto to label_102dd3578");
                }
                v25._0_8_ = &mut v22 as [u8; 8];
                v24 = (v24 as u64 & 0xffffffffffffff00) as *mut u8;
                v128 = ((v25 as u64) >> 0x20) as u32;
                v21 = v25 as u32;
                v129 = v5;
                v130 = &mut v24;
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,v5,_delta_model_providers::custom::CustomProviderentity_releasedinternal_error__entered_unreachable_codename_,0x2d,&mut v21,0x109673c68);
                if v24 as u64 & 1 != 0 {
                  v46 = 0;
                  v106 = v115._0_8_;
                  v107 = v115._8_8_;
                  /* kuna: unstructured goto to label_102dd3d20 */ panic!("kuna: unstructured goto to label_102dd3d20");
                }
              }
              /* kuna: unstructured goto to label_102dd4264 */ panic!("kuna: unstructured goto to label_102dd4264");
            }
          }
          /* kuna: unstructured goto to label_102dd427c */ panic!("kuna: unstructured goto to label_102dd427c");
        }
// label_102dd38ec:
        v129 = v104;
        v128 = v103;
        v21 = v27;
        v42 = SUB168(v105._0_16_,8);
        v130 = SUB168(v105._0_16_,0);
        v24 = CONCAT71(v24._1_7_,1) as *mut u8;
        v12[0xf] = 0;
        v12._0_15_ = v5._1_15_;
        v5._0_16_ = v12._0_16_ << 8;
        v110 = &mut v21;
        v25._0_8_ = &mut v24 as [u8; 8];
        v23[0]._0_8_ = v5 as u64;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,&mut v21,_delta_model_providers::custom::CustomProviderentity_releasedinternal_error__entered_unreachable_codename_,0x2d,v25,0x109673c90);
        if v5[0] & 1 != 0 {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v21);
          if v129 != 0xffffffffffffffff as *mut u8 {
            v58 = *(&mut v129[8] as *mut i64);
            *(&mut v129[8] as *mut i64) = v58 + -1;
            LORelease();
            if v58 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,0x50,8);
            }
          }
          /* kuna: unstructured goto to label_102dd3984 */ panic!("kuna: unstructured goto to label_102dd3984");
        }
        /* kuna: unstructured goto to label_102dd4264 */ panic!("kuna: unstructured goto to label_102dd4264");
      }
// label_102dd3984:
      v68 = *a3 as *mut u8;
      *(&mut v68[0x568] as *mut i64) = *(&mut v68[0x568] as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEB1a_(v30,&mut v68[0x28]);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v31,v30);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v32,v30);
      v24 = v68;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,&mut v22);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,&mut v34);
      v47 = v101 as u8;
      if v35 != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut v35);
        v63 = CONCAT44(v128,v21) as *mut u8;
        v39._8_8_ = v130 as u64;
        v39._0_8_ = v129 as u64;
      }
      else {
        v63 = 0xffffffffffffffff as *mut u8;
      }
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCshdRJxU4jLHg_21delta_model_providers(&mut v36,&mut Stackfffffffffffffaa0);
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings19CustomModelSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCshdRJxU4jLHg_21delta_model_providers(&mut v21,&mut v37);
      v5[7] = v162;
      v5._0_7_ = v33;
      v114._7_1_ = v164;
      v114._0_7_ = v163;
      v117 = v23[0]._0_8_;
      v115[7] = v166;
      v115._0_7_ = v165;
      v116 = v110 as u64;
      v124 = v47;
      v115._8_8_ = v25._0_8_;
      v122 = v39._0_8_;
      v123 = v39._8_8_;
      v7._4_4_ = v128;
      v7._0_4_ = v21;
      v7._8_8_ = v129 as u64;
      v120 = v130;
      v121 = v63;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,v6);
      v52 = v119;
      v58 = v118;
      v60 = *v71;
      *v71 = v60 + 1;
      if v60 < 0 {
        (*(SoftwareBreakpoint(1,0x102dd42a4) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v60 = v119 * 0x48;
      if 0x1c71c71c71c71c7 < v119 {
        v56 = 0;
// label_102dd4258:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v56,v60);
        /* kuna: unstructured goto to label_102dd4264 */ panic!("kuna: unstructured goto to label_102dd4264");
      }
      if v60 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v67 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v60,8);
        v56 = 8;
        if v67 == 0 {
          /* kuna: unstructured goto to label_102dd4258 */ panic!("kuna: unstructured goto to label_102dd4258");
        }
        v25._0_8_ = v52 as [u8; 8];
      }
      else {
        v25._0_8_ = 0;
        v67 = 8;
      }
      v110 = v67 as *mut u32;
      v13._8_8_ = 0;
      v13._0_8_ = v23[0]._8_8_;
      v23[0]._0_16_ = v13._0_16_ << 0x40;
      v128 = ((v23 as u64) >> 0x20) as u32;
      v21 = v23 as u32;
      v129 = core::ptr::null_mut__;
      v130 = v67 as *mut *mut u8;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtCse8sEpx4w0MC_14delta_settings20CustomProviderHeaderENCNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2l_14CustomProvider3new0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3x_8for_each4callTNtNtNtCsfEQ4U5E6tFz_4http6header4name10HeaderNameNtNtB4F_5value11HeaderValueENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB5Z_3VecB4A_E14extend_trustedBN_E0E0EB2n_(v58,v58 + v52 * 0x30,&mut v21);
      v129 = SUB168(v25._0_16_,8);
      v128 = SUB164(v25._0_16_,4);
      v21 = SUB164(v25._0_16_,0);
      v130 = v23[0]._0_8_ as *mut *mut u8;
      v11._0_16_ = __RNvMs_Cscl3pExGUeai_11http_clientNtB4_13CustomHeaders3new(&mut v21);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,v5);
      v19 = v110;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v39,v110,v23[0]._0_8_);
      if v25._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v25._0_8_,1);
      }
      v56 = v126;
      v58 = v38;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v40,v126,v127);
      if v58 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v58,1);
      }
      v152 = __RNvXsY_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListENtNtCs8Mbv00yxnRz_4core7default7Default7defaultCshdRJxU4jLHg_21delta_model_providers();
      v163 = ((dat_109673ba0 as u64) >> 8) as [u8; 7];
      v162 = dat_109673ba0 as u8;
      v165 = ((dat_109673ba8 as u64) >> 8) as [u8; 7];
      v164 = dat_109673ba8 as u8;
      v167 = ((dat_109673bb0 as u64) >> 8) as [u8; 7];
      v166 = dat_109673bb0 as u8;
      v169 = ((dat_109673bb8 as u64) >> 8) as [u8; 7];
      v168 = dat_109673bb8 as u8;
      v134 = v119;
      v135 = v7._0_8_;
      v136 = v7._8_8_;
      v137 = v120;
      v141 = CONCAT71(v125,v124);
      v138 = v121;
      v139 = v122;
      v140 = v123;
      v128 = SUB164(v5._0_16_,4);
      v21 = SUB164(v5._0_16_,0);
      v129 = v114 as *mut u8;
      v130 = v115._0_8_ as *mut *mut u8;
      v42 = v115._8_8_ as *mut u8;
      v131 = v116 as *mut u8;
      v132 = v117;
      v43 = v36;
      v133 = v118 as *mut u8;
      v145 = v39._0_8_;
      v146 = v39._8_8_;
      v147 = v161;
      v143 = v49;
      v153 = 0;
      v154 = 0;
      v160 = 0;
      v144 = v20;
      v155 = 0;
      v156 = 0;
      v8[7] = v162;
      v8._0_7_ = v33;
      v8._8_7_ = v163;
      v8[0xf] = v164;
      v9[7] = v166;
      v9._0_7_ = v165;
      v9._8_7_ = v167;
      v157 = v168;
      v159 = 0x10;
      v142 = v54;
      v148 = v71;
      v149 = v72;
      v150 = SUB168(v11._0_16_,0);
      v151 = SUB168(v11._0_16_,8);
      v158 = v169;
      __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider14rebuild_models(&mut v21);
      __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider20refresh_settings_key(&mut v21,&mut v24);
      memcpy(v25,&mut v21,0x160);
      if v111 != -1 {
        v58 = *((v111 + 8) as *mut i64);
        *((v111 + 8) as *mut i64) = v58 + -1;
        LORelease();
        if v58 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,0x50,8);
        }
      }
      if *(&mut v68[0x148] as *mut i64) != 0 { // branch-flip
        v42 = *((*(&mut v68[0x140] as *mut i64) + *(&mut v68[0x148] as *mut i64) * 8 + -8) as *mut *mut u8);
      }
      else {
        v42 = core::ptr::null_mut__;
      }
      v131 = v31;
      v132 = v112;
      v133 = SUB168(v113,8);
      v43 = SUB168(v113,0);
      v130 = SUB168(dat_107e60730,8);
      v129 = SUB168(dat_107e60730,0);
      v21 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v68,&mut v21);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEB19_(v41,&mut v68[0x28],v30,v25);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v68);
      v46 = 1;
// label_102dd3d20:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,v6);
      v19 = v110;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,v110,v23[0]._0_8_);
      if v25._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v25._0_8_,1);
      }
      v48 = __RNvMNtNtCshdRJxU4jLHg_21delta_model_providers6custom8brandingNtB2_13KnownProvider8from_url(v94,SUB168(v73._0_16_,0));
      v63 = v92;
      v55 = v22;
      v47 = v48 as u8;
      v48 &= 0xff;
      v53 = v75; // branch-flip
      if 4 <= v48 {
        if 6 <= v48 { // branch-flip
          if v48 != 6 { // branch-flip
            v47 = 0;
            v53 = (v101 as u8) as u16;
            if v53 != 2 {
              v53 = 0xe;
            }
          }
          else {
            v74 = 0;
            v47 = 1;
          }
        }
        else if v48 != 4 { // branch-flip
          v47 = 0;
          v75 = 0x13;
          v53 = 0x13;
        }
        else {
          v47 = 1;
          v74 = 4;
        }
      }
      else if 2 <= v48 { // branch-flip
        if v48 != 2 { // branch-flip
          v47 = 1;
          v74 = 2;
        }
        else {
          v47 = 0;
          v75 = 10;
          v53 = 10;
        }
      }
      else if v48 != 0 { // branch-flip
        v47 = 0;
        v75 = 5;
        v53 = 5;
      }
      else {
        v75 = 0xc;
        v53 = 0xc;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v42,v92,v93);
      if v55 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v55,1);
      }
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v43,v41);
      v129 = SUB168(v5._0_16_,8);
      v128 = SUB164(v5._0_16_,4);
      v21 = SUB164(v5._0_16_,0);
      v130 = v115._0_8_ as *mut *mut u8;
      v136._0_2_ = CONCAT11(v74,v47);
      v136._0_4_ = CONCAT22(v53,v136 as u16);
      __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerNtNtCshdRJxU4jLHg_21delta_model_providers6custom20CustomProviderHandleEB1F_(a0,&mut v21,a3);
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEE6insertB2j_(&mut v21,a1,&mut v29,v41);
      if (v21 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v21), v129 != 0xffffffffffffffff as *mut u8)) {
        v58 = *(&mut v129[8] as *mut i64);
        *(&mut v129[8] as *mut i64) = v58 + -1;
        LORelease();
        if v58 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,0x50,8);
        }
      }
      if v54 == 0 {
        v46 = 1;
      }
      if !v46 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v54,1);
      }
      if v34 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v34,1);
      }
      if (v35 != -1 && (v35 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v35,1);
      }
      if v96 != 0 {
        v61 = (v95 + 0x20) as *mut u64;
        loop {
          if v61[-4] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61[-3],v61[-4],1);
          }
          if v61[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v61,v61[-1],1);
          }
          v61 = &mut v61[6];
          v96 -= 1;
          if !(v96 != 0) {
            break;
          }
        }
      }
      if SUB168(v73._0_16_,8) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,SUB168(v73._0_16_,8) * 0x30,8);
      }
      v54 = v98;
      v58 = v97;
      if v98 != 0 {
        v60 = 0;
        loop {
          v65 = (v58 + v60 * 0x48) as *mut i64;
          if *v65 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65[1],*v65,1);
          }
          v67 = v65[5];
          if v67 != 0 {
            v61 = (v65[4] + 8) as *mut u64;
            loop {
              if v61[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v61,v61[-1],1);
              }
              v61 = &mut v61[3];
              v67 -= 1;
              if !(v67 != 0) {
                break;
              }
            }
          }
          if v65[3] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65[4],v65[3] * 0x18,8);
          }
          v60 += 1;
          if !(v60 != v54) {
            break;
          }
        }
      }
      if v37 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v37 * 0x48,8);
      }
      if !(v1 != v2) {
        break;
      }
    }
  }
// label_102dd40bc:
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v44);
  v46 = v28._0_8_ as *mut *mut u8 != core::ptr::null_mut__;
  v134 = v76;
  if !v46 {
    v134 = 0;
  }
  v131 = (v46 as u64) as *mut u8;
  v128 = 0;
  v21 = v46 as u32;
  v129 = core::ptr::null_mut__;
  v130 = v28._0_8_ as *mut *mut u8;
  v42 = v28._8_8_ as *mut u8;
  v132 = 0;
  v43 = v28._0_8_ as *mut *mut u8;
  v133 = v28._8_8_ as *mut u8;
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEE10dying_nextB2j_(v25,&mut v21);
  if v25._0_8_ != 0 {
    loop {
      v58 = *((v25._0_8_ as i64 + (v23[0]._0_8_ * 3 + 0x2d) * 8) as *mut i64);
      v3 = *((v25._0_8_ as i64 + (v23[0]._0_8_ * 3 + 0x2e) * 8) as *mut u64);
      v69 = *((v25._0_8_ as i64 + (v23[0]._0_8_ * 3 + 0x2f) * 8) as *mut u64);
      v5._0_16_ = *((v25._0_8_ as i64 + v23[0]._0_8_ * 0x20) as *mut [u8; 16]);
      v115._0_16_ = ((v25._0_8_ as i64 + v23[0]._0_8_ * 0x20) as *mut [u8; 16])[1];
      if v58 == -1 {
        break;
      }
      v24 = CONCAT71(v24._1_7_,1) as *mut u8;
      v14[0xf] = 0;
      v14._0_15_ = v45._1_15_;
      v45._0_16_ = v14._0_16_ << 8;
      v22 = &mut v24;
      v92 = v25;
      v93 = v45;
      v25._0_16_ = v5._0_16_;
      v23[0]._0_16_ = v115._0_16_;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,v25,_delta_model_providers::custom::CustomProviderentity_releasedinternal_error__entered_unreachable_codename_,0x2d,&mut v22,0x109673cb8);
      if v45[0] & 1 == 0 {
// label_102dd4264:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109673c00);
// label_102dd4270:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10966d0d8);
// label_102dd427c:
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_model_providers::custom::CustomProviderentity_releasedinternal_error__entered_unreachable_codename_,0x2d,s_1096738d0);
        (*(SoftwareBreakpoint(1,0x102dd42a4) as *mut *const ()))();
        return;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,v3,v69);
      if v58 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v58,1);
      }
      __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry19unregister_provider(a0,&mut v22,a3);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v25);
      if v110 != 0xffffffffffffffff as *mut u32 {
        v58 = *((v110 as i64 + 8) as *mut i64);
        *((v110 as i64 + 8) as *mut i64) = v58 + -1;
        LORelease();
        if v58 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110,0x50,8);
        }
      }
      __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEE10dying_nextB2j_(v25,&mut v21);
      if !(v25._0_8_ != 0) {
        break;
      }
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCshdRJxU4jLHg_21delta_model_providers6custom14CustomProviderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB2j_(&mut v21);
  return;
}