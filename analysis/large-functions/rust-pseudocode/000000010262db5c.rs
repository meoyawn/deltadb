// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10262db5c
// Symbol: __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView22confirm_mention_picker
// Demangled: <thread_view::ThreadView>::confirm_mention_picker

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView22confirm_mention_picker(mut a0: *mut *mut *mut *mut u64, mut a1: *mut *mut *mut *mut u64, mut a2: *mut *mut *mut *mut u64) // return-dupe x3
{
  let mut v1: u8; // stack - 0x1ca8 | w19
  let mut v2: u8; // w10 | w11 | w19 | w8 | w9
  let mut v3: [u8; 16]; // q1 | stack - 0x1530
  let mut v4: [u8; 16]; // q1 | stack - 0x1530
  let mut v5: [u8; 16]; // q1 | stack - 0x1540 | stack - 0x1ba0 | stack - 0x1c68 | stack - 0x1c70 | x8
  let mut v6: [u8; 16]; // q0 | ram 0x107e30ac0 | stack - 0x1530 | stack - 0x1540 | stack - 0x1c58 | x1:x0
  let mut v7: [u8; 16]; // q0 | stack - 0x1879 | stack - 0x1880 | stack - 0x1881 | stack - 0x1888 | stack - 0x1ab8
  let mut v8: *mut (); // x25
  let mut v9: u64; // stack - 0x1898 | x22 | x24
  let mut v10: u64; // stack - 0x1d40
  let mut v11: u64; // d0 | stack - 0x18a0 | stack - 0x1c70 | x8
  let mut v12: u64; // stack - 0x1518 | stack - 0x153f | stack - 0x1540 | w12 | w23
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x18c8 | stack - 0x18d0 | stack - 0x1c78 | w9 | x1 | x21 | x25 | x27 | x8
  let mut v14: u8; // stack - 0x1538 | w8
  let mut v15: u64; // q0 | stack - 0x1878 | stack - 0x1c48
  let mut v16: [u8; 24]; // stack - 0x18e8
  let mut v17: [u8; 16]; // d0 | q0 | q1 | stack - 0x1530 | stack - 0x1537 | stack - 0x1538 | stack - 0x153f | stack - 0x1898 | stack - 0x18a0 | stack - 0x1ad0 | stack - 0x1c68 | stack - 0x1c70 | stack - 0x1ca7 | stack - 0x1d38 | w8 | x0 | x1 | x10 | x19 | x22 | x24 | x8
  let mut v18: *mut [u8; 16]; // stack - 0x1900 | stack - 0x1c80 | x0 | x1 | x8
  let mut v19: u32; // stack - 0x1520 | stack - 0x1523
  let mut v20: [u8; 8]; // stack - 0x1aa8
  let mut v21: *mut *mut *mut *mut u64; // stack - 0x1ac0 | stack - 0x1ad0 | x1 | x24 | x9
  let mut v22: [u8; 448]; // stack - 0x1708
  let mut v23: *mut *mut *mut *mut u64; // q0 | stack - 0x1d00 | x1
  let mut v24: u8; // stack - 0x1ca8 | w19 | w8
  let mut v25: *mut [u8; 16]; // stack - 0x1c80 | x0 | x23 | x8 | x9
  let mut v26: *mut *mut *mut *mut u64; // stack - 0x1ca0 | x8
  let mut v27: [u8; 16]; // q1 | stack - 0x1d18 | x8
  let mut v28: *mut *mut *mut *mut u64; // d0 | stack - 0x1528 | stack - 0x1ce8 | x11 | x19 | x21 | x22 | x25 | x9
  let mut v29: *mut *mut *mut u64; // stack - 0x1cc8 | x11 | x12 | x26 | x8 | x9
  let mut v30: *mut *mut *mut *mut u64; // d1 | stack - 0x1500 | stack - 0x1510 | stack - 0x1870 | stack - 0x1b70 | stack - 0x1c40 | stack - 0x1cb8 | x11 | x14 | x8
  let mut v31: [u8; 296]; // stack - 0x1fc0
  let mut v32: bool; // tmpzr | w26 | zr
  let mut v33: u8; // tmpzr | zr
  let mut v34: *mut *mut u64; // tmp_ldxn | x10 | x8 | x9
  let mut v35: i32; // w0
  let mut v36: *mut [u8; 16]; // sp | stack - 0x18d0 | stack - 0x1900 | stack - 0x1c80 | x0 | x1 | x8
  let mut v37: *mut (); // x0
  let mut v38: u64; // x0 | x24
  let mut v39: *mut u64; // x0
  let mut v40: *mut u64; // x0 | x22
  let mut v41: *mut *mut *mut *mut u64; // stack - 0x1d08 | x0 | x1 | x19 | x2 | x20 | x21 | x22 | x25
  let mut v42: u32; // w8
  let mut v43: *mut *mut *mut *mut u64; // pc | stack - 0x1528 | stack - 0x1538 | stack - 0x1ca0 | stack - 0x1cb8 | stack - 0x1ce0 | stack - 0x1ce8 | stack - 0x1d30 | x11 | x14 | x19 | x23 | x8 | x9
  let mut v44: *mut *mut *mut *mut u64; // x19 | x8
  let mut v45: *mut u64; // x8
  let mut v46: i64; // stack - 0x18d0 | stack - 0x1d28 | x19 | x23 | x24 | x27 | x8 | x9
  let mut v47: *mut [u8; 16]; // pc | stack - 0x1c80 | x9
  let mut v48: *mut *mut *mut *mut u64; // x10
  let mut v49: *mut *mut *mut *mut u64; // x13
  let mut v50: i64; // stack - 0x1d20 | x19 | x20
  let mut v51: *mut *mut *mut *mut u64; // stack - 0x1ce8 | x1 | x22
  let mut v52: *mut [u8; 16]; // stack - 0x1c80 | x23
  let mut v53: *mut *mut *mut *mut u64; // stack - 0x1500 | stack - 0x1ac8 | stack - 0x1cc0 | stack - 0x1ce0 | x0 | x22 | x23 | x24 | x25 | x27
  let mut v54: *mut *mut *mut u64; // d1 | stack - 0x18f8 | stack - 0x1c78 | stack - 0x1cd8 | x0 | x24 | x25 | x8
  let mut v55: *mut *mut *mut u64; // stack - 0x1cc8 | x2 | x21 | x26
  let mut v56: *mut *mut *mut *mut u64; // stack - 0x1508 | stack - 0x1ac0 | stack - 0x1ad0 | stack - 0x1cb8 | stack - 0x1ce0 | stack - 0x1ce8 | x0 | x1 | x19 | x21 | x22 | x23 | x24 | x25 | x27 | x28 | x8
  let mut v57: u64; // x27
  let mut v58: *mut *mut *mut *mut u64; // stack - 0x1500 | stack - 0x1538 | stack - 0x1bb0 | stack - 0x1cb0 | stack - 0x1d08 | stack - 0x1d10 | x0 | x1 | x14 | x19 | x2 | x20 | x21 | x22 | x25 | x28 | x8
  let mut v59: *mut *mut *mut *mut u64; // x29
  let mut v60: [u8; 16]; // d0 | q0
  let mut v61: [u8; 16]; // d0 | q0
  let mut v62: *mut *mut *mut u64; // q0
  let mut v63: u64; // stack - 0x1898 | stack - 0x1d38 | x11 | x8
  let mut v64: *mut *mut *mut *mut u64; // stack - 0x1d30 | x8 | x9
  let mut v65: [u8; 16]; // q0 | stack - 0x1d28 | x0 | x19 | x20 | x9
  let mut v66: *mut *mut *mut *mut u64; // d0 | stack - 0x1d08 | x1 | x19 | x2 | x20 | x22 | x25
  let mut v67: *mut *mut *mut u64; // d1 | stack - 0x1cf8
  let mut v68: *mut *mut *mut u64; // q1 | stack - 0x1cf0 | x8
  let mut v69: *mut *mut *mut *mut u64; // q0 | stack - 0x1ce0 | x22 | x23 | x8 | x9
  let mut v70: *mut *mut *mut u64; // d1 | stack - 0x1cd8 | x8
  let mut v71: *mut *mut *mut u64; // q1 | stack - 0x1cd0
  let mut v72: *mut *mut *mut *mut u64; // stack - 0x1cc0 | x12 | x13 | x24 | x9
  let mut v73: *mut *mut *mut *mut u64; // stack - 0x1cb8 | x10 | x11 | x12 | x13 | x14 | x27
  let mut v74: *mut *mut *mut *mut u64; // stack - 0x1cb0 | x10 | x11 | x12 | x28 | x9
  let mut v75: [u8; 7]; // stack - 0x1ca7
  let mut v76: u8; // stack - 0x1c98
  let mut v77: [u8; 7]; // stack - 0x1c97
  let mut v78: u64; // stack - 0x1c90 | x2
  let mut v79: u8; // stack - 0x1520 | stack - 0x1881 | stack - 0x1c88
  let mut v80: [u8; 7]; // stack - 0x1880 | stack - 0x1c87
  let mut v81: *mut *mut *mut u64; // stack - 0x1c78 | x25 | x8
  let mut v82: u64; // q0 | stack - 0x1898 | stack - 0x1c68
  let mut v83: *mut *mut *mut *mut u64; // d1 | stack - 0x1c60
  let mut v84: u64; // q1 | stack - 0x1888 | stack - 0x1c58
  let mut v85: u8; // stack - 0x1520 | stack - 0x1c50
  let mut v86: [u8; 7]; // stack - 0x1c4f
  let mut v87: u64; // q0 | stack - 0x1c48
  let mut v88: *mut *mut *mut *mut u64; // d1 | stack - 0x1c40
  let mut v89: *mut *mut *mut *mut u64; // q1 | stack - 0x1c38
  let mut v90: *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x1c30
  let mut v91: *mut *mut *mut *mut u64; // q0 | q1 | stack - 0x1c28
  let mut v92: u64; // d0 | d1 | stack - 0x1c20
  let mut v93: u64; // q0 | q1 | stack - 0x1c18
  let mut v94: u64; // d0 | stack - 0x1c10
  let mut v95: u64; // q0 | stack - 0x1c08
  let mut v96: u64; // d1 | stack - 0x1c00
  let mut v97: u64; // q1 | stack - 0x1bf8
  let mut v98: u64; // d0 | d1 | stack - 0x1bf0
  let mut v99: u64; // q0 | q1 | stack - 0x1be8
  let mut v100: u64; // d0 | d1 | stack - 0x1be0
  let mut v101: u64; // q0 | q1 | stack - 0x1bd8
  let mut v102: u64; // d0 | stack - 0x1bd0
  let mut v103: u64; // q0 | stack - 0x1bc8
  let mut v104: u64; // d1 | stack - 0x1bc0 | x8
  let mut v105: i64; // q1 | stack - 0x1bb8 | x8
  let mut v106: *mut *mut *mut *mut u64; // d0 | stack - 0x1bb0 | x0
  let mut v107: u64; // q0 | stack - 0x1ba8
  let mut v108: [u8; 16]; // q0 | stack - 0x1530 | stack - 0x1b90 | stack - 0x1c58 | x3 | x4
  let mut v109: u64; // d0 | stack - 0x1520 | stack - 0x1b80
  let mut v110: u64; // q0 | stack - 0x1b78 | stack - 0x1c48
  let mut v111: *mut *mut *mut *mut u64; // d1 | stack - 0x1b70 | stack - 0x1c40
  let mut v112: *mut *mut *mut *mut u64; // q1 | stack - 0x1b68 | stack - 0x1c38
  let mut v113: *mut *mut *mut *mut u64; // d1 | stack - 0x1b60 | stack - 0x1c30
  let mut v114: *mut *mut *mut *mut u64; // q1 | stack - 0x1b58 | stack - 0x1c28
  let mut v115: u64; // d0 | stack - 0x1b50 | stack - 0x1c20
  let mut v116: u64; // q0 | stack - 0x1b48 | stack - 0x1c18
  let mut v117: u64; // d0 | stack - 0x1b40 | stack - 0x1c10
  let mut v118: u64; // q0 | stack - 0x1b38 | stack - 0x1c08
  let mut v119: u64; // d1 | stack - 0x1b30 | stack - 0x1c00
  let mut v120: u64; // q1 | stack - 0x1b28 | stack - 0x1bf8
  let mut v121: u64; // d1 | stack - 0x1b20 | stack - 0x1bf0
  let mut v122: u64; // q1 | stack - 0x1b18 | stack - 0x1be8
  let mut v123: u64; // d0 | stack - 0x1b10 | stack - 0x1be0
  let mut v124: u64; // q0 | stack - 0x1b08 | stack - 0x1bd8
  let mut v125: u64; // d0 | stack - 0x1b00 | stack - 0x1bd0
  let mut v126: u64; // q0 | stack - 0x1af8 | stack - 0x1bc8
  let mut v127: u64; // d1 | stack - 0x1af0 | stack - 0x1bc0
  let mut v128: i64; // q1 | stack - 0x1ae8 | stack - 0x1bb8
  let mut v129: *mut *mut *mut *mut u64; // d0 | stack - 0x1ae0 | stack - 0x1bb0
  let mut v130: u64; // q0 | stack - 0x1ad8 | stack - 0x1ba8
  let mut v131: *mut *mut *mut *mut u64; // stack - 0x1ac8 | x0 | x25 | x8
  let mut v132: *mut *mut *mut *mut u64; // stack - 0x1890 | stack - 0x1ac0 | stack - 0x1ad0 | x1 | x24 | x9
  let mut v133: [u8; 16]; // q0 | stack - 0x1ab8
  let mut v134: u8; // stack - 0x1aa0 | w8
  let mut v135: *mut *mut *mut u64; // stack - 0x18f8 | stack - 0x1c78 | x0 | x24 | x8
  let mut v136: u64; // stack - 0x18f0
  let mut v137: [u8; 16]; // d2 | q1 | q2 | stack - 0x18c0 | x2 | x25 | x8
  let mut v138: *mut *mut *mut *mut u64; // stack - 0x18b0 | x8
  let mut v139: *mut *mut *mut *mut u64; // d1 | d2 | stack - 0x1530 | stack - 0x1890 | stack - 0x1c60 | stack - 0x1cb8 | x12 | x13 | x8 | x9
  let mut v140: [u8; 7]; // stack - 0x1888
  let mut v141: u8; // stack - 0x1520 | stack - 0x1881
  let mut v142: [u8; 7]; // stack - 0x1880
  let mut v143: u8; // stack - 0x1879
  let mut v144: *mut *mut *mut *mut u64; // d1 | stack - 0x1870 | stack - 0x1c40
  let mut v145: *mut *mut *mut *mut u64; // q1 | stack - 0x1868 | stack - 0x1c38
  let mut v146: *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x1860 | stack - 0x1c30
  let mut v147: *mut *mut *mut *mut u64; // q0 | q1 | stack - 0x1858 | stack - 0x1c28
  let mut v148: u64; // d0 | d1 | stack - 0x1850 | stack - 0x1c20
  let mut v149: u64; // q0 | q1 | stack - 0x1848 | stack - 0x1c18
  let mut v150: u64; // d0 | stack - 0x1840 | stack - 0x1c10
  let mut v151: u64; // q0 | stack - 0x1838 | stack - 0x1c08
  let mut v152: u64; // d1 | stack - 0x1830 | stack - 0x1c00
  let mut v153: u64; // q1 | stack - 0x1828 | stack - 0x1bf8
  let mut v154: u64; // d0 | d1 | stack - 0x1820 | stack - 0x1bf0
  let mut v155: u64; // q0 | q1 | stack - 0x1818 | stack - 0x1be8
  let mut v156: u64; // d0 | d1 | stack - 0x1810 | stack - 0x1be0
  let mut v157: u64; // q0 | q1 | stack - 0x1808 | stack - 0x1bd8
  let mut v158: u64; // d0 | stack - 0x1800 | stack - 0x1bd0
  let mut v159: u64; // q0 | stack - 0x17f8 | stack - 0x1bc8
  let mut v160: u64; // d1 | stack - 0x17f0 | stack - 0x1bc0 | x8
  let mut v161: u8; // stack - 0x1548
  let mut v162: [u8; 7]; // stack - 0x1537
  let mut v163: u8; // stack - 0x1530
  let mut v164: u32; // stack - 0x152f | w8
  let mut v165: u32; // stack - 0x152b
  let mut v166: u32; // stack - 0x1527
  let mut v167: u32; // stack - 0x151f
  let mut v168: [u8; 3]; // stack - 0x151b
  let mut v169: u64; // q0 | stack - 0x1518 | stack - 0x1878 | stack - 0x1b78 | stack - 0x1c48
  let mut v170: *mut *mut *mut *mut u64; // q1 | stack - 0x1508 | stack - 0x1530 | stack - 0x1868 | stack - 0x1b68 | stack - 0x1c38 | stack - 0x1cb0 | x10 | x28
  let mut v171: *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x1500 | stack - 0x1860 | stack - 0x1b60 | stack - 0x1c30 | x14 | x27 | x8
  let mut v172: *mut *mut *mut *mut u64; // q0 | q1 | stack - 0x14f8 | stack - 0x1520 | stack - 0x1858 | stack - 0x1b58 | stack - 0x1c28 | stack - 0x1cc0 | x13
  let mut v173: u64; // d0 | d1 | stack - 0x14f0 | stack - 0x1850 | stack - 0x1b50 | stack - 0x1c20
  let mut v174: u64; // q0 | q1 | stack - 0x14e8 | stack - 0x1848 | stack - 0x1b48 | stack - 0x1c18
  let mut v175: u64; // d0 | stack - 0x14e0 | stack - 0x1840 | stack - 0x1b40 | stack - 0x1c10
  let mut v176: u64; // q0 | stack - 0x14d8 | stack - 0x1838 | stack - 0x1b38 | stack - 0x1c08
  let mut v177: u64; // d1 | stack - 0x14d0 | stack - 0x1830 | stack - 0x1b30 | stack - 0x1c00
  let mut v178: u64; // q1 | stack - 0x14c8 | stack - 0x1828 | stack - 0x1b28 | stack - 0x1bf8
  let mut v179: u64; // d0 | d1 | stack - 0x14c0 | stack - 0x1820 | stack - 0x1b20 | stack - 0x1bf0
  let mut v180: u64; // q0 | q1 | stack - 0x14b8 | stack - 0x1818 | stack - 0x1b18 | stack - 0x1be8
  let mut v181: u64; // d0 | d1 | stack - 0x14b0 | stack - 0x1810 | stack - 0x1b10 | stack - 0x1be0
  let mut v182: u64; // q0 | q1 | stack - 0x14a8 | stack - 0x1808 | stack - 0x1b08 | stack - 0x1bd8
  let mut v183: u64; // d0 | stack - 0x14a0 | stack - 0x1800 | stack - 0x1b00 | stack - 0x1bd0
  let mut v184: u64; // q0 | stack - 0x1498 | stack - 0x17f8 | stack - 0x1af8 | stack - 0x1bc8
  let mut v185: u64; // d1 | stack - 0x1490 | stack - 0x17f0 | stack - 0x1af0 | stack - 0x1bc0 | x8
  let mut v186: i64; // q1 | stack - 0x1488 | stack - 0x1ae8 | stack - 0x1bb8
  let mut v187: *mut *mut *mut *mut u64; // d0 | stack - 0x1480 | stack - 0x1ae0 | stack - 0x1bb0
  let mut v188: u64; // q0 | stack - 0x1478 | stack - 0x1ad8 | stack - 0x1ba8
  let mut v189: *mut *mut *mut *mut u64; // stack - 0x13a8 | x1
  let mut v190: *mut *mut *mut *mut u64; // stack - 0x13a0 | x26
  let mut v191: u64; // stack - 0x1060
  
  v191 = 0;
  v36 = &mut v10 as *mut u64;
  v10 = 0;
  v64 = a0[0x4fa] as *mut *mut *mut *mut u64;
  a0[0x4fa] = 0xffffffffffffffff as *mut *mut *mut u64;
  if v64 == 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    return;
  }
  v66 = a0[0x4ff] as *mut *mut *mut *mut u64;
  v23 = a0[0x500] as *mut *mut *mut *mut u64;
  v67 = a0[0x501];
  v68 = a0[0x502];
  v28 = a0[0x503] as *mut *mut *mut *mut u64;
  v69 = a0[0x504] as *mut *mut *mut *mut u64;
  v70 = a0[0x505];
  v71 = a0[0x506];
  v65._0_16_ = *(&mut a0[0x4fb] as *mut [u8; 16]);
  v27._0_16_ = *(&mut a0[0x4fd] as *mut [u8; 16]);
  v55 = a0[0x2d6];
  v53 = a0[0x2d7] as *mut *mut *mut *mut u64;
  v58 = a0[0x2d9] as *mut *mut *mut *mut u64;
  v56 = a0[0x2d8] as *mut *mut *mut *mut u64;
  a0[0x2d6] = 0xffffffffffffffff as *mut *mut *mut u64;
  if v55 == 0xffffffffffffffff as *mut *mut *mut u64 {
    /* kuna: unstructured goto to label_10262ec24 */ panic!("kuna: unstructured goto to label_10262ec24");
  }
  v29 = v55;
  v72 = v53;
  v73 = v56;
  v74 = v58;
  if *(&mut a0[0x507] as *mut u8) == 0xfe {
    v24 = 0xfe;
    v54 = v70;
    if v70 < (v65._8_8_ as u64) {
      /* kuna: unstructured goto to label_10262dc24 */ panic!("kuna: unstructured goto to label_10262dc24");
    }
// label_10262e218:
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a2,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
    /* kuna: unstructured goto to label_10262eba4 */ panic!("kuna: unstructured goto to label_10262eba4");
  }
  v34 = *a0[0x50c];
  *a0[0x50c] = (v34 as i64 + 1) as *mut *mut u64;
  if (0xffffffffffffffff as *mut *mut u64) <= v34 {
    (*(SoftwareBreakpoint(1,0x10262e9a0) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v52 = a0[0x50c] as *mut [u8; 16];
  v54 = a0[0x50d];
  v1 = *(&mut a0[0x507] as *mut u8);
  if v1 != 0xff {
    if 3 <= v1 {
      if v1 != 3 { // branch-flip
        if v1 != 4 { // branch-flip
          (*(*a0[0x508] as *mut *const ()))(&mut v14,&mut a0[0x50b],a0[0x509],a0[0x50a]);
        }
        else {
          __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8IpwkmZUuEM_11thread_view(&mut v14,&mut a0[0x508]);
        }
      }
      else {
        v166 = ((*((a0 as i64 + 0x284d) as *mut u64) as u64) >> 0x20) as u32;
        v165 = *((a0 as i64 + 0x284d) as *mut u64) as u32;
        v167 = ((*((a0 as i64 + 0x2855) as *mut u64) as u64) >> 0x20) as u32;
        v19 = *((a0 as i64 + 0x2855) as *mut u64) as u32;
        v14 = ((*((a0 as i64 + 0x2839) as *mut u64) as u64) >> 0x38) as u8;
        v12._1_7_ = *((a0 as i64 + 0x2839) as *mut u64) as [u8; 7];
        v163 = ((*((a0 as i64 + 0x2841) as *mut u64) as u64) >> 0x38) as u8;
        v162 = *((a0 as i64 + 0x2841) as *mut u64) as [u8; 7];
        v164 = *((a0 as i64 + 0x2849) as *mut u32);
      }
    }
    v17[7] = v14;
    v17._0_7_ = v12._1_7_;
    v17[0xf] = v163;
    v17._8_7_ = v162;
    v139 = CONCAT44(v165,v164) as *mut *mut *mut *mut u64;
    v140 = CONCAT44(v19,v166) as [u8; 7];
    v142 = (CONCAT35(v168,CONCAT41(v167,v19._3_1_)) >> 8) as [u8; 7];
    v141 = v19._3_1_;
  }
  v76 = SUB161(v17._0_16_,0xf);
  v26 = SUB168(v17._0_16_,7);
  v75 = SUB167(v17._0_16_,0);
  v78 = CONCAT71(v140,((v139 as u64) >> 0x38) as u8);
  v77 = SUB87(v139,0);
  v80 = v142;
  v79 = v141;
  v24 = v1;
  v25 = v52;
  v81 = v54;
  (*(v54[9] as *mut *const ()))(v52[1] as i64 + (v54[2] as i64 - 1 & 0xfffffffffffffff0),*a2);
  v54 = v70;
  if (v65._8_8_ as u64) <= v70 {
    /* kuna: unstructured goto to label_10262e218 */ panic!("kuna: unstructured goto to label_10262e218");
  }
// label_10262dc24:
  __RNvXs6_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_12MentionMatchNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,v65._0_8_ + v54 as i64 * 0xd0);
  v43 = v69;
  v51 = v28;
  v46 = v11 - 2;
  if v11 <= 1 {
    v46 = 6;
  }
  if 7 < v46 {
    if 2 <= ((v46 - 8) as u64) { // branch-flip
// label_10262e024:
      v125 = v102;
      v126 = v103;
      v127 = v104;
      v128 = v105;
      v129 = v106;
      v130 = v107;
      v117 = v94;
      v118 = v95;
      v119 = v96;
      v120 = v97;
      v121 = v98;
      v122 = v99;
      v123 = v100;
      v124 = v101;
      v109 = CONCAT71(v86,v85);
      v110 = v87;
      v111 = v88;
      v112 = v89;
      v113 = v90;
      v114 = v91;
      v115 = v92;
      v116 = v93;
      v5._8_8_ = v82;
      v5._0_8_ = v11;
      v108._8_8_ = v84;
      v108._0_8_ = v83 as u64;
      if v24 != 0xfe { // branch-flip
        v34 = *(*v25 as *mut *mut *mut u64);
        *(*v25 as *mut *mut *mut u64) = (v34 as i64 + 1) as *mut *mut u64;
        if (0xffffffffffffffff as *mut *mut u64) <= v34 {
          (*(SoftwareBreakpoint(1,0x10262e9a0) as *mut *const ()))();
          return;
        }
        v36 = v25;
        v13._8_8_ = v81;
      }
      else {
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v17,&mut a0[0x406]);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
        if v36 == core::ptr::null_mut__ {
// label_10262ea94:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_10262eaa0:
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView23handle_toggle_fast_mode(a0,a2);
          /* kuna: unstructured goto to label_10262eb50 */ panic!("kuna: unstructured goto to label_10262eb50");
        }
        v61._8_8_ = 1;
        v61._0_8_ = 1;
        *v36 = v61._0_16_;
        v36[1] = v17._0_16_;
        *(v36[2] as *mut *mut *mut *mut *mut u64) = v139;
        *((v36[2] as i64 + 8) as *mut *mut *mut u64) = CONCAT17(v141,v140) as *mut *mut u64;
        v13._8_8_ = 0x109636a58 as *mut *mut *mut u64;
      }
      v13._0_8_ = v36 as u64;
      v55 = *a2;
      (*(v13._8_8_[4] as *mut *const ()))(&mut v12,v36[1] as i64 + (v13._8_8_[2] as i64 - 1 & 0xfffffffffffffff0),v55);
      if v12 as u8 != 0xff {
        v56 = CONCAT71(v162,v14) as *mut *mut *mut *mut u64;
        v53 = CONCAT35(v19 as [u8; 3],CONCAT41(v166,v165._3_1_)) as *mut *mut *mut *mut u64;
        v2 = v12 as u8 - 3;
        if (v12 as u8) <= 2 {
          v2 = 0x2;
        }
        if v2 != b'\0' {
          v58 = CONCAT35(v165 as [u8; 3],CONCAT41(v164,v163)) as *mut *mut *mut *mut u64;
          if v2 != 0x1 { // branch-flip
            if (((v12 as u8 != 1 || (v29 == 0x2 as *mut *mut *mut u64)) || (v58 != v74 || v56 != v73)) || ((v29 != 0x1 as *mut *mut *mut u64 || (CONCAT35(v168,CONCAT41(v167,v19._3_1_)) as *mut *mut *mut *mut u64 != v72)))) {
              /* kuna: unstructured goto to label_10262e610 */ panic!("kuna: unstructured goto to label_10262e610");
            }
          }
          else if (v29 != core::ptr::null_mut__ || (v58 != v74 || v56 != v73)) {
            /* kuna: unstructured goto to label_10262e610 */ panic!("kuna: unstructured goto to label_10262e610");
          }
// label_10262e598:
          v46 = *(v13._0_8_ as *mut i64);
          *(v13._0_8_ as *mut i64) = v46 + -1;
          if v46 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(v13);
          }
          if v2 != b'\0' { // branch-flip
            if v2 != 0x1 {
              if v12 as u8 != 0 {
                v56 = v53;
              }
              v53 = v56;
            }
          }
          else {
            v53 = v56;
          }
          v56 = v69;
          if v69 <= v53 {
            v56 = v53;
          }
          __RNvMs2_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_12MentionMatch16replacement_text(v17,v5);
          v9 = v17._8_8_;
          v3._8_8_ = v74 as u64;
          v3._0_8_ = v73 as u64;
          v162 = ((v72 as u64) >> 8) as [u8; 7];
          v14 = v72 as u8;
          v12._1_7_ = ((v29 as u64) >> 8) as [u8; 7];
          v12._0_1_ = v29 as u8;
          v19._0_3_ = ((v74 as u64) >> 0x28) as [u8; 3];
          v166 = ((v74 as u64) >> 8) as u32;
          v165 = SUB164(v3._0_16_,5);
          v164 = ((v73 as u64) >> 8) as u32;
          v163 = SUB81(v73,0);
          v38 = __RNvMs1_NtCs8IpwkmZUuEM_11thread_view14mention_editorNtB7_10ThreadView19mention_editor_edit(a0,&mut v24,&mut v12,v28,v56,v17._8_8_,v139,v55);
          if (v38 & 1 != 0 && (v5._0_8_ == 6)) {
            v4._8_8_ = v74 as u64;
            v4._0_8_ = v73 as u64;
            v162 = ((v72 as u64) >> 8) as [u8; 7];
            v14 = v72 as u8;
            v12._1_7_ = ((v29 as u64) >> 8) as [u8; 7];
            v12._0_1_ = v29 as u8;
            v19._0_3_ = ((v74 as u64) >> 0x28) as [u8; 3];
            v166 = ((v74 as u64) >> 8) as u32;
            v165 = SUB164(v4._0_16_,5);
            v164 = ((v73 as u64) >> 8) as u32;
            v163 = SUB81(v73,0);
            __RNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB6_10ThreadView25notify_autocompleted_user(a0,&mut v24,&mut v12,v108._0_8_,v108._8_8_,a2);
          }
          v183 = v125;
          v184 = v126;
          v185 = v127;
          v186 = v128;
          v187 = v129;
          v188 = v130;
          v175 = v117;
          v176 = v118;
          v177 = v119;
          v178 = v120;
          v181 = v123;
          v182 = v124;
          v179 = v121;
          v180 = v122;
          v168 = ((v109 as u64) >> 0x28) as [u8; 3];
          v167 = ((v109 as u64) >> 8) as u32;
          v19._3_1_ = v109 as u8;
          v169 = v110;
          v30 = v111;
          v170 = v112;
          v173 = v115;
          v174 = v116;
          v171 = v113;
          v172 = v114;
          v19._0_3_ = SUB163(v108._0_16_,0xd);
          v166 = SUB164(v108._0_16_,9);
          v165 = SUB164(v108._0_16_,5);
          v164 = SUB164(v108._0_16_,1);
          v163 = SUB161(v108._0_16_,0);
          v162 = SUB167(v5._0_16_,9);
          v14 = SUB161(v5._0_16_,8);
          v12._1_7_ = SUB167(v5._0_16_,1);
          v12._0_1_ = SUB161(v5._0_16_,0);
          __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker21record_recent_mention(&mut a0[0x4c1],&mut v12);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v55,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
          if v17._0_8_ as *mut *mut *mut u64 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v17._0_8_,1);
          }
          if v24 != 0xfe {
            v34 = (*(*v25 as *mut *mut *mut u64) as i64 + -1) as *mut *mut u64;
            *(*v25 as *mut *mut *mut u64) = v34;
            if v34 == core::ptr::null_mut__ {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v25);
            }
            if (v24 != 0xff && (4 <= v24)) {
              if v24 != 4 { // branch-flip
                (*(v26[4] as *mut *const ()))(CONCAT71(v80,v79),CONCAT71(v77,v76),v78);
              }
              else {
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v26);
                if v26 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v77,v76),v26 as i64 * 0xa0,8);
                }
              }
            }
          }
          if v65._8_8_ != 0 {
            v46 = v65._0_8_;
            v50 = v65._8_8_;
            loop {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker12MentionMatchECs8IpwkmZUuEM_11thread_view(v46);
              v46 += 0xd0;
              v50 -= 1;
              if !(v50 != 0) {
                break;
              }
            }
          }
          if v64 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65._0_8_,v64 as i64 * 0xd0,0x10);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker10MentionRowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v27);
          /* kuna: unstructured goto to label_10262ecd0 */ panic!("kuna: unstructured goto to label_10262ecd0");
        }
        if v29 == 0x2 as *mut *mut *mut u64 {
          /* kuna: unstructured goto to label_10262e598 */ panic!("kuna: unstructured goto to label_10262e598");
        }
      }
