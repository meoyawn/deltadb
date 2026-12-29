// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1052195ec; symbol: __RNvMsA_Csd3o7nXBhynO_6threadNtB5_10ThreadData20delete_offset_ranges

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsA_Csd3o7nXBhynO_6threadNtB5_10ThreadData20delete_offset_ranges(mut a0: i64, mut a1: i64, mut a2: i64, mut a3: u64) // return-dupe
{
  let mut v1: *mut [u8; 16]; // x28
  let mut v2: u32; // w9
  let mut v3: *mut u64; // tmp
  let mut v4: u32; // s0 | w11
  let mut v5: [u8; 16]; // q0 | q1 | ram 0x1098ad090 | stack - 0x1907 | stack - 0x1920 | stack - 0x1e40
  let mut v6: [u8; 16]; // q0 | stack - 0x1907 | x1:x0
  let mut v7: [u8; 16]; // q0 | q1 | stack - 0x1907
  let mut v8: [u8; 16]; // q0 | q2 | stack - 0x1907
  let mut v9: [u8; 9]; // tmp
  let mut v10: [u8; 16]; // stack - 0x1558
  let mut v11: i64; // stack - 0x1e00 | x8
  let mut v12: [u8; 16]; // q0 | stack - 0x1538 | stack - 0x1540 | stack - 0x1560 | stack - 0x1720 | stack - 0x1930 | stack - 0x1950 | stack - 0x1df8 | w8 | x10 | x22 | x23 | x24 | x25 | x26 | x8 | x9
  let mut v13: *mut i64; // stack - 0x192f | stack - 0x1930 | w8 | w9
  let mut v14: *mut i64; // d0 | stack - 0x1b10 | x1
  let mut v15: *mut i64; // stack - 0x1dd8 | stack - 0x1de0 | stack - 0x1de8 | x8 | x9
  let mut v16: *mut u8; // stack - 0x19f0 | x8
  let mut v17: [u8; 16]; // stack - 0x1ca8
  let mut v18: *mut *mut i64; // stack - 0x1708 | stack - 0x1710 | x12 | x8 | x9
  let mut v19: u8; // stack - 0x1c98 | stack - 0x1dd0 | w8
  let mut v20: *mut i64; // stack - 0x1dd8 | stack - 0x1de0 | stack - 0x1de8 | x8 | x9
  let mut v21: *mut i64; // stack - 0x1dd8 | stack - 0x1de0 | stack - 0x1de8 | x8 | x9
  let mut v22: i64; // stack - 0x1d50 | stack - 0x1e18 | x8
  let mut v23: i64; // stack - 0x1d38 | x22
  let mut v24: i64; // stack - 0x1d20 | x22
  let mut v25: i64; // stack - 0x1d08 | x22
  let mut v26: i64; // stack - 0x1cf0 | x22
  let mut v27: i64; // stack - 0x1cd8 | x22
  let mut v28: i64; // stack - 0x1cc0 | x22
  let mut v29: [u8; 16]; // q0 | q1 | ram 0x1098ad080 | stack - 0x1540 | stack - 0x1930 | stack - 0x1950 | stack - 0x1e30 | stack - 0x1e48 | x11 | x22 | x8 | x9
  let mut v30: [u8; 16]; // q0 | q1 | q4 | ram 0x1098ad080 | stack - 0x1540 | stack - 0x1560 | stack - 0x1930 | stack - 0x1e30 | x26 | x27 | x8
  let mut v31: [u8; 8]; // stack - 0x1450 | w8
  let mut v32: [*mut i64; 2]; // stack - 0x14e0 | x8
  let mut v33: [*mut i64; 2]; // stack - 0x13f0 | x8
  let mut v34: i64; // stack - 0x1748 | stack - 0x1e48 | x8
  let mut v35: i64; // stack - 0x1730 | x0
  let mut v36: *mut i64; // stack - 0x1728 | x8
  let mut v37: [u8; 21]; // stack - 0x1575
  let mut v38: bool; // cy | tmpcy | tmpzr | w23 | w27 | w8 | zr
  let mut v39: *mut u8; // stack - 0x1740 | stack - 0x1cb8 | stack - 0x1cd0 | stack - 0x1ce8 | stack - 0x1d00 | stack - 0x1d18 | stack - 0x1d30 | stack - 0x1d48 | stack - 0x1e10 | x0 | x21 | x26 | x27 | x28 | x8 | x9
  let mut v40: *mut *mut i64; // x0 | x20
  let mut v41: *mut i64; // stack - 0x1530 | stack - 0x1538 | stack - 0x1e40 | stack - 0x1e60 | x0 | x11 | x12 | x19 | x20 | x21 | x23 | x8 | x9
  let mut v42: u32; // w8
  let mut v43: u64; // stack - 0x1e10 | x1 | x10 | x11 | x12 | x15 | x8 | x9
  let mut v44: i64; // d0 | stack - 0x1920 | x0 | x1 | x10 | x11 | x12 | x13 | x16 | x20 | x21 | x28 | x8 | x9
  let mut v45: *mut i64; // stack - 0x1530 | stack - 0x1538 | stack - 0x1928 | stack - 0x1e18 | x0 | x10 | x11 | x19 | x21 | x8 | x9
  let mut v46: u64; // x10 | x12 | x8
  let mut v47: *mut i64; // stack - 0x1e18 | stack - 0x1e40 | stack - 0x1e60 | x0 | x10 | x19 | x20 | x21 | x23 | x8 | x9
  let mut v48: u8; // b8 | d8 | h8 | s8 | w9
  let mut v49: *mut u64; // x9
  let mut v50: u64; // stack - 0x1560 | stack - 0x1df0 | x10 | x11 | x13 | x21 | x22 | x26 | x8 | x9
  let mut v51: i64; // d0 | stack - 0x1528 | stack - 0x1538 | stack - 0x1700 | stack - 0x1938 | stack - 0x98 | tmp_ldxn | x0 | x10 | x11 | x12 | x13 | x14 | x21 | x22 | x23 | x25 | x8 | x9
  let mut v52: u64; // x10 | x12
  let mut v53: u64; // x10 | x11 | x15 | x27 | x9
  let mut v54: *mut i64; // x12 | x22 | x27
  let mut v55: *mut i64; // x13 | x19 | x23 | x27 | x9
  let mut v56: *mut i64; // stack - 0x1530 | x20 | x23 | x27
  let mut v57: *mut u64; // x26
  let mut v58: *mut u64; // x25 | x26 | x27 | x9
  let mut v59: *mut u8; // x27 | x8
  let mut v60: *mut u8; // stack - 0x1740 | x21 | x27 | x8
  let mut v61: u64; // d0 | d1 | q0 | stack - 0x1538 | stack - 0x18e0 | stack - 0x1e30 | stack - 0x1e58 | x2 | x22 | x23 | x8
  let mut v62: u64; // d0 | q1 | stack - 0x1540 | stack - 0x18d0 | x26
  let mut v63: u64; // d0 | d2 | stack - 0x1538 | stack - 0x18c1 | x24 | x25
  let mut v64: u64; // d0 | q2 | stack - 0x1930
  let mut v65: u64; // d0 | d1 | d3 | stack - 0x1920
  let mut v66: u64; // d0 | q3 | stack - 0x1910
  let mut v67: i64; // d0 | stack - 0x1538 | stack - 0x1548 | x12 | x13 | x22 | x24 | x25
  let mut v68: i64; // d0
  let mut v69: u8; // h0 | stack - 0x1710 | stack - 0x1930 | w8 | w9
  let mut v70: u8; // s0
  let mut v71: u8; // s0
  let mut v72: u64; // q0 | stack - 0x18e8
  let mut v73: u64; // q0 | q1 | stack - 0x18d8
  let mut v74: u64; // q0 | stack - 0x18c8
  let mut v75: u64; // q0 | stack - 0x18b9
  let mut v76: u64; // q0 | stack - 0x1928
  let mut v77: u64; // q0 | q1 | stack - 0x1918
  let mut v78: u64; // d0 | d9 | stack - 0x1540 | stack - 0x1558 | stack - 0x18f0 | stack - 0x1948 | stack - 0x1aa1 | stack - 0x1e48 | x11 | x24 | x25 | x26 | x8
  let mut v79: u8; // h9
  let mut v80: u8; // s9
  let mut v81: u8; // s9
  let mut v82: u8; // d9
  let mut v83: u8; // d9
  let mut v84: u8; // d9
  let mut v85: u8; // d9
  let mut v86: [u8; 16]; // q0 | q1 | ram 0x1098ad080 | stack - 0x1900 | stack - 0x1930 | stack - 0x1e30 | x1:x0
  let mut v87: i64; // stack - 0x1540 | stack - 0x1df8 | x10 | x8 | x9
  let mut v88: u64; // stack - 0x1df0 | x11 | x13 | x8 | x9
  let mut v89: u64; // d0 | stack - 0x1c97 | stack - 0x1dcf
  let mut v90: u64; // q0 | stack - 0x1c8f | stack - 0x1dc7
  let mut v91: u64; // d0 | stack - 0x1c87 | stack - 0x1dbf
  let mut v92: u64; // q0 | stack - 0x1c7f | stack - 0x1db7
  let mut v93: u64; // d0 | stack - 0x1c77 | stack - 0x1daf
  let mut v94: u64; // q0 | stack - 0x1c6f | stack - 0x1da7
  let mut v95: [u8; 16]; // q0 | stack - 0x1c67 | stack - 0x1d9f
  let mut v96: u64; // d0 | stack - 0x1c57 | stack - 0x1d8f
  let mut v97: u64; // q0 | stack - 0x1c4f | stack - 0x1d87
  let mut v98: u64; // d0 | stack - 0x1c47 | stack - 0x1d7f
  let mut v99: u64; // q0 | stack - 0x1c3f | stack - 0x1d77
  let mut v100: u64; // d0 | stack - 0x1c37 | stack - 0x1d6f
  let mut v101: [u8; 7]; // stack - 0x1c2f | stack - 0x1d67
  let mut v102: u8; // stack - 0x1c28 | stack - 0x1d60
  let mut v103: [u8; 7]; // stack - 0x1c27 | stack - 0x1d5f
  let mut v104: u64; // q0 | stack - 0x1c20 | stack - 0x1d58
  let mut v105: *mut u8; // stack - 0x1d48 | stack - 0x1e10 | x28 | x9
  let mut v106: i64; // stack - 0x1d40 | x8
  let mut v107: *mut u8; // stack - 0x1d30 | x21 | x27
  let mut v108: i64; // stack - 0x1d28 | x8
  let mut v109: *mut u8; // stack - 0x1d18 | x21 | x27
  let mut v110: i64; // stack - 0x1d10 | x8
  let mut v111: *mut u8; // stack - 0x1d00 | x21 | x27
  let mut v112: i64; // stack - 0x1cf8 | x8
  let mut v113: *mut u8; // stack - 0x1ce8 | x21 | x27
  let mut v114: i64; // stack - 0x1ce0 | x8
  let mut v115: *mut u8; // stack - 0x1cd0 | x21 | x27
  let mut v116: i64; // stack - 0x1cc8 | x8
  let mut v117: *mut u8; // stack - 0x1cb8 | x21 | x26
  let mut v118: i64; // stack - 0x1cb0 | x8
  let mut v119: u8; // stack - 0x1c98 | w8
  let mut v120: u64; // d0 | stack - 0x1c97
  let mut v121: u64; // q0 | stack - 0x1c8f
  let mut v122: u64; // d0 | stack - 0x1c87
  let mut v123: u64; // q0 | stack - 0x1c7f
  let mut v124: u64; // d0 | stack - 0x1c77
  let mut v125: u64; // q0 | stack - 0x1c6f
  let mut v126: [u8; 16]; // q0 | stack - 0x1c67
  let mut v127: u64; // d0 | stack - 0x1c57
  let mut v128: u64; // q0 | stack - 0x1c4f
  let mut v129: u64; // d0 | stack - 0x1c47
  let mut v130: u64; // q0 | stack - 0x1c3f
  let mut v131: u64; // d0 | stack - 0x1c37
  let mut v132: [u8; 7]; // stack - 0x1c2f
  let mut v133: u8; // stack - 0x1c28
  let mut v134: [u8; 7]; // stack - 0x1c27
  let mut v135: u64; // q0 | stack - 0x1c20
  let mut v136: u64; // q0 | stack - 0x1b08
  let mut v137: u64; // d0 | d1 | stack - 0x1b00
  let mut v138: u64; // q0 | q1 | stack - 0x1af8
  let mut v139: u64; // d0 | stack - 0x1af0
  let mut v140: u64; // q0 | stack - 0x1ae8
  let mut v141: [u8; 16]; // q0 | q1 | stack - 0x1ae0
  let mut v142: u64; // d0 | stack - 0x1ad0
  let mut v143: u64; // q0 | stack - 0x1ac8
  let mut v144: u64; // d0 | d1 | stack - 0x1ac0
  let mut v145: u64; // q0 | q1 | stack - 0x1ab8
  let mut v146: u64; // d0 | stack - 0x1ab0
  let mut v147: [u8; 7]; // stack - 0x1aa8
  let mut v148: u8; // stack - 0x1aa1
  let mut v149: [u8; 7]; // stack - 0x1aa0
  let mut v150: u64; // q0 | stack - 0x1a99
  let mut v151: *mut *mut i64; // stack - 0x19e8 | x9
  let mut v152: i64; // stack - 0x1978 | x8
  let mut v153: [u8; 16]; // q0 | q1 | ram 0x1098ad090 | stack - 0x1920 | stack - 0x1940 | stack - 0x1e40 | x23
  let mut v154: u8; // stack - 0x1928 | w8
  let mut v155: [u8; 7]; // stack - 0x1927
  let mut v156: u8; // stack - 0x1920
  let mut v157: [u8; 7]; // stack - 0x191f
  let mut v158: u32; // stack - 0x1918
  let mut v159: u32; // stack - 0x1914
  let mut v160: u8; // stack - 0x1910
  let mut v161: [u8; 7]; // stack - 0x190f
  let mut v162: u8; // stack - 0x1908
  let mut v163: [u8; 7]; // stack - 0x1907
  let mut v164: u8; // stack - 0x1900
  let mut v165: u64; // q0 | stack - 0x18ff
  let mut v166: [u8; 7]; // stack - 0x18f7
  let mut v167: u8; // stack - 0x18f0
  let mut v168: [u8; 7]; // stack - 0x18ef
  let mut v169: u8; // stack - 0x18e8
  let mut v170: [u8; 7]; // stack - 0x18e7
  let mut v171: u8; // stack - 0x18e0
  let mut v172: [u8; 7]; // stack - 0x18df
  let mut v173: u8; // stack - 0x18d8
  let mut v174: [u8; 7]; // stack - 0x18d7
  let mut v175: u8; // stack - 0x18d0
  let mut v176: [u8; 7]; // stack - 0x18cf
  let mut v177: u8; // stack - 0x18c8
  let mut v178: [u8; 6]; // stack - 0x18c7
  let mut v179: u8; // stack - 0x18c1
  let mut v180: u8; // stack - 0x18c0
  let mut v181: [u8; 6]; // stack - 0x18bf
  let mut v182: u8; // stack - 0x18b9
  let mut v183: u8; // stack - 0x18b8
  let mut v184: [u8; 6]; // stack - 0x18b7
  let mut v185: u8; // stack - 0x18b1
  let mut v186: u64; // q0 | stack - 0x18b0
  let mut v187: *mut u8; // stack - 0x1740 | x21 | x27 | x8
  let mut v188: i64; // stack - 0x1738 | x8
  let mut v189: i64; // stack - 0x1538 | stack - 0x1540 | stack - 0x1720 | x24
  let mut v190: i64; // stack - 0x1718 | x20
  let mut v191: *mut *mut i64; // stack - 0x1708 | stack - 0x1710 | x0 | x13 | x9
  let mut v192: u8; // stack - 0x1700 | stack - 0x1928 | w8
  let mut v193: [u8; 7]; // stack - 0x16ff | stack - 0x1927
  let mut v194: u8; // stack - 0x16f8 | stack - 0x1920
  let mut v195: u64; // q0 | stack - 0x16f7
  let mut v196: u64; // d0 | stack - 0x16ef
  let mut v197: u64; // q0 | stack - 0x16d7 | stack - 0x18ff
  let mut v198: u8; // stack - 0x1690 | stack - 0x18b8
  let mut v199: [u8; 7]; // stack - 0x168f
  let mut v200: u64; // q0 | stack - 0x1688 | stack - 0x18b0
  let mut v201: [u8; 16]; // q0 | q1 | ram 0x1098ad090 | stack - 0x1550 | stack - 0x1920 | stack - 0x1e40 | x22
  let mut v202: *mut i64; // stack - 0x1530 | stack - 0x1728 | x11 | x20 | x21 | x8 | x9
  let mut v203: i64; // stack - 0x1420 | stack - 0x1528 | stack - 0x1e08 | stack - 0x98 | x0 | x20 | x23 | x25 | x8 | x9
  let mut v204: u64; // stack - 0x1418 | stack - 0x1520 | x19 | x3
  let mut v205: *mut *mut i64; // stack - 0x1518 | x8
  let mut v206: *mut *mut i64; // stack - 0x1510 | x22 | x8
  let mut v207: u8; // stack - 0x14f8 | w8
  let mut v208: u8; // stack - 0x14d0 | w8
  let mut v209: u8; // stack - 0x14c8 | w8
  let mut v210: [u8; 7]; // stack - 0x14c7
  let mut v211: u64; // stack - 0x14c0
  let mut v212: u64; // stack - 0x14b8
  let mut v213: u64; // stack - 0x14b0
  let mut v214: u64; // stack - 0x14a0 | x8
  let mut v215: u64; // stack - 0x1448
  let mut v216: u64; // stack - 0x1428 | x8
  let mut v217: i64; // stack - 0x1420 | stack - 0x1528 | stack - 0x1e08 | x0 | x20 | x23 | x8
  let mut v218: u64; // stack - 0x1418 | stack - 0x1520 | x19 | x3
  let mut v219: *mut *mut i64; // stack - 0x1410 | x8
  let mut v220: *mut *mut i64; // stack - 0x1408 | w8 | x9
  let mut v221: *mut *mut i64; // stack - 0x1400 | x8
  let mut v222: u8; // stack - 0x13e0 | w8
  let mut v223: u8; // stack - 0x13d8 | w8
  let mut v224: [u8; 7]; // stack - 0x13d7
  let mut v225: u64; // stack - 0x13d0
  let mut v226: u64; // stack - 0x13c8
  let mut v227: u64; // stack - 0x13c0
  let mut v228: u64; // stack - 0x13b0 | x8
  let mut v229: u64; // stack - 0x1070
  let mut v230: u64; // stack - 0xaf0
  let mut v231: i64; // stack - 0x1538 | stack - 0x1540 | stack - 0x1720 | stack - 0xa0 | x24
  let mut v232: i64; // stack - 0x1528 | stack - 0x98 | x25
  let mut v233: i64; // stack - 0x90 | x8
  let mut v234: *mut *mut *mut i64; // stack - 0x88 | x21
  
  v229 = 0;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTjINtNtCs8Mbv00yxnRz_4core6option6OptionjEEEINtB2_18SpecFromIterNestedB11_INtNtNtNtB18_4iter8adapters6filter6FilterINtNtB2i_6copied6CopiedINtNtNtB18_5slice4iter4IterB11_EENCNvMsA_Csd3o7nXBhynO_6threadNtB3U_10ThreadData20delete_offset_ranges0EE9from_iterB3U_(&mut v11,a1,a1 + a2 * 0x18);
  if v88 == 0 {
// label_10521b308:
    if v11 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v11 * 0x18,8);
      return;
    }
    return;
  }
  v43 = v88 + 1;
  v58 = (v87 + 0x10) as *mut u64;
  loop {
    v43 -= 1;
    if v43 <= 1 {
      /* kuna: unstructured goto to label_1052196a0 */ panic!("kuna: unstructured goto to label_1052196a0");
    }
    if v58[-1] != 1 {
      break;
    }
    v49 = &mut v58[3];
    v50 = *v58;
    v3 = &mut v58[1];
    v58 = v49;
    if !(v50 <= *v3) {
      break;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090f1e4b,0x57,0x1098ad6f0);
// label_1052196a0:
  v15 = &mut v11;
  v21 = v15;
  v20 = v15;
  v39 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_13buffer_anchor12BufferAnchorEE4readCsd3o7nXBhynO_6thread(a0 + 0x210,a3) as *mut u8;
  if *v39 != 0xff {
    v86 = __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer14resolve_anchor(a0,v39,a3);
    v43 = SUB168(v86,8);
    if (SUB168(v86,0) == 1 && (v50 = v15[2], v50 != 0)) {
      v44 = v15[1];
      if v50 != 1 { // branch-flip
        v51 = 0;
        loop {
          v67 = (v50 >> 1) + v51;
          if *((v44 + v67 * 0x18) as *mut u64) <= v43 {
            v51 = v67;
          }
          v50 -= v50 >> 1;
          if !(1 < v50) {
            break;
          }
        }
      }
      else {
        v51 = 0;
      }
      if *((v44 + v51 * 0x18) as *mut u64) <= v43 {
        v51 += 1;
      }
      if (v51 != 0 && ((v44 = v44 + v51 * 0x18, *((v44 + -0x10) as *mut i64) != 1 || (v43 < *((v44 + -8) as *mut u64))))) {
        __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer11as_snapshot(v12,a0,a3);
        v44 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE5typedB1C_(a0 + 0x50,a3);
        v45 = *((v44 + 0x20) as *mut *mut i64);
        if *((v44 + 8) as *mut i64) != 0 { // branch-flip
          if v45 != core::ptr::null_mut__ {
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v13._0_1_ = b'\0';
          v45 = (v44 + 8) as *mut i64;
        }
        else {
          v13._0_1_ = 0x1;
          if v45 == core::ptr::null_mut__ {
            v13._0_1_ = 0x2;
          }
        }
        v158 = 0;
        v157 = ((v44 as u64) >> 8) as [u8; 7];
        v156 = v44 as u8;
        v13._1_7_ = 0;
        v155 = ((v45 as u64) >> 8) as [u8; 7];
        v154 = v45 as u8;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2D_(&mut v13);
        memcpy(&mut v14,&mut v13,0x120);
        v16 = v12;
        v151 = &mut v15;
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBa_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB1C_5BTreeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB2B_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB44_16transcript_index17TranscriptSummaryENtNtB1E_9allocator11RcAllocatorE4iter0ENCNvMsF_B2x_INtB2x_10OrderedMapB3p_B40_B4W_E4iter0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB78_8find_map5checkTRB3p_RB40_ETjB3p_EQNCNvMsA_B44_NtB44_10ThreadData20delete_offset_rangess4_0E0INtNtNtBc_3ops12control_flow11ControlFlowB8s_EEB44_(&mut v13,&mut v14,&mut v16);
        if v154 != 0xff { // branch-flip
          v18 = CONCAT71(v13._1_7_,v13 as u8) as *mut *mut i64;
          v199 = (CONCAT17(v185,CONCAT61(v184,v183)) >> 8) as [u8; 7];
          v198 = v183;
          v200 = v186;
          v195 = CONCAT17(v158 as u8,v157);
          v194 = v156;
          v193 = v155;
          v196 = CONCAT17(v160,CONCAT43(v159,v158._1_3_));
          v197 = v165;
          v192 = v154;
          v191 = v18;
          memcpy(&mut v13,&mut v14,0x130);
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_10filter_map9FilterMapIBO_INtNtNtBa_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB2a_5BTreeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB39_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB4C_16transcript_index17TranscriptSummaryENtNtB2c_9allocator11RcAllocatorE4iter0ENCNvMsF_B35_INtB35_10OrderedMapB3X_B4y_B5u_E4iter0ENCNvMsA_B4C_NtB4C_10ThreadData20delete_offset_rangess4_0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyTjB3X_EjNCB7I_s5_0E0EB8I_4foldTjB9w_ENCINvNvB8I_6max_by4foldBa0_INvB8G_7compareB9w_jEE0EB4C_(v17,&mut v13,&mut v18);
          v19 = v119;
          if v119 != 0xff {
            v96 = v127;
            v97 = v128;
            v98 = v129;
            v99 = v130;
            v100 = v131;
            v101 = v132;
            v103 = v134;
            v102 = v133;
            v104 = v135;
            v89 = v120;
            v90 = v121;
            v91 = v122;
            v92 = v123;
            v93 = v124;
            v94 = v125;
            v95._0_16_ = v126._0_16_;
          }
        }
        else {
          v19 = 0xff;
        }
        __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_13buffer_anchor12BufferAnchorEE3setCsd3o7nXBhynO_6thread(a0 + 0x210,&mut v19,a3);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v12);
      }
    }
  }
  v44 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE5typedB1C_(a0 + 0x50,a3);
  v45 = *((v44 + 0x20) as *mut *mut i64);
  if *((v44 + 8) as *mut i64) != 0 { // branch-flip
    if v45 != core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
    }
    v13._0_1_ = b'\0';
    v45 = (v44 + 8) as *mut i64;
  }
  else {
    v13._0_1_ = 0x1;
    if v45 == core::ptr::null_mut__ {
      v13._0_1_ = 0x2;
    }
  }
  v158 = 0;
  v157 = ((v44 as u64) >> 8) as [u8; 7];
  v156 = v44 as u8;
  v13._1_7_ = 0;
  v155 = ((v45 as u64) >> 8) as [u8; 7];
  v154 = v45 as u8;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2D_(&mut v13);
  memcpy(v12,&mut v13,0x120);
  v219 = &mut v20;
  v220 = &mut v15;
  v221 = &mut v21;
  v217 = a0;
  v218 = a3;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB2u_3map3MapINtNtNtB2w_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4o_5BTreeINtNtNtB15_6client3map15OrderedMapEntryB11_NtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB61_16transcript_index17TranscriptSummaryENtNtB4q_9allocator11RcAllocatorE4iter0ENCNvMsF_B5j_INtB5j_10OrderedMapB11_B5X_B6T_E4iter0ENCNvMsA_B61_NtB61_10ThreadData20delete_offset_rangess7_0EE9from_iterB61_(&mut v22,v12);
  if v106 != 0 {
    v58 = (&mut v13 as u64 | 1) as *mut u64;
    v39 = v105;
    loop {
      v69 = *v39;
      v142 = *(&mut v39[0x41] as *mut u64);
      v143 = *(&mut v39[0x49] as *mut u64);
      v144 = *(&mut v39[0x51] as *mut u64);
      v145 = *(&mut v39[0x59] as *mut u64);
      v146 = *(&mut v39[0x61] as *mut u64);
      v147 = *(&mut v39[0x69] as *mut u64) as [u8; 7];
      v78 = *(&mut v39[0x70] as *mut u64);
      v150 = *(&mut v39[0x78] as *mut u64);
      v149 = ((v78 as u64) >> 8) as [u8; 7];
      v148 = v78 as u8;
      v14 = *(&mut v39[1] as *mut *mut i64);
      v136 = *(&mut v39[9] as *mut u64);
      v137 = *(&mut v39[0x11] as *mut u64);
      v138 = *(&mut v39[0x19] as *mut u64);
      v139 = *(*(&mut v39[0x21] as *mut [u8; 16]) as *mut u64);
      v140 = *(&mut v39[0x29] as *mut u64);
      v86 = *(&mut v39[0x21] as *mut [u8; 16]);
      v141._0_16_ = *(&mut v39[0x31] as *mut [u8; 16]);
      if v69 == 0xff {
        break;
      }
      v58[8] = v142;
      v58[9] = v143;
      v58[10] = v144;
      v58[0xb] = v145;
      v58[0xc] = v146;
      v58[0xd] = CONCAT17(v148,v147);
      *((v58 as i64 + 0x6f) as *mut u64) = v78;
      *((v58 as i64 + 0x77) as *mut u64) = v150;
      *v58 = v14 as u64;
      v58[1] = v136;
      v58[2] = v137;
      v58[3] = v138;
      *(&mut v58[4] as *mut [u8; 16]) = v86;
      *(&mut v58[6] as *mut [u8; 16]) = v141._0_16_;
      v13._0_1_ = v69;
      __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6removeB1C_(v12,a0 + 0x50,&mut v13,a3);
      if v12._0_8_ != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v12);
      }
      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6removeB2x_(v12,a0 + 0x2d0,&mut v13,a3);
      v78 = v12._0_8_;
      if v12._0_8_ != -1 {
        v61 = v12._8_8_;
        if v202 != core::ptr::null_mut__ {
          v41 = (v12._8_8_ + 0x60) as *mut i64;
          v45 = v202;
          loop {
            if 2 <= (v41[10] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41[6],v41[10] << 5,8);
            }
            v47 = &mut v41[0x18];
            (**((*v41 + 0x20) as *mut *mut *const ()))(v41[3],v41[1],v41[2]);
            v45 = (v45 as i64 + -1) as *mut i64;
            v41 = v47;
            if !(v45 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v78 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v78 * 0xc0,0x10);
        }
      }
      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6removeB2x_(v12,a0 + 0x3d0,&mut v13,a3);
      v78 = v12._0_8_;
      if v12._0_8_ != -1 {
        v61 = v12._8_8_;
        if v202 != core::ptr::null_mut__ {
          v41 = (v12._8_8_ + 0x60) as *mut i64;
          v45 = v202;
          loop {
            if 2 <= (v41[10] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41[6],v41[10] << 5,8);
            }
            v47 = &mut v41[0x18];
            (**((*v41 + 0x20) as *mut *mut *const ()))(v41[3],v41[1],v41[2]);
            v45 = (v45 as i64 + -1) as *mut i64;
            v41 = v47;
            if !(v45 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v78 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v78 * 0xc0,0x10);
        }
      }
      v39 = &mut v39[0x80];
      if !(v39 != &mut v105[v106 * 0x80]) {
        break;
      }
    }
  }
  if v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,v22 << 7,8);
  }
  v44 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtNtCshxvaOLs88l5_5alloc6string6StringINtB5_9HashStoreBU_B1u_EE7adapterCsd3o7nXBhynO_6thread(a0 + 0x1f0,a3);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
  if v45 != core::ptr::null_mut__ {
    *v45 = *((v44 + 0x20) as *mut i64) + 0x10;
    v45[1] = 0;
    v12._8_8_ = v45 as u64;
    v12._0_8_ = 1;
    v202 = 0x1 as *mut i64;
    v205 = &mut v15;
    v206 = &mut v21;
    v203 = a0;
    v204 = a3;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB47_10CowHashMapB11_NtNtB6_6string6StringNtNtB49_9allocator12ArcAllocatorE4iter0ENCNvMsA_Csd3o7nXBhynO_6threadNtB6o_10ThreadData20delete_offset_rangess8_0EE9from_iterB6o_(&mut v23,v12);
    if v108 != 0 {
      v57 = (v12 as u64 | 1) as *mut u64;
      v39 = v107;
      loop {
        v78 = *(&mut v39[0x41] as *mut u64);
        v72 = *(&mut v39[0x49] as *mut u64);
        v168 = ((v78 as u64) >> 8) as [u8; 7];
        v167 = v78 as u8;
        v170 = ((v72 as u64) >> 8) as [u8; 7];
        v169 = v72 as u8;
        v61 = *(&mut v39[0x51] as *mut u64);
        v73 = *(&mut v39[0x59] as *mut u64);
        v172 = ((v61 as u64) >> 8) as [u8; 7];
        v171 = v61 as u8;
        v174 = ((v73 as u64) >> 8) as [u8; 7];
        v173 = v73 as u8;
        v62 = *(&mut v39[0x61] as *mut u64);
        v74 = *(&mut v39[0x69] as *mut u64);
        v176 = ((v62 as u64) >> 8) as [u8; 7];
        v175 = v62 as u8;
        v178 = ((v74 as u64) >> 8) as [u8; 6];
        v177 = v74 as u8;
        v63 = *(&mut v39[0x70] as *mut u64);
        v75 = *(&mut v39[0x78] as *mut u64);
        v181 = ((v63 as u64) >> 0x10) as [u8; 6];
        v180 = ((v63 as u64) >> 8) as u8;
        v179 = v63 as u8;
        v184 = ((v75 as u64) >> 0x10) as [u8; 6];
        v183 = ((v75 as u64) >> 8) as u8;
        v182 = v75 as u8;
        v64 = *(&mut v39[1] as *mut u64);
        v76 = *(&mut v39[9] as *mut u64);
        v13._1_7_ = ((v64 as u64) >> 8) as [u8; 7];
        v13._0_1_ = v64 as u8;
        v155 = ((v76 as u64) >> 8) as [u8; 7];
        v154 = v76 as u8;
        v65 = *(&mut v39[0x11] as *mut u64);
        v77 = *(&mut v39[0x19] as *mut u64);
        v157 = ((v65 as u64) >> 8) as [u8; 7];
        v156 = v65 as u8;
        v159 = ((v77 as u64) >> 0x20) as u32;
        v158 = v77 as u32;
        v66 = *(&mut v39[0x21] as *mut u64);
        v9 = *(&mut v39[0x21] as *mut [u8; 9]);
        v161 = ((v66 as u64) >> 8) as [u8; 7];
        v160 = v66 as u8;
        v163 = ((*(&mut v39[0x29] as *mut u64) as u64) >> 8) as [u8; 7];
        v162 = *(&mut v39[0x29] as *mut u64) as u8;
        v86 = *(&mut v39[0x31] as *mut [u8; 16]);
        v166 = SUB167(v86,9);
        v165 = SUB168(v86,1);
        v164 = SUB161(v86,0);
        if *v39 == 0xff {
          break;
        }
        v12[0] = *v39;
        v57[8] = v78;
        v57[9] = v72;
        v57[10] = v61;
        v57[0xb] = v73;
        v57[0xc] = v62;
        v57[0xd] = CONCAT17(v179,v74 as [u8; 7]);
        *((v57 as i64 + 0x6f) as *mut u64) = v63;
        *((v57 as i64 + 0x77) as *mut u64) = v75;
        *v57 = v64;
        v57[1] = v76;
        v57[2] = v65;
        v57[3] = v77;
        v5._9_7_ = v163;
        v5._0_9_ = v9;
        *(&mut v57[4] as *mut [u8; 16]) = v5._0_16_;
        *(&mut v57[6] as *mut [u8; 16]) = v86;
        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtNtCshxvaOLs88l5_5alloc6string6StringE6removeCsd3o7nXBhynO_6thread(&mut v14,a0 + 0x1f0,v12,a3);
        if (v14 != 0xffffffffffffffff as *mut i64 && (v14 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v14,1);
        }
        v39 = &mut v39[0x80];
        if !(v39 != &mut v107[v108 * 0x80]) {
          break;
        }
      }
    }
    if v23 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,v23 << 7,8);
    }
    v44 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtNtCshxvaOLs88l5_5alloc6string6StringINtB5_9HashStoreBU_B1u_EE7adapterCsd3o7nXBhynO_6thread(a0 + 0x5d8,a3);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v45 != core::ptr::null_mut__ {
      *v45 = *((v44 + 0x20) as *mut i64) + 0x10;
      v45[1] = 0;
      v12._8_8_ = v45 as u64;
      v12._0_8_ = 1;
      v202 = 0x1 as *mut i64;
      v205 = &mut v15;
      v206 = &mut v21;
      v203 = a0;
      v204 = a3;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB47_10CowHashMapB11_NtNtB6_6string6StringNtNtB49_9allocator12ArcAllocatorE4iter0ENCNvMsA_Csd3o7nXBhynO_6threadNtB6o_10ThreadData20delete_offset_rangess9_0EE9from_iterB6o_(&mut v24,v12);
      if v110 != 0 {
        v57 = (v12 as u64 | 1) as *mut u64;
        v39 = v109;
        loop {
          v78 = *(&mut v39[0x41] as *mut u64);
          v72 = *(&mut v39[0x49] as *mut u64);
          v168 = ((v78 as u64) >> 8) as [u8; 7];
          v167 = v78 as u8;
          v170 = ((v72 as u64) >> 8) as [u8; 7];
          v169 = v72 as u8;
          v61 = *(&mut v39[0x51] as *mut u64);
          v73 = *(&mut v39[0x59] as *mut u64);
          v172 = ((v61 as u64) >> 8) as [u8; 7];
          v171 = v61 as u8;
          v174 = ((v73 as u64) >> 8) as [u8; 7];
          v173 = v73 as u8;
          v62 = *(&mut v39[0x61] as *mut u64);
          v74 = *(&mut v39[0x69] as *mut u64);
          v176 = ((v62 as u64) >> 8) as [u8; 7];
          v175 = v62 as u8;
          v178 = ((v74 as u64) >> 8) as [u8; 6];
          v177 = v74 as u8;
          v63 = *(&mut v39[0x70] as *mut u64);
          v75 = *(&mut v39[0x78] as *mut u64);
          v181 = ((v63 as u64) >> 0x10) as [u8; 6];
          v180 = ((v63 as u64) >> 8) as u8;
          v179 = v63 as u8;
          v184 = ((v75 as u64) >> 0x10) as [u8; 6];
          v183 = ((v75 as u64) >> 8) as u8;
          v182 = v75 as u8;
          v64 = *(&mut v39[1] as *mut u64);
          v76 = *(&mut v39[9] as *mut u64);
          v13._1_7_ = ((v64 as u64) >> 8) as [u8; 7];
          v13._0_1_ = v64 as u8;
          v155 = ((v76 as u64) >> 8) as [u8; 7];
          v154 = v76 as u8;
          v65 = *(&mut v39[0x11] as *mut u64);
          v77 = *(&mut v39[0x19] as *mut u64);
          v157 = ((v65 as u64) >> 8) as [u8; 7];
          v156 = v65 as u8;
          v159 = ((v77 as u64) >> 0x20) as u32;
          v158 = v77 as u32;
          v66 = *(&mut v39[0x21] as *mut u64);
          v9 = *(&mut v39[0x21] as *mut [u8; 9]);
          v161 = ((v66 as u64) >> 8) as [u8; 7];
          v160 = v66 as u8;
          v163 = ((*(&mut v39[0x29] as *mut u64) as u64) >> 8) as [u8; 7];
          v162 = *(&mut v39[0x29] as *mut u64) as u8;
          v86 = *(&mut v39[0x31] as *mut [u8; 16]);
          v166 = SUB167(v86,9);
          v165 = SUB168(v86,1);
          v164 = SUB161(v86,0);
          if *v39 == 0xff {
            break;
          }
          v12[0] = *v39;
          v57[8] = v78;
          v57[9] = v72;
          v57[10] = v61;
          v57[0xb] = v73;
          v57[0xc] = v62;
          v57[0xd] = CONCAT17(v179,v74 as [u8; 7]);
          *((v57 as i64 + 0x6f) as *mut u64) = v63;
          *((v57 as i64 + 0x77) as *mut u64) = v75;
          *v57 = v64;
          v57[1] = v76;
          v57[2] = v65;
          v57[3] = v77;
          v6._9_7_ = v163;
          v6._0_9_ = v9;
          *(&mut v57[4] as *mut [u8; 16]) = v6._0_16_;
          *(&mut v57[6] as *mut [u8; 16]) = v86;
          __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtNtCshxvaOLs88l5_5alloc6string6StringE6removeCsd3o7nXBhynO_6thread(&mut v14,a0 + 0x5d8,v12,a3);
          if (v14 != 0xffffffffffffffff as *mut i64 && (v14 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v14,1);
          }
          v39 = &mut v39[0x80];
          if !(v39 != &mut v109[v110 * 0x80]) {
            break;
          }
        }
      }
      if v24 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v24 << 7,8);
      }
      v44 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread19UserMessageBookmarkINtB5_9HashStoreBU_B1u_EE7adapterB1w_(a0 + 0x7f8,a3);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v45 != core::ptr::null_mut__ {
        *v45 = *((v44 + 0x20) as *mut i64) + 0x10;
        v45[1] = 0;
        v12._8_8_ = v45 as u64;
        v12._0_8_ = 1;
        v202 = 0x1 as *mut i64;
        v205 = &mut v15;
        v206 = &mut v21;
        v203 = a0;
        v204 = a3;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2u_6filter6FilterINtNtB2u_3map3MapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB4D_10CowHashMapB11_NtCsd3o7nXBhynO_6thread19UserMessageBookmarkNtNtB4F_9allocator12ArcAllocatorE4iter0ENCNvB4z_4keys0ENCNvMsA_B5P_NtB5P_10ThreadData20delete_offset_rangessa_0EEE9from_iterB5P_(&mut v25,v12);
        if v112 != 0 {
          v57 = (v12 as u64 | 1) as *mut u64;
          v39 = v111;
          loop {
            v78 = *(&mut v39[0x41] as *mut u64);
            v72 = *(&mut v39[0x49] as *mut u64);
            v168 = ((v78 as u64) >> 8) as [u8; 7];
            v167 = v78 as u8;
            v170 = ((v72 as u64) >> 8) as [u8; 7];
            v169 = v72 as u8;
            v61 = *(&mut v39[0x51] as *mut u64);
            v73 = *(&mut v39[0x59] as *mut u64);
            v172 = ((v61 as u64) >> 8) as [u8; 7];
            v171 = v61 as u8;
            v174 = ((v73 as u64) >> 8) as [u8; 7];
            v173 = v73 as u8;
            v62 = *(&mut v39[0x61] as *mut u64);
            v74 = *(&mut v39[0x69] as *mut u64);
            v176 = ((v62 as u64) >> 8) as [u8; 7];
            v175 = v62 as u8;
            v178 = ((v74 as u64) >> 8) as [u8; 6];
            v177 = v74 as u8;
            v63 = *(&mut v39[0x70] as *mut u64);
            v75 = *(&mut v39[0x78] as *mut u64);
            v181 = ((v63 as u64) >> 0x10) as [u8; 6];
            v180 = ((v63 as u64) >> 8) as u8;
            v179 = v63 as u8;
            v184 = ((v75 as u64) >> 0x10) as [u8; 6];
            v183 = ((v75 as u64) >> 8) as u8;
            v182 = v75 as u8;
            v64 = *(&mut v39[1] as *mut u64);
            v76 = *(&mut v39[9] as *mut u64);
            v13._1_7_ = ((v64 as u64) >> 8) as [u8; 7];
            v13._0_1_ = v64 as u8;
            v155 = ((v76 as u64) >> 8) as [u8; 7];
            v154 = v76 as u8;
            v65 = *(&mut v39[0x11] as *mut u64);
            v77 = *(&mut v39[0x19] as *mut u64);
            v157 = ((v65 as u64) >> 8) as [u8; 7];
            v156 = v65 as u8;
            v159 = ((v77 as u64) >> 0x20) as u32;
            v158 = v77 as u32;
            v66 = *(&mut v39[0x21] as *mut u64);
            v9 = *(&mut v39[0x21] as *mut [u8; 9]);
            v161 = ((v66 as u64) >> 8) as [u8; 7];
            v160 = v66 as u8;
            v163 = ((*(&mut v39[0x29] as *mut u64) as u64) >> 8) as [u8; 7];
            v162 = *(&mut v39[0x29] as *mut u64) as u8;
            v86 = *(&mut v39[0x31] as *mut [u8; 16]);
            v166 = SUB167(v86,9);
            v165 = SUB168(v86,1);
            v164 = SUB161(v86,0);
            if *v39 == 0xff {
              break;
            }
            v12[0] = *v39;
            v57[8] = v78;
            v57[9] = v72;
            v57[10] = v61;
            v57[0xb] = v73;
            v57[0xc] = v62;
            v57[0xd] = CONCAT17(v179,v74 as [u8; 7]);
            *((v57 as i64 + 0x6f) as *mut u64) = v63;
            *((v57 as i64 + 0x77) as *mut u64) = v75;
            *v57 = v64;
            v57[1] = v76;
            v57[2] = v65;
            v57[3] = v77;
            v7._9_7_ = v163;
            v7._0_9_ = v9;
            *(&mut v57[4] as *mut [u8; 16]) = v7._0_16_;
            *(&mut v57[6] as *mut [u8; 16]) = v86;
            __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread19UserMessageBookmarkE6removeB1s_(&mut v14,a0 + 0x7f8,v12,a3);
            v39 = &mut v39[0x80];
            if !(v39 != &mut v111[v112 * 0x80]) {
              break;
            }
          }
        }
        if v25 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v25 << 7,8);
        }
        v44 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderINtB5_9HashStoreBU_B1u_EE7adapterB1w_(a0 + 0x618,a3);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
        if v45 != core::ptr::null_mut__ {
          *v45 = *((v44 + 0x20) as *mut i64) + 0x10;
          v45[1] = 0;
          v12._8_8_ = v45 as u64;
          v12._0_8_ = 1;
          v202 = 0x1 as *mut i64;
          v205 = &mut v15;
          v206 = &mut v21;
          v203 = a0;
          v204 = a3;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB47_10CowHashMapB11_NtCsd3o7nXBhynO_6thread20CommentSummaryHeaderNtNtB49_9allocator12ArcAllocatorE4iter0ENCNvMsA_B5j_NtB5j_10ThreadData20delete_offset_rangessb_0EE9from_iterB5j_(&mut v26,v12);
          if v114 != 0 {
            v58 = (&mut v13 as u64 | 1) as *mut u64;
            v39 = v113;
            loop {
              v69 = *v39;
              v142 = *(&mut v39[0x41] as *mut u64);
              v143 = *(&mut v39[0x49] as *mut u64);
              v144 = *(&mut v39[0x51] as *mut u64);
              v145 = *(&mut v39[0x59] as *mut u64);
              v146 = *(&mut v39[0x61] as *mut u64);
              v147 = *(&mut v39[0x69] as *mut u64) as [u8; 7];
              v78 = *(&mut v39[0x70] as *mut u64);
              v150 = *(&mut v39[0x78] as *mut u64);
              v149 = ((v78 as u64) >> 8) as [u8; 7];
              v148 = v78 as u8;
              v14 = *(&mut v39[1] as *mut *mut i64);
              v136 = *(&mut v39[9] as *mut u64);
              v137 = *(&mut v39[0x11] as *mut u64);
              v138 = *(&mut v39[0x19] as *mut u64);
              v139 = *(*(&mut v39[0x21] as *mut [u8; 16]) as *mut u64);
              v140 = *(&mut v39[0x29] as *mut u64);
              v86 = *(&mut v39[0x21] as *mut [u8; 16]);
              v141._0_16_ = *(&mut v39[0x31] as *mut [u8; 16]);
              if v69 == 0xff {
                break;
              }
              v58[8] = v142;
              v58[9] = v143;
              v58[10] = v144;
              v58[0xb] = v145;
              v58[0xc] = v146;
              v58[0xd] = CONCAT17(v148,v147);
              *((v58 as i64 + 0x6f) as *mut u64) = v78;
              *((v58 as i64 + 0x77) as *mut u64) = v150;
              *v58 = v14 as u64;
              v58[1] = v136;
              v58[2] = v137;
              v58[3] = v138;
              *(&mut v58[4] as *mut [u8; 16]) = v86;
              *(&mut v58[6] as *mut [u8; 16]) = v141._0_16_;
              v13._0_1_ = v69;
              __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderE6removeB1s_(v12,a0 + 0x618,&mut v13,a3);
              v39 = &mut v39[0x80];
              if !(v39 != &mut v113[v114 * 0x80]) {
                break;
              }
            }
          }
          if v26 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v113,v26 << 7,8);
          }
          v44 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEINtB5_9HashStoreBU_B1u_EE7adapterCsd3o7nXBhynO_6thread(a0 + 0x230,a3);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
          if v45 != core::ptr::null_mut__ {
            *v45 = *((v44 + 0x20) as *mut i64) + 0x10;
            v45[1] = 0;
            v12._8_8_ = v45 as u64;
            v12._0_8_ = 1;
            v202 = 0x1 as *mut i64;
            v205 = &mut v15;
            v203 = a0;
            v204 = a3;
            __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB47_10CowHashMapB11_INtNtB2y_6option6OptionNtNtB6_6string6StringENtNtB49_9allocator12ArcAllocatorE4iter0ENCNvMsA_Csd3o7nXBhynO_6threadNtB6M_10ThreadData20delete_offset_rangessc_0EE9from_iterB6M_(&mut v27,v12);
            if v116 != 0 {
              v57 = (v12 as u64 | 1) as *mut u64;
              v39 = v115;
              loop {
                v78 = *(&mut v39[0x41] as *mut u64);
                v72 = *(&mut v39[0x49] as *mut u64);
                v168 = ((v78 as u64) >> 8) as [u8; 7];
                v167 = v78 as u8;
                v170 = ((v72 as u64) >> 8) as [u8; 7];
                v169 = v72 as u8;
                v61 = *(&mut v39[0x51] as *mut u64);
                v73 = *(&mut v39[0x59] as *mut u64);
                v172 = ((v61 as u64) >> 8) as [u8; 7];
                v171 = v61 as u8;
                v174 = ((v73 as u64) >> 8) as [u8; 7];
                v173 = v73 as u8;
                v62 = *(&mut v39[0x61] as *mut u64);
                v74 = *(&mut v39[0x69] as *mut u64);
                v176 = ((v62 as u64) >> 8) as [u8; 7];
                v175 = v62 as u8;
                v178 = ((v74 as u64) >> 8) as [u8; 6];
                v177 = v74 as u8;
                v63 = *(&mut v39[0x70] as *mut u64);
                v75 = *(&mut v39[0x78] as *mut u64);
                v181 = ((v63 as u64) >> 0x10) as [u8; 6];
                v180 = ((v63 as u64) >> 8) as u8;
                v179 = v63 as u8;
                v184 = ((v75 as u64) >> 0x10) as [u8; 6];
                v183 = ((v75 as u64) >> 8) as u8;
                v182 = v75 as u8;
                v64 = *(&mut v39[1] as *mut u64);
                v76 = *(&mut v39[9] as *mut u64);
                v13._1_7_ = ((v64 as u64) >> 8) as [u8; 7];
                v13._0_1_ = v64 as u8;
                v155 = ((v76 as u64) >> 8) as [u8; 7];
                v154 = v76 as u8;
                v65 = *(&mut v39[0x11] as *mut u64);
                v77 = *(&mut v39[0x19] as *mut u64);
                v157 = ((v65 as u64) >> 8) as [u8; 7];
                v156 = v65 as u8;
                v159 = ((v77 as u64) >> 0x20) as u32;
                v158 = v77 as u32;
                v66 = *(&mut v39[0x21] as *mut u64);
                v9 = *(&mut v39[0x21] as *mut [u8; 9]);
                v161 = ((v66 as u64) >> 8) as [u8; 7];
                v160 = v66 as u8;
                v163 = ((*(&mut v39[0x29] as *mut u64) as u64) >> 8) as [u8; 7];
                v162 = *(&mut v39[0x29] as *mut u64) as u8;
                v86 = *(&mut v39[0x31] as *mut [u8; 16]);
                v166 = SUB167(v86,9);
                v165 = SUB168(v86,1);
                v164 = SUB161(v86,0);
                if *v39 == 0xff {
                  break;
                }
                v12[0] = *v39;
                v57[8] = v78;
                v57[9] = v72;
                v57[10] = v61;
                v57[0xb] = v73;
                v57[0xc] = v62;
                v57[0xd] = CONCAT17(v179,v74 as [u8; 7]);
                *((v57 as i64 + 0x6f) as *mut u64) = v63;
                *((v57 as i64 + 0x77) as *mut u64) = v75;
                *v57 = v64;
                v57[1] = v76;
                v57[2] = v65;
                v57[3] = v77;
                v8._9_7_ = v163;
                v8._0_9_ = v9;
                *(&mut v57[4] as *mut [u8; 16]) = v8._0_16_;
                *(&mut v57[6] as *mut [u8; 16]) = v86;
                __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEE6removeCsd3o7nXBhynO_6thread(&mut v14,a0 + 0x230,v12,a3);
                if (v14 <= (0xfffffffffffffffd as *mut i64) && (v14 != core::ptr::null_mut__)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v14,1);
                }
                v39 = &mut v39[0x80];
                if !(v39 != &mut v115[v116 * 0x80]) {
                  break;
                }
              }
            }
            if v27 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v115,v27 << 7,8);
            }
            v44 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread9subagents25AttachedCompletedResponseINtB5_9HashStoreBU_B1u_EE7adapterB1y_(a0 + 0x758,a3);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
            if v45 != core::ptr::null_mut__ {
              *v45 = *((v44 + 0x20) as *mut i64) + 0x10;
              v45[1] = 0;
              v12._8_8_ = v45 as u64;
              v12._0_8_ = 1;
              v202 = 0x1 as *mut i64;
              v205 = &mut v15;
              v206 = &mut v21;
              v203 = a0;
              v204 = a3;
              __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2w_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB47_10CowHashMapB11_NtNtCsd3o7nXBhynO_6thread9subagents25AttachedCompletedResponseNtNtB49_9allocator12ArcAllocatorE4iter0ENCNvMsA_B5l_NtB5l_10ThreadData20delete_offset_rangessd_0EE9from_iterB5l_(&mut v28,v12);
              if v118 != 0 {
                v58 = (&mut v13 as u64 | 1) as *mut u64;
                v39 = v117;
                loop {
                  v69 = *v39;
                  v142 = *(&mut v39[0x41] as *mut u64);
                  v143 = *(&mut v39[0x49] as *mut u64);
                  v144 = *(&mut v39[0x51] as *mut u64);
                  v145 = *(&mut v39[0x59] as *mut u64);
                  v146 = *(&mut v39[0x61] as *mut u64);
                  v147 = *(&mut v39[0x69] as *mut u64) as [u8; 7];
                  v78 = *(&mut v39[0x70] as *mut u64);
                  v150 = *(&mut v39[0x78] as *mut u64);
                  v149 = ((v78 as u64) >> 8) as [u8; 7];
                  v148 = v78 as u8;
                  v14 = *(&mut v39[1] as *mut *mut i64);
                  v136 = *(&mut v39[9] as *mut u64);
                  v137 = *(&mut v39[0x11] as *mut u64);
                  v138 = *(&mut v39[0x19] as *mut u64);
                  v139 = *(*(&mut v39[0x21] as *mut [u8; 16]) as *mut u64);
                  v140 = *(&mut v39[0x29] as *mut u64);
                  v86 = *(&mut v39[0x21] as *mut [u8; 16]);
                  v141._0_16_ = *(&mut v39[0x31] as *mut [u8; 16]);
                  if v69 == 0xff {
                    break;
                  }
                  v58[8] = v142;
                  v58[9] = v143;
                  v58[10] = v144;
                  v58[0xb] = v145;
                  v58[0xc] = v146;
                  v58[0xd] = CONCAT17(v148,v147);
                  *((v58 as i64 + 0x6f) as *mut u64) = v78;
                  *((v58 as i64 + 0x77) as *mut u64) = v150;
                  *v58 = v14 as u64;
                  v58[1] = v136;
                  v58[2] = v137;
                  v58[3] = v138;
                  *(&mut v58[4] as *mut [u8; 16]) = v86;
                  *(&mut v58[6] as *mut [u8; 16]) = v141._0_16_;
                  v13._0_1_ = v69;
                  __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread9subagents25AttachedCompletedResponseE6removeB1u_(v12,a0 + 0x758,&mut v13,a3);
                  v39 = &mut v39[0x80];
                  if !(v39 != &mut v117[v118 * 0x80]) {
                    break;
                  }
                }
              }
              if v28 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v28 << 7,8);
              }
              __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer11as_snapshot(v17,a0,a3);
              __RNvMsA_Cs4f27QHmVCtk_11comment_setINtB5_10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorE8snapshotCsd3o7nXBhynO_6thread(&mut v14,a0 + 0x3f0,a3);
              v5._0_16_ = dat_1098ad090;
              v86 = dat_1098ad080;
              v29._0_16_ = dat_1098ad080;
              v153._0_16_ = dat_1098ad090;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
              if v45 != core::ptr::null_mut__ {
                *v45 = v152 + 0x10;
                v45[1] = 0;
                v13._1_7_ = 0;
                v13._0_1_ = 0x1;
                v155 = ((v45 as u64) >> 8) as [u8; 7];
                v154 = v45 as u8;
                v157 = 0;
                v156 = 1;
                v44 = 1;
                loop {
                  loop {
                    v51 = CONCAT71(v155,v154) + v44 * 0x10;
                    v45 = *((v51 + -0x10) as *mut *mut i64);
                    v43 = *((v51 + -8) as *mut u64);
                    if *v45 != 0 {
                      break;
                    }
                    if *(&mut v45[1] as *mut u32) <= v43 {
                      /* kuna: unstructured goto to label_10521a3b0 */ panic!("kuna: unstructured goto to label_10521a3b0");
                    }
                    *((v51 + -8) as *mut u64) = v43 + 1;
                    v51 = v45[v43 + 2];
                    v44 = CONCAT71(v157,v156);
                    if v44 == CONCAT71(v13._1_7_,v13 as u8) {
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArceEE8grow_oneCsd3o7nXBhynO_6thread(&mut v13);
                    }
                    v45 = (CONCAT71(v155,v154) + v44 * 0x10) as *mut i64;
                    *v45 = v51 + 0x10;
                    v45[1] = 0;
                    v44 += 1;
                    v157 = ((v44 as u64) >> 8) as [u8; 7];
                    v156 = v44 as u8;
// label_10521a3b8:
                    if v44 == 0 {
                      /* kuna: unstructured goto to label_10521a908 */ panic!("kuna: unstructured goto to label_10521a908");
                    }
                  }
                  if *v45 == 1 {
                    v50 = v45[0x261];
                    if 5 <= v50 { // branch-flip
                      v41 = v45[1] as *mut i64;
                      v50 = v45[2];
                    }
                    else {
                      v41 = &mut v45[1];
                    }
                    if v43 < v50 {
                      *((v51 + -8) as *mut u64) = v43 + 1;
                      v41 = &mut v41[v43 * 0x98];
                      v69 = *(&mut v41[0x59] as *mut u8);
                      /* kuna: unstructured goto to label_10521a494 */ panic!("kuna: unstructured goto to label_10521a494");
                    }
// label_10521a3b0:
                    v44 -= 1;
                    v157 = ((v44 as u64) >> 8) as [u8; 7];
                    v156 = v44 as u8;
                    /* kuna: unstructured goto to label_10521a3b8 */ panic!("kuna: unstructured goto to label_10521a3b8");
                  }
                  if (v45[3] as u64) <= v43 {
                    /* kuna: unstructured goto to label_10521a3b0 */ panic!("kuna: unstructured goto to label_10521a3b0");
                  }
                  v44 = v45[2];
                  *((v51 + -8) as *mut u64) = v43 + 1;
                  v41 = (v44 + v43 * 0x4c0) as *mut i64;
                  v69 = *(&mut v41[0x59] as *mut u8);
// label_10521a494:
                  if v69 != 0x2 { // branch-flip
// label_10521a5cc:
                    v38 = 0;
                  }
                  else {
                    __RNvCse3SEa0eTeop_9selection17main_buffer_range(v12,&mut v41[0x32],v17);
                    if v12._0_4_ & 1 == 0 {
                      /* kuna: unstructured goto to label_10521a5cc */ panic!("kuna: unstructured goto to label_10521a5cc");
                    }
                    if v12._8_8_ as *mut i64 != v202 {
                      if v88 != 0 {
                        if v88 != 1 { // branch-flip
                          v43 = 0;
                          v50 = v88;
                          loop {
                            v53 = (v50 >> 1) + v43;
                            v44 = v87 + v53 * 0x18;
                            if (*((v44 + 8) as *mut i64) == 1 && (*((v44 + 0x10) as *mut *mut i64) <= (v12._8_8_ as u64))) {
                              v43 = v53;
                            }
                            v50 -= v50 >> 1;
                            if !(2 <= v50) {
                              break;
                            }
                          }
                        }
                        else {
                          v43 = 0;
                        }
                        v44 = v87 + v43 * 0x18;
                        if *((v44 + 8) as *mut i64) == 1 {
                          v43 = (*((v44 + 0x10) as *mut *mut i64) <= (v12._8_8_ as u64)) + v43;
                        }
                        if v43 < v88 {
                          v38 = *((v87 + v43 * 0x18) as *mut *mut i64) < v202;
                          /* kuna: unstructured goto to label_10521a5d0 */ panic!("kuna: unstructured goto to label_10521a5d0");
                        }
                      }
                      /* kuna: unstructured goto to label_10521a5cc */ panic!("kuna: unstructured goto to label_10521a5cc");
                    }
                    v43 = v15[2];
                    if v43 == 0 {
                      /* kuna: unstructured goto to label_10521a5cc */ panic!("kuna: unstructured goto to label_10521a5cc");
                    }
                    v44 = v15[1];
                    if v43 != 1 { // branch-flip
                      v51 = 0;
                      loop {
                        v67 = (v43 >> 1) + v51;
                        if *((v44 + v67 * 0x18) as *mut *mut i64) <= (v12._8_8_ as u64) {
                          v51 = v67;
                        }
                        v43 -= v43 >> 1;
                        if !(1 < v43) {
                          break;
                        }
                      }
                    }
                    else {
                      v51 = 0;
                    }
                    if *((v44 + v51 * 0x18) as *mut *mut i64) <= (v12._8_8_ as u64) {
                      v51 += 1;
                    }
                    if (v51 == 0 || ((v44 = v44 + v51 * 0x18, *((v44 + -0x10) as *mut i64) == 1 && (*((v44 + -8) as *mut *mut i64) <= (v12._8_8_ as u64))))) {
                      /* kuna: unstructured goto to label_10521a5cc */ panic!("kuna: unstructured goto to label_10521a5cc");
                    }
                    v43 = v20[2];
                    if v43 != 0 { // branch-flip
                      if v43 != 1 { // branch-flip
                        v44 = 0;
                        loop {
                          v51 = (v43 >> 1) + v44;
                          if *((v20[1] + v51 * 0x18) as *mut *mut i64) <= (v12._8_8_ as u64) {
                            v44 = v51;
                          }
                          v43 -= v43 >> 1;
                          if !(1 < v43) {
                            break;
                          }
                        }
                      }
                      else {
                        v44 = 0;
                      }
                      v38 = *((v20[1] + v44 * 0x18) as *mut *mut i64) != v12._8_8_ as *mut i64;
                    }
                    else {
                      v38 = 1;
                    }
                  }
// label_10521a5d0:
                  v1 = &mut v41[0x8e] as *mut [u8; 16];
                  v42 = 0;
                  v2 = *((v41 as i64 + 0x474) as *mut u32) ^ (((*(&mut v41[0x8e] as *mut i32) * 0x27220a95) as u32) >> 0x1b | *(&mut v41[0x8e] as *mut i32) * -0x1bbead60);
                  v2 = *(&mut v41[0x8f] as *mut u32) ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60);
                  v44 = *((__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtB9_13buffer_anchor12BufferAnchorINtB5_9HashStoreBU_B1x_EE7adapterCsd3o7nXBhynO_6thread(a0 + 0x498,a3) + 0x20) as *mut i64);
                  v51 = *((v44 + 0x10) as *mut i64);
                  while v51 == 0 {
                    v4 = 1 << (((*((v41 as i64 + 0x47c) as *mut u32) ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60)) * 0x27220a95 >> ((v42 & 0x1f) as u64) & 0x1f) as u64);
                    if *((v44 + 0x120) as *mut u32) & v4 == 0 {
                      /* kuna: unstructured goto to label_10521a714 */ panic!("kuna: unstructured goto to label_10521a714");
                    }
                    v4 = *((v44 + 0x120) as *mut u32) & v4 - 1;
                    v69 = POPCOUNT((v4 >> 8) as u8);
                    v70 = POPCOUNT((v4 >> 0x10) as u8);
                    v71 = POPCOUNT((v4 >> 0x18) as u8);
                    v42 += 5;
                    v44 = *((v44 + CONCAT41(CONCAT13(v71,CONCAT12(v70,CONCAT11(v69,POPCOUNT(v4 as u8)))) >> 8,POPCOUNT(v4 as u8) + v69 + v70 + v71) as u64 * 8 + 0x20) as *mut i64);
                    v51 = *((v44 + 0x10) as *mut i64);
                  }
                  if v51 != 1 { // branch-flip
                    v51 = *((v44 + 0x28) as *mut i64) * 0x98;
                    v45 = (*((v44 + 0x20) as *mut i64) + 0x80) as *mut i64;
                    loop {
                      if v51 == 0 {
                        /* kuna: unstructured goto to label_10521a714 */ panic!("kuna: unstructured goto to label_10521a714");
                      }
                      v55 = &mut v45[0x13];
                      v44 = *v45;
                      v47 = &mut v45[1];
                      v51 -= 0x98;
                      v45 = v55;
                      if !(*v47 != v41[0x8f] || v44 != *(*v1 as *mut i64)) {
                        break;
                      }
                    }
                  }
                  else {
                    v43 = *((v44 + 0x20) as *mut u64);
                    v45 = *((v44 + 0x18) as *mut i64) as *mut i64;
                    if *((v44 + 0x278) as *mut u64) <= 4 {
                      v43 = *((v44 + 0x278) as *mut u64);
                      v45 = (v44 + 0x18) as *mut i64;
                    }
                    v44 = v43 * 0x98;
                    v45 = &mut v45[0x10];
                    loop {
                      if v44 == 0 {
                        /* kuna: unstructured goto to label_10521a714 */ panic!("kuna: unstructured goto to label_10521a714");
                      }
                      v55 = &mut v45[0x13];
                      v51 = *v45;
                      v47 = &mut v45[1];
                      v44 -= 0x98;
                      v45 = v55;
                      if !(*v47 != v41[0x8f] || v51 != *(*v1 as *mut i64)) {
                        break;
                      }
                    }
                  }
                  v6._0_16_ = __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer14resolve_anchor(a0,&mut v55[-0x23],a3);
                  v43 = SUB168(v6._0_16_,8);
                  if SUB168(v6._0_16_,0) != 1 { // branch-flip
// label_10521a714:
                    if v38 != 0 {
                      /* kuna: unstructured goto to label_10521a718 */ panic!("kuna: unstructured goto to label_10521a718");
                    }
                  }
                  else {
                    v50 = v15[2];
                    if v50 != 0 { // branch-flip
                      v44 = v15[1];
                      if v50 != 1 { // branch-flip
                        v51 = 0;
                        loop {
                          v67 = (v50 >> 1) + v51;
                          if *((v44 + v67 * 0x18) as *mut u64) <= v43 {
                            v51 = v67;
                          }
                          v50 -= v50 >> 1;
                          if !(1 < v50) {
                            break;
                          }
                        }
                      }
                      else {
                        v51 = 0;
                      }
                      if *((v44 + v51 * 0x18) as *mut u64) <= v43 {
                        v51 += 1;
                      }
                      if (v51 == 0 || ((v44 = v44 + v51 * 0x18, *((v44 + -0x10) as *mut i64) == 1 && (*((v44 + -8) as *mut u64) <= v43)))) {
                        /* kuna: unstructured goto to label_10521a790 */ panic!("kuna: unstructured goto to label_10521a790");
                      }
                    }
                    else {
// label_10521a790:
                      v44 = v21[1];
                      v50 = v21[2];
                      if v50 != 0 {
                        if v50 != 1 { // branch-flip
                          v53 = v50;
                          v46 = 0;
                          loop {
                            v52 = (v53 >> 1) + v46;
                            v51 = v44 + v52 * 0x18;
                            if (*((v51 + 8) as *mut i64) != 1 || (v43 <= *((v51 + 0x10) as *mut u64))) {
                              v52 = v46;
                            }
                            v53 -= v53 >> 1;
                            v46 = v52;
                            if !(2 <= v53) {
                              break;
                            }
                          }
                        }
                        else {
                          v52 = 0;
                        }
                        v51 = v44 + v52 * 0x18;
                        if *((v51 + 8) as *mut i64) == 1 {
                          v52 = (*((v51 + 0x10) as *mut u64) < v43) + v52;
                        }
                        if ((v52 < v50 && (v44 = v44 + v52 * 0x18, *((v44 + 8) as *mut i64) == 1)) && (*((v44 + 0x10) as *mut u64) == v43 && *(&mut v55[-0x23] as *mut u8) == 0x2)) {
                          v38 = ((v38 | *((v55 as i64 + -0x117) as *mut u8) ^ 1) & 1) as bool;
                          /* kuna: unstructured goto to label_10521a714 */ panic!("kuna: unstructured goto to label_10521a714");
                        }
                      }
                      if v38 == 0 {
                        /* kuna: unstructured goto to label_10521a72c */ panic!("kuna: unstructured goto to label_10521a72c");
                      }
                    }
// label_10521a718:
                    v12._0_16_ = *v1;
                    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs4f27QHmVCtk_11comment_set9CommentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(v29,v12);
                  }
