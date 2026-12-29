// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102d866a0; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider19filtered_model_list

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider19filtered_model_list(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64) // return-dupe x2
{
  let mut v1: u8; // stack - 0x386 | w13
  let mut v2: u8; // stack - 0x385 | w14
  let mut v3: u8; // stack - 0x384 | w15
  let mut v4: u64; // tmp
  let mut v5: [u8; 16]; // q0 | q2 | stack - 0x320
  let mut v6: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x607 | stack - 0x608 | stack - 0x60f | stack - 0x610 | w8
  let mut v7: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x607 | stack - 0x608 | stack - 0x60f | stack - 0x610 | w8
  let mut v8: [u8; 16]; // q3 | stack - 0x330
  let mut v9: [u8; 16]; // q0 | stack - 0x2bf | stack - 0x2c0 | stack - 0x4d0 | stack - 0x627 | stack - 0x628 | stack - 0xa0 | w8
  let mut v10: [u8; 16]; // q0 | stack - 0x2bf | stack - 0x2c0 | stack - 0x488 | stack - 0x627 | stack - 0x628 | w19 | w22 | w8
  let mut v11: [u8; 8]; // d0 | q0 | stack - 0x2bf | stack - 0x2c0 | stack - 0x4b0 | stack - 0x60f | stack - 0x610 | stack - 0xc0 | w25 | w8
  let mut v12: [u8; 16]; // q1 | stack - 0x2bf | stack - 0x2c0
  let mut v13: [u8; 16]; // q0 | stack - 0x2a8 | stack - 0x2af | stack - 0x2b0
  let mut v14: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x91 | stack - 0x98 | stack - 0xa0 | x1:x0
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x2c0 | stack - 0x91 | stack - 0x98 | stack - 0xa0
  let mut v16: *mut u8; // x12
  let mut v17: *mut [u8; 16]; // q0 | stack - 0x2b8 | stack - 0x4a8 | stack - 0x4b0 | stack - 0x620 | stack - 0x6b0 | stack - 0xb8 | x0 | x8 | x9
  let mut v18: u8; // stack - 0x2c0 | stack - 0x4b0 | stack - 0x610 | stack - 0x628 | w19 | w20 | w22 | w25 | w8
  let mut v19: u8; // stack - 0x2c0 | stack - 0x4b0 | stack - 0x610 | w20 | w25 | w8
  let mut v20: u8; // stack - 0x2c0 | stack - 0x628 | w8 | w9
  let mut v21: [u8; 16]; // q0 | ram 0x10966f3f0 | stack - 0x2c0 | stack - 0x660 | stack - 0x690
  let mut v22: [u8; 16]; // d0 | q0 | stack - 0x120
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x100
  let mut v24: [u8; 16]; // d0 | q0 | stack - 0xe0
  let mut v25: [u8; 8]; // d0 | q0 | stack - 0xc0 | w8
  let mut v26: [u8; 15]; // d0 | stack - 0x178 | stack - 0x180
  let mut v27: i64; // q1 | stack - 0x670 | x0
  let mut v28: u64; // d1 | stack - 0x6a8
  let mut v29: u64; // d0 | stack - 0x2c0 | stack - 0xa0
  let mut v30: [*mut i64; 2]; // stack - 0x5d0 | x8
  let mut v31: [*mut i64; 2]; // stack - 0x5b8 | x8
  let mut v32: [*mut i64; 2]; // stack - 0x5a0 | x8
  let mut v33: [*mut i64; 2]; // stack - 0x588 | x8
  let mut v34: [*mut i64; 2]; // stack - 0x558 | x8
  let mut v35: [*mut i64; 2]; // stack - 0x540 | x8
  let mut v36: [*mut i64; 2]; // stack - 0x570 | x8
  let mut v37: [*mut i64; 2]; // stack - 0x528 | x8
  let mut v38: [*mut i64; 9]; // stack - 0x518 | x8
  let mut v39: *mut [u8; 16]; // q0 | stack - 0x2b8 | stack - 0x620 | x8 | x9
  let mut v40: u8; // stack - 0x2c0 | stack - 0x370 | w8
  let mut v41: *mut [u8; 16]; // q0 | stack - 0x2b8 | stack - 0xb8 | x8
  let mut v42: *mut [u8; 16]; // stack - 0x2b8 | stack - 0x6b0 | x19 | x8
  let mut v43: i64; // stack - 0x6e8 | tmp_ldxn | x1 | x19 | x8 | x9
  let mut v44: i64; // tmp_ldxn | x10 | x8
  let mut v45: i64; // tmp_ldxn | x17
  let mut v46: i32; // w0
  let mut v47: *mut [u8; 16]; // stack - 0x2b8 | stack - 0x3f0 | stack - 0x688 | stack - 0x6a0 | stack - 0x6b0 | x0 | x15 | x22 | x8
  let mut v48: *mut u8; // x0
  let mut v49: u64; // stack - 0x2b0 | stack - 0x618 | x0 | x10 | x13 | x19 | x26 | x27 | x28 | x8
  let mut v50: *mut [u8; 16]; // stack - 0x2b8 | stack - 0x368 | stack - 0x620 | stack - 0x690 | stack - 0x6b0 | x0 | x14 | x19 | x23 | x24 | x9
  let mut v51: u64; // d0 | x0 | x25 | x27 | x8
  let mut v52: *mut u8; // stack - 0x6d8 | x0 | x20
  let mut v53: *mut u64; // x0
  let mut v54: u8; // stack - 0x387 | w8 | w9
  let mut v55: u8; // stack - 0x2c0 | stack - 0x3d0 | w8
  let mut v56: u8; // b8 | d8 | h8 | s8 | stack - 0x2c0 | stack - 0x400 | stack - 0x628 | w22 | w8 | w9
  let mut v57: *mut [u8; 16]; // stack - 0x6c8 | x0 | x8 | x9
  let mut v58: u64; // d0 | d9 | stack - 0x2c0 | stack - 0x3a8 | stack - 0x631 | x0 | x10 | x27 | x8
  let mut v59: i64; // stack - 0x490 | stack - 0x6e0 | tmp_ldxn | x11 | x12 | x8 | x9
  let mut v60: *mut [u8; 16]; // x15 | x22
  let mut v61: *mut i64; // stack - 0x3b8 | x16 | x9
  let mut v62: u8; // stack - 0x2c0 | stack - 0x3e8 | w19
  let mut v63: u32; // w19
  let mut v64: *mut [u8; 16]; // stack - 0x6b0 | x19
  let mut v65: *mut u8; // stack - 0x6d8 | x10 | x20 | x26 | x8
  let mut v66: *mut u8; // stack - 0x698 | stack - 0x6d8 | x0 | x20
  let mut v67: *mut [u8; 16]; // stack - 0x498 | stack - 0x6a0 | x0 | x21
  let mut v68: *mut [u8; 16]; // stack - 0x688 | stack - 0x690 | x0 | x14 | x23
  let mut v69: *mut [u8; 16]; // stack - 0x690 | x24
  let mut v70: u32; // w25
  let mut v71: *mut u8; // x12 | x25
  let mut v72: *mut u8; // x10 | x26
  let mut v73: u64; // stack - 0x3a0 | x11 | x28
  let mut v74: *mut [u8; 16]; // q1 | stack - 0x6a0 | x21 | x22 | x8
  let mut v75: *mut u8; // stack - 0x698 | x20 | x8
  let mut v76: *mut [u8; 16]; // stack - 0x690 | x23 | x24
  let mut v77: *mut [u8; 16]; // d0 | stack - 0x688 | x22 | x23
  let mut v78: [u8; 16]; // d1 | q0 | q1 | ram 0x10966f400 | stack - 0x680
  let mut v79: u64; // stack - 0x668 | x1 | x8
  let mut v80: [u8; 16]; // q1 | ram 0x10966f400 | stack - 0x2b0 | stack - 0x650
  let mut v81: u64; // d0 | stack - 0x640
  let mut v82: [u8; 7]; // stack - 0x638
  let mut v83: u8; // stack - 0x631
  let mut v84: [u8; 7]; // stack - 0x630
  let mut v85: [u8; 7]; // stack - 0x2bf | stack - 0x627
  let mut v86: u64; // stack - 0x2b0 | stack - 0x618 | x10 | x8
  let mut v87: [u8; 7]; // stack - 0x2bf | stack - 0x60f
  let mut v88: u8; // stack - 0x608
  let mut v89: [u8; 7]; // stack - 0x607
  let mut v90: u8; // stack - 0x2b0 | stack - 0x600
  let mut v91: [u8; 7]; // stack - 0x2af | stack - 0x5ff
  let mut v92: u8; // stack - 0x5d8 | w8
  let mut v93: u8; // stack - 0x5c0 | w8
  let mut v94: u8; // stack - 0x5a8 | w8
  let mut v95: u8; // stack - 0x590 | w8
  let mut v96: u8; // stack - 0x578 | w8
  let mut v97: u8; // stack - 0x560 | w8
  let mut v98: u8; // stack - 0x548 | w8
  let mut v99: u8; // stack - 0x530 | w8
  let mut v100: u64; // stack - 0x4c0 | stack - 0x90 | x8
  let mut v101: *mut [u8; 16]; // q0 | stack - 0x2b8 | stack - 0x4a8 | stack - 0x4b0 | x8 | x9
  let mut v102: u64; // stack - 0x2b0 | stack - 0x4a0 | stack - 0x600 | stack - 0xb0 | x10 | x7 | x8
  let mut v103: *mut [u8; 16]; // stack - 0x498 | x21 | x8
  let mut v104: i64; // stack - 0x490 | x12
  let mut v105: u64; // d0 | stack - 0x120 | stack - 0x478
  let mut v106: u64; // q0 | stack - 0x118 | stack - 0x470
  let mut v107: u64; // stack - 0x110 | stack - 0x468 | x23 | x8
  let mut v108: u64; // d0 | stack - 0x100 | stack - 0x460
  let mut v109: u64; // q0 | stack - 0x458 | stack - 0xf8
  let mut v110: u64; // stack - 0x450 | stack - 0xf0 | x23 | x8
  let mut v111: u64; // d0 | stack - 0x448 | stack - 0xe0
  let mut v112: u64; // q0 | stack - 0x440 | stack - 0xd8
  let mut v113: u64; // stack - 0x438 | stack - 0xd0 | x23 | x8
  let mut v114: u64; // d0 | stack - 0x430 | stack - 0xc0
  let mut v115: *mut [u8; 16]; // q0 | stack - 0x428 | stack - 0xb8
  let mut v116: u64; // stack - 0x420 | stack - 0xb0 | x23 | x8
  let mut v117: u64; // d0 | stack - 0x418 | stack - 0xa0
  let mut v118: u64; // q0 | stack - 0x410
  let mut v119: u64; // stack - 0x408 | x19
  let mut v120: u8; // stack - 0x2c0 | stack - 0x400 | w22
  let mut v121: u64; // d0 | stack - 0x180 | stack - 0x3ff
  let mut v122: [u8; 7]; // stack - 0x178 | stack - 0x3f7
  let mut v123: u8; // stack - 0x171 | stack - 0x3f0
  let mut v124: [u8; 7]; // stack - 0x170 | stack - 0x3ef
  let mut v125: u8; // stack - 0x2c0 | stack - 0x3e8 | w19
  let mut v126: u64; // d0 | stack - 0x160 | stack - 0x3e7
  let mut v127: [u8; 7]; // stack - 0x158 | stack - 0x3df
  let mut v128: u8; // stack - 0x151 | stack - 0x3d8
  let mut v129: [u8; 7]; // stack - 0x150 | stack - 0x3d7
  let mut v130: u8; // stack - 0x2c0 | stack - 0x3d0 | w8
  let mut v131: u64; // d0 | stack - 0x140 | stack - 0x3cf
  let mut v132: [u8; 7]; // stack - 0x138 | stack - 0x3c7
  let mut v133: u8; // stack - 0x131 | stack - 0x3c0
  let mut v134: [u8; 7]; // stack - 0x130 | stack - 0x3bf
  let mut v135: *mut i64; // stack - 0x3b8 | x16
  let mut v136: u64; // stack - 0x3b0 | x1
  let mut v137: u64; // stack - 0x3a8 | x10
  let mut v138: u64; // stack - 0x3a0 | x11
  let mut v139: u64; // stack - 0x398 | x5
  let mut v140: u64; // stack - 0x390 | x6
  let mut v141: u8; // stack - 0x388
  let mut v142: u8; // stack - 0x387 | w9
  let mut v143: u8; // stack - 0x386 | w13
  let mut v144: u8; // stack - 0x385 | w14
  let mut v145: u8; // stack - 0x384 | w15
  let mut v146: u32; // stack - 0x383 | w8
  let mut v147: u8; // stack - 0x37f | w0
  let mut v148: u16; // stack - 0x37e | w4
  let mut v149: u8; // stack - 0x37c | w4
  let mut v150: u16; // stack - 0x37b | w4
  let mut v151: [u8; 7]; // stack - 0x2bf | stack - 0x36f
  let mut v152: *mut [u8; 16]; // q0 | stack - 0x2b8 | stack - 0x368 | x9
  let mut v153: u8; // stack - 0x2b0 | stack - 0x360 | stack - 0x600 | stack - 0x91 | w8
  let mut v154: [u8; 7]; // stack - 0x2af | stack - 0x35f | stack - 0x5ff | stack - 0x90 | x8
  let mut v155: u64; // d0 | stack - 0x350
  let mut v156: [u8; 7]; // stack - 0x348
  let mut v157: u8; // stack - 0x2b0 | stack - 0x341
  let mut v158: [u8; 7]; // stack - 0x2af | stack - 0x340
  let mut v159: u64; // d1 | stack - 0x330 | stack - 0x6a8
  let mut v160: *mut [u8; 16]; // q1 | stack - 0x328 | stack - 0x6a0 | x22 | x8
  let mut v161: *mut [u8; 16]; // d0 | stack - 0x310 | stack - 0x688 | x23
  let mut v162: u64; // q0 | stack - 0x308 | stack - 0x680
  let mut v163: u64; // d1 | stack - 0x300 | stack - 0x678
  let mut v164: i64; // q1 | stack - 0x2f8 | stack - 0x670
  let mut v165: u64; // stack - 0x2f0 | stack - 0x668 | x8
  let mut v166: u64; // d0 | stack - 0x2e0
  let mut v167: u64; // q0 | stack - 0x2d8
  let mut v168: [u8; 7]; // stack - 0x2bf | stack - 0x60f | stack - 0x627
  let mut v169: u8; // stack - 0x2b0 | stack - 0x600 | w8
  let mut v170: [u8; 7]; // stack - 0x2af | stack - 0x5ff | x8
  let mut v171: i64; // stack - 0x2a8 | x9
  let mut v172: i64; // stack - 0x2a0 | x9
  let mut v173: u8; // stack - 0x171
  let mut v174: [u8; 7]; // stack - 0x170
  let mut v175: u64; // d0 | stack - 0x160
  let mut v176: [u8; 7]; // stack - 0x158
  let mut v177: u8; // stack - 0x151
  let mut v178: [u8; 7]; // stack - 0x150
  let mut v179: u64; // d0 | stack - 0x140
  let mut v180: [u8; 7]; // stack - 0x138
  let mut v181: u8; // stack - 0x131
  let mut v182: [u8; 7]; // stack - 0x130
  let mut v183: u64; // stack - 0x110 | x23 | x8
  let mut v184: u64; // stack - 0xf0 | x23 | x8
  let mut v185: u64; // stack - 0xd0 | x23 | x8
  let mut v186: u64; // stack - 0x2b0 | stack - 0xb0 | x23 | x8
  let mut v187: [u8; 7]; // stack - 0x607 | stack - 0x98
  let mut v188: u8; // stack - 0x2b0 | stack - 0x600 | stack - 0x91 | w8
  let mut v189: [u8; 7]; // stack - 0x2af | stack - 0x5ff | stack - 0x90 | x8
  let mut v190: u8; // stack - 0x89
  
  v47 = a1[1] as *mut [u8; 16];
  if *a1 != 0 {
    if *a1 != 1 { // branch-flip
      v43 = *(*v47 as *mut i64);
      *(*v47 as *mut i64) = v43 + 1;
      if v43 < 0 {
        (*(SoftwareBreakpoint(1,0x102d87d24) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v170 = ((a1[2] as u64) >> 8) as [u8; 7];
      v169 = a1[2] as u8;
      v168 = 0;
      v18 = 2;
      v43 = *(*v47 as *mut i64);
      *(*v47 as *mut i64) = v43 + -1;
      LORelease();
      v17 = v47;
      if v43 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v17);
      }
    }
    else {
      if (v47 != core::ptr::null_mut__ && (v43 = *(*v47 as *mut i64), *(*v47 as *mut i64) = v43 + 1, v43 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d87d24) as *mut *const ()))();
        return;
      }
      v170 = 0xffffffffffffff;
      v169 = 0xff;
      v168 = 0;
      v18 = 1;
      v17 = v47;
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v17);
      if v17 != core::ptr::null_mut__ {
        v43 = *(*v17 as *mut i64);
        *(*v17 as *mut i64) = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut v17);
        }
      }
    }
    v43 = *a1;
    v61 = a1[1] as *mut i64;
    if v43 != 2 { // branch-flip
      if v43 != 1 { // branch-flip
        v44 = *v61;
        *v61 = v44 + 1;
        if 0 <= v44 {
          /* kuna: unstructured goto to label_102d868e8 */ panic!("kuna: unstructured goto to label_102d868e8");
        }
      }
      else if (v61 == core::ptr::null_mut__ || (v44 = *v61, *v61 = v44 + 1, 0 <= v44)) {
        a0[2] = -1;
// label_102d868e8:
        *a0 = v43;
        a0[1] = v61 as i64;
        return;
      }
    }
    else {
      v44 = *v61;
      *v61 = v44 + 1;
      if 0 <= v44 {
        a0[2] = a1[2];
        /* kuna: unstructured goto to label_102d868e8 */ panic!("kuna: unstructured goto to label_102d868e8");
      }
    }
    (*(SoftwareBreakpoint(1,0x102d87d24) as *mut *const ()))();
    return;
  }
  v43 = *(*v47 as *mut i64);
  *(*v47 as *mut i64) = v43 + 1;
  if v43 < 0 {
    (*(SoftwareBreakpoint(1,0x102d87d24) as *mut *const ()))();
    return;
  }
  v42 = v47;
  v47 = (*dat_1099fcff8)() as *mut [u8; 16];
  if v47[1][0] != 0x1 { // branch-flip
    v14._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v79 = SUB168(v14._0_16_,8);
    v27 = SUB168(v14._0_16_,0);
    *(&mut (*v47)[8] as *mut u64) = v79;
    v47[1][0] = 0x1;
  }
  else {
    v27 = *(*v47 as *mut i64);
    v79 = *(&mut (*v47)[8] as *mut u64);
  }
  *(*v47 as *mut i64) = v27 + 1;
  v28 = 0;
  v74 = 0x8 as *mut [u8; 16];
  v75 = core::ptr::null_mut__;
  v77 = SUB168(dat_10966f3f0,8);
  v76 = SUB168(dat_10966f3f0,0);
  v78._0_16_ = dat_10966f400;
  v21._0_16_ = dat_10966f3f0;
  v80._0_16_ = dat_10966f400;
  __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider13model_sources(&mut v18,a1,a2);
  if v172 != 0 {
    v44 = v172 * 8 + 8;
    v43 = v172 + v44 + 9;
    if v43 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v171 - v44,v43,8);
    }
  }
  v63 = 0x28;
  v102 = CONCAT71(v168,v18);
  v103 = (v17 as i64 + CONCAT71(v170,v169) * 0x28) as *mut [u8; 16];
  v101 = v17;
  v11._0_8_ = v17 as [u8; 8];
  v67 = v11 as *mut [u8; 16];
  __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterINtCsdUSM20XaA0S_8indexmap6BucketNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceEENCNvMsJ_NtNtB2o_3map4iterINtB59_8IntoKeysB2S_B3K_E3new0EIB2m_B2S_INtNtNtB1f_3mem12maybe_uninit11MaybeUninitB3K_EEEB3O_(&mut v19,v11);
  v52 = CONCAT71(v89,v88) as *mut u8;
  v44 = CONCAT71(v91,v90);
  v43 = CONCAT71(v87,v19);
  v66 = v52; // branch-flip
  if v44 != 0 {
    v57 = (&mut v18 as u64 | 1) as *mut [u8; 16];
    v50 = 0x28 as *mut [u8; 16];
    v65 = v52;
    loop {
      v64 = v42;
      v63 = v50 as u32;
      v66 = &mut v65[0x28];
      v56 = *v65;
      if v56 == 0xff {
        /* kuna: unstructured goto to label_102d87164 */ panic!("kuna: unstructured goto to label_102d87164");
      }
      v81 = *(*(&mut v65[1] as *mut [u8; 16]) as *mut u64);
      v82 = *(&mut v65[9] as *mut u64) as [u8; 7];
      v58 = *(&mut v65[0x10] as *mut u64);
      v84 = ((v58 as u64) >> 8) as [u8; 7];
      v83 = v58 as u8;
      *((&mut v20 as u64 | 1) as *mut [u8; 16]) = *(&mut v65[1] as *mut [u8; 16]);
      *(&mut (*((&mut v20 as u64 | 1) as *mut [u8; 16]))[0xf] as *mut u64) = v58;
      v67 = *(v42[2] as *mut *mut [u8; 16]);
      v20 = v56; // branch-flip
      if v67 != core::ptr::null_mut__ {
        if v67 != 0x1 as *mut [u8; 16] {
          v51 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v42[4][8],&mut v20);
          v59 = 0;
          v69 = *(&mut v64[1][8] as *mut *mut [u8; 16]);
          v65 = *(v64[2] as *mut *mut u8);
          v50 = *(&mut v64[2][8] as *mut *mut [u8; 16]);
          v49 = *(v64[3] as *mut u64);
          v56 = (v51 >> 0x39) as u8;
          v60 = (v51 & v49) as *mut [u8; 16];
          v58 = *(&mut (*v60)[*v50 as i64] as *mut u64);
          v51 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56))))))));
          loop {
            if (v51 & 0x8080808080808080) as *mut u8 != core::ptr::null_mut__ {
              v16 = (v51 & 0x8080808080808080) as *mut u8;
              loop {
                v71 = v16;
                v51 = ((v71 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v71 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
                v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                v51 = &mut (*v60)[(LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3] as u64 & v49;
                v48 = *((v50 as i64 + v51 * -8 + -8) as *mut *mut u8);
                if v65 <= v48 {
                  v50 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v48,v65,0x1096736a8) as *mut [u8; 16];
// label_102d87d34:
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v50,v67,0x10966f3c0);
                  /* kuna: unstructured goto to label_102d87d44 */ panic!("kuna: unstructured goto to label_102d87d44");
                }
                v47 = v60;
                v68 = v50;
                v72 = v65;
                if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v20,(v69 as i64 + v48 as i64 * 0x158 + 0x138) as *mut u8) & 1 != 0 {
                  v50 = *((v50 as i64 + v51 * -8 + -8) as *mut *mut [u8; 16]);
                  if v67 <= v50 {
                    /* kuna: unstructured goto to label_102d87d34 */ panic!("kuna: unstructured goto to label_102d87d34");
                  }
                  if *(&mut v64[1][8] as *mut i64) == 0 {
                    /* kuna: unstructured goto to label_102d86bc4 */ panic!("kuna: unstructured goto to label_102d86bc4");
                  }
                  v67 = (*(&mut v64[1][8] as *mut i64) + v50 as i64 * 0x158) as *mut [u8; 16];
                  /* kuna: unstructured goto to label_102d86bb0 */ panic!("kuna: unstructured goto to label_102d86bb0");
                }
                v16 = (&mut v71[-1] as u64 & v71 as u64) as *mut u8;
                if !((&mut v71[-1] as u64 & v71 as u64) as *mut u8 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v58 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v58 as u64) >> 8) as u8 == 0xff),-(v58 as u8 == 0xff)))))))),1) & 1 != 0 {
              /* kuna: unstructured goto to label_102d86bc4 */ panic!("kuna: unstructured goto to label_102d86bc4");
            }
            v59 += 8;
            v60 = (&mut (*v60)[v59] as u64 & v49) as *mut [u8; 16];
            v58 = *(&mut (*v60)[*v50 as i64] as *mut u64);
            v51 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56))))))));
          }
        }
        v67 = *(&mut v42[1][8] as *mut *mut [u8; 16]);
        if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v20,&mut v67[0x13][8]) & 1 == 0 {
          /* kuna: unstructured goto to label_102d86bc4 */ panic!("kuna: unstructured goto to label_102d86bc4");
        }
