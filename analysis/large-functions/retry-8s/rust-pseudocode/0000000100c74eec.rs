// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c74eec; symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19add_thread_instance

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19add_thread_instance(mut a0: i64, mut a1: *mut u32, mut a2: *mut u64, mut a3: u32, mut a4: u64, mut a5: *mut i64) // ternary
{
  let mut v1: u32; // w23
  let mut v2: u32; // w24
  let mut v3: *mut u32; // stack - 0x3598 | stack - 0x80f8 | x10
  let mut v4: [u8; 16]; // q1 | stack - 0x3588 | stack - 0x8020 | stack - 0x8028 | stack - 0xc0
  let mut v5: [u8; 16]; // q1 | stack - 0x7e58 | stack - 0x7fe8 | stack - 0x7ff0
  let mut v6: [u8; 16]; // q0 | q1 | stack - 0x7e48 | stack - 0x7fd8
  let mut v7: [u8; 16]; // q0 | q2 | stack - 0x7e38 | stack - 0x7fc8 | stack - 0x7fd0
  let mut v8: [u8; 16]; // q0 | stack - 0x90
  let mut v9: [u8; 16]; // q0 | q3 | stack - 0x359c | stack - 0x35a0 | stack - 0x7fc0
  let mut v10: [u8; 16]; // q0 | q2 | stack - 0x359c | stack - 0x35a0 | x1:x0
  let mut v11: [u8; 16]; // q1 | stack - 0x359c | stack - 0x35a0
  let mut v12: [u8; 8]; // q0 | stack - 0x359c | stack - 0x35a0 | stack - 0xd0 | w8
  let mut v13: [u8; 16]; // q3 | stack - 0x3588
  let mut v14: [u8; 16]; // q2 | stack - 0x3588
  let mut v15: [u8; 16]; // stack - 0xcf
  let mut v16: [u8; 16]; // stack - 0x6a0f
  let mut v17: [u8; 16]; // stack - 0x6a0f
  let mut v18: u8; // stack - 0x809a | w22
  let mut v19: *mut *mut i64; // stack - 0x3590 | x20
  let mut v20: u64; // d0 | d1 | stack - 0x35a0 | stack - 0x7f60 | stack - 0x80d0
  let mut v21: u64; // stack - 0x359c | stack - 0x35a0
  let mut v22: u64; // d0 | stack - 0x8098
  let mut v23: u32; // stack - 0x8078
  let mut v24: u64; // d0 | stack - 0x8058
  let mut v25: u64; // d1 | stack - 0x8038
  let mut v26: u64; // d1 | stack - 0x8018
  let mut v27: [u8; 8]; // d0 | q0 | stack - 0x6a10 | stack - 0x7f5f | stack - 0x7f60 | x8
  let mut v28: [u8; 8]; // d0 | q0 | stack - 0x6a0f | stack - 0x6a10 | stack - 0x7f60 | stack - 0x8074 | stack - 0x8078 | w8
  let mut v29: u8; // stack - 0x809a | tmpzr | w22 | w8 | zr
  let mut v30: u8; // stack - 0x8099 | w0
  let mut v31: [u8; 32]; // stack - 0x6a30
  let mut v32: u64; // d0 | d1 | stack - 0x3580 | stack - 0x35c0
  let mut v33: u64; // q0 | stack - 0x7f98
  let mut v34: u64; // d1 | stack - 0x7ed8 | stack - 0x8018
  let mut v35: u64; // d0 | stack - 0x150
  let mut v36: u64; // d0 | stack - 0x110
  let mut v37: u32; // stack - 0xec | stack - 0xf0 | w1 | w2
  let mut v38: *mut i64; // d0 | stack - 0xb0 | x8
  let mut v39: [[u8; 16]; 2]; // d0 | q0 | stack - 0x130 | stack - 0x8050 | stack - 0x8058
  let mut v40: [u8; 488]; // stack - 0x4c8
  let mut v41: [u8; 400]; // stack - 0x2e0
  let mut v42: *mut i64; // d0 | stack - 0x7fa0 | stack - 0x80e8 | x19
  let mut v43: [u8; 32]; // stack - 0x5530
  let mut v44: *mut *mut i64; // d1 | q0 | stack - 0x3590 | x20 | x8
  let mut v45: i64; // stack - 0x55f0 | tmp_ldxn | x23 | x8
  let mut v46: *mut i64; // stack - 0x80e0 | stack - 0x8170 | stack - 0xa8 | x0 | x25 | x26 | x5 | x8
  let mut v47: *mut u64; // stack - 0x8160 | x0 | x27
  let mut v48: *mut u32; // stack - 0x3598 | stack - 0x6a08 | x0 | x19
  let mut v49: u64; // stack - 0x35a0 | stack - 0x8100 | x0 | x11
  let mut v50: u64; // x1
  let mut v51: i64; // tmp_ldxn | x1 | x20 | x22 | x25 | x8 | x9
  let mut v52: u64; // tmp_ldxn | x1 | x11 | x8 | x9
  let mut v53: *mut i64; // stack - 0x7fa0 | stack - 0x80e8 | x1 | x19 | x20 | x3 | x8
  let mut v54: u64; // stack - 0x8110 | x4 | x8
  let mut v55: u64; // stack - 0x8118 | x8
  let mut v56: u64; // x8
  let mut v57: u64; // x8
  let mut v58: *mut u64; // stack - 0x7e08 | stack - 0x80f0 | x0 | x8 | x9
  let mut v59: u64; // stack - 0x8108 | x10 | x3
  let mut v60: *mut i64; // stack - 0x6a00 | stack - 0x6a08 | stack - 0x7fa0 | stack - 0x80e8 | x19 | x2
  let mut v61: *mut i64; // stack - 0x6a00 | stack - 0x6a08 | stack - 0x7fa0 | stack - 0x80e8 | x19
  let mut v62: *mut u32; // stack - 0x7f60 | stack - 0x80f0 | x1 | x24 | x28
  let mut v63: *mut i64; // stack - 0x80e0 | stack - 0x8170 | stack - 0xa8 | x0 | x25 | x26 | x5 | x8
  let mut v64: *mut u64; // stack - 0x8130 | x2 | x27
  let mut v65: *mut u32; // stack - 0x7f60 | stack - 0x80f0 | x1 | x24 | x28
  let mut v66: *mut u64; // stack - 0x8130 | x2 | x27 | x9
  let mut v67: u64; // stack - 0x5558 | stack - 0x8128 | x8
  let mut v68: *mut u32; // q0 | q1 | stack - 0x3598 | stack - 0x7f58 | stack - 0x80c8
  let mut v69: [u8; 16]; // q1 | q2 | stack - 0x3590 | stack - 0x80c0
  let mut v70: [u8; 16]; // q0 | q1 | q2 | stack - 0x3580 | stack - 0x80b0
  let mut v71: u64; // q0 | stack - 0x8090
  let mut v72: u64; // d1 | stack - 0x8088
  let mut v73: u64; // q1 | stack - 0x8080
  let mut v74: u32; // stack - 0x8074
  let mut v75: i64; // q0 | stack - 0x6a08 | stack - 0x8070 | x0
  let mut v76: u64; // d1 | stack - 0x6a00 | stack - 0x8068
  let mut v77: u64; // q1 | stack - 0x69f8 | stack - 0x8060
  let mut v78: u64; // q0 | stack - 0x8050
  let mut v79: u64; // d0 | stack - 0x8048
  let mut v80: u64; // q0 | stack - 0x8040
  let mut v81: u64; // q1 | stack - 0x8030
  let mut v82: u64; // d0 | stack - 0x8028
  let mut v83: u64; // q0 | stack - 0x8020
  let mut v84: u64; // q1 | stack - 0x8010
  let mut v85: u64; // stack - 0x8008 | x12
  let mut v86: u64; // d0 | stack - 0x7f60 | stack - 0x8000
  let mut v87: u64; // q0 | stack - 0x7ff8
  let mut v88: u64; // d1 | stack - 0x7f50 | stack - 0x7ff0
  let mut v89: u64; // q1 | stack - 0x7f48 | stack - 0x7fe8
  let mut v90: *mut i64; // stack - 0x7fe0
  let mut v91: u64; // stack - 0x7fd8
  let mut v92: u64; // d1 | stack - 0x6a00 | stack - 0x7fd0
  let mut v93: u64; // q1 | stack - 0x69f8 | stack - 0x7fc8
  let mut v94: *mut *mut i64; // d1 | stack - 0x3590 | stack - 0x7fb0
  let mut v95: u64; // q1 | stack - 0x3588 | stack - 0x7fa8
  let mut v96: i64; // d1 | stack - 0x7f90 | x0
  let mut v97: u64; // q1 | stack - 0x7f88
  let mut v98: [u8; 16]; // d0 | q0 | stack - 0x7f80
  let mut v99: [u8; 16]; // d1 | q1 | stack - 0x7f70
  let mut v100: *mut u32; // q0 | stack - 0x7f58 | stack - 0x80c8
  let mut v101: [u8; 16]; // d1 | q1 | stack - 0x7f48 | stack - 0x7f50 | stack - 0x80c0 | x9
  let mut v102: [u8; 16]; // q0 | q2 | stack - 0x7f38 | stack - 0x7f40 | stack - 0x80b0 | x13
  let mut v103: i64; // stack - 0x7f30 | x10
  let mut v104: i64; // stack - 0x7f28 | x14
  let mut v105: i64; // stack - 0x7f20 | x11
  let mut v106: u64; // d0 | stack - 0x7f18 | stack - 0x8058
  let mut v107: u64; // q0 | stack - 0x7f10 | stack - 0x8050
  let mut v108: u64; // d0 | stack - 0x7f08 | stack - 0x8048
  let mut v109: u64; // q0 | stack - 0x7f00 | stack - 0x8040
  let mut v110: u64; // d1 | stack - 0x7ef8 | stack - 0x8038
  let mut v111: u64; // q1 | stack - 0x7ef0 | stack - 0x8030
  let mut v112: u64; // d0 | stack - 0x7ee8 | stack - 0x8028
  let mut v113: u64; // q0 | stack - 0x7ee0 | stack - 0x8020
  let mut v114: u64; // q1 | stack - 0x7ed0 | stack - 0x8010
  let mut v115: u64; // stack - 0x7ec8 | stack - 0x8008 | x12
  let mut v116: *mut u64; // stack - 0x7ec0 | x9
  let mut v117: *mut i64; // stack - 0x7eb8 | stack - 0x8170 | x0 | x26
  let mut v118: u64; // stack - 0x7eb0
  let mut v119: *mut u64; // stack - 0x7ea8 | stack - 0x8160 | x0 | x27
  let mut v120: u64; // stack - 0x7ea0
  let mut v121: *mut u32; // d0 | stack - 0x3598 | stack - 0x7e98
  let mut v122: *mut *mut i64; // q0 | stack - 0x3590 | stack - 0x7e90
  let mut v123: u64; // stack - 0x3588 | stack - 0x7e88 | x8
  let mut v124: u64; // stack - 0x7e80 | stack - 0x80d8 | stack - 0x8148 | x19 | x4 | x9
  let mut v125: *mut u8; // stack - 0x7e78 | x8
  let mut v126: *mut u8; // stack - 0x7e70 | x8
  let mut v127: u64; // d0 | stack - 0x6a10 | stack - 0x7e68 | stack - 0x8000
  let mut v128: u64; // q0 | stack - 0x6a08 | stack - 0x7e60 | stack - 0x7ff8
  let mut v129: [u8; 16]; // d0 | q0 | q3 | stack - 0x7e28 | stack - 0x7fc0
  let mut v130: [u8; 16]; // d1 | q1 | q4 | stack - 0x7e18 | stack - 0x7fa8
  let mut v131: *mut u64; // stack - 0x7e08 | stack - 0x80f0 | x8 | x9
  let mut v132: *mut u32; // q0 | stack - 0x6a08 | x0 | x19 | x8
  let mut v133: [u8; 16]; // d1 | q1 | stack - 0x69f8 | stack - 0x6a00 | stack - 0x7e58 | stack - 0x8060 | stack - 0x8068 | stack - 0x80c0
  let mut v134: [u8; 16]; // q1 | q2 | stack - 0x69f0 | stack - 0x7e48 | stack - 0x80b0
  let mut v135: [u8; 16]; // q0 | stack - 0x69e0 | stack - 0x7e38
  let mut v136: u64; // d0 | stack - 0x69d0 | stack - 0x7e28
  let mut v137: u64; // q0 | stack - 0x69c8 | stack - 0x7e20
  let mut v138: u64; // d1 | stack - 0x69c0 | stack - 0x7e18
  let mut v139: u64; // q1 | stack - 0x69b8 | stack - 0x7e10
  let mut v140: *mut u64; // stack - 0x69b0 | stack - 0x7e08 | x8
  let mut v141: i64; // stack - 0x55f0 | x23
  let mut v142: *mut i64; // d0 | stack - 0x55e8 | stack - 0x7fa0
  let mut v143: u64; // q0 | stack - 0x55e0 | stack - 0x7f98
  let mut v144: i64; // d1 | stack - 0x55d8 | stack - 0x7f90
  let mut v145: u64; // q1 | stack - 0x55d0 | stack - 0x7f88
  let mut v146: u64; // d0 | stack - 0x55c8 | stack - 0x7f80
  let mut v147: u64; // q0 | stack - 0x55c0 | stack - 0x7f78
  let mut v148: u64; // d1 | stack - 0x55b8 | stack - 0x7f70
  let mut v149: u64; // q1 | stack - 0x55b0 | stack - 0x7f68
  let mut v150: u64; // d0 | stack - 0x110 | stack - 0x55a8
  let mut v151: u64; // q0 | stack - 0x108 | stack - 0x55a0
  let mut v152: u64; // d0 | stack - 0x130 | stack - 0x5598
  let mut v153: u64; // q0 | stack - 0x128 | stack - 0x5590
  let mut v154: u64; // d0 | stack - 0x150 | stack - 0x5588
  let mut v155: u64; // q0 | stack - 0x148 | stack - 0x5580
  let mut v156: u64; // d0 | stack - 0x35c0 | stack - 0x5578
  let mut v157: u64; // q0 | stack - 0x35b8 | stack - 0x5570
  let mut v158: u8; // stack - 0x5568
  let mut v159: u64; // stack - 0x5558 | stack - 0x8128 | x8
  let mut v160: u64; // d0 | stack - 0x5550 | stack - 0x8098
  let mut v161: u64; // q0 | stack - 0x5548 | stack - 0x8090
  let mut v162: u64; // d1 | stack - 0x5540 | stack - 0x8088
  let mut v163: u64; // q1 | stack - 0x5538 | stack - 0x8080
  let mut v164: *mut i64; // d0 | stack - 0x5510 | stack - 0xb0
  let mut v165: *mut i64; // q0 | stack - 0x5508 | stack - 0xa8
  let mut v166: *mut u32; // d1 | stack - 0x5500 | stack - 0xa0
  let mut v167: u64; // q1 | stack - 0x54f8 | stack - 0x98
  let mut v168: [u8; 7]; // stack - 0x54f0
  let mut v169: u32; // stack - 0x54e9
  let mut v170: u64; // q0 | q1 | stack - 0x3578 | stack - 0x35b8
  let mut v171: [u8; 16]; // q2 | stack - 0x35b0
  let mut v172: *mut u32; // d0 | q0 | q1 | stack - 0x3598 | stack - 0x80c8 | stack - 0x80f8 | x0 | x10 | x19 | x8 | x9
  let mut v173: u64; // d0 | q1 | stack - 0x3588 | x8 | x9
  let mut v174: [u8; 16]; // d1 | q0 | q1 | stack - 0x3578 | stack - 0x3580 | stack - 0x35b8 | stack - 0x35c0 | stack - 0x80b0 | x8
  let mut v175: [u8; 16]; // d2 | q0 | q2 | stack - 0x3570 | stack - 0x35b0
  let mut v176: i64; // d1 | d3 | stack - 0x3560
  let mut v177: i64; // q1 | q3 | stack - 0x3558
  let mut v178: i64; // stack - 0x3550 | x8
  let mut v179: u64; // q0 | stack - 0x148
  let mut v180: u64; // q0 | stack - 0x108
  let mut v181: *mut u8; // stack - 0xc8 | x9
  let mut v182: *mut i64; // q0 | stack - 0xa8 | x26
  let mut v183: *mut u32; // d1 | stack - 0xa0
  let mut v184: u64; // q1 | stack - 0x98
  let mut v185: u64; // stack - 0x7e88 | stack - 0x80 | x8
  
  v77 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v20,a1);
  v49 = *a2;
  v3 = a2[1] as *mut u32;
  v51 = v49 - 1;
  if CARRY8(!(v3 as i64 + (v49 > 1) as u64),(v49 <= 1) as u64) {
    v51 = 0;
  }
  if v51 != 0 { // branch-flip
    v29 = if v51 != 1 { 1 } else { 0 }; // branch-flip
  }
  else {
    v29 = v49 == 1 && v3 == core::ptr::null_mut__;
  }
  v30 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(a1);
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,a1);
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27create_cloud_thread_session(&mut v22,a0,&mut v21,a5);
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,a1);
  v60 = *a5 as *mut i64;
  v53 = v60;
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow20create_thread_upload(&mut v23,a0,&mut v21,v60);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24,a0 + 0xa50);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25,a0 + 0xaa0);
  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb6remote19HistoryConnectivityE9subscribeCs8hsSsqM5tuH_9delta_app(&mut v26,a0 + 0xa38,*((a0 + 0xa48) as *mut u64));
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v27,a0 + 0x998);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,a0 + 0x9b8);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,a0 + 0x9f8);
  v58 = *((a0 + 0xae0) as *mut *mut u64);
  v52 = *v58;
  *v58 = v52 + 1;
  if 0xffffffffffffffff <= v52 {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v86 = v27._0_8_;
  v87 = v100 as u64;
  v88 = v101._0_8_;
  v89 = v101._8_8_;
  v90 = v28._0_8_ as *mut i64;
  v91 = v132 as u64;
  v92 = v133._0_8_;
  v93 = v133._8_8_;
  v9._4_4_ = v21._4_4_;
  v9._0_4_ = v21 as u32;
  v9._8_8_ = v172 as u64;
  v94 = v44;
  v95 = v173;
  v1 = *(&mut a5[1] as *mut u32);
  v2 = *((a5 as i64 + 0xc) as *mut u32);
  v62 = (v2 as u64) as *mut u32;
  v51 = a5[2];
  if (v51 != -1 && (v45 = *((v51 + 8) as *mut i64), *((v51 + 8) as *mut i64) = v45 + 1, v45 < 0)) {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v178 = *((a0 + 0xb28) as *mut i64);
  v175._0_16_ = *((a0 + 0xb08) as *mut [u8; 16]);
  v176 = *((a0 + 0xb18) as *mut i64);
  v177 = *((a0 + 0xb20) as *mut i64);
  v21._4_4_ = ((v20 as u64) >> 0x20) as i32;
  v21._0_4_ = v20 as u32;
  v172 = v68;
  v173 = SUB168(v69._0_16_,8);
  v44 = SUB168(v69._0_16_,0);
  v174._0_16_ = v70._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut i64;
  v61 = v60;
  v64 = a2;
  v65 = a1;
  if v46 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_100c75fd0 */ panic!("kuna: unstructured goto to label_100c75fd0");
  }
  v46[8] = v175._0_8_;
  v46[9] = v175._8_8_;
  v46[10] = v176;
  v46[0xb] = v177;
  v10._4_4_ = v21._4_4_;
  v10._0_4_ = v21 as u32;
  v10._8_8_ = v172 as u64;
  v13._8_8_ = v173;
  v13._0_8_ = v44 as u64;
  *v46 = 1;
  v46[1] = 1;
  *(&mut v46[2] as *mut [u8; 16]) = v10._0_16_;
  v46[0xc] = v178;
  *(&mut v46[4] as *mut [u8; 16]) = v13._0_16_;
  v46[6] = v174._0_8_;
  v46[7] = v174._8_8_;
  *(&mut v46[0xd] as *mut u32) = v1;
  *((v46 as i64 + 0x6c) as *mut u32) = v2;
  v46[0xe] = v51;
  *(&mut v46[0xf] as *mut [u8; 16]) = *(&mut a5[3] as *mut [u8; 16]);
  if (v51 != -1 && (v45 = *((v51 + 8) as *mut i64), *((v51 + 8) as *mut i64) = v45 + 1, v45 < 0)) {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v10._0_16_ = *((a0 + 0xb08) as *mut [u8; 16]);
  v172 = SUB168(v10._0_16_,8);
  v21._4_4_ = SUB164(v10._0_16_,4);
  v21._0_4_ = SUB164(v10._0_16_,0);
  v173 = SUB168(*((a0 + 0xb18) as *mut [u8; 16]),8);
  v44 = SUB168(*((a0 + 0xb18) as *mut [u8; 16]),0);
  v174._0_8_ = *((a0 + 0xb28) as *mut u64);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
  v66 = a2;
  if v47 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_100c75fdc */ panic!("kuna: unstructured goto to label_100c75fdc");
  }
  *v47 = 1;
  v47[1] = 1;
  v11._4_4_ = v21._4_4_;
  v11._0_4_ = v21 as u32;
  v11._8_8_ = v172 as u64;
  v14._8_8_ = v173;
  v14._0_8_ = v44 as u64;
  *(&mut v47[4] as *mut [u8; 16]) = *(&mut a5[3] as *mut [u8; 16]);
  *(&mut v47[6] as *mut [u8; 16]) = v11._0_16_;
  *(&mut v47[2] as *mut u32) = v1;
  *((v47 as i64 + 0x14) as *mut u32) = v2;
  v47[3] = v51;
  *(&mut v47[8] as *mut [u8; 16]) = v14._0_16_;
  v47[10] = v174._0_8_;
  __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelbECs8hsSsqM5tuH_9delta_app(&mut v21,0);
  v121 = v172;
  v122 = v44;
  v67 = CONCAT44(v21._4_4_,v21 as u32);
  v103 = a0 + 0x950;
  v104 = a0 + 0x970;
  v105 = a0 + 0xa80;
  v106 = v24;
  v107 = v78;
  v108 = v79;
  v109 = v80;
  v110 = v25;
  v111 = v81;
  v112 = v82;
  v113 = v83;
  v34 = v26;
  v114 = v84;
  v5._8_8_ = v89;
  v5._0_8_ = v88;
  v127 = v86;
  v128 = v87;
  v101._8_8_ = a0 + 0x918;
  v101._0_8_ = ((a0 + 0x908) as *mut u64) as u64;
  v6._8_8_ = v91;
  v6._0_8_ = v90 as u64;
  v7._8_8_ = v93;
  v7._0_8_ = v92;
  v130._8_8_ = v95;
  v130._0_8_ = v94 as u64;
  v129._0_16_ = v9._0_16_;
  v100 = ((a0 + 0x900) as *mut i64) as *mut u32;
  v27._0_8_ = a1 as [u8; 8];
  v102._8_8_ = a0 + 0x930;
  v102._0_8_ = ((a0 + 0x928) as *mut u64) as u64;
  v115 = v85;
  v116 = &mut v22;
  v117 = v46;
  v118 = 0x109517050;
  v119 = v47;
  v123 = v173;
  v120 = 0x109517020;
  v125 = &mut v29;
  v126 = &mut v30;
  v60[0xad] = v60[0xad] + 1;
  v124 = a4;
  v131 = v58;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEB1a_(v31,&mut v60[5]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v32,v31);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v33,v31);
  v42 = v60;
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,a1);
  v52 = **((a0 + 0x900) as *mut *mut u64);
  **((a0 + 0x900) as *mut *mut u64) = v52 + 1;
  if 0xffffffffffffffff <= v52 {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v61 = *(((a0 + 0x900) as *mut i64) as *mut *mut i64);
  v53 = *(((a0 + 0x908) as *mut u64) as *mut *mut i64);
  v51 = *v53;
  *v53 = v51 + 1;
  if v51 < 0 {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v62 = *((a0 + 0x908) as *mut *mut u32);
  v59 = *((a0 + 0x910) as *mut u64);
  v51 = **((a0 + 0x918) as *mut *mut i64);
  **((a0 + 0x918) as *mut *mut i64) = v51 + 1;
  if v51 < 0 {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v54 = *((a0 + 0x918) as *mut u64);
  v55 = *((a0 + 0x920) as *mut u64);
  v51 = **((a0 + 0x928) as *mut *mut i64);
  **((a0 + 0x928) as *mut *mut i64) = v51 + 1;
  if v51 < 0 {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v65 = *(((a0 + 0x928) as *mut u64) as *mut *mut u32);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,a0 + 0xa80);
  v39[0]._8_8_ = v78;
  v39[0]._0_8_ = v24;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,a0 + 0x930);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v37,a0 + 0x950);
  v4._8_8_ = v83;
  v4._0_8_ = v82;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,&mut v22);
  v8._8_8_ = v122 as u64;
  v8._0_8_ = v121 as u64;
  v185 = v123;
  v64 = &mut v37;
  v63 = v28 as *mut i64;
  __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView30new_with_remote_runner_session(&mut v21,v28,v61,v62,v59,v54,v55,v65,&mut v35,v39,&mut v36,&mut v37,v12,&mut v34,&mut v38,v46,0x109517050);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,v40);
  v181 = &mut v30;
  v12._0_8_ = &mut v29 as [u8; 8];
  v37 as u32 &= 0xffffff00;
  v53 = 0x17 as *mut i64;
  v38 = v12 as *mut i64;
  v182 = v63;
  v183 = &mut v37 as *mut u32;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v42,v28,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,&mut v38,0x109547fe0);
  if v37 as u32 & 1 == 0 {
    /* kuna: unstructured goto to label_100c75fc4 */ panic!("kuna: unstructured goto to label_100c75fc4");
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28);
  if v132 != 0xffffffffffffffff as *mut u32 {
    v51 = *((v132 as i64 + 8) as *mut i64);
    *((v132 as i64 + 8) as *mut i64) = v51 + -1;
    LORelease();
    if v51 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,0x50,8);
    }
  }
  v58 = *(((a0 + 0x970) as *mut u64) as *mut *mut u64);
  v52 = *v58;
  *v58 = v52 + 1;
  v65 = &mut v21 as *mut u32;
  if 0xffffffffffffffff <= v52 {
    (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
    return;
  }
  v38 = *(((a0 + 0x970) as *mut u64) as *mut *mut i64);
  v15[0xf] = 0;
  v15._0_15_ = v12._1_15_;
  v12._0_16_ = v15._0_16_ << 8;
  v132 = v41 as *mut u32;
  v28._0_8_ = &mut v38 as [u8; 8];
  v133._0_8_ = v12 as u64;
  v53 = 0x3e as *mut i64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v42,v41,_delta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x3e,v28,0x1095109a0);
  if v12[0] & 1 == 0 {
    /* kuna: unstructured goto to label_100c75fe8 */ panic!("kuna: unstructured goto to label_100c75fe8");
  }
  if (v38 != core::ptr::null_mut__ && (v51 = *v38, *v38 = v51 + -1, v51 + -1 == 0)) {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCs22YO9kUvf1T_14worktree_mount18WorktreeMountStoreE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v38);
  }
  v136 = v129._0_8_;
  v137 = v129._8_8_;
  v138 = v130._0_8_;
  v139 = v130._8_8_;
  v140 = v131;
  v132 = v128 as *mut u32;
  v28._0_8_ = v127 as [u8; 8];
  v133._0_16_ = v5._0_16_;
  v135._0_16_ = v7._0_16_;
  v134._0_16_ = v6._0_16_;
  __RNvMs1_NtCs8hsSsqM5tuH_9delta_app18native_thread_viewNtB5_16NativeThreadView22set_window_decorations(&mut v21,v28,&mut v42);
  memcpy(v28,&mut v21,0x3448);
  if v96 != -1 {
    v51 = *((v96 + 8) as *mut i64);
    *((v96 + 8) as *mut i64) = v51 + -1;
    LORelease();
    if v51 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96,0x50,8);
    }
  }
  if v60[0x29] != 0 { // branch-flip
    v173 = *((v60[0x28] + v60[0x29] * 8 + -8) as *mut u64);
  }
  else {
    v173 = 0;
  }
  v174._8_8_ = v170;
  v174._0_8_ = v32;
  v175._0_16_ = v171._0_16_;
  v44 = SUB168(dat_107805f80,8);
  v172 = SUB168(dat_107805f80,0);
  v21._0_4_ = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v60,&mut v21);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view16NativeThreadViewEB19_(&mut v37,&mut v60[5],v31,v28);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v60);
  v51 = *a5;
  v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,v37 as u32,v37._4_4_);
  if (SUB168(v10._0_16_,0) == 0 || ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), v172 != 0x622b2340d1d71ebf as *mut u32 || CONCAT44(v21._4_4_,v21 as u32) != -0x5a1f0f1fd87d22d2)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