// label_10521a72c:
                  v44 = CONCAT71(v157,v156);
                  if !(v44 != 0) {
                    break;
                  }
                }
// label_10521a908:
                if CONCAT71(v13._1_7_,v13 as u8) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v155,v154),CONCAT71(v13._1_7_,v13 as u8) << 4,8);
                }
                v203 = v29._0_8_ + v29._8_8_ + 1;
                v44 = *(v29._0_8_ as *mut i64);
                v202 = (v29._0_8_ + 8) as *mut i64;
                v155 = SUB167(v86,9);
                v154 = SUB161(v86,8);
                v13._1_7_ = SUB167(v86,1);
                v13._0_1_ = SUB161(v86,0);
                v159 = SUB164(v5._0_16_,0xc);
                v158 = SUB164(v5._0_16_,8);
                v157 = SUB167(v5._0_16_,1);
                v156 = SUB161(v5._0_16_,0);
                v18 = &mut v14;
                v191 = &mut v13;
                v30._0_8_ = &mut v18 as u64;
                v12._8_8_ = CONCAT17(-(0 <= v44),CONCAT16(-(b'\0' <= (((v44 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v44 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v44 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v44 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v44 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v44 as u64) >> 8) as u8)),-(b'\0' <= (v44 as u8))))))))) & 0x8080808080808080;
                v12._0_8_ = v29._0_8_;
                __RINvMsi_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_12RawIterRangeTNtCs4f27QHmVCtk_11comment_set9CommentIduEE9fold_implNCINvXsG_NtB8_3mapINtB1U_4IterBV_uENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvXsU_B1U_INtB1U_4KeysBV_uEB2k_4folduNCINvNtNtB2q_8adapters10filter_map15filter_map_foldRBV_INtBX_14CommentChainIdNtCse3SEa0eTeop_9selection10DiffAnchorEuNCNCNvMsF_Csd3o7nXBhynO_6threadNtB62_6Thread24remove_orphaned_comments0s_0NCINvNtB46_3map8map_foldB4S_TB4S_uEuNCINvXs8_NtB8_3setINtB7N_7HashSetB4S_INtNtB2s_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB2o_7collect6ExtendB4S_E6extendINtB44_9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterBV_EB5S_EE0NCINvNvB2k_8for_each4callB7w_NCINvXs1i_B1U_INtB1U_7HashMapB4S_uB8f_EIB9m_B7w_E6extendINtB79_3MapB9V_B7E_EE0E0E0E0E0E0uEB62_(v12,v153._8_8_,v30);
                v45 = CONCAT71(v13._1_7_,v13 as u8) as *mut i64;
                v43 = CONCAT71(v155,v154);
                v44 = CONCAT44(v159,v158);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut *mut i64;
                if v40 != core::ptr::null_mut__ {
                  *v40 = (v152 + 0x10) as *mut i64;
                  v40[1] = core::ptr::null_mut__;
                  v51 = 1;
                  v18 = 0x1 as *mut *mut i64;
                  v191 = v40;
                  v193 = 0;
                  v192 = 0x1;
                  loop {
                    loop {
                      v41 = v191[v51 * 2 + -2];
                      v47 = v191[v51 * 2 + -1];
                      if *v41 != 2 {
                        break;
                      }
                      if (v41[3] as *mut i64) <= v47 {
                        /* kuna: unstructured goto to label_10521a9d8 */ panic!("kuna: unstructured goto to label_10521a9d8");
                      }
                      v54 = v41[2] as *mut i64;
// label_10521aa94:
                      v191[v51 * 2 + -1] = (v47 as i64 + 1) as *mut i64;
                      v12._0_16_ = *(&mut v54[v47 as i64 * 0x98 + 0x8e] as *mut [u8; 16]);
                      __RNvMsC_Cs4f27QHmVCtk_11comment_setINtB5_18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorE20chain_id_for_commentCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v12);
                      if v13 as u8 != 0xff {
                        memcpy(v12,&mut v13,0x1e0);
                        if v44 != 0 {
                          v10._8_8_ = 0;
                          v10._0_8_ = v30._8_8_;
                          v30._0_16_ = v10._0_16_ << 0x40;
                          __RINvXsR_Cse3SEa0eTeop_9selectionNtB6_10DiffAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v12,v30);
                          __RINvXsR_Cse3SEa0eTeop_9selectionNtB6_10DiffAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v31,v30);
                          v51 = 0;
                          v48 = SUB161(v30._0_16_,7) >> 1;
                          v50 = v30._0_8_;
                          loop {
                            v50 &= v43;
                            v78 = *((v45 as i64 + v50) as *mut u64);
                            v79 = ((v78 as u64) >> 8) as u8;
                            v80 = ((v78 as u64) >> 0x10) as u8;
                            v81 = ((v78 as u64) >> 0x18) as u8;
                            v82 = ((v78 as u64) >> 0x20) as u8;
                            v83 = ((v78 as u64) >> 0x28) as u8;
                            v84 = ((v78 as u64) >> 0x30) as u8;
                            v85 = ((v78 as u64) >> 0x38) as u8;
                            v53 = CONCAT17(-(v85 == v48),CONCAT16(-(v84 == v48),CONCAT15(-(v83 == v48),CONCAT14(-(v82 == v48),CONCAT13(-(v81 == v48),CONCAT12(-(v80 == v48),CONCAT11(-(v79 == v48),-(v78 as u8 == v48)))))))) & 0x8080808080808080;
                            while v53 != 0 {
                              v46 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
                              v46 = (v46 & 0xffff0000ffff0000) >> 0x10 | (v46 & 0xffff0000ffff) << 0x10;
                              v46 = v50 + ((LZCOUNT(v46 >> 0x20 | v46 << 0x20) as u64) >> 3) & v43;
                              if (__RNvXsN_Cse3SEa0eTeop_9selectionNtB5_10DiffAnchorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v12,&mut v45[v46 * -0x3c + -0x3c]) != 0 && (__RNvXsN_Cse3SEa0eTeop_9selectionNtB5_10DiffAnchorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,&mut v45[v46 * -0x3c + -0x1e]) & 1 != 0)) {
                                v38 = 1;
                                /* kuna: unstructured goto to label_10521abb4 */ panic!("kuna: unstructured goto to label_10521abb4");
                              }
                              v53 = v53 - 1 & v53;
                            }
                            if NEON_umaxv(CONCAT17(-(v85 == 0xff),CONCAT16(-(v84 == 0xff),CONCAT15(-(v83 == 0xff),CONCAT14(-(v82 == 0xff),CONCAT13(-(v81 == 0xff),CONCAT12(-(v80 == 0xff),CONCAT11(-(v79 == 0xff),-(v78 as u8 == 0xff)))))))),1) & 1 != 0 {
                              break;
                            }
                            v51 += 8;
                            v50 += v51;
                          }
                        }
                        v38 = 0;