// label_102d86bb0:
        if v20 != 0x19 { // branch-flip
          v170 = (v86 >> 8) as [u8; 7];
          v169 = v86 as u8;
          v18 = v20;
          v168 = v85;
          v17 = v39;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,&mut v20);
        }
        v9._1_7_ = v168;
        v9[0] = v18;
        v9._8_8_ = v17 as u64;
        v100 = CONCAT71(v170,v169);
        v47 = &mut v67[3][8] as *mut [u8; 16];
        if (*v47)[0] != 0x19 { // branch-flip
          v22._0_16_ = *v47;
          v183 = *(&mut v67[4][8] as *mut u64);
          if v67[5][0] == 0x19 {
            /* kuna: unstructured goto to label_102d86bec */ panic!("kuna: unstructured goto to label_102d86bec");
          }
// label_102d869f8:
          v23._0_16_ = v67[5];
          v184 = *(v67[6] as *mut u64);
          if v67[6][8] == 0x19 {
            /* kuna: unstructured goto to label_102d86c04 */ panic!("kuna: unstructured goto to label_102d86c04");
          }
// label_102d86a18:
          v24._0_16_ = *(&mut v67[6][8] as *mut [u8; 16]);
          v185 = *(&mut v67[7][8] as *mut u64);
          if v67[8][0] == 0x19 {
            /* kuna: unstructured goto to label_102d86c1c */ panic!("kuna: unstructured goto to label_102d86c1c");
          }
// label_102d86a38:
          v25._0_16_ = v67[8];
          v186 = *(v67[9] as *mut u64);
          v54 = v67[0xb][0];
          if v54 != 0xff {
            /* kuna: unstructured goto to label_102d86c34 */ panic!("kuna: unstructured goto to label_102d86c34");
          }
// label_102d86a58:
          v54 = v67[0xc][8];
          v56 = 0xff;
          if v54 == 0xff {
            /* kuna: unstructured goto to label_102d86c78 */ panic!("kuna: unstructured goto to label_102d86c78");
          }
// label_102d86a6c:
          if v54 != 0x19 { // branch-flip
            v58 = *(&mut v67[0xc][8] as *mut u64);
            v17 = *(v67[0xd] as *mut *mut [u8; 16]);
            v168 = ((v58 as u64) >> 8) as [u8; 7];
            v18 = v58 as u8;
            v170 = ((*(&mut v67[0xd][8] as *mut u64) as u64) >> 8) as [u8; 7];
            v169 = *(&mut v67[0xd][8] as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,&mut v67[0xc][8]);
          }
          v176 = SUB167(*v57,8);
          v175 = SUB168(*v57,0);
          v178 = ((*(&mut (*v57)[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
          v177 = *(&mut (*v57)[0xf] as *mut u64) as u8;
          v62 = v18;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v22,v47);
          if v67[5][0] != 0x19 {
            /* kuna: unstructured goto to label_102d869f8 */ panic!("kuna: unstructured goto to label_102d869f8");
          }
// label_102d86bec:
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v23,&mut v67[5]);
          if v67[6][8] != 0x19 {
            /* kuna: unstructured goto to label_102d86a18 */ panic!("kuna: unstructured goto to label_102d86a18");
          }
// label_102d86c04:
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v24,&mut v67[6][8]);
          if v67[8][0] != 0x19 {
            /* kuna: unstructured goto to label_102d86a38 */ panic!("kuna: unstructured goto to label_102d86a38");
          }
// label_102d86c1c:
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v25,&mut v67[8]);
          v54 = v67[0xb][0];
          if v54 == 0xff {
            /* kuna: unstructured goto to label_102d86a58 */ panic!("kuna: unstructured goto to label_102d86a58");
          }
// label_102d86c34:
          if v54 != 0x19 { // branch-flip
            v58 = *(v67[0xb] as *mut u64);
            v17 = *(&mut v67[0xb][8] as *mut *mut [u8; 16]);
            v168 = ((v58 as u64) >> 8) as [u8; 7];
            v18 = v58 as u8;
            v170 = ((*(v67[0xc] as *mut u64) as u64) >> 8) as [u8; 7];
            v169 = *(v67[0xc] as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,&mut v67[0xb]);
          }
          v26._8_7_ = SUB167(*v57,8);
          v26._0_8_ = SUB168(*v57,0);
          v174 = ((*(&mut (*v57)[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
          v173 = *(&mut (*v57)[0xf] as *mut u64) as u8;
          v54 = v67[0xc][8];
          v56 = v18;
          if v54 != 0xff {
            /* kuna: unstructured goto to label_102d86a6c */ panic!("kuna: unstructured goto to label_102d86a6c");
          }
// label_102d86c78:
          v62 = 0xff;
        }
        v47 = &mut v67[9][8] as *mut [u8; 16];
        if (*v47)[0] != 0x19 { // branch-flip
          v14._0_16_ = *v47;
          v188 = SUB161(v14._0_16_,0xf);
          v187 = SUB167(v14._0_16_,8);
          v29 = SUB168(v14._0_16_,0);
          v190 = ((*(&mut v67[10][8] as *mut u64) as u64) >> 0x38) as u8;
          v189 = *(&mut v67[10][8] as *mut u64) as [u8; 7];
          v69 = ((v67[0x12][8] as u8) as u64) as *mut [u8; 16];
          v55 = v67[0xe][0];
          if v55 != 0xff {
// label_102d86cb0:
            if v55 != 0x19 { // branch-flip
              v58 = *(v67[0xe] as *mut u64);
              v17 = *(&mut v67[0xe][8] as *mut *mut [u8; 16]);
              v168 = ((v58 as u64) >> 8) as [u8; 7];
              v18 = v58 as u8;
              v170 = ((*(v67[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
              v169 = *(v67[0xf] as *mut u64) as u8;
            }
            else {
              __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,&mut v67[0xe]);
            }
            v180 = SUB167(*v57,8);
            v179 = SUB168(*v57,0);
            v182 = ((*(&mut (*v57)[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
            v181 = *(&mut (*v57)[0xf] as *mut u64) as u8;
            v55 = v18;
          }
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v29,v47);
          v69 = ((v67[0x12][8] as u8) as u64) as *mut [u8; 16];
          v55 = v67[0xe][0];
          if v55 != 0xff {
            /* kuna: unstructured goto to label_102d86cb0 */ panic!("kuna: unstructured goto to label_102d86cb0");
          }
          v55 = 0xff;
        }
        v54 = v67[0x12][9];
        v58 = *(&mut v67[0x10][8] as *mut u64);
        v73 = *(v67[0x11] as *mut u64);
        v59 = *(v67[2] as *mut i64);
        if v59 != 2 {
          v14._0_16_ = *(&mut v67[2][8] as *mut [u8; 16]);
          v17 = SUB168(v14._0_16_,8);
          v168 = SUB167(v14._0_16_,1);
          v18 = SUB161(v14._0_16_,0);
        }
        v1 = v67[0x12][10];
        v2 = v67[0x12][0xb];
        v3 = v67[0x12][0xc];
        v61 = *(&mut v67[0xf][8] as *mut *mut i64);
        v45 = *v61;
        *v61 = v45 + 1;
        if v45 < 0 {
          (*(SoftwareBreakpoint(1,0x102d87d24) as *mut *const ()))();
          return;
        }
        v136 = *(v67[0x10] as *mut u64);
        v50 = &mut v67[0x12];
        v11._0_16_ = *v67;
        v147 = v67[0x13][1];
        v148 = *(&mut v67[0x13][2] as *mut u16);
        v71 = v11;
        v149 = v67[0x13][4];
        v150 = *(&mut v67[0x13][5] as *mut u16);
        v139 = *(&mut v67[0x11][8] as *mut u64);
        v140 = *(v67[0x12] as *mut u64);
        v102 = *(v67[1] as *mut u64);
        v67 = *(&mut v67[1][8] as *mut *mut [u8; 16]);
        v105 = v22._0_8_;
        v106 = v22._8_8_;
        v107 = v183;
        v108 = v23._0_8_;
        v109 = v23._8_8_;
        v110 = v184;
        v111 = v24._0_8_;
        v112 = v24._8_8_;
        v113 = v185;
        v114 = v25._0_8_;
        v115 = v41;
        v116 = v186;
        v68 = v26 as *mut [u8; 16];
        v47 = CONCAT71(v174,v173) as *mut [u8; 16];
        v124 = v174;
        v121 = v26._0_8_;
        v123 = v173;
        v122 = v26._8_7_;
        v129 = v178;
        v126 = v175;
        v128 = v177;
        v127 = v176;
        v119 = CONCAT17(v190,v189);
        v118 = CONCAT17(v188,v187);
        v117 = v29;
        v141 = SUB81(v69,0);
        v64 = v11 as *mut [u8; 16];
        v134 = v182;
        v131 = v179;
        v133 = v181;
        v132 = v180;
        v10._1_7_ = v168;
        v10[0] = v18;
        v10._8_8_ = v17 as u64;
        v146 = *(&mut (*v50)[0xd] as *mut u32);
        v103 = v67;
        v104 = v59;
        v120 = v56;
        v125 = v62;
        v130 = v55;
        v135 = v61;
        v137 = v58;
        v138 = v73;
        v142 = v54;
        v143 = v1;
        v144 = v2;
        v145 = v3;
        v58 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v27,v9);
        v188 = SUB161(v9._0_16_,0xf);
        v187 = SUB167(v9._0_16_,8);
        v29 = SUB168(v9._0_16_,0);
        v190 = ((v100 as u64) >> 0x38) as u8;
        v189 = v100 as [u8; 7];
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(&mut v18,&mut v28,v58,&mut v29,v11);
        memcpy(&mut v19,&mut v17,0x138);
        if CONCAT71(v87,v19) != 2 {
          if 0x19 <= v92 {
            v59 = *v30[0];
            *v30[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v30);
            }
          }
          if 0x19 <= v93 {
            v59 = *v31[0];
            *v31[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v31);
            }
          }
          if 0x19 <= v94 {
            v59 = *v32[0];
            *v32[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v32);
            }
          }
          if 0x19 <= v95 {
            v59 = *v33[0];
            *v33[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v33);
            }
          }
          if (v97 != 0xff && (0x19 <= v97)) {
            v59 = *v34[0];
            *v34[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v34);
            }
          }
          if (v98 != 0xff && (0x19 <= v98)) {
            v59 = *v35[0];
            *v35[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v35);
            }
          }
          if 0x19 <= v96 {
            v59 = *v36[0];
            *v36[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v36);
            }
          }
          if (v99 != 0xff && (0x19 <= v99)) {
            v59 = *v37[0];
            *v37[0] = v59 + -1;
            LORelease();
            if v59 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v37);
            }
          }
          v59 = *v38[0];
          *v38[0] = v59 + -1;
          LORelease();
          if v59 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(v38);
          }
        }
        v59 = v20 as u64 - 0x17;
        if v20 <= 0x17 {
          v59 = 0;
        }
        v50 = (&mut v20 as u64 | 1) as *mut [u8; 16];
        v49 = v20 as u64;
        if v59 != 0 {
          if v59 == 1 {
            v50 = v39;
            v49 = v86;
            /* kuna: unstructured goto to label_102d87080 */ panic!("kuna: unstructured goto to label_102d87080");
          }
          v50 = &mut v39[1];
          if v86 == 0x19 {
            /* kuna: unstructured goto to label_102d8709c */ panic!("kuna: unstructured goto to label_102d8709c");
          }
// label_102d870f0:
          if v20 <= 0x18 {
            /* kuna: unstructured goto to label_102d86930 */ panic!("kuna: unstructured goto to label_102d86930");
          }
          /* kuna: unstructured goto to label_102d870f8 */ panic!("kuna: unstructured goto to label_102d870f8");
        }
