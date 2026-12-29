// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1002c0130
// Symbol: __RNvNtCs8hsSsqM5tuH_9delta_app3app13set_app_menus
// Demangled: delta_app::app::set_app_menus

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app3app13set_app_menus(mut a0: *mut u64, mut a1: u8)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x5e8
  let mut v2: [u8; 16]; // q0 | q2 | stack - 0x180 | stack - 0x2a8 | stack - 0x2b0
  let mut v3: [u8; 16]; // q1 | stack - 0x170 | stack - 0x298 | stack - 0x29d | stack - 0x29e | stack - 0x2a0 | x9
  let mut v4: [u8; 16]; // q0 | ram 0x106fe7110 | stack - 0x640
  let mut v5: [u8; 16]; // q0 | q1
  let mut v6: [u8; 16]; // q0 | q1
  let mut v7: [u8; 16]; // q1
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x4a0 | stack - 0x4a8
  let mut v9: u64; // d0 | stack - 0x430
  let mut v10: [u8; 16]; // d0 | q0 | ram 0x106fe7110 | ram 0x106fed4e0 | ram 0x106fed4f0 | stack - 0x198 | stack - 0x1a0 | stack - 0x2d0 | stack - 0x640 | x2 | x8
  let mut v11: *mut u64; // d0 | stack - 0x198 | stack - 0x1a0 | stack - 0x2d0 | x0 | x1 | x2 | x20 | x8
  let mut v12: *mut u64; // stack - 0x630 | x8
  let mut v13: u64; // d0 | stack - 0x270
  let mut v14: u64; // q1 | stack - 0x238
  let mut v15: [u8; 24]; // stack - 0x1c8
  let mut v16: [*mut u64; 2]; // d0 | d1 | q0 | q1 | stack - 0x188 | stack - 0x190 | stack - 0x2b8 | stack - 0x2c0 | x8 | x9
  let mut v17: u64; // q0 | stack - 0x2a8
  let mut v18: [u8; 16]; // q0 | stack - 0x618
  let mut v19: u64; // stack - 0x5e8
  let mut v20: [u8; 16]; // q0 | stack - 0x5c8
  let mut v21: u64; // d0 | stack - 0x5b0
  let mut v22: u64; // d0 | stack - 0x598
  let mut v23: u64; // d0 | stack - 0x580
  let mut v24: u64; // d0 | stack - 0x568
  let mut v25: u64; // d0 | stack - 0x550
  let mut v26: u64; // d0 | stack - 0x538
  let mut v27: [u8; 16]; // d0 | q0 | stack - 0x520 | stack - 0x5c8
  let mut v28: [u8; 16]; // d0 | q0 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x500
  let mut v29: u64; // d0 | stack - 0x3f8
  let mut v30: u64; // d0 | stack - 0x3e0
  let mut v31: u64; // d0 | stack - 0x3c8
  let mut v32: u64; // d0 | stack - 0x3b0
  let mut v33: u64; // d0 | stack - 0x398
  let mut v34: u64; // d0 | stack - 0x380
  let mut v35: u64; // d0 | stack - 0x368
  let mut v36: u64; // d0 | stack - 0x350
  let mut v37: u64; // d0 | stack - 0x338
  let mut v38: u64; // d0 | stack - 0x320
  let mut v39: u64; // d0 | stack - 0x308
  let mut v40: [u8; 16]; // d0 | q0 | stack - 0x2f0 | stack - 0x3f0 | stack - 0x3f8
  let mut v41: [u8; 16]; // d0 | q0 | stack - 0x4a0 | stack - 0x4a8 | stack - 0x4e0
  let mut v42: u64; // d0 | stack - 0x1a0 | stack - 0x4a8
  let mut v43: [u8; 16]; // d0 | q0 | stack - 0x470 | stack - 0x4a0 | stack - 0x4a8
  let mut v44: u64; // q1 | stack - 0x4c8
  let mut v45: u64; // q1 | stack - 0x490
  let mut v46: u64; // q1 | stack - 0x458
  let mut v47: u64; // q1 | stack - 0x418
  let mut v48: *mut u64; // q1 | stack - 0x2b8
  let mut v49: *mut u64; // stack - 0x620 | stack - 0x628 | stack - 0x640 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x24 | x25 | x8
  let mut v50: u64; // d1 | d2 | x0
  let mut v51: *mut u64; // x0 | x1 | x20 | x8
  let mut v52: *mut u64; // x0 | x23
  let mut v53: *mut u64; // x0 | x25
  let mut v54: *mut u64; // stack - 0x198 | stack - 0x1a0 | stack - 0x640 | x0 | x1 | x10 | x2 | x24 | x8
  let mut v55: *mut u64; // x1
  let mut v56: *mut [u8; 16]; // x10 | x8
  let mut v57: i64; // x11 | x19 | x9
  let mut v58: i64; // x9
  let mut v59: i64; // x10
  let mut v60: i64; // x11
  let mut v61: *mut u64; // stack - 0x620 | x0 | x21
  let mut v62: *mut u64; // stack - 0x620 | x0 | x21 | x22 | x8
  let mut v63: u64; // q1 | q2
  let mut v64: u64; // d2
  let mut v65: u64; // q2
  let mut v66: [u8; 12]; // w1:x0
  let mut v67: *mut u64; // stack - 0x628 | x0 | x10 | x21 | x22 | x8
  let mut v68: *mut u64; // stack - 0x620 | x1 | x19 | x21 | x8
  let mut v69: u64; // stack - 0x608 | x9
  let mut v70: [u8; 16]; // d0 | q0 | stack - 0x600
  let mut v71: *mut u64; // stack - 0x5f0 | stack - 0x620 | x8
  let mut v72: u64; // d0 | stack - 0x5e0
  let mut v73: u64; // q0 | stack - 0x5d8
  let mut v74: u64; // stack - 0x5b8 | x8
  let mut v75: u64; // q0 | stack - 0x5a8
  let mut v76: u64; // stack - 0x5a0 | x8
  let mut v77: u64; // q0 | stack - 0x590
  let mut v78: u64; // stack - 0x588 | x8
  let mut v79: u64; // q0 | stack - 0x578
  let mut v80: u64; // stack - 0x570 | x8
  let mut v81: u64; // q0 | stack - 0x560
  let mut v82: u64; // stack - 0x558 | x8
  let mut v83: u64; // q0 | stack - 0x548
  let mut v84: u64; // stack - 0x540 | x8
  let mut v85: u64; // q0 | stack - 0x530
  let mut v86: u64; // stack - 0x528 | x9
  let mut v87: u64; // stack - 0x510 | stack - 0x5b8 | x8
  let mut v88: u64; // stack - 0x3e8 | stack - 0x4f0 | x10 | x8 | x9
  let mut v89: *mut u64; // d1 | stack - 0x190 | stack - 0x498 | stack - 0x4d0 | x10 | x8 | x9
  let mut v90: u64; // d0 | stack - 0x4c0
  let mut v91: u64; // q0 | stack - 0x4b8
  let mut v92: u16; // stack - 0x4b0
  let mut v93: u8; // stack - 0x4ae
  let mut v94: [u8; 5]; // stack - 0x4ad
  let mut v95: u64; // q0 | stack - 0x198 | stack - 0x4a0
  let mut v96: *mut u64; // d1 | stack - 0x190 | stack - 0x498 | x8
  let mut v97: u64; // d0 | stack - 0x488
  let mut v98: u64; // q0 | stack - 0x480
  let mut v99: u16; // stack - 0x478
  let mut v100: u8; // stack - 0x476
  let mut v101: [u8; 5]; // stack - 0x475
  let mut v102: *mut u64; // d1 | stack - 0x460 | stack - 0x498 | x8 | x9
  let mut v103: u64; // d2 | stack - 0x450
  let mut v104: u64; // q2 | stack - 0x448
  let mut v105: u16; // stack - 0x440
  let mut v106: u8; // stack - 0x43e
  let mut v107: [u8; 5]; // stack - 0x43d
  let mut v108: u64; // q0 | stack - 0x428
  let mut v109: u64; // d1 | stack - 0x420 | x8 | x9
  let mut v110: u64; // d0 | stack - 0x410
  let mut v111: u64; // q0 | stack - 0x408
  let mut v112: u16; // stack - 0x400
  let mut v113: u8; // stack - 0x3fe
  let mut v114: [u8; 5]; // stack - 0x3fd
  let mut v115: u64; // q0 | stack - 0x3f0
  let mut v116: u64; // stack - 0x3e8 | x8
  let mut v117: u64; // q0 | stack - 0x3d8
  let mut v118: u64; // stack - 0x3d0 | x8 | x9
  let mut v119: u64; // q0 | stack - 0x3c0
  let mut v120: u64; // stack - 0x3b8 | x8 | x9
  let mut v121: u64; // q0 | stack - 0x3a8
  let mut v122: u64; // stack - 0x3a0 | x8 | x9
  let mut v123: u64; // q0 | stack - 0x390
  let mut v124: u64; // stack - 0x388 | x9
  let mut v125: u64; // q0 | stack - 0x378
  let mut v126: u64; // stack - 0x370 | x8 | x9
  let mut v127: u64; // q0 | stack - 0x360
  let mut v128: u64; // stack - 0x358 | x8 | x9
  let mut v129: u64; // q0 | stack - 0x348
  let mut v130: u64; // stack - 0x340 | x8 | x9
  let mut v131: u64; // q0 | stack - 0x330
  let mut v132: u64; // stack - 0x328 | x10 | x8
  let mut v133: u64; // q0 | stack - 0x318
  let mut v134: u64; // stack - 0x310 | x8 | x9
  let mut v135: u64; // q0 | stack - 0x300
  let mut v136: u64; // stack - 0x2f8 | x10 | x8 | x9
  let mut v137: u64; // stack - 0x2e0 | stack - 0x3e8 | x10 | x8 | x9
  let mut v138: *mut u64; // d1 | stack - 0x2c0 | x8 | x9
  let mut v139: u64; // d0 | stack - 0x2b0
  let mut v140: u16; // stack - 0x2a0
  let mut v141: u8; // stack - 0x29e
  let mut v142: [u8; 5]; // stack - 0x29d
  let mut v143: u64; // stack - 0x298
  let mut v144: u16; // stack - 0x290
  let mut v145: u8; // stack - 0x28e
  let mut v146: [u8; 5]; // stack - 0x28d
  let mut v147: u64; // q0 | stack - 0x288
  let mut v148: u64; // d1 | stack - 0x280
  let mut v149: u64; // q1 | stack - 0x278
  let mut v150: u64; // q0 | stack - 0x268
  let mut v151: u64; // d1 | stack - 0x260
  let mut v152: u16; // stack - 0x258
  let mut v153: u8; // stack - 0x256
  let mut v154: [u8; 5]; // stack - 0x255
  let mut v155: u64; // d0 | stack - 0x250
  let mut v156: u64; // q0 | stack - 0x248
  let mut v157: u64; // d1 | stack - 0x240
  let mut v158: u64; // d0 | stack - 0x230
  let mut v159: u64; // q0 | stack - 0x228
  let mut v160: u16; // stack - 0x220
  let mut v161: u8; // stack - 0x21e
  let mut v162: [u8; 5]; // stack - 0x21d
  let mut v163: u64; // stack - 0x218
  let mut v164: u64; // stack - 0x1e0
  let mut v165: u64; // stack - 0x1d8
  let mut v166: u64; // stack - 0x1d0
  let mut v167: u16; // stack - 0x1b0
  let mut v168: u8; // stack - 0x1ae
  let mut v169: *mut u64; // q0 | stack - 0x198 | x0 | x1 | x2 | x20
  let mut v170: u64; // d0 | stack - 0x160
  let mut v171: u64; // q0 | stack - 0x158 | stack - 0x288
  let mut v172: u64; // d1 | stack - 0x150 | stack - 0x280
  let mut v173: u64; // q1 | stack - 0x148 | stack - 0x278
  let mut v174: u64; // d0 | stack - 0x140 | stack - 0x270
  let mut v175: u64; // q0 | stack - 0x138 | stack - 0x268
  let mut v176: u64; // d1 | stack - 0x130 | stack - 0x260
  let mut v177: u64; // q1 | stack - 0x128
  let mut v178: u64; // d0 | stack - 0x120 | stack - 0x250
  let mut v179: u64; // q0 | stack - 0x118 | stack - 0x248
  let mut v180: u64; // d1 | stack - 0x110 | stack - 0x240
  let mut v181: u64; // q1 | stack - 0x108 | stack - 0x238
  let mut v182: u64; // d0 | stack - 0x100 | stack - 0x230
  let mut v183: u64; // q0 | stack - 0x228 | stack - 0xf8
  let mut v184: u64; // stack - 0xf0 | x8
  
  v51 = (a1 as u64) as *mut u64;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut u64;
  if v49 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1002c1eec */ panic!("kuna: unstructured goto to label_1002c1eec");
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x106ff2676,0xb);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x106ff2681,0x11);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff2692,0xb);
  *v49 = 0x8000000000000003;
  v49[1] = 1;
  v49[2] = 0x109504378;
  v49[3] = v9;
  v49[4] = v108;
  v49[5] = v109;
  *(&mut v49[6] as *mut u16) = 0xff;
  *((v49 as i64 + 0x32) as *mut u8) = 0;
  v49[7] = 0x8000000000000003;
  v49[8] = 1;
  v49[9] = 0x1095043b0;
  v49[10] = v10._0_8_;
  v49[0xb] = v10._8_8_;
  v49[0xc] = v138 as u64;
  *(&mut v49[0xd] as *mut u16) = 0xff;
  *((v49 as i64 + 0x6a) as *mut u8) = 0;
  v49[0xe] = 0x8000000000000003;
  v49[0xf] = 1;
  v49[0x10] = 0x1094fd8c8;
  v4._8_8_ = v169 as u64;
  v4._0_8_ = v11 as u64;
  *(&mut v49[0x11] as *mut [u8; 16]) = v4._0_16_;
  v49[0x13] = v16[0] as u64;
  *(&mut v49[0x14] as *mut u16) = 0xff;
  *((v49 as i64 + 0xa2) as *mut u8) = 0;
  v12 = 0x3 as *mut u64;
  v67 = v49;
  v68 = 0x3 as *mut u64;
  v66 = __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current(a0);
  if (SUB124(v66,8) & 0xff == 2 && (SUB128(v66,0) & 1 == 0)) {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff269d,0xe);
    v49 = v68;
    if v68 == v12 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemE8grow_oneCs8hsSsqM5tuH_9delta_app(&mut v12);
    }
    v62 = &mut v67[v49 as i64 * 7];
    *v62 = 0x8000000000000003;
    v62[1] = 1;
    v62[2] = 0x1095043e8;
    v5._8_8_ = v169 as u64;
    v5._0_8_ = v11 as u64;
    *(&mut v62[3] as *mut [u8; 16]) = v5._0_16_;
    v62[5] = v16[0] as u64;
    *(&mut v62[6] as *mut u16) = 0xff;
    *((v62 as i64 + 0x32) as *mut u8) = 0;
    v68 = (v49 as i64 + 1) as *mut u64;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,0x106ff26ab,7);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v14,0x106fee0d8,8);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v15,0x106ff26b2,0xf);
  v10._0_16_ = dat_106fed4e0;
  v138 = 0x8000000000000000 as *mut u64;
  v147 = 0x8000000000000003;
  v148 = 1;
  v149 = 0x109504420;
  v152 = 0xff;
  v153 = 0;
  v155 = 0x8000000000000003;
  v156 = 1;
  v157 = 0x109504458;
  v160 = 0xff;
  v161 = 0;
  v163 = 0x8000000000000000;
  v164 = 0x8000000000000003;
  v165 = 1;
  v166 = 0x1094fe970;
  v167 = 0xff;
  v168 = 0;
  v61 = v68;
  v49 = a0;
  if ((v12 as i64 - v68 as i64) as u64) < 5 {
    /* kuna: unstructured goto to label_1002c1f1c */ panic!("kuna: unstructured goto to label_1002c1f1c");
  }
  loop {
    v62 = v68;
    v49 = v67;
    memcpy(&mut v11,v10,0x128);
    v54 = v11;
    if v11 != v169 {
      v58 = v62 as i64 * 7;
      v57 = v11 as i64 * 0x38 + 0x10;
      v62 = (v62 as i64 + (v169 as i64 - v11 as i64)) as *mut u64;
      v56 = &mut v49[v58] as *mut [u8; 16];
      loop {
        v11 = (v11 as i64 + 1) as *mut u64;
        v4._0_16_ = *((&mut v11 as i64 + v57) as *mut [u8; 16]);
        v50 = *((v16 as i64 + v57) as *mut u64);
        v63 = *((v16 as i64 + v57 + 8) as *mut u64);
        v64 = *(&mut v2[v57] as *mut u64);
        v65 = *(&mut v2[v57 + 8] as *mut u64);
        *(v56[3] as *mut u64) = *(&mut v3[v57] as *mut u64);
        *(v56[1] as *mut u64) = v50;
        *((v56[1] as i64 + 8) as *mut u64) = v63;
        *(v56[2] as *mut u64) = v64;
        *((v56[2] as i64 + 8) as *mut u64) = v65;
        *v56 = v4._0_16_;
        v57 += 0x38;
        v56 = (v56[3] as i64 + 8) as *mut [u8; 16];
        if !(v169 != v11) {
          break;
        }
      }
      v11 = v169;
      v54 = v169;
    }
    v68 = v62;
    __RNvXNtNtNtCs8Mbv00yxnRz_4core5array4iter10iter_innerSINtNtNtB8_3mem12maybe_uninit11MaybeUninitNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemENtB2_11PartialDrop12partial_dropCs8hsSsqM5tuH_9delta_app(v16,v54,v169);
    v50 = __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags6global(a0);
    if __RNvMNtCs5yj3heXl1W2_12delta_common13feature_flagsNtB2_12FeatureFlags13acp_available(v50) != 0 {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff26c1,0xc);
      v49 = v68;
      if v68 == v12 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemE8grow_oneCs8hsSsqM5tuH_9delta_app(&mut v12);
      }
      v54 = &mut v67[v49 as i64 * 7];
      *v54 = 0x8000000000000003;
      v54[1] = 1;
      v54[2] = 0x109504490;
      v6._8_8_ = v169 as u64;
      v6._0_8_ = v11 as u64;
      *(&mut v54[3] as *mut [u8; 16]) = v6._0_16_;
      v54[5] = v16[0] as u64;
      *(&mut v54[6] as *mut u16) = 0xff;
      *((v54 as i64 + 0x32) as *mut u8) = 0;
      v68 = (v49 as i64 + 1) as *mut u64;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,0x106ff26cd,0x14);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,0x106ff26e1,0x27);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v14,0x106ff2708,0x18);
    v4._0_16_ = dat_106fe7110;
    v10._0_16_ = dat_106fe7110;
    v138 = 0x8000000000000003 as *mut u64;
    v48 = 0x1 as *mut u64;
    v139 = 0x1095044c8;
    v144 = 0xff;
    v145 = 0;
    v147 = 0x8000000000000003;
    v148 = 1;
    v149 = 0x109504500;
    v152 = 0xff;
    v153 = 0;
    v155 = 0x8000000000000003;
    v156 = 1;
    v157 = 0x109504538;
    v160 = 0xff;
    v161 = 0;
    if ((v12 as i64 - v68 as i64) as u64) < 3 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v12,v68,3,8,0x38);
    }
    v178 = v155;
    v179 = v156;
    v180 = v157;
    v181 = v14;
    v182 = v158;
    v183 = v159;
    v184 = CONCAT53(v162,CONCAT12(v161,v160));
    v170 = CONCAT53(v146,CONCAT12(v145,v144));
    v171 = v147;
    v172 = v148;
    v173 = v149;
    v174 = v13;
    v175 = v150;
    v176 = v151;
    v177 = CONCAT53(v154,CONCAT12(v153,v152));
    v11 = v10._0_8_ as *mut u64;
    v169 = v10._8_8_ as *mut u64;
    v16[0] = v138;
    v16[1] = v48;
    v2._8_8_ = v17;
    v2._0_8_ = v139;
    v3[2] = v141;
    v3._0_2_ = v140;
    v3._3_5_ = v142;
    v3._8_8_ = v143;
    if v10._0_8_ != v10._8_8_ {
      v58 = v68 as i64 * 7;
      v57 = v10._0_8_ * 0x38 + 0x10;
      v68 = ((v68 as i64 + v10._8_8_) - v10._0_8_) as *mut u64;
      v49 = v10._0_8_ as *mut u64;
      v56 = &mut v67[v58] as *mut [u8; 16];
      loop {
        v49 = (v49 as i64 + 1) as *mut u64;
        v5._0_16_ = *((&mut v11 as i64 + v57) as *mut [u8; 16]);
        v6._0_16_ = *((v16 as i64 + v57) as *mut [u8; 16]);
        v50 = *(&mut v2[v57] as *mut u64);
        v63 = *(&mut v2[v57 + 8] as *mut u64);
        *(v56[3] as *mut u64) = *(&mut v3[v57] as *mut u64);
        v56[1] = v6._0_16_;
        *(v56[2] as *mut u64) = v50;
        *((v56[2] as i64 + 8) as *mut u64) = v63;
        *v56 = v5._0_16_;
        v57 += 0x38;
        v56 = (v56[3] as i64 + 8) as *mut [u8; 16];
        if !(v10._8_8_ as *mut u64 != v49) {
          break;
        }
      }
      v11 = v10._8_8_ as *mut u64;
    }
    __RNvXNtNtNtCs8Mbv00yxnRz_4core5array4iter10iter_innerSINtNtNtB8_3mem12maybe_uninit11MaybeUninitNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemENtB2_11PartialDrop12partial_dropCs8hsSsqM5tuH_9delta_app(v16,v11,v10._8_8_);
    v66 = __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current(a0);
    v49 = v51;
    v54 = a0;
    if SUB124(v66,8) & 0xff != 2 {
      /* kuna: unstructured goto to label_1002c07f0 */ panic!("kuna: unstructured goto to label_1002c07f0");
    }
    if SUB128(v66,0) & 1 != 0 {
      /* kuna: unstructured goto to label_1002c07f0 */ panic!("kuna: unstructured goto to label_1002c07f0");
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,0x106ff2720,0x12);
    v49 = v68;
    if v68 == v12 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemE8grow_oneCs8hsSsqM5tuH_9delta_app(&mut v12);
    }
    v62 = &mut v67[v49 as i64 * 7];
    v61 = 0x8000000000000003 as *mut u64;
    *v62 = 0x8000000000000003;
    v62[1] = 1;
    v62[2] = 0x109504570;
    *(&mut v62[3] as *mut [u8; 16]) = v18._0_16_;
    v62[5] = v69;
    *(&mut v62[6] as *mut u8) = 0xff;
    *((v62 as i64 + 0x31) as *mut u8) = v51 as u8;
    *((v62 as i64 + 0x32) as *mut u8) = 0;
    v68 = (v49 as i64 + 1) as *mut u64;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,0x106ff2732,10);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v14,0x106ff273c,0xb);
    v10._0_16_ = v4._0_16_;
    v138 = 0x8000000000000000 as *mut u64;
    v147 = 0x8000000000000003;
    v148 = 1;
    v149 = 0x1094fe0b0;
    v152 = 0xff;
    v153 = 0;
    v155 = 0x8000000000000003;
    v156 = 1;
    v157 = 0x1094fdb70;
    v160 = 0xff;
    v161 = 0;
    v49 = v68;
    if ((v12 as i64 - v68 as i64) as u64) < 3 {
      /* kuna: unstructured goto to label_1002c1f80 */ panic!("kuna: unstructured goto to label_1002c1f80");
    }
    loop {
      v178 = v155;
      v179 = v156;
      v180 = v157;
      v181 = v14;
      v182 = v158;
      v183 = v159;
      v184 = CONCAT53(v162,CONCAT12(v161,v160));
      v170 = CONCAT53(v146,CONCAT12(v145,v144));
      v171 = v147;
      v172 = v148;
      v173 = v149;
      v174 = v13;
      v175 = v150;
      v176 = v151;
      v177 = CONCAT53(v154,CONCAT12(v153,v152));
      v11 = v10._0_8_ as *mut u64;
      v169 = v10._8_8_ as *mut u64;
      v16[0] = v138;
      v16[1] = v48;
      v2._8_8_ = v17;
      v2._0_8_ = v139;
      v3[2] = v141;
      v3._0_2_ = v140;
      v3._3_5_ = v142;
      v3._8_8_ = v143;
      if v10._0_8_ != v10._8_8_ {
        v58 = v68 as i64 * 7;
        v57 = v10._0_8_ * 0x38 + 0x10;
        v68 = ((v68 as i64 + v10._8_8_) - v10._0_8_) as *mut u64;
        v49 = v10._0_8_ as *mut u64;
        v56 = &mut v67[v58] as *mut [u8; 16];
        loop {
          v49 = (v49 as i64 + 1) as *mut u64;
          v4._0_16_ = *((&mut v11 as i64 + v57) as *mut [u8; 16]);
          v5._0_16_ = *((v16 as i64 + v57) as *mut [u8; 16]);
          v50 = *(&mut v2[v57] as *mut u64);
          v63 = *(&mut v2[v57 + 8] as *mut u64);
          *(v56[3] as *mut u64) = *(&mut v3[v57] as *mut u64);
          v56[1] = v5._0_16_;
          *(v56[2] as *mut u64) = v50;
          *((v56[2] as i64 + 8) as *mut u64) = v63;
          *v56 = v4._0_16_;
          v57 += 0x38;
          v56 = (v56[3] as i64 + 8) as *mut [u8; 16];
          if !(v10._8_8_ as *mut u64 != v49) {
            break;
          }
        }
        v11 = v10._8_8_ as *mut u64;
      }
      __RNvXNtNtNtCs8Mbv00yxnRz_4core5array4iter10iter_innerSINtNtNtB8_3mem12maybe_uninit11MaybeUninitNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemENtB2_11PartialDrop12partial_dropCs8hsSsqM5tuH_9delta_app(v16,v11,v10._8_8_);
      v49 = v51;
      v62 = v61;
      v54 = a0;
// label_1002c07f0:
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,0x106ff2747,10);
      v10._0_16_ = dat_106fed4f0;
      v138 = 0x8000000000000000 as *mut u64;
      v147 = 0x8000000000000003;
      v148 = 1;
      v149 = 0x1094fe0e8;
      v152 = 0xff;
      v153 = 0;
      if ((v12 as i64 - v68 as i64) as u64) < 2 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v12,v68,2,8,0x38);
      }
      v170 = CONCAT53(v146,CONCAT12(v145,v144));
      v171 = v147;
      v172 = v148;
      v173 = v149;
      v174 = v13;
      v175 = v150;
      v176 = v151;
      v177 = CONCAT53(v154,CONCAT12(v153,v152));
      v11 = v10._0_8_ as *mut u64;
      v169 = v10._8_8_ as *mut u64;
      v16[0] = v138;
      v16[1] = v48;
      v2._8_8_ = v17;
      v2._0_8_ = v139;
      v3[2] = v141;
      v3._0_2_ = v140;
      v3._3_5_ = v142;
      v3._8_8_ = v143;
      if v10._0_8_ != v10._8_8_ {
        v58 = v68 as i64 * 7;
        v57 = v10._0_8_ * 0x38 + 0x10;
        v68 = (v68 as i64 + (v10._8_8_ - v10._0_8_)) as *mut u64;
        v51 = v10._0_8_ as *mut u64;
        v56 = &mut v67[v58] as *mut [u8; 16];
        loop {
          v51 = (v51 as i64 + 1) as *mut u64;
          v4._0_16_ = *((&mut v11 as i64 + v57) as *mut [u8; 16]);
          v5._0_16_ = *((v16 as i64 + v57) as *mut [u8; 16]);
          v50 = *(&mut v2[v57] as *mut u64);
          v63 = *(&mut v2[v57 + 8] as *mut u64);
          *(v56[3] as *mut u64) = *(&mut v3[v57] as *mut u64);
          v56[1] = v5._0_16_;
          *(v56[2] as *mut u64) = v50;
          *((v56[2] as i64 + 8) as *mut u64) = v63;
          *v56 = v4._0_16_;
          v57 += 0x38;
          v56 = (v56[3] as i64 + 8) as *mut [u8; 16];
          if !(v10._8_8_ as *mut u64 != v51) {
            break;
          }
        }
        v11 = v10._8_8_ as *mut u64;
      }
      __RNvXNtNtNtCs8Mbv00yxnRz_4core5array4iter10iter_innerSINtNtNtB8_3mem12maybe_uninit11MaybeUninitNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemENtB2_11PartialDrop12partial_dropCs8hsSsqM5tuH_9delta_app(v16,v11,v10._8_8_);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x150,8) as *mut u64;
      v61 = v62;
      a0 = v54;
      if v51 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1002c1ef8 */ panic!("kuna: unstructured goto to label_1002c1ef8");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v19,0x106ff2751,5);
      v70._8_8_ = v67 as u64;
      v70._0_8_ = v12 as u64;
      v71 = v68;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v20,_FileEditUndoRedoCopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x6c8,8) as *mut u64;
      v49 = v54;
      if v61 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1002c1f04 */ panic!("kuna: unstructured goto to label_1002c1f04");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v21,0x106feeeb4,10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x106fed6f0,0x10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v23,0x106ff2756,0x19);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v24,0x106ff276f,0xd);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v25,0x106ff277c,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v26,0x106ff2793,0xb);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v27,0x106ff279e,0xf);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v28,0x106ff27ad,0x16);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v29,0x106ff27c3,0xd);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x106ff27d0,0xd);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v31,0x106ff27dd,0xe);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v32,0x106ff27eb,0xb);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v33,0x106ff27f6,0xb);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v34,0x106ff2801,0xc);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v35,0x106ff280d,0xf);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v36,0x106ff281c,0xb);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v37,0x106ff2827,0x12);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v38,0x106ff2839,10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v39,0x106ff2843,0xc);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v40,0x106ff284f,0x16);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v41,0x106ff2865,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v42,0x106ff287c,0x13);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v43,0x106ff288f,0xe);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x106ff289d,0xe);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x106ff28ab,0x16);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff28c1,0xc);
      a0 = 0x1 as *mut u64;
      *v61 = 0x8000000000000003;
      v61[1] = 1;
      v61[2] = 0x1094fe120;
      v61[3] = v21;
      v61[4] = v75;
      v61[5] = v76;
      *(&mut v61[6] as *mut u16) = 0xff;
      *((v61 as i64 + 0x32) as *mut u8) = 0;
      v61[7] = 0x8000000000000003;
      v61[8] = 1;
      v61[9] = 0x1094fdcc0;
      v61[10] = v22;
      v61[0xb] = v77;
      v61[0xc] = v78;
      *(&mut v61[0xd] as *mut u16) = 0xff;
      *((v61 as i64 + 0x6a) as *mut u8) = 0;
      v61[0xe] = 0x8000000000000003;
      v61[0xf] = 1;
      v61[0x10] = 0x1095045a8;
      v61[0x11] = v23;
      v61[0x12] = v79;
      v61[0x13] = v80;
      *(&mut v61[0x14] as *mut u16) = 0xff;
      *((v61 as i64 + 0xa2) as *mut u8) = 0;
      v61[0x15] = 0x8000000000000003;
      v61[0x16] = 1;
      v61[0x17] = 0x1094fdc18;
      v61[0x18] = v24;
      v61[0x19] = v81;
      v61[0x1a] = v82;
      *(&mut v61[0x1b] as *mut u16) = 0xff;
      *((v61 as i64 + 0xda) as *mut u8) = 0;
      v61[0x1c] = 0x8000000000000003;
      v61[0x1d] = 1;
      v61[0x1e] = 0x1095045e0;
      v61[0x21] = v84;
      v61[0x1f] = v25;
      v61[0x20] = v83;
      *(&mut v61[0x22] as *mut u16) = 0xff;
      *((v61 as i64 + 0x112) as *mut u8) = 0;
      v61[0x23] = 0x8000000000000000;
      v61[0x2a] = 0x8000000000000003;
      v61[0x2b] = 1;
      v61[0x2c] = 0x1094fdbe0;
      v61[0x2f] = v86;
      v61[0x2d] = v26;
      v61[0x2e] = v85;
      *(&mut v61[0x30] as *mut u16) = 0xff;
      *((v61 as i64 + 0x182) as *mut u8) = 0;
      v61[0x31] = 0x8000000000000003;
      v61[0x32] = 1;
      v61[0x33] = 0x1094fdd68;
      v61[0x36] = v87;
      v61[0x34] = v27._0_8_;
      v61[0x35] = v27._8_8_;
      *(&mut v61[0x37] as *mut u16) = 0xff;
      *((v61 as i64 + 0x1ba) as *mut u8) = 0;
      v61[0x38] = 0x8000000000000003;
      v61[0x39] = 1;
      v61[0x3a] = 0x1094fe318;
      v61[0x3d] = v88;
      v61[0x3b] = v28._0_8_;
      v61[0x3c] = v28._8_8_;
      *(&mut v61[0x3e] as *mut u16) = 0xff;
      *((v61 as i64 + 0x1f2) as *mut u8) = 0;
      v61[0x3f] = 0x8000000000000003;
      v61[0x40] = 1;
      v61[0x41] = 0x1094fdb00;
      v61[0x44] = v116;
      v61[0x42] = v29;
      v61[0x43] = v115;
      *(&mut v61[0x45] as *mut u16) = 0xff;
      *((v61 as i64 + 0x22a) as *mut u8) = 0;
      v61[0x46] = 0x8000000000000003;
      v61[0x47] = 1;
      v61[0x48] = 0x109504618;
      v61[0x4b] = v118;
      v61[0x49] = v30;
      v61[0x4a] = v117;
      *(&mut v61[0x4c] as *mut u16) = 0xff;
      *((v61 as i64 + 0x262) as *mut u8) = 0;
      v61[0x4d] = 0x8000000000000003;
      v61[0x4e] = 1;
      v61[0x4f] = 0x109504650;
      v61[0x52] = v120;
      v61[0x50] = v31;
      v61[0x51] = v119;
      *(&mut v61[0x53] as *mut u16) = 0xff;
      *((v61 as i64 + 0x29a) as *mut u8) = 0;
      v61[0x54] = 0x8000000000000003;
      v61[0x55] = 1;
      v61[0x56] = 0x109504688;
      v61[0x59] = v122;
      v61[0x57] = v32;
      v61[0x58] = v121;
      *(&mut v61[0x5a] as *mut u16) = 0xff;
      *((v61 as i64 + 0x2d2) as *mut u8) = 0;
      v61[0x5b] = 0x8000000000000000;
      v61[0x62] = 0x8000000000000003;
      v61[99] = 1;
      v61[100] = 0x1095046c0;
      v61[0x67] = v124;
      v61[0x65] = v33;
      v61[0x66] = v123;
      *(&mut v61[0x68] as *mut u16) = 0xff;
      *((v61 as i64 + 0x342) as *mut u8) = 0;
      v61[0x69] = 0x8000000000000003;
      v61[0x6a] = 1;
      v61[0x6b] = 0x1094fe350;
      v61[0x6e] = v126;
      v61[0x6c] = v34;
      v61[0x6d] = v125;
      *(&mut v61[0x6f] as *mut u16) = 0xff;
      *((v61 as i64 + 0x37a) as *mut u8) = 0;
      v61[0x70] = 0x8000000000000000;
      v61[0x77] = 0x8000000000000003;
      v61[0x78] = 1;
      v61[0x79] = 0x1094fdf28;
      v61[0x7c] = v128;
      v61[0x7a] = v35;
      v61[0x7b] = v127;
      *(&mut v61[0x7d] as *mut u16) = 0xff;
      *((v61 as i64 + 0x3ea) as *mut u8) = 0;
      v61[0x7e] = 0x8000000000000003;
      v61[0x7f] = 1;
      v61[0x80] = 0x1094fdd30;
      v61[0x83] = v130;
      v61[0x81] = v36;
      v61[0x82] = v129;
      *(&mut v61[0x84] as *mut u16) = 0xff;
      *((v61 as i64 + 0x422) as *mut u8) = 0;
      v61[0x85] = 0x8000000000000003;
      v61[0x86] = 1;
      v61[0x87] = 0x1094fe040;
      v61[0x8a] = v132;
      v61[0x88] = v37;
      v61[0x89] = v131;
      *(&mut v61[0x8b] as *mut u16) = 0xff;
      *((v61 as i64 + 0x45a) as *mut u8) = 0;
      v61[0x8c] = 0x8000000000000000;
      v61[0x93] = 0x8000000000000003;
      v61[0x94] = 1;
      v61[0x95] = 0x1095046f8;
      v61[0x98] = v134;
      v61[0x96] = v38;
      v61[0x97] = v133;
      *(&mut v61[0x99] as *mut u16) = 0xff;
      *((v61 as i64 + 0x4ca) as *mut u8) = 0;
      v61[0x9a] = 0x8000000000000003;
      v61[0x9b] = 1;
      v61[0x9c] = 0x109504730;
      v61[0x9f] = v136;
      v61[0x9d] = v39;
      v61[0x9e] = v135;
      *(&mut v61[0xa0] as *mut u16) = 0xff;
      *((v61 as i64 + 0x502) as *mut u8) = 0;
      v61[0xa1] = 0x8000000000000003;
      v61[0xa2] = 1;
      v61[0xa3] = 0x1094fdf60;
      v61[0xa6] = v137;
      v61[0xa4] = v40._0_8_;
      v61[0xa5] = v40._8_8_;
      *(&mut v61[0xa7] as *mut u16) = 0xff;
      *((v61 as i64 + 0x53a) as *mut u8) = 0;
      v61[0xa8] = 0x8000000000000003;
      v61[0xa9] = 1;
      v61[0xaa] = 0x1094fdfd0;
      v61[0xad] = v89 as u64;
      v61[0xab] = v41._0_8_;
      v61[0xac] = v41._8_8_;
      *(&mut v61[0xae] as *mut u16) = 0xff;
      *((v61 as i64 + 0x572) as *mut u8) = 0;
      v61[0xaf] = 0x8000000000000003;
      v61[0xb0] = 1;
      v61[0xb1] = 0x109504768;
      v61[0xb4] = v96 as u64;
      v61[0xb2] = v42;
      v61[0xb3] = v95;
      *(&mut v61[0xb5] as *mut u16) = 0xff;
      *((v61 as i64 + 0x5aa) as *mut u8) = 0;
      v61[0xb6] = 0x8000000000000003;
      v61[0xb7] = 1;
      v61[0xb8] = 0x1095047a0;
      v61[0xbb] = v102 as u64;
      v61[0xb9] = v43._0_8_;
      v61[0xba] = v43._8_8_;
      *(&mut v61[0xbc] as *mut u16) = 0xff;
      *((v61 as i64 + 0x5e2) as *mut u8) = 0;
      v61[0xbd] = 0x8000000000000003;
      v61[0xbe] = 1;
      v61[0xbf] = 0x1094fdc50;
      v61[0xc2] = v109;
      v61[0xc0] = v9;
      v61[0xc1] = v108;
      *(&mut v61[0xc3] as *mut u16) = 0xff;
      *((v61 as i64 + 0x61a) as *mut u8) = 0;
      v61[0xc4] = 0x8000000000000003;
      v61[0xc5] = 1;
      v61[0xc6] = 0x1094fdeb8;
      v61[0xc9] = v138 as u64;
      v61[199] = v10._0_8_;
      v61[200] = v10._8_8_;
      *(&mut v61[0xca] as *mut u16) = 0xff;
      *((v61 as i64 + 0x652) as *mut u8) = 0;
      v61[0xcb] = 0x8000000000000000;
      v61[0xd2] = 0x8000000000000003;
      v61[0xd3] = 1;
      v61[0xd4] = 0x1094fdba8;
      v61[0xd7] = v16[0] as u64;
      v61[0xd5] = v11 as u64;
      v61[0xd6] = v169 as u64;
      *(&mut v61[0xd8] as *mut u16) = 0xff;
      *((v61 as i64 + 0x6c2) as *mut u8) = 0;
      v87 = v74;
      v27._0_16_ = v20._0_16_;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v29,_EditUndoRedoCopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x508,8) as *mut u64;
      if v62 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1002c1ee0 */ panic!("kuna: unstructured goto to label_1002c1ee0");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v44,_UndoRedoCopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4);
      v89 = 0x109507750 as *mut u64;
      v92 = 4;
      v93 = 0;
      v41._8_8_ = 1;
      v41._0_8_ = 0x8000000000000003;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v45,_RedoCopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4);
      v95 = 1;
      v96 = 0x109507718 as *mut u64;
      v99 = 5;
      v100 = 0;
      v42 = 0x8000000000000003;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v46,0x106ff28cd,3);
      v102 = 0x1095076a8 as *mut u64;
      v105 = 0;
      v106 = 0;
      v43._8_8_ = 1;
      v43._0_8_ = 0x8000000000000003;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v47,_CopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4);
      v109 = 0x1095076e0;
      v112 = 1;
      v113 = 0;
      v108 = 1;
      v9 = 0x8000000000000003;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v48,0x106ff28d0,5);
      v138 = 0x109507788 as *mut u64;
      v140 = 2;
      v141 = 0;
      v10._8_8_ = 1;
      v10._0_8_ = 0x8000000000000003;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v16[1],0x106ff28d5,10);
      v16[0] = 0x1095077c0 as *mut u64;
      v3._0_3_ = 3;
      v169 = 0x1 as *mut u64;
      v11 = 0x8000000000000003 as *mut u64;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,_FindViewLeftDownZoomHelpctrlJOINleftopen__,4);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v31,0x106ff28df,9);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v32,0x106ff28e8,0xd);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v33,0x106ff28f5,0x16);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v34,0x106ff290b,0x14);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v35,0x106ff291f,0xe);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v36,0x106ff292d,0x1d);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v37,0x106ff294a,0x13);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v38,0x106ff295d,0x13);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v39,0x106ff2970,0x18);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v40,0x106ff2988,0xf);
      *v62 = v41._0_8_;
      v62[1] = v41._8_8_;
      v62[2] = v89 as u64;
      v62[3] = v44;
      v62[4] = v90;
      v62[5] = v91;
      v62[6] = CONCAT53(v94,CONCAT12(v93,v92));
      v62[7] = v42;
      v62[8] = v95;
      v62[9] = v96 as u64;
      v62[10] = v45;
      v62[0xb] = v97;
      v62[0xc] = v98;
      v62[0xd] = CONCAT53(v101,CONCAT12(v100,v99));
      v62[0xe] = 0x8000000000000000;
      v62[0x1b] = CONCAT53(v107,CONCAT12(v106,v105));
      v62[0x19] = v103;
      v62[0x1a] = v104;
      v62[0x17] = v102 as u64;
      v62[0x18] = v46;
      v62[0x15] = v43._0_8_;
      v62[0x16] = v43._8_8_;
      v62[0x1c] = v9;
      v62[0x1d] = v108;
      v62[0x1e] = v109;
      v62[0x1f] = v47;
      v62[0x20] = v110;
      v62[0x21] = v111;
      v62[0x22] = CONCAT53(v114,CONCAT12(v113,v112));
      v62[0x25] = v138 as u64;
      v62[0x26] = v48 as u64;
      v62[0x27] = v139;
      v62[0x28] = v17;
      v62[0x23] = v10._0_8_;
      v62[0x24] = v10._8_8_;
      v62[0x29] = CONCAT53(v142,CONCAT12(v141,v140));
      v62[0x2a] = 0x8000000000000000;
      v7._8_8_ = v169 as u64;
      v7._0_8_ = v11 as u64;
      v62[0x33] = v16[0] as u64;
      v62[0x34] = v16[1] as u64;
      *(&mut v62[0x35] as *mut [u8; 16]) = v2._0_16_;
      *(&mut v62[0x31] as *mut [u8; 16]) = v7._0_16_;
      v62[0x37] = v3._0_8_;
      v62[0x38] = 0x8000000000000000;
      v62[0x3f] = 0x8000000000000003;
      v62[0x40] = 1;
      v62[0x41] = 0x1095047d8;
      v62[0x44] = v118;
      v62[0x42] = v30;
      v62[0x43] = v117;
      *(&mut v62[0x45] as *mut u16) = 0xff;
      *((v62 as i64 + 0x22a) as *mut u8) = 0;
      v62[0x46] = 0x8000000000000003;
      v62[0x47] = 1;
      v62[0x48] = 0x109504810;
      v62[0x4b] = v120;
      v62[0x49] = v31;
      v62[0x4a] = v119;
      *(&mut v62[0x4c] as *mut u16) = 0xff;
      *((v62 as i64 + 0x262) as *mut u8) = 0;
      v62[0x4d] = 0x8000000000000003;
      v62[0x4e] = 1;
      v62[0x4f] = 0x109504848;
      v62[0x52] = v122;
      v62[0x50] = v32;
      v62[0x51] = v121;
      *(&mut v62[0x53] as *mut u16) = 0xff;
      *((v62 as i64 + 0x29a) as *mut u8) = 0;
      v62[0x54] = 0x8000000000000003;
      v62[0x55] = 1;
      v62[0x56] = 0x109504880;
      v62[0x59] = v124;
      v62[0x57] = v33;
      v62[0x58] = v123;
      *(&mut v62[0x5a] as *mut u16) = 0xff;
      *((v62 as i64 + 0x2d2) as *mut u8) = 0;
      v62[0x5b] = 0x8000000000000000;
      v62[0x62] = 0x8000000000000003;
      v62[99] = 1;
      v62[100] = 0x1095048b8;
      v62[0x67] = v126;
      v62[0x65] = v34;
      v62[0x66] = v125;
      *(&mut v62[0x68] as *mut u16) = 0xff;
      *((v62 as i64 + 0x342) as *mut u8) = 0;
      v62[0x69] = 0x8000000000000003;
      v62[0x6a] = 1;
      v62[0x6b] = 0x1095048f0;
      v62[0x6e] = v128;
      v62[0x6c] = v35;
      v62[0x6d] = v127;
      *(&mut v62[0x6f] as *mut u16) = 0xff;
      *((v62 as i64 + 0x37a) as *mut u8) = 0;
      v62[0x70] = 0x8000000000000000;
      v62[0x77] = 0x8000000000000003;
      v62[0x78] = 1;
      v62[0x79] = 0x109504928;
      v62[0x7c] = v130;
      v62[0x7a] = v36;
      v62[0x7b] = v129;
      *(&mut v62[0x7d] as *mut u16) = 0xff;
      *((v62 as i64 + 0x3ea) as *mut u8) = 0;
      v62[0x7e] = 0x8000000000000000;
      v62[0x85] = 0x8000000000000003;
      v62[0x86] = 1;
      v62[0x87] = 0x109504960;
      v62[0x8a] = v132;
      v62[0x88] = v37;
      v62[0x89] = v131;
      *(&mut v62[0x8b] as *mut u16) = 0xff;
      *((v62 as i64 + 0x45a) as *mut u8) = 0;
      v62[0x8c] = 0x8000000000000003;
      v62[0x8d] = 1;
      v62[0x8e] = 0x109504998;
      v62[0x91] = v134;
      v62[0x8f] = v38;
      v62[0x90] = v133;
      *(&mut v62[0x92] as *mut u16) = 0xff;
      *((v62 as i64 + 0x492) as *mut u8) = 0;
      v62[0x93] = 0x8000000000000003;
      v62[0x94] = 1;
      v62[0x95] = 0x1095049d0;
      v62[0x98] = v136;
      v62[0x96] = v39;
      v62[0x97] = v135;
      *(&mut v62[0x99] as *mut u16) = 0xff;
      *((v62 as i64 + 0x4ca) as *mut u8) = 0;
      v62[0x9a] = 0x8000000000000003;
      v62[0x9b] = 1;
      v62[0x9c] = 0x109504a08;
      v62[0x9f] = v137;
      v62[0x9d] = v40._0_8_;
      v62[0x9e] = v40._8_8_;
      *(&mut v62[0xa0] as *mut u16) = 0xff;
      *((v62 as i64 + 0x502) as *mut u8) = 0;
      v28._8_8_ = v115;
      v28._0_8_ = v29;
      v88 = v116;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v29,_ViewLeftDownZoomHelpctrlJOINleftopen__,4);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x508,8) as *mut u64;
      if v52 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1002c1ee0 */ panic!("kuna: unstructured goto to label_1002c1ee0");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x106ff2997,0x12);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v31,0x106ff29a9,0x18);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v32,0x106ff29c1,7);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v33,0x106fee0e0,8);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v34,0x106ff29c8,10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v35,0x106ff29d2,0x15);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v36,0x106ff29e7,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v37,0x106fed700,0x10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v38,0x106ff29fe,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v39,0x106ff2a15,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v40,0x106ff2a2c,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v42,0x106ff2a43,10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe0,8) as *mut u64;
      if v49 == core::ptr::null_mut__ {
        break;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v43,_LeftDownZoomHelpctrlJOINleftopen__,4);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x106ff2a4d,5);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x106ff2a52,2);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,_DownZoomHelpctrlJOINleftopen__,4);
      *v49 = 0x8000000000000003;
      v49[1] = 1;
      v49[2] = 0x109504c38;
      v49[3] = v43._0_8_;
      v49[4] = v43._8_8_;
      v49[5] = v102 as u64;
      *(&mut v49[6] as *mut u16) = 0xff;
      *((v49 as i64 + 0x32) as *mut u8) = 0;
      v49[7] = 0x8000000000000003;
      v49[8] = 1;
      v49[9] = 0x109504c70;
      v49[10] = v9;
      v49[0xb] = v108;
      v49[0xc] = v109;
      *(&mut v49[0xd] as *mut u16) = 0xff;
      *((v49 as i64 + 0x6a) as *mut u8) = 0;
      v49[0xe] = 0x8000000000000003;
      v49[0xf] = 1;
      v49[0x10] = 0x109504ca8;
      v49[0x11] = v10._0_8_;
      v49[0x12] = v10._8_8_;
      v49[0x13] = v138 as u64;
      *(&mut v49[0x14] as *mut u16) = 0xff;
      *((v49 as i64 + 0xa2) as *mut u8) = 0;
      v49[0x15] = 0x8000000000000003;
      v49[0x16] = 1;
      v49[0x17] = 0x109504ce0;
      v49[0x18] = v11 as u64;
      v49[0x19] = v169 as u64;
      v49[0x1a] = v16[0] as u64;
      *(&mut v49[0x1b] as *mut u16) = 0xff;
      *((v49 as i64 + 0xda) as *mut u8) = 0;
      v41._8_8_ = v95;
      v41._0_8_ = v42;
      v89 = v96;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v42,0x106ff2a54,9);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe0,8) as *mut u64;
      a0 = v49;
      if v53 == core::ptr::null_mut__ {
        break;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v43,_LeftDownZoomHelpctrlJOINleftopen__,4);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x106ff2a4d,5);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x106ff2a52,2);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,_DownZoomHelpctrlJOINleftopen__,4);
      *v53 = 0x8000000000000003;
      v53[1] = 1;
      v53[2] = 0x109504d18;
      v53[3] = v43._0_8_;
      v53[4] = v43._8_8_;
      v53[5] = v102 as u64;
      *(&mut v53[6] as *mut u16) = 0xff;
      *((v53 as i64 + 0x32) as *mut u8) = 0;
      v53[7] = 0x8000000000000003;
      v53[8] = 1;
      v53[9] = 0x109504d50;
      v53[10] = v9;
      v53[0xb] = v108;
      v53[0xc] = v109;
      *(&mut v53[0xd] as *mut u16) = 0xff;
      *((v53 as i64 + 0x6a) as *mut u8) = 0;
      v53[0xe] = 0x8000000000000003;
      v53[0xf] = 1;
      v53[0x10] = 0x109504d88;
      v53[0x11] = v10._0_8_;
      v53[0x12] = v10._8_8_;
      v53[0x13] = v138 as u64;
      *(&mut v53[0x14] as *mut u16) = 0xff;
      *((v53 as i64 + 0xa2) as *mut u8) = 0;
      v53[0x15] = 0x8000000000000003;
      v53[0x16] = 1;
      v53[0x17] = 0x109504dc0;
      v53[0x18] = v11 as u64;
      v53[0x19] = v169 as u64;
      v53[0x1a] = v16[0] as u64;
      *(&mut v53[0x1b] as *mut u16) = 0xff;
      *((v53 as i64 + 0xda) as *mut u8) = 0;
      v43._8_8_ = v95;
      v43._0_8_ = v42;
      v102 = v96;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x106ff2a5d,0x17);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x106ff2a74,0x1a);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff2a8e,0x1a);
      *v52 = 0x8000000000000003;
      v52[1] = 1;
      v52[2] = 0x1094fe200;
      v52[3] = v30;
      v52[4] = v117;
      v52[5] = v118;
      *(&mut v52[6] as *mut u16) = 0xff;
      *((v52 as i64 + 0x32) as *mut u8) = 0;
      v52[7] = 0x8000000000000003;
      v52[8] = 1;
      v52[9] = 0x1094fe3c0;
      v52[10] = v31;
      v52[0xb] = v119;
      v52[0xc] = v120;
      *(&mut v52[0xd] as *mut u16) = 0xff;
      *((v52 as i64 + 0x6a) as *mut u8) = 0;
      v52[0xe] = 0x8000000000000000;
      v52[0x15] = 0x8000000000000003;
      v52[0x16] = 1;
      v52[0x17] = 0x109504a40;
      v52[0x18] = v32;
      v52[0x19] = v121;
      v52[0x1a] = v122;
      *(&mut v52[0x1b] as *mut u16) = 0xff;
      *((v52 as i64 + 0xda) as *mut u8) = 0;
      v52[0x1c] = 0x8000000000000003;
      v52[0x1d] = 1;
      v52[0x1e] = 0x109504a78;
      v52[0x1f] = v33;
      v52[0x20] = v123;
      v52[0x21] = v124;
      *(&mut v52[0x22] as *mut u16) = 0xff;
      *((v52 as i64 + 0x112) as *mut u8) = 0;
      v52[0x23] = 0x8000000000000003;
      v52[0x24] = 1;
      v52[0x25] = 0x109504ab0;
      v52[0x28] = v126;
      v52[0x26] = v34;
      v52[0x27] = v125;
      *(&mut v52[0x29] as *mut u16) = 0xff;
      *((v52 as i64 + 0x14a) as *mut u8) = 0;
      v52[0x2a] = 0x8000000000000000;
      v52[0x31] = 0x8000000000000003;
      v52[0x32] = 1;
      v52[0x33] = 0x109504ae8;
      v52[0x36] = v128;
      v52[0x34] = v35;
      v52[0x35] = v127;
      *(&mut v52[0x37] as *mut u16) = 0xff;
      *((v52 as i64 + 0x1ba) as *mut u8) = 0;
      v52[0x38] = 0x8000000000000000;
      v52[0x3f] = 0x8000000000000003;
      v52[0x40] = 1;
      v52[0x41] = 0x109504b20;
      v52[0x44] = v130;
      v52[0x42] = v36;
      v52[0x43] = v129;
      *(&mut v52[0x45] as *mut u16) = 0xff;
      *((v52 as i64 + 0x22a) as *mut u8) = 0;
      v52[0x46] = 0x8000000000000003;
      v52[0x47] = 1;
      v52[0x48] = 0x109504b58;
      v52[0x4b] = v132;
      v52[0x49] = v37;
      v52[0x4a] = v131;
      *(&mut v52[0x4c] as *mut u16) = 0xff;
      *((v52 as i64 + 0x262) as *mut u8) = 0;
      v52[0x4d] = 0x8000000000000003;
      v52[0x4e] = 1;
      v52[0x4f] = 0x109504b90;
      v52[0x52] = v134;
      v52[0x50] = v38;
      v52[0x51] = v133;
      *(&mut v52[0x53] as *mut u16) = 0xff;
      *((v52 as i64 + 0x29a) as *mut u8) = 0;
      v52[0x54] = 0x8000000000000003;
      v52[0x55] = 1;
      v52[0x56] = 0x109504bc8;
      v52[0x59] = v136;
      v52[0x57] = v39;
      v52[0x58] = v135;
      *(&mut v52[0x5a] as *mut u16) = 0xff;
      *((v52 as i64 + 0x2d2) as *mut u8) = 0;
      v52[0x5b] = 0x8000000000000000;
      v52[0x62] = 0x8000000000000003;
      v52[99] = 1;
      v52[100] = 0x109504c00;
      v52[0x67] = v137;
      v52[0x65] = v40._0_8_;
      v52[0x66] = v40._8_8_;
      *(&mut v52[0x68] as *mut u16) = 0xff;
      *((v52 as i64 + 0x342) as *mut u8) = 0;
      v52[0x69] = 0x8000000000000000;
      v52[0x70] = 4;
      v52[0x71] = v49 as u64;
      v52[0x72] = 4;
      v52[0x75] = v89 as u64;
      v52[0x73] = v41._0_8_;
      v52[0x74] = v41._8_8_;
      *(&mut v52[0x76] as *mut u8) = 0;
      v52[0x77] = 4;
      v52[0x78] = v53 as u64;
      v52[0x79] = 4;
      v52[0x7c] = v102 as u64;
      v52[0x7a] = v43._0_8_;
      v52[0x7b] = v43._8_8_;
      *(&mut v52[0x7d] as *mut u8) = 0;
      v52[0x7e] = 0x8000000000000000;
      v52[0x85] = 0x8000000000000003;
      v52[0x86] = 1;
      v52[0x87] = 0x109504df8;
      v52[0x8a] = v109;
      v52[0x88] = v9;
      v52[0x89] = v108;
      *(&mut v52[0x8b] as *mut u16) = 0xff;
      *((v52 as i64 + 0x45a) as *mut u8) = 0;
      v52[0x8c] = 0x8000000000000000;
      v52[0x93] = 0x8000000000000003;
      v52[0x94] = 1;
      v52[0x95] = 0x1094fe1c8;
      v52[0x98] = v138 as u64;
      v52[0x96] = v10._0_8_;
      v52[0x97] = v10._8_8_;
      *(&mut v52[0x99] as *mut u16) = 0xff;
      *((v52 as i64 + 0x4ca) as *mut u8) = 0;
      v52[0x9a] = 0x8000000000000003;
      v52[0x9b] = 1;
      v52[0x9c] = 0x1094fe190;
      v52[0x9f] = v16[0] as u64;
      v52[0x9d] = v11 as u64;
      v52[0x9e] = v169 as u64;
      *(&mut v52[0xa0] as *mut u16) = 0xff;
      *((v52 as i64 + 0x502) as *mut u8) = 0;
      v40._8_8_ = v115;
      v40._0_8_ = v29;
      v137 = v116;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff2aa8,6);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
      if a0 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1002c1f10 */ panic!("kuna: unstructured goto to label_1002c1f10");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a0[3],0x106fee0e8,8);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a0[10],_ZoomHelpctrlJOINleftopen__,4);
      *a0 = 0x8000000000000003;
      a0[1] = 1;
      a0[2] = 0x109504e30;
      *(&mut a0[6] as *mut u16) = 0xff;
      *((a0 as i64 + 0x32) as *mut u8) = 0;
      a0[7] = 0x8000000000000003;
      a0[8] = 1;
      a0[9] = 0x109504e68;
      *(&mut a0[0xd] as *mut u16) = 0xff;
      *((a0 as i64 + 0x6a) as *mut u8) = 0;
      v41._8_8_ = v169 as u64;
      v41._0_8_ = v11 as u64;
      v89 = v16[0];
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v42,_HelpctrlJOINleftopen__,4);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe0,8) as *mut u64;
      if v49 == core::ptr::null_mut__ {
        break;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v43,0x106ff2aae,6);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,0x106ff2ab4,10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x106ff2abe,0x15);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x106ff2ad3,0xd);
      *v49 = 0x8000000000000003;
      v49[1] = 1;
      v49[2] = 0x1094fe008;
      v49[3] = v43._0_8_;
      v49[4] = v43._8_8_;
      v49[5] = v102 as u64;
      *(&mut v49[6] as *mut u16) = 0xff;
      *((v49 as i64 + 0x32) as *mut u8) = 0;
      v49[7] = 0x8000000000000003;
      v49[8] = 1;
      v49[9] = 0x109504ea0;
      v49[10] = v9;
      v49[0xb] = v108;
      v49[0xc] = v109;
      *(&mut v49[0xd] as *mut u16) = 0xff;
      *((v49 as i64 + 0x6a) as *mut u8) = 0;
      v49[0xe] = 0x8000000000000003;
      v49[0xf] = 1;
      v49[0x10] = 0x109504ed8;
      v49[0x11] = v10._0_8_;
      v49[0x12] = v10._8_8_;
      v49[0x13] = v138 as u64;
      *(&mut v49[0x14] as *mut u16) = 0xff;
      *((v49 as i64 + 0xa2) as *mut u8) = 0;
      v49[0x15] = 0x8000000000000003;
      v49[0x16] = 1;
      v49[0x17] = 0x109504f10;
      v49[0x18] = v11 as u64;
      v49[0x19] = v169 as u64;
      v49[0x1a] = v16[0] as u64;
      *(&mut v49[0x1b] as *mut u16) = 0xff;
      *((v49 as i64 + 0xda) as *mut u8) = 0;
      v16[1] = &mut v51[0x2a];
      v1._8_8_ = v19;
      v1._0_8_ = v71 as u64;
      *v51 = v70._0_8_;
      v51[1] = v70._8_8_;
      *(&mut v51[2] as *mut [u8; 16]) = v1._0_16_;
      v51[4] = v72;
      v51[5] = v73;
      *(&mut v51[6] as *mut u8) = 0;
      v51[7] = 0x1f;
      v51[8] = v61 as u64;
      v51[9] = 0x1f;
      v51[10] = v27._0_8_;
      v51[0xb] = v27._8_8_;
      v51[0xc] = v87;
      *(&mut v51[0xd] as *mut u8) = 0;
      v51[0xe] = 0x17;
      v51[0xf] = v62 as u64;
      v51[0x10] = 0x17;
      v51[0x13] = v88;
      v51[0x11] = v28._0_8_;
      v51[0x12] = v28._8_8_;
      *(&mut v51[0x14] as *mut u8) = 0;
      v51[0x15] = 0x17;
      v51[0x16] = v52 as u64;
      v51[0x17] = 0x17;
      v51[0x1a] = v137;
      v51[0x18] = v40._0_8_;
      v51[0x19] = v40._8_8_;
      *(&mut v51[0x1b] as *mut u8) = 0;
      v51[0x1c] = 2;
      v51[0x1d] = a0 as u64;
      v51[0x1e] = 2;
      v51[0x21] = v89 as u64;
      v51[0x1f] = v41._0_8_;
      v51[0x20] = v41._8_8_;
      *(&mut v51[0x22] as *mut u8) = 0;
      v51[0x23] = 4;
      v51[0x24] = v49 as u64;
      v51[0x25] = 4;
      v8._8_8_ = v95;
      v8._0_8_ = v42;
      v51[0x28] = v96 as u64;
      *(&mut v51[0x26] as *mut [u8; 16]) = v8._0_16_;
      *(&mut v51[0x29] as *mut u8) = 0;
      v11 = v51;
      v169 = v51;
      v16[0] = 0x6 as *mut u64;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB6_3VecNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu4MenuEINtB4_12SpecFromIterBW_INtNtB6_9into_iter8IntoIterBW_EE9from_iterCs8hsSsqM5tuH_9delta_app(v10,&mut v11);
      v57 = v54[0x62];
      if *((v57 + 0x10) as *mut u64) <= 0x7ffffffffffffffe {
        v58 = v54[0x4b];
        v59 = v54[0x4c];
        v60 = *((v59 + 0x10) as *mut i64);
        *((v57 + 0x10) as *mut u64) = *((v57 + 0x10) as *mut u64) + 1;
        (**((v59 + 0x150) as *mut *mut *const ()))(v58 + (v60 - 1 & 0xfffffffffffffff0) + 0x10,v10,v57 + 0x18);
        *((v57 + 0x10) as *mut i64) = *((v57 + 0x10) as *mut i64) + -1;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109558030);
      v49 = v55;
// label_1002c1f80:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v12,v49,3,8,0x38);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe0);
// label_1002c1ee0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x508);
// label_1002c1eec:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
    v49 = v51;
// label_1002c1ef8:
    v51 = v49;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x150);
    v62 = v61;
    v49 = a0;
// label_1002c1f04:
    v61 = v62;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x6c8);
// label_1002c1f10:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_1002c1f1c:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v12,v61,5,8,0x38);
    a0 = v49;
  }
}