// label_10521abb4:
                        if v207 != 0x2 {
                          v51 = *v32[0];
                          *v32[0] = v51 + -1;
                          LORelease();
                          if v51 == 1 {
                            DataMemoryBarrier(2,1);
                            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v32);
                          }
                        }
                        if (v12[0] == 0x1 && ((0x2 as *mut *mut i64) <= v205)) {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,(v205 as i64) << 5,8);
                        }
                        v50 = v208 as u64 - 2;
                        if v208 <= 2 {
                          v50 = 0;
                        }
                        if 2 <= v50 {
                          if v50 != 2 { // branch-flip
                            (**((CONCAT71(v210,v209) + 0x20) as *mut *mut *const ()))(v213,v211,v212);
                          }
                          else if (v209 != b'\0' && (2 <= v214)) {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v211,v214 << 5,8);
                          }
                        }
                        if v220 as u8 != 0x2 {
                          v51 = *v33[0];
                          *v33[0] = v51 + -1;
                          LORelease();
                          if v51 == 1 {
                            DataMemoryBarrier(2,1);
                            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v33);
                          }
                        }
                        if (v31[0] == 0x1 && (2 <= v216)) {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v215,v216 << 5,8);
                        }
                        v50 = v222 as u64 - 2;
                        if v222 <= 2 {
                          v50 = 0;
                        }
                        if 2 <= v50 {
                          if v50 != 2 { // branch-flip
                            (**((CONCAT71(v224,v223) + 0x20) as *mut *mut *const ()))(v227,v225,v226);
                          }
                          else if (v223 != b'\0' && (2 <= v228)) {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v225,v228 << 5,8);
                          }
                        }
                        if v38 {
                          v12._0_16_ = *(&mut v54[v47 as i64 * 0x98 + 0x8e] as *mut [u8; 16]);
                          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs4f27QHmVCtk_11comment_set9CommentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(v29,v12);
                        }
                      }
                      v51 = CONCAT71(v193,v192);
