// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101b19998
// Symbol: __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace27subscribe_to_thread_changes
// Demangled: <delta_app::workspace::Workspace>::subscribe_to_thread_changes

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace27subscribe_to_thread_changes(mut a0: *mut u64, mut a1: *mut (), mut a2: i64, mut a3: *mut i64)
{
  let mut v1: u32; // stack - 0x4a2c | w27 | w28
  let mut v2: u32; // stack - 0x4a08 | w8
  let mut v3: *mut u8; // tmp
  let mut v4: [u8; 16]; // q0 | stack - 0x2070 | stack - 0x2078
  let mut v5: [u8; 16]; // q0 | stack - 0x1fd0
  let mut v6: [u8; 16]; // q2 | stack - 0x1fc0
  let mut v7: [u8; 16]; // q0 | stack - 0x15c8 | x1:x0
  let mut v8: [u8; 16]; // q2 | stack - 0x15b0 | stack - 0x15b8
  let mut v9: [u8; 16]; // q1 | stack - 0x15a0
  let mut v10: u64; // d0 | stack - 0x1500 | stack - 0x1560 | stack - 0x49f8 | stack - 0xb0 | x8
  let mut v11: *mut i64; // d0 | stack - 0x1500 | stack - 0x1560 | stack - 0x1fd8 | x10 | x8
  let mut v12: [u8; 16]; // d0 | q0 | ram 0x1095fa0f8 | stack - 0x1558 | stack - 0x1f58 | stack - 0x1f60
  let mut v13: u8; // stack - 0x1500 | w10 | w8
  let mut v14: [u8; 1000]; // stack - 0x1458
  let mut v15: i64; // stack - 0x15b8 | stack - 0x15c8 | stack - 0x4a10 | x1 | x21 | x22 | x28 | x8
  let mut v16: [u8; 16]; // d0 | stack - 0x1560 | stack - 0x1f60 | stack - 0x1fd8 | x10
  let mut v17: u64; // d0 | stack - 0x49f8
  let mut v18: u64; // d1 | stack - 0x49c8
  let mut v19: [u8; 16]; // d0 | q0 | stack - 0x1540 | stack - 0x90 | x13 | x14 | x21 | x22
  let mut v20: u64; // d0 | stack - 0x49b8
  let mut v21: [u8; 24]; // stack - 0x3558
  let mut v22: [u8; 2360]; // stack - 0x49a8
  let mut v23: u64; // d0 | stack - 0x20a8
  let mut v24: [u8; 1216]; // stack - 0x3530
  let mut v25: u64; // d0 | stack - 0x2040
  let mut v26: u64; // d0 | stack - 0x1520 | stack - 0x1f60
  let mut v27: i64; // d0 | tmp_ldxn | x11 | x16 | x8 | x9
  let mut v28: u8; // b0 | b1 | b2 | d0 | d1 | h0 | h1 | s0 | s1 | w0 | w11
  let mut v29: *mut (); // x0 | x21 | x24 | x25
  let mut v30: *mut u64; // stack - 0x1500 | x0 | x25
  let mut v31: u64; // stack - 0x1538 | x0 | x13 | x19 | x21
  let mut v32: *mut u64; // x0 | x26
  let mut v33: *mut i64; // x0 | x27
  let mut v34: *mut i64; // x0 | x28
  let mut v35: *mut *mut i64; // x0 | x19
  let mut v36: *mut u64; // stack - 0x14b0 | x0
  let mut v37: u64; // x1
  let mut v38: u64; // x0 | x11 | x2
  let mut v39: i64; // x8
  let mut v40: i64; // x8
  let mut v41: *mut i64; // stack - 0x14d8 | stack - 0x14e0 | x12 | x22 | x26 | x28 | x8
  let mut v42: u64; // d3 | stack - 0x14c8 | stack - 0x14f8 | stack - 0x20cf | x1 | x10 | x11 | x13 | x15 | x21 | x24 | x28 | x4 | x9
  let mut v43: *mut i64; // x9
  let mut v44: u64; // x0 | x10 | x17
  let mut v45: i64; // d0 | d1 | stack - 0x14f8 | stack - 0x4a28 | tmp_ldxn | x10 | x12 | x14 | x23 | x24 | x26 | x8 | x9
  let mut v46: i64; // d0 | q0 | stack - 0x14f8 | stack - 0x4a08 | x0 | x10 | x11 | x12 | x19 | x22 | x23 | x8
  let mut v47: *mut i64; // stack - 0x14f0 | stack - 0x15a8 | x11 | x12 | x19 | x21 | x25 | x26 | x28 | x9
  let mut v48: u64; // x11 | x12
  let mut v49: *mut i64; // stack - 0x14e0 | stack - 0x14e8 | x12 | x19 | x24 | x26 | x28
  let mut v50: i64; // x12
  let mut v51: u8; // b0 | d0 | h0 | s0 | w13
  let mut v52: u64; // d2 | stack - 0x1540 | x0 | x14 | x19 | x22 | x27
  let mut v53: u32; // w27
  let mut v54: u64; // d1
  let mut v55: u8; // h1 | h2
  let mut v56: u8; // s1 | s2
  let mut v57: u8; // s1 | s2
  let mut v58: u8; // d1 | d2
  let mut v59: u8; // d1 | d2
  let mut v60: u8; // d1 | d2
  let mut v61: u8; // d1 | d2
  let mut v62: i64; // d0 | d8 | q0 | stack - 0x14f8 | stack - 0x1590 | tmp_ldxn | x1 | x10 | x12 | x22 | x23 | x28 | x3 | x8
  let mut v63: *mut i64; // stack - 0x4a38 | x0 | x10 | x9
  let mut v64: u64; // q0 | stack - 0x20d8 | stack - 0x49f0 | stack - 0xa8
  let mut v65: [u8; 16]; // q1 | stack - 0x20d0 | stack - 0x49e8 | stack - 0xa0
  let mut v66: [u8; 16]; // q0 | stack - 0x49d8
  let mut v67: u64; // q1 | stack - 0x49c0
  let mut v68: u64; // q0 | stack - 0x49b0
  let mut v69: u64; // stack - 0x4070
  let mut v70: u64; // d0 | stack - 0x3588 | stack - 0x49f8
  let mut v71: u64; // q0 | stack - 0x3580 | stack - 0x49f0
  let mut v72: [u8; 16]; // q1 | stack - 0x3578 | stack - 0x49e8
  let mut v73: [u8; 16]; // q0 | stack - 0x3568 | stack - 0x49d8
  let mut v74: [u8; 7]; // stack - 0x14ff | stack - 0x3540
  let mut v75: u8; // stack - 0x14f8 | stack - 0x3539
  let mut v76: [u8; 7]; // stack - 0x14f7 | stack - 0x3538
  let mut v77: u64; // stack - 0x3070
  let mut v78: u64; // d0 | stack - 0x2110 | stack - 0x49f8
  let mut v79: u64; // q0 | stack - 0x2108 | stack - 0x49f0
  let mut v80: [u8; 16]; // q1 | stack - 0x2100 | stack - 0x49e8
  let mut v81: [u8; 16]; // q0 | stack - 0x20f0 | stack - 0x49d8
  let mut v82: u64; // d0 | stack - 0x20e0 | stack - 0x49f8 | x8
  let mut v83: u8; // stack - 0x20d8 | w9
  let mut v84: [u8; 7]; // stack - 0x20d7
  let mut v85: u8; // stack - 0x20d0
  let mut v86: u64; // stack - 0x20cf | x11 | x15 | x4
  let mut v87: u32; // stack - 0x20c7 | w6
  let mut v88: [u8; 3]; // stack - 0x20c3
  let mut v89: [u8; 16]; // q0 | stack - 0x20b8 | stack - 0x20c0 | stack - 0x49d8 | x10 | x13 | x14 | x9
  let mut v90: u64; // q0 | stack - 0x20a0
  let mut v91: u64; // d1 | stack - 0x2098
  let mut v92: u64; // q1 | stack - 0x2090
  let mut v93: [u8; 16]; // q1 | stack - 0x2088
  let mut v94: u64; // stack - 0x2078
  let mut v95: u64; // stack - 0x2070
  let mut v96: u64; // d0 | stack - 0x2068
  let mut v97: u64; // q0 | stack - 0x2060
  let mut v98: u64; // d1 | stack - 0x2058
  let mut v99: u64; // q1 | stack - 0x2050
  let mut v100: u64; // stack - 0x2048 | x9
  let mut v101: u64; // q0 | stack - 0x2038
  let mut v102: u64; // d1 | stack - 0x2030
  let mut v103: u64; // q1 | stack - 0x2028
  let mut v104: [u8; 16]; // q1 | stack - 0x2020
  let mut v105: [u8; 16]; // q0 | stack - 0x2010
  let mut v106: u64; // d0 | stack - 0x2000
  let mut v107: u64; // q0 | stack - 0x1ff8
  let mut v108: u64; // d1 | stack - 0x1ff0
  let mut v109: u64; // q1 | stack - 0x1fe8
  let mut v110: u64; // stack - 0x1fe0 | x9
  let mut v111: u64; // q0 | stack - 0x1558 | stack - 0x1fd0 | x9
  let mut v112: *mut *mut i64; // d1 | stack - 0x1550 | stack - 0x1fc8
  let mut v113: i64; // q1 | stack - 0x1548 | stack - 0x1fc0 | x9
  let mut v114: [u8; 16]; // q0 | q1 | stack - 0x1fb8
  let mut v115: u64; // d0 | stack - 0x1fa8
  let mut v116: u64; // q0 | stack - 0x1fa0
  let mut v117: u64; // d0 | stack - 0x1f98
  let mut v118: u64; // q0 | stack - 0x1f90
  let mut v119: u64; // d1 | d2 | stack - 0x1f88
  let mut v120: u64; // q1 | q2 | stack - 0x1f80
  let mut v121: u64; // d0 | stack - 0x1f78 | x8
  let mut v122: u64; // q0 | stack - 0x1f70
  let mut v123: u64; // stack - 0x1f68 | x8
  let mut v124: [u8; 16]; // d1 | q1 | ram 0x1095fa108 | stack - 0x1550 | stack - 0x1f50
  let mut v125: u64; // d0 | stack - 0x1540 | stack - 0x1f40
  let mut v126: u64; // q0 | stack - 0x1538 | stack - 0x1f38
  let mut v127: u64; // d1 | stack - 0x1530 | stack - 0x1f30
  let mut v128: i64; // q1 | stack - 0x1528 | stack - 0x1f28
  let mut v129: u64; // d0 | stack - 0x1520 | stack - 0x1f20
  let mut v130: u64; // q0 | stack - 0x1518 | stack - 0x1f18
  let mut v131: u64; // d1 | stack - 0x1510 | stack - 0x1f10
  let mut v132: u64; // q1 | stack - 0x1508 | stack - 0x1f08
  let mut v133: *mut u8; // stack - 0x15c0 | x10 | x12
  let mut v134: i64; // stack - 0x15b8 | stack - 0x15c8 | stack - 0x4a10 | x1 | x21 | x22 | x28
  let mut v135: u64; // stack - 0x15b0
  let mut v136: *mut i64; // stack - 0x15a8 | x25 | x26 | x9
  let mut v137: i64; // stack - 0x15a0 | x19
  let mut v138: u64; // d0 | stack - 0x1598
  let mut v139: i64; // q0 | stack - 0x1590 | x22
  let mut v140: i64; // d0 | stack - 0x1588 | x9
  let mut v141: i64; // q0 | stack - 0x1580 | x9
  let mut v142: u64; // d2 | stack - 0x1578
  let mut v143: u64; // q2 | stack - 0x1570
  let mut v144: u64; // stack - 0x1568 | x8
  let mut v145: u64; // q0 | stack - 0x1558 | stack - 0x1f58 | stack - 0x1fd0 | x9
  let mut v146: [u8; 16]; // q1 | stack - 0x1548 | stack - 0x1550 | stack - 0x1fc0 | x9
  let mut v147: u64; // d1 | stack - 0x1530
  let mut v148: i64; // q1 | stack - 0x1528 | x8
  let mut v149: u64; // q0 | stack - 0x1518 | stack - 0x1f58
  let mut v150: u64; // d1 | stack - 0x1510 | stack - 0x1f50
  let mut v151: u64; // q1 | stack - 0x1508 | stack - 0x1f48
  let mut v152: [u8; 7]; // stack - 0x14ff
  let mut v153: u8; // stack - 0x14f8 | stack - 0xa8
  let mut v154: [u8; 7]; // stack - 0x14f7 | stack - 0xa7
  let mut v155: *mut i64; // d1 | stack - 0x14f0 | x0 | x10 | x11 | x21 | x26 | x9
  let mut v156: *mut i64; // d0 | q0 | q1 | stack - 0x14e0 | stack - 0x14e8 | x19 | x24 | x9
  let mut v157: *mut i64; // q0 | stack - 0x14e0 | x0 | x11 | x19 | x22 | x27
  let mut v158: *mut i64; // d0 | stack - 0x14d8 | x12 | x22
  let mut v159: *mut i64; // d0 | q0 | stack - 0x14d0 | stack - 0x1fd8 | x0 | x11 | x14 | x28
  let mut v160: u64; // q0 | stack - 0x14c8 | stack - 0x1fd0 | x21
  let mut v161: *mut *mut i64; // d1 | stack - 0x14c0 | stack - 0x1fc8 | x0 | x19 | x8
  let mut v162: i64; // q1 | stack - 0x14b8 | stack - 0x1fc0
  let mut v163: [u8; 16]; // q0 | stack - 0x14b0 | stack - 0x1fb8
  let mut v164: u64; // d0 | stack - 0x1490 | stack - 0x1f98
  let mut v165: u64; // q0 | stack - 0x1488 | stack - 0x1f90
  let mut v166: u64; // d1 | stack - 0x1480 | stack - 0x1f88
  let mut v167: u64; // q1 | stack - 0x1478 | stack - 0x1f80
  let mut v168: u64; // d0 | stack - 0x1470 | stack - 0x1f78
  let mut v169: u64; // q0 | stack - 0x1468 | stack - 0x1f70
  let mut v170: u64; // stack - 0x1460 | stack - 0x1f68 | x8
  let mut v171: u64; // stack - 0x1070
  let mut v172: u64; // d0 | stack - 0x49f8 | stack - 0xe0
  let mut v173: u64; // q0 | stack - 0x49f0 | stack - 0xd8
  let mut v174: [u8; 16]; // q1 | stack - 0x49e8 | stack - 0xd0
  let mut v175: [u8; 16]; // q0 | stack - 0x49d8 | stack - 0xc0
  let mut v176: u8; // stack - 0xa8 | w9
  let mut v177: [u8; 7]; // stack - 0xa7
  let mut v178: u8; // stack - 0xa0
  let mut v179: [u8; 7]; // stack - 0x9f
  let mut v180: u8; // stack - 0x98
  let mut v181: u32; // stack - 0x97 | w19
  let mut v182: [u8; 3]; // stack - 0x93
  let mut v183: [u8; 32]; // d0 | q0 | stack - 0x49d8 | stack - 0x88 | stack - 0x90 | x10 | x13 | x14 | x9
  
  v171 = 0;
  v95 = 0;
  v77 = 0;
  v69 = 0;
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread7root_id(&mut v10,a2);
  if *((a1 as i64 + 0x5e8) as *mut i64) != 0 {
    v42 = v183._8_8_ ^ (((v183._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v183._0_8_ * 0x2f9836e4e44152a0);
    v42 = v10 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    v42 = v176 as u64 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    if v176 != 1 { // branch-flip
      v42 = (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0) ^ 0x14;
      v42 = CONCAT17(v178,v177) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v44 = CONCAT17(v180,v179) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v42 = v181 as u64;
    }
    else {
      v44 = CONCAT17(v178,v177) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v42 = CONCAT17(v180,v179);
    }
    v46 = 0;
    v44 = (v42 ^ (v44 * 0x517cc1b727220a95 >> 0x3b | v44 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v48 = *((a1 as i64 + 0x5d8) as *mut u64);
    v45 = *((a1 as i64 + 0x5d0) as *mut i64);
    v51 = (v44 >> 0x39) as u8;
    v44 &= v48;
    v3 = (v45 + v44) as *mut u8;
    v28 = *v3;
    v55 = v3[1];
    v56 = v3[2];
    v57 = v3[3];
    v58 = v3[4];
    v59 = v3[5];
    v60 = v3[6];
    v61 = v3[7];
    v42 = CONCAT17(-(v61 == v51),CONCAT16(-(v60 == v51),CONCAT15(-(v59 == v51),CONCAT14(-(v58 == v51),CONCAT13(-(v57 == v51),CONCAT12(-(v56 == v51),CONCAT11(-(v55 == v51),-(v28 == v51))))))));
    loop {
      v42 &= 0x8080808080808080;
      if v42 != 0 {
        if v176 & 1 != 0 { // branch-flip
          loop {
            v38 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
            v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
            v38 = v44 + ((LZCOUNT(v38 >> 0x20 | v38 << 0x20) as u64) >> 3) & v48;
            v62 = v45 + v38 * -0x38;
            if ((v183._8_8_ == *((v62 + -0x10) as *mut u64) && v183._0_8_ == *((v62 + -0x18) as *mut i64) && (v10 == *((v62 + -0x38) as *mut u64))) && ((*((v62 + -0x30) as *mut u8) != b'\0' && (CONCAT17(v180,v179) == *((v62 + -0x27) as *mut i64) && CONCAT17(v178,v177) == *((v62 + -0x2f) as *mut i64))))) {
              /* kuna: unstructured goto to label_101b19bdc */ panic!("kuna: unstructured goto to label_101b19bdc");
            }
            v42 = v42 - 1 & v42;
            if !(v42 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v38 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
            v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
            v38 = v44 + ((LZCOUNT(v38 >> 0x20 | v38 << 0x20) as u64) >> 3) & v48;
            v62 = v45 + v38 * -0x38;
            if (((v183._8_8_ == *((v62 + -0x10) as *mut u64) && v183._0_8_ == *((v62 + -0x18) as *mut i64) && (v10 == *((v62 + -0x38) as *mut u64))) && (*((v62 + -0x30) as *mut u8) & 1 == 0)) && ((CONCAT17(v178,v177) == *((v62 + -0x2f) as *mut i64) && CONCAT17(v180,v179) == *((v62 + -0x27) as *mut i64)) && v181 == *((v62 + -0x1f) as *mut u32))) {
              /* kuna: unstructured goto to label_101b19bdc */ panic!("kuna: unstructured goto to label_101b19bdc");
            }
            v42 = v42 - 1 & v42;
            if !(v42 != 0) {
              break;
            }
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(v61 == 0xff),CONCAT16(-(v60 == 0xff),CONCAT15(-(v59 == 0xff),CONCAT14(-(v58 == 0xff),CONCAT13(-(v57 == 0xff),CONCAT12(-(v56 == 0xff),CONCAT11(-(v55 == 0xff),-(v28 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v46 += 8;
      v44 = v44 + v46 & v48;
      v3 = (v45 + v44) as *mut u8;
      v28 = *v3;
      v55 = v3[1];
      v56 = v3[2];
      v57 = v3[3];
      v58 = v3[4];
      v59 = v3[5];
      v60 = v3[6];
      v61 = v3[7];
      v42 = CONCAT17(-(v61 == v51),CONCAT16(-(v60 == v51),CONCAT15(-(v59 == v51),CONCAT14(-(v58 == v51),CONCAT13(-(v57 == v51),CONCAT12(-(v56 == v51),CONCAT11(-(v55 == v51),-(v28 == v51))))))));
    }
  }
// label_101b19c10:
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread7to_stub(&mut v11,a2);
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread9root_data(v12,a2);
  v45 = *a3;
  v7._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v45 + 0x28,*((a1 as i64 + 0x540) as *mut u32),*((a1 as i64 + 0x544) as *mut u32));
  v46 = SUB168(v7._0_16_,0);
  if (v46 == 0 || ((**((SUB168(v7._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), CONCAT71(v154,v153) != 0x435605a6c08eab79 || CONCAT71(v152,v13) != -0x699c552949e87367)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dca34d,0x24,s_1095da370); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v42 = **((v46 + 0x830) as *mut *mut u64);
  **((v46 + 0x830) as *mut *mut u64) = v42 + 1;
  if 0xffffffffffffffff <= v42 {
    (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v52 = *((v46 + 0x830) as *mut u64);
  memcpy(v14,v12,0x990);
  v155 = CONCAT71(v179,v178) as *mut u64;
  v156 = CONCAT35(v182,CONCAT41(v181,v180)) as *mut i64;
  v152 = (v10 >> 8) as [u8; 7];
  v13 = v10 as u8;
  v154 = v177;
  v153 = v176;
  v157 = v183._0_8_ as *mut i64;
  v158 = v183._8_8_ as *mut i64;
  v164 = v117;
  v165 = v118;
  v166 = v119;
  v167 = v120;
  v168 = v121;
  v169 = v122;
  v159 = v11;
  v160 = v111;
  v161 = v112;
  v162 = v113;
  v163._0_16_ = v114._0_16_;
  v170 = v123;
  v62 = a3[1];
  v46 = a3[2];
  if (v46 != -1 && (v27 = *((v46 + 8) as *mut i64), *((v46 + 8) as *mut i64) = v27 + 1, v27 < 0)) {
    (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))();
    return;
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v15,v45,0x1095dd190);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40b8,8) as *mut ();
  if v29 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101b1ad5c */ panic!("kuna: unstructured goto to label_101b1ad5c");
  }
  memcpy(v29,&mut v13,0xa38);
  *((v29 as i64 + 0xa40) as *mut i64) = v62;
  v62 = a3[4];
  *((v29 as i64 + 0xa50) as *mut i64) = a3[3];
  *((v29 as i64 + 0xa58) as *mut i64) = v62;
  v9._8_8_ = v137;
  v9._0_8_ = v136 as u64;
  *((v29 as i64 + 0xa90) as *mut u64) = v138;
  *((v29 as i64 + 0xa98) as *mut i64) = v139;
  *((v29 as i64 + 0xaa0) as *mut i64) = v140;
  *((v29 as i64 + 0xaa8) as *mut i64) = v141;
  *((v29 as i64 + 0xab0) as *mut u64) = v142;
  *((v29 as i64 + 0xab8) as *mut u64) = v143;
  v7._8_8_ = v133 as u64;
  v7._0_8_ = v15;
  v8._8_8_ = v135;
  v8._0_8_ = v134;
  *((v29 as i64 + 0xa60) as *mut [u8; 16]) = v7._0_16_;
  *((v29 as i64 + 0xa70) as *mut [u8; 16]) = v8._0_16_;
  *((v29 as i64 + 0xa38) as *mut u64) = v52;
  *((v29 as i64 + 0xa48) as *mut i64) = v46;
  *((v29 as i64 + 0xac0) as *mut u64) = v144;
  *((v29 as i64 + 0xa80) as *mut [u8; 16]) = v9._0_16_;
  *((v29 as i64 + 0x40b0) as *mut u8) = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
  if v30 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101b1ad38 */ panic!("kuna: unstructured goto to label_101b1ad38");
  }
  *v30 = v29 as u64;
  v30[1] = 0x1095da528;
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&mut v16,v45 + 0x298,v30,0x1095da3a8,0x1095dd190);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut i64;
  if v63 != core::ptr::null_mut__ {
    *v63 = dat_10776b540;
    v63[1] = dat_10776b548;
    v63[2] = v16 as i64;
    v63[3] = v145;
    v19._0_16_ = v183._0_16_;
    v46 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdINtNtCshxvaOLs88l5_5alloc2rc4WeakNtNtCsf6Ugp14WWaS_9delta_app9workspace24RootReferenceObservationEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1U_(a1 as i64 + 0x5d0,&mut v16,v63);
    if (((v46 - 1) as u64) <= 0xfffffffffffffffd && (v45 = *((v46 + 8) as *mut i64) + -1, *((v46 + 8) as *mut i64) = v45, v45 == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,0x20,8);
    }
    /* kuna: unstructured goto to label_101b19ef4 */ panic!("kuna: unstructured goto to label_101b19ef4");
  }
  /* kuna: unstructured goto to label_101b1ad68 */ panic!("kuna: unstructured goto to label_101b1ad68");
// label_101b1a330:
  v46 = *((v62 + -0x48) as *mut i64);
  if v46 != v113 {
    /* kuna: unstructured goto to label_101b1a574 */ panic!("kuna: unstructured goto to label_101b1a574");
  }
  if v46 != 0 {
    v47 = *((v62 + -0x60) as *mut *mut i64);
    v49 = &mut v47[1];
    v45 = *v47;
    v42 = CONCAT17(-(0 <= v45),CONCAT16(-(b'\0' <= (((v45 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v45 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v45 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v45 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v45 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v45 as u64) >> 8) as u8)),-(b'\0' <= (v45 as u8))))))))) & 0x8080808080808080;
    v53 = 1;
// label_101b1a3dc:
    if v46 != 0 {
      while v42 == 0 {
        v41 = &mut v49[1];
        v45 = *v49;
        v47 = &mut v47[-0x10];
        v42 = CONCAT17(-(0 <= v45),CONCAT16(-(b'\0' <= (((v45 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v45 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v45 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v45 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v45 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v45 as u64) >> 8) as u8)),-(b'\0' <= (v45 as u8))))))))) & 0x8080808080808080;
        v49 = v41;
      }
      v45 = 0;
      v44 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
      v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
      v42 = v42 - 1 & v42;
      v48 = LZCOUNT(v44 >> 0x20 | v44 << 0x20) & 0x78;
      v46 -= 1;
      v27 = *((v47 as i64 + v48 * -2 + -0x10) as *mut i64);
      v44 = v27 * 0x517cc1b727220a95;
      v28 = (v44 >> 0x39) as u8;
      loop {
        v44 &= v111;
        v52 = *((v11 as i64 + v44) as *mut u64);
        v55 = ((v52 as u64) >> 8) as u8;
        v56 = ((v52 as u64) >> 0x10) as u8;
        v57 = ((v52 as u64) >> 0x18) as u8;
        v58 = ((v52 as u64) >> 0x20) as u8;
        v59 = ((v52 as u64) >> 0x28) as u8;
        v60 = ((v52 as u64) >> 0x30) as u8;
        v61 = ((v52 as u64) >> 0x38) as u8;
        v38 = CONCAT17(-(v61 == v28),CONCAT16(-(v60 == v28),CONCAT15(-(v59 == v28),CONCAT14(-(v58 == v28),CONCAT13(-(v57 == v28),CONCAT12(-(v56 == v28),CONCAT11(-(v55 == v28),-(v52 as u8 == v28)))))))) & 0x8080808080808080;
        while v38 != 0 {
          v37 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
          v37 = v44 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v111;
          if v27 == v11[v37 * -2 + -2] {
            if *(&mut v11[v37 * -2 + -1] as *mut u8) != *((v47 as i64 + v48 * -2 + -8) as *mut u8) {
              /* kuna: unstructured goto to label_101b1a578 */ panic!("kuna: unstructured goto to label_101b1a578");
            }
            /* kuna: unstructured goto to label_101b1a3dc */ panic!("kuna: unstructured goto to label_101b1a3dc");
          }
          v38 = v38 - 1 & v38;
        }
        if NEON_umaxv(CONCAT17(-(v61 == 0xff),CONCAT16(-(v60 == 0xff),CONCAT15(-(v59 == 0xff),CONCAT14(-(v58 == 0xff),CONCAT13(-(v57 == 0xff),CONCAT12(-(v56 == 0xff),CONCAT11(-(v55 == 0xff),-(v52 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v45 += 8;
        v44 += v45;
      }
      /* kuna: unstructured goto to label_101b1a574 */ panic!("kuna: unstructured goto to label_101b1a574");
    }
  }
  v46 = *((v62 + -0x28) as *mut i64);
  if v46 != v148 {
    /* kuna: unstructured goto to label_101b1a574 */ panic!("kuna: unstructured goto to label_101b1a574");
  }
  if v46 != 0 {
    v31 = v19._8_8_;
    v52 = v19._0_8_;
    v47 = *((v62 + -0x40) as *mut *mut i64);
    v49 = &mut v47[1];
    v45 = *v47;
    v42 = CONCAT17(-(0 <= v45),CONCAT16(-(b'\0' <= (((v45 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v45 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v45 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v45 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v45 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v45 as u64) >> 8) as u8)),-(b'\0' <= (v45 as u8))))))))) & 0x8080808080808080;
    v53 = 1;
// label_101b1a518:
    if v46 != 0 {
      while v42 == 0 {
        v41 = &mut v49[1];
        v45 = *v49;
        v47 = &mut v47[-0x20];
        v42 = CONCAT17(-(0 <= v45),CONCAT16(-(b'\0' <= (((v45 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v45 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v45 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v45 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v45 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v45 as u64) >> 8) as u8)),-(b'\0' <= (v45 as u8))))))))) & 0x8080808080808080;
        v49 = v41;
      }
      v45 = 0;
      v44 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
      v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
      v42 = v42 - 1 & v42;
      v48 = LZCOUNT(v44 >> 0x20 | v44 << 0x20) & 0x78;
      v46 -= 1;
      v27 = *((v47 as i64 + v48 * -4 + -0x20) as *mut i64);
      v44 = v27 * 0x517cc1b727220a95;
      v28 = (v44 >> 0x39) as u8;
      loop {
        v44 &= v31;
        v54 = *((v52 + v44) as *mut u64);
        v55 = ((v54 as u64) >> 8) as u8;
        v56 = ((v54 as u64) >> 0x10) as u8;
        v57 = ((v54 as u64) >> 0x18) as u8;
        v58 = ((v54 as u64) >> 0x20) as u8;
        v59 = ((v54 as u64) >> 0x28) as u8;
        v60 = ((v54 as u64) >> 0x30) as u8;
        v61 = ((v54 as u64) >> 0x38) as u8;
        v38 = CONCAT17(-(v61 == v28),CONCAT16(-(v60 == v28),CONCAT15(-(v59 == v28),CONCAT14(-(v58 == v28),CONCAT13(-(v57 == v28),CONCAT12(-(v56 == v28),CONCAT11(-(v55 == v28),-(v54 as u8 == v28)))))))) & 0x8080808080808080;
        while v38 != 0 {
          v37 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
          v50 = v52 + (v44 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v31) * -0x20;
          if v27 == *((v50 + -0x20) as *mut i64) {
            if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v47 as i64 + v48 * -4 + -0x18,v50 + -0x18) & 1 == 0 {
              /* kuna: unstructured goto to label_101b1a578 */ panic!("kuna: unstructured goto to label_101b1a578");
            }
            /* kuna: unstructured goto to label_101b1a518 */ panic!("kuna: unstructured goto to label_101b1a518");
          }
          v38 = v38 - 1 & v38;
        }
        if NEON_umaxv(CONCAT17(-(v61 == 0xff),CONCAT16(-(v60 == 0xff),CONCAT15(-(v59 == 0xff),CONCAT14(-(v58 == 0xff),CONCAT13(-(v57 == 0xff),CONCAT12(-(v56 == 0xff),CONCAT11(-(v55 == 0xff),-(v54 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v45 += 8;
        v44 += v45;
      }
      /* kuna: unstructured goto to label_101b1a574 */ panic!("kuna: unstructured goto to label_101b1a574");
    }
  }
  v53 = __RNvXs4_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtNtCsf6Ugp14WWaS_9delta_app9workspace20AttachedSubagentLoadINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB2R_3cmp9PartialEq2eqB1S_(v62 + -0x20,&mut v26) ^ 1;
  /* kuna: unstructured goto to label_101b1a578 */ panic!("kuna: unstructured goto to label_101b1a578");
// label_101b19bdc:
  v63 = *((v45 + v38 * -0x38 + -8) as *mut *mut i64);
  if (v63 == 0xffffffffffffffff as *mut i64 || (v46 = *v63, v46 == 0)) {
    /* kuna: unstructured goto to label_101b19c10 */ panic!("kuna: unstructured goto to label_101b19c10");
  }
  *v63 = v46 + 1;
  if v46 == -1 {
    (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))();
    return;
  }
// label_101b19ef4:
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v17,a2);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v12,a2);
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread39attached_subagent_listings_newest_first(&mut v13,a2);
  v45 = CONCAT71(v154,v153);
  v46 = v45;
  if v155 != core::ptr::null_mut__ {
    v27 = v155 as i64 * 0x40;
    v46 = v45 + v27;
    v62 = v45;
    loop {
      v156 = *((v62 + 0x18) as *mut *mut i64);
      v157 = *(*((v62 + 0x20) as *mut [u8; 16]) as *mut *mut i64);
      v158 = *((v62 + 0x28) as *mut *mut i64);
      v159 = *((v62 + 0x30) as *mut *mut i64);
      *((v62 + 0x10) as *mut u64) = *((v62 + 0x10) as *mut u64);
      *((v62 + 0x18) as *mut *mut i64) = v156;
      *((v62 + 0x20) as *mut [u8; 16]) = *((v62 + 0x20) as *mut [u8; 16]);
      *((v62 + 0x30) as *mut *mut i64) = v159;
      *((v62 + 0x38) as *mut u64) = *((v62 + 0x38) as *mut u64);
      v62 += 0x40;
      v27 -= 0x40;
      if !(v27 != 0) {
        break;
      }
    }
  }
  v155 = (((v46 - v45) as u64) >> 6) as u64;
  __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace22set_attached_subagents(&mut v18,a1,v12,&mut v13,a3);
  v82 = v17;
  v84 = ((v64 as u64) >> 8) as [u8; 7];
  v83 = v64 as u8;
  v88 = SUB163(v65._0_16_,0xd);
  v87 = SUB164(v65._0_16_,9);
  v86 = SUB168(v65._0_16_,1);
  v85 = SUB161(v65._0_16_,0);
  v89._0_16_ = v66._0_16_;
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread26attached_subagent_statuses(&mut v11,a2);
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateTINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtBR_9subagents10SubagentIdNtB2u_22AttachedSubagentStatusINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEIB1y_B2s_NtNtCshxvaOLs88l5_5alloc6string6StringB3p_EENCNvNtCsf6Ugp14WWaS_9delta_app9workspace40read_attached_subagent_status_projection0EB5H_(&mut v13,a2 + 0x10);
  v42 = v160;
  v41 = v158;
  v49 = v157;
  v45 = CONCAT71(v154,v153);
  v47 = core::ptr::null_mut__;
  v46 = v39;
  if v45 != 0 {
    v46 = v45 * 0x10;
    v47 = (v45 * 0x11) as *mut i64;
    if v47 as i64 + 0x19 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v152,v13) + v45 * -0x10 + -0x10,v47 as i64 + 0x19,8);
      v46 = v40;
    }
  }
  v45 = *v49;
  if v41 != core::ptr::null_mut__ { // branch-flip
    v46 = v41 as i64 * 0x21 + 0x29;
    v47 = &mut v49[v41 as i64 * -4 + -4];
    v13 = 8;
  }
  else {
    v13 = 0;
  }
  v157 = (CONCAT17(-(0 <= v45),CONCAT16(-(b'\0' <= (((v45 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v45 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v45 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v45 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v45 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v45 as u64) >> 8) as u8)),-(b'\0' <= (v45 as u8))))))))) & 0x8080808080808080) as *mut i64;
  v158 = &mut v49[1];
  v159 = (v49 as i64 + v41 as i64 + 1) as *mut i64;
  v152 = 0;
  v154 = ((v46 as u64) >> 8) as [u8; 7];
  v153 = v46 as u8;
  v156 = v49;
  v161 = &mut v11;
  v155 = v47;
  v160 = v42;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2J_4iter6traits7collect12FromIteratorTB15_B1Q_EE9from_iterINtNtNtB46_8adapters3map3MapINtNtB5a_6filter6FilterINtB7_8IntoIterB15_NtNtCshxvaOLs88l5_5alloc6string6StringENCNvNtCsf6Ugp14WWaS_9delta_app9workspace40read_attached_subagent_status_projections_0ENCB6S_s0_0EEB6W_(v19,&mut v13);
  v156 = (v11 as i64 + v111 + 1) as *mut i64;
  v46 = *v11;
  v155 = &mut v11[1];
  v42 = CONCAT17(-(0 <= v46),CONCAT16(-(b'\0' <= (((v46 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v46 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v46 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v46 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v46 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v46 as u64) >> 8) as u8)),-(b'\0' <= (v46 as u8))))))))) & 0x8080808080808080;
  v12._0_16_ = dat_1095fa0f8;
  v124._0_16_ = dat_1095fa108;
  v133 = v12;
  v152 = ((v11 as u64) >> 8) as [u8; 7];
  v13 = SUB81(v11,0);
  v154 = (v42 >> 8) as [u8; 7];
  v153 = v42 as u8;
  v15 = a2;
  v134 = a2;
  __RINvMsi_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_12RawIterRangeTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIdNtBX_22AttachedSubagentStatusEE9fold_implNCINvXsG_NtB8_3mapINtB2u_4IterBV_B1G_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB33_8adapters6filter11filter_foldTRBV_RB1G_EuNCNvNtCsf6Ugp14WWaS_9delta_app9workspace40read_attached_subagent_status_projections1_0NCINvNtB45_3map8map_foldB4E_TBV_NtB4U_20AttachedSubagentLoadEuNCB4S_s2_0NCINvNvB2X_8for_each4callB6G_NCINvXs1i_B2u_INtB2u_7HashMapBV_B6K_INtNtB35_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB31_7collect6ExtendB6G_E6extendINtB6j_3MapINtB43_6FilterINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterBV_B1G_EB4Q_EB7e_EE0E0E0E0E0uEB4W_(&mut v13,v113,&mut v15);
  v26 = v12._0_8_;
  v149 = v12._8_8_;
  v150 = v124._0_8_;
  v151 = v124._8_8_;
  v16 = v11;
  v145 = v111;
  v146._8_8_ = v113;
  v146._0_8_ = v112 as u64;
  if *((a1 as i64 + 0x5c8) as *mut i64) != 0 {
    v42 = v89._8_8_ ^ (((v89._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v89._0_8_ * 0x2f9836e4e44152a0);
    v42 = v82 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    v42 = v83 as u64 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    if v83 != 1 { // branch-flip
      v42 = (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0) ^ 0x14;
      v42 = CONCAT17(v85,v84) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v44 = v86 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v42 = v87 as u64;
    }
    else {
      v44 = CONCAT17(v85,v84) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v42 = v86;
    }
    v46 = 0;
    v44 = (v42 ^ (v44 * 0x517cc1b727220a95 >> 0x3b | v44 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v48 = *((a1 as i64 + 0x5b8) as *mut u64);
    v45 = *((a1 as i64 + 0x5b0) as *mut i64);
    v51 = (v44 >> 0x39) as u8;
    v44 &= v48;
    v3 = (v45 + v44) as *mut u8;
    v28 = *v3;
    v55 = v3[1];
    v56 = v3[2];
    v57 = v3[3];
    v58 = v3[4];
    v59 = v3[5];
    v60 = v3[6];
    v61 = v3[7];
    v42 = CONCAT17(-(v61 == v51),CONCAT16(-(v60 == v51),CONCAT15(-(v59 == v51),CONCAT14(-(v58 == v51),CONCAT13(-(v57 == v51),CONCAT12(-(v56 == v51),CONCAT11(-(v55 == v51),-(v28 == v51))))))));
    loop {
      v42 &= 0x8080808080808080;
      if v42 != 0 {
        if v83 & 1 != 0 { // branch-flip
          loop {
            v38 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
            v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
            v62 = v45 + (v44 + ((LZCOUNT(v38 >> 0x20 | v38 << 0x20) as u64) >> 3) & v48) * -0x90;
            if ((v89._8_8_ == *((v62 + -0x68) as *mut u64) && v89._0_8_ == *((v62 + -0x70) as *mut i64) && (v82 == *((v62 + -0x90) as *mut u64))) && ((*((v62 + -0x88) as *mut u8) != b'\0' && (v86 == *((v62 + -0x7f) as *mut u64) && CONCAT17(v85,v84) == *((v62 + -0x87) as *mut i64))))) {
              /* kuna: unstructured goto to label_101b1a330 */ panic!("kuna: unstructured goto to label_101b1a330");
            }
            v42 = v42 - 1 & v42;
            if !(v42 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v38 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
            v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
            v62 = v45 + (v44 + ((LZCOUNT(v38 >> 0x20 | v38 << 0x20) as u64) >> 3) & v48) * -0x90;
            if (((v89._8_8_ == *((v62 + -0x68) as *mut u64) && v89._0_8_ == *((v62 + -0x70) as *mut i64) && (v82 == *((v62 + -0x90) as *mut u64))) && (*((v62 + -0x88) as *mut u8) & 1 == 0)) && ((CONCAT17(v85,v84) == *((v62 + -0x87) as *mut i64) && v86 == *((v62 + -0x7f) as *mut u64)) && v87 == *((v62 + -0x77) as *mut u32))) {
              /* kuna: unstructured goto to label_101b1a330 */ panic!("kuna: unstructured goto to label_101b1a330");
            }
            v42 = v42 - 1 & v42;
            if !(v42 != 0) {
              break;
            }
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(v61 == 0xff),CONCAT16(-(v60 == 0xff),CONCAT15(-(v59 == 0xff),CONCAT14(-(v58 == 0xff),CONCAT13(-(v57 == 0xff),CONCAT12(-(v56 == 0xff),CONCAT11(-(v55 == 0xff),-(v28 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v46 += 8;
      v44 = v44 + v46 & v48;
      v3 = (v45 + v44) as *mut u8;
      v28 = *v3;
      v55 = v3[1];
      v56 = v3[2];
      v57 = v3[3];
      v58 = v3[4];
      v59 = v3[5];
      v60 = v3[6];
      v61 = v3[7];
      v42 = CONCAT17(-(v61 == v51),CONCAT16(-(v60 == v51),CONCAT15(-(v59 == v51),CONCAT14(-(v58 == v51),CONCAT13(-(v57 == v51),CONCAT12(-(v56 == v51),CONCAT11(-(v55 == v51),-(v28 == v51))))))));
    }
  }
// label_101b1a574:
  v53 = 1;
// label_101b1a578:
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,a2);
  v172 = v17;
  v173 = v64;
  v174._0_16_ = v65._0_16_;
  v175._0_16_ = v66._0_16_;
  v1 = *(&mut a3[1] as *mut u32);
  v2 = *((a3 as i64 + 0xc) as *mut u32);
  v46 = a3[2];
  if (v46 != -1 && (v45 = *((v46 + 8) as *mut i64), *((v46 + 8) as *mut i64) = v45 + 1, v45 < 0)) {
    (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))();
    return;
  }
  v45 = *a3;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v11,v45,0x1095dd400);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3f40,8) as *mut ();
  if v29 != core::ptr::null_mut__ { // branch-flip
    memcpy(v29,&mut v13,0x1450);
    v62 = a3[4];
    *((v29 as i64 + 0x1460) as *mut i64) = a3[3];
    *((v29 as i64 + 0x1468) as *mut i64) = v62;
    *((v29 as i64 + 0x14a0) as *mut u64) = v115;
    *((v29 as i64 + 0x14a8) as *mut u64) = v116;
    *((v29 as i64 + 0x14b0) as *mut u64) = v117;
    *((v29 as i64 + 0x14b8) as *mut u64) = v118;
    *((v29 as i64 + 0x14c0) as *mut u64) = v119;
    *((v29 as i64 + 0x14c8) as *mut u64) = v120;
    v5._8_8_ = v111;
    v5._0_8_ = v11 as u64;
    v6._8_8_ = v113;
    v6._0_8_ = v112 as u64;
    *((v29 as i64 + 0x1470) as *mut [u8; 16]) = v5._0_16_;
    *((v29 as i64 + 0x1480) as *mut [u8; 16]) = v6._0_16_;
    *((v29 as i64 + 0x1450) as *mut u32) = v1;
    *((v29 as i64 + 0x1454) as *mut u32) = v2;
    *((v29 as i64 + 0x1458) as *mut i64) = v46;
    *((v29 as i64 + 0x14d0) as *mut u64) = v121;
    *((v29 as i64 + 0x1490) as *mut [u8; 16]) = v114._0_16_;
    *((v29 as i64 + 0x3f38) as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v30 == core::ptr::null_mut__ {
// label_101b1ad38:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      /* kuna: unstructured goto to label_101b1ad44 */ panic!("kuna: unstructured goto to label_101b1ad44");
    }
    *v30 = v29 as u64;
    v30[1] = 0x1095da628;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&mut v20,v45 + 0x298,v30,0x1095da3a8,0x1095dd400);
    v125 = v19._0_8_;
    v126 = v19._8_8_;
    v127 = v147;
    v128 = v148;
    v129 = v26;
    v130 = v149;
    v131 = v150;
    v132 = v151;
    v12._8_8_ = v145;
    v12._0_8_ = v16 as u64;
    v124._0_16_ = v146._0_16_;
    v10 = v17;
    v177 = ((v64 as u64) >> 8) as [u8; 7];
    v176 = v64 as u8;
    v182 = SUB163(v65._0_16_,0xd);
    v181 = SUB164(v65._0_16_,9);
    v180 = SUB161(v65._0_16_,8);
    v179 = SUB167(v65._0_16_,1);
    v178 = SUB161(v65._0_16_,0);
    v183._0_16_ = v66._0_16_;
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace32AttachedSubagentStatusProjectionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1n_(&mut v15,a1 as i64 + 0x5b0,&mut v10,v12);
    if v15 != 0 {
      if (v133 != core::ptr::null_mut__ && (v62 = v133 as i64 * 0x11 + 0x19, v62 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15 + v133 as i64 * -0x10 + -0x10,v62,8);
      }
      if v137 != 0 {
        if v139 != 0 {
          v49 = &mut v136[1];
          v62 = *v136;
          v42 = CONCAT17(-(0 <= v62),CONCAT16(-(b'\0' <= (((v62 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v62 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v62 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v62 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v62 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v62 as u64) >> 8) as u8)),-(b'\0' <= (v62 as u8))))))))) & 0x8080808080808080;
          v47 = v136;
          v62 = v139;
          loop {
            while v42 == 0 {
              v41 = &mut v49[1];
              v27 = *v49;
              v47 = &mut v47[-0x20];
              v42 = CONCAT17(-(0 <= v27),CONCAT16(-(b'\0' <= (((v27 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v27 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v27 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v27 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v27 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v27 as u64) >> 8) as u8)),-(b'\0' <= (v27 as u8))))))))) & 0x8080808080808080;
              v49 = v41;
            }
            v44 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
            v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
            v44 = LZCOUNT(v44 >> 0x20 | v44 << 0x20) & 0x78;
            if 0x19 <= *((v47 as i64 + v44 * -4 + -0x18) as *mut u8) {
              v30 = (v47 as i64 + v44 * -4 + -0x10) as *mut u64;
              v41 = *v30 as *mut i64;
              v27 = *v41;
              *v41 = v27 + -1;
              LORelease();
              if v27 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v30);
              }
            }
            v42 = v42 - 1 & v42;
            v62 -= 1;
            if !(v62 != 0) {
              break;
            }
          }
        }
        v62 = v137 * 0x21 + 0x29;
        if v62 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v136[v137 * -4 + -4],v62,8);
        }
      }
      if (v141 != 0 && (v62 = v141 * 0x21 + 0x29, v62 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v140 + v141 * -0x20 + -0x20,v62,8);
      }
    }
    if v53 != 0 {
      v12._0_8_ = 0x10;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceE4emitNtBV_14WorkspaceEventEBX_(a3,v12);
    }
    v31 = __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread25attached_subagent_changes(a2);
    __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateTINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEB1x_B1x_B1x_B1x_ENCNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB2M_9Workspace27subscribe_to_thread_changes0EB2O_(&mut v13,a2 + 0x10);
    v41 = v157;
    v49 = v156;
    v47 = v155;
    v52 = CONCAT71(v152,v13);
    v62 = CONCAT71(v154,v153);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
    if v30 == core::ptr::null_mut__ {
// label_101b1ad2c:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
      /* kuna: unstructured goto to label_101b1ad38 */ panic!("kuna: unstructured goto to label_101b1ad38");
    }
    *v30 = v31;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
    if v32 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101b1ad2c */ panic!("kuna: unstructured goto to label_101b1ad2c");
    }
    *v32 = v52;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut i64;
    if v33 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101b1ad2c */ panic!("kuna: unstructured goto to label_101b1ad2c");
    }
    *v33 = v62;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut i64;
    if v34 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101b1ad2c */ panic!("kuna: unstructured goto to label_101b1ad2c");
    }
    *v34 = v47 as i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut *mut i64;
    if v35 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101b1ad2c */ panic!("kuna: unstructured goto to label_101b1ad2c");
    }
    *v35 = v49;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
    if v36 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101b1ad2c */ panic!("kuna: unstructured goto to label_101b1ad2c");
    }
    *v36 = v41 as u64;
    v152 = ((v30 as u64) >> 8) as [u8; 7];
    v13 = SUB81(v30,0);
    v154 = 0x1095dd1;
    v153 = 0xd8;
    v155 = v32;
    v156 = 0x1095dd200 as *mut i64;
    v157 = v33;
    v158 = 0x1095dd228 as *mut i64;
    v159 = v34;
    v160 = 0x1095dd250;
    v161 = v35;
    v162 = 0x1095dd278;
    v163._8_8_ = 0x1095dd2a0;
    v163._0_8_ = v36 as u64;
    __RINvNtNtCsbUEgOCc5a7I_12futures_util6stream10select_all10select_allAINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs80okVMYuViv_12futures_core6stream6Streamp4ItemNtNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB38_9Workspace27subscribe_to_thread_changes14MetadataChangeEL_EEj6_EB3a_(v21,&mut v13);
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v22,a2);
    v70 = v17;
    v71 = v64;
    v72._0_16_ = v65._0_16_;
    v73._0_16_ = v66._0_16_;
    if (v46 != -1 && (v62 = *((v46 + 8) as *mut i64), *((v46 + 8) as *mut i64) = v62 + 1, v62 < 0)) {
      (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v23,v45,0x1095dd2c8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3e58,8) as *mut ();
    if v29 != core::ptr::null_mut__ {
      memcpy(v29,v22,0x1468);
      *((v29 as i64 + 0x1468) as *mut u32) = v1;
      *((v29 as i64 + 0x146c) as *mut u32) = v2;
      *((v29 as i64 + 0x1470) as *mut i64) = v46;
      v62 = a3[4];
      *((v29 as i64 + 0x1478) as *mut i64) = a3[3];
      *((v29 as i64 + 0x1480) as *mut i64) = v62;
      *((v29 as i64 + 0x14c8) as *mut u64) = v96;
      *((v29 as i64 + 0x14d0) as *mut u64) = v97;
      *((v29 as i64 + 0x14d8) as *mut u64) = v98;
      *((v29 as i64 + 0x14e0) as *mut u64) = v99;
      *((v29 as i64 + 0x14e8) as *mut u64) = v100;
      *((v29 as i64 + 0x1488) as *mut u64) = v23;
      *((v29 as i64 + 0x1490) as *mut u64) = v90;
      *((v29 as i64 + 0x1498) as *mut u64) = v91;
      *((v29 as i64 + 0x14a0) as *mut u64) = v92;
      v4._8_8_ = v95;
      v4._0_8_ = v94;
      *((v29 as i64 + 0x14a8) as *mut [u8; 16]) = v93._0_16_;
      *((v29 as i64 + 0x14b8) as *mut [u8; 16]) = v4._0_16_;
      *((v29 as i64 + 0x3e50) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v30 != core::ptr::null_mut__ {
        *v30 = v29 as u64;
        v30[1] = 0x1095da588;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(v12,v45 + 0x298,v30,0x1095da3a8,0x1095dd2c8);
        __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace19project_thread_name(a1,a2,a3);
        __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v13,a2);
        if CONCAT71(v152,v13) == -1 {
          v13 = 0xff;
// label_101b1acc0:
          *a0 = v18;
          a0[1] = v67;
          a0[2] = v20;
          a0[3] = v68;
          a0[4] = v12._0_8_;
          a0[5] = v12._8_8_;
          *(&mut a0[6] as *mut u8) = v13;
          *((a0 as i64 + 0x31) as *mut u64) = CONCAT17(v75,v74);
          a0[7] = CONCAT71(v76,v75);
          a0[8] = v63 as u64;
          return;
        }
        if CONCAT71(v152,v13) == 3 {
          (**((CONCAT71(v154,v153) + 0x20) as *mut *mut *const ()))(v157,v155,v156);
        }
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v24,a2);
        v52 = __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB2u_9Workspace27subscribe_to_thread_changess6_0EB2w_(a2 + 0x10);
        v78 = v17;
        v79 = v64;
        v80._0_16_ = v65._0_16_;
        v81._0_16_ = v66._0_16_;
        if (v46 != -1 && (v62 = *((v46 + 8) as *mut i64), *((v46 + 8) as *mut i64) = v62 + 1, v62 < 0)) {
          (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))();
          return;
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v25,v45,0x1095dd2e0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x76d8,8) as *mut ();
        if v29 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x76d8);
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dca34d,0x24,s_1095da370);
        }
        memcpy(v29,v24,0x1450);
        *((v29 as i64 + 0x1450) as *mut u64) = v52;
        *((v29 as i64 + 0x1458) as *mut u32) = v1;
        *((v29 as i64 + 0x145c) as *mut u32) = v2;
        *((v29 as i64 + 0x1460) as *mut i64) = v46;
        v46 = a3[4];
        *((v29 as i64 + 0x1468) as *mut i64) = a3[3];
        *((v29 as i64 + 0x1470) as *mut i64) = v46;
        *((v29 as i64 + 0x14b8) as *mut u64) = v106;
        *((v29 as i64 + 0x14c0) as *mut u64) = v107;
        *((v29 as i64 + 0x14c8) as *mut u64) = v108;
        *((v29 as i64 + 0x14d0) as *mut u64) = v109;
        *((v29 as i64 + 0x14d8) as *mut u64) = v110;
        *((v29 as i64 + 0x1478) as *mut u64) = v25;
        *((v29 as i64 + 0x1480) as *mut u64) = v101;
        *((v29 as i64 + 0x1488) as *mut u64) = v102;
        *((v29 as i64 + 0x1490) as *mut u64) = v103;
        *((v29 as i64 + 0x1498) as *mut [u8; 16]) = v104._0_16_;
        *((v29 as i64 + 0x14a8) as *mut [u8; 16]) = v105._0_16_;
        *((v29 as i64 + 0x76d0) as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v30 != core::ptr::null_mut__ {
          *v30 = v29 as u64;
          v30[1] = 0x1095da5a8;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&mut v13,v45 + 0x298,v30,0x1095da3a8,0x1095dd2e0);
          v74 = v152;
          v76 = v154;
          v75 = v153;
          /* kuna: unstructured goto to label_101b1acc0 */ panic!("kuna: unstructured goto to label_101b1acc0");
        }
      }
      /* kuna: unstructured goto to label_101b1ad38 */ panic!("kuna: unstructured goto to label_101b1ad38");
    }
  }
  else {
// label_101b1ad44:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3f40);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3e58);
// label_101b1ad5c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40b8);
// label_101b1ad68:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
  (*(SoftwareBreakpoint(1,0x101b1ad78) as *mut *const ()))();
  return;
}