// label_102d87080:
        if v49 != 0x19 {
          /* kuna: unstructured goto to label_102d870f0 */ panic!("kuna: unstructured goto to label_102d870f0");
        }
// label_102d8709c:
        if ((*(*v50 as *mut i64) != 0x69706f7268746e61 || *(&mut (*v50)[8] as *mut i64) != 0x656475616c632f63) || *(v50[1] as *mut i64) != 0x2e352d7375706f2d) || v50[1][8] != b'5' {
          /* kuna: unstructured goto to label_102d870f0 */ panic!("kuna: unstructured goto to label_102d870f0");
        }
        v17 = v39;
        v168 = v85;
        v18 = v20;
        v170 = (v86 >> 8) as [u8; 7];
        v169 = v86 as u8;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCshdRJxU4jLHg_21delta_model_providers(v21,&mut v18);
      }
      else {
// label_102d86bc4:
        if 0x19 <= v20 {
// label_102d870f8:
          v59 = *(*v39 as *mut i64);
          *(*v39 as *mut i64) = v59 + -1;
          LORelease();
          if v59 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v39);
          }
        }
      }
// label_102d86930:
      v63 = v64 as u32;
      v50 = v64;
      v65 = v66;
      if !(v66 != &mut v52[v44 * 0x28]) {
        break;
      }
    }
  }
  else {
// label_102d87164:
    v49 = &mut v52[v44 * 0x28] as i64 - v66 as i64;
    if v49 != 0 {
      v49 /= 0x28;
      v67 = &mut v66[8] as *mut [u8; 16];
      v66 = 0xffffffffffffffff as *mut u8;
      loop {
        if 0x19 <= (v67[-1][8] as u8) {
          v44 = **(*v67 as *mut *mut i64);
          **(*v67 as *mut *mut i64) = v44 + -1;
          LORelease();
          if v44 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v67);
          }
        }
        v67 = &mut v67[2][8] as *mut [u8; 16];
        v49 -= 1;
        v63 = 0;
        if !(v49 != 0) {
          break;
        }
      }
    }
  }
  v70 = v71 as u32;
  if v43 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v43 * 0x28,8);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
  v50 = v17; // branch-flip
  if v57 != core::ptr::null_mut__ {
    *(v57[1] as *mut u16) = 0x6c6f;
    *v57 = s_107e5e810._66_16_;
    v168 = 0;
    v18 = 0x12;
    v17 = v57;
    v170 = 0;
    v169 = 0x12;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v25,&mut v18);
    if v75 != core::ptr::null_mut__ { // branch-flip
      if v75 != 0x1 as *mut u8 {
        v49 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v27,v25);
        v47 = v77;
        v68 = v76;
        v66 = v75;
        v67 = v74;
        v43 = 0;
        v56 = (v49 >> 0x39) as u8;
        v69 = 0x158 as *mut [u8; 16];
        v71 = (v49 & v77 as u64) as *mut u8;
        v58 = *(&mut v71[*v76 as i64] as *mut u64);
        v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
// label_102d87294:
        if v49 != 0 {
          v51 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
          v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
          v52 = *((v68 as i64 + (&mut v71[(LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3] as u64 & v47 as u64) * -8 + -8) as *mut *mut u8);
          if v66 <= v52 {
            /* kuna: unstructured goto to label_102d87d50 */ panic!("kuna: unstructured goto to label_102d87d50");
          }
          if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v25,(v67 as i64 + v52 as i64 * 0x158 + 0x138) as *mut u8) & 1 != 0 {
            v49 = 1;
            /* kuna: unstructured goto to label_102d8731c */ panic!("kuna: unstructured goto to label_102d8731c");
          }
          v49 = v49 - 1 & v49;
          /* kuna: unstructured goto to label_102d87294 */ panic!("kuna: unstructured goto to label_102d87294");
        }
        if NEON_umaxv(CONCAT17(-(((v58 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v58 as u64) >> 8) as u8 == 0xff),-(v58 as u8 == 0xff)))))))),1) & 1 == 0 {
          v43 += 8;
          v71 = (&mut v71[v43] as u64 & v47 as u64) as *mut u8;
          v58 = *(&mut v71[*v68 as i64] as *mut u64);
          v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_102d87294 */ panic!("kuna: unstructured goto to label_102d87294");
        }
        /* kuna: unstructured goto to label_102d87310 */ panic!("kuna: unstructured goto to label_102d87310");
      }
      v49 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v25,&mut v74[0x13][8]);
      if v25[0] == 0x19 {
        /* kuna: unstructured goto to label_102d87364 */ panic!("kuna: unstructured goto to label_102d87364");
      }