// label_10521ad24:
                      if v51 == 0 {
                        /* kuna: unstructured goto to label_10521ad28 */ panic!("kuna: unstructured goto to label_10521ad28");
                      }
                    }
                    if *v41 == 1 {
                      v55 = v41[0x261] as *mut i64;
                      if 5 <= v55 { // branch-flip
                        v54 = v41[1] as *mut i64;
                        v55 = v41[2] as *mut i64;
                      }
                      else {
                        v54 = &mut v41[1];
                      }
                      if v47 < v55 {
                        /* kuna: unstructured goto to label_10521aa94 */ panic!("kuna: unstructured goto to label_10521aa94");
                      }
// label_10521a9d8:
                      v51 -= 1;
                      v193 = ((v51 as u64) >> 8) as [u8; 7];
                      v192 = v51 as u8;
                      /* kuna: unstructured goto to label_10521ad24 */ panic!("kuna: unstructured goto to label_10521ad24");
                    }
                    if ((*(&mut v41[1] as *mut u32) as u64) as *mut i64) <= v47 {
                      /* kuna: unstructured goto to label_10521a9d8 */ panic!("kuna: unstructured goto to label_10521a9d8");
                    }
                    v191[v51 * 2 + -1] = (v47 as i64 + 1) as *mut i64;
                    v51 = v41[v47 as i64 + 2];
                    v40 = CONCAT71(v193,v192) as *mut *mut i64;
                    if v40 == v18 {
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArceEE8grow_oneCsd3o7nXBhynO_6thread(&mut v18);
                    }
                    v191[v40 as i64 * 2] = (v51 + 0x10) as *mut i64;
                    (&mut v191[v40 as i64 * 2])[1] = core::ptr::null_mut__;
                    v51 = v40 as i64 + 1;
                    v193 = ((v51 as u64) >> 8) as [u8; 7];
                    v192 = v51 as u8;
                    if !(v51 != 0) {
                      break;
                    }
                  }