// label_10262e610:
      v46 = *(v13._0_8_ as *mut i64);
      *(v13._0_8_ as *mut i64) = v46 + -1;
      if v46 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(v13);
      }
      v39 = v5 as *mut u64;
    }
    else {
      v183 = v102;
      v184 = v103;
      v185 = v104;
      v186 = v105;
      v187 = v106;
      v188 = v107;
      v175 = v94;
      v176 = v95;
      v177 = v96;
      v178 = v97;
      v181 = v100;
      v182 = v101;
      v179 = v98;
      v180 = v99;
      v168 = ((v86 as [u8; 7]) >> 0x20) as [u8; 3];
      v167 = v86 as u32;
      v169 = v87;
      v30 = v88;
      v170 = v89;
      v173 = v92;
      v174 = v93;
      v171 = v90;
      v172 = v91;
      v6._8_8_ = v84;
      v6._0_8_ = v83 as u64;
      v19._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
      v19 = CONCAT13(v85,v19 as [u8; 3]);
      v166 = ((v84 as u64) >> 8) as u32;
      v165 = SUB164(v6._0_16_,5);
      v164 = ((v83 as u64) >> 8) as u32;
      v163 = SUB81(v83,0);
      v162 = ((v82 as u64) >> 8) as [u8; 7];
      v14 = v82 as u8;
      v12._1_7_ = (v11 >> 8) as [u8; 7];
      v12._0_1_ = v11 as u8;
      if v24 != 0xfe { // branch-flip
        v34 = *(*v25 as *mut *mut *mut u64);
        *(*v25 as *mut *mut *mut u64) = (v34 as i64 + 1) as *mut *mut u64;
        if (0xffffffffffffffff as *mut *mut u64) <= v34 {
          (*(SoftwareBreakpoint(1,0x10262e9a0) as *mut *const ()))();
          return;
        }
        v18 = v25;
        v135 = v81;
      }
      else {
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v13,&mut a0[0x406]);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
        if v36 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10262ea94 */ panic!("kuna: unstructured goto to label_10262ea94");
        }
        v60._8_8_ = 1;
        v60._0_8_ = 1;
        *v36 = v60._0_16_;
        v36[1] = v13._0_16_;
        *(v36[2] as *mut u64) = v137._0_8_;
        *((v36[2] as i64 + 8) as *mut u64) = v137._8_8_;
        v18 = v36;
        v135 = 0x109636a58 as *mut *mut *mut u64;
      }
      v55 = *a2;
      (*(v135[4] as *mut *const ()))(v17,v18[1] as i64 + (v135[2] as i64 - 1 & 0xfffffffffffffff0),v55);
      if v17[0] != 0xff { // branch-flip
        v7[7] = v141;
        v7._0_7_ = v140;
        v7._8_7_ = v142;
        v7[0xf] = v143;
        v2 = v17[0] - 3;
        if v17[0] <= 2 {
          v2 = 0x2;
        }
        if v2 == b'\0' {
          if v29 == 0x2 as *mut *mut *mut u64 {
            /* kuna: unstructured goto to label_10262e268 */ panic!("kuna: unstructured goto to label_10262e268");
          }
          /* kuna: unstructured goto to label_10262e3f0 */ panic!("kuna: unstructured goto to label_10262e3f0");
        }
        if v2 != 0x1 { // branch-flip
          if (((v17[0] != 1 || (v29 == 0x2 as *mut *mut *mut u64)) || (v139 != v74 || v17._8_8_ as *mut *mut *mut *mut u64 != v73)) || ((v29 != 0x1 as *mut *mut *mut u64 || (CONCAT17(v143,v142) as *mut *mut *mut *mut u64 != v72)))) {
            /* kuna: unstructured goto to label_10262e3f0 */ panic!("kuna: unstructured goto to label_10262e3f0");
          }
        }
        else if (v29 != core::ptr::null_mut__ || (v139 != v74 || v17._8_8_ as *mut *mut *mut *mut u64 != v73)) {
          /* kuna: unstructured goto to label_10262e3f0 */ panic!("kuna: unstructured goto to label_10262e3f0");
        }
// label_10262e268:
        v21._0_4_ = *((v17 as u64 | 1) as *mut i32) << 8;
        v21 = CONCAT44(*((((v17 as u64 | 1) as *mut i32) as i64 + 3) as *mut u32),v21 as i32) as u64;
        v21 = CONCAT71(v21._1_7_,v17[0]) as *mut *mut *mut *mut u64;
        v131 = v17._8_8_ as *mut *mut *mut *mut u64;
        v132 = v139;
        v34 = (*(*v18 as *mut *mut *mut u64) as i64 + -1) as *mut *mut u64;
        *(*v18 as *mut *mut *mut u64) = v34;
        v133._0_16_ = v7._0_16_;
        if v34 == core::ptr::null_mut__ {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v18);
        }
        if CONCAT71(v12._1_7_,v12 as u8) == 0xb {
          __RNvNtCs5yj3heXl1W2_12delta_common12custom_emoji13custom_emojis(v17,&mut a0[0x52]);
          v63 = v17._8_8_;
          if v139 != core::ptr::null_mut__ {
            v53 = v171;
            v56 = v170;
            v50 = (v139 as i64) << 6;
            v46 = v17._8_8_ + 0x18;
            v38 = CONCAT35(v19 as [u8; 3],CONCAT41(v166,v165._3_1_));
            v8 = CONCAT35(v165 as [u8; 3],CONCAT41(v164,v163)) as *mut ();
            loop {
              if ((__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v46,&mut v19 as i64 + 3) != 0 && (*((v46 + 0x20) as *mut *mut *mut *mut *mut u64) == v53 && *((v46 + 0x18) as *mut *mut *mut *mut *mut u64) == v56)) && ((*((v46 + -8) as *mut u64) == v38 && (v37 = *((v46 + -0x10) as *mut *mut ()), memcmp(v37,v8,v38) == 0)))) {
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common12custom_emoji11CustomEmojiENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v17);
                if v17._0_8_ as *mut *mut *mut u64 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v17._0_8_ << 6,8);
                }
                /* kuna: unstructured goto to label_10262e364 */ panic!("kuna: unstructured goto to label_10262e364");
              }
              v46 += 0x40;
              v50 -= 0x40;
              if !(v50 != 0) {
                break;
              }
            }
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common12custom_emoji11CustomEmojiENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v17);
          if v17._0_8_ as *mut *mut *mut u64 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v17._0_8_ << 6,8);
          }
          /* kuna: unstructured goto to label_10262e40c */ panic!("kuna: unstructured goto to label_10262e40c");
        }