// label_102d87320:
      v168 = SUB167(v25._0_16_,1);
      v18 = SUB161(v25._0_16_,0);
      v17 = v41;
      v170 = ((v186 as u64) >> 8) as [u8; 7];
      v169 = v186 as u8;
      v11._0_16_ = v25._0_16_;
      v102 = v186;
      if v49 & 1 == 0 {
        /* kuna: unstructured goto to label_102d8738c */ panic!("kuna: unstructured goto to label_102d8738c");
      }
// label_102d87340:
      v89 = SUB167(v11._0_16_,9);
      v88 = SUB161(v11._0_16_,8);
      v87 = SUB167(v11._0_16_,1);
      v19 = SUB161(v11._0_16_,0);
      v91 = ((v102 as u64) >> 8) as [u8; 7];
      v90 = v102 as u8;
    }
    else {
// label_102d87310:
      v49 = 0;
// label_102d8731c:
      v70 = v71 as u32;
      if v25[0] != 0x19 {
        /* kuna: unstructured goto to label_102d87320 */ panic!("kuna: unstructured goto to label_102d87320");
      }
// label_102d87364:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,v25);
      v11._1_7_ = v168;
      v11[0] = v18;
      v101 = v17;
      v102 = CONCAT71(v170,v169);
      if v49 & 1 != 0 {
        /* kuna: unstructured goto to label_102d87340 */ panic!("kuna: unstructured goto to label_102d87340");
      }
// label_102d8738c:
      v19 = 0xff;
      if 0x19 <= v11[0] {
        v43 = *(v101 as *mut i64);
        *(v101 as *mut i64) = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v11 as u64 | 8);
        }
      }
    }
    v72 = &mut v40;
    v66 = (v19 as u64) as *mut u8;
    v63 = 0x7e5e83a;
    if v19 != 0xff { // branch-flip
      v29 = CONCAT17(v88,v87);
      v187 = v89;
      v189 = v91;
      v188 = v90;
// label_102d87630:
      v40 = v66 as u8;
      v152 = CONCAT71(v187,((v29 as u64) >> 0x38) as u8) as *mut [u8; 16];
      v151 = v29 as [u8; 7];
      v153 = v188;
      v154 = v189;
// label_102d87640:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
      v50 = v17;
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
      v50 = v17;
      if v57 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d87b08 */ panic!("kuna: unstructured goto to label_102d87b08");
      }
      *(v57[1] as *mut u16) = 0x6c6f;
      *v57 = s_107e5e810._42_16_;
      v168 = 0;
      v18 = 0x12;
      v17 = v57;
      v170 = 0;
      v169 = 0x12;
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v11,&mut v18);
      if v75 != core::ptr::null_mut__ { // branch-flip
        if v75 != 0x1 as *mut u8 {
          v51 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v27,v11);
          v68 = v77;
          v69 = v76;
          v66 = v75;
          v47 = v74;
          v67 = core::ptr::null_mut__;
          v56 = (v51 >> 0x39) as u8;
          v70 = 0x158;
          v51 &= v77 as u64;
          v58 = *(&mut (*v76)[v51] as *mut u64);
          v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
// label_102d874b0:
          if v49 != 0 {
            v4 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
            v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
            v52 = *((v69 as i64 + (v51 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v68 as u64) * -8 + -8) as *mut *mut u8);
            if v66 <= v52 {
              /* kuna: unstructured goto to label_102d87d50 */ panic!("kuna: unstructured goto to label_102d87d50");
            }
            if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v11,(v47 as i64 + v52 as i64 * 0x158 + 0x138) as *mut u8) & 1 != 0 {
              v168 = SUB167(v11._0_16_,1);
              v18 = SUB161(v11._0_16_,0);
              v17 = v101;
              v170 = ((v102 as u64) >> 8) as [u8; 7];
              v169 = v102 as u8;
              /* kuna: unstructured goto to label_102d8759c */ panic!("kuna: unstructured goto to label_102d8759c");
            }
            v49 = v49 - 1 & v49;
            /* kuna: unstructured goto to label_102d874b0 */ panic!("kuna: unstructured goto to label_102d874b0");
          }
          if NEON_umaxv(CONCAT17(-(((v58 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v58 as u64) >> 8) as u8 == 0xff),-(v58 as u8 == 0xff)))))))),1) & 1 == 0 {
            v67 = &mut (*v67)[8] as *mut [u8; 16];
            v51 = &mut (*v67)[v51] as u64 & v68 as u64;
            v58 = *(&mut (*v69)[v51] as *mut u64);
            v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_102d874b0 */ panic!("kuna: unstructured goto to label_102d874b0");
          }
          /* kuna: unstructured goto to label_102d87530 */ panic!("kuna: unstructured goto to label_102d87530");
        }
        v46 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v11,&mut v74[0x13][8]);
        v17 = SUB168(v11._0_16_,8);
        v168 = SUB167(v11._0_16_,1);
        v18 = SUB161(v11._0_16_,0);
        v170 = ((v102 as u64) >> 8) as [u8; 7];
        v169 = v102 as u8;
        if v46 == 0 {
          /* kuna: unstructured goto to label_102d87540 */ panic!("kuna: unstructured goto to label_102d87540");
        }
