// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10216a3fc; symbol: __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11finish_turn

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11finish_turn(mut a0: i64, mut a1: *mut u64, mut a2: *mut u64, mut a3: u64, mut a4: *mut i64)
{
  let mut v1: u32; // stack - 0x2d0 | stack - 0xc9c | w22 | w9
  let mut v2: u32; // stack - 0x2cc | stack - 0xca0 | w26 | w8
  let mut v3: i32; // stack - 0x198 | stack - 0x1a0 | stack - 0xc94 | w28 | w8 | w9
  let mut v4: u8; // stack - 0xcb0 | w25 | w5
  let mut v5: u8; // w21 | w8
  let mut v6: u8; // stack - 0xc94 | w2
  let mut v7: u8; // w9
  let mut v8: [u8; 16]; // q0 | ram 0x107dffb04 | ram 0x107dffb11 | stack - 0x174 | stack - 0x178 | stack - 0x180 | stack - 0x2d0 | stack - 0x400 | x1:x0
  let mut v9: [u8; 16]; // q3 | stack - 0x798 | stack - 0x7a0
  let mut v10: [u8; 16]; // q2 | stack - 0x778 | stack - 0x780
  let mut v11: [u8; 16]; // q1 | stack - 0x768 | stack - 0x770
  let mut v12: [u8; 16]; // q4 | stack - 0x748 | stack - 0x750
  let mut v13: [u8; 16]; // q5 | stack - 0x738 | stack - 0x740
  let mut v14: [u8; 16]; // q0 | stack - 0x194 | stack - 0x198 | stack - 0x19c | stack - 0x1a0 | stack - 0xc70 | stack - 0xc90 | x0 | x1 | x8
  let mut v15: [u8; 16]; // q0 | stack - 0x194 | stack - 0x198 | stack - 0x400 | stack - 0x7d0 | x8
  let mut v16: [u8; 16]; // q0 | q1 | stack - 0x194 | stack - 0x198 | stack - 0x19c | stack - 0x1a0 | stack - 0x2d0 | stack - 0x580
  let mut v17: [u8; 16]; // q0 | stack - 0x194 | stack - 0x198 | stack - 0x19c | stack - 0x1a0
  let mut v18: i64; // stack - 0x198 | stack - 0xca8 | x21 | x25 | x8
  let mut v19: [u8; 16]; // q0 | stack - 0x184 | stack - 0x188 | stack - 0x18c | stack - 0x190 | stack - 0x3ec | stack - 0x3f0
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x184 | stack - 0x188 | stack - 0x18c | stack - 0x190 | stack - 0x7c0
  let mut v21: [u8; 16]; // q1 | stack - 0x164 | stack - 0x168 | stack - 0x170 | stack - 0x7c8
  let mut v22: *mut i64; // stack - 0x550 | x0 | x8
  let mut v23: u32; // stack - 0x19c | stack - 0xc98 | w22 | w8
  let mut v24: i32; // stack - 0x198
  let mut v25: u32; // stack - 0x194
  let mut v26: i32; // stack - 0x1a0 | stack - 0xc94 | w28 | w8 | w9
  let mut v27: [u8; 16]; // q0 | q1 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x3f4 | stack - 0x3f8 | stack - 0x3fc | stack - 0x400 | stack - 0x580 | w8 | x0 | x22 | x28 | x8
  let mut v28: [u8; 16]; // q0 | stack - 0xc70
  let mut v29: u64; // d0 | stack - 0x180 | stack - 0x1a0 | stack - 0x850
  let mut v30: u64; // d0 | stack - 0x900
  let mut v31: [u8; 296]; // stack - 0xc40
  let mut v32: i32; // stack - 0x1a0 | stack - 0x400 | w8
  let mut v33: [u8; 24]; // stack - 0xc58
  let mut v34: [i32; 74]; // stack - 0xb10
  let mut v35: u64; // d1 | stack - 0x970 | x10 | x8
  let mut v36: [u8; 200]; // stack - 0x6b0
  let mut v37: u64; // d0 | stack - 0x9e0 | x24 | x8 | x9
  let mut v38: u64; // d0 | stack - 0x880 | w8
  let mut v39: [u8; 16]; // q0 | q1 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x580 | x9
  let mut v40: u64; // stack - 0x2c8 | stack - 0x560 | stack - 0x578 | stack - 0xcb0 | x12 | x28 | x8 | x9
  let mut v41: [u8; 200]; // stack - 0x530
  let mut v42: u64; // d0 | stack - 0x468 | w8
  let mut v43: *mut i64; // q0 | stack - 0x460 | x8
  let mut v44: i64; // stack - 0x350 | x8
  let mut v45: u64; // q0 | stack - 0xec
  let mut v46: u32; // stack - 0x190 | stack - 0x3f0 | w8
  let mut v47: *mut i64; // stack - 0x550 | x0 | x8
  let mut v48: [u8; 104]; // stack - 0x5e8
  let mut v49: *mut i64; // d1 | stack - 0x870 | x8
  let mut v50: *mut i64; // d0 | stack - 0x860 | x8
  let mut v51: i64; // stack - 0x198 | stack - 0xcb8 | tmp_ldxn | x22 | x8 | x9
  let mut v52: u32; // stack - 0x558 | w0 | w25 | w26 | w4 | w8 | w9
  let mut v53: u32; // w0 | w4 | w8
  let mut v54: u64; // stack - 0x2c0 | stack - 0x560 | stack - 0x968 | stack - 0x9e0 | stack - 0xc90 | x0 | x1 | x10 | x19 | x21 | x24 | x28 | x8 | x9
  let mut v55: u64; // stack - 0x560 | stack - 0xc88 | stack - 0xcb0 | x0 | x12 | x8
  let mut v56: *mut u64; // x0
  let mut v57: u64; // x0
  let mut v58: *mut [u8; 16]; // stack - 0xc88 | x0 | x26
  let mut v59: *mut (); // x0 | x22 | x26
  let mut v60: *mut *mut i64; // x0
  let mut v61: *mut i32; // x1
  let mut v62: *mut u64; // d0 | stack - 0x9d8 | x10 | x2 | x21 | x8
  let mut v63: i64; // tmp_ldxn | x1 | x23 | x8 | x9
  let mut v64: *mut *const (); // pc | x9
  let mut v65: i64; // stack - 0x2c8 | x2 | x22 | x24 | x8 | x9
  let mut v66: i64; // x9
  let mut v67: i64; // stack - 0x1a0 | stack - 0x548 | tmp_ldxn | x0 | x1 | x10 | x21 | x25 | x28 | x8 | x9
  let mut v68: i64; // x22
  let mut v69: bool; // w27
  let mut v70: u64; // d0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x3ff | stack - 0x400 | x0 | x22 | x25 | x8 | x9
  let mut v71: u64; // q0 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x3f7 | x28
  let mut v72: [u8; 12]; // w1:x0
  let mut v73: u64; // stack - 0xc60 | stack - 0xc80 | x8
  let mut v74: u64; // stack - 0xc60 | stack - 0xc80 | x8
  let mut v75: u8; // stack - 0xb18
  let mut v76: u8; // stack - 0x9e8
  let mut v77: *mut u64; // q0 | stack - 0x9d8 | x21 | x8
  let mut v78: u64; // d2 | stack - 0x9d0
  let mut v79: u64; // q2 | stack - 0x9c8
  let mut v80: u64; // d2 | stack - 0x9c0
  let mut v81: u64; // q2 | stack - 0x9b8
  let mut v82: u64; // d0 | stack - 0x9b0
  let mut v83: u64; // q0 | stack - 0x9a8
  let mut v84: u64; // d0 | stack - 0x9a0
  let mut v85: u64; // q0 | stack - 0x998
  let mut v86: u64; // d1 | stack - 0x990
  let mut v87: u64; // q1 | stack - 0x988
  let mut v88: u64; // d0 | stack - 0x980
  let mut v89: u64; // q0 | stack - 0x978
  let mut v90: u64; // q1 | stack - 0x968 | x21
  let mut v91: u64; // d2 | stack - 0x960
  let mut v92: u64; // q2 | stack - 0x958
  let mut v93: [u8; 16]; // q3 | stack - 0x950
  let mut v94: u64; // d0 | stack - 0x940
  let mut v95: u64; // q0 | stack - 0x938
  let mut v96: u64; // d2 | stack - 0x930
  let mut v97: u64; // q2 | stack - 0x928
  let mut v98: u64; // d3 | stack - 0x920
  let mut v99: u64; // q3 | stack - 0x918
  let mut v100: [u8; 16]; // q4 | stack - 0x910
  let mut v101: u64; // q0 | stack - 0x8f8
  let mut v102: [u8; 16]; // d1 | q1 | q2 | stack - 0x8f0
  let mut v103: u64; // d0 | stack - 0x8e0
  let mut v104: u64; // q0 | stack - 0x8d8
  let mut v105: u64; // d1 | stack - 0x8d0
  let mut v106: u64; // q1 | stack - 0x8c8
  let mut v107: u64; // d0 | stack - 0x8c0
  let mut v108: u64; // q0 | stack - 0x8b8
  let mut v109: u64; // d1 | stack - 0x8b0
  let mut v110: u64; // q1 | stack - 0x8a8
  let mut v111: u64; // d0 | stack - 0x8a0
  let mut v112: u64; // q0 | stack - 0x898
  let mut v113: u64; // d1 | stack - 0x890
  let mut v114: u64; // q1 | stack - 0x888
  let mut v115: *mut i64; // q0 | stack - 0x878 | w8 | x8
  let mut v116: u64; // q1 | stack - 0x868 | w8
  let mut v117: u64; // q0 | stack - 0x858
  let mut v118: u64; // q0 | stack - 0x178 | stack - 0x198 | stack - 0x848
  let mut v119: u64; // d1 | stack - 0x190 | stack - 0x840
  let mut v120: u64; // q1 | stack - 0x168 | stack - 0x188 | stack - 0x838
  let mut v121: [u8; 16]; // d2 | q0 | q2 | stack - 0x160 | stack - 0x180 | stack - 0x830
  let mut v122: [u8; 16]; // d3 | q1 | q3 | stack - 0x150 | stack - 0x170 | stack - 0x820
  let mut v123: u64; // d0 | stack - 0x140 | stack - 0x810
  let mut v124: u64; // q0 | stack - 0x138 | stack - 0x158 | stack - 0x808
  let mut v125: u64; // d1 | stack - 0x130 | stack - 0x150 | stack - 0x800
  let mut v126: u64; // q1 | stack - 0x128 | stack - 0x148 | stack - 0x7f8
  let mut v127: u64; // d0 | stack - 0x120 | stack - 0x140 | stack - 0x7f0
  let mut v128: u64; // q0 | stack - 0x118 | stack - 0x138 | stack - 0x7e8
  let mut v129: u64; // d1 | stack - 0x110 | stack - 0x130 | stack - 0x7e0
  let mut v130: u64; // q1 | stack - 0x108 | stack - 0x128 | stack - 0x7d8
  let mut v131: u64; // d0 | d2 | stack - 0x7b0 | stack - 0x900
  let mut v132: u64; // q0 | q2 | stack - 0x7a8 | stack - 0x8f8
  let mut v133: u64; // d1 | stack - 0x7a0 | stack - 0x8f0
  let mut v134: u64; // q1 | stack - 0x798 | stack - 0x8e8
  let mut v135: u64; // d0 | stack - 0x790 | stack - 0x8e0
  let mut v136: u64; // q0 | stack - 0x788 | stack - 0x8d8
  let mut v137: u64; // d1 | stack - 0x780 | stack - 0x8d0
  let mut v138: u64; // q1 | stack - 0x778 | stack - 0x8c8
  let mut v139: u64; // d0 | stack - 0x770 | stack - 0x8c0
  let mut v140: u64; // q0 | stack - 0x768 | stack - 0x8b8
  let mut v141: u64; // d1 | d3 | stack - 0x760 | stack - 0x8b0
  let mut v142: u64; // q1 | q3 | stack - 0x758 | stack - 0x8a8
  let mut v143: u64; // d0 | stack - 0x750 | stack - 0x8a0
  let mut v144: u64; // q0 | stack - 0x748 | stack - 0x898
  let mut v145: u64; // d1 | stack - 0x740 | stack - 0x890
  let mut v146: u64; // q1 | stack - 0x738 | stack - 0x888
  let mut v147: u64; // d0 | d2 | stack - 0x730 | stack - 0x850
  let mut v148: u64; // q0 | q2 | stack - 0x728 | stack - 0x848
  let mut v149: u64; // d1 | d3 | stack - 0x720 | stack - 0x840
  let mut v150: u64; // q1 | q3 | stack - 0x718 | stack - 0x838
  let mut v151: u64; // d2 | d4 | stack - 0x710 | stack - 0x830
  let mut v152: u64; // q2 | q4 | stack - 0x708 | stack - 0x828
  let mut v153: u64; // d3 | d5 | stack - 0x700 | stack - 0x820
  let mut v154: u64; // q3 | q5 | stack - 0x6f8 | stack - 0x818
  let mut v155: [u8; 16]; // d1 | q0 | q1 | stack - 0x6f0 | stack - 0x808 | stack - 0x810
  let mut v156: [u8; 16]; // d2 | q1 | q2 | stack - 0x6e0 | stack - 0x7f8 | stack - 0x800
  let mut v157: [u8; 16]; // d3 | q2 | q3 | stack - 0x6d0 | stack - 0x7e8 | stack - 0x7f0
  let mut v158: [u8; 16]; // d4 | q3 | q4 | stack - 0x6c0 | stack - 0x7d8 | stack - 0x7e0
  let mut v159: u64; // d0 | stack - 0x570
  let mut v160: u32; // stack - 0x190 | stack - 0x558 | w25 | w8
  let mut v161: i64; // stack - 0x548 | x1 | x25
  let mut v162: u64; // d0 | stack - 0x540 | stack - 0x7c0
  let mut v163: u64; // q0 | stack - 0x538 | stack - 0x7b8
  let mut v164: u64; // stack - 0x458 | x8
  let mut v165: u32; // stack - 0x19c | stack - 0x3fc
  let mut v166: i32; // stack - 0x198 | stack - 0x3f8
  let mut v167: u32; // stack - 0x194 | stack - 0x3f4
  let mut v168: u32; // stack - 0x190 | stack - 0x3f0
  let mut v169: u32; // stack - 0x18c | stack - 0x3ec
  let mut v170: u64; // stack - 0x3e8
  let mut v171: *mut [u8; 16]; // stack - 0x348 | x0 | x26
  let mut v172: u64; // stack - 0x340
  let mut v173: [u8; 16]; // q0 | stack - 0x2c0 | stack - 0x2c8 | x24 | x28
  let mut v174: [u8; 16]; // q0 | stack - 0x2b0
  let mut v175: u64; // d1 | stack - 0x2a0
  let mut v176: u64; // q1 | stack - 0x298
  let mut v177: u64; // d0 | stack - 0x290
  let mut v178: u64; // q0 | stack - 0x288
  let mut v179: u64; // d1 | stack - 0x280 | stack - 0xcc0 | x0 | x26 | x8
  let mut v180: u64; // q1 | stack - 0x274 | stack - 0x278
  let mut v181: u64; // d0 | stack - 0x270
  let mut v182: u64; // q0 | stack - 0x268
  let mut v183: u64; // d1 | stack - 0x260
  let mut v184: u64; // q1 | stack - 0x258
  let mut v185: u32; // stack - 0x19c | stack - 0xc98 | w22 | w8
  let mut v186: i32; // stack - 0x198 | w8
  let mut v187: u32; // stack - 0x194
  let mut v188: u32; // stack - 0x18c | stack - 0x3ec
  let mut v189: u32; // stack - 0x188
  let mut v190: u32; // stack - 0x184
  let mut v191: u32; // stack - 0x180
  let mut v192: u32; // stack - 0x17c
  let mut v193: u32; // stack - 0x178
  let mut v194: u32; // stack - 0x174
  let mut v195: u64; // d1 | stack - 0x170 | stack - 0x840
  let mut v196: u32; // stack - 0x168
  let mut v197: u32; // stack - 0x164
  let mut v198: u64; // d0 | stack - 0x160 | stack - 0x810
  let mut v199: u32; // stack - 0x158
  let mut v200: u32; // stack - 0x154
  let mut v201: u32; // stack - 0x150
  let mut v202: u32; // stack - 0x14c
  let mut v203: u32; // stack - 0x148
  let mut v204: u32; // stack - 0x144
  let mut v205: u32; // stack - 0x140
  let mut v206: u32; // stack - 0x13c
  let mut v207: u32; // stack - 0x138
  let mut v208: u32; // stack - 0x134
  let mut v209: u32; // stack - 0x130
  let mut v210: u32; // stack - 0x12c
  let mut v211: u32; // stack - 0x128
  let mut v212: u32; // stack - 0x124
  let mut v213: u32; // stack - 0x120
  let mut v214: u32; // stack - 0x11c
  let mut v215: u32; // stack - 0x118
  let mut v216: u32; // stack - 0x114
  let mut v217: u32; // stack - 0x110
  let mut v218: u32; // stack - 0x10c
  let mut v219: u32; // stack - 0x108
  let mut v220: u32; // stack - 0x104
  let mut v221: u32; // stack - 0x100
  let mut v222: u64; // q1 | stack - 0xfc
  let mut v223: u64; // d0 | stack - 0xf4
  let mut v224: u32; // stack - 0xe4 | w9
  
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v26,a0);
  if CONCAT44(v185,v26) != -1 { // branch-flip
    if CONCAT44(v185,v26) == 3 {
      (**((CONCAT44(v187,v186) + 0x20) as *mut *mut *const ()))(CONCAT44(v192,v191),CONCAT44(v188,v46),CONCAT44(v190,v189));
    }
    if *a1 != 0x26 {
      /* kuna: unstructured goto to label_10216a4a0 */ panic!("kuna: unstructured goto to label_10216a4a0");
    }
    v54 = __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread22is_finished_generation(a0,a2,a3);
    v55 = __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns15owns_generation(a0,a2,a3);
    if v54 & 1 == 0 {
      /* kuna: unstructured goto to label_10216a4b8 */ panic!("kuna: unstructured goto to label_10216a4b8");
    }
  }
  else {
// label_10216a4a0:
    v54 = 0;
    v55 = __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns15owns_generation(a0,a2,a3);
// label_10216a4b8:
    if v55 & 1 == 0 {
      if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
        v198 = *((a0 + 0x14c8) as *mut u64);
        v200 = ((*((a0 + 0x14d0) as *mut u64) as u64) >> 0x20) as u32;
        v199 = *((a0 + 0x14d0) as *mut u64) as u32;
        v202 = ((*((a0 + 0x14d8) as *mut u64) as u64) >> 0x20) as u32;
        v201 = *((a0 + 0x14d8) as *mut u64) as u32;
        v204 = ((*((a0 + 0x14e0) as *mut u64) as u64) >> 0x20) as u32;
        v203 = *((a0 + 0x14e0) as *mut u64) as u32;
        v206 = ((*((a0 + 0x14e8) as *mut u64) as u64) >> 0x20) as u32;
        v205 = *((a0 + 0x14e8) as *mut u64) as u32;
        v208 = ((*((a0 + 0x14f0) as *mut u64) as u64) >> 0x20) as u32;
        v207 = *((a0 + 0x14f0) as *mut u64) as u32;
        v210 = ((*((a0 + 0x14f8) as *mut u64) as u64) >> 0x20) as u32;
        v209 = *((a0 + 0x14f8) as *mut u64) as u32;
        v212 = ((*((a0 + 0x1500) as *mut u64) as u64) >> 0x20) as u32;
        v211 = *((a0 + 0x1500) as *mut u64) as u32;
        v185 = ((*((a0 + 0x1488) as *mut u64) as u64) >> 0x20) as u32;
        v26 = *((a0 + 0x1488) as *mut u64) as i32;
        v187 = ((*((a0 + 0x1490) as *mut u64) as u64) >> 0x20) as u32;
        v186 = *((a0 + 0x1490) as *mut u64) as i32;
        v188 = ((*((a0 + 0x1498) as *mut u64) as u64) >> 0x20) as u32;
        v46 = *((a0 + 0x1498) as *mut u64) as u32;
        v190 = ((*((a0 + 0x14a0) as *mut u64) as u64) >> 0x20) as u32;
        v189 = *((a0 + 0x14a0) as *mut u64) as u32;
        v8._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
        v195 = *((a0 + 0x14b8) as *mut u64);
        v194 = SUB164(v8._0_16_,0xc);
        v193 = SUB164(v8._0_16_,8);
        v192 = SUB164(v8._0_16_,4);
        v191 = SUB164(v8._0_16_,0);
        v197 = ((*((a0 + 0x14c0) as *mut u64) as u64) >> 0x20) as u32;
        v196 = *((a0 + 0x14c0) as *mut u64) as u32;
      }
      else {
        v26 = CONCAT31(v26._1_3_,0xff);
      }
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v26,a4);
      v54 = *a1;
      if 0x26 <= v54 {
        return;
      }
      v63 = v54 - 0x20;
      if v54 <= 0x1f {
        v63 = 3;
      }
      if v63 <= 2 {
        if v63 == 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs9gzNNEMJy83_12delta_runner(&mut a1[2]);
          return;
        }
        if v63 == 1 {
          return;
        }
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a1[1]);
        return;
      }
      if v63 == 3 {
        v63 = 0;
        if 0x19 <= v54 {
          v63 = v54 - 0x19;
        }
        if 4 <= ((v63 - 2) as u64) {
          if v63 != 0 { // branch-flip
            v54 = a1[1];
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(v54);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,0x70,8);
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(a1);
          }
        }
        v54 = a1[0xe];
        if v54 != 0xffffffffffffffff {
          v63 = 0;
          if 0x19 <= v54 {
            v63 = v54 - 0x19;
          }
          if 4 <= ((v63 - 2) as u64) {
            if v63 != 0 { // branch-flip
              v54 = a1[0xf];
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(v54);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,0x70,8);
            }
            else {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(&mut a1[0xe]);
            }
          }
        }
        v5 = *(&mut a1[0x2c] as *mut u8);
        v52 = v5 as u32 - 0x1a;
        if v5 <= 0x19 {
          v52 = 1;
        }
        if v52 == 0 {
          return;
        }
        if v52 & 0xff != 1 { // branch-flip
          if *(&mut a1[0x2d] as *mut u8) <= 0x18 {
            return;
          }
          v63 = *(a1[0x2e] as *mut i64);
          *(a1[0x2e] as *mut i64) = v63 + -1;
          LORelease();
          if v63 != 1 {
            return;
          }
          a1 = &mut a1[0x2e];
        }
        else {
          if 0x19 <= v5 {
            v63 = *(a1[0x2d] as *mut i64);
            *(a1[0x2d] as *mut i64) = v63 + -1;
            LORelease();
            if v63 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut a1[0x2d]);
            }
          }
          if *(&mut a1[0x2f] as *mut u8) <= 0x18 {
            return;
          }
          v63 = *(a1[0x30] as *mut i64);
          *(a1[0x30] as *mut i64) = v63 + -1;
          LORelease();
          if v63 != 1 {
            return;
          }
          a1 = &mut a1[0x30];
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a1);
        return;
      }
      v54 = a1[1];
      if v54 == 0 {
        return;
      }
      v55 = a1[2];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v54,1); // return-dupe
      return;
    }
  }
  if *((a0 + 0x1510) as *mut i32) != -1 {
    *((a0 + 0x15b8) as *mut i64) = *((a0 + 0x15b8) as *mut i64) + 1;
  }
  v55 = *a1;
  v63 = v55 - 0x26;
  if v55 <= 0x25 {
    v63 = 2;
  }
  if (v63 == 0 || (((v63 != 1 && (0x20 <= v55)) && (v55 & 0x3e == 0x24)))) {
    v69 = 1;
    if 0x26 <= v55 {
      /* kuna: unstructured goto to label_10216a628 */ panic!("kuna: unstructured goto to label_10216a628");
    }
// label_10216a5bc:
    v63 = v55 - 0x20;
    if v55 <= 0x1f {
      v63 = 3;
    }
    if ((v63 - 4) as u64) <= 1 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26,&mut a1[1]);
      v14._4_4_ = v185;
      v14._0_4_ = v26;
      v14._8_4_ = v186;
      v14._12_4_ = v187;
      v74 = CONCAT44(v188,v46);