// label_10262e364:
        v17._8_8_ = v72 as u64;
        v17._0_8_ = v29 as u64;
        v141 = ((v74 as u64) >> 0x38) as u8;
        v140 = SUB87(v74,0);
        v139 = v73;
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView11target_text(v20,a0,v17,v55);
        if v134 != 0xff { // branch-flip
          __RNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB7_10ThreadView22confirm_mention_pickers0_0B7_(v13,&mut v21,v20);
          v32 = v13._0_8_ == -1;
          v46 = v13._0_8_;
        }
        else {
          v46 = -1;
          v13._0_8_ = 0xffffffffffffffff;
          v32 = 1;
        }
        v56 = v28;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v17,&mut v23);
        v53 = v69;
        v36 = v17._0_8_ as *mut [u8; 16];
        if v32 {
          if v17._0_8_ as *mut [u8; 16] != 0xffffffffffffffff as *mut [u8; 16] {
// label_10262e788:
            if v36 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10262e798 */ panic!("kuna: unstructured goto to label_10262e798");
            }
            v54 = v17._8_8_ as *mut *mut *mut u64;
          }
          else {
// label_10262e6d0:
            v56 = v28;
            __RNvMs2_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_12MentionMatch16replacement_text(&mut v18,&mut v12);
            v54 = v135;
            v17._8_8_ = v72 as u64;
            v17._0_8_ = v29 as u64;
            v141 = ((v74 as u64) >> 0x38) as u8;
            v140 = SUB87(v74,0);
            v139 = v73;
            __RNvMs1_NtCs8IpwkmZUuEM_11thread_view14mention_editorNtB7_10ThreadView19mention_editor_edit(a0,&mut v24,v17,v56,v53,v135,v136,v55);
            if v18 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10262e798 */ panic!("kuna: unstructured goto to label_10262e798");
            }
            v36 = v18;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v36,1);
        }
        else if v17._0_8_ as *mut [u8; 16] != 0xffffffffffffffff as *mut [u8; 16] {
          if (v137._8_8_ as *mut *mut *mut *mut u64 == v56 && (v137._0_8_ as *mut *mut *mut *mut u64 == v139)) {
            v9 = v17._8_8_;
            v35 = memcmp(v13._8_8_,v17._8_8_ as *mut (),v137._0_8_);
            if (v35 == 0 && (v138 == v53)) {
              if v36 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v36,1);
                v53 = v69;
              }
              /* kuna: unstructured goto to label_10262e6d0 */ panic!("kuna: unstructured goto to label_10262e6d0");
            }
          }
          /* kuna: unstructured goto to label_10262e788 */ panic!("kuna: unstructured goto to label_10262e788");
        }