// label_100c76038:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x26,0x1095468c0);
    v52 = v50;
    v56 = v57;
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v52,v56,0x10957fe08); // return-dupe
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,SUB168(v10._0_16_,0) + 0x30d8);
  v12._4_4_ = v21._4_4_;
  v12._0_4_ = v21 as u32;
  v181 = v172 as *mut u8;
  v4._8_8_ = v173;
  v4._0_8_ = v44 as u64;
  v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,v23,v74);
  if (SUB168(v10._0_16_,0) == 0 || ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), v172 != 0x2c2ddc0cbaf8233b as *mut u32 || CONCAT44(v21._4_4_,v21 as u32) != -0x6f5b45ec2bc705c3)) {
    /* kuna: unstructured goto to label_100c76038 */ panic!("kuna: unstructured goto to label_100c76038");
  }
  v60 = *((SUB168(v10._0_16_,0) + 0x1520) as *mut *mut i64);
  v52 = v60[2];
  if (0xfffffffffffffff0 <= v52 || ((v52 as u32) >> 3 & 1 != 0)) {
// label_100c757cc:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v60[2],0);
  }
  else {
    if v60[2] != v52 {
      /* kuna: unstructured goto to label_100c757cc */ panic!("kuna: unstructured goto to label_100c757cc");
    }
    v60[2] = v52 + 0x10;
  }
  v53 = v60[0xe] as *mut i64;
  v52 = v60[2];
  v60[2] = v52 - 0x10;
  LORelease();
  if v52 & 0xfffffffffffffff2 == 0x12 {
    /* kuna: unstructured goto to label_100c75ff4 */ panic!("kuna: unstructured goto to label_100c75ff4");
  }
  v51 = *v60;
  *v60 = v51 + 1;
  v61 = v60;
  v63 = a5;
  v62 = a1;
  while 0 <= v51 {
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow28connect_thread_upload_status(v27,v12,v61,v53,v63);
    v28._0_16_ = v27._0_16_;
    v42 = (v42 as u64 & 0xffffffffffffff00) as *mut i64;
    v172 = &mut v37 as *mut u32;
    v21._4_4_ = ((v28 as u64) >> 0x20) as i32;
    v21._0_4_ = SUB84(v28,0);
    v44 = &mut v42;
    v53 = 0x2f as *mut i64;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*v63,&mut v37,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v21,0x10954a560);
    if v42 as u64 & 1 != 0 {
      if v28[0] != 0xff {
        v48 = v132; // branch-flip
        if 2 <= v28[0] {
          if v28[0] != 2 { // branch-flip
            __RNvXs2_NtCshe69um9x0vu_9scheduler8executorINtB5_18RendezvousReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v28 as u64 | 8);
            v51 = *(v132 as *mut i64);
            *(v132 as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCshe69um9x0vu_9scheduler8executor15RendezvousStateuEEE9drop_slowCsknDSj2gI8Pz_4gpui(v28 as u64 | 8);
            }
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor9TaskStateINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_3any3AnyNtNtB4_6marker4SyncNtB2e_4SendEL_EEECs8hsSsqM5tuH_9delta_app(v132);
            v53 = 0x18 as *mut i64;
            v60 = 0x8 as *mut i64;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v53,v60); // crossjump-dupe
          }
        }
        else if v28[0] != 0 {
          __RNvNtCsjoeLmEi3xZd_10async_task4task12set_canceled(v132);
          __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detacheduECsrXWqrEs6uH_9async_std(&mut v21,v48);
          if (CONCAT44(v21._4_4_,v21 as u32) != 0 && (v19 = v44, v48 = v172, v172 != core::ptr::null_mut__)) {
            if *v44 as *mut *const () != core::ptr::null_mut__ {
              (*(*v44 as *mut *const ()))(v172);
            }
            v53 = v19[1];
            if v53 != core::ptr::null_mut__ {
              v60 = v19[2];
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v53,v60);
            }
          }
        }
      }
      v10._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtCs8IpwkmZUuEM_11thread_view10ThreadViewNtB1N_15ThreadViewEventNCNvMse_BV_BT_19add_thread_instances0_0EBV_(v63,v12,a4);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v10._0_16_,0),SUB168(v10._0_16_,8));
      v10._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtNtBV_18native_thread_view16NativeThreadViewNtB1N_21NativeThreadViewEventNCNvMse_BV_BT_19add_thread_instances1_0EBV_(v63,&mut v37,a4,&mut v20);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v10._0_16_,0),SUB168(v10._0_16_,8));
      v51 = *v63;
      v61 = (a0 + 0x930) as *mut i64;
      if CARRY8(!(v3 as i64 + (v49 > 1) as u64),(v49 <= 1) as u64) {
        v44 = v66[2] as *mut *mut i64;
        v173 = v66[3];
        v21._4_4_ = (v49 >> 0x20) as i32;
        v21._0_4_ = v49 as u32;
        v100 = &mut v21 as *mut u32;
        v27._0_8_ = v62 as [u8; 8];
        v42 = (v42 as u64 & 0xffffffffffffff00) as *mut i64;
        v132 = v61 as *mut u32;
        v28._0_8_ = v27 as [u8; 8];
        v133._0_8_ = &mut v42 as u64;
        v53 = 0x1f as *mut i64;
        v172 = v3;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v51,a0 + 0x930,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,v28,0x10954b848);
        if v42 as u64 & 1 == 0 {
          /* kuna: unstructured goto to label_100c75fc4 */ panic!("kuna: unstructured goto to label_100c75fc4");
        }
      }
      if v29 & 1 != 0 {
        v27[0] = 1;
        v16[0xf] = 0;
        v16._0_15_ = v28._1_15_;
        v28._0_16_ = v16._0_16_ << 8;
        v172 = v12 as *mut u32;
        v21._4_4_ = ((v27 as u64) >> 0x20) as i32;
        v21._0_4_ = SUB84(v27,0);
        v44 = v28 as *mut *mut i64;
        v53 = 0x17 as *mut i64;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v51,v12,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,&mut v21,0x109548120);
        if v28[0] & 1 == 0 {
          /* kuna: unstructured goto to label_100c75fc4 */ panic!("kuna: unstructured goto to label_100c75fc4");
        }
      }
      v27._0_8_ = v62 as [u8; 8];
      v21._4_4_ = -1;
      v21._0_4_ = 0xffffffff;
      v132 = v61 as *mut u32;
      v28._0_8_ = v27 as [u8; 8];
      v61 = &mut v21;
      v133._0_8_ = v61 as u64;
      v53 = 0x1f as *mut i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v51,a0 + 0x930,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,v28,0x10954b690);
      v45 = CONCAT44(v21._4_4_,v21 as u32);
      if v45 != -1 {
        v42 = *(&mut v65[2] as *mut *mut i64);
        v33 = *(&mut v65[4] as *mut u64);
        v96 = *(&mut v65[6] as *mut i64);
        v97 = *(&mut v65[8] as *mut u64);
        v98._0_16_ = *(&mut v65[10] as *mut [u8; 16]);
        v99._0_16_ = *(&mut v65[0xe] as *mut [u8; 16]);
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow24spawn_thread_reset_watch(&mut v35,v62,v63);
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26spawn_worktree_reset_watch(&mut v32,v62,v63);
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow29spawn_cache_trim_upload_watch(&mut v36,v23,v74,v63);
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow33spawn_cache_trim_generation_watch(v39,v62,v63);
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,v62);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,&mut v37);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v43,&mut v23);
        v160 = v22;
        v161 = v71;
        v162 = v72;
        v163 = v73;
        v150 = v36;
        v151 = v180;
        v142 = v42;
        v143 = v33;
        v144 = v96;
        v145 = v97;
        v152 = v39[0]._0_8_;
        v153 = v39[0]._8_8_;
        v154 = v35;
        v155 = v179;
        v146 = v98._0_8_;
        v147 = v98._8_8_;
        v148 = v99._0_8_;
        v149 = v99._8_8_;
        v156 = v32;
        v157 = v170;
        v158 = 0xff;
        v166 = v183;
        v167 = v184;
        v164 = v38;
        v165 = v182;
        v169 = 0;
        v168 = 0;
        v100 = v68;
        v27._0_8_ = v20 as [u8; 8];
        v101._0_16_ = v69._0_16_;
        v102._0_16_ = v70._0_16_;
        v141 = v45;
        v159 = v67;
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE11insert_fullB1l_(&mut v21,a0 + 0x1f8,v27,v28);
        memcpy(v27,&mut v44,0x1530);
        if v27._0_8_ != 0xffffffffffffffff {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs8hsSsqM5tuH_9delta_app11ThreadStateEBD_(v27);
        }
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26record_subthread_residency(a0,v62,1,v63);
        v100 = v68;
        v27._0_8_ = v20 as [u8; 8];
        v101._0_16_ = v69._0_16_;
        v102._0_16_ = v70._0_16_;
        v133._0_16_ = v69._0_16_;
        v134._0_16_ = v70._0_16_;
        v28._0_16_ = v27._0_16_;
        v10._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 + 0x1f8,v28);
        v52 = SUB168(v10._0_16_,8);
        if SUB168(v10._0_16_,0) != 1 { // branch-flip
// label_100c75cf0:
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow20engage_loaded_thread(a0,v27,v63);
        }
        else {
          v56 = *((a0 + 0x208) as *mut u64);
          if v56 <= v52 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v52,v56,0x10957fe08);
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
          }
          v58 = (*((a0 + 0x200) as *mut i64) + v52 * 0x1570) as *mut u64;
          if 1 < *v58 {
            /* kuna: unstructured goto to label_100c75cf0 */ panic!("kuna: unstructured goto to label_100c75cf0");
          }
          __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v21,v58);
          if CONCAT44(v21._4_4_,v21 as u32) == -1 {
            /* kuna: unstructured goto to label_100c75cf0 */ panic!("kuna: unstructured goto to label_100c75cf0");
          }
          if CONCAT44(v21._4_4_,v21 as u32) == 3 {
            (**(&mut v172[8] as *mut *mut *const ()))(v174._0_8_,v44,v173);
          }
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25request_thread_cache_trim(a0,v63);
        }
        if v29 & 1 != 0 {
          v21._4_4_ = ((v20 as u64) >> 0x20) as u32;
          v21._0_4_ = v20 as u32;
          v173 = SUB168(v69._0_16_,8);
          v44 = SUB168(v69._0_16_,0);
          v174._0_16_ = v70._0_16_;
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32unhide_thread_primary_repository(a0,&mut v21,v51);
        }
        v27[0] = 1;
        v17[0xf] = 0;
        v17._0_15_ = v28._1_15_;
        v28._0_16_ = v17._0_16_ << 8;
        v172 = v12 as *mut u32;
        v21._4_4_ = ((v27 as u64) >> 0x20) as i32;
        v21._0_4_ = SUB84(v27,0);
        v44 = v28 as *mut *mut i64;
        v53 = 0x17 as *mut i64;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v51,v12,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,&mut v21,0x109548148);
        if v28[0] & 1 != 0 {
          v18 = v29;
          if v29 & 1 == 0 {
            v28._4_4_ = v74;
            v28._0_4_ = v23;
            v132 = v75 as *mut u32;
            v133._8_8_ = v77;
            v133._0_8_ = v76;
            v21._4_4_ = ((v20 as u64) >> 0x20) as i32;
            v21._0_4_ = v20 as u32;
            v172 = v68;
            v173 = SUB168(v69._0_16_,8);
            v44 = SUB168(v69._0_16_,0);
            v174._0_16_ = v70._0_16_;
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow21store_thread_remotely(a0,&mut v21,v28,v63);
            if v29 & 1 == 0 {
              v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,*((a0 + 0x930) as *mut u32),*((a0 + 0x934) as *mut u32));
              if (SUB168(v10._0_16_,0) == 0 || ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), v172 != 0xc9d60661509f9b0 as *mut u32 || CONCAT44(v21._4_4_,v21 as u32) != -0x7d03343d044ebdfb)) {
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
              }
              if __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace13thread_runner(SUB168(v10._0_16_,0),&mut v20) & 1 != 0 {
                v21._4_4_ = ((v20 as u64) >> 0x20) as i32;
                v21._0_4_ = v20 as u32;
                v172 = v68;
                v173 = SUB168(v69._0_16_,8);
                v44 = SUB168(v69._0_16_,0);
                v174._0_16_ = v70._0_16_;
                __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow22provision_cloud_runner(a0,&mut v21,1,v63);
              }
            }
          }
          if a3 & 1 != 0 {
            v21._4_4_ = ((v20 as u64) >> 0x20) as i32;
            v21._0_4_ = v20 as u32;
            v172 = v68;
            v173 = SUB168(v69._0_16_,8);
            v44 = SUB168(v69._0_16_,0);
            v174._0_16_ = v70._0_16_;
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v21,a4,v63);
          }
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow16maybe_auto_share(&mut v21,a0,v63);
          v51 = CONCAT44(v21._4_4_,v21 as u32);
          if ((v51 != -1 && (0 <= v21._4_4_)) && (v51 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v172,v51,1);
          }
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*v63,*(&mut v63[1] as *mut u32),*((v63 as i64 + 0xc) as *mut u32));
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v12);
          v49 = v64[5];
          if v49 != 0xffffffffffffffff {
            v51 = *((v49 + 8) as *mut i64);
            *((v49 + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
            }
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v37);
          v49 = v64[1];
          if v49 != 0xffffffffffffffff {
            v51 = *((v49 + 8) as *mut i64);
            *((v49 + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
            }
          }
          if (v18 & 1 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v23), v75 != -1)) {
            v51 = *((v75 + 8) as *mut i64);
            *((v75 + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,0x50,8);
            }
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v62);
          return;
        }
      }
    }
// label_100c75fc4:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10);
// label_100c75fd0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
    v60 = v61;
    v46 = v63;
// label_100c75fdc:
    a5 = v46;
    a1 = v62;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
// label_100c75fe8:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8);
// label_100c75ff4:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&mut v60[2]);
    v51 = *v60;
    *v60 = v51 + 1;
    v61 = v60;
    v63 = a5;
    v62 = a1;
  }
  (*(SoftwareBreakpoint(1,0x100c76014) as *mut *const ()))();
  return;
}