// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::action_groups::ActionGroupIndex>::apply_transition
// Address: 0x103b472f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex16apply_transition(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: *mut u64, mut a4: u64) -> u64 // return-dupe x2, return-dupe x3
{
  let mut v1: u64; // x10 | x8
  let mut v2: u8; // w8 | w9
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x108 | stack - 0x110 | stack - 0x2f8 | stack - 0x300
  let mut v5: [u8; 16]; // d1 | q1 | q2 | stack - 0x100 | stack - 0x2e8 | stack - 0x2f0 | stack - 0xf8
  let mut v6: [u8; 16]; // q0 | q1 | ram 0x109766cb0 | stack - 0x148 | stack - 0x150
  let mut v7: [u8; 16]; // q1 | q2 | ram 0x109766cc0 | stack - 0x138 | stack - 0x140
  let mut v8: u8; // stack - 0x5e8 | w8
  let mut v9: [u8; 16]; // d0 | q0 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x268 | stack - 0x270 | stack - 0x3d8 | stack - 0x3e0 | w8
  let mut v10: u64; // d0 | stack - 0x460 | stack - 0x4e8 | w8
  let mut v11: [u8; 16]; // d1 | q0 | q1 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  let mut v12: [u8; 16]; // q0 | q1 | ram 0x109766cb0 | stack - 0x2b0
  let mut v13: i64; // tmp_ldxn | x8
  let mut v14: *mut u64; // x0 | x20 | x8
  let mut v15: *mut u8; // x0
  let mut v16: u64; // x8
  let mut v17: u64; // x20 | x9
  let mut v18: u64; // x0 | x22
  let mut v19: u64; // x24 | x9
  let mut v20: [u8; 7]; // stack - 0x5e7
  let mut v21: u64; // q0 | stack - 0x5e0
  let mut v22: u64; // d1 | stack - 0x5d8
  let mut v23: u64; // q1 | stack - 0x5d0
  let mut v24: u64; // d0 | stack - 0x5c8
  let mut v25: u64; // q0 | stack - 0x5c0
  let mut v26: u64; // d1 | stack - 0x5b8
  let mut v27: u64; // q1 | stack - 0x5b0
  let mut v28: u64; // d0 | stack - 0x5a8
  let mut v29: u64; // q0 | stack - 0x5a0
  let mut v30: u64; // d1 | stack - 0x598
  let mut v31: u64; // q1 | stack - 0x590
  let mut v32: u64; // d0 | stack - 0x588
  let mut v33: u64; // q0 | stack - 0x580
  let mut v34: u64; // d1 | stack - 0x578
  let mut v35: u64; // q1 | stack - 0x570
  let mut v36: u64; // d0 | stack - 0x568
  let mut v37: u64; // q0 | stack - 0x560
  let mut v38: u64; // d1 | stack - 0x558
  let mut v39: u64; // q1 | stack - 0x550
  let mut v40: u64; // d0 | stack - 0x548
  let mut v41: u64; // q0 | stack - 0x540
  let mut v42: u64; // d1 | stack - 0x538
  let mut v43: u64; // q1 | stack - 0x530
  let mut v44: u64; // d0 | stack - 0x528
  let mut v45: u64; // q0 | stack - 0x520
  let mut v46: u64; // d1 | stack - 0x518
  let mut v47: u64; // q1 | stack - 0x510
  let mut v48: u64; // d0 | stack - 0x508
  let mut v49: u64; // q0 | stack - 0x500
  let mut v50: u64; // d1 | stack - 0x4f8
  let mut v51: u64; // q1 | stack - 0x4f0
  let mut v52: u64; // d0 | stack - 0x4e8
  let mut v53: *mut i64; // q0 | stack - 0x4e0
  let mut v54: u64; // d1 | stack - 0x4d8
  let mut v55: u64; // q1 | stack - 0x4d0
  let mut v56: u64; // d0 | stack - 0x4c8
  let mut v57: u64; // q0 | stack - 0x4c0
  let mut v58: u64; // d1 | stack - 0x4b8
  let mut v59: u64; // q1 | stack - 0x4b0
  let mut v60: u64; // d0 | stack - 0x4a8
  let mut v61: u64; // q0 | stack - 0x4a0
  let mut v62: u64; // d1 | stack - 0x498
  let mut v63: u64; // q1 | stack - 0x490
  let mut v64: u64; // d0 | stack - 0x488
  let mut v65: u64; // q0 | stack - 0x480
  let mut v66: u64; // d1 | stack - 0x478
  let mut v67: u64; // q1 | stack - 0x470
  let mut v68: u8; // stack - 0x468 | w24
  let mut v69: *mut i64; // q0 | stack - 0x458 | stack - 0x4e0 | x1 | x8
  let mut v70: u64; // d1 | stack - 0x450 | stack - 0x4d8 | x2
  let mut v71: u64; // q1 | stack - 0x448 | stack - 0x4d0
  let mut v72: u64; // d0 | stack - 0x420 | stack - 0x4a8
  let mut v73: u64; // q0 | stack - 0x418 | stack - 0x4a0
  let mut v74: u64; // d1 | stack - 0x410 | stack - 0x498
  let mut v75: u64; // q1 | stack - 0x408 | stack - 0x490
  let mut v76: u64; // d0 | stack - 0x400 | stack - 0x488
  let mut v77: u64; // q0 | stack - 0x3f8 | stack - 0x480
  let mut v78: u64; // d1 | stack - 0x3f0 | stack - 0x478
  let mut v79: u64; // q1 | stack - 0x3e8 | stack - 0x470
  let mut v80: u64; // d0 | stack - 0x170 | stack - 0x3e0
  let mut v81: u64; // q0 | stack - 0x168 | stack - 0x3d8
  let mut v82: u64; // d1 | stack - 0x160 | stack - 0x3d0
  let mut v83: u64; // q1 | stack - 0x158 | stack - 0x3c8
  let mut v84: [u8; 16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x3c0
  let mut v85: [u8; 16]; // d1 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x3b0
  let mut v86: u64; // d0 | stack - 0x130 | stack - 0x3a0
  let mut v87: u64; // q0 | stack - 0x128 | stack - 0x398
  let mut v88: *mut (); // d1 | stack - 0x120 | stack - 0x390
  let mut v89: *mut u64; // q1 | stack - 0x118 | stack - 0x388
  let mut v90: u64; // d0 | stack - 0x110 | stack - 0x380
  let mut v91: u64; // q0 | stack - 0x108 | stack - 0x378
  let mut v92: u64; // d1 | stack - 0x100 | stack - 0x370
  let mut v93: u64; // q1 | stack - 0x368 | stack - 0xf8
  let mut v94: u64; // d0 | stack - 0x170 | stack - 0x360
  let mut v95: u64; // q0 | stack - 0x168 | stack - 0x358
  let mut v96: u64; // d1 | d2 | stack - 0x160 | stack - 0x350
  let mut v97: u64; // q1 | q2 | stack - 0x158 | stack - 0x348
  let mut v98: u64; // d0 | d2 | stack - 0x150 | stack - 0x340
  let mut v99: u64; // q0 | q2 | stack - 0x148 | stack - 0x338
  let mut v100: u64; // d1 | d2 | d3 | stack - 0x140 | stack - 0x330
  let mut v101: u64; // q1 | q2 | q3 | stack - 0x138 | stack - 0x328
  let mut v102: u64; // d0 | stack - 0x130 | stack - 0x320
  let mut v103: u64; // q0 | stack - 0x128 | stack - 0x318
  let mut v104: *mut (); // d1 | stack - 0x120 | stack - 0x310
  let mut v105: *mut u64; // q1 | stack - 0x118 | stack - 0x308
  let mut v106: u64; // d0 | stack - 0x110 | stack - 0x300
  let mut v107: u64; // q0 | stack - 0x108 | stack - 0x2f8
  let mut v108: u64; // d1 | stack - 0x100 | stack - 0x2f0
  let mut v109: u64; // q1 | stack - 0x2e8 | stack - 0xf8
  let mut v110: [u8; 16]; // d0 | q0 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  let mut v111: [u8; 16]; // d1 | q0 | q1 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  let mut v112: [u8; 16]; // q1 | q2 | ram 0x109766cc0 | stack - 0x2a0
  let mut v113: [u8; 16]; // d1 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x258 | stack - 0x260 | stack - 0x3c8 | stack - 0x3d0
  let mut v114: u64; // d0 | stack - 0x150 | stack - 0x250 | stack - 0x3c0
  let mut v115: u64; // q0 | stack - 0x148 | stack - 0x248 | stack - 0x3b8
  let mut v116: u64; // d1 | stack - 0x140 | stack - 0x240 | stack - 0x3b0
  let mut v117: u64; // q1 | stack - 0x138 | stack - 0x238 | stack - 0x3a8
  let mut v118: u64; // d0 | d1 | stack - 0x130 | stack - 0x230 | stack - 0x3a0
  let mut v119: u64; // q0 | q1 | stack - 0x128 | stack - 0x228 | stack - 0x398
  let mut v120: *mut (); // d0 | d1 | stack - 0x120 | stack - 0x220 | stack - 0x390
  let mut v121: *mut u64; // q0 | q1 | stack - 0x118 | stack - 0x218 | stack - 0x388
  let mut v122: u64; // d0 | stack - 0x110 | stack - 0x210 | stack - 0x380
  let mut v123: u64; // q0 | stack - 0x108 | stack - 0x208 | stack - 0x378
  let mut v124: u64; // d1 | stack - 0x100 | stack - 0x200 | stack - 0x370
  let mut v125: u64; // q1 | stack - 0x1f8 | stack - 0x368 | stack - 0xf8
  let mut v126: u64; // d0 | d1 | stack - 0x170 | stack - 0x1f0 | stack - 0x360 | stack - 0xf0
  let mut v127: u64; // q0 | q1 | stack - 0x168 | stack - 0x1e8 | stack - 0x358 | stack - 0xe8
  let mut v128: u64; // d0 | d1 | stack - 0x160 | stack - 0x1e0 | stack - 0x350 | stack - 0xe0
  let mut v129: u64; // q0 | q1 | stack - 0x158 | stack - 0x1d8 | stack - 0x348 | stack - 0xd8
  let mut v130: u64; // d0 | d2 | stack - 0x150 | stack - 0x1d0 | stack - 0x340 | stack - 0xd0
  let mut v131: u64; // q0 | q2 | stack - 0x148 | stack - 0x1c8 | stack - 0x338 | stack - 0xc8
  let mut v132: u64; // d1 | d3 | stack - 0x140 | stack - 0x1c0 | stack - 0x330 | stack - 0xc0
  let mut v133: u64; // q1 | q3 | stack - 0x138 | stack - 0x1b8 | stack - 0x328 | stack - 0xb8
  let mut v134: u64; // d0 | stack - 0x130 | stack - 0x1b0 | stack - 0x320 | stack - 0xb0 | x8
  let mut v135: u64; // q0 | stack - 0x128 | stack - 0x1a8 | stack - 0x318 | stack - 0xa8 | x20 | x4
  let mut v136: *mut (); // d1 | stack - 0x120 | stack - 0x1a0 | stack - 0x310 | stack - 0xa0 | x0 | x22
  let mut v137: *mut u64; // q1 | stack - 0x118 | stack - 0x198 | stack - 0x308 | stack - 0x98 | x21 | x3
  let mut v138: [u8; 16]; // d0 | q0 | q2 | stack - 0x108 | stack - 0x110 | stack - 0x188 | stack - 0x190 | stack - 0x2f8 | stack - 0x300 | stack - 0x90
  let mut v139: [u8; 16]; // d1 | d2 | q1 | q2 | q3 | stack - 0x100 | stack - 0x178 | stack - 0x180 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x80 | stack - 0xf8
  let mut v140: [u8; 16]; // d0 | q0 | stack - 0x288 | stack - 0x290 | stack - 0x2b0 | stack - 0x70
  let mut v141: [u8; 16]; // d1 | q1 | stack - 0x278 | stack - 0x280 | stack - 0x2a0 | stack - 0x60
  
  v130 = *(a2[10] as *mut u64);
  v131 = *(&mut a2[10][8] as *mut u64);
  v132 = *(a2[0xb] as *mut u64);
  v133 = *(&mut a2[0xb][8] as *mut u64);
  v134 = *(a2[0xc] as *mut u64);
  v122 = *(a2[6] as *mut u64);
  v123 = *(&mut a2[6][8] as *mut u64);
  v124 = *(a2[7] as *mut u64);
  v125 = *(&mut a2[7][8] as *mut u64);
  v126 = *(a2[8] as *mut u64);
  v127 = *(&mut a2[8][8] as *mut u64);
  v128 = *(a2[9] as *mut u64);
  v129 = *(&mut a2[9][8] as *mut u64);
  v114 = *(a2[2] as *mut u64);
  v115 = *(&mut a2[2][8] as *mut u64);
  v116 = *(a2[3] as *mut u64);
  v117 = *(&mut a2[3][8] as *mut u64);
  v118 = *(a2[4] as *mut u64);
  v119 = *(&mut a2[4][8] as *mut u64);
  v120 = *(a2[5] as *mut *mut ());
  v121 = *(&mut a2[5][8] as *mut *mut u64);
  v9._0_16_ = *a2;
  v113._0_16_ = a2[1];
  v135 = a4;
  v136 = a0;
  v137 = a3;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateNtNtCs5yj3heXl1W2_12delta_common13action_groups16ActionTransitionNCNvMs2_B1y_NtB1y_16ActionGroupIndex16apply_transition0EB1A_(&mut v8,a0,v9);
  v2 = v8 - 3;
  if v8 <= 2 {
    v2 = 1;
  }
  if 2 <= v2 {
    if v2 == 2 {
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_21CachedResponseActions17close_pending_run(a1,*((a0 as i64 + 0xe88) as *mut u8));
      return 0;
    }
    if v2 != 3 {
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_21CachedResponseActions17close_pending_run(a1,*((a0 as i64 + 0xe88) as *mut u8));
      *(&mut a1[0x83] as *mut u8) = 1;
      return 1;
    }
    __RNvMs3_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_21CachedResponseActions17close_pending_run(a1,*((a0 as i64 + 0xe88) as *mut u8));
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,a3[1],0);
    a1[0x7a] = v118;
    a1[0x7b] = v119;
    a1[0x7c] = v120 as u64;
    a1[0x7d] = v121 as u64;
    a1[0x7e] = v122;
    a1[0x7f] = v123;
    a1[0x80] = v124;
    a1[0x81] = v125;
    a1[0x72] = v9._0_8_;
    a1[0x73] = v9._8_8_;
    a1[0x74] = v113._0_8_;
    a1[0x75] = v113._8_8_;
    a1[0x76] = v114;
    a1[0x77] = v115;
    a1[0x78] = v116;
    a1[0x79] = v117;
    return 0;
  }
  if v2 == 0 {
    return 0;
  }
  v72 = v60;
  v73 = v61;
  v74 = v62;
  v75 = v63;
  v76 = v64;
  v77 = v65;
  v78 = v66;
  v79 = v67;
  v10 = v52;
  v69 = v53;
  v70 = v54;
  v71 = v55;
  v19 = v68 as u64;
  v18 = a3[1];
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,v18,0);
  a1[0x7a] = v118;
  a1[0x7b] = v119;
  a1[0x7c] = v120 as u64;
  a1[0x7d] = v121 as u64;
  a1[0x7e] = v122;
  a1[0x7f] = v123;
  a1[0x80] = v124;
  a1[0x81] = v125;
  a1[0x72] = v9._0_8_;
  a1[0x73] = v9._8_8_;
  a1[0x74] = v113._0_8_;
  a1[0x75] = v113._8_8_;
  v6._8_8_ = v115;
  v6._0_8_ = v114;
  v7._8_8_ = v117;
  v7._0_8_ = v116;
  *(&mut a1[0x76] as *mut [u8; 16]) = v6._0_16_;
  *(&mut a1[0x78] as *mut [u8; 16]) = v7._0_16_;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,*a3,1);
  if v9[0] == 0xff {
// label_103b4763c:
    if v10 as u8 != 0x3 {
      return 0;
    }
    v13 = *v69;
    *v69 = v13 + -1;
    LORelease();
    if v13 != 1 {
      return 0;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v10 as u64 | 8);
    return 0;
  }
  v86 = v118;
  v87 = v119;
  v88 = v120;
  v89 = v121;
  v90 = v122;
  v91 = v123;
  v92 = v124;
  v93 = v125;
  v80 = v9._0_8_;
  v81 = v9._8_8_;
  v82 = v113._0_8_;
  v83 = v113._8_8_;
  v84._8_8_ = v115;
  v84._0_8_ = v114;
  v85._8_8_ = v117;
  v85._0_8_ = v116;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,v18,0);
  v7._0_16_ = dat_109766cc0;
  v6._0_16_ = dat_109766cb0;
  if v9[0] == 0xff {
    /* kuna: unstructured goto to label_103b4763c */ panic!("kuna: unstructured goto to label_103b4763c");
  }
  v102 = v118;
  v103 = v119;
  v104 = v120;
  v105 = v121;
  v106 = v122;
  v107 = v123;
  v108 = v124;
  v109 = v125;
  v94 = v9._0_8_;
  v95 = v9._8_8_;
  v96 = v113._0_8_;
  v97 = v113._8_8_;
  v98 = v114;
  v99 = v115;
  v100 = v116;
  v101 = v117;
  v16 = *a1;
  if v16 != 0xffffffffffffffff {
    a1[0x5b] = a1[0x5b] + 1;
    v17 = a1[3];
    if v17 == 5 {
      v1 = 0;
      if v16 <= a1[2] + 1 {
        v1 = v16;
      }
      v17 = 4;
      a1[2] = (a1[2] + 1) - v1;
      a1[3] = 4;
    }
    if v17 == v16 {
      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorE4growCs5yj3heXl1W2_12delta_common(a1);
      v17 = a1[3];
      v16 = *a1;
    }
    a1[3] = v17 + 1;
    v1 = 0;
    if v16 <= a1[2] + v17 {
      v1 = v16;
    }
    v14 = (a1[1] + ((a1[2] + v17) - v1) * 0x80) as *mut u64;
    v14[8] = v86;
    v14[9] = v87;
    v14[10] = v88 as u64;
    v14[0xb] = v89 as u64;
    v14[0xc] = v90;
    v14[0xd] = v91;
    v14[0xe] = v92;
    v14[0xf] = v93;
    *v14 = v80;
    v14[1] = v81;
    v14[2] = v82;
    v14[3] = v83;
    *(&mut v14[4] as *mut [u8; 16]) = v84._0_16_;
    *(&mut v14[6] as *mut [u8; 16]) = v85._0_16_;
    if v10 as u8 == 0x3 {
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(&mut a1[0x57],v69,v70);
    }
    v16 = 0;
    v3._8_8_ = v105 as u64;
    v3._0_8_ = v104 as u64;
    a1[0x1f] = v102;
    a1[0x20] = v103;
    a1[0x17] = v94;
    a1[0x18] = v95;
    a1[0x19] = v96;
    a1[0x1a] = v97;
    a1[0x1b] = v98;
    a1[0x1c] = v99;
    a1[0x1d] = v100;
    a1[0x1e] = v101;
    v4._8_8_ = v107;
    v4._0_8_ = v106;
    v5._8_8_ = v109;
    v5._0_8_ = v108;
    *(&mut a1[0x21] as *mut [u8; 16]) = v3._0_16_;
    *(&mut a1[0x23] as *mut [u8; 16]) = v4._0_16_;
    *(&mut a1[0x25] as *mut [u8; 16]) = v5._0_16_;
    *((a1 as i64 + v19 * 4 + 0x2e0) as *mut i32) = *((a1 as i64 + v19 * 4 + 0x2e0) as *mut i32) + 1;
    v19 = a1[5];
    v17 = a1[6];
    loop {
      if v17 == v16 {
        if v17 == a1[4] {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs5yj3heXl1W2_12delta_common13action_groups14ActionCategoryE8grow_oneBQ_(&mut a1[4]);
          v19 = a1[5];
        }
        *((v19 + v17) as *mut u8) = v68;
        a1[6] = v17 + 1;
        return 0;
      }
      v15 = (v19 + v16) as *mut u8;
      v16 += 1;
      if !(*v15 != v68) {
        break;
      }
    }
    return 0;
  }
  v3._0_16_ = ZEXT816(0);
  v11._0_16_ = v3._0_16_;
  *(&mut v11[v19 * 4] as *mut u32) = 1;
  v12._0_16_ = v6._0_16_;
  v112._0_16_ = v7._0_16_;
  v110._0_16_ = v3._0_16_;
  v111._0_16_ = v3._0_16_;
  if v10 as u8 == 0x3 {
    v13 = *v69;
    *v69 = v13 + 1;
    if v13 < 0 {
      v18 = (*(SoftwareBreakpoint(1,0x103b4792c) as *mut *const ()))(); // jump-as-call, return-dupe
      return v18;
    }
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(v12,v69,v70);
  }
  v118 = v86;
  v119 = v87;
  v120 = v88;
  v121 = v89;
  v122 = v90;
  v123 = v91;
  v124 = v92;
  v125 = v93;
  v9._8_8_ = v81;
  v9._0_8_ = v80;
  v113._8_8_ = v83;
  v113._0_8_ = v82;
  v114 = v84._0_8_;
  v115 = v84._8_8_;
  v116 = v85._0_8_;
  v117 = v85._8_8_;
  v130 = v98;
  v131 = v99;
  v132 = v100;
  v133 = v101;
  v126 = v94;
  v127 = v95;
  v128 = v96;
  v129 = v97;
  v134 = v102;
  v135 = v103;
  v136 = v104;
  v137 = v105;
  v138._8_8_ = v107;
  v138._0_8_ = v106;
  v139._8_8_ = v109;
  v139._0_8_ = v108;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8) as *mut u64;
  if v14 != core::ptr::null_mut__ {
    v14[8] = v86;
    v14[9] = v87;
    v14[10] = v88 as u64;
    v14[0xb] = v89 as u64;
    v14[0xc] = v90;
    v14[0xd] = v91;
    v14[0xe] = v92;
    v14[0xf] = v93;
    *v14 = v80;
    v14[1] = v81;
    v14[2] = v82;
    v14[3] = v83;
    v14[4] = v84._0_8_;
    v14[5] = v84._8_8_;
    v14[6] = v85._0_8_;
    v14[7] = v85._8_8_;
    v140._0_16_ = v12._0_16_;
    v141._0_16_ = v112._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1) as *mut u8;
    if v15 != core::ptr::null_mut__ {
      *v15 = v68;
      *a1 = 1;
      a1[1] = v14 as u64;
      a1[2] = dat_106fe7050;
      a1[3] = dat_106fe7058;
      a1[4] = 1;
      a1[5] = v15 as u64;
      a1[6] = 1;
      a1[0x1f] = v134;
      a1[0x20] = v135;
      a1[0x21] = v136 as u64;
      a1[0x22] = v137 as u64;
      a1[0x23] = v138._0_8_;
      a1[0x24] = v138._8_8_;
      a1[0x25] = v139._0_8_;
      a1[0x26] = v139._8_8_;
      a1[0x17] = v126;
      a1[0x18] = v127;
      a1[0x19] = v128;
      a1[0x1a] = v129;
      a1[0x1b] = v130;
      a1[0x1c] = v131;
      a1[0x1d] = v132;
      a1[0x1e] = v133;
      a1[0xf] = v118;
      a1[0x10] = v119;
      a1[0x11] = v120 as u64;
      a1[0x12] = v121 as u64;
      a1[0x13] = v122;
      a1[0x14] = v123;
      a1[0x15] = v124;
      a1[0x16] = v125;
      a1[7] = v9._0_8_;
      a1[8] = v9._8_8_;
      a1[9] = v113._0_8_;
      a1[10] = v113._8_8_;
      a1[0xb] = v114;
      a1[0xc] = v115;
      a1[0xd] = v116;
      a1[0xe] = v117;
      a1[0x3f] = v44;
      a1[0x40] = v45;
      a1[0x41] = v46;
      a1[0x42] = v47;
      a1[0x43] = v48;
      a1[0x44] = v49;
      a1[0x45] = v50;
      a1[0x46] = v51;
      a1[0x37] = v36;
      a1[0x38] = v37;
      a1[0x39] = v38;
      a1[0x3a] = v39;
      a1[0x3b] = v40;
      a1[0x3c] = v41;
      a1[0x3d] = v42;
      a1[0x3e] = v43;
      a1[0x2f] = v28;
      a1[0x30] = v29;
      a1[0x31] = v30;
      a1[0x32] = v31;
      a1[0x33] = v32;
      a1[0x34] = v33;
      a1[0x35] = v34;
      a1[0x36] = v35;
      a1[0x27] = CONCAT71(v20,v8);
      a1[0x28] = v21;
      a1[0x29] = v22;
      a1[0x2a] = v23;
      a1[0x2b] = v24;
      a1[0x2c] = v25;
      a1[0x2d] = v26;
      a1[0x2e] = v27;
      a1[0x4f] = v60;
      a1[0x50] = v61;
      a1[0x51] = v62;
      a1[0x52] = v63;
      a1[0x53] = v64;
      a1[0x54] = v65;
      a1[0x55] = v66;
      a1[0x56] = v67;
      a1[0x47] = v52;
      a1[0x48] = v53 as u64;
      a1[0x49] = v54;
      a1[0x4a] = v55;
      a1[0x4b] = v56;
      a1[0x4c] = v57;
      a1[0x4d] = v58;
      a1[0x4e] = v59;
      a1[0x57] = v140._0_8_;
      a1[0x58] = v140._8_8_;
      a1[0x59] = v141._0_8_;
      a1[0x5a] = v141._8_8_;
      a1[0x5b] = 1;
      a1[0x5e] = v110._0_8_;
      a1[0x5f] = v110._8_8_;
      a1[0x60] = v111._0_8_;
      a1[0x61] = v111._8_8_;
      a1[0x5c] = v11._0_8_;
      a1[0x5d] = v11._8_8_;
      return 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,1);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x80);
  v18 = (*(SoftwareBreakpoint(1,0x103b4792c) as *mut *const ()))();
  return v18;
}