// label_10262e798:
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v55,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
        if (!v32 && (v46 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,v46,1);
        }
      }
      else {
// label_10262e3f0:
        v34 = (*(*v18 as *mut *mut *mut u64) as i64 + -1) as *mut *mut u64;
        *(*v18 as *mut *mut *mut u64) = v34;
        if v34 == core::ptr::null_mut__ {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v18);
        }
// label_10262e40c:
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v55,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
      }
      v39 = &mut v12;
    }
    /* kuna: unstructured goto to label_10262eba0 */ panic!("kuna: unstructured goto to label_10262eba0");
  }
  if v46 == 0 {
    __RNvMs2_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_12MentionMatch16replacement_text(v13,&mut v11);
    v9 = v13._8_8_ as u64;
    v6._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8IpwkmZUuEM_11thread_view(v13._8_8_,v137._0_8_);
    v56 = SUB168(v6._0_16_,8);
    if 0 <= (v56 as i64) {
      if v56 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v57 = 1;
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v56,1) as *mut *mut *mut *mut u64;
        if v53 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10262de60 */ panic!("kuna: unstructured goto to label_10262de60");
        }
        memcpy(v53,SUB168(v6._0_16_,0),v56 as u64);
      }
      else {
        v53 = 0x1 as *mut *mut *mut *mut u64;
      }
      v21 = v56;
      v131 = v53;
      v132 = v56;
      __RNvXs4_CswNYa5su7Pa_12agent_skillsNtB5_5SkillNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut a0[0x492]);
      v17._8_8_ = v72 as u64;
      v17._0_8_ = v29 as u64;
      v141 = ((v74 as u64) >> 0x38) as u8;
      v140 = SUB87(v74,0);
      v139 = v73;
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView12select_skill(a0,v17,v51,v43,&mut v21,&mut v12,a2);
      if v13._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v13._0_8_,1);
      }
      /* kuna: unstructured goto to label_10262eb74 */ panic!("kuna: unstructured goto to label_10262eb74");
    }
    v57 = 0;