// label_102d8759c:
        v66 = (v18 as u64) as *mut u8;
        v187 = ((v17 as u64) >> 8) as [u8; 7];
        v29 = CONCAT17(v17 as u8,v168);
        v189 = v170;
        v188 = v169;
        if v19 != 0xff && 0x19 <= v19 {
          /* kuna: unstructured goto to label_102d875c4 */ panic!("kuna: unstructured goto to label_102d875c4");
        }
      }
      else {
// label_102d87530:
        v17 = SUB168(v11._0_16_,8);
        v168 = SUB167(v11._0_16_,1);
        v18 = SUB161(v11._0_16_,0);
        v170 = ((v102 as u64) >> 8) as [u8; 7];
        v169 = v102 as u8;
// label_102d87540:
        if 0x19 <= v18 {
          v43 = *(*v17 as *mut i64);
          *(*v17 as *mut i64) = v43 + -1;
          LORelease();
          if v43 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v18 as u64 | 8);
          }
        }
        v66 = 0xff as *mut u8;
        if v19 != 0xff && 0x19 <= v19 {
// label_102d875c4:
          v43 = *(CONCAT71(v89,v88) as *mut i64);
          *(CONCAT71(v89,v88) as *mut i64) = v43 + -1;
          LORelease();
          if v43 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v19 as u64 | 8);
          }
        }
      }
      if v66 as i32 != 0xff {
        /* kuna: unstructured goto to label_102d87630 */ panic!("kuna: unstructured goto to label_102d87630");
      }
      if v75 != core::ptr::null_mut__ {
        if v74[0x13][8] != 0x19 { // branch-flip
          v58 = *(&mut v74[0x13][8] as *mut u64);
          v17 = *(v74[0x14] as *mut *mut [u8; 16]);
          v168 = ((v58 as u64) >> 8) as [u8; 7];
          v18 = v58 as u8;
          v170 = ((*(&mut v74[0x14][8] as *mut u64) as u64) >> 8) as [u8; 7];
          v169 = *(&mut v74[0x14][8] as *mut u64) as u8;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,&mut v74[0x13][8]);
        }
        v152 = v17;
        v151 = v168;
        v40 = v18;
        v153 = v169;
        v154 = v170;
        /* kuna: unstructured goto to label_102d87640 */ panic!("kuna: unstructured goto to label_102d87640");
      }
      v40 = 0xff;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
      v50 = v17;
    }
    v17 = v57;
    v63 = 0x7e5e83a;
    if v17 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d87b08 */ panic!("kuna: unstructured goto to label_102d87b08");
    }
    *(v17[1] as *mut u16) = 0x6c6f;
    *v17 = s_107e5e810._42_16_;
    v168 = 0;
    v18 = 0x12;
    v170 = 0;
    v169 = 0x12;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v29,&mut v18);
    if v75 != core::ptr::null_mut__ { // branch-flip
      if v75 != 0x1 as *mut u8 {
        v51 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v27,&mut v29);
        v47 = v77;
        v68 = v76;
        v66 = v75;
        v67 = v74;
        v43 = 0;
        v56 = (v51 >> 0x39) as u8;
        v51 &= v77 as u64;
        v58 = *(&mut (*v76)[v51] as *mut u64);
        v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
// label_102d87704:
        if v49 != 0 {
          v4 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v52 = *((v68 as i64 + (v51 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v47 as u64) * -8 + -8) as *mut *mut u8);
          if v66 <= v52 {
            /* kuna: unstructured goto to label_102d87d50 */ panic!("kuna: unstructured goto to label_102d87d50");
          }
          if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v29,(v67 as i64 + v52 as i64 * 0x158 + 0x138) as *mut u8) & 1 != 0 {
            v17 = CONCAT17(v188,v187) as *mut [u8; 16];
            v168 = ((v29 as u64) >> 8) as [u8; 7];
            v18 = v29 as u8;
            v170 = (CONCAT17(v190,v189) >> 8) as [u8; 7];
            v169 = v189 as u8;
            /* kuna: unstructured goto to label_102d8798c */ panic!("kuna: unstructured goto to label_102d8798c");
          }
          v49 = v49 - 1 & v49;
          /* kuna: unstructured goto to label_102d87704 */ panic!("kuna: unstructured goto to label_102d87704");
        }
        if NEON_umaxv(CONCAT17(-(((v58 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v58 as u64) >> 8) as u8 == 0xff),-(v58 as u8 == 0xff)))))))),1) & 1 == 0 {
          v43 += 8;
          v51 = v51 + v43 & v47 as u64;
          v58 = *(&mut (*v68)[v51] as *mut u64);
          v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_102d87704 */ panic!("kuna: unstructured goto to label_102d87704");
        }
        /* kuna: unstructured goto to label_102d87780 */ panic!("kuna: unstructured goto to label_102d87780");
      }
      v46 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v29,&mut v74[0x13][8]);
      v14._8_7_ = v187;
      v14._0_8_ = v29;
      v14[0xf] = v188;
      v17 = SUB168(v14._0_16_,8);
      v168 = ((v29 as u64) >> 8) as [u8; 7];
      v18 = v29 as u8;
      v170 = (CONCAT17(v190,v189) >> 8) as [u8; 7];
      v169 = v189 as u8;
      if v46 == 0 {
        /* kuna: unstructured goto to label_102d876c0 */ panic!("kuna: unstructured goto to label_102d876c0");
      }