// label_10521ad28:
                  if v18 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v191,(v18 as i64) << 4,8);
                  }
                  v78 = v29._8_8_;
                  v47 = (v29._0_8_ + (v29._8_8_ * -2 + -2) * 8) as *mut i64;
                  v41 = v47;
                  if v29._8_8_ != 0 {
                    v41 = (v29._8_8_ * 0x11 + 0x19) as *mut i64;
                  }
                  v61 = 0;
                  if v29._8_8_ != 0 {
                    v61 = 8;
                  }
                  if v153._8_8_ != 0 {
                    v51 = *(v29._0_8_ as *mut i64);
                    v55 = (v29._0_8_ + 8) as *mut i64;
                    v50 = CONCAT17(-(0 <= v51),CONCAT16(-(b'\0' <= (((v51 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v51 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v51 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v51 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v51 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v51 as u64) >> 8) as u8)),-(b'\0' <= (v51 as u8))))))))) & 0x8080808080808080;
                    v54 = v29._0_8_ as *mut i64;
                    v51 = v153._8_8_;
                    loop {
                      while v50 == 0 {
                        v56 = &mut v55[1];
                        v67 = *v55;
                        v54 = &mut v54[-0x10];
                        v50 = CONCAT17(-(0 <= v67),CONCAT16(-(b'\0' <= (((v67 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v67 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v67 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v67 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v67 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v67 as u64) >> 8) as u8)),-(b'\0' <= (v67 as u8))))))))) & 0x8080808080808080;
                        v55 = v56;
                      }
                      v53 = (v50 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v50 >> 7 & 0xff00ff00ff00ff) << 8;
                      v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
                      v12._0_16_ = *((v54 as i64 + (LZCOUNT(v53 >> 0x20 | v53 << 0x20) & 0x78) * -2 + -0x10) as *mut [u8; 16]);
                      v155 = SUB167(v12._0_16_,9);
                      v154 = SUB161(v12._0_16_,8);
                      v13._1_7_ = SUB167(v12._0_16_,1);
                      v13._0_1_ = SUB161(v12._0_16_,0);
                      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtB9_13buffer_anchor12BufferAnchorE6removeCsd3o7nXBhynO_6thread(v12,a0 + 0x498,&mut v13,a3);
                      __RNvMsA_Cs4f27QHmVCtk_11comment_setINtB5_10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorE19remove_with_contentCsd3o7nXBhynO_6thread(v12,a0 + 0x3f0,&mut v13,a3);
                      v62 = v12._0_8_;
                      if v12._0_8_ != -1 {
                        v63 = v12._8_8_;
                        if v202 != core::ptr::null_mut__ {
                          v56 = v202;
                          v67 = v12._8_8_;
                          loop {
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set7CommentNtCse3SEa0eTeop_9selection10DiffAnchorEECsd3o7nXBhynO_6thread(v67);
                            if *((v67 + 0x4a8) as *mut i64) != 0 {
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v67 + 0x4b0) as *mut u64),*((v67 + 0x4a8) as *mut i64),1);
                            }
                            v67 += 0x4c0;
                            v56 = (v56 as i64 + -1) as *mut i64;
                            if !(v56 != core::ptr::null_mut__) {
                              break;
                            }
                          }
                        }
                        if v62 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v62 * 0x4c0,8);
                        }
                      }
                      v50 = v50 - 1 & v50;
                      v51 -= 1;
                      if !(v51 != 0) {
                        break;
                      }
                    }
                  }
                  if (v78 != 0 && (v41 != core::ptr::null_mut__)) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v41,v61);
                  }
                  __RNvMsA_Cs4f27QHmVCtk_11comment_setINtB5_10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorE8snapshotCsd3o7nXBhynO_6thread(&mut v13,a0 + 0x3f0,a3);
                  v51 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtCs4f27QHmVCtk_11comment_set9CommentIdINtB5_9HashStoreBU_B1u_EE7adapterCsd3o7nXBhynO_6thread(a0 + 0x538,a3);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                  if v41 != core::ptr::null_mut__ {
                    *v41 = *((v51 + 0x20) as *mut i64) + 0x10;
                    v41[1] = 0;
                    v12._8_8_ = v41 as u64;
                    v12._0_8_ = 1;
                    v202 = 0x1 as *mut i64;
                    v205 = &mut v15;
                    v203 = a0;
                    v204 = a3;
                    v206 = &mut v13;
                    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtCs4f27QHmVCtk_11comment_set9CommentIdEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB39_6filter6FilterINtNtNtB3b_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB4V_10CowHashMapB12_B1V_NtNtB4X_9allocator12ArcAllocatorE4iter0ENCNvMsA_Csd3o7nXBhynO_6threadNtB6V_10ThreadData20delete_offset_rangessi_0ENCB6P_sj_0EE9from_iterB6V_(&mut v34,v12);
                    if v188 != 0 {
                      v57 = (&mut v18 as u64 | 1) as *mut u64;
                      v39 = v187;
                      v60 = v187;
                      loop {
                        v59 = &mut v60[0x90];
                        v69 = *v60;
                        if v69 == 0xff {
                          break;
                        }
                        v78 = *(&mut v39[0x11] as *mut u64);
                        v61 = *(&mut v39[0x19] as *mut u64);
                        v62 = *(&mut v39[0x29] as *mut u64);
                        v63 = *(&mut v39[0x31] as *mut u64);
                        v64 = *(&mut v39[0x39] as *mut u64);
                        v65 = *(&mut v39[1] as *mut u64);
                        v66 = *(&mut v39[9] as *mut u64);
                        v57[4] = *(&mut v39[0x21] as *mut u64);
                        v57[5] = v62;
                        v57[6] = v63;
                        v57[7] = v64;
                        *v57 = v65;
                        v57[1] = v66;
                        v57[2] = v78;
                        v57[3] = v61;
                        v6._0_16_ = *(&mut v39[0x51] as *mut [u8; 16]);
                        v7._0_16_ = *(&mut v39[0x61] as *mut [u8; 16]);
                        v8._0_16_ = *(&mut v39[0x41] as *mut [u8; 16]);
                        v30._0_16_ = *(&mut v39[0x80] as *mut [u8; 16]);
                        *((v57 as i64 + 0x6f) as *mut [u8; 16]) = *(&mut v39[0x70] as *mut [u8; 16]);
                        v18 = CONCAT71(v18._1_7_,v69) as *mut *mut i64;
                        *(&mut v57[10] as *mut [u8; 16]) = v6._0_16_;
                        *(&mut v57[0xc] as *mut [u8; 16]) = v7._0_16_;
                        *(&mut v57[8] as *mut [u8; 16]) = v8._0_16_;
                        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtCs4f27QHmVCtk_11comment_set9CommentIdE6removeCsd3o7nXBhynO_6thread(v12,a0 + 0x538,&mut v18,a3);
                        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtB9_13buffer_anchor12BufferAnchorE6removeCsd3o7nXBhynO_6thread(v12,a0 + 0x498,v30,a3);
                        __RNvMsA_Cs4f27QHmVCtk_11comment_setINtB5_10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorE19remove_with_contentCsd3o7nXBhynO_6thread(v12,a0 + 0x3f0,v30,a3);
                        v78 = v12._0_8_;
                        if v12._0_8_ != -1 {
                          v61 = v12._8_8_;
                          if v202 != core::ptr::null_mut__ {
                            v41 = v202;
                            v51 = v12._8_8_;
                            loop {
                              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set7CommentNtCse3SEa0eTeop_9selection10DiffAnchorEECsd3o7nXBhynO_6thread(v51);
                              if *((v51 + 0x4a8) as *mut i64) != 0 {
                                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v51 + 0x4b0) as *mut u64),*((v51 + 0x4a8) as *mut i64),1);
                              }
                              v51 += 0x4c0;
                              v41 = (v41 as i64 + -1) as i64;
                              if !(v41 != core::ptr::null_mut__) {
                                break;
                              }
                            }
                          }
                          if v78 != 0 {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v78 * 0x4c0,8);
                          }
                        }
                        v39 = v59;
                        v60 = v59;
                        if !(v59 != &mut v187[v188 * 0x90]) {
                          break;
                        }
                      }
                    }
                    if v34 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v187,v34 * 0x90,8);
                    }
                    v35 = __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer3len(a0,a3);
                    v12._8_8_ = v87 + v88 * 0x18;
                    v12._0_8_ = v87;
                    v202 = &mut v35;
                    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEEINtB2_18SpecFromIterNestedB11_INtNtNtNtB18_4iter8adapters6filter6FilterINtNtB2j_3map3MapINtNtNtB18_5slice4iter4IterTjINtNtB18_6option6OptionjEEENCNvMsA_Csd3o7nXBhynO_6threadNtB4c_10ThreadData20delete_offset_rangessk_0ENCB46_sl_0EE9from_iterB4c_(&mut v36,v12);
                    if v190 != 0 { // branch-flip
                      __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer11as_snapshot(&mut v18,a0,a3);
                      v233 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtCsiugNVz9J4Up_9redaction21RedactionOccurrenceIdNtBW_9RedactionNtBW_14RedactionIndexE7adapterCsd3o7nXBhynO_6thread(a0 + 0x4b8,a3) + 0x20;
                      v51 = v189 + v190 * 0x10;
                      v30._0_16_ = v86;
                      v201._0_16_ = v5._0_16_;
                      v12._0_8_ = 0xffffffffffffffff;
                      v230 = 0xffffffffffffffff;
                      v231 = v189;
                      v232 = v51;
                      v234 = &mut v18;
                      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapIBO_INtNtB8_7flatten7FlatMapINtNtNtBc_5slice4iter4IterINtNtNtBc_3ops5range5RangejEEINtNtB8_6filter6FilterINtNtB8_10take_while9TakeWhileINtNtNtBa_7sources7from_fn6FromFnNCNvMsf_CsiugNVz9J4Up_9redactionNtB3N_14RedactionIndex20resolved_from_offset0ENCNvB3J_11overlapping0ENCB4X_s_0ENCNvMsA_Csd3o7nXBhynO_6threadNtB5A_10ThreadData20delete_offset_rangessm_0ENCB5u_sn_0ENCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB6Y_7HashSetNtB3N_21RedactionOccurrenceIdINtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtBa_6traits7collect6ExtendB7H_E6extendBX_E0ENtNtB9k_8iterator8Iterator4folduNCINvNvBa3_8for_each4callTB7H_uENCINvXs1i_NtB70_3mapINtBbf_7HashMapB7H_uB8a_EIB9g_BaY_E6extendBN_E0E0EB5A_(v12,v30);
                      v78 = v30._8_8_;
                      v47 = (v30._0_8_ + (v30._8_8_ * -2 + -2) * 8) as *mut i64;
                      v41 = v47;
                      if v30._8_8_ != 0 {
                        v41 = (v30._8_8_ * 0x11 + 0x19) as *mut i64;
                      }
                      v61 = 0;
                      if v30._8_8_ != 0 {
                        v61 = 8;
                      }
                      if v201._8_8_ != 0 {
                        v67 = *(v30._0_8_ as *mut i64);
                        v55 = (v30._0_8_ + 8) as *mut i64;
                        v50 = CONCAT17(-(0 <= v67),CONCAT16(-(b'\0' <= (((v67 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v67 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v67 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v67 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v67 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v67 as u64) >> 8) as u8)),-(b'\0' <= (v67 as u8))))))))) & 0x8080808080808080;
                        v54 = v30._0_8_ as *mut i64;
                        v67 = v201._8_8_;
                        loop {
                          while v50 == 0 {
                            v56 = &mut v55[1];
                            v68 = *v55;
                            v54 = &mut v54[-0x10];
                            v50 = CONCAT17(-(0 <= v68),CONCAT16(-(b'\0' <= (((v68 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v68 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v68 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v68 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v68 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v68 as u64) >> 8) as u8)),-(b'\0' <= (v68 as u8))))))))) & 0x8080808080808080;
                            v55 = v56;
                          }
                          v53 = (v50 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v50 >> 7 & 0xff00ff00ff00ff) << 8;
                          v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
                          v30._0_16_ = *((v54 as i64 + (LZCOUNT(v53 >> 0x20 | v53 << 0x20) & 0x78) * -2 + -0x10) as *mut [u8; 16]);
                          v50 = v50 - 1 & v50;
                          v67 -= 1;
                          v12._0_16_ = v30._0_16_;
                          __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtCsiugNVz9J4Up_9redaction21RedactionOccurrenceIdNtB12_9RedactionNtB12_14RedactionIndexE6removeCsd3o7nXBhynO_6thread(a0 + 0x4b8,v30,a3);
                          if !(v67 != 0) {
                            break;
                          }
                        }
                      }
                      if (v78 != 0 && (v41 != core::ptr::null_mut__)) {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v41,v61);
                      }
                      v12._8_8_ = v189;
                      v12._0_8_ = v189;
                      v202 = v36;
                      v203 = v51;
                      __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v37,a3);
                      __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterINtNtNtB1d_3ops5range5RangejEENCNvMsA_Csd3o7nXBhynO_6threadNtB3i_10ThreadData20delete_offset_rangesso_0EEB3i_(v30,a0,v37,v12,a3);
                      if v30._0_8_ != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30._8_8_,v30._0_8_ << 4,8);
                      }
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(&mut v18);
                      __RNvMse_NtCsd3o7nXBhynO_6thread9subagentsNtB7_10ThreadData46discard_pending_agent_messages_without_sources(a0,a3);
                    }
                    else {
                      __RNvMse_NtCsd3o7nXBhynO_6thread9subagentsNtB7_10ThreadData46discard_pending_agent_messages_without_sources(a0,a3);
                      if v36 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v189,(v36 as i64) << 4,8);
                      }
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECsd3o7nXBhynO_6thread(&mut v13);
                    if v43 != 0 {
                      if v44 != 0 {
                        v41 = &mut v45[1];
                        v51 = *v45;
                        v50 = CONCAT17(-(0 <= v51),CONCAT16(-(b'\0' <= (((v51 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v51 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v51 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v51 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v51 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v51 as u64) >> 8) as u8)),-(b'\0' <= (v51 as u8))))))))) & 0x8080808080808080;
                        v47 = v45;
                        loop {
                          while v50 == 0 {
                            v55 = &mut v41[1];
                            v51 = *v41;
                            v47 = &mut v47[-0x1e0];
                            v50 = CONCAT17(-(0 <= v51),CONCAT16(-(b'\0' <= (((v51 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v51 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v51 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v51 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v51 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v51 as u64) >> 8) as u8)),-(b'\0' <= (v51 as u8))))))))) & 0x8080808080808080;
                            v41 = v55;
                          }
                          v53 = (v50 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v50 >> 7 & 0xff00ff00ff00ff) << 8;
                          v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
                          v50 = v50 - 1 & v50;
                          v44 -= 1;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtB4_3ops5range5RangeNtCse3SEa0eTeop_9selection10DiffAnchorEECsd3o7nXBhynO_6thread(&mut v47[-(((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) as i32) as i64 * 0x3c + -0x3c]);
                          if !(v44 != 0) {
                            break;
                          }
                        }
                      }
                      v44 = v43 * 0x1e1 + 0x1e9;
                      if v44 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v45[v43 * -0x3c + -0x3c],v44,8);
                      }
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECsd3o7nXBhynO_6thread(&mut v14);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v17);
                    /* kuna: unstructured goto to label_10521b308 */ panic!("kuna: unstructured goto to label_10521b308");
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
}