// label_10262de60:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v57,v56);
// label_10262de6c:
    v53 = v69;
    v56 = v28;
    v154 = v98;
    v155 = v99;
    v156 = v100;
    v157 = v101;
    v158 = v102;
    v159 = v103;
    v160 = v104;
    v146 = v90;
    v147 = v91;
    v148 = v92;
    v149 = v93;
    v150 = v94;
    v151 = v95;
    v152 = v96;
    v153 = v97;
    v17._8_8_ = v82;
    v17._0_8_ = v11;
    v139 = v83;
    v141 = ((v84 as u64) >> 0x38) as u8;
    v140 = v84 as [u8; 7];
    v144 = v88;
    v145 = v89;
    v15 = v87;
    v143 = ((v86 as [u8; 7]) >> 0x30) as u8;
    v142 = CONCAT71(v86,v85) as [u8; 7];
    v12._1_7_ = ((&mut v15 as u64) >> 8) as [u8; 7];
    v12._0_1_ = &mut v15 as u8;
    v162 = 0x1026540;
    v14 = 0xd4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v16,0x1093b71a6,&mut v12);
    v179 = v154;
    v180 = v155;
    v181 = v156;
    v182 = v157;
    v183 = v158;
    v184 = v159;
    v185 = v160;
    v171 = v146;
    v172 = v147;
    v173 = v148;
    v174 = v149;
    v175 = v150;
    v176 = v151;
    v177 = v152;
    v178 = v153;
    v12._1_7_ = SUB167(v17._0_16_,1);
    v12._0_1_ = SUB161(v17._0_16_,0);
    v162 = SUB167(v17._0_16_,9);
    v14 = SUB161(v17._0_16_,8);
    v165._0_3_ = ((v139 as u64) >> 0x28) as [u8; 3];
    v164 = ((v139 as u64) >> 8) as u32;
    v163 = SUB81(v139,0);
    v19._0_3_ = (CONCAT17(v141,v140) >> 0x28) as [u8; 3];
    v166 = ((v140 as [u8; 7]) >> 8) as u32;
    v165._3_1_ = v140 as u8;
    v168 = (CONCAT17(v143,v142) >> 0x28) as [u8; 3];
    v167 = ((v142 as [u8; 7]) >> 8) as u32;
    v19._3_1_ = v142 as u8;
    v169 = v15;
    v30 = v144;
    v170 = v145;
    v13._8_8_ = v72 as *mut *mut *mut u64;
    v13._0_8_ = v29 as u64;
    v137._8_8_ = v74 as u64;
    v137._0_8_ = v73 as u64;
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView12select_skill(a0,v13,v56,v53,v16,&mut v12,a2);
    /* kuna: unstructured goto to label_10262eb74 */ panic!("kuna: unstructured goto to label_10262eb74");
  }
  if v46 == 6 {
    /* kuna: unstructured goto to label_10262de6c */ panic!("kuna: unstructured goto to label_10262de6c");
  }
  if v46 != 7 {
    /* kuna: unstructured goto to label_10262e024 */ panic!("kuna: unstructured goto to label_10262e024");
  }
  v63 = v85 as u64;
  v51 = *a2 as *mut *mut *mut *mut u64;
  v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v51[5],*(&mut a0[0x406] as *mut u32),*((a0 as i64 + 0x2034) as *mut u32));
  if SUB168(v6._0_16_,0) == 0 {
    v58 = 0x107e3277b as *mut *mut *mut *mut u64; // return-dupe
// label_10262ed50:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(v58,4,0x107e32801,0xf,0x10962ffc0);
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096306a8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v12);
  if CONCAT71(v162,v14) != -0xc1040e2e837e64d || CONCAT71(v12._1_7_,v12 as u8) != 0x752fbe3d67108bf1 {
    v58 = 0x107e3277b as *mut *mut *mut *mut u64;
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(v58,4,0x107e32801,0xf,0x10962ffc0);
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096306a8);
  }
  __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor13resolved_head(v13,SUB168(v6._0_16_,0));
  v2 = v13[0] - 3;
  if v13[0] <= 2 {
    v2 = 0x2;
  }
  if v2 != b'\0' {
    if v2 != 0x1 { // branch-flip
      if (((v13[0] == 1 && (v55 != 0x2 as *mut *mut *mut u64)) && (v137._0_8_ as *mut *mut *mut *mut u64 == v58 && v13._8_8_ as *mut *mut *mut *mut u64 == v56)) && ((v55 as u64 & 1 != 0 && (v138 == v53)))) {
        /* kuna: unstructured goto to label_10262e458 */ panic!("kuna: unstructured goto to label_10262e458");
      }
    }
    else if (v55 == core::ptr::null_mut__ && (v137._0_8_ as *mut *mut *mut *mut u64 == v58 && v13._8_8_ as *mut *mut *mut *mut u64 == v56)) {
// label_10262e458:
      v58 = v137._8_8_ as *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_10262e45c */ panic!("kuna: unstructured goto to label_10262e45c");
    }
    /* kuna: unstructured goto to label_10262eb74 */ panic!("kuna: unstructured goto to label_10262eb74");
  }
  v58 = v13._8_8_ as *mut *mut *mut *mut u64;
  if v55 != 0x2 as *mut *mut *mut u64 {
    /* kuna: unstructured goto to label_10262eb74 */ panic!("kuna: unstructured goto to label_10262eb74");
  }
