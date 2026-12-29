// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::open_router_key_settings_url
// Address: 0x1025ff064; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view28open_router_key_settings_url(mut a0: i64, mut a1: u64) -> i64 // early-return x3, return-dupe x11
{
  let mut v1: *mut u8; // tmp
  let mut v2: *mut [u8; 16]; // x8
  let mut v3: [u8; 16]; // d2 | q2 | q6 | s2 | stack - 0xe0
  let mut v4: [u8; 16]; // d2 | q1 | q2 | q5 | s2 | stack - 0xd0 | tmpq2 | x1:x0
  let mut v5: u32; // d2
  let mut v6: u32; // q2
  let mut v7: u32; // q2
  let mut v8: u8; // b1 | b4 | ram 0x10774e810 | stack - 0xd0
  let mut v9: u8; // h1 | h4 | ram 0x10774e811 | stack - 0xcf
  let mut v10: u8; // ram 0x10774e812 | s1 | s4 | stack - 0xce
  let mut v11: u8; // ram 0x10774e813 | s1 | s4 | stack - 0xcd
  let mut v12: u8; // d1 | d4 | ram 0x10774e814 | stack - 0xcc
  let mut v13: u8; // d1 | d4 | ram 0x10774e815 | stack - 0xcb
  let mut v14: u8; // d1 | d4 | ram 0x10774e816 | stack - 0xca
  let mut v15: u8; // d1 | d4 | ram 0x10774e817 | stack - 0xc9
  let mut v16: u8; // q1 | q4 | ram 0x10774e818 | stack - 0xc8
  let mut v17: u8; // q1 | q4 | ram 0x10774e819 | stack - 0xc7
  let mut v18: u8; // q1 | q4 | ram 0x10774e81a | stack - 0xc6
  let mut v19: u8; // q1 | q4 | ram 0x10774e81b | stack - 0xc5
  let mut v20: u8; // q1 | q4 | ram 0x10774e81c | stack - 0xc4
  let mut v21: u8; // q1 | q4 | ram 0x10774e81d | stack - 0xc3
  let mut v22: u8; // q1 | q4 | ram 0x10774e81e | stack - 0xc2
  let mut v23: u8; // q1 | q4 | ram 0x10774e81f | stack - 0xc1
  let mut v24: *mut [u8; 6]; // stack - 0xb8 | w8 | x0 | x11
  let mut v25: u8; // tmpzr | zr
  let mut v26: u64; // x0
  let mut v27: i64; // x0
  let mut v28: *mut u8; // x1 | x10 | x3
  let mut v29: u64; // stack - 0x68 | stack - 0x90 | stack - 0xb0 | x1 | x11 | x14 | x15 | x17 | x2 | x3 | x8 | x9
  let mut v30: i64; // x20 | x21 | x3
  let mut v31: *mut u8; // x13 | x15 | x3 | x5 | x8
  let mut v32: *mut u8; // x1 | x3
  let mut v33: i64; // x16 | x4
  let mut v34: *mut u8; // x3 | x5
  let mut v35: u64; // x8
  let mut v36: u32; // w9
  let mut v37: *mut [u8; 6]; // x8 | x9
  let mut v38: *mut [u8; 6]; // x9
  let mut v39: u32; // d2 | q2 | s2 | w10 | w12 | w15 | w8 | w9
  let mut v40: i64; // x10 | x20 | x21 | x8
  let mut v41: u32; // s2 | w11 | w12 | w15 | w16 | w17
  let mut v42: *mut u8; // x13 | x14
  let mut v43: *mut u8; // x14
  let mut v44: u64; // stack - 0x90 | x15 | x2
  let mut v45: u64; // stack - 0x58 | stack - 0x80 | stack - 0xb0 | x0 | x1 | x11 | x14 | x15 | x16 | x17 | x2 | x23 | x3 | x8
  let mut v46: u64; // stack - 0x58 | stack - 0xb0 | x0 | x1 | x11 | x14 | x16 | x17 | x19 | x2 | x3
  let mut v47: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v48: u8; // b0 | tmps1
  let mut v49: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v50: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v51: u8; // b0 | tmps1
  let mut v52: u8; // b0 | tmps1
  let mut v53: u8; // b0 | tmps1
  let mut v54: u8; // b0 | tmps1
  let mut v55: u8; // b0 | tmps1
  let mut v56: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v57: [u8; 16]; // h0 | q0
  let mut v58: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v59: [u8; 16]; // h0 | q0
  let mut v60: i16; // h0 | w2
  let mut v61: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x100 | tmpd1 | tmpq1 | tmps1
  let mut v62: [u8; 16]; // h0 | q0
  let mut v63: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v64: [u8; 16]; // h0 | q0
  let mut v65: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v66: [u8; 16]; // h0 | q0
  let mut v67: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v68: [u8; 16]; // h0 | q0
  let mut v69: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v70: [u8; 16]; // q0 | s0
  let mut v71: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v72: [u8; 16]; // q0 | s0
  let mut v73: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v74: [u8; 16]; // q0 | s0
  let mut v75: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v76: [u8; 16]; // q0 | s0
  let mut v77: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v78: [u8; 16]; // q0 | s0
  let mut v79: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v80: [u8; 16]; // q0 | s0
  let mut v81: [u8; 16]; // d0 | q0
  let mut v82: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v85: [u8; 16]; // d0 | q0
  let mut v86: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v87: [u8; 16]; // d0 | q0
  let mut v88: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v89: [u8; 16]; // d0 | q0
  let mut v90: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v91: [u8; 16]; // d0 | q0
  let mut v92: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v93: [u8; 16]; // d0 | q0
  let mut v94: [u8; 16]; // d0 | q0 | tmpd1
  let mut v95: [u8; 16]; // d0 | q0
  let mut v96: [u8; 16]; // d0 | q0 | tmpd1
  let mut v97: [u8; 16]; // d0 | q0
  let mut v98: [u8; 16]; // d0 | q0 | tmpd1
  let mut v99: [u8; 16]; // d0 | q0
  let mut v100: [u8; 16]; // d0 | q0 | tmpd1
  let mut v101: [u8; 16]; // d0 | q0
  let mut v102: [u8; 16]; // d0 | q0 | tmpd1
  let mut v103: [u8; 16]; // d0 | q0
  let mut v104: [u8; 16]; // d0 | q0 | tmpd1
  let mut v105: [u8; 16]; // q0 | tmpd2
  let mut v106: [u8; 16]; // q0 | tmpd2
  let mut v107: [u8; 16]; // q0 | tmpd2
  let mut v108: [u8; 16]; // q0 | tmpd2
  let mut v109: [u8; 16]; // q0 | tmpd2
  let mut v110: [u8; 16]; // q0 | tmpd2
  let mut v111: [u8; 16]; // d0 | q0 | tmpd1
  let mut v112: [u8; 16]; // d0 | q0 | tmpd1
  let mut v113: [u8; 16]; // d0 | q0 | tmpd1
  let mut v114: [u8; 16]; // d0 | q0 | tmpd1
  let mut v115: [u8; 16]; // d0 | q0 | tmpd1
  let mut v116: [u8; 16]; // d0 | q0 | tmpd1
  let mut v117: [u8; 16]; // q0 | tmpd2
  let mut v118: [u8; 16]; // q0 | tmpd2
  let mut v119: [u8; 16]; // q0 | tmpd2
  let mut v120: [u8; 16]; // q0 | tmpd2
  let mut v121: [u8; 16]; // q0 | tmpd2
  let mut v122: [u8; 16]; // q0 | tmpd2
  let mut v123: [u8; 16]; // d0 | q0 | tmpd1
  let mut v124: [u8; 16]; // d0 | q0 | tmpd1
  let mut v125: [u8; 16]; // d0 | q0 | tmpd1
  let mut v126: [u8; 16]; // d0 | q0 | tmpd1
  let mut v127: [u8; 16]; // d0 | q0 | tmpd1
  let mut v128: [u8; 16]; // d0 | q0 | tmpd1
  let mut v129: [u8; 16]; // q0 | tmpd2
  let mut v130: [u8; 16]; // q0 | tmpd2
  let mut v131: [u8; 16]; // q0 | tmpd2
  let mut v132: [u8; 16]; // q0 | tmpd2
  let mut v133: [u8; 16]; // q0 | tmpd2
  let mut v134: [u8; 16]; // q0 | tmpd2
  let mut v135: [u8; 16]; // d0 | q0 | tmpd1
  let mut v136: [u8; 16]; // d0 | q0 | tmpd1
  let mut v137: [u8; 16]; // d0 | q0 | tmpd1
  let mut v138: [u8; 16]; // d0 | q0 | tmpd1
  let mut v139: [u8; 16]; // d0 | q0 | tmpd1
  let mut v140: [u8; 16]; // d0 | q0 | tmpd1
  let mut v141: [u8; 16]; // q0 | tmpd2
  let mut v142: [u8; 16]; // q0 | tmpd2
  let mut v143: [u8; 16]; // q0 | tmpd2
  let mut v144: [u8; 16]; // q0 | tmpd2
  let mut v145: [u8; 16]; // q0 | tmpd2
  let mut v146: [u8; 16]; // q0 | tmpd2
  let mut v147: [u8; 16]; // b1 | q1
  let mut v148: [u8; 16]; // b1 | q1
  let mut v149: [u8; 16]; // b1 | q1
  let mut v150: u8; // b2 | d1 | d2 | q2 | w10 | w15
  let mut v151: u8; // d2 | h2 | q1 | q2 | s2 | w11
  let mut v152: u8; // d2 | q1 | q2 | s2 | w12
  let mut v153: u8; // q1
  let mut v154: u8; // q1
  let mut v155: u8; // q1
  let mut v156: u8; // q1
  let mut v157: u8; // q1
  let mut v158: u8; // q1
  let mut v159: u8; // b16 | stack - 0x110 | w4 | w6
  let mut v160: u8; // h16 | stack - 0x10f
  let mut v161: u8; // s16 | stack - 0x10e
  let mut v162: u8; // s16 | stack - 0x10d
  let mut v163: u8; // d16 | stack - 0x10c
  let mut v164: u8; // d16 | stack - 0x10b
  let mut v165: u8; // d16 | stack - 0x10a
  let mut v166: u8; // d16 | stack - 0x109
  let mut v167: u8; // q16 | stack - 0x108
  let mut v168: u8; // q16 | stack - 0x107
  let mut v169: u8; // q16 | stack - 0x106
  let mut v170: u8; // q16 | stack - 0x105
  let mut v171: u8; // q16 | stack - 0x104
  let mut v172: u8; // q16 | stack - 0x103
  let mut v173: u8; // q16 | stack - 0x102
  let mut v174: u8; // q16 | stack - 0x101
  let mut v175: u8; // b17 | stack - 0x120
  let mut v176: u8; // h17 | stack - 0x11f
  let mut v177: u8; // s17 | stack - 0x11e
  let mut v178: u8; // s17 | stack - 0x11d
  let mut v179: u8; // d17 | stack - 0x11c
  let mut v180: u8; // d17 | stack - 0x11b
  let mut v181: u8; // d17 | stack - 0x11a
  let mut v182: u8; // d17 | stack - 0x119
  let mut v183: u8; // q17 | stack - 0x118
  let mut v184: u8; // q17 | stack - 0x117
  let mut v185: u8; // q17 | stack - 0x116
  let mut v186: u8; // q17 | stack - 0x115
  let mut v187: u8; // q17 | stack - 0x114
  let mut v188: u8; // q17 | stack - 0x113
  let mut v189: u8; // q17 | stack - 0x112
  let mut v190: u8; // q17 | stack - 0x111
  let mut v191: u8; // b18 | stack - 0x130
  let mut v192: u8; // h18 | stack - 0x12f
  let mut v193: u8; // s18 | stack - 0x12e
  let mut v194: u8; // s18 | stack - 0x12d
  let mut v195: u8; // d18 | stack - 0x12c
  let mut v196: u8; // d18 | stack - 0x12b
  let mut v197: u8; // d18 | stack - 0x12a
  let mut v198: u8; // d18 | stack - 0x129
  let mut v199: u8; // q18 | stack - 0x128
  let mut v200: u8; // q18 | stack - 0x127
  let mut v201: u8; // q18 | stack - 0x126
  let mut v202: u8; // q18 | stack - 0x125
  let mut v203: u8; // q18 | stack - 0x124
  let mut v204: u8; // q18 | stack - 0x123
  let mut v205: u8; // q18 | stack - 0x122
  let mut v206: u8; // q18 | stack - 0x121
  let mut v207: u64; // stack - 0xb0 | x1 | x11 | x14 | x2 | x23 | x3 | x8
  let mut v208: *mut u8; // stack - 0xa8
  let mut v209: u64; // stack - 0xa0 | x14 | x15
  let mut v210: u64; // stack - 0x98 | x12
  let mut v211: u64; // stack - 0x90 | x17 | x2
  let mut v212: u64; // stack - 0x80 | x11
  let mut v213: i64; // stack - 0x70 | x0 | x8
  let mut v214: u64; // stack - 0x68 | x1 | x2 | x9
  let mut v215: i64; // stack - 0x60 | x13
  let mut v216: u64; // stack - 0x58 | x1
  
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&mut v24,a0,a1,_https___openrouter_ai__keys__,0x16);
  if v24 as u32 & 1 != 0 {
    v40 = v216 - 1;
    if v212 == 0xffffffffffffffff {
      v45 = v211 + v40;
      if v214 <= v45 {
        return 0;
      }
      v46 = v207;
      if v207 <= v216 {
        v46 = v216;
      }
      v26 = v207 - 1;
      if v216 <= v26 {
        v29 = v211;
        loop {
          while v210 >> (*((v213 + v45) as *mut u8) as u64 & 0x3f) & 1 == 0 {
            v29 += v216;
            v45 = v29 + v40;
            if v214 <= v45 {
              return 0;
            }
          }
          v31 = (v215 + v207) as *mut u8;
          v44 = v29;
          v45 = v46;
          loop {
            if v207 == v45 {
              if v207 != 0 {
                /* kuna: unstructured goto to label_1025ff354 */ panic!("kuna: unstructured goto to label_1025ff354");
              }
              /* kuna: unstructured goto to label_1025ff3e0 */ panic!("kuna: unstructured goto to label_1025ff3e0");
            }
            v34 = &mut v31[1];
            v159 = *v31;
            v1 = (v213 + v207 + v44) as *mut u8;
            v44 += 1;
            v45 -= 1;
            v31 = v34;
            if !(v159 == *v1) {
              break;
            }
          }
          v45 = v44 + v40;
          v29 = v44;
          if v214 <= v45 {
            return 0;
          }
        }
      }
// label_1025ff1fc:
      if v210 >> (*((v213 + v45) as *mut u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
        v27 = -v211;
        v30 = v207 + v211;
        v33 = v46 - v207;
        v31 = (v215 + v207) as *mut u8;
        loop {
          if v33 == 0 {
            v45 = v207;
            /* kuna: unstructured goto to label_1025ff248 */ panic!("kuna: unstructured goto to label_1025ff248");
          }
          v34 = &mut v31[1];
          v159 = *v31;
          v1 = (v213 + v30) as *mut u8;
          v27 -= 1;
          v30 += 1;
          v33 -= 1;
          v31 = v34;
          if !(v159 == *v1) {
            break;
          }
        }
        v211 = -v27;
      }
      else {
        v211 += v216;
      }
      /* kuna: unstructured goto to label_1025ff1f0 */ panic!("kuna: unstructured goto to label_1025ff1f0");
    }
    v45 = v211 + v40;
    if v214 <= v45 {
      return 0;
    }
// label_1025ff124:
    if v210 >> (*((v213 + v45) as *mut u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
      v45 = v212;
      if v212 <= v207 {
        v45 = v207;
      }
      v46 = (v211 - v207) + v45;
      loop {
        if v216 <= v45 {
          v45 = v207;
          /* kuna: unstructured goto to label_1025ff174 */ panic!("kuna: unstructured goto to label_1025ff174");
        }
        v31 = (v215 + v45) as *mut u8;
        v34 = (v213 + v211 + v45) as *mut u8;
        v45 += 1;
        v46 += 1;
        if !(*v31 == *v34) {
          break;
        }
      }
      v212 = 0;
      v211 = v46;
    }
    else {
      v212 = 0;
      v211 += v216;
    }
    /* kuna: unstructured goto to label_1025ff114 */ panic!("kuna: unstructured goto to label_1025ff114");
  }
  if v209 & 0x10000 != 0 {
    return 0;
  }
  if v207 != 0 {
    v25 = v207 == v214;
    if v214 <= v207 { // branch-flip
      if v25 as bool {
        /* kuna: unstructured goto to label_1025ff26c */ panic!("kuna: unstructured goto to label_1025ff26c");
      }
    }
    else {
      v25 = *((v213 + v207) as *mut u8) == 0xc0;
      if *((v213 + v207) as *mut u8) > 0xbf {
        /* kuna: unstructured goto to label_1025ff26c */ panic!("kuna: unstructured goto to label_1025ff26c");
      }
    }
// label_1025ff3ac:
    loop {
      v4._0_16_ = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v213,v214,v207,v214,0x1096388f8);
      v214 = SUB168(v4._0_16_,8);
      v213 = SUB168(v4._0_16_,0);
      v207 = v35;
// label_1025ff3bc:
      if !(!(v25 as bool)) {
        break;
      }
    }
    /* kuna: unstructured goto to label_1025ff3c0 */ panic!("kuna: unstructured goto to label_1025ff3c0");
  }
// label_1025ff26c:
  v29 = v207;
  if v207 != v214 { // branch-flip
    v28 = (v213 + v207) as *mut u8;
    v39 = *v28 as u32;
    if (*v28 as u8) < b'\0' {
      if 0xe0 <= v39 { // branch-flip
        v41 = v28[2] & 0x3f | (v28[1] & 0x3f) << 6;
        if 0xf0 <= v39 { // branch-flip
          v39 = v28[3] & 0x3f | v41 << 6 | (v39 & 7) << 0x12;
        }
        else {
          v39 = v41 | (v39 & 0x1f) << 0xc;
        }
      }
      else {
        v39 = v28[1] & 0x3f | (v39 & 0x1f) << 6;
      }
    }
    if v209 & 1 == 0 {
      if 0x80 <= v39 {
        /* kuna: unstructured goto to label_1025ff360 */ panic!("kuna: unstructured goto to label_1025ff360");
      }
      v40 = 1;
      /* kuna: unstructured goto to label_1025ff38c */ panic!("kuna: unstructured goto to label_1025ff38c");
    }
  }
  else if v209 & 1 == 0 {
    return 0;
  }
// label_1025ff3e0:
  if v29 != 0 {
    v25 = a1 == v29;
    if a1 <= v29 {
      /* kuna: unstructured goto to label_1025ff410 */ panic!("kuna: unstructured goto to label_1025ff410");
    }
    v25 = *((a0 + v29) as *mut u8) == 0xbf;
    if *((a0 + v29) as *mut u8) <= 0xbf {
      loop {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1);
// label_1025ff410:
        if !(!(v25 as bool)) {
          break;
        }
      }
    }
  }
  v23 = dat_10774e81f;
  v22 = dat_10774e81e;
  v21 = dat_10774e81d;
  v20 = dat_10774e81c;
  v19 = dat_10774e81b;
  v18 = dat_10774e81a;
  v17 = dat_10774e819;
  v16 = dat_10774e818;
  v15 = dat_10774e817;
  v14 = dat_10774e816;
  v13 = dat_10774e815;
  v12 = dat_10774e814;
  v11 = dat_10774e813;
  v10 = dat_10774e812;
  v9 = dat_10774e811;
  v8 = dat_10774e810;
  v24 = (a0 + v29) as *mut [u8; 6];
  v28 = (a1 - v29) as *mut u8;
  if v28 != core::ptr::null_mut__ {
    v32 = core::ptr::null_mut__;
    v42 = (a0 + v29) as *mut u8;
    loop {
      v43 = &mut v42[1];
      v39 = *v42 as u32;
      v45 = v39 as u64;
      if b'\0' <= (*v42 as u8) { // branch-flip
        if v39 <= 0x20 && 1 << (v45 & 0x3f) & 0x100003e00 != 0 {
          /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
        }
      }
      else if 0xe0 <= v39 { // branch-flip
        v41 = v42[2] & 0x3f | (v42[1] & 0x3f) << 6;
        if 0xf0 <= v39 { // branch-flip
          v43 = &mut v42[4];
          v39 = v42[3] & 0x3f | v41 << 6 | (v39 & 7) << 0x12;
          v45 = v39 as u64;
          if v39 <= 0x20 && 1 << (v45 & 0x3f) & 0x100003e00 != 0 {
            /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
          }
        }
        else {
          v43 = &mut v42[3];
          v41 |= (v39 & 0x1f) << 0xc;
          v45 = v41 as u64;
          if v41 <= 0x20 && 1 << (v45 & 0x3f) & 0x100003e00 != 0 {
            /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
          }
        }
      }
      else {
        v43 = &mut v42[2];
        v39 = v42[1] & 0x3f | (v39 & 0x1f) << 6;
        v45 = v39 as u64;
        if v39 <= 0x20 && 1 << (v45 & 0x3f) & 0x100003e00 != 0 {
          /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
        }
      }
      v39 = v45 as u32;
      if 0x85 <= v39 {
        v41 = v39 >> 8;
        if 0x20 <= v41 { // branch-flip
          if v41 != 0x20 { // branch-flip
            if (v41 == 0x30 && (v39 == 0x3000)) {
              /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
            }
          }
          else {
            v150 = (WHITESPACE_MAP[v45 & 0xff] as u8) >> 1;
// label_1025ff580:
            if v150 & 1 != 0 {
              /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
            }
          }
        }
        else {
          if v41 == 0 {
            v150 = WHITESPACE_MAP[v45 & 0xff] as u8;
            /* kuna: unstructured goto to label_1025ff580 */ panic!("kuna: unstructured goto to label_1025ff580");
          }
          if (v41 == 0x16 && (v39 == 0x1680)) {
            /* kuna: unstructured goto to label_1025ff58c */ panic!("kuna: unstructured goto to label_1025ff58c");
          }
        }
      }
      v32 = &mut v43[v32 as i64 - v42 as i64];
      v42 = v43;
      if !(v43 != (a0 + a1) as *mut u8) {
        break;
      }
    }
    v32 = v28;
// label_1025ff58c:
    if v32 != core::ptr::null_mut__ { // branch-flip
      if v28 <= v32 { // branch-flip
        if v32 != v28 {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v28,0,v32,0x109636740); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
        }
      }
      else {
        if (*((v24 as i64 + v32 as i64) as *mut u8) as u8) <= 0xbf {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v28,0,v32,0x109636740);
        }
        v28 = v32;
      }
    }
    else {
      v28 = core::ptr::null_mut__;
    }
  }
  v38 = (v24 as i64 + v28 as i64) as *mut [u8; 6];
  loop {
    v37 = v38;
    if v24 == v37 {
      return 0;
    }
    v38 = (v37 as i64 + -1) as *mut [u8; 6];
    v150 = *(v38 as *mut u8);
    v39 = (v150 as u8) as u32;
    if 0 <= v150 as u8 { // branch-flip
      v151 = (v150 as u8) >> 7;
      v5 = -((CONCAT13(v151 & dat_107e30a57,CONCAT12(v151 & dat_107e30a56,CONCAT11(v151 & dat_107e30a55,v150 & dat_107e30a54))) == dat_107e30a64) as u32);
      v6 = -((CONCAT13(v151 & dat_107e30a5b,CONCAT12(v151 & dat_107e30a5a,CONCAT11(v151 & dat_107e30a59,v150 & dat_107e30a58))) == dat_107e30a68) as u32);
      v7 = -((CONCAT13(v151 & dat_107e30a5f,CONCAT12(v151 & dat_107e30a5e,CONCAT11(v151 & dat_107e30a5d,v150 & dat_107e30a5c))) == dat_107e30a6c) as u32);
      v3[4] = v5 as u8;
      v3._0_4_ = -((CONCAT13(v151 & dat_107e30a53,CONCAT12(v151 & dat_107e30a52,CONCAT11(v151 & dat_107e30a51,v150 & dat_107e30a50))) == dat_107e30a60) as u32);
      v3[5] = (v5 >> 8) as u8;
      v3[6] = (v5 >> 0x10) as u8;
      v3[7] = (v5 >> 0x18) as u8;
      v3[8] = v6 as u8;
      v3[9] = (v6 >> 8) as u8;
      v3[10] = (v6 >> 0x10) as u8;
      v3[0xb] = (v6 >> 0x18) as u8;
      v3[0xc] = v7 as u8;
      v3[0xd] = (v7 >> 8) as u8;
      v3[0xe] = (v7 >> 0x10) as u8;
      v3[0xf] = (v7 >> 0x18) as u8;
      v41 = NEON_umaxv(v3._0_16_,4);
    }
    else {
      v38 = (v37 as i64 + -2) as *mut [u8; 6];
      v151 = *(v38 as *mut u8);
      if 0xc0 <= (v151 as u8) { // branch-flip
        v41 = (v151 as u8) as i32 & 0x1f;
      }
      else {
        v38 = (v37 as i64 + -3) as *mut [u8; 6];
        v152 = *(v38 as *mut u8);
        if 0xc0 <= (v152 as u8) { // branch-flip
          v39 = (v152 as u8) as i32 & 0xf;
        }
        else {
          v38 = (v37 as i64 + -4) as *mut [u8; 6];
          v39 = v152 & 0x3f | (*(v38 as *mut u8) & 7) << 6;
        }
        v41 = v151 & 0x3f | v39 << 6;
      }
      v41 <<= 6;
      v39 = (v150 as u8) as i32 & 0x3f | v41;
      v152 = (v41 >> 0x10) as u8;
      v151 = (v41 >> 8) as u8;
      v150 = v39 as u8;
      v5 = -((CONCAT12(v152 & dat_107e30a56,CONCAT11(v151 & dat_107e30a55,v150 & dat_107e30a54)) == dat_107e30a64) as u32);
      v6 = -((CONCAT12(v152 & dat_107e30a5a,CONCAT11(v151 & dat_107e30a59,v150 & dat_107e30a58)) == dat_107e30a68) as u32);
      v7 = -((CONCAT12(v152 & dat_107e30a5e,CONCAT11(v151 & dat_107e30a5d,v150 & dat_107e30a5c)) == dat_107e30a6c) as u32);
      v4[4] = v5 as u8;
      v4._0_4_ = -((CONCAT12(v152 & dat_107e30a52,CONCAT11(v151 & dat_107e30a51,v150 & dat_107e30a50)) == dat_107e30a60) as u32);
      v4[5] = (v5 >> 8) as u8;
      v4[6] = (v5 >> 0x10) as u8;
      v4[7] = (v5 >> 0x18) as u8;
      v4[8] = v6 as u8;
      v4[9] = (v6 >> 8) as u8;
      v4[10] = (v6 >> 0x10) as u8;
      v4[0xb] = (v6 >> 0x18) as u8;
      v4[0xc] = v7 as u8;
      v4[0xd] = (v7 >> 8) as u8;
      v4[0xe] = (v7 >> 0x10) as u8;
      v4[0xf] = (v7 >> 0x18) as u8;
      v41 = NEON_umaxv(v4._0_16_,4);
    }
    if !(((v41 & 1 != 0 || (v39 == 0x22)) || (v39 == 0x27))) {
      break;
    }
  }
  v45 = v37 as i64 - v24 as i64;
  if 7 <= v45 { // branch-flip
    if 0x15 <= v45 { // branch-flip
      v208 = _keys__;
      v209 = 5;
      v207 = v45;
      if 0x46 <= v45 { // branch-flip
        v40 = 0;
        loop {
          v2 = (v29 + a0 + 0x20 + v40) as *mut [u8; 16];
          v175 = v2[-1][0];
          v176 = v2[-1][1];
          v177 = v2[-1][2];
          v178 = v2[-1][3];
          v179 = v2[-1][4];
          v180 = v2[-1][5];
          v181 = v2[-1][6];
          v182 = v2[-1][7];
          v183 = v2[-1][8];
          v184 = v2[-1][9];
          v185 = v2[-1][10];
          v186 = v2[-1][0xb];
          v187 = v2[-1][0xc];
          v188 = v2[-1][0xd];
          v189 = v2[-1][0xe];
          v190 = v2[-1][0xf];
          v150 = -(v2[-2][0xb] == b's');
          v151 = -(v2[-2][0xc] == b's');
          v152 = -(v2[-2][0xd] == b's');
          v153 = -(v2[-2][0xe] == b's');
          v154 = -(v2[-2][0xf] == b's');
          v155 = -(v2[-1][0] == b's');
          v156 = -(v2[-1][1] == b's');
          v157 = -(v2[-1][2] == b's');
          v158 = -(v2[-1][3] == b's');
          v50[0] = -(v2[-2][0] == b'/') & -(v2[-2][4] == b's');
          v50[1] = -(v2[-2][1] == b'/') & -(v2[-2][5] == b's');
          v50[2] = -(v2[-2][2] == b'/') & -(v2[-2][6] == b's');
          v50[3] = -(v2[-2][3] == b'/') & -(v2[-2][7] == b's');
          v50[4] = -(v2[-2][4] == b'/') & -(v2[-2][8] == b's');
          v50[5] = -(v2[-2][5] == b'/') & -(v2[-2][9] == b's');
          v50[6] = -(v2[-2][6] == b'/') & -(v2[-2][10] == b's');
          v50[7] = -(v2[-2][7] == b'/') & v150;
          v50[8] = -(v2[-2][8] == b'/') & v151;
          v50[9] = -(v2[-2][9] == b'/') & v152;
          v50[10] = -(v2[-2][10] == b'/') & v153;
          v50[0xb] = -(v2[-2][0xb] == b'/') & v154;
          v50[0xc] = -(v2[-2][0xc] == b'/') & v155;
          v50[0xd] = -(v2[-2][0xd] == b'/') & v156;
          v50[0xe] = -(v2[-2][0xe] == b'/') & v157;
          v50[0xf] = -(v2[-2][0xf] == b'/') & v158;
          v191 = v2[-1][4];
          v192 = v2[-1][5];
          v193 = v2[-1][6];
          v194 = v2[-1][7];
          v195 = v2[-1][8];
          v196 = v2[-1][9];
          v197 = v2[-1][10];
          v198 = v2[-1][0xb];
          v199 = v2[-1][0xc];
          v200 = v2[-1][0xd];
          v201 = v2[-1][0xe];
          v202 = v2[-1][0xf];
          v203 = (*v2)[0];
          v204 = (*v2)[1];
          v205 = (*v2)[2];
          v206 = (*v2)[3];
          v61._0_16_ = *v2;
          v4._0_16_ = v2[1];
          v159 = (*v2)[4];
          v160 = (*v2)[5];
          v161 = (*v2)[6];
          v162 = (*v2)[7];
          v163 = (*v2)[8];
          v164 = (*v2)[9];
          v165 = (*v2)[10];
          v166 = (*v2)[0xb];
          v167 = (*v2)[0xc];
          v168 = (*v2)[0xd];
          v169 = (*v2)[0xe];
          v170 = (*v2)[0xf];
          v171 = v2[1][0];
          v172 = v2[1][1];
          v173 = v2[1][2];
          v174 = v2[1][3];
          v3._0_16_ = *(&mut v2[1][4] as *mut [u8; 16]);
          v149._1_15_ = SUB1615(ZEXT916(CONCAT18(v158,CONCAT17(v157,CONCAT16(v156,CONCAT15(v155,CONCAT14(v154,CONCAT13(v153,CONCAT12(v152,CONCAT11(v151,v150))))))))) << 0x38,1);
          v149[0] = NEON_umaxv(v50._0_16_,1);
          if SUB164(v149._0_16_,0) & 1 != 0 { // branch-flip
            v54 = v50[0] & v8;
            v65[1] = v50[1] & v9;
            v65[2] = v50[2] & v10;
            v65[3] = v50[3] & v11;
            v65[4] = v50[4] & v12;
            v65[5] = v50[5] & v13;
            v65[6] = v50[6] & v14;
            v65[7] = v50[7] & v15;
            v65[8] = v50[8] & v16;
            v65[9] = v50[9] & v17;
            v65[10] = v50[10] & v18;
            v65[0xb] = v50[0xb] & v19;
            v65[0xc] = v50[0xc] & v20;
            v65[0xd] = v50[0xd] & v21;
            v65[0xe] = v50[0xe] & v22;
            v65[0xf] = v50[0xf] & v23;
            v50._0_16_ = NEON_ext(v65._0_16_,v65._0_16_,8,1);
            v77._0_4_ = (v65[1] as u32) << 0x10;
            v77._5_11_ = SUB1611(v65._0_16_,5);
            v77[4] = v65[2];
            v90._7_9_ = SUB169(v65._0_16_,7);
            v90._0_6_ = SUB166(v77._0_16_,0);
            v90[6] = v65[3];
            v102._9_7_ = SUB167(v65._0_16_,9);
            v102._0_8_ = SUB168(v90._0_16_,0);
            v102[8] = v65[4];
            v115._11_5_ = SUB165(v65._0_16_,0xb);
            v115._0_10_ = SUB1610(v102._0_16_,0);
            v115[10] = v65[5];
            v127._13_3_ = SUB163(v65._0_16_,0xd);
            v127._0_12_ = SUB1612(v115._0_16_,0);
            v127[0xc] = v65[6];
            v139._0_14_ = SUB1614(v127._0_16_,0);
            v139[0xe] = v65[7];
            v139[0xf] = v65[0xf];
            v66._2_14_ = SUB1614(v139._0_16_,2);
            v66._0_2_ = CONCAT11(SUB161(v50._0_16_,0),v54);
            v78._4_12_ = SUB1612(v139._0_16_,4);
            v78._0_4_ = CONCAT13(SUB161(v50._0_16_,1),SUB163(v66._0_16_,0));
            v89._6_10_ = SUB1610(v139._0_16_,6);
            v89._0_6_ = CONCAT15(SUB161(v50._0_16_,2),SUB165(v78._0_16_,0));
            v101._8_8_ = SUB168(v139._0_16_,8);
            v101._0_8_ = CONCAT17(SUB161(v50._0_16_,3),SUB167(v89._0_16_,0));
            v109._10_6_ = SUB166(v139._0_16_,10);
            v109._0_9_ = SUB169(v101._0_16_,0);
            v109[9] = SUB161(v50._0_16_,4);
            v121._12_4_ = SUB164(v139._0_16_,0xc);
            v121._0_11_ = SUB1611(v109._0_16_,0);
            v121[0xb] = SUB161(v50._0_16_,5);
            v133._14_2_ = SUB162(v139._0_16_,0xe);
            v133._0_13_ = SUB1613(v121._0_16_,0);
            v133[0xd] = SUB161(v50._0_16_,6);
            v145._0_15_ = SUB1615(v133._0_16_,0);
            v145[0xf] = SUB161(v50._0_16_,7);
            v46 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&mut v24,v40,v66._0_2_ + ((v78._0_4_ as u32) >> 0x10) as i16 + ((v89._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v101._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v50._0_16_,4),v65[4]) + CONCAT11(SUB161(v50._0_16_,5),v65[5]) + CONCAT11(SUB161(v50._0_16_,6),v65[6]) + SUB162(v145._0_16_,0xe),0);
          }
          else {
            v46 = 0;
          }
          v51 = -(v175 == b'/') & -(v191 == b's') & v8;
          v58[1] = -(v176 == b'/') & -(v192 == b's') & v9;
          v58[2] = -(v177 == b'/') & -(v193 == b's') & v10;
          v58[3] = -(v178 == b'/') & -(v194 == b's') & v11;
          v58[4] = -(v179 == b'/') & -(v195 == b's') & v12;
          v58[5] = -(v180 == b'/') & -(v196 == b's') & v13;
          v58[6] = -(v181 == b'/') & -(v197 == b's') & v14;
          v58[7] = -(v182 == b'/') & -(v198 == b's') & v15;
          v58[8] = -(v183 == b'/') & -(v199 == b's') & v16;
          v58[9] = -(v184 == b'/') & -(v200 == b's') & v17;
          v58[10] = -(v185 == b'/') & -(v201 == b's') & v18;
          v58[0xb] = -(v186 == b'/') & -(v202 == b's') & v19;
          v58[0xc] = -(v187 == b'/') & -(v203 == b's') & v20;
          v58[0xd] = -(v188 == b'/') & -(v204 == b's') & v21;
          v58[0xe] = -(v189 == b'/') & -(v205 == b's') & v22;
          v58[0xf] = -(v190 == b'/') & -(v206 == b's') & v23;
          v50._0_16_ = NEON_ext(v58._0_16_,v58._0_16_,8,1);
          v71._0_4_ = (v58[1] as u32) << 0x10;
          v71._5_11_ = SUB1611(v58._0_16_,5);
          v71[4] = v58[2];
          v84._7_9_ = SUB169(v58._0_16_,7);
          v84._0_6_ = SUB166(v71._0_16_,0);
          v84[6] = v58[3];
          v96._9_7_ = SUB167(v58._0_16_,9);
          v96._0_8_ = SUB168(v84._0_16_,0);
          v96[8] = v58[4];
          v112._11_5_ = SUB165(v58._0_16_,0xb);
          v112._0_10_ = SUB1610(v96._0_16_,0);
          v112[10] = v58[5];
          v124._13_3_ = SUB163(v58._0_16_,0xd);
          v124._0_12_ = SUB1612(v112._0_16_,0);
          v124[0xc] = v58[6];
          v136._0_14_ = SUB1614(v124._0_16_,0);
          v136[0xe] = v58[7];
          v136[0xf] = v58[0xf];
          v59._2_14_ = SUB1614(v136._0_16_,2);
          v59._0_2_ = CONCAT11(SUB161(v50._0_16_,0),v51);
          v72._4_12_ = SUB1612(v136._0_16_,4);
          v72._0_4_ = CONCAT13(SUB161(v50._0_16_,1),SUB163(v59._0_16_,0));
          v83._6_10_ = SUB1610(v136._0_16_,6);
          v83._0_6_ = CONCAT15(SUB161(v50._0_16_,2),SUB165(v72._0_16_,0));
          v95._8_8_ = SUB168(v136._0_16_,8);
          v95._0_8_ = CONCAT17(SUB161(v50._0_16_,3),SUB167(v83._0_16_,0));
          v106._10_6_ = SUB166(v136._0_16_,10);
          v106._0_9_ = SUB169(v95._0_16_,0);
          v106[9] = SUB161(v50._0_16_,4);
          v118._12_4_ = SUB164(v136._0_16_,0xc);
          v118._0_11_ = SUB1611(v106._0_16_,0);
          v118[0xb] = SUB161(v50._0_16_,5);
          v130._14_2_ = SUB162(v136._0_16_,0xe);
          v130._0_13_ = SUB1613(v118._0_16_,0);
          v130[0xd] = SUB161(v50._0_16_,6);
          v142._0_15_ = SUB1615(v130._0_16_,0);
          v142[0xf] = SUB161(v50._0_16_,7);
          v60 = v59._0_2_ + ((v72._0_4_ as u32) >> 0x10) as i16 + ((v83._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v95._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v50._0_16_,4),v58[4]) + CONCAT11(SUB161(v50._0_16_,5),v58[5]) + CONCAT11(SUB161(v50._0_16_,6),v58[6]) + SUB162(v142._0_16_,0xe);
          if v60 != 0 {
            v46 = (v46 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&mut v24,v40 + 0x10,v60,v46)) as u64;
          }
          v52 = -(SUB161(v61._0_16_,0) == b'/') & -(v159 == b's') & v8;
          v61[1] = -(SUB161(v61._0_16_,1) == b'/') & -(v160 == b's') & v9;
          v61[2] = -(SUB161(v61._0_16_,2) == b'/') & -(v161 == b's') & v10;
          v61[3] = -(SUB161(v61._0_16_,3) == b'/') & -(v162 == b's') & v11;
          v61[4] = -(SUB161(v61._0_16_,4) == b'/') & -(v163 == b's') & v12;
          v61[5] = -(SUB161(v61._0_16_,5) == b'/') & -(v164 == b's') & v13;
          v61[6] = -(SUB161(v61._0_16_,6) == b'/') & -(v165 == b's') & v14;
          v61[7] = -(SUB161(v61._0_16_,7) == b'/') & -(v166 == b's') & v15;
          v61[8] = -(SUB161(v61._0_16_,8) == b'/') & -(v167 == b's') & v16;
          v61[9] = -(SUB161(v61._0_16_,9) == b'/') & -(v168 == b's') & v17;
          v61[10] = -(SUB161(v61._0_16_,10) == b'/') & -(v169 == b's') & v18;
          v61[0xb] = -(SUB161(v61._0_16_,0xb) == b'/') & -(v170 == b's') & v19;
          v61[0xc] = -(SUB161(v61._0_16_,0xc) == b'/') & -(v171 == b's') & v20;
          v61[0xd] = -(SUB161(v61._0_16_,0xd) == b'/') & -(v172 == b's') & v21;
          v61[0xe] = -(SUB161(v61._0_16_,0xe) == b'/') & -(v173 == b's') & v22;
          v61[0xf] = -(SUB161(v61._0_16_,0xf) == b'/') & -(v174 == b's') & v23;
          v50._0_16_ = NEON_ext(v61._0_16_,v61._0_16_,8,1);
          v73._0_4_ = (v61[1] as u32) << 0x10;
          v73._5_11_ = SUB1611(v61._0_16_,5);
          v73[4] = v61[2];
          v86._7_9_ = SUB169(v61._0_16_,7);
          v86._0_6_ = SUB166(v73._0_16_,0);
          v86[6] = v61[3];
          v98._9_7_ = SUB167(v61._0_16_,9);
          v98._0_8_ = SUB168(v86._0_16_,0);
          v98[8] = v61[4];
          v113._11_5_ = SUB165(v61._0_16_,0xb);
          v113._0_10_ = SUB1610(v98._0_16_,0);
          v113[10] = v61[5];
          v125._13_3_ = SUB163(v61._0_16_,0xd);
          v125._0_12_ = SUB1612(v113._0_16_,0);
          v125[0xc] = v61[6];
          v137._0_14_ = SUB1614(v125._0_16_,0);
          v137[0xe] = v61[7];
          v137[0xf] = v61[0xf];
          v62._2_14_ = SUB1614(v137._0_16_,2);
          v62._0_2_ = CONCAT11(SUB161(v50._0_16_,0),v52);
          v74._4_12_ = SUB1612(v137._0_16_,4);
          v74._0_4_ = CONCAT13(SUB161(v50._0_16_,1),SUB163(v62._0_16_,0));
          v85._6_10_ = SUB1610(v137._0_16_,6);
          v85._0_6_ = CONCAT15(SUB161(v50._0_16_,2),SUB165(v74._0_16_,0));
          v97._8_8_ = SUB168(v137._0_16_,8);
          v97._0_8_ = CONCAT17(SUB161(v50._0_16_,3),SUB167(v85._0_16_,0));
          v107._10_6_ = SUB166(v137._0_16_,10);
          v107._0_9_ = SUB169(v97._0_16_,0);
          v107[9] = SUB161(v50._0_16_,4);
          v119._12_4_ = SUB164(v137._0_16_,0xc);
          v119._0_11_ = SUB1611(v107._0_16_,0);
          v119[0xb] = SUB161(v50._0_16_,5);
          v131._14_2_ = SUB162(v137._0_16_,0xe);
          v131._0_13_ = SUB1613(v119._0_16_,0);
          v131[0xd] = SUB161(v50._0_16_,6);
          v143._0_15_ = SUB1615(v131._0_16_,0);
          v143[0xf] = SUB161(v50._0_16_,7);
          v60 = v62._0_2_ + ((v74._0_4_ as u32) >> 0x10) as i16 + ((v85._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v97._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v50._0_16_,4),v61[4]) + CONCAT11(SUB161(v50._0_16_,5),v61[5]) + CONCAT11(SUB161(v50._0_16_,6),v61[6]) + SUB162(v143._0_16_,0xe);
          if v60 != 0 {
            v46 = (v46 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&mut v24,v40 + 0x20,v60,v46)) as u64;
          }
          v53 = -(SUB161(v4._0_16_,0) == b'/') & -(SUB161(v3._0_16_,0) == b's') & v8;
          v63[1] = -(SUB161(v4._0_16_,1) == b'/') & -(SUB161(v3._0_16_,1) == b's') & v9;
          v63[2] = -(SUB161(v4._0_16_,2) == b'/') & -(SUB161(v3._0_16_,2) == b's') & v10;
          v63[3] = -(SUB161(v4._0_16_,3) == b'/') & -(SUB161(v3._0_16_,3) == b's') & v11;
          v63[4] = -(SUB161(v4._0_16_,4) == b'/') & -(SUB161(v3._0_16_,4) == b's') & v12;
          v63[5] = -(SUB161(v4._0_16_,5) == b'/') & -(SUB161(v3._0_16_,5) == b's') & v13;
          v63[6] = -(SUB161(v4._0_16_,6) == b'/') & -(SUB161(v3._0_16_,6) == b's') & v14;
          v63[7] = -(SUB161(v4._0_16_,7) == b'/') & -(SUB161(v3._0_16_,7) == b's') & v15;
          v63[8] = -(SUB161(v4._0_16_,8) == b'/') & -(SUB161(v3._0_16_,8) == b's') & v16;
          v63[9] = -(SUB161(v4._0_16_,9) == b'/') & -(SUB161(v3._0_16_,9) == b's') & v17;
          v63[10] = -(SUB161(v4._0_16_,10) == b'/') & -(SUB161(v3._0_16_,10) == b's') & v18;
          v63[0xb] = -(SUB161(v4._0_16_,0xb) == b'/') & -(SUB161(v3._0_16_,0xb) == b's') & v19;
          v63[0xc] = -(SUB161(v4._0_16_,0xc) == b'/') & -(SUB161(v3._0_16_,0xc) == b's') & v20;
          v63[0xd] = -(SUB161(v4._0_16_,0xd) == b'/') & -(SUB161(v3._0_16_,0xd) == b's') & v21;
          v63[0xe] = -(SUB161(v4._0_16_,0xe) == b'/') & -(SUB161(v3._0_16_,0xe) == b's') & v22;
          v63[0xf] = -(SUB161(v4._0_16_,0xf) == b'/') & -(SUB161(v3._0_16_,0xf) == b's') & v23;
          v4._0_16_ = NEON_ext(v63._0_16_,v63._0_16_,8,1);
          v75._0_4_ = (v63[1] as u32) << 0x10;
          v75._5_11_ = SUB1611(v63._0_16_,5);
          v75[4] = v63[2];
          v88._7_9_ = SUB169(v63._0_16_,7);
          v88._0_6_ = SUB166(v75._0_16_,0);
          v88[6] = v63[3];
          v100._9_7_ = SUB167(v63._0_16_,9);
          v100._0_8_ = SUB168(v88._0_16_,0);
          v100[8] = v63[4];
          v114._11_5_ = SUB165(v63._0_16_,0xb);
          v114._0_10_ = SUB1610(v100._0_16_,0);
          v114[10] = v63[5];
          v126._13_3_ = SUB163(v63._0_16_,0xd);
          v126._0_12_ = SUB1612(v114._0_16_,0);
          v126[0xc] = v63[6];
          v138._0_14_ = SUB1614(v126._0_16_,0);
          v138[0xe] = v63[7];
          v138[0xf] = v63[0xf];
          v64._2_14_ = SUB1614(v138._0_16_,2);
          v64._0_2_ = CONCAT11(SUB161(v4._0_16_,0),v53);
          v76._4_12_ = SUB1612(v138._0_16_,4);
          v76._0_4_ = CONCAT13(SUB161(v4._0_16_,1),SUB163(v64._0_16_,0));
          v87._6_10_ = SUB1610(v138._0_16_,6);
          v87._0_6_ = CONCAT15(SUB161(v4._0_16_,2),SUB165(v76._0_16_,0));
          v99._8_8_ = SUB168(v138._0_16_,8);
          v99._0_8_ = CONCAT17(SUB161(v4._0_16_,3),SUB167(v87._0_16_,0));
          v108._10_6_ = SUB166(v138._0_16_,10);
          v108._0_9_ = SUB169(v99._0_16_,0);
          v108[9] = SUB161(v4._0_16_,4);
          v120._12_4_ = SUB164(v138._0_16_,0xc);
          v120._0_11_ = SUB1611(v108._0_16_,0);
          v120[0xb] = SUB161(v4._0_16_,5);
          v132._14_2_ = SUB162(v138._0_16_,0xe);
          v132._0_13_ = SUB1613(v120._0_16_,0);
          v132[0xd] = SUB161(v4._0_16_,6);
          v144._0_15_ = SUB1615(v132._0_16_,0);
          v144[0xf] = SUB161(v4._0_16_,7);
          v60 = v64._0_2_ + ((v76._0_4_ as u32) >> 0x10) as i16 + ((v87._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v99._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v4._0_16_,4),v63[4]) + CONCAT11(SUB161(v4._0_16_,5),v63[5]) + CONCAT11(SUB161(v4._0_16_,6),v63[6]) + SUB162(v144._0_16_,0xe);
          if v60 != 0 {
            v46 = (v46 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&mut v24,v40 + 0x30,v60,v46)) as u64;
          }
          v30 = v40 + 0x40;
          if v40 + 0x85 >= v45 {
            break;
          }
          v40 += 0x40;
          v30 = v40;
          if !(v46 & 1 == 0) {
            break;
          }
        }
      }
      else {
        v46 = 0;
        v30 = 0;
      }
      v23 = dat_10774e81f;
      v22 = dat_10774e81e;
      v21 = dat_10774e81d;
      v20 = dat_10774e81c;
      v19 = dat_10774e81b;
      v18 = dat_10774e81a;
      v17 = dat_10774e819;
      v16 = dat_10774e818;
      v15 = dat_10774e817;
      v14 = dat_10774e816;
      v13 = dat_10774e815;
      v12 = dat_10774e814;
      v11 = dat_10774e813;
      v10 = dat_10774e812;
      v9 = dat_10774e811;
      v8 = dat_10774e810;
      if (v46 & 1 == 0 && (v30 + 0x15 < v45)) {
        loop {
          v31 = (a0 + v29 + v30) as *mut u8;
          v47[0] = -(*v31 == b'/') & -(v31[4] == b's');
          v47[1] = -(v31[1] == b'/') & -(v31[5] == b's');
          v47[2] = -(v31[2] == b'/') & -(v31[6] == b's');
          v47[3] = -(v31[3] == b'/') & -(v31[7] == b's');
          v47[4] = -(v31[4] == b'/') & -(v31[8] == b's');
          v47[5] = -(v31[5] == b'/') & -(v31[9] == b's');
          v47[6] = -(v31[6] == b'/') & -(v31[10] == b's');
          v47[7] = -(v31[7] == b'/') & -(v31[0xb] == b's');
          v47[8] = -(v31[8] == b'/') & -(v31[0xc] == b's');
          v47[9] = -(v31[9] == b'/') & -(v31[0xd] == b's');
          v47[10] = -(v31[10] == b'/') & -(v31[0xe] == b's');
          v47[0xb] = -(v31[0xb] == b'/') & -(v31[0xf] == b's');
          v47[0xc] = -(v31[0xc] == b'/') & -(v31[0x10] == b's');
          v47[0xd] = -(v31[0xd] == b'/') & -(v31[0x11] == b's');
          v47[0xe] = -(v31[0xe] == b'/') & -(v31[0x12] == b's');
          v47[0xf] = -(v31[0xf] == b'/') & -(v31[0x13] == b's');
          v147._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v31[0x13] == b's'),CONCAT17(-(v31[0x12] == b's'),CONCAT16(-(v31[0x11] == b's'),CONCAT15(-(v31[0x10] == b's'),CONCAT14(-(v31[0xf] == b's'),CONCAT13(-(v31[0xe] == b's'),CONCAT12(-(v31[0xd] == b's'),CONCAT11(-(v31[0xc] == b's'),-(v31[0xb] == b's')))))))))) << 0x38,1);
          v147[0] = NEON_umaxv(v47._0_16_,1);
          if SUB164(v147._0_16_,0) & 1 != 0 { // branch-flip
            v48 = v47[0] & v8;
            v56[1] = v47[1] & v9;
            v56[2] = v47[2] & v10;
            v56[3] = v47[3] & v11;
            v56[4] = v47[4] & v12;
            v56[5] = v47[5] & v13;
            v56[6] = v47[6] & v14;
            v56[7] = v47[7] & v15;
            v56[8] = v47[8] & v16;
            v56[9] = v47[9] & v17;
            v56[10] = v47[10] & v18;
            v56[0xb] = v47[0xb] & v19;
            v56[0xc] = v47[0xc] & v20;
            v56[0xd] = v47[0xd] & v21;
            v56[0xe] = v47[0xe] & v22;
            v56[0xf] = v47[0xf] & v23;
            v4._0_16_ = NEON_ext(v56._0_16_,v56._0_16_,8,1);
            v69._0_4_ = (v56[1] as u32) << 0x10;
            v69._5_11_ = SUB1611(v56._0_16_,5);
            v69[4] = v56[2];
            v82._7_9_ = SUB169(v56._0_16_,7);
            v82._0_6_ = SUB166(v69._0_16_,0);
            v82[6] = v56[3];
            v94._9_7_ = SUB167(v56._0_16_,9);
            v94._0_8_ = SUB168(v82._0_16_,0);
            v94[8] = v56[4];
            v111._11_5_ = SUB165(v56._0_16_,0xb);
            v111._0_10_ = SUB1610(v94._0_16_,0);
            v111[10] = v56[5];
            v123._13_3_ = SUB163(v56._0_16_,0xd);
            v123._0_12_ = SUB1612(v111._0_16_,0);
            v123[0xc] = v56[6];
            v135._0_14_ = SUB1614(v123._0_16_,0);
            v135[0xe] = v56[7];
            v135[0xf] = v56[0xf];
            v57._2_14_ = SUB1614(v135._0_16_,2);
            v57._0_2_ = CONCAT11(SUB161(v4._0_16_,0),v48);
            v70._4_12_ = SUB1612(v135._0_16_,4);
            v70._0_4_ = CONCAT13(SUB161(v4._0_16_,1),SUB163(v57._0_16_,0));
            v81._6_10_ = SUB1610(v135._0_16_,6);
            v81._0_6_ = CONCAT15(SUB161(v4._0_16_,2),SUB165(v70._0_16_,0));
            v93._8_8_ = SUB168(v135._0_16_,8);
            v93._0_8_ = CONCAT17(SUB161(v4._0_16_,3),SUB167(v81._0_16_,0));
            v105._10_6_ = SUB166(v135._0_16_,10);
            v105._0_9_ = SUB169(v93._0_16_,0);
            v105[9] = SUB161(v4._0_16_,4);
            v117._12_4_ = SUB164(v135._0_16_,0xc);
            v117._0_11_ = SUB1611(v105._0_16_,0);
            v117[0xb] = SUB161(v4._0_16_,5);
            v129._14_2_ = SUB162(v135._0_16_,0xe);
            v129._0_13_ = SUB1613(v117._0_16_,0);
            v129[0xd] = SUB161(v4._0_16_,6);
            v141._0_15_ = SUB1615(v129._0_16_,0);
            v141[0xf] = SUB161(v4._0_16_,7);
            v46 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&mut v24,v30,v57._0_2_ + ((v70._0_4_ as u32) >> 0x10) as i16 + ((v81._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v93._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v4._0_16_,4),v56[4]) + CONCAT11(SUB161(v4._0_16_,5),v56[5]) + CONCAT11(SUB161(v4._0_16_,6),v56[6]) + SUB162(v141._0_16_,0xe),0);
          }
          else {
            v46 = 0;
          }
          if !((v30 + 0x25 < v45 && (v30 = v30 + 0x10, v46 & 1 == 0))) {
            break;
          }
        }
      }
      v31 = (a0 + v29 + (v45 - 0x15)) as *mut u8;
      v49[0] = -(*v31 == b'/') & -(v31[4] == b's');
      v49[1] = -(v31[1] == b'/') & -(v31[5] == b's');
      v49[2] = -(v31[2] == b'/') & -(v31[6] == b's');
      v49[3] = -(v31[3] == b'/') & -(v31[7] == b's');
      v49[4] = -(v31[4] == b'/') & -(v31[8] == b's');
      v49[5] = -(v31[5] == b'/') & -(v31[9] == b's');
      v49[6] = -(v31[6] == b'/') & -(v31[10] == b's');
      v49[7] = -(v31[7] == b'/') & -(v31[0xb] == b's');
      v49[8] = -(v31[8] == b'/') & -(v31[0xc] == b's');
      v49[9] = -(v31[9] == b'/') & -(v31[0xd] == b's');
      v49[10] = -(v31[10] == b'/') & -(v31[0xe] == b's');
      v49[0xb] = -(v31[0xb] == b'/') & -(v31[0xf] == b's');
      v49[0xc] = -(v31[0xc] == b'/') & -(v31[0x10] == b's');
      v49[0xd] = -(v31[0xd] == b'/') & -(v31[0x11] == b's');
      v49[0xe] = -(v31[0xe] == b'/') & -(v31[0x12] == b's');
      v49[0xf] = -(v31[0xf] == b'/') & -(v31[0x13] == b's');
      v148._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v31[0x13] == b's'),CONCAT17(-(v31[0x12] == b's'),CONCAT16(-(v31[0x11] == b's'),CONCAT15(-(v31[0x10] == b's'),CONCAT14(-(v31[0xf] == b's'),CONCAT13(-(v31[0xe] == b's'),CONCAT12(-(v31[0xd] == b's'),CONCAT11(-(v31[0xc] == b's'),-(v31[0xb] == b's')))))))))) << 0x38,1);
      v148[0] = NEON_umaxv(v49._0_16_,1);
      if SUB164(v148._0_16_,0) & 1 != 0 { // branch-flip
        v55 = v49[0] & dat_10774e810;
        v67[1] = v49[1] & dat_10774e811;
        v67[2] = v49[2] & dat_10774e812;
        v67[3] = v49[3] & dat_10774e813;
        v67[4] = v49[4] & dat_10774e814;
        v67[5] = v49[5] & dat_10774e815;
        v67[6] = v49[6] & dat_10774e816;
        v67[7] = v49[7] & dat_10774e817;
        v67[8] = v49[8] & dat_10774e818;
        v67[9] = v49[9] & dat_10774e819;
        v67[10] = v49[10] & dat_10774e81a;
        v67[0xb] = v49[0xb] & dat_10774e81b;
        v67[0xc] = v49[0xc] & dat_10774e81c;
        v67[0xd] = v49[0xd] & dat_10774e81d;
        v67[0xe] = v49[0xe] & dat_10774e81e;
        v67[0xf] = v49[0xf] & dat_10774e81f;
        v4._0_16_ = NEON_ext(v67._0_16_,v67._0_16_,8,1);
        v79._0_4_ = (v67[1] as u32) << 0x10;
        v79._5_11_ = SUB1611(v67._0_16_,5);
        v79[4] = v67[2];
        v92._7_9_ = SUB169(v67._0_16_,7);
        v92._0_6_ = SUB166(v79._0_16_,0);
        v92[6] = v67[3];
        v104._9_7_ = SUB167(v67._0_16_,9);
        v104._0_8_ = SUB168(v92._0_16_,0);
        v104[8] = v67[4];
        v116._11_5_ = SUB165(v67._0_16_,0xb);
        v116._0_10_ = SUB1610(v104._0_16_,0);
        v116[10] = v67[5];
        v128._13_3_ = SUB163(v67._0_16_,0xd);
        v128._0_12_ = SUB1612(v116._0_16_,0);
        v128[0xc] = v67[6];
        v140._0_14_ = SUB1614(v128._0_16_,0);
        v140[0xe] = v67[7];
        v140[0xf] = v67[0xf];
        v68._2_14_ = SUB1614(v140._0_16_,2);
        v68._0_2_ = CONCAT11(SUB161(v4._0_16_,0),v55);
        v80._4_12_ = SUB1612(v140._0_16_,4);
        v80._0_4_ = CONCAT13(SUB161(v4._0_16_,1),SUB163(v68._0_16_,0));
        v91._6_10_ = SUB1610(v140._0_16_,6);
        v91._0_6_ = CONCAT15(SUB161(v4._0_16_,2),SUB165(v80._0_16_,0));
        v103._8_8_ = SUB168(v140._0_16_,8);
        v103._0_8_ = CONCAT17(SUB161(v4._0_16_,3),SUB167(v91._0_16_,0));
        v110._10_6_ = SUB166(v140._0_16_,10);
        v110._0_9_ = SUB169(v103._0_16_,0);
        v110[9] = SUB161(v4._0_16_,4);
        v122._12_4_ = SUB164(v140._0_16_,0xc);
        v122._0_11_ = SUB1611(v110._0_16_,0);
        v122[0xb] = SUB161(v4._0_16_,5);
        v134._14_2_ = SUB162(v140._0_16_,0xe);
        v134._0_13_ = SUB1613(v122._0_16_,0);
        v134[0xd] = SUB161(v4._0_16_,6);
        v146._0_15_ = SUB1615(v134._0_16_,0);
        v146[0xf] = SUB161(v4._0_16_,7);
        if (v46 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&mut v24,v45 - 0x15,v68._0_2_ + ((v80._0_4_ as u32) >> 0x10) as i16 + ((v91._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v103._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v4._0_16_,4),v67[4]) + CONCAT11(SUB161(v4._0_16_,5),v67[5]) + CONCAT11(SUB161(v4._0_16_,6),v67[6]) + SUB162(v146._0_16_,0xe),v46 as u32 & 1)) & 1 == 0 {
          return 0;
        }
      }
      else if v46 & 1 == 0 {
        return 0;
      }
    }
    else {
      v45 += 1;
      while *(v24 as *mut i32) != 0x79656b2f || *((v24 as i64 + 4) as *mut i16) != 0x2f73 {
        v24 = (v24 as i64 + 1) as *mut [u8; 6];
        v45 -= 1;
        if v45 <= 6 {
          return 0;
        }
      }
    }
  }
  else {
    if v45 != 6 {
      return 0;
    }
    v45 = (*v24 as u64 & 0xff00ff00ff00ff00) >> 8 | (*v24 as u64 & 0xff00ff00ff00ff) << 8;
    v46 = v45 & 0xffff0000ffff;
    v45 = v46 >> 0x10 | ((v45 & 0xffff0000ffff0000) >> 0x10 | v46 << 0x10) << 0x20;
    v39 = (v45 < 0x2f6b6579732f0000) as u32;
    if 0x2f6b6579732f0001 <= v45 {
      v39 = 0xffffffff;
    }
    if v39 != 0 {
      return 0;
    }
  }
  return a0 + v29;
  while  {
    v31 = (v215 + -1 + v45) as *mut u8;
    v34 = (v213 + -1 + v211 + v45) as *mut u8;
    v45 -= 1;
    *v31 == *v34
  } {
// label_1025ff248:
    v29 = v211;
    if v45 == 0 {
      /* kuna: unstructured goto to label_1025ff3e0 */ panic!("kuna: unstructured goto to label_1025ff3e0");
    }
  }
  v211 += v209;
// label_1025ff1f0:
  v45 = v211 + v40;
  if v214 <= v45 {
    return 0;
  }
  /* kuna: unstructured goto to label_1025ff1fc */ panic!("kuna: unstructured goto to label_1025ff1fc");
  loop {
    if v216 <= v26 {
      /* kuna: unstructured goto to label_1025ff354 */ panic!("kuna: unstructured goto to label_1025ff354");
    }
    v45 = v26;
    if *((v215 + v26) as *mut u8) != *((v213 + v211 + v26) as *mut u8) {
      break;
    }
// label_1025ff174:
    v26 = v45 - 1;
    v29 = v211;
    if v45 <= v212 {
      /* kuna: unstructured goto to label_1025ff3e0 */ panic!("kuna: unstructured goto to label_1025ff3e0");
    }
  }
  v211 += v209;
  v212 = v216 - v209;
// label_1025ff114:
  v45 = v211 + v40;
  if v214 <= v45 {
    return 0;
  }
  /* kuna: unstructured goto to label_1025ff124 */ panic!("kuna: unstructured goto to label_1025ff124");
// label_1025ff354:
  v45 = 0x109630630;
  v4._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v26,v216);
  v214 = SUB168(v4._0_16_,8);
  v213 = SUB168(v4._0_16_,0);
  v207 = v45;
  v39 = v36;
// label_1025ff360:
  if 0x800 <= v39 { // branch-flip
    v40 = 3;
    if 0x10000 <= v39 {
      v40 = 4;
    }
  }
  else {
    v40 = 2;
  }
// label_1025ff38c:
  v207 = v40 + v207;
  if v207 != 0 {
    v25 = v207 == v214;
    if v214 <= v207 {
      /* kuna: unstructured goto to label_1025ff3bc */ panic!("kuna: unstructured goto to label_1025ff3bc");
    }
    v25 = *((v213 + v207) as *mut u8) == 0xc0;
    if *((v213 + v207) as *mut u8) <= 0xbf {
      /* kuna: unstructured goto to label_1025ff3ac */ panic!("kuna: unstructured goto to label_1025ff3ac");
    }
  }
// label_1025ff3c0:
  v29 = v214;
  if v207 != v214 {
    v29 = v207;
  }
  /* kuna: unstructured goto to label_1025ff3e0 */ panic!("kuna: unstructured goto to label_1025ff3e0");
}