// label_10216a668:
      v73 = v74;
      if v14._0_8_ != -1 {
// label_10216a6b4:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v27,v14);
        v198 = a2[8];
        v200 = ((a2[9] as u64) >> 0x20) as u32;
        v199 = a2[9] as u32;
        v202 = ((a2[10] as u64) >> 0x20) as u32;
        v201 = a2[10] as u32;
        v204 = ((a2[0xb] as u64) >> 0x20) as u32;
        v203 = a2[0xb] as u32;
        v206 = ((a2[0xc] as u64) >> 0x20) as u32;
        v205 = a2[0xc] as u32;
        v208 = ((a2[0xd] as u64) >> 0x20) as u32;
        v207 = a2[0xd] as u32;
        v210 = ((a2[0xe] as u64) >> 0x20) as u32;
        v209 = a2[0xe] as u32;
        v212 = ((a2[0xf] as u64) >> 0x20) as u32;
        v211 = a2[0xf] as u32;
        v185 = ((*a2 as u64) >> 0x20) as u32;
        v26 = *a2 as i32;
        v187 = ((a2[1] as u64) >> 0x20) as u32;
        v186 = a2[1] as i32;
        v188 = ((a2[2] as u64) >> 0x20) as u32;
        v46 = a2[2] as u32;
        v190 = ((a2[3] as u64) >> 0x20) as u32;
        v189 = a2[3] as u32;
        v8._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
        v21._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
        v194 = SUB164(v8._0_16_,0xc);
        v193 = SUB164(v8._0_16_,8);
        v192 = SUB164(v8._0_16_,4);
        v191 = SUB164(v8._0_16_,0);
        v197 = SUB164(v21._0_16_,0xc);
        v196 = SUB164(v21._0_16_,8);
        v195 = SUB168(v21._0_16_,0);
        __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread32retain_failed_subthread_response(a0,&mut v26,a3,v27);
      }
      /* kuna: unstructured goto to label_10216a704 */ panic!("kuna: unstructured goto to label_10216a704");
    }
    if v63 != 1 {
      if v63 != 2 {
        /* kuna: unstructured goto to label_10216a628 */ panic!("kuna: unstructured goto to label_10216a628");
      }
      v27._0_8_ = &mut a1[1] as u64;
      v185 = ((v27 as u64) >> 0x20) as u32;
      v26 = v27 as i32;
      v187 = 1;
      v186 = 0x22c3810;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v28,0x107dffb19,&mut v26);
      v14._0_16_ = v28._0_16_;
      /* kuna: unstructured goto to label_10216a668 */ panic!("kuna: unstructured goto to label_10216a668");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
    if v58 != core::ptr::null_mut__ {
      v8._13_3_ = dat_107dffb11;
      v8._0_13_ = dat_107dffb04;
      *v58 = v8._0_16_;
      *(&mut (*v58)[0xd] as *mut u64) = CONCAT53(dat_107dffb14,dat_107dffb11);
      v14._8_8_ = v58 as u64;
      v14._0_8_ = 0x15;
      v73 = 0x15;
      /* kuna: unstructured goto to label_10216a6b4 */ panic!("kuna: unstructured goto to label_10216a6b4");
    }
// label_10216c0cc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextattempted_to_dereference_an_ArenaRef_after_its_Arena_was_cleared_,0x34,0x109626a90); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v69 = 0;
  if v55 <= 0x25 {
    /* kuna: unstructured goto to label_10216a5bc */ panic!("kuna: unstructured goto to label_10216a5bc");
  }
// label_10216a628:
  v14._0_8_ = 0xffffffffffffffff;
// label_10216a704:
  v55 = *a1;
  v63 = v55 - 0x26;
  if v55 <= 0x25 {
    v63 = 2;
  }
  if v63 != 2 { // branch-flip
    if v63 != 1 { // branch-flip
      v3 = *((a0 + 0x1510) as *mut i32);
      *((a0 + 0x1510) as *mut u32) = 0xffffffff;
      if v3 != -1 {
        v222 = *((a0 + 0x15ac) as *mut u64);
        v217 = ((*((a0 + 0x1594) as *mut u64) as u64) >> 0x20) as u32;
        v216 = *((a0 + 0x1594) as *mut u64) as u32;
        v219 = ((*((a0 + 0x159c) as *mut u64) as u64) >> 0x20) as u32;
        v218 = *((a0 + 0x159c) as *mut u64) as u32;
        v221 = ((*((a0 + 0x15a4) as *mut u64) as u64) >> 0x20) as u32;
        v220 = *((a0 + 0x15a4) as *mut u64) as u32;
        v223 = *((a0 + 0x15b4) as *mut u64);
        v45 = *((a0 + 0x15bc) as *mut u64);
        v201 = ((*((a0 + 0x1554) as *mut u64) as u64) >> 0x20) as u32;
        v200 = *((a0 + 0x1554) as *mut u64) as u32;
        v203 = ((*((a0 + 0x155c) as *mut u64) as u64) >> 0x20) as u32;
        v202 = *((a0 + 0x155c) as *mut u64) as u32;
        v205 = ((*((a0 + 0x1564) as *mut u64) as u64) >> 0x20) as u32;
        v204 = *((a0 + 0x1564) as *mut u64) as u32;
        v207 = ((*((a0 + 0x156c) as *mut u64) as u64) >> 0x20) as u32;
        v206 = *((a0 + 0x156c) as *mut u64) as u32;
        v209 = ((*((a0 + 0x1574) as *mut u64) as u64) >> 0x20) as u32;
        v208 = *((a0 + 0x1574) as *mut u64) as u32;
        v211 = ((*((a0 + 0x157c) as *mut u64) as u64) >> 0x20) as u32;
        v210 = *((a0 + 0x157c) as *mut u64) as u32;
        v213 = ((*((a0 + 0x1584) as *mut u64) as u64) >> 0x20) as u32;
        v212 = *((a0 + 0x1584) as *mut u64) as u32;
        v215 = ((*((a0 + 0x158c) as *mut u64) as u64) >> 0x20) as u32;
        v214 = *((a0 + 0x158c) as *mut u64) as u32;
        v46 = ((*((a0 + 0x1514) as *mut u64) as u64) >> 0x20) as u32;
        v187 = *((a0 + 0x1514) as *mut u64) as u32;
        v189 = ((*((a0 + 0x151c) as *mut u64) as u64) >> 0x20) as u32;
        v188 = *((a0 + 0x151c) as *mut u64) as u32;
        v191 = ((*((a0 + 0x1524) as *mut u64) as u64) >> 0x20) as u32;
        v190 = *((a0 + 0x1524) as *mut u64) as u32;
        v193 = ((*((a0 + 0x152c) as *mut u64) as u64) >> 0x20) as u32;
        v192 = *((a0 + 0x152c) as *mut u64) as u32;
        v8._0_16_ = *((a0 + 0x1534) as *mut [u8; 16]);
        v21._0_16_ = *((a0 + 0x1544) as *mut [u8; 16]);
        v196 = SUB164(v8._0_16_,0xc);
        v195 = SUB168(v8._0_16_,4);
        v194 = SUB164(v8._0_16_,0);
        v185 = ((*((a0 + 0x1508) as *mut u64) as u64) >> 0x20) as u32;
        v26 = *((a0 + 0x1508) as *mut u64) as i32;
        v224 = *((a0 + 0x15c4) as *mut u32);
        v199 = SUB164(v21._0_16_,0xc);
        v198 = SUB168(v21._0_16_,4);
        v197 = SUB164(v21._0_16_,0);
        v186 = v3;
        __RNvMNtCs9gzNNEMJy83_12delta_runner14turn_telemetryNtB2_24TurnTelemetryAccumulator16report_completed(&mut v26,a0);
      }
      if v54 & 1 == 0 {
        __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread20clear_own_generation(a0);
      }
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns14end_generation(a0,a2,a4);
      v200 = ((a2[8] as u64) >> 0x20) as u32;
      v199 = a2[8] as u32;
      v202 = ((a2[9] as u64) >> 0x20) as u32;
      v201 = a2[9] as u32;
      v204 = ((a2[10] as u64) >> 0x20) as u32;
      v203 = a2[10] as u32;
      v206 = ((a2[0xb] as u64) >> 0x20) as u32;
      v205 = a2[0xb] as u32;
      v208 = ((a2[0xc] as u64) >> 0x20) as u32;
      v207 = a2[0xc] as u32;
      v210 = ((a2[0xd] as u64) >> 0x20) as u32;
      v209 = a2[0xd] as u32;
      v212 = ((a2[0xe] as u64) >> 0x20) as u32;
      v211 = a2[0xe] as u32;
      v214 = ((a2[0xf] as u64) >> 0x20) as u32;
      v213 = a2[0xf] as u32;
      v187 = ((*a2 as u64) >> 0x20) as u32;
      v186 = *a2 as i32;
      v188 = ((a2[1] as u64) >> 0x20) as u32;
      v46 = a2[1] as u32;
      v190 = ((a2[2] as u64) >> 0x20) as u32;
      v189 = a2[2] as u32;
      v192 = ((a2[3] as u64) >> 0x20) as u32;
      v191 = a2[3] as u32;
      v8._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
      v21._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      v195 = SUB168(v8._0_16_,8);
      v194 = SUB164(v8._0_16_,4);
      v193 = SUB164(v8._0_16_,0);
      v198 = SUB168(v21._0_16_,8);
      v197 = SUB164(v21._0_16_,4);
      v196 = SUB164(v21._0_16_,0);
      v26 = CONCAT31(v26._1_3_,2);
      (**((*((a0 + 0x15d0) as *mut i64) + 0x80) as *mut *mut *const ()))(*((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v26,*a4);
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v26,a0);
      if CONCAT44(v185,v26) != -1 {
        if CONCAT44(v185,v26) == 3 {
          (**((CONCAT44(v187,v186) + 0x20) as *mut *mut *const ()))(CONCAT44(v192,v191),CONCAT44(v188,v46),CONCAT44(v190,v189));
        }
        __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns31deliver_saved_subthread_reports(a0,a4);
      }
    }
    else {
      if *((a0 + 0x1510) as *mut i32) != -1 {
        v63 = **((a0 + 0x1518) as *mut *mut i64);
        **((a0 + 0x1518) as *mut *mut i64) = v63 + -1;
        LORelease();
        if v63 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1518);
        }
      }
      *((a0 + 0x1510) as *mut u32) = 0xffffffff;
      if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
        v198 = *((a0 + 0x14c8) as *mut u64);
        v200 = ((*((a0 + 0x14d0) as *mut u64) as u64) >> 0x20) as u32;
        v199 = *((a0 + 0x14d0) as *mut u64) as u32;
        v202 = ((*((a0 + 0x14d8) as *mut u64) as u64) >> 0x20) as u32;
        v201 = *((a0 + 0x14d8) as *mut u64) as u32;
        v204 = ((*((a0 + 0x14e0) as *mut u64) as u64) >> 0x20) as u32;
        v203 = *((a0 + 0x14e0) as *mut u64) as u32;
        v206 = ((*((a0 + 0x14e8) as *mut u64) as u64) >> 0x20) as u32;
        v205 = *((a0 + 0x14e8) as *mut u64) as u32;
        v208 = ((*((a0 + 0x14f0) as *mut u64) as u64) >> 0x20) as u32;
        v207 = *((a0 + 0x14f0) as *mut u64) as u32;
        v210 = ((*((a0 + 0x14f8) as *mut u64) as u64) >> 0x20) as u32;
        v209 = *((a0 + 0x14f8) as *mut u64) as u32;
        v212 = ((*((a0 + 0x1500) as *mut u64) as u64) >> 0x20) as u32;
        v211 = *((a0 + 0x1500) as *mut u64) as u32;
        v185 = ((*((a0 + 0x1488) as *mut u64) as u64) >> 0x20) as u32;
        v26 = *((a0 + 0x1488) as *mut u64) as i32;
        v187 = ((*((a0 + 0x1490) as *mut u64) as u64) >> 0x20) as u32;
        v186 = *((a0 + 0x1490) as *mut u64) as i32;
        v188 = ((*((a0 + 0x1498) as *mut u64) as u64) >> 0x20) as u32;
        v46 = *((a0 + 0x1498) as *mut u64) as u32;
        v190 = ((*((a0 + 0x14a0) as *mut u64) as u64) >> 0x20) as u32;
        v189 = *((a0 + 0x14a0) as *mut u64) as u32;
        v8._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
        v195 = *((a0 + 0x14b8) as *mut u64);
        v194 = SUB164(v8._0_16_,0xc);
        v193 = SUB164(v8._0_16_,8);
        v192 = SUB164(v8._0_16_,4);
        v191 = SUB164(v8._0_16_,0);
        v197 = ((*((a0 + 0x14c0) as *mut u64) as u64) >> 0x20) as u32;
        v196 = *((a0 + 0x14c0) as *mut u64) as u32;
      }
      else {
        v26 = CONCAT31(v26._1_3_,0xff);
      }
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v26,a4);
    }
  }
  else {
    v63 = v55 - 0x20;
    if v55 <= 0x1f {
      v63 = 3;
    }
    if 3 <= v63 { // branch-flip
      if v63 != 3 { // branch-flip
        if v63 != 4 {
          v8._0_16_ = *(&mut a1[1] as *mut [u8; 16]);
          v167 = SUB164(v8._0_16_,0xc);
          v166 = SUB164(v8._0_16_,8);
          v165 = SUB164(v8._0_16_,4);
          v32 = SUB164(v8._0_16_,0);
          v169 = (a1[3] >> 0x20) as u32;
          v168 = a1[3] as u32;
          v5 = *(&mut a1[4] as *mut u8);
          v3 = *((a0 + 0x1510) as *mut i32);
          *((a0 + 0x1510) as *mut u32) = 0xffffffff;
          if v3 != -1 {
            v222 = *((a0 + 0x15ac) as *mut u64);
            v217 = ((*((a0 + 0x1594) as *mut u64) as u64) >> 0x20) as u32;
            v216 = *((a0 + 0x1594) as *mut u64) as u32;
            v219 = ((*((a0 + 0x159c) as *mut u64) as u64) >> 0x20) as u32;
            v218 = *((a0 + 0x159c) as *mut u64) as u32;
            v221 = ((*((a0 + 0x15a4) as *mut u64) as u64) >> 0x20) as u32;
            v220 = *((a0 + 0x15a4) as *mut u64) as u32;
            v223 = *((a0 + 0x15b4) as *mut u64);
            v45 = *((a0 + 0x15bc) as *mut u64);
            v201 = ((*((a0 + 0x1554) as *mut u64) as u64) >> 0x20) as u32;
            v200 = *((a0 + 0x1554) as *mut u64) as u32;
            v203 = ((*((a0 + 0x155c) as *mut u64) as u64) >> 0x20) as u32;
            v202 = *((a0 + 0x155c) as *mut u64) as u32;
            v205 = ((*((a0 + 0x1564) as *mut u64) as u64) >> 0x20) as u32;
            v204 = *((a0 + 0x1564) as *mut u64) as u32;
            v207 = ((*((a0 + 0x156c) as *mut u64) as u64) >> 0x20) as u32;
            v206 = *((a0 + 0x156c) as *mut u64) as u32;
            v209 = ((*((a0 + 0x1574) as *mut u64) as u64) >> 0x20) as u32;
            v208 = *((a0 + 0x1574) as *mut u64) as u32;
            v211 = ((*((a0 + 0x157c) as *mut u64) as u64) >> 0x20) as u32;
            v210 = *((a0 + 0x157c) as *mut u64) as u32;
            v213 = ((*((a0 + 0x1584) as *mut u64) as u64) >> 0x20) as u32;
            v212 = *((a0 + 0x1584) as *mut u64) as u32;
            v215 = ((*((a0 + 0x158c) as *mut u64) as u64) >> 0x20) as u32;
            v214 = *((a0 + 0x158c) as *mut u64) as u32;
            v46 = ((*((a0 + 0x1514) as *mut u64) as u64) >> 0x20) as u32;
            v187 = *((a0 + 0x1514) as *mut u64) as u32;
            v189 = ((*((a0 + 0x151c) as *mut u64) as u64) >> 0x20) as u32;
            v188 = *((a0 + 0x151c) as *mut u64) as u32;
            v191 = ((*((a0 + 0x1524) as *mut u64) as u64) >> 0x20) as u32;
            v190 = *((a0 + 0x1524) as *mut u64) as u32;
            v193 = ((*((a0 + 0x152c) as *mut u64) as u64) >> 0x20) as u32;
            v192 = *((a0 + 0x152c) as *mut u64) as u32;
            v8._0_16_ = *((a0 + 0x1534) as *mut [u8; 16]);
            v21._0_16_ = *((a0 + 0x1544) as *mut [u8; 16]);
            v196 = SUB164(v8._0_16_,0xc);
            v195 = SUB168(v8._0_16_,4);
            v194 = SUB164(v8._0_16_,0);
            v185 = ((*((a0 + 0x1508) as *mut u64) as u64) >> 0x20) as u32;
            v26 = *((a0 + 0x1508) as *mut u64) as i32;
            v224 = *((a0 + 0x15c4) as *mut u32);
            v199 = SUB164(v21._0_16_,0xc);
            v198 = SUB168(v21._0_16_,4);
            v197 = SUB164(v21._0_16_,0);
            v27._0_8_ = 0xffffffffffffffff;
            v65 = *((a0 + 0x15c8) as *mut i64);
            v67 = *((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64);
            v63 = *a4;
            v64 = *((*((a0 + 0x15d0) as *mut i64) + 0x58) as *mut *mut *const ());
            v186 = v3;
            v52 = (*v64)(v65 + (v67 - 1 & 0xfffffffffffffff0) + 0x10,v63) & 0xff;
            if v52 != 2 {
              v52 = 0;
            }
            __RNvMNtCs9gzNNEMJy83_12delta_runner14turn_telemetryNtB2_24TurnTelemetryAccumulator13report_failed(&mut v26,a0,0xc,v27,v52,0);
          }
          if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
            v198 = *((a0 + 0x14c8) as *mut u64);
            v200 = ((*((a0 + 0x14d0) as *mut u64) as u64) >> 0x20) as u32;
            v199 = *((a0 + 0x14d0) as *mut u64) as u32;
            v202 = ((*((a0 + 0x14d8) as *mut u64) as u64) >> 0x20) as u32;
            v201 = *((a0 + 0x14d8) as *mut u64) as u32;
            v204 = ((*((a0 + 0x14e0) as *mut u64) as u64) >> 0x20) as u32;
            v203 = *((a0 + 0x14e0) as *mut u64) as u32;
            v206 = ((*((a0 + 0x14e8) as *mut u64) as u64) >> 0x20) as u32;
            v205 = *((a0 + 0x14e8) as *mut u64) as u32;
            v208 = ((*((a0 + 0x14f0) as *mut u64) as u64) >> 0x20) as u32;
            v207 = *((a0 + 0x14f0) as *mut u64) as u32;
            v210 = ((*((a0 + 0x14f8) as *mut u64) as u64) >> 0x20) as u32;
            v209 = *((a0 + 0x14f8) as *mut u64) as u32;
            v212 = ((*((a0 + 0x1500) as *mut u64) as u64) >> 0x20) as u32;
            v211 = *((a0 + 0x1500) as *mut u64) as u32;
            v185 = ((*((a0 + 0x1488) as *mut u64) as u64) >> 0x20) as u32;
            v26 = *((a0 + 0x1488) as *mut u64) as i32;
            v187 = ((*((a0 + 0x1490) as *mut u64) as u64) >> 0x20) as u32;
            v186 = *((a0 + 0x1490) as *mut u64) as i32;
            v188 = ((*((a0 + 0x1498) as *mut u64) as u64) >> 0x20) as u32;
            v46 = *((a0 + 0x1498) as *mut u64) as u32;
            v190 = ((*((a0 + 0x14a0) as *mut u64) as u64) >> 0x20) as u32;
            v189 = *((a0 + 0x14a0) as *mut u64) as u32;
            v8._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
            v195 = *((a0 + 0x14b8) as *mut u64);
            v194 = SUB164(v8._0_16_,0xc);
            v193 = SUB164(v8._0_16_,8);
            v192 = SUB164(v8._0_16_,4);
            v191 = SUB164(v8._0_16_,0);
            v197 = ((*((a0 + 0x14c0) as *mut u64) as u64) >> 0x20) as u32;
            v196 = *((a0 + 0x14c0) as *mut u64) as u32;
          }
          else {
            v26 = CONCAT31(v26._1_3_,0xff);
          }
          __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v26,a4);
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs9gzNNEMJy83_12delta_runner(v34,&mut v32,0x1096105a8);
          if (v5 ^ 0xff) & 6 != 0 {
            v76 = 0;
          }
          v63 = *((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0);
          v65 = *a4;
          v64 = *((*((a0 + 0x15d0) as *mut i64) + 0x70) as *mut *mut *const ());
          v61 = v34;
          /* kuna: unstructured goto to label_10216b03c */ panic!("kuna: unstructured goto to label_10216b03c");
        }
        v8._0_16_ = *(&mut a1[1] as *mut [u8; 16]);
        v167 = SUB164(v8._0_16_,0xc);
        v166 = SUB164(v8._0_16_,8);
        v165 = SUB164(v8._0_16_,4);
        v32 = SUB164(v8._0_16_,0);
        v169 = (a1[3] >> 0x20) as u32;
        v168 = a1[3] as u32;
        v3 = *((a0 + 0x1510) as *mut i32);
        *((a0 + 0x1510) as *mut u32) = 0xffffffff;
        if v3 != -1 {
          v222 = *((a0 + 0x15ac) as *mut u64);
          v217 = ((*((a0 + 0x1594) as *mut u64) as u64) >> 0x20) as u32;
          v216 = *((a0 + 0x1594) as *mut u64) as u32;
          v219 = ((*((a0 + 0x159c) as *mut u64) as u64) >> 0x20) as u32;
          v218 = *((a0 + 0x159c) as *mut u64) as u32;
          v221 = ((*((a0 + 0x15a4) as *mut u64) as u64) >> 0x20) as u32;
          v220 = *((a0 + 0x15a4) as *mut u64) as u32;
          v223 = *((a0 + 0x15b4) as *mut u64);
          v45 = *((a0 + 0x15bc) as *mut u64);
          v201 = ((*((a0 + 0x1554) as *mut u64) as u64) >> 0x20) as u32;
          v200 = *((a0 + 0x1554) as *mut u64) as u32;
          v203 = ((*((a0 + 0x155c) as *mut u64) as u64) >> 0x20) as u32;
          v202 = *((a0 + 0x155c) as *mut u64) as u32;
          v205 = ((*((a0 + 0x1564) as *mut u64) as u64) >> 0x20) as u32;
          v204 = *((a0 + 0x1564) as *mut u64) as u32;
          v207 = ((*((a0 + 0x156c) as *mut u64) as u64) >> 0x20) as u32;
          v206 = *((a0 + 0x156c) as *mut u64) as u32;
          v209 = ((*((a0 + 0x1574) as *mut u64) as u64) >> 0x20) as u32;
          v208 = *((a0 + 0x1574) as *mut u64) as u32;
          v211 = ((*((a0 + 0x157c) as *mut u64) as u64) >> 0x20) as u32;
          v210 = *((a0 + 0x157c) as *mut u64) as u32;
          v213 = ((*((a0 + 0x1584) as *mut u64) as u64) >> 0x20) as u32;
          v212 = *((a0 + 0x1584) as *mut u64) as u32;
          v215 = ((*((a0 + 0x158c) as *mut u64) as u64) >> 0x20) as u32;
          v214 = *((a0 + 0x158c) as *mut u64) as u32;
          v46 = ((*((a0 + 0x1514) as *mut u64) as u64) >> 0x20) as u32;
          v187 = *((a0 + 0x1514) as *mut u64) as u32;
          v189 = ((*((a0 + 0x151c) as *mut u64) as u64) >> 0x20) as u32;
          v188 = *((a0 + 0x151c) as *mut u64) as u32;
          v191 = ((*((a0 + 0x1524) as *mut u64) as u64) >> 0x20) as u32;
          v190 = *((a0 + 0x1524) as *mut u64) as u32;
          v193 = ((*((a0 + 0x152c) as *mut u64) as u64) >> 0x20) as u32;
          v192 = *((a0 + 0x152c) as *mut u64) as u32;
          v8._0_16_ = *((a0 + 0x1534) as *mut [u8; 16]);
          v21._0_16_ = *((a0 + 0x1544) as *mut [u8; 16]);
          v196 = SUB164(v8._0_16_,0xc);
          v195 = SUB168(v8._0_16_,4);
          v194 = SUB164(v8._0_16_,0);
          v185 = ((*((a0 + 0x1508) as *mut u64) as u64) >> 0x20) as u32;
          v26 = *((a0 + 0x1508) as *mut u64) as i32;
          v224 = *((a0 + 0x15c4) as *mut u32);
          v199 = SUB164(v21._0_16_,0xc);
          v198 = SUB168(v21._0_16_,4);
          v197 = SUB164(v21._0_16_,0);
          v27._0_8_ = 0xffffffffffffffff;
          v65 = *((a0 + 0x15c8) as *mut i64);
          v67 = *((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64);
          v63 = *a4;
          v64 = *((*((a0 + 0x15d0) as *mut i64) + 0x58) as *mut *mut *const ());
          v186 = v3;
          v52 = (*v64)(v65 + (v67 - 1 & 0xfffffffffffffff0) + 0x10,v63) & 0xff;
          if v52 != 2 {
            v52 = 0;
          }
          __RNvMNtCs9gzNNEMJy83_12delta_runner14turn_telemetryNtB2_24TurnTelemetryAccumulator13report_failed(&mut v26,a0,0xb,v27,v52,0);
        }
        if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
          v198 = *((a0 + 0x14c8) as *mut u64);
          v200 = ((*((a0 + 0x14d0) as *mut u64) as u64) >> 0x20) as u32;
          v199 = *((a0 + 0x14d0) as *mut u64) as u32;
          v202 = ((*((a0 + 0x14d8) as *mut u64) as u64) >> 0x20) as u32;
          v201 = *((a0 + 0x14d8) as *mut u64) as u32;
          v204 = ((*((a0 + 0x14e0) as *mut u64) as u64) >> 0x20) as u32;
          v203 = *((a0 + 0x14e0) as *mut u64) as u32;
          v206 = ((*((a0 + 0x14e8) as *mut u64) as u64) >> 0x20) as u32;
          v205 = *((a0 + 0x14e8) as *mut u64) as u32;
          v208 = ((*((a0 + 0x14f0) as *mut u64) as u64) >> 0x20) as u32;
          v207 = *((a0 + 0x14f0) as *mut u64) as u32;
          v210 = ((*((a0 + 0x14f8) as *mut u64) as u64) >> 0x20) as u32;
          v209 = *((a0 + 0x14f8) as *mut u64) as u32;
          v212 = ((*((a0 + 0x1500) as *mut u64) as u64) >> 0x20) as u32;
          v211 = *((a0 + 0x1500) as *mut u64) as u32;
          v185 = ((*((a0 + 0x1488) as *mut u64) as u64) >> 0x20) as u32;
          v26 = *((a0 + 0x1488) as *mut u64) as i32;
          v187 = ((*((a0 + 0x1490) as *mut u64) as u64) >> 0x20) as u32;
          v186 = *((a0 + 0x1490) as *mut u64) as i32;
          v188 = ((*((a0 + 0x1498) as *mut u64) as u64) >> 0x20) as u32;
          v46 = *((a0 + 0x1498) as *mut u64) as u32;
          v190 = ((*((a0 + 0x14a0) as *mut u64) as u64) >> 0x20) as u32;
          v189 = *((a0 + 0x14a0) as *mut u64) as u32;
          v8._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
          v195 = *((a0 + 0x14b8) as *mut u64);
          v194 = SUB164(v8._0_16_,0xc);
          v193 = SUB164(v8._0_16_,8);
          v192 = SUB164(v8._0_16_,4);
          v191 = SUB164(v8._0_16_,0);
          v197 = ((*((a0 + 0x14c0) as *mut u64) as u64) >> 0x20) as u32;
          v196 = *((a0 + 0x14c0) as *mut u64) as u32;
        }
        else {
          v26 = CONCAT31(v26._1_3_,0xff);
        }
        __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v26,a4);
        v63 = *((a0 + 0x15c8) as *mut i64);
        v67 = *((a0 + 0x15d0) as *mut i64);
        v65 = *((v67 + 0x10) as *mut i64);
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs9gzNNEMJy83_12delta_runner(v31,&mut v32,0x109610590);
        v75 = 0;
        (**((v67 + 0x70) as *mut *mut *const ()))(v63 + (v65 - 1 & 0xfffffffffffffff0) + 0x10,v31,*a4);
      }
      else {
        v84 = a1[8];
        v85 = a1[9];
        v86 = a1[10];
        v87 = a1[0xb];
        v88 = a1[0xc];
        v89 = a1[0xd];
        v35 = a1[0xe];
        v90 = a1[0xf];
        v37 = *a1;
        v77 = a1[1] as *mut u64;
        v78 = a1[2];
        v79 = a1[3];
        v80 = a1[4];
        v81 = a1[5];
        v82 = a1[6];
        v83 = a1[7];
        v94 = a1[0x14];
        v95 = a1[0x15];
        v96 = a1[0x16];
        v97 = a1[0x17];
        v98 = a1[0x18];
        v99 = a1[0x19];
        v100._0_16_ = *(&mut a1[0x1a] as *mut [u8; 16]);
        v91 = a1[0x10];
        v92 = a1[0x11];
        v93._0_16_ = *(&mut a1[0x12] as *mut [u8; 16]);
        v4 = *(&mut a1[0x32] as *mut u8);
        v107 = a1[0x24];
        v108 = a1[0x25];
        v109 = a1[0x26];
        v110 = a1[0x27];
        v111 = a1[0x28];
        v112 = a1[0x29];
        v113 = a1[0x2a];
        v114 = a1[0x2b];
        v30 = a1[0x1c];
        v101 = a1[0x1d];
        v102._0_16_ = *(&mut a1[0x1e] as *mut [u8; 16]);
        v103 = a1[0x20];
        v104 = a1[0x21];
        v105 = a1[0x22];
        v106 = a1[0x23];
        v38 = a1[0x2c];
        v115 = a1[0x2d] as *mut i64;
        v49 = a1[0x2e] as *mut i64;
        v116 = a1[0x2f];
        v50 = a1[0x30] as *mut i64;
        v117 = a1[0x31];
        v123 = a2[8];
        v124 = a2[9];
        v125 = a2[10];
        v126 = a2[0xb];
        v127 = a2[0xc];
        v128 = a2[0xd];
        v129 = a2[0xe];
        v130 = a2[0xf];
        v29 = *a2;
        v118 = a2[1];
        v119 = a2[2];
        v120 = a2[3];
        v121._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
        v122._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
        v63 = *a4;
        __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns27complete_streaming_thinking(*((*((a0 + 0x15d8) as *mut i64) + 0x58) as *mut u64),v63);
        __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns16recovery_harness(&mut v26,a0,&mut v29,v63);
        if v46 as u8 != 0x2 { // branch-flip
          v62 = CONCAT44(v185,v26) as *mut u64;
          v15._8_4_ = v186;
          v15._0_8_ = v62 as u64;
          v15._12_4_ = v187;
          if v37 != 0x1d {
            /* kuna: unstructured goto to label_10216b200 */ panic!("kuna: unstructured goto to label_10216b200");
          }
          v54 = *v62;
          *v62 = v54 + 1;
          if 0xffffffffffffffff <= v54 {
            (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          v167 = v187;
          v166 = v186;
          v165 = v185;
          v32 = v26;
          v65 = *((a0 + 0x15c8) as *mut i64);
          v67 = *((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64);
          v64 = *((*((a0 + 0x15d0) as *mut i64) + 0x60) as *mut *mut *const ());
          if (*v64)(v65 + (v67 - 1 & 0xfffffffffffffff0) + 0x10,a0,&mut v29,v63) & 1 == 0 {
            v65 = *(CONCAT44(v165,v32) as *mut i64) + -1;
            *(CONCAT44(v165,v32) as *mut i64) = v65;
            if v65 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL1_NtCsd3o7nXBhynO_6thread6ThreadQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBO_6result6ResultNtNtCs9gzNNEMJy83_12delta_runner18interactive_shells27InteractiveShellEnvironmentNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_E9drop_slowB48_(&mut v32);
            }
            /* kuna: unstructured goto to label_10216b200 */ panic!("kuna: unstructured goto to label_10216b200");
          }
          v187 = 0;
          v186 = 0;
          v185 = 0;
          v26 = 2;
          (**((*((a0 + 0x15d0) as *mut i64) + 0x70) as *mut *mut *const ()))(*((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v26,v63);
          v27._4_4_ = v165;
          v27._0_4_ = v32;
          v27._12_4_ = v167;
          v27._8_4_ = v166;
          v198 = v123;
          v200 = ((v124 as u64) >> 0x20) as u32;
          v199 = v124 as u32;
          v202 = ((v125 as u64) >> 0x20) as u32;
          v201 = v125 as u32;
          v204 = ((v126 as u64) >> 0x20) as u32;
          v203 = v126 as u32;
          v206 = ((v127 as u64) >> 0x20) as u32;
          v205 = v127 as u32;
          v208 = ((v128 as u64) >> 0x20) as u32;
          v207 = v128 as u32;
          v210 = ((v129 as u64) >> 0x20) as u32;
          v209 = v129 as u32;
          v212 = ((v130 as u64) >> 0x20) as u32;
          v211 = v130 as u32;
          v185 = ((v29 as u64) >> 0x20) as u32;
          v26 = v29 as i32;
          v187 = ((v118 as u64) >> 0x20) as u32;
          v186 = v118 as i32;
          v188 = ((v119 as u64) >> 0x20) as u32;
          v46 = v119 as u32;
          v190 = ((v120 as u64) >> 0x20) as u32;
          v189 = v120 as u32;
          v194 = SUB164(v121._0_16_,0xc);
          v193 = SUB164(v121._0_16_,8);
          v192 = SUB164(v121._0_16_,4);
          v191 = SUB164(v121._0_16_,0);
          v197 = SUB164(v122._0_16_,0xc);
          v196 = SUB164(v122._0_16_,8);
          v195 = SUB168(v122._0_16_,0);
          __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns8run_turn(a0,&mut v30,&mut v26,0,a3,v27,a4);
        }
        else {
          v21._8_8_ = 0;
          v21._0_8_ = v15._8_8_;
          v15._0_16_ = v21._0_16_ << 0x40;
// label_10216b200:
          v1 = *(*(&mut a4[1] as *mut [u8; 16]) as *mut u32);
          v2 = *((a4 as i64 + 0xc) as *mut u32);
          v65 = a4[2];
          v8._0_16_ = *(&mut a4[1] as *mut [u8; 16]);
          if (v65 != -1 && (v67 = *((v65 + 8) as *mut i64), *((v65 + 8) as *mut i64) = v67 + 1, v67 < 0)) {
            (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))();
            return;
          }
          v173._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
          v27._0_16_ = v8._0_16_;
          __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v26,v27);
          if v26 == 0 {
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextattempted_to_dereference_an_ArenaRef_after_its_Arena_was_cleared_,0x34,0x109626a90);
          }
          v166 = v186;
          v165 = v185;
          v167 = v187;
          v19._4_4_ = v188;
          v19._0_4_ = v46;
          v19._8_4_ = v189;
          v19._12_4_ = v190;
          v170 = SUB168(v19._0_16_,8);
          v169 = v188;
          v168 = v46;
          v32 = v26;
          if v65 != -1 {
            v67 = *((v65 + 8) as *mut i64);
            *((v65 + 8) as *mut i64) = v67 + -1;
            LORelease();
            if v67 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,0x50,8);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v26,&mut v32);
          v25 = v187;
          v24 = v186;
          v23 = v185;
          v3 = v26;
          v18 = CONCAT44(v187,v186);
          v20._4_4_ = v188;
          v20._0_4_ = v46;
          v20._8_4_ = v189;
          v20._12_4_ = v190;
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v32);
          v67 = CONCAT44(v167,v166);
          if v67 != -1 {
            v51 = *((v67 + 8) as *mut i64);
            *((v67 + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,0x50,8);
            }
          }
          if (v18 != -1 && (v67 = *((v18 + 8) as *mut i64), *((v18 + 8) as *mut i64) = v67 + 1, v67 < 0)) {
            (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))();
            return;
          }
          v139 = v107;
          v140 = v108;
          v141 = v109;
          v142 = v110;
          v143 = v111;
          v144 = v112;
          v145 = v113;
          v146 = v114;
          v131 = v30;
          v132 = v101;
          v133 = v102._0_8_;
          v134 = v102._8_8_;
          v135 = v103;
          v136 = v104;
          v137 = v105;
          v138 = v106;
          v153 = v122._0_8_;
          v154 = v122._8_8_;
          v151 = v121._0_8_;
          v152 = v121._8_8_;
          v149 = v119;
          v150 = v120;
          v147 = v29;
          v148 = v118;
          v155._8_8_ = v124;
          v155._0_8_ = v123;
          v156._8_8_ = v126;
          v156._0_8_ = v125;
          v157._8_8_ = v128;
          v157._0_8_ = v127;
          v158._8_8_ = v130;
          v158._0_8_ = v129;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
          if v56 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
            (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))();
            return;
          }
          v56[0x1c] = v156._0_8_;
          v56[0x1d] = v156._8_8_;
          v56[0x1e] = v157._0_8_;
          v56[0x1f] = v157._8_8_;
          v56[0x20] = v158._0_8_;
          v56[0x21] = v158._8_8_;
          v56[0x14] = v149;
          v56[0x15] = v150;
          v56[0x16] = v151;
          v56[0x17] = v152;
          v56[0x18] = v153;
          v56[0x19] = v154;
          v56[0x1a] = v155._0_8_;
          v56[0x1b] = v155._8_8_;
          v11._8_8_ = v140;
          v11._0_8_ = v139;
          v12._8_8_ = v144;
          v12._0_8_ = v143;
          v13._8_8_ = v146;
          v13._0_8_ = v145;
          v56[0xc] = v141;
          v56[0xd] = v142;
          *(&mut v56[0xe] as *mut [u8; 16]) = v12._0_16_;
          *(&mut v56[0x10] as *mut [u8; 16]) = v13._0_16_;
          v56[0x12] = v147;
          v56[0x13] = v148;
          v9._8_8_ = v134;
          v9._0_8_ = v133;
          *v56 = 1;
          v56[1] = 1;
          v56[2] = v131;
          v56[3] = v132;
          v10._8_8_ = v138;
          v10._0_8_ = v137;
          *(&mut v56[4] as *mut [u8; 16]) = v9._0_16_;
          v56[6] = v135;
          v56[7] = v136;
          *(&mut v56[8] as *mut [u8; 16]) = v10._0_16_;
          *(&mut v56[10] as *mut [u8; 16]) = v11._0_16_;
          *(&mut v56[0x22] as *mut i32) = v3;
          *((v56 as i64 + 0x114) as *mut u32) = v23;
          v56[0x23] = v18;
          *(&mut v56[0x24] as *mut [u8; 16]) = v20._0_16_;
          v56[0x26] = a3;
          v62 = core::ptr::null_mut__;
          if v35 != 0xffffffffffffffff {
            v62 = &mut v35;
          }
          (**((*((a0 + 0x15d0) as *mut i64) + 0x68) as *mut *mut *const ()))(v36,*((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v37,v62,&mut v38,v56,0x109610650,&mut v29,v63);
          v52 = (**((*((a0 + 0x15d0) as *mut i64) + 0x58) as *mut *mut *const ()))(*((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v63);
          v8._0_16_ = __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread22own_generation_attempt(a0,&mut v29,a3);
          if SUB168(v8._0_16_,0) & 1 != 0 { // branch-flip
            if v15._0_8_ != 0 {
              __RNvNtCs9gzNNEMJy83_12delta_runner4turn10retry_turn(&mut v26,&mut v37,SUB168(v8._0_16_,8),((v52 & 0xff == 2) | v52) & 1);
              v16._4_4_ = v185;
              v16._0_4_ = v26;
              v16._8_4_ = v186;
              v16._12_4_ = v187;
              v27._0_16_ = v16._0_16_;
              if v46 != 0xffffffff {
                v159 = CONCAT44(v188,v46);
                v39._8_8_ = SUB168(v16._0_16_,8);
                v40 = v39._8_8_;
                v160 = v46;
                v39._0_16_ = v16._0_16_;
                if 2 <= dat_109a3e0f8 {
                  v185 = ((v39 as u64) >> 0x20) as u32;
                  v26 = v39 as i32;
                  v187 = 1;
                  v186 = 0x6d3c274;
                  v188 = ((&mut v37 as u64) >> 0x20) as u32;
                  v46 = &mut v37 as u32;
                  v190 = 1;
                  v189 = 0x35680d0;
                  v192 = ((&mut v40 as u64) >> 0x20) as u32;
                  v191 = SUB84(&mut v40,0);
                  v194 = 1;
                  v193 = 0x6d3bf28;
                  v27._8_8_ = 0x1a;
                  v27._0_8_ = 0x107dffb3b;
                  v173._8_8_ = 0x1a;
                  v173._0_8_ = 0x107dffb3b;
                  v174._0_8_ = 0x109610680;
                  __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs9gzNNEMJy83_12delta_runner(0x10938ee3e,&mut v26,2,v27,0);
                }
                v67 = **((v63 + 0x278) as *mut *mut i64);
                **((v63 + 0x278) as *mut *mut i64) = v67 + 1;
                if v67 < 0 {
                  (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))();
                  return;
                }
                v67 = *((v63 + 0x278) as *mut i64);
                v51 = *((v63 + 0x280) as *mut i64);
                v185 = ((v67 as u64) >> 0x20) as u32;
                v26 = v67 as i32;
                v187 = ((v51 as u64) >> 0x20) as u32;
                v186 = v51 as i32;
                v8._0_16_ = (**((v51 + 0x48) as *mut *mut *const ()))(v67 + (*((v51 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
                v161 = SUB168(v8._0_16_,8);
                v47 = SUB168(v8._0_16_,0);
                v67 = *(CONCAT44(v185,v26) as *mut i64);
                *(CONCAT44(v185,v26) as *mut i64) = v67 + -1;
                LORelease();
                if v67 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v26);
                }
                v67 = v161;
                v22 = v47;
                v54 = *((v161 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0;
                v8._0_16_ = (**((v161 + 0x20) as *mut *mut *const ()))(v47 as i64 + v54 + 0x10);
                v72 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(v8._0_16_,0),SUB168(v8._0_16_,8),v40,v160,0x109610698);
                v57 = __RNvMs_NtCsd3o7nXBhynO_6thread10generationNtB4_10UnixTimeMs3now(v22 as i64 + v54 + 0x10,v67);
                v55 = v40;
                v67 = SUB168(ZEXT816(v40) * ZEXT816(1000),8);
                v54 = v40 * 1000 + v160 as u64 / 1000000;
                if CARRY8(v40 * 1000,v160 as u64 / 1000000) {
                  v67 += 1;
                }
                v51 = v57 + v54;
                if CARRY8(v57,v54) {
                  v51 = -1;
                }
                if v67 != 0 {
                  v51 = -1;
                }
                if 3 <= v40 { // branch-flip
                  if (v18 != -1 && (v67 = *((v18 + 8) as *mut i64), *((v18 + 8) as *mut i64) = v67 + 1, v67 < 0)) {
                    (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))();
                    return;
                  }
                  v162 = v20._0_8_;
                  v163 = v20._8_8_;
                  memcpy(v41,v36,0x130);
                  v27._8_8_ = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
                  v27._0_8_ = &mut v42 as u64;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10938ee6f,v27);
                  v67 = CONCAT44(v185,v26);
                  v70 = CONCAT44(v187,v186);
                  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v26,v70,CONCAT44(v188,v46));
                  if v67 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v67,1);
                  }
                  if 0x19 <= (v42 as u8) {
                    v67 = *v43;
                    *v43 = v67 + -1;
                    LORelease();
                    if v67 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v43);
                    }
                  }
                  v42 = CONCAT44(v185,v26);
                  v43 = CONCAT44(v187,v186) as *mut i64;
                  v164 = CONCAT44(v188,v46);
                  memcpy(v27,v41,0x130);
                  v180 = CONCAT44(v180._4_4_,SUB124(v72,8));
                  v190 = ((v163 as u64) >> 0x20) as u32;
                  v189 = v163 as u32;
                  v188 = ((v162 as u64) >> 0x20) as u32;
                  v46 = v162 as u32;
                  v179 = SUB128(v72,0);
                  v26 = v3;
                  v185 = v23;
                  v186 = v24;
                  v187 = v25;
                  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10on_dismissNCNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB16_11ThreadTurns17handle_turn_errors2_0EB18_(&mut v32,v27,&mut v26);
                  v58 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x28) as *mut [u8; 16];
                  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v26,0x107dffb55,5);
                  v56 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x30) as *mut u64;
                  *v56 = 1;
                  v56[1] = 1;
                  *(&mut v56[2] as *mut i32) = v3;
                  *((v56 as i64 + 0x14) as *mut u32) = v23;
                  v56[3] = v18;
                  v56[4] = v20._0_8_;
                  v56[5] = v20._8_8_;
                  v17._4_4_ = v185;
                  v17._0_4_ = v26;
                  v17._8_4_ = v186;
                  v17._12_4_ = v187;
                  *v58 = v17._0_16_;
                  *(v58[1] as *mut u64) = CONCAT44(v188,v46);
                  *(&mut v58[1][8] as *mut *mut u64) = v56;
                  *(v58[2] as *mut u64) = 0x1096106b0;
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs5yj3heXl1W2_12delta_common10SuggestionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v44);
                  if v44 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v171,v44 * 0x28,8);
                  }
                  v44 = 1;
                  v171 = v58;
                  v172 = 1;
                  v67 = *((a0 + 0x15c8) as *mut i64);
                  v68 = *((a0 + 0x15d0) as *mut i64);
                  v66 = *((v68 + 0x10) as *mut i64);
                  memcpy(&mut v26,&mut v32,0x130);
                  (**((v68 + 0x70) as *mut *mut *const ()))(v67 + (v66 - 1 & 0xfffffffffffffff0) + 0x10,&mut v26,v63);
                }
                else {
                  v187 = 0;
                  v186 = 0;
                  v185 = 0;
                  v26 = 2;
                  (**((*((a0 + 0x15d0) as *mut i64) + 0x70) as *mut *mut *const ()))(*((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v26,v63);
                }
                v199 = v124 as u32;
                v200 = ((v124 as u64) >> 0x20) as u32;
                v201 = v125 as u32;
                v202 = ((v125 as u64) >> 0x20) as u32;
                v203 = v126 as u32;
                v204 = ((v126 as u64) >> 0x20) as u32;
                v205 = v127 as u32;
                v206 = ((v127 as u64) >> 0x20) as u32;
                v207 = v128 as u32;
                v208 = ((v128 as u64) >> 0x20) as u32;
                v209 = v129 as u32;
                v210 = ((v129 as u64) >> 0x20) as u32;
                v211 = v130 as u32;
                v212 = ((v130 as u64) >> 0x20) as u32;
                v26 = v29 as i32;
                v185 = ((v29 as u64) >> 0x20) as u32;
                v186 = v118 as i32;
                v187 = ((v118 as u64) >> 0x20) as u32;
                v46 = v119 as u32;
                v188 = ((v119 as u64) >> 0x20) as u32;
                v189 = v120 as u32;
                v190 = ((v120 as u64) >> 0x20) as u32;
                v191 = SUB164(v121._0_16_,0);
                v192 = SUB164(v121._0_16_,4);
                v193 = SUB164(v121._0_16_,8);
                v194 = SUB164(v121._0_16_,0xc);
                v196 = SUB164(v122._0_16_,8);
                v197 = SUB164(v122._0_16_,0xc);
                v195 = SUB168(v122._0_16_,0);
                if (*((a0 + 0x1608) as *mut u8) != 0x1 || (*((a0 + 0x160a) as *mut u8) == 0x2)) {
                  v198 = v123;
                  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread34mark_own_generation_awaiting_retry(a0,&mut v26,&mut v30,v51,v39._0_8_,a3);
                }
                else {
                  v70 = *((a0 + 0x160b) as *mut u64);
                  v71 = *((a0 + 0x1613) as *mut u64);
                  v166._0_1_ = ((v70 as u64) >> 0x38) as u8;
                  v165 = ((v70 as u64) >> 0x18) as u32;
                  v32._1_3_ = v70 as [u8; 3];
                  v32 = CONCAT31(v32._1_3_,*((a0 + 0x160a) as *mut u8));
                  v168._0_1_ = ((v71 as u64) >> 0x38) as u8;
                  v167 = ((v71 as u64) >> 0x18) as u32;
                  v166._1_3_ = v71 as [u8; 3];
                  v169._0_1_ = ((*((a0 + 0x161b) as *mut u32) as u32) >> 0x18) as u8;
                  v168._1_3_ = *((a0 + 0x161b) as *mut u32) as [u8; 3];
                  v198 = v123;
                  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread37mark_runner_generation_awaiting_retry(a0,&mut v26,&mut v30,v51,v39._0_8_,a3,&mut v32);
                }
                v52 = v160;
                v54 = v40;
                if (v65 != -1 && (v67 = *((v65 + 8) as *mut i64), *((v65 + 8) as *mut i64) = v67 + 1, v67 < 0)) {
                  (*(SoftwareBreakpoint(1,0x10216c0c4) as *mut *const ()))();
                  return;
                }
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v45 as i64 + 4,v63,0x1096106e0);
                v59 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x158) as *mut ();
                memcpy(v59,&mut v26,0x120);
                *((v59 as i64 + 0x120) as *mut u32) = v1;
                *((v59 as i64 + 0x124) as *mut u32) = v2;
                *((v59 as i64 + 0x128) as *mut i64) = v65;
                *((v59 as i64 + 0x130) as *mut [u8; 16]) = *(&mut a4[3] as *mut [u8; 16]);
                *((v59 as i64 + 0x140) as *mut u64) = v54;
                *((v59 as i64 + 0x148) as *mut u32) = v52;
                *((v59 as i64 + 0x150) as *mut u8) = 0;
                v56 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x10) as *mut u64;
                *v56 = v59 as u64;
                v56[1] = 0x10960cc98;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs9gzNNEMJy83_12delta_runner(&mut v46,v63 + 0x298,v56,0x10960cb28,0x1096106e0);
                v206 = ((v123 as u64) >> 0x20) as u32;
                v205 = v123 as u32;
                v208 = ((v124 as u64) >> 0x20) as u32;
                v207 = v124 as u32;
                v210 = ((v125 as u64) >> 0x20) as u32;
                v209 = v125 as u32;
                v212 = ((v126 as u64) >> 0x20) as u32;
                v211 = v126 as u32;
                v214 = ((v127 as u64) >> 0x20) as u32;
                v213 = v127 as u32;
                v216 = ((v128 as u64) >> 0x20) as u32;
                v215 = v128 as u32;
                v218 = ((v129 as u64) >> 0x20) as u32;
                v217 = v129 as u32;
                v220 = ((v130 as u64) >> 0x20) as u32;
                v219 = v130 as u32;
                v192 = ((v29 as u64) >> 0x20) as u32;
                v191 = v29 as u32;
                v194 = ((v118 as u64) >> 0x20) as u32;
                v193 = v118 as u32;
                v195 = v119;
                v197 = ((v120 as u64) >> 0x20) as u32;
                v196 = v120 as u32;
                v200 = SUB164(v121._0_16_,0xc);
                v199 = SUB164(v121._0_16_,8);
                v198 = SUB168(v121._0_16_,0);
                v204 = SUB164(v122._0_16_,0xc);
                v203 = SUB164(v122._0_16_,8);
                v202 = SUB164(v122._0_16_,4);
                v201 = SUB164(v122._0_16_,0);
                v187 = ((a3 as u64) >> 0x20) as u32;
                v186 = a3 as i32;
                v185 = 0;
                v26 = 2;
                __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns9set_state(a0,&mut v26,a4);
                v63 = *v47;
                *v47 = v63 + -1;
                LORelease();
                if v63 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v47);
                }
                if (v55 <= 2 && (__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs9gzNNEMJy83_12delta_runner(v36), v18 != -1)) {
                  v63 = *((v18 + 8) as *mut i64);
                  *((v18 + 8) as *mut i64) = v63 + -1;
                  LORelease();
                  if v63 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
                  }
                }
                if (v15._0_8_ as *mut i64 != core::ptr::null_mut__ && (v63 = *(v15._0_8_ as *mut i64), *(v15._0_8_ as *mut i64) = v63 + -1, v63 + -1 == 0)) {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL1_NtCsd3o7nXBhynO_6thread6ThreadQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBO_6result6ResultNtNtCs9gzNNEMJy83_12delta_runner18interactive_shells27InteractiveShellEnvironmentNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_E9drop_slowB48_(v15);
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs9gzNNEMJy83_12delta_runner4turn21ModelSwitchCompactionEBF_(&mut v38);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsdNV5Aq88hmr_5agent10ModelErrorEECs9gzNNEMJy83_12delta_runner(&mut v35);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsdNV5Aq88hmr_5agent10ModelErrorECs9gzNNEMJy83_12delta_runner(&mut v37);
                /* kuna: unstructured goto to label_10216b040 */ panic!("kuna: unstructured goto to label_10216b040");
              }
            }
            if dat_109a3e0f8 != 0 {
              __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError5retry(&mut v26,&mut v37);
              v65 = CONCAT44(v185,v26);
              if 1 <= v65 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v187,v186),v65 << 4,8);
              }
              v70 = 0x107dffb66;
              if v65 != -2 {
                v70 = 0x107dffb5a;
              }
              v166 = 0xc;
              if v65 == -2 {
                v166 = 0xd;
              }
              v165 = ((v70 as u64) >> 0x20) as u32;
              v32 = v70 as i32;
              v167 = 0;
              v27._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs9gzNNEMJy83_12delta_runner as u64;
              v27._0_8_ = &mut v32 as u64;
              v173._8_8_ = __RNvXsd_CsdNV5Aq88hmr_5agentNtB5_10ModelErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
              v173._0_8_ = &mut v37 as u64;
              v185 = 1;
              v26 = 0x7dffb3b;
              v187 = 0;
              v186 = 0x1a;
              v188 = 1;
              v46 = 0x7dffb3b;
              v190 = 0;
              v189 = 0x1a;
              v192 = 1;
              v191 = 0x96106f8;
              __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs9gzNNEMJy83_12delta_runner(0x10938ee85,v27,1,&mut v26,0);
            }
            v54 = v37;
            v3 = *((a0 + 0x1510) as *mut i32);
            *((a0 + 0x1510) as *mut u32) = 0xffffffff;
            if v3 != -1 {
              v222 = *((a0 + 0x15ac) as *mut u64);
              v217 = ((*((a0 + 0x1594) as *mut u64) as u64) >> 0x20) as u32;
              v216 = *((a0 + 0x1594) as *mut u64) as u32;
              v219 = ((*((a0 + 0x159c) as *mut u64) as u64) >> 0x20) as u32;
              v218 = *((a0 + 0x159c) as *mut u64) as u32;
              v221 = ((*((a0 + 0x15a4) as *mut u64) as u64) >> 0x20) as u32;
              v220 = *((a0 + 0x15a4) as *mut u64) as u32;
              v223 = *((a0 + 0x15b4) as *mut u64);
              v45 = *((a0 + 0x15bc) as *mut u64);
              v201 = ((*((a0 + 0x1554) as *mut u64) as u64) >> 0x20) as u32;
              v200 = *((a0 + 0x1554) as *mut u64) as u32;
              v203 = ((*((a0 + 0x155c) as *mut u64) as u64) >> 0x20) as u32;
              v202 = *((a0 + 0x155c) as *mut u64) as u32;
              v205 = ((*((a0 + 0x1564) as *mut u64) as u64) >> 0x20) as u32;
              v204 = *((a0 + 0x1564) as *mut u64) as u32;
              v207 = ((*((a0 + 0x156c) as *mut u64) as u64) >> 0x20) as u32;
              v206 = *((a0 + 0x156c) as *mut u64) as u32;
              v209 = ((*((a0 + 0x1574) as *mut u64) as u64) >> 0x20) as u32;
              v208 = *((a0 + 0x1574) as *mut u64) as u32;
              v211 = ((*((a0 + 0x157c) as *mut u64) as u64) >> 0x20) as u32;
              v210 = *((a0 + 0x157c) as *mut u64) as u32;
              v213 = ((*((a0 + 0x1584) as *mut u64) as u64) >> 0x20) as u32;
              v212 = *((a0 + 0x1584) as *mut u64) as u32;
              v215 = ((*((a0 + 0x158c) as *mut u64) as u64) >> 0x20) as u32;
              v214 = *((a0 + 0x158c) as *mut u64) as u32;
              v46 = ((*((a0 + 0x1514) as *mut u64) as u64) >> 0x20) as u32;
              v187 = *((a0 + 0x1514) as *mut u64) as u32;
              v189 = ((*((a0 + 0x151c) as *mut u64) as u64) >> 0x20) as u32;
              v188 = *((a0 + 0x151c) as *mut u64) as u32;
              v191 = ((*((a0 + 0x1524) as *mut u64) as u64) >> 0x20) as u32;
              v190 = *((a0 + 0x1524) as *mut u64) as u32;
              v193 = ((*((a0 + 0x152c) as *mut u64) as u64) >> 0x20) as u32;
              v192 = *((a0 + 0x152c) as *mut u64) as u32;
              v8._0_16_ = *((a0 + 0x1534) as *mut [u8; 16]);
              v21._0_16_ = *((a0 + 0x1544) as *mut [u8; 16]);
              v196 = SUB164(v8._0_16_,0xc);
              v195 = SUB168(v8._0_16_,4);
              v194 = SUB164(v8._0_16_,0);
              v185 = ((*((a0 + 0x1508) as *mut u64) as u64) >> 0x20) as u32;
              v26 = *((a0 + 0x1508) as *mut u64) as i32;
              v224 = *((a0 + 0x15c4) as *mut u32);
              v199 = SUB164(v21._0_16_,0xc);
              v198 = SUB168(v21._0_16_,4);
              v197 = SUB164(v21._0_16_,0);
              v186 = v3;
              v53 = __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError8category(v37);
              v6 = *(((v53 & 0xff) as u64 + 0x107dffee8) as *mut u8);
              v65 = 0;
              if 0x19 <= v54 {
                v65 = v54 - 0x19;
              }
              if 5 <= ((v65 - 2) as u64) { // branch-flip
                if v65 != 0 { // branch-flip
                  v54 = *v77;
                  v62 = v77;
                }
                else {
                  v62 = &mut v37;
                }
                if (0xe < v54 || (v62[5] == 0xffffffffffffffff)) {
                  /* kuna: unstructured goto to label_10216b884 */ panic!("kuna: unstructured goto to label_10216b884");
                }
                v59 = v62[6] as *mut ();
                v54 = v62[7];
                __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs9gzNNEMJy83_12delta_runner(v27,v54,0,1,1);
                v70 = v27._8_8_;
                v71 = v173._0_8_;
                if v27._0_4_ & 1 != 0 {
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27._8_8_,v173._0_8_);
                  /* kuna: unstructured goto to label_10216c0cc */ panic!("kuna: unstructured goto to label_10216c0cc");
                }
                if v54 != 0 {
                  memcpy(v173._0_8_ as *mut (),v59,v54);
                }
                v27._8_8_ = v71;
                v27._0_8_ = v70;
                v173._0_8_ = v54;
                if v52 & 0xff == 2 {
                  /* kuna: unstructured goto to label_10216b898 */ panic!("kuna: unstructured goto to label_10216b898");
                }
// label_10216bdec:
                v65 = 0;
                if 0x19 <= v37 {
                  v65 = v37 - 0x19;
                }
                if v65 != 0 { // branch-flip
                  if v65 != 3 { // branch-flip
                    v53 = 0;
                  }
                  else {
// label_10216be38:
                    v53 = v52 ^ 1;
                  }
                }
                else {
                  v54 = v37 - 0xf;
                  if v37 <= 0xe {
                    v54 = 2;
                  }
                  v53 = 0;
                  if (v54 <= 8 && (1 << (v54 & 0x3f) & 0x148 != 0)) {
                    /* kuna: unstructured goto to label_10216be38 */ panic!("kuna: unstructured goto to label_10216be38");
                  }
                }
                v53 &= 1;
              }
              else {
// label_10216b884:
                v27._0_8_ = 0xffffffffffffffff;
                if v52 & 0xff != 2 {
                  /* kuna: unstructured goto to label_10216bdec */ panic!("kuna: unstructured goto to label_10216bdec");
                }
// label_10216b898:
                v53 = 2;
              }
              __RNvMNtCs9gzNNEMJy83_12delta_runner14turn_telemetryNtB2_24TurnTelemetryAccumulator13report_failed(&mut v26,a0,v6,v27,v53,v4);
            }
            __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB5_12SpecToString14spec_to_stringCs9gzNNEMJy83_12delta_runner(v27,v48);
            v65 = *((a0 + 0x15c8) as *mut i64);
            v51 = *((a0 + 0x15d0) as *mut i64);
            v67 = *((v51 + 0x10) as *mut i64);
            memcpy(&mut v26,v36,0x130);
            (**((v51 + 0x70) as *mut *mut *const ()))(v65 + (v67 - 1 & 0xfffffffffffffff0) + 0x10,&mut v26,v63);
            v198 = v123;
            v200 = ((v124 as u64) >> 0x20) as u32;
            v199 = v124 as u32;
            v202 = ((v125 as u64) >> 0x20) as u32;
            v201 = v125 as u32;
            v204 = ((v126 as u64) >> 0x20) as u32;
            v203 = v126 as u32;
            v206 = ((v127 as u64) >> 0x20) as u32;
            v205 = v127 as u32;
            v208 = ((v128 as u64) >> 0x20) as u32;
            v207 = v128 as u32;
            v210 = ((v129 as u64) >> 0x20) as u32;
            v209 = v129 as u32;
            v212 = ((v130 as u64) >> 0x20) as u32;
            v211 = v130 as u32;
            v185 = ((v29 as u64) >> 0x20) as u32;
            v26 = v29 as i32;
            v187 = ((v118 as u64) >> 0x20) as u32;
            v186 = v118 as i32;
            v188 = ((v119 as u64) >> 0x20) as u32;
            v46 = v119 as u32;
            v190 = ((v120 as u64) >> 0x20) as u32;
            v189 = v120 as u32;
            v194 = SUB164(v121._0_16_,0xc);
            v193 = SUB164(v121._0_16_,8);
            v192 = SUB164(v121._0_16_,4);
            v191 = SUB164(v121._0_16_,0);
            v197 = SUB164(v122._0_16_,0xc);
            v196 = SUB164(v122._0_16_,8);
            v195 = SUB168(v122._0_16_,0);
            if __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread32retain_failed_subthread_response(a0,&mut v26,a3,v27) != 0 {
              __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns31deliver_saved_subthread_reports(a0,a4);
            }
            __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread20clear_own_generation(a0);
            __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns14end_generation(a0,&mut v29,a4);
          }
          else {
            if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
              v198 = *((a0 + 0x14c8) as *mut u64);
              v200 = ((*((a0 + 0x14d0) as *mut u64) as u64) >> 0x20) as u32;
              v199 = *((a0 + 0x14d0) as *mut u64) as u32;
              v202 = ((*((a0 + 0x14d8) as *mut u64) as u64) >> 0x20) as u32;
              v201 = *((a0 + 0x14d8) as *mut u64) as u32;
              v204 = ((*((a0 + 0x14e0) as *mut u64) as u64) >> 0x20) as u32;
              v203 = *((a0 + 0x14e0) as *mut u64) as u32;
              v206 = ((*((a0 + 0x14e8) as *mut u64) as u64) >> 0x20) as u32;
              v205 = *((a0 + 0x14e8) as *mut u64) as u32;
              v208 = ((*((a0 + 0x14f0) as *mut u64) as u64) >> 0x20) as u32;
              v207 = *((a0 + 0x14f0) as *mut u64) as u32;
              v210 = ((*((a0 + 0x14f8) as *mut u64) as u64) >> 0x20) as u32;
              v209 = *((a0 + 0x14f8) as *mut u64) as u32;
              v212 = ((*((a0 + 0x1500) as *mut u64) as u64) >> 0x20) as u32;
              v211 = *((a0 + 0x1500) as *mut u64) as u32;
              v185 = ((*((a0 + 0x1488) as *mut u64) as u64) >> 0x20) as u32;
              v26 = *((a0 + 0x1488) as *mut u64) as i32;
              v187 = ((*((a0 + 0x1490) as *mut u64) as u64) >> 0x20) as u32;
              v186 = *((a0 + 0x1490) as *mut u64) as i32;
              v188 = ((*((a0 + 0x1498) as *mut u64) as u64) >> 0x20) as u32;
              v46 = *((a0 + 0x1498) as *mut u64) as u32;
              v190 = ((*((a0 + 0x14a0) as *mut u64) as u64) >> 0x20) as u32;
              v189 = *((a0 + 0x14a0) as *mut u64) as u32;
              v8._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
              v195 = *((a0 + 0x14b8) as *mut u64);
              v194 = SUB164(v8._0_16_,0xc);
              v193 = SUB164(v8._0_16_,8);
              v192 = SUB164(v8._0_16_,4);
              v191 = SUB164(v8._0_16_,0);
              v197 = ((*((a0 + 0x14c0) as *mut u64) as u64) >> 0x20) as u32;
              v196 = *((a0 + 0x14c0) as *mut u64) as u32;
            }
            else {
              v26 = CONCAT31(v26._1_3_,0xff);
            }
            __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v26,a4);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs9gzNNEMJy83_12delta_runner(v36);
          }
          if v18 != -1 {
            v63 = *((v18 + 8) as *mut i64);
            *((v18 + 8) as *mut i64) = v63 + -1;
            LORelease();
            if v63 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
            }
          }
        }
        if (v15._0_8_ as *mut i64 != core::ptr::null_mut__ && (v63 = *(v15._0_8_ as *mut i64), *(v15._0_8_ as *mut i64) = v63 + -1, v63 + -1 == 0)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL1_NtCsd3o7nXBhynO_6thread6ThreadQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBO_6result6ResultNtNtCs9gzNNEMJy83_12delta_runner18interactive_shells27InteractiveShellEnvironmentNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_E9drop_slowB48_(v15);
        }
        v7 = v38 as u8 - 0x1a;
        if (v38 as u8) <= 0x19 {
          v7 = 0x1;
        }
        if v7 != b'\0' {
          if v7 != 0x1 { // branch-flip
            if 0x19 <= (v115 as u8) {
              v63 = *v49;
              *v49 = v63 + -1;
              LORelease();
              if v63 == 1 {
                v60 = &mut v49;
// label_10216c010:
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v60);
              }
            }
          }
          else {
            if 0x19 <= (v38 as u8) {
              v63 = *v115;
              *v115 = v63 + -1;
              LORelease();
              if v63 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v38 as u64 | 8);
              }
            }
            if 0x19 <= (v116 as u8) {
              v63 = *v50;
              *v50 = v63 + -1;
              LORelease();
              if v63 == 1 {
                v60 = &mut v50;
                /* kuna: unstructured goto to label_10216c010 */ panic!("kuna: unstructured goto to label_10216c010");
              }
            }
          }
        }
        v54 = v90;
        if v35 != 0xffffffffffffffff {
          v63 = 0;
          if 0x19 <= v35 {
            v63 = v35 - 0x19;
          }
          if 4 <= ((v63 - 2) as u64) {
            if v63 != 0 { // branch-flip
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(v90);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,0x70,8);
            }
            else {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(&mut v35);
            }
          }
        }
        v62 = v77;
        v63 = 0;
        if 0x19 <= v37 {
          v63 = v37 - 0x19;
        }
        if 4 <= ((v63 - 2) as u64) {
          if v63 != 0 { // branch-flip
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(v77);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,0x70,8);
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECs9gzNNEMJy83_12delta_runner(&mut v37);
          }
        }
      }
    }
    else if v63 != 0 { // branch-flip
      if v63 != 1 { // branch-flip
        v27._0_8_ = a1[1];
        if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
          v198 = *((a0 + 0x14c8) as *mut u64);
          v200 = ((*((a0 + 0x14d0) as *mut u64) as u64) >> 0x20) as u32;
          v199 = *((a0 + 0x14d0) as *mut u64) as u32;
          v202 = ((*((a0 + 0x14d8) as *mut u64) as u64) >> 0x20) as u32;
          v201 = *((a0 + 0x14d8) as *mut u64) as u32;
          v204 = ((*((a0 + 0x14e0) as *mut u64) as u64) >> 0x20) as u32;
          v203 = *((a0 + 0x14e0) as *mut u64) as u32;
          v206 = ((*((a0 + 0x14e8) as *mut u64) as u64) >> 0x20) as u32;
          v205 = *((a0 + 0x14e8) as *mut u64) as u32;
          v208 = ((*((a0 + 0x14f0) as *mut u64) as u64) >> 0x20) as u32;
          v207 = *((a0 + 0x14f0) as *mut u64) as u32;
          v210 = ((*((a0 + 0x14f8) as *mut u64) as u64) >> 0x20) as u32;
          v209 = *((a0 + 0x14f8) as *mut u64) as u32;
          v212 = ((*((a0 + 0x1500) as *mut u64) as u64) >> 0x20) as u32;
          v211 = *((a0 + 0x1500) as *mut u64) as u32;
          v185 = ((*((a0 + 0x1488) as *mut u64) as u64) >> 0x20) as u32;
          v26 = *((a0 + 0x1488) as *mut u64) as i32;
          v187 = ((*((a0 + 0x1490) as *mut u64) as u64) >> 0x20) as u32;
          v186 = *((a0 + 0x1490) as *mut u64) as i32;
          v188 = ((*((a0 + 0x1498) as *mut u64) as u64) >> 0x20) as u32;
          v46 = *((a0 + 0x1498) as *mut u64) as u32;
          v190 = ((*((a0 + 0x14a0) as *mut u64) as u64) >> 0x20) as u32;
          v189 = *((a0 + 0x14a0) as *mut u64) as u32;
          v8._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
          v195 = *((a0 + 0x14b8) as *mut u64);
          v194 = SUB164(v8._0_16_,0xc);
          v193 = SUB164(v8._0_16_,8);
          v192 = SUB164(v8._0_16_,4);
          v191 = SUB164(v8._0_16_,0);
          v197 = ((*((a0 + 0x14c0) as *mut u64) as u64) >> 0x20) as u32;
          v196 = *((a0 + 0x14c0) as *mut u64) as u32;
        }
        else {
          v26 = CONCAT31(v26._1_3_,0xff);
        }
        __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v26,a4);
        v63 = *((a0 + 0x15c8) as *mut i64);
        v67 = *((a0 + 0x15d0) as *mut i64);
        v65 = *((v67 + 0x10) as *mut i64);
        v185 = ((v27 as u64) >> 0x20) as u32;
        v26 = v27 as i32;
        v187 = 1;
        v186 = 0x6ce48ac;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v33,0x107dffb19,&mut v26);
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs9gzNNEMJy83_12delta_runner(&mut v26,v33,0x109610578);
        (**((v67 + 0x78) as *mut *mut *const ()))(v63 + (v65 - 1 & 0xfffffffffffffff0) + 0x10,&mut v26,*a4);
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v27);
      }
      else {
        if *((a0 + 0x1510) as *mut i32) != -1 {
          v63 = **((a0 + 0x1518) as *mut *mut i64);
          **((a0 + 0x1518) as *mut *mut i64) = v63 + -1;
          LORelease();
          if v63 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1518);
          }
        }
        *((a0 + 0x1510) as *mut u32) = 0xffffffff;
        __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread20clear_own_generation(a0);
        __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns14end_generation(a0,a2,a4);
      }
    }
    else {
      memcpy(&mut v26,&mut a1[2],0x130);
      if *((a0 + 0x1468) as *mut i64) != 0 { // branch-flip
        v177 = *((a0 + 0x14c8) as *mut u64);
        v178 = *((a0 + 0x14d0) as *mut u64);
        v179 = *((a0 + 0x14d8) as *mut u64);
        v180 = *((a0 + 0x14e0) as *mut u64);
        v181 = *((a0 + 0x14e8) as *mut u64);
        v182 = *((a0 + 0x14f0) as *mut u64);
        v183 = *((a0 + 0x14f8) as *mut u64);
        v184 = *((a0 + 0x1500) as *mut u64);
        v27._0_16_ = *((a0 + 0x1488) as *mut [u8; 16]);
        v173._0_16_ = *((a0 + 0x1498) as *mut [u8; 16]);
        v174._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
        v175 = *((a0 + 0x14b8) as *mut u64);
        v176 = *((a0 + 0x14c0) as *mut u64);
      }
      else {
        v27[0] = 0xff;
      }
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,v27,a4);
      v63 = *((a0 + 0x15c8) as *mut i64) + (*((*((a0 + 0x15d0) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0);
      v65 = *a4;
      v64 = *((*((a0 + 0x15d0) as *mut i64) + 0x78) as *mut *mut *const ());
      v61 = &mut v26;
// label_10216b03c:
      (*v64)(v63 + 0x10,v61,v65);
    }
  }
// label_10216b040:
  if v14._0_8_ != -1 {
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v26,a0);
    if CONCAT44(v185,v26) != -1 {
      if CONCAT44(v185,v26) == 3 {
        (**((CONCAT44(v187,v186) + 0x20) as *mut *mut *const ()))(CONCAT44(v192,v191),CONCAT44(v188,v46),CONCAT44(v190,v189));
      }
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns31deliver_saved_subthread_reports(a0,a4);
    }
  }
  if (v69 || (__RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread28has_unanswered_agent_message(a0) != 0)) {
    __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns26answer_pending_agent_input(a0,a4);
  }
  if v14._0_8_ == 0xffffffffffffffff {
    return;
  }
  if v14._0_8_ == 0 {
    return;
  }
  v55 = v14._8_8_;
  v54 = v14._0_8_;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v54,1);
  return;
}