// label_10262e45c:
  v17._8_8_ = v72 as u64;
  v17._0_8_ = v29 as u64;
  v141 = ((v74 as u64) >> 0x38) as u8;
  v140 = SUB87(v74,0);
  v139 = v73;
  __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView11target_text(&mut v12,a0,v17,v51);
  if v14 == 0xff {
    /* kuna: unstructured goto to label_10262eb74 */ panic!("kuna: unstructured goto to label_10262eb74");
  }
  v56 = v17 as *mut *mut *mut *mut u64;
  memcpy(v17,&mut v12,0x198);
  if (v58 < v189 || (v190 < v58)) {
    /* kuna: unstructured goto to label_10262eb64 */ panic!("kuna: unstructured goto to label_10262eb64");
  }
  __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker20detect_slash_trigger(&mut v12,v17,v189,v58);
  v52 = CONCAT71(v162,v14) as *mut [u8; 16];
  if v52 == 0xffffffffffffffff as *mut [u8; 16] {
    /* kuna: unstructured goto to label_10262eb64 */ panic!("kuna: unstructured goto to label_10262eb64");
  }
  v53 = CONCAT35(v165 as [u8; 3],CONCAT41(v164,v163)) as *mut *mut *mut *mut u64;
  if CONCAT71(v12._1_7_,v12 as u8) as *mut *mut *mut *mut u64 != v28 {
    /* kuna: unstructured goto to label_10262eb50 */ panic!("kuna: unstructured goto to label_10262eb50");
  }
  v55 = CONCAT35(v19 as [u8; 3],CONCAT41(v166,v165._3_1_)) as *mut *mut *mut u64;
  if (v55 != v68 || (memcmp(v53,v67,v55 as u64) != 0)) {
    /* kuna: unstructured goto to label_10262eb50 */ panic!("kuna: unstructured goto to label_10262eb50");
  }
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14chars_in_range(&mut v12,v17,v58,v190);
  memcpy(v22,&mut v12,0x1c0);
  v161 = 0;
  v58 = (__RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters10take_whileINtB6_9TakeWhileINtNtNtBa_7sources7from_fn6FromFnNCNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB1Q_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14chars_in_ranges_0ENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB3X_10ThreadView22confirm_mention_pickers1_0ENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNtB8_3map8map_foldcjjNvMNtNtBc_4char7methodsc8len_utf8NCINvXsK_NtB5d_5accumjNtB6T_3Sum3sumINtB5S_3MapBV_B6d_EE0E0EB3X_(v22) + v58 as i64) as *mut *mut *mut *mut u64;
  if v58 != v69 {
    /* kuna: unstructured goto to label_10262eb50 */ panic!("kuna: unstructured goto to label_10262eb50");
  }
  v33 = v29 == 0x2 as *mut *mut *mut u64;
  if v33 as bool {
    v12._0_1_ = 3;
    v170 = v48;
    v43 = v28;
    v172 = v49;
    v30 = v58;
  }
  else {
    if v29 != core::ptr::null_mut__ { // branch-flip
      v12._0_1_ = 1;
      v172 = v72;
    }
    else {
      v12._0_1_ = 4;
      v172 = v49;
    }
    v170 = v74;
    v43 = v73;
    v30 = v73;
  }
  v162 = ((v43 as u64) >> 8) as [u8; 7];
  v14 = v43 as u8;
  v165._0_3_ = ((v170 as u64) >> 0x28) as [u8; 3];
  v164 = ((v170 as u64) >> 8) as u32;
  v163 = SUB81(v170,0);
  v19._0_3_ = ((v28 as u64) >> 0x28) as [u8; 3];
  v166 = ((v28 as u64) >> 8) as u32;
  v165._3_1_ = SUB81(v28,0);
  v168 = ((v172 as u64) >> 0x28) as [u8; 3];
  v167 = ((v172 as u64) >> 8) as u32;
  v19._3_1_ = SUB81(v172,0);
  v169 = CONCAT71(v169._1_7_,v12 as u8);
  v171 = v58;
  if __RNvMsi_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView9user_edit(a0,&mut v12,1,0,v51) == 0 {
    /* kuna: unstructured goto to label_10262eb50 */ panic!("kuna: unstructured goto to label_10262eb50");
  }
  v131 = &mut v28 as *mut *mut *mut *mut u64;
  v21 = &mut v29;
  v58 = &mut a0[0x406];
  v18 = (v18 as u64 & 0xffffffffffffff00) as *mut [u8; 16];
  v12._1_7_ = ((&mut v21 as u64) >> 8) as [u8; 7];
  v12._0_1_ = &mut v21 as u8;
  v162 = ((v58 as u64) >> 8) as [u8; 7];
  v14 = v58 as u8;
  v165._0_3_ = ((&mut v18 as u64) >> 0x28) as [u8; 3];
  v164 = ((&mut v18 as u64) >> 8) as u32;
  v163 = 0;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v51,v58,0x107e32801,0xf,&mut v12,0x1096321a0);
  if v18 as u64 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096306a8);
  }
  v6._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v51,*(&mut a2[1] as *mut u32),*((a2 as i64 + 0xc) as *mut u32));
  v41 = SUB168(v6._0_16_,8);
  v58 = SUB168(v6._0_16_,0);
  v43 = 0x107e30e4c as *mut *mut *mut *mut u64;
  v34 = (*((v63 + 0x107e30e4c) as *mut u8) as u64) as *mut *mut u64;
  v47 = (v34 as i64 * 4 + 0x10262ea84) as *mut [u8; 16];
  v44 = v43;
  v59 = &mut Stackfffffffffffffff0 as *mut *mut *mut *mut u64;
  match v47 as u64 {
    0x10262ea84 => {
      v58 = a1;
      v41 = v51;
      /* kuna: unstructured goto to label_10262ea8c */ panic!("kuna: unstructured goto to label_10262ea8c");
      /* kuna: C switch fall-through has no match form; the next arm's body is not duplicated */
    }
    0x10262eac8 => {
// label_10262eac8:
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView11compact_now(v58,v41);
    }
    0x10262ea8c => {
// label_10262ea8c:
      __RINvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB6_6Window5deferNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtBY_10ThreadView22confirm_mention_pickers3_0EBY_(v58,v41);
    }
    0x10262eaa0 => {
      /* kuna: unstructured goto to label_10262eaa0 */ panic!("kuna: unstructured goto to label_10262eaa0");
    }
    0x10262eab0 => {
      __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView22create_empty_subthread(a0,a2);
    }
    0x10262eac0 => {
      v58 = a0;
      v41 = a2;
      /* kuna: unstructured goto to label_10262eac8 */ panic!("kuna: unstructured goto to label_10262eac8");
      /* kuna: C switch fall-through has no match form; the next arm's body is not duplicated */
    }
    0x10262ed34 => {
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView31handle_toggle_thinking_selector(a0,a1,v51);
    }
    0x10262ead0 => {
      v12._1_7_ = 0;
      v12._0_1_ = 7;
      /* kuna: unstructured goto to label_10262eb44 */ panic!("kuna: unstructured goto to label_10262eb44");
    }
    0x10262eadc => {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v12 as u64 | 8,&mut a0[0x52]);
      v12._1_7_ = 0;
      v12._0_1_ = 8;
      /* kuna: unstructured goto to label_10262eb44 */ panic!("kuna: unstructured goto to label_10262eb44");
    }
    0x10262eaf8 => {
      v43 = &mut v30 as *mut *mut *mut *mut u64;
      v58 = &mut a0[0x52];
      /* kuna: unstructured goto to label_10262eb04 */ panic!("kuna: unstructured goto to label_10262eb04");
    }
    0x10262eb0c => {
      /* kuna: unstructured goto to label_10262eb0c */ panic!("kuna: unstructured goto to label_10262eb0c");
    }
    0x10262eb14 => {
      v58 = a0;
      /* kuna: unstructured goto to label_10262eb18 */ panic!("kuna: unstructured goto to label_10262eb18");
    }
    0x10262eb18 => {
// label_10262eb18:
      v41 = a1;
// label_10262eb1c:
// label_10262eb20:
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView28handle_toggle_model_selector(v58,v41);
    }
    0x10262eb1c => {
      /* kuna: unstructured goto to label_10262eb1c */ panic!("kuna: unstructured goto to label_10262eb1c");
    }
    0x10262eb20 => {
      /* kuna: unstructured goto to label_10262eb20 */ panic!("kuna: unstructured goto to label_10262eb20");
    }
    0x10262eb28 => {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v30,&mut a0[0x52]);
      v6._0_16_ = dat_107e30ac0;
      /* kuna: unstructured goto to label_10262eb40 */ panic!("kuna: unstructured goto to label_10262eb40");
    }
    0x10262eb6c => {
      /* kuna: unstructured goto to label_10262eb6c */ panic!("kuna: unstructured goto to label_10262eb6c");
    }
    0x10262eb90 => {
      /* kuna: unstructured goto to label_10262eb90 */ panic!("kuna: unstructured goto to label_10262eb90");
    }
    0x10262ebac => {
      /* kuna: unstructured goto to label_10262ebac */ panic!("kuna: unstructured goto to label_10262ebac");
    }
    0x10262ebbc => {
      /* kuna: unstructured goto to label_10262ebbc */ panic!("kuna: unstructured goto to label_10262ebbc");
    }
    0x10262ebd4 => {
      /* kuna: unstructured goto to label_10262ebd4 */ panic!("kuna: unstructured goto to label_10262ebd4");
    }
    0x10262ec00 => {
      /* kuna: unstructured goto to label_10262ec00 */ panic!("kuna: unstructured goto to label_10262ec00");
    }
    0x10262ec04 => {
      /* kuna: unstructured goto to label_10262ec04 */ panic!("kuna: unstructured goto to label_10262ec04");
    }
    0x10262ec08 => {
      /* kuna: unstructured goto to label_10262ec08 */ panic!("kuna: unstructured goto to label_10262ec08");
    }
    0x10262ec0c => {
      /* kuna: unstructured goto to label_10262ec0c */ panic!("kuna: unstructured goto to label_10262ec0c");
    }
    0x10262ec10 => {
      /* kuna: unstructured goto to label_10262ec10 */ panic!("kuna: unstructured goto to label_10262ec10");
    }
    0x10262ec14 => {
      /* kuna: unstructured goto to label_10262ec14 */ panic!("kuna: unstructured goto to label_10262ec14");
    }
    0x10262ec18 => {
      /* kuna: unstructured goto to label_10262ec18 */ panic!("kuna: unstructured goto to label_10262ec18");
    }
    0x10262ec1c => {
      /* kuna: unstructured goto to label_10262ec1c */ panic!("kuna: unstructured goto to label_10262ec1c");
    }
    0x10262ec20 => {
      /* kuna: unstructured goto to label_10262ec20 */ panic!("kuna: unstructured goto to label_10262ec20");
    }
    0x10262ec24 => {
      /* kuna: unstructured goto to label_10262ec24 */ panic!("kuna: unstructured goto to label_10262ec24");
    }
    0x10262ec28 => {
      /* kuna: unstructured goto to label_10262ec28 */ panic!("kuna: unstructured goto to label_10262ec28");
    }
    0x10262ec34 => {
      /* kuna: unstructured goto to label_10262ec34 */ panic!("kuna: unstructured goto to label_10262ec34");
    }
    0x10262ec38 => {
      /* kuna: unstructured goto to label_10262ec38 */ panic!("kuna: unstructured goto to label_10262ec38");
    }
    0x10262ec3c => {
      /* kuna: unstructured goto to label_10262ec3c */ panic!("kuna: unstructured goto to label_10262ec3c");
    }
    0x10262ec40 => {
      /* kuna: unstructured goto to label_10262ec40 */ panic!("kuna: unstructured goto to label_10262ec40");
    }
    0x10262ec44 => {
      /* kuna: unstructured goto to label_10262ec44 */ panic!("kuna: unstructured goto to label_10262ec44");
    }
    0x10262ec4c => {
      /* kuna: unstructured goto to label_10262ec4c */ panic!("kuna: unstructured goto to label_10262ec4c");
    }
    0x10262ec50 => {
      /* kuna: unstructured goto to label_10262ec50 */ panic!("kuna: unstructured goto to label_10262ec50");
    }
    0x10262ec54 => {
      /* kuna: unstructured goto to label_10262ec54 */ panic!("kuna: unstructured goto to label_10262ec54");
    }
    0x10262ec58 => {
      /* kuna: unstructured goto to label_10262ec58 */ panic!("kuna: unstructured goto to label_10262ec58");
    }
    0x10262ec5c => {
      /* kuna: unstructured goto to label_10262ec5c */ panic!("kuna: unstructured goto to label_10262ec5c");
    }
    0x10262ec60 => {
      /* kuna: unstructured goto to label_10262ec60 */ panic!("kuna: unstructured goto to label_10262ec60");
    }
    0x10262ec68 => {
      /* kuna: unstructured goto to label_10262ec68 */ panic!("kuna: unstructured goto to label_10262ec68");
    }
    0x10262ec80 => {
      /* kuna: unstructured goto to label_10262ec80 */ panic!("kuna: unstructured goto to label_10262ec80");
    }
    0x10262ec84 => {
      /* kuna: unstructured goto to label_10262ec84 */ panic!("kuna: unstructured goto to label_10262ec84");
    }
    0x10262ecc4 => {
      /* kuna: unstructured goto to label_10262ecc4 */ panic!("kuna: unstructured goto to label_10262ecc4");
    }
    0x10262ed24 => {
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView12soft_compact(a0,a2);
    }
    0x10262ed50 => {
      /* kuna: unstructured goto to label_10262ed50 */ panic!("kuna: unstructured goto to label_10262ed50");
    }
    0x10262ed84 => {
      v27._8_8_ = a0 as u64;
      v66 = a2;
      /* kuna: unstructured goto to label_10262ed88 */ panic!("kuna: unstructured goto to label_10262ed88");
    }
    0x10262ed88 => {
      /* kuna: unstructured goto to label_10262ed88 */ panic!("kuna: unstructured goto to label_10262ed88");
    }
    0x10262eda4 => {
      /* kuna: unstructured goto to label_10262eda4 */ panic!("kuna: unstructured goto to label_10262eda4");
    }
    _ => {
// label_10262eb04:
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v43,v58);
      v43 = 0x106fe7000 as *mut *mut *mut *mut u64;