// label_102d8798c:
      v63 = v18 as u32;
      v156 = ((v17 as u64) >> 8) as [u8; 7];
      v155 = CONCAT17(v17 as u8,v168);
      v158 = v170;
      v157 = v169;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut [u8; 16];
    }
    else {
// label_102d87780:
      v15._8_7_ = v187;
      v15._0_8_ = v29;
      v15[0xf] = v188;
      v17 = SUB168(v15._0_16_,8);
      v168 = ((v29 as u64) >> 8) as [u8; 7];
      v18 = v29 as u8;
      v170 = (CONCAT17(v190,v189) >> 8) as [u8; 7];
      v169 = v189 as u8;
// label_102d876c0:
      if 0x19 <= v18 {
        v43 = *(*v17 as *mut i64);
        *(*v17 as *mut i64) = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v18 as u64 | 8);
        }
      }
      v63 = 0xff;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut [u8; 16];
    }
    if v50 != core::ptr::null_mut__ {
      *(&mut (*v50)[0xf] as *mut u32) = 0x616e756c;
      *v50 = s_107e5ef3f._182_16_;
      v168 = 0;
      v18 = 0x13;
      v170 = 0;
      v169 = 0x13;
      v17 = v50;
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v19,&mut v18);
      if v75 != core::ptr::null_mut__ { // branch-flip
        if v75 != 0x1 as *mut u8 {
          v51 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v27,&mut v19);
          v68 = v77;
          v50 = v76;
          v66 = v75;
          v47 = v74;
          v67 = core::ptr::null_mut__;
          v56 = (v51 >> 0x39) as u8;
          v51 &= v77 as u64;
          v58 = *(&mut (*v76)[v51] as *mut u64);
          v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
// label_102d87898:
          if v49 != 0 {
            v4 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
            v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
            v52 = *((v50 as i64 + (v51 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v68 as u64) * -8 + -8) as *mut *mut u8);
            if v66 <= v52 {
              /* kuna: unstructured goto to label_102d87d50 */ panic!("kuna: unstructured goto to label_102d87d50");
            }
            if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v19,(v47 as i64 + v52 as i64 * 0x158 + 0x138) as *mut u8) & 1 != 0 {
              /* kuna: unstructured goto to label_102d879c0 */ panic!("kuna: unstructured goto to label_102d879c0");
            }
            v49 = v49 - 1 & v49;
            /* kuna: unstructured goto to label_102d87898 */ panic!("kuna: unstructured goto to label_102d87898");
          }
          if NEON_umaxv(CONCAT17(-(((v58 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v58 as u64) >> 8) as u8 == 0xff),-(v58 as u8 == 0xff)))))))),1) & 1 == 0 {
            v67 = &mut (*v67)[8] as *mut [u8; 16];
            v51 = &mut (*v67)[v51] as u64 & v68 as u64;
            v58 = *(&mut (*v50)[v51] as *mut u64);
            v49 = CONCAT17(-(((v58 as u64) >> 0x38) as u8 == v56),CONCAT16(-(((v58 as u64) >> 0x30) as u8 == v56),CONCAT15(-(((v58 as u64) >> 0x28) as u8 == v56),CONCAT14(-(((v58 as u64) >> 0x20) as u8 == v56),CONCAT13(-(((v58 as u64) >> 0x18) as u8 == v56),CONCAT12(-(((v58 as u64) >> 0x10) as u8 == v56),CONCAT11(-(((v58 as u64) >> 8) as u8 == v56),-(v58 as u8 == v56)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_102d87898 */ panic!("kuna: unstructured goto to label_102d87898");
          }
          /* kuna: unstructured goto to label_102d87914 */ panic!("kuna: unstructured goto to label_102d87914");
        }
        v46 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v19,&mut v74[0x13][8]);
        v6._1_7_ = v87;
        v6[0] = v19;
        v6[8] = v88;
        v6._9_7_ = v89;
        v17 = SUB168(v6._0_16_,8);
        if v46 != 0 {
          /* kuna: unstructured goto to label_102d879d0 */ panic!("kuna: unstructured goto to label_102d879d0");
        }
      }
      else {
// label_102d87914:
        v7._1_7_ = v87;
        v7[0] = v19;
        v7[8] = v88;
        v7._9_7_ = v89;
        v17 = SUB168(v7._0_16_,8);
      }
      v11[0] = 0xff;
      v18 = v19;
      v168 = v87;
      v169 = v90;
      v170 = v91;
      if 0x19 <= v19 {
        v43 = *(*v17 as *mut i64);
        *(*v17 as *mut i64) = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v18 as u64 | 8);
        }
      }
      v70 = v11[0] as u32;
      if v11[0] != 0xff {
        /* kuna: unstructured goto to label_102d879ec */ panic!("kuna: unstructured goto to label_102d879ec");
      }
// label_102d87968:
      v69 = 0xffffffffffffffff as *mut [u8; 16];
// label_102d87974:
      if v40 != 0xff {
        v49 = v40 as u64;
        v43 = v49 - 0x17;
        if v40 <= 0x17 {
          v43 = 0;
        }
        if v43 != 0 { // branch-flip
          if v43 != 1 { // branch-flip
            v49 = CONCAT71(v154,v153);
            v50 = &mut v152[1];
          }
          else {
            v49 = CONCAT71(v154,v153);
            v50 = v152;
          }
        }
        else {
          v50 = (&mut v40 as u64 | 1) as *mut [u8; 16];
        }
        if (v49 != 0x12 || ((*(*v50 as *mut i64) != 0x672f69616e65706f || *(&mut (*v50)[8] as *mut i64) != 0x732d312e362d7470) || *(v50[1] as *mut i16) != 0x6c6f)) {
          /* kuna: unstructured goto to label_102d87ad8 */ panic!("kuna: unstructured goto to label_102d87ad8");
        }
        /* kuna: unstructured goto to label_102d87b14 */ panic!("kuna: unstructured goto to label_102d87b14");
      }
// label_102d87ad8:
      v58 = 0xffffffffffffffff;
      /* kuna: unstructured goto to label_102d87ae0 */ panic!("kuna: unstructured goto to label_102d87ae0");
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13);
// label_102d879c0:
    v17 = CONCAT71(v89,v88) as *mut [u8; 16];
// label_102d879d0:
    v11._1_7_ = v87;
    v11[0] = v19;
    v101 = v17;
    v102 = CONCAT71(v91,v90);
    v70 = v19 as u32;
    v18 = v19;
    v168 = v87;
    v169 = v90;
    v170 = v91;
    if v19 == 0xff {
      /* kuna: unstructured goto to label_102d87968 */ panic!("kuna: unstructured goto to label_102d87968");
    }
// label_102d879ec:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u8;
    if v52 != core::ptr::null_mut__ {
      v47 = 0x6d75 as *mut [u8; 16];
      v52[4] = 0x75;
      v52[5] = 0x6d;
      v68 = 0x6964656d as *mut [u8; 16];
      v52[0] = 0x6d;
      v52[1] = 0x65;
      v52[2] = 100;
      v52[3] = 0x69;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v67 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut [u8; 16];
      v66 = v52;
      if v67 != core::ptr::null_mut__ {
        *((v67 as i64 + 4) as *mut u8) = b'u';
        *((v67 as i64 + 5) as *mut u8) = b'm';
        *((v67 as i64 + 0) as *mut u8) = b'm';
        *((v67 as i64 + 1) as *mut u8) = b'e';
        *((v67 as i64 + 2) as *mut u8) = b'd';
        *((v67 as i64 + 3) as *mut u8) = b'i';
        v69 = 0x6 as *mut [u8; 16];
        /* kuna: unstructured goto to label_102d87974 */ panic!("kuna: unstructured goto to label_102d87974");
      }
    }
// label_102d87d44:
    v52 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6) as *mut u8;
// label_102d87d50:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v52,v66,0x1096736a8);
  }
  else {
// label_102d87b08:
    v17 = v50;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
// label_102d87b14:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut [u8; 16];
    if v47 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    (*v47)[2] = b'w';
    *((v47 as i64 + 0) as *mut u8) = b'l';
    *((v47 as i64 + 1) as *mut u8) = b'o';
    v58 = 3;
// label_102d87ae0:
    if v63 == 0xff {
      v73 = 0xffffffffffffffff;
// label_102d87b70:
      v161 = v77;
      v162 = v78._0_8_;
      v163 = v78._8_8_;
      v164 = v27;
      v165 = v79;
      v5._8_8_ = v76 as u64;
      v5._0_8_ = v75 as u64;
      v159 = v28;
      v160 = v74;
      if v70 == 0xff {
        /* kuna: unstructured goto to label_102d87bc4 */ panic!("kuna: unstructured goto to label_102d87bc4");
      }
      if v70 == 0x19 {
        /* kuna: unstructured goto to label_102d87d04 */ panic!("kuna: unstructured goto to label_102d87d04");
      }
      v168 = SUB167(v11._0_16_,1);
      v18 = SUB161(v11._0_16_,0);
      v17 = v101;
      v170 = ((v102 as u64) >> 8) as [u8; 7];
      v169 = v102 as u8;
      loop {
        v70 = v18 as u32;
        v166 = *(&mut v72[0xb1] as *mut u64);
        v167 = *(&mut v72[0xb9] as *mut u64);
        *(&mut v72[0x9f] as *mut u64) = CONCAT71(v170,v169);
// label_102d87bc4:
        v17 = SUB168(v21._0_16_,8);
        v168 = SUB167(v21._0_16_,1);
        v18 = SUB161(v21._0_16_,0);
        v171 = SUB168(v80._0_16_,8);
        v170 = SUB167(v80._0_16_,1);
        v169 = SUB161(v80._0_16_,0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
        if v53 != core::ptr::null_mut__ {
          break;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
// label_102d87d04:
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v18,v11);
      }
      v8._8_8_ = v160 as u64;
      v8._0_8_ = v159;
      *(&mut v53[4] as *mut [u8; 16]) = v5._0_16_;
      v53[6] = v161 as u64;
      v53[7] = v162;
      v53[8] = v163;
      v53[9] = v164;
      *v53 = 1;
      v53[1] = 1;
      *(&mut v53[2] as *mut [u8; 16]) = v8._0_16_;
      v53[10] = v165;
      v53[0xb] = v69 as u64;
      v53[0xc] = v66 as u64;
      v53[0xd] = 6;
      v53[0xe] = v69 as u64;
      v53[0xf] = v67 as u64;
      v53[0x10] = 6;
      v53[0x11] = v58;
      v53[0x12] = v47 as u64;
      v53[0x13] = 3;
      v53[0x14] = v73;
      v53[0x15] = v68 as u64;
      v53[0x16] = 4;
      v53[0x17] = CONCAT71(v151,v40);
      v53[0x18] = v152 as u64;
      v53[0x19] = CONCAT71(v154,v153);
      v53[0x1a] = v11._0_8_;
      v53[0x1b] = v101 as u64;
      v53[0x1c] = v102;
      *(&mut v53[0x1d] as *mut u8) = v70 as u8;
      *((v53 as i64 + 0xe9) as *mut u64) = v166;
      *((v53 as i64 + 0xf1) as *mut u64) = v167;
      v53[0x1f] = *(&mut v72[0x9f] as *mut u64);
      *(&mut v53[0x20] as *mut u8) = v63 as u8;
      v53[0x22] = *(&mut v72[0x2f] as *mut u64);
      *((v53 as i64 + 0x101) as *mut u64) = v155;
      *((v53 as i64 + 0x109) as *mut u64) = CONCAT17(v157,v156);
      v13._1_7_ = v170;
      v13[0] = v169;
      v13._8_8_ = v171;
      v12._1_7_ = v168;
      v12[0] = v18;
      v12._8_8_ = v17 as u64;
      *(&mut v53[0x23] as *mut [u8; 16]) = v12._0_16_;
      *(&mut v53[0x25] as *mut [u8; 16]) = v13._0_16_;
      *a0 = 0;
      a0[1] = v53 as i64;
      if 0x19 <= v25[0] {
        v43 = *(*v41 as *mut i64);
        *(*v41 as *mut i64) = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v41);
        }
      }
      v43 = *(*v42 as *mut i64);
      *(*v42 as *mut i64) = v43 + -1;
      LORelease();
      if v43 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v42);
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v68 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut [u8; 16];
    if v68 != core::ptr::null_mut__ {
      *((v68 as i64 + 0) as *mut u8) = b'h';
      *((v68 as i64 + 1) as *mut u8) = b'i';
      *((v68 as i64 + 2) as *mut u8) = b'g';
      *((v68 as i64 + 3) as *mut u8) = b'h';
      v73 = 4;
      /* kuna: unstructured goto to label_102d87b70 */ panic!("kuna: unstructured goto to label_102d87b70");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
}