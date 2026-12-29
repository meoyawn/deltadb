// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::insert_enclosed_message_text
// Address: 0x1051fc0b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread28insert_enclosed_message_text(mut a0: *mut struct_100, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: u64; // x22
  let mut v2: u64; // x23
  let mut v3: [u64; 138]; // stack - 0xe10
  let mut v4: u64; // d0 | stack - 0x3f0 | stack - 0x9c0 | w8 | x0 | x24
  let mut v5: u64; // d0 | stack - 0x3f0 | stack - 0x9c0
  let mut v6: u8; // stack - 0x370 | w8
  let mut v7: u64; // d0 | stack - 0x2f0 | stack - 0x570
  let mut v8: [u64; 2]; // stack - 0x65
  let mut v9: *mut u64; // x1
  let mut v10: u64; // stack - 0x9c0 | x24
  let mut v11: u64; // stack - 0x9b8 | x25
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: u64; // q0 | stack - 0x3e8 | stack - 0x9b8 | x0 | x25
  let mut v14: u64; // d1 | stack - 0x3e0 | stack - 0x9b0 | x0 | x24
  let mut v15: u64; // q1 | stack - 0x3d8 | stack - 0x9a8 | x1 | x25
  let mut v16: u64; // d2 | stack - 0x3d0 | stack - 0x9a0 | x0
  let mut v17: u64; // q2 | stack - 0x3c8 | stack - 0x998 | x0
  let mut v18: u64; // d3 | stack - 0x3c0 | stack - 0x990 | x2 | x23
  let mut v19: u64; // q3 | stack - 0x3b8 | stack - 0x988 | x22 | x3
  let mut v20: u64; // d0 | stack - 0x3b0 | stack - 0x980 | x0
  let mut v21: u64; // q0 | stack - 0x3a8 | stack - 0x978 | x0
  let mut v22: u64; // d1 | stack - 0x3a0 | stack - 0x970
  let mut v23: u64; // q1 | stack - 0x398 | stack - 0x968
  let mut v24: u64; // d0 | d2 | stack - 0x390 | stack - 0x960
  let mut v25: u64; // q0 | q2 | stack - 0x388 | stack - 0x958
  let mut v26: u64; // d1 | d3 | stack - 0x380 | stack - 0x950
  let mut v27: u64; // q1 | q3 | stack - 0x378 | stack - 0x948
  let mut v28: *mut u64; // q0 | stack - 0x368 | stack - 0x938
  let mut v29: i64; // d1 | stack - 0x360 | stack - 0x930
  let mut v30: u64; // q1 | stack - 0x358 | stack - 0x928
  let mut v31: u64; // d0 | d2 | stack - 0x350 | stack - 0x920
  let mut v32: u64; // q0 | q2 | stack - 0x348 | stack - 0x918
  let mut v33: u64; // d1 | d3 | stack - 0x340 | stack - 0x910
  let mut v34: u64; // q1 | q3 | stack - 0x338 | stack - 0x908
  let mut v35: u64; // d0 | stack - 0x330 | stack - 0x900
  let mut v36: u64; // q0 | stack - 0x328 | stack - 0x8f8
  let mut v37: u64; // d1 | stack - 0x320 | stack - 0x8f0
  let mut v38: u64; // q1 | stack - 0x318 | stack - 0x8e8
  let mut v39: u64; // d0 | d2 | stack - 0x310 | stack - 0x8e0
  let mut v40: u64; // q0 | q2 | stack - 0x308 | stack - 0x8d8
  let mut v41: u64; // d1 | d3 | stack - 0x300 | stack - 0x8d0
  let mut v42: u64; // q1 | q3 | stack - 0x2f8 | stack - 0x8c8
  let mut v43: u64; // d0 | stack - 0x570 | stack - 0x9c0
  let mut v44: u64; // q0 | stack - 0x568 | stack - 0x9b8
  let mut v45: u64; // d1 | stack - 0x560 | stack - 0x9b0
  let mut v46: u64; // q1 | stack - 0x558 | stack - 0x9a8
  let mut v47: [u8; 16]; // d2 | q0 | q2 | stack - 0x550 | stack - 0x998 | stack - 0x9a0
  let mut v48: [u8; 16]; // d3 | q1 | q3 | stack - 0x540 | stack - 0x988 | stack - 0x990
  let mut v49: u64; // d0 | stack - 0x530 | stack - 0x980
  let mut v50: u64; // q0 | stack - 0x528 | stack - 0x978
  let mut v51: u64; // d1 | stack - 0x520 | stack - 0x970
  let mut v52: u64; // q1 | stack - 0x518 | stack - 0x968
  let mut v53: u64; // d0 | d2 | stack - 0x510 | stack - 0x960
  let mut v54: u64; // q0 | q2 | stack - 0x508 | stack - 0x958
  let mut v55: u64; // d1 | d3 | stack - 0x500 | stack - 0x950
  let mut v56: u64; // q1 | q3 | stack - 0x4f8 | stack - 0x948
  let mut v57: u64; // d0 | stack - 0x4f0 | stack - 0x9c0
  let mut v58: u64; // q0 | stack - 0x4e8 | stack - 0x9b8
  let mut v59: u64; // d1 | stack - 0x4e0 | stack - 0x9b0
  let mut v60: u64; // q1 | stack - 0x4d8 | stack - 0x9a8
  let mut v61: [u8; 16]; // d0 | q0 | stack - 0x4d0 | stack - 0x998 | stack - 0x9a0
  let mut v62: [u8; 16]; // d1 | q1 | stack - 0x4c0 | stack - 0x988 | stack - 0x990
  let mut v63: u64; // d0 | stack - 0x4b0 | stack - 0x980
  let mut v64: u64; // q0 | stack - 0x4a8 | stack - 0x978
  let mut v65: u64; // d1 | stack - 0x4a0 | stack - 0x970
  let mut v66: u64; // q1 | stack - 0x498 | stack - 0x968
  let mut v67: u64; // d0 | stack - 0x490 | stack - 0x960
  let mut v68: u64; // q0 | stack - 0x488 | stack - 0x958
  let mut v69: u64; // d1 | stack - 0x480 | stack - 0x950
  let mut v70: u64; // q1 | stack - 0x478 | stack - 0x948
  let mut v71: u64; // d0 | stack - 0x470 | stack - 0x9c0
  let mut v72: u64; // q0 | stack - 0x468 | stack - 0x9b8
  let mut v73: u64; // d1 | stack - 0x460 | stack - 0x9b0
  let mut v74: u64; // q1 | stack - 0x458 | stack - 0x9a8
  let mut v75: [u8; 16]; // d2 | q0 | q2 | stack - 0x450 | stack - 0x998 | stack - 0x9a0
  let mut v76: [u8; 16]; // d3 | q1 | q3 | stack - 0x440 | stack - 0x988 | stack - 0x990
  let mut v77: u64; // d0 | stack - 0x430 | stack - 0x980
  let mut v78: u64; // q0 | stack - 0x428 | stack - 0x978
  let mut v79: u64; // d1 | stack - 0x420 | stack - 0x970
  let mut v80: u64; // q1 | stack - 0x418 | stack - 0x968
  let mut v81: u64; // d0 | d2 | stack - 0x410 | stack - 0x960
  let mut v82: u64; // q0 | q2 | stack - 0x408 | stack - 0x958
  let mut v83: u64; // d1 | d3 | stack - 0x400 | stack - 0x950
  let mut v84: u64; // q1 | q3 | stack - 0x3f8 | stack - 0x948
  let mut v85: u64; // q0 | stack - 0x3e8 | stack - 0x9b8
  let mut v86: u64; // d1 | stack - 0x3e0 | stack - 0x9b0
  let mut v87: u64; // q1 | stack - 0x3d8 | stack - 0x9a8
  let mut v88: [u8; 16]; // d2 | q0 | q2 | stack - 0x3d0 | stack - 0x998 | stack - 0x9a0
  let mut v89: [u8; 16]; // d3 | q1 | q3 | stack - 0x3c0 | stack - 0x988 | stack - 0x990
  let mut v90: u64; // d0 | stack - 0x3b0 | stack - 0x980
  let mut v91: u64; // q0 | stack - 0x3a8 | stack - 0x978
  let mut v92: u64; // d1 | stack - 0x3a0 | stack - 0x970
  let mut v93: u64; // q1 | stack - 0x398 | stack - 0x968
  let mut v94: u64; // d0 | d2 | stack - 0x390 | stack - 0x960
  let mut v95: u64; // q0 | q2 | stack - 0x388 | stack - 0x958
  let mut v96: u64; // d1 | d3 | stack - 0x380 | stack - 0x950
  let mut v97: u64; // q1 | q3 | stack - 0x378 | stack - 0x948
  let mut v98: [u8; 7]; // stack - 0x36f
  let mut v99: *mut u64; // q0 | stack - 0x368 | stack - 0x938 | x0
  let mut v100: i64; // d1 | stack - 0x360 | stack - 0x930 | x8
  let mut v101: u64; // q1 | stack - 0x358 | stack - 0x928
  let mut v102: u64; // d0 | d2 | stack - 0x350 | stack - 0x920
  let mut v103: u64; // q0 | q2 | stack - 0x348 | stack - 0x918
  let mut v104: u64; // d1 | d3 | stack - 0x340 | stack - 0x910
  let mut v105: u64; // q1 | q3 | stack - 0x338 | stack - 0x908
  let mut v106: u64; // d0 | stack - 0x330 | stack - 0x900
  let mut v107: u64; // q0 | stack - 0x328 | stack - 0x8f8
  let mut v108: u64; // d1 | stack - 0x320 | stack - 0x8f0
  let mut v109: u64; // q1 | stack - 0x318 | stack - 0x8e8
  let mut v110: u64; // d0 | d2 | stack - 0x310 | stack - 0x8e0
  let mut v111: u64; // q0 | q2 | stack - 0x308 | stack - 0x8d8
  let mut v112: u64; // d1 | d3 | stack - 0x300 | stack - 0x8d0
  let mut v113: u64; // q1 | q3 | stack - 0x2f8 | stack - 0x8c8
  let mut v114: u64; // q0 | stack - 0x2e8 | stack - 0x568
  let mut v115: u64; // d1 | stack - 0x2e0 | stack - 0x560
  let mut v116: u64; // q1 | stack - 0x2d8 | stack - 0x558
  let mut v117: u64; // d2 | stack - 0x2d0 | stack - 0x550
  let mut v118: u64; // q2 | stack - 0x2c8 | stack - 0x548
  let mut v119: u64; // d3 | stack - 0x2c0 | stack - 0x540
  let mut v120: u64; // q3 | stack - 0x2b8 | stack - 0x538
  let mut v121: u64; // d0 | stack - 0x2b0 | stack - 0x530
  let mut v122: u64; // q0 | stack - 0x2a8 | stack - 0x528
  let mut v123: u64; // d1 | stack - 0x2a0 | stack - 0x520
  let mut v124: u64; // q1 | stack - 0x298 | stack - 0x518
  let mut v125: u64; // d2 | stack - 0x290 | stack - 0x510
  let mut v126: u64; // q2 | stack - 0x288 | stack - 0x508
  let mut v127: u64; // d3 | stack - 0x280 | stack - 0x500
  let mut v128: u64; // q3 | stack - 0x278 | stack - 0x4f8
  let mut v129: u64; // d0 | stack - 0x270 | stack - 0x3f0 | stack - 0x9c0
  let mut v130: u64; // q0 | stack - 0x268 | stack - 0x3e8 | stack - 0x9b8
  let mut v131: u64; // d1 | stack - 0x260 | stack - 0x3e0 | stack - 0x9b0
  let mut v132: u64; // q1 | stack - 0x258 | stack - 0x3d8 | stack - 0x9a8
  let mut v133: u64; // d2 | stack - 0x250 | stack - 0x3d0 | stack - 0x9a0
  let mut v134: u64; // q2 | stack - 0x248 | stack - 0x3c8 | stack - 0x998
  let mut v135: u64; // d3 | stack - 0x240 | stack - 0x3c0 | stack - 0x990
  let mut v136: u64; // q3 | stack - 0x238 | stack - 0x3b8 | stack - 0x988
  let mut v137: u64; // d0 | stack - 0x230 | stack - 0x3b0 | stack - 0x980
  let mut v138: u64; // q0 | stack - 0x228 | stack - 0x3a8 | stack - 0x978
  let mut v139: u64; // d1 | stack - 0x220 | stack - 0x3a0 | stack - 0x970
  let mut v140: u64; // q1 | stack - 0x218 | stack - 0x398 | stack - 0x968
  let mut v141: u64; // d2 | stack - 0x210 | stack - 0x390 | stack - 0x960
  let mut v142: u64; // q2 | stack - 0x208 | stack - 0x388 | stack - 0x958
  let mut v143: u64; // d3 | stack - 0x200 | stack - 0x380 | stack - 0x950
  let mut v144: u64; // q3 | stack - 0x1f8 | stack - 0x378 | stack - 0x948
  let mut v145: *mut u64; // q0 | stack - 0x1e8 | stack - 0x368 | stack - 0x938
  let mut v146: i64; // d1 | stack - 0x1e0 | stack - 0x360 | stack - 0x930
  let mut v147: u64; // q1 | stack - 0x1d8 | stack - 0x358 | stack - 0x928
  let mut v148: u64; // d0 | d2 | stack - 0x1d0 | stack - 0x350 | stack - 0x920
  let mut v149: u64; // q0 | q2 | stack - 0x1c8 | stack - 0x348 | stack - 0x918
  let mut v150: u64; // d1 | d3 | stack - 0x1c0 | stack - 0x340 | stack - 0x910
  let mut v151: u64; // q1 | q3 | stack - 0x1b8 | stack - 0x338 | stack - 0x908
  let mut v152: u64; // d0 | stack - 0x1b0 | stack - 0x330 | stack - 0x900
  let mut v153: u64; // q0 | stack - 0x1a8 | stack - 0x328 | stack - 0x8f8
  let mut v154: u64; // d1 | stack - 0x1a0 | stack - 0x320 | stack - 0x8f0
  let mut v155: u64; // q1 | stack - 0x198 | stack - 0x318 | stack - 0x8e8
  let mut v156: u64; // d0 | d2 | stack - 0x190 | stack - 0x310 | stack - 0x8e0
  let mut v157: u64; // q0 | q2 | stack - 0x188 | stack - 0x308 | stack - 0x8d8
  let mut v158: u64; // d1 | d3 | stack - 0x180 | stack - 0x300 | stack - 0x8d0
  let mut v159: u64; // q1 | q3 | stack - 0x178 | stack - 0x2f8 | stack - 0x8c8
  let mut v160: u64; // d0 | stack - 0x170 | stack - 0x4f0
  let mut v161: u64; // q0 | stack - 0x168 | stack - 0x4e8
  let mut v162: u64; // d1 | stack - 0x160 | stack - 0x4e0
  let mut v163: u64; // q1 | stack - 0x158 | stack - 0x4d8
  let mut v164: u64; // d0 | stack - 0x150 | stack - 0x4d0
  let mut v165: u64; // q0 | stack - 0x148 | stack - 0x4c8
  let mut v166: u64; // d1 | stack - 0x140 | stack - 0x4c0
  let mut v167: u64; // q1 | stack - 0x138 | stack - 0x4b8
  let mut v168: u64; // d0 | stack - 0x130 | stack - 0x4b0
  let mut v169: u64; // q0 | stack - 0x128 | stack - 0x4a8
  let mut v170: u64; // d1 | stack - 0x120 | stack - 0x4a0
  let mut v171: u64; // q1 | stack - 0x118 | stack - 0x498
  let mut v172: u64; // d0 | stack - 0x110 | stack - 0x490
  let mut v173: u64; // q0 | stack - 0x108 | stack - 0x488
  let mut v174: u64; // d1 | stack - 0x100 | stack - 0x480
  let mut v175: u64; // q1 | stack - 0x478 | stack - 0xf8
  let mut v176: u64; // d0 | stack - 0x470 | stack - 0xf0
  let mut v177: u64; // q0 | stack - 0x468 | stack - 0xe8
  let mut v178: u64; // d1 | stack - 0x460 | stack - 0xe0
  let mut v179: u64; // q1 | stack - 0x458 | stack - 0xd8
  let mut v180: u64; // d0 | d2 | stack - 0x450 | stack - 0xd0
  let mut v181: u64; // q0 | q2 | stack - 0x448 | stack - 0xc8
  let mut v182: u64; // d1 | d3 | stack - 0x440 | stack - 0xc0
  let mut v183: u64; // q1 | q3 | stack - 0x438 | stack - 0xb8
  let mut v184: u64; // d0 | stack - 0x430 | stack - 0xb0
  let mut v185: u64; // q0 | stack - 0x428 | stack - 0xa8
  let mut v186: u64; // d1 | stack - 0x420 | stack - 0xa0
  let mut v187: u64; // q1 | stack - 0x418 | stack - 0x98
  let mut v188: u64; // d0 | d2 | stack - 0x410 | stack - 0x90
  let mut v189: u64; // q0 | q2 | stack - 0x408 | stack - 0x88
  let mut v190: u64; // d1 | d3 | stack - 0x400 | stack - 0x80
  let mut v191: u64; // q1 | q3 | stack - 0x3f8 | stack - 0x78
  
  v3[0] = 0;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot9from_data(v3,a1,a4);
  v12 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot35next_composer_draft_opening_storage(v3);
  memcpy(&mut v4,v3,0x450);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(&mut v4);
  v4 = __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer3len(a1,a4);
  v13 = v4;
  v16 = v4;
  v17 = v4;
  v20 = v4;
  v21 = v4;
  v22 = 0x1090f13dd;
  v23 = 1;
  v14 = SUB168(v12,0);
  v15 = SUB168(v12,8);
  v18 = a2;
  v19 = a3;
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&mut v5,a4);
  __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej3_ECsd3o7nXBhynO_6thread(&mut v6,a1,&mut v5,&mut v4,a4);
  if v100 != 3 {
    /* kuna: unstructured goto to label_1051fc5dc */ panic!("kuna: unstructured goto to label_1051fc5dc");
  }
  v10 = *v99;
  v1 = v99[2];
  v2 = v99[3];
  v11 = v99[5];
  if CONCAT71(v98,v6) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,CONCAT71(v98,v6) << 4,8);
  }
  __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&mut v4,a1,v1,0,a4);
  if v4 as u8 != 0xff { // branch-flip
    v49 = v20;
    v50 = v21;
    v51 = v22;
    v52 = v23;
    v53 = v24;
    v54 = v25;
    v55 = v26;
    v56 = v27;
    v43 = v4;
    v44 = v13;
    v45 = v14;
    v46 = v15;
    v47._8_8_ = v17;
    v47._0_8_ = v16;
    v48._8_8_ = v19;
    v48._0_8_ = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&mut v4,a1,v10,1,a4);
    if v4 as u8 == 0xff {
      /* kuna: unstructured goto to label_1051fc5a4 */ panic!("kuna: unstructured goto to label_1051fc5a4");
    }
    v63 = v20;
    v64 = v21;
    v65 = v22;
    v66 = v23;
    v67 = v24;
    v68 = v25;
    v69 = v26;
    v70 = v27;
    v57 = v4;
    v58 = v13;
    v59 = v14;
    v60 = v15;
    v61._8_8_ = v17;
    v61._0_8_ = v16;
    v62._8_8_ = v19;
    v62._0_8_ = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&mut v4,a1,v2,1,a4);
    if v4 as u8 == 0xff {
      /* kuna: unstructured goto to label_1051fc5a4 */ panic!("kuna: unstructured goto to label_1051fc5a4");
    }
    v77 = v20;
    v78 = v21;
    v79 = v22;
    v80 = v23;
    v81 = v24;
    v82 = v25;
    v83 = v26;
    v84 = v27;
    v71 = v4;
    v72 = v13;
    v73 = v14;
    v74 = v15;
    v75._8_8_ = v17;
    v75._0_8_ = v16;
    v76._8_8_ = v19;
    v76._0_8_ = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&mut v4,a1,v1,1,a4);
    if v4 as u8 == 0xff {
      /* kuna: unstructured goto to label_1051fc5a4 */ panic!("kuna: unstructured goto to label_1051fc5a4");
    }
    v90 = v20;
    v91 = v21;
    v92 = v22;
    v93 = v23;
    v94 = v24;
    v95 = v25;
    v96 = v26;
    v97 = v27;
    v5 = v4;
    v85 = v13;
    v86 = v14;
    v87 = v15;
    v88._8_8_ = v17;
    v88._0_8_ = v16;
    v89._8_8_ = v19;
    v89._0_8_ = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&mut v6,a1,v2,0,a4);
    if v6 != 0xff {
      v35 = v106;
      v36 = v107;
      v37 = v108;
      v38 = v109;
      v39 = v110;
      v40 = v111;
      v41 = v112;
      v42 = v113;
      v28 = v99;
      v29 = v100;
      v30 = v101;
      v31 = v102;
      v32 = v103;
      v33 = v104;
      v34 = v105;
      v119 = v48._0_8_;
      v120 = v48._8_8_;
      v117 = v47._0_8_;
      v118 = v47._8_8_;
      v115 = v45;
      v116 = v46;
      v7 = v43;
      v114 = v44;
      v127 = v55;
      v128 = v56;
      v125 = v53;
      v126 = v54;
      v123 = v51;
      v124 = v52;
      v121 = v49;
      v122 = v50;
      v18 = v89._0_8_;
      v19 = v89._8_8_;
      v16 = v88._0_8_;
      v17 = v88._8_8_;
      v14 = v86;
      v15 = v87;
      v4 = v5;
      v13 = v85;
      v26 = v96;
      v27 = v97;
      v24 = v94;
      v25 = v95;
      v22 = v92;
      v23 = v93;
      v20 = v90;
      v21 = v91;
      v135 = v89._0_8_;
      v136 = v89._8_8_;
      v133 = v88._0_8_;
      v134 = v88._8_8_;
      v131 = v86;
      v132 = v87;
      v129 = v5;
      v130 = v85;
      v143 = v96;
      v144 = v97;
      v141 = v94;
      v142 = v95;
      v139 = v92;
      v140 = v93;
      v137 = v90;
      v138 = v91;
      v150 = v104;
      v151 = v105;
      v148 = v102;
      v149 = v103;
      v146 = v100;
      v147 = v101;
      v145 = v99;
      v158 = v112;
      v159 = v113;
      v156 = v110;
      v157 = v111;
      v154 = v108;
      v155 = v109;
      v152 = v106;
      v153 = v107;
      v168 = v63;
      v169 = v64;
      v170 = v65;
      v171 = v66;
      v172 = v67;
      v173 = v68;
      v174 = v69;
      v175 = v70;
      v160 = v57;
      v161 = v58;
      v162 = v59;
      v163 = v60;
      v164 = v61._0_8_;
      v165 = v61._8_8_;
      v166 = v62._0_8_;
      v167 = v62._8_8_;
      v182 = v76._0_8_;
      v183 = v76._8_8_;
      v180 = v75._0_8_;
      v181 = v75._8_8_;
      v178 = v73;
      v179 = v74;
      v176 = v71;
      v177 = v72;
      v190 = v83;
      v191 = v84;
      v188 = v81;
      v189 = v82;
      v186 = v79;
      v187 = v80;
      v184 = v77;
      v185 = v78;
      memcpy(a0,&mut v7,0x180);
      (*a0).field_0x180 = v1;
      (*a0).field_0x188 = v2;
      (*a0).field_0x250 = v184;
      (*a0).field_0x258 = v185;
      (*a0).field_0x260 = v186;
      (*a0).field_0x268 = v187;
      (*a0).field_0x270 = v188;
      (*a0).field_0x278 = v189;
      (*a0).field_0x280 = v190;
      (*a0).field_0x288 = v191;
      (*a0).field_0x210 = v176;
      (*a0).field_0x218 = v177;
      (*a0).field_0x220 = v178;
      (*a0).field_0x228 = v179;
      (*a0).field_0x230 = v180;
      (*a0).field_0x238 = v181;
      (*a0).field_0x240 = v182;
      (*a0).field_0x248 = v183;
      (*a0).field_0x1d0 = v168;
      (*a0).field_0x1d8 = v169;
      (*a0).field_0x1e0 = v170;
      (*a0).field_0x1e8 = v171;
      (*a0).field_0x1f0 = v172;
      (*a0).field_0x1f8 = v173;
      (*a0).field_0x200 = v174;
      (*a0).field_0x208 = v175;
      (*a0).field_0x190 = v160;
      (*a0).field_0x198 = v161;
      (*a0).field_0x1a0 = v162;
      (*a0).field_0x1a8 = v163;
      (*a0).field_0x1b0 = v164;
      (*a0).field_0x1b8 = v165;
      (*a0).field_0x1c0 = v166;
      (*a0).field_0x1c8 = v167;
      return;
    }
    v14 = 1;
    v15 = 0;
    v4 = v10;
    v13 = v11;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v8,a4);
    v9 = v8;
  }
  else {
// label_1051fc5a4:
    v14 = 1;
    v15 = 0;
    v4 = v10;
    v13 = v11;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&mut v5,a4);
    v9 = &mut v5;
  }
  __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej1_ECsd3o7nXBhynO_6thread(&mut v6,a1,v9,&mut v4,a4);
// label_1051fc5dc:
  if CONCAT71(v98,v6) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,CONCAT71(v98,v6) << 4,8);
  }
  (*a0).field_0x0 = 0xff;
  return;
}