// label_10262eb0c:
      v6._0_16_ = *(&mut v43[2] as *mut [u8; 16]);
// label_10262eb40:
      v162 = SUB167(v6._0_16_,9);
      v14 = SUB161(v6._0_16_,8);
      v12._1_7_ = SUB167(v6._0_16_,1);
      v12._0_1_ = SUB161(v6._0_16_,0);
// label_10262eb44:
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a2,&mut v12);
    }
    
  }
// label_10262eb50:
  if v52 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v52,1);
  }
// label_10262eb64:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(&mut v56[9]);
// label_10262eb6c:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(&mut v56[0x2c]);
// label_10262eb74:
  if 2 <= v11 { // branch-flip
    v39 = &mut v11;
// label_10262eba0:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker12MentionMatchECs8IpwkmZUuEM_11thread_view(v39);
  }
  else if v105 != 0 {
    v41 = (v105 << 3) as *mut *mut *mut *mut u64;
    v58 = v106;
// label_10262eb90:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v41,8);
  }
// label_10262eba4:
  v43 = (v24 as u64) as *mut *mut *mut *mut u64;
  v33 = v24 == 0xfe;
// label_10262ebac:
  if !(v33 as bool) {
    v34 = (*(*v25 as *mut *mut *mut u64) as i64 + -1) as *mut *mut u64;
    v33 = v34 == core::ptr::null_mut__;
    v47 = v25;
// label_10262ebbc:
    *(*v47 as *mut *mut *mut u64) = v34;
    if v33 as bool {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v25);
      v43 = (v24 as u64) as *mut *mut *mut *mut u64;
    }
// label_10262ebd4:
    v42 = v43 as u32;
    if (v42 != 0xff && (4 <= v42)) {
      if v42 != 4 { // branch-flip
// label_10262ec14:
        v41 = CONCAT71(v77,v76) as *mut *mut *mut *mut u64;
        v43 = v26;
// label_10262ec18:
        v43 = v43[4] as *mut *mut *mut *mut u64;
// label_10262ec1c:
        v58 = CONCAT71(v80,v79) as *mut *mut *mut *mut u64;
// label_10262ec20:
        (*(v43 as *mut *const ()))(v58,v41);
      }
      else {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v26);
        if v26 != core::ptr::null_mut__ {
          v58 = CONCAT71(v77,v76) as *mut *mut *mut *mut u64;
          v43 = v26;
// label_10262ec00:
          v43 = (v43 as i64 * 5) as *mut *mut *mut *mut u64;
// label_10262ec04:
          v41 = ((v43 as i64) << 5) as *mut *mut *mut *mut u64;
// label_10262ec08:
// label_10262ec0c:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v41);
// label_10262ec10:
        }
      }
    }
  }
// label_10262ec24:
  a0 = v65._8_8_ as *mut *mut *mut *mut u64;
// label_10262ec28:
  if a0 != core::ptr::null_mut__ {
    v58 = v65._0_8_ as *mut *mut *mut *mut u64;
    loop {
      a2 = v58;
// label_10262ec34:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker12MentionMatchECs8IpwkmZUuEM_11thread_view(v58);
// label_10262ec38:
      a2 = &mut a2[0x1a];
// label_10262ec3c:
      a0 = (a0 as i64 + -1) as *mut *mut *mut *mut u64;
      v33 = a0 == core::ptr::null_mut__;
// label_10262ec40:
      v58 = a2;
      if !(!(v33 as bool)) {
        break;
      }
    }
  }
// label_10262ec44:
  v43 = v64;
  if v64 != core::ptr::null_mut__ {
// label_10262ec4c:
    v58 = v65._0_8_ as *mut *mut *mut *mut u64;
    /* kuna: unstructured goto to label_10262ec50 */ panic!("kuna: unstructured goto to label_10262ec50");
  }
// label_10262ec60:
  a0 = v66;
  if v66 != core::ptr::null_mut__ {
// label_10262ec68:
    a2 = (v27._8_8_ + 0x28) as *mut *mut *mut *mut u64;
    a1 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    /* kuna: unstructured goto to label_10262ec84 */ panic!("kuna: unstructured goto to label_10262ec84");
  }
// label_10262ecd0:
  if v27._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,v27._0_8_ * 0x68,8);
  }
  if v23 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v23,1);
  return;
// label_10262ec50:
  v47 = 0xd0 as *mut [u8; 16];
  /* kuna: unstructured goto to label_10262ec54 */ panic!("kuna: unstructured goto to label_10262ec54");
// label_10262ec54:
  v41 = (v43 as i64 * v47 as i64) as *mut *mut *mut *mut u64;
  /* kuna: unstructured goto to label_10262ec58 */ panic!("kuna: unstructured goto to label_10262ec58");
// label_10262ec58:
  /* kuna: unstructured goto to label_10262ec5c */ panic!("kuna: unstructured goto to label_10262ec5c");
// label_10262ec5c:
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v41);
  /* kuna: unstructured goto to label_10262ec60 */ panic!("kuna: unstructured goto to label_10262ec60");
// label_10262ec84:
  loop {
    if (*(&mut a2[-2] as *mut i16) == 1 && (0x19 <= *(&mut a2[-1] as *mut u8))) {
      v34 = **a2;
      **a2 = (a1 as i64 + v34 as i64) as *mut *mut u64;
      LORelease();
      if v34 == 0x1 as *mut *mut u64 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a2);
      }
    }
    v41 = a2[-5] as *mut *mut *mut *mut u64;
    if v41 != core::ptr::null_mut__ {
      v58 = a2[-4] as *mut *mut *mut *mut u64;
// label_10262ecc4:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v41,1);
    }
    a2 = &mut a2[0xd];
    a0 = (a0 as i64 + -1) as *mut *mut *mut *mut u64;
    v33 = a0 == core::ptr::null_mut__;
// label_10262ec80:
    if !(!(v33 as bool)) {
      break;
    }
  }
  /* kuna: unstructured goto to label_10262ecd0 */ panic!("kuna: unstructured goto to label_10262ecd0");
// label_10262ed88:
  v67 = 0x10262ea68 as *mut *mut *mut u64;
  v59 = &mut v23 as *mut *mut *mut *mut u64;
  v36 = v31 as *mut u8;
  v44 = 0x290a as *mut *mut *mut *mut u64;
  a2 = v43;
  a0 = v41;
  a1 = v58;
  v23 = &mut Stackfffffffffffffff0 as *mut *mut *mut *mut u64;
// label_10262eda4:
  if *((v58 as i64 + v44 as i64) as *mut u8) & 1 != 0 { // branch-flip
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(&mut v36[0x13],0x107e454d6,0x36,0x109637858);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v36,0x107e4550c,0x11);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v40 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v40 = 1;
    v40[1] = 1;
    *(&mut v59[-0xc] as *mut [u8; 16]) = *v36;
    v59[-10] = *(v36[1] as *mut *mut *mut *mut u64);
    v46 = *(v36[0x1f] as *mut i64);
    if v46 == *(v36[0x1e] as *mut i64) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v36[0x1e]);
    }
    v45 = (*(&mut v36[0x1e][8] as *mut i64) + v46 * 0x28) as *mut u64;
    v62 = v59[-0xb];
    *v45 = v59[-0xc] as u64;
    v45[1] = v62 as u64;
    v45[2] = v59[-10] as u64;
    v45[3] = v40 as u64;
    v45[4] = 0x109643898;
    *(v36[0x1f] as *mut i64) = v46 + 1;
    memcpy(v36,&mut v36[0x13],0x130);
    v36[0x12][8] = 0;
  }
  else {
    v56 = a1;
    if *a1 == 0x2 as *mut *mut *mut u64 && a1[1] == core::ptr::null_mut__ {
      if a1[0x2c] == 0x2 as *mut *mut *mut u64 && a1[0x2d] == core::ptr::null_mut__ {
        *a2 = 0x2 as *mut *mut *mut u64;
        a2[1] = core::ptr::null_mut__;
        return;
      }
      v56 = &mut a1[0x2c];
    }
    __RNvXs0_Cs5yj3heXl1W2_12delta_commonNtB5_11ErrorReportNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36[0x13],v56);
    v36 = &mut v36[0x13];
  }
  __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19with_thread_context(a2,a1,v36,a0);
  return;
}