// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::SkillLoadError>::from_parse_failure
// Address: 0x10542f080; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_CswNYa5su7Pa_12agent_skillsNtB5_14SkillLoadError18from_parse_failure(mut a0: *mut struct_18, mut a1: *mut [u8; 16], mut a2: *mut i64, mut a3: u64) // return-dupe x6
{
  let mut v1: *mut u8; // x8
  let mut v2: *mut [u8; 16]; // x8
  let mut v3: u8; // b1 | b4 | ram 0x10774e810 | stack - 0x1c0
  let mut v4: u8; // h1 | h4 | ram 0x10774e811 | stack - 0x1bf
  let mut v5: u8; // ram 0x10774e812 | s1 | s4 | stack - 0x1be
  let mut v6: u8; // ram 0x10774e813 | s1 | s4 | stack - 0x1bd
  let mut v7: u8; // d1 | d4 | ram 0x10774e814 | stack - 0x1bc
  let mut v8: u8; // d1 | d4 | ram 0x10774e815 | stack - 0x1bb
  let mut v9: u8; // d1 | d4 | ram 0x10774e816 | stack - 0x1ba
  let mut v10: u8; // d1 | d4 | ram 0x10774e817 | stack - 0x1b9
  let mut v11: u8; // q1 | q4 | ram 0x10774e818 | stack - 0x1b8
  let mut v12: u8; // q1 | q4 | ram 0x10774e819 | stack - 0x1b7
  let mut v13: u8; // q1 | q4 | ram 0x10774e81a | stack - 0x1b6
  let mut v14: u8; // q1 | q4 | ram 0x10774e81b | stack - 0x1b5
  let mut v15: u8; // q1 | q4 | ram 0x10774e81c | stack - 0x1b4
  let mut v16: u8; // q1 | q4 | ram 0x10774e81d | stack - 0x1b3
  let mut v17: u8; // q1 | q4 | ram 0x10774e81e | stack - 0x1b2
  let mut v18: u8; // q1 | q4 | ram 0x10774e81f | stack - 0x1b1
  let mut v19: *mut i64; // d0 | stack - 0x1a8 | x1 | x23 | x8
  let mut v20: i64; // stack - 0x118 | x8
  let mut v21: *mut i64; // d0 | stack - 0x1a8 | stack - 0xf0 | x1 | x8
  let mut v22: [u8; 16]; // q1 | stack - 0x178 | stack - 0xc0
  let mut v23: i64; // d1 | q1 | stack - 0x108 | stack - 0x198 | x21 | x26 | x27
  let mut v24: u64; // x0 | x25
  let mut v25: i64; // q0 | q1 | stack - 0x100 | stack - 0x190 | stack - 0x208 | x0 | x22 | x26 | x27
  let mut v26: u64; // q0 | stack - 0x110 | stack - 0x1a0 | x28
  let mut v27: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v28: u8; // b0 | tmps1
  let mut v29: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v30: u8; // b0 | tmps1
  let mut v31: u8; // b0 | tmps1
  let mut v32: u8; // b0 | tmps1
  let mut v33: u8; // b0 | tmps1
  let mut v34: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v35: u8; // b0 | tmps1
  let mut v36: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v37: [u8; 16]; // h0 | q0
  let mut v38: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v39: [u8; 16]; // h0 | q0
  let mut v40: i16; // h0 | w2
  let mut v41: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x1f0 | tmpd1 | tmpq1 | tmps1
  let mut v42: [u8; 16]; // h0 | q0
  let mut v43: [u8; 16]; // d0 | h0 | q0 | q5 | s0 | stack - 0x1c0 | tmpd1 | tmpq1 | tmps1
  let mut v44: [u8; 16]; // h0 | q0 | q6 | stack - 0x1d0
  let mut v45: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v46: [u8; 16]; // h0 | q0
  let mut v47: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v48: [u8; 16]; // h0 | q0
  let mut v49: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v50: [u8; 16]; // q0 | s0
  let mut v51: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v52: [u8; 16]; // q0 | s0
  let mut v53: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v54: [u8; 16]; // q0 | s0
  let mut v55: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v56: [u8; 16]; // q0 | s0
  let mut v57: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v58: [u8; 16]; // q0 | s0
  let mut v59: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v60: [u8; 16]; // q0 | s0
  let mut v61: [u8; 16]; // d0 | q0
  let mut v62: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v65: [u8; 16]; // d0 | q0
  let mut v66: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0 | tmpd1
  let mut v75: [u8; 16]; // d0 | q0
  let mut v76: [u8; 16]; // d0 | q0 | tmpd1
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0 | tmpd1
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: [u8; 16]; // d0 | q0 | tmpd1
  let mut v81: [u8; 16]; // d0 | q0
  let mut v82: [u8; 16]; // d0 | q0 | tmpd1
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: [u8; 16]; // d0 | q0 | tmpd1
  let mut v85: [u8; 16]; // q0 | tmpd2
  let mut v86: [u8; 16]; // q0 | tmpd2
  let mut v87: [u8; 16]; // q0 | tmpd2
  let mut v88: [u8; 16]; // q0 | tmpd2
  let mut v89: [u8; 16]; // q0 | tmpd2
  let mut v90: [u8; 16]; // q0 | tmpd2
  let mut v91: [u8; 16]; // d0 | q0 | tmpd1
  let mut v92: [u8; 16]; // d0 | q0 | tmpd1
  let mut v93: [u8; 16]; // d0 | q0 | tmpd1
  let mut v94: [u8; 16]; // d0 | q0 | tmpd1
  let mut v95: [u8; 16]; // d0 | q0 | tmpd1
  let mut v96: [u8; 16]; // d0 | q0 | tmpd1
  let mut v97: [u8; 16]; // q0 | tmpd2
  let mut v98: [u8; 16]; // q0 | tmpd2
  let mut v99: [u8; 16]; // q0 | tmpd2
  let mut v100: [u8; 16]; // q0 | tmpd2
  let mut v101: [u8; 16]; // q0 | tmpd2
  let mut v102: [u8; 16]; // q0 | tmpd2
  let mut v103: [u8; 16]; // d0 | q0 | tmpd1
  let mut v104: [u8; 16]; // d0 | q0 | tmpd1
  let mut v105: [u8; 16]; // d0 | q0 | tmpd1
  let mut v106: [u8; 16]; // d0 | q0 | tmpd1
  let mut v107: [u8; 16]; // d0 | q0 | tmpd1
  let mut v108: [u8; 16]; // d0 | q0 | tmpd1
  let mut v109: [u8; 16]; // q0 | tmpd2
  let mut v110: [u8; 16]; // q0 | tmpd2
  let mut v111: [u8; 16]; // q0 | tmpd2
  let mut v112: [u8; 16]; // q0 | tmpd2
  let mut v113: [u8; 16]; // q0 | tmpd2
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // d0 | q0 | tmpd1
  let mut v116: [u8; 16]; // d0 | q0 | tmpd1
  let mut v117: [u8; 16]; // d0 | q0 | tmpd1
  let mut v118: [u8; 16]; // d0 | q0 | tmpd1
  let mut v119: [u8; 16]; // d0 | q0 | tmpd1
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // q0 | tmpd2
  let mut v122: [u8; 16]; // q0 | tmpd2
  let mut v123: [u8; 16]; // q0 | tmpd2
  let mut v124: [u8; 16]; // q0 | tmpd2
  let mut v125: [u8; 16]; // q0 | tmpd2
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // b1 | q1
  let mut v128: [u8; 16]; // b1 | q1
  let mut v129: [u8; 16]; // b1 | q1
  let mut v130: u64; // d1
  let mut v131: u8; // d1
  let mut v132: u8; // q1
  let mut v133: u8; // q1
  let mut v134: u8; // q1
  let mut v135: u8; // q1
  let mut v136: u8; // q1
  let mut v137: u8; // q1
  let mut v138: u8; // q1
  let mut v139: u8; // q1
  let mut v140: u8; // b16 | stack - 0x200
  let mut v141: u8; // h16 | stack - 0x1ff
  let mut v142: u8; // s16 | stack - 0x1fe
  let mut v143: u8; // s16 | stack - 0x1fd
  let mut v144: u8; // d16 | stack - 0x1fc
  let mut v145: u8; // d16 | stack - 0x1fb
  let mut v146: u8; // d16 | stack - 0x1fa
  let mut v147: u8; // d16 | stack - 0x1f9
  let mut v148: u8; // q16 | stack - 0x1f8
  let mut v149: u8; // q16 | stack - 0x1f7
  let mut v150: u8; // q16 | stack - 0x1f6
  let mut v151: u8; // q16 | stack - 0x1f5
  let mut v152: u8; // q16 | stack - 0x1f4
  let mut v153: u8; // q16 | stack - 0x1f3
  let mut v154: u8; // q16 | stack - 0x1f2
  let mut v155: u8; // q16 | stack - 0x1f1
  let mut v156: u8; // b17 | stack - 0x220
  let mut v157: u8; // h17 | stack - 0x21f
  let mut v158: u8; // s17 | stack - 0x21e
  let mut v159: u8; // s17 | stack - 0x21d
  let mut v160: u8; // d17 | stack - 0x21c
  let mut v161: u8; // d17 | stack - 0x21b
  let mut v162: u8; // d17 | stack - 0x21a
  let mut v163: u8; // d17 | stack - 0x219
  let mut v164: u8; // q17 | stack - 0x218
  let mut v165: u8; // q17 | stack - 0x217
  let mut v166: u8; // q17 | stack - 0x216
  let mut v167: u8; // q17 | stack - 0x215
  let mut v168: u8; // q17 | stack - 0x214
  let mut v169: u8; // q17 | stack - 0x213
  let mut v170: u8; // q17 | stack - 0x212
  let mut v171: u8; // q17 | stack - 0x211
  let mut v172: u8; // b18 | stack - 0x230
  let mut v173: u8; // h18 | stack - 0x22f
  let mut v174: u8; // s18 | stack - 0x22e
  let mut v175: u8; // s18 | stack - 0x22d
  let mut v176: u8; // d18 | stack - 0x22c
  let mut v177: u8; // d18 | stack - 0x22b
  let mut v178: u8; // d18 | stack - 0x22a
  let mut v179: u8; // d18 | stack - 0x229
  let mut v180: u8; // q18 | stack - 0x228
  let mut v181: u8; // q18 | stack - 0x227
  let mut v182: u8; // q18 | stack - 0x226
  let mut v183: u8; // q18 | stack - 0x225
  let mut v184: u8; // q18 | stack - 0x224
  let mut v185: u8; // q18 | stack - 0x223
  let mut v186: u8; // q18 | stack - 0x222
  let mut v187: u8; // q18 | stack - 0x221
  let mut v188: u64; // q0 | stack - 0x1a0 | x2 | x24 | x28
  let mut v189: i64; // d1 | stack - 0x198 | x21
  let mut v190: i64; // q1 | stack - 0x190 | x0
  let mut v191: [u8; 16]; // q0 | stack - 0x188
  let mut v192: [u8; 16]; // q1 | stack - 0x178
  let mut v193: u64; // d0 | stack - 0x168
  let mut v194: u64; // q0 | stack - 0x160
  let mut v195: u64; // d1 | stack - 0x158
  let mut v196: u64; // q1 | stack - 0x150
  let mut v197: u64; // d0 | stack - 0x148
  let mut v198: u64; // q0 | stack - 0x140
  let mut v199: u64; // d1 | stack - 0x138
  let mut v200: u64; // q1 | stack - 0x130
  let mut v201: u64; // stack - 0x110 | x28
  let mut v202: i64; // d1 | stack - 0x108 | stack - 0x198 | x21
  let mut v203: i64; // q1 | stack - 0x100 | stack - 0x190 | stack - 0x208 | x0 | x22
  let mut v204: i64; // stack - 0xf8 | x9
  let mut v205: u64; // q0 | stack - 0x1a0 | stack - 0xe8 | x28
  let mut v206: i64; // d1 | stack - 0x198 | stack - 0xe0 | x21
  let mut v207: i64; // q1 | stack - 0x190 | stack - 0xd8 | x0 | x1
  let mut v208: [u8; 16]; // q0 | stack - 0x188 | stack - 0xd0
  let mut v209: u64; // d0 | stack - 0x168 | stack - 0xb0
  let mut v210: u64; // q0 | stack - 0x160 | stack - 0xa8
  let mut v211: u64; // d1 | stack - 0x158 | stack - 0xa0
  let mut v212: u64; // q1 | stack - 0x150 | stack - 0x98
  let mut v213: u64; // d0 | stack - 0x148 | stack - 0x90
  let mut v214: u64; // q0 | stack - 0x140 | stack - 0x88
  let mut v215: u64; // d1 | stack - 0x138 | stack - 0x80
  let mut v216: u64; // q1 | stack - 0x130 | stack - 0x78
  
  __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(&mut v19);
  if v19 != 0xffffffffffffffff as *mut i64 { // branch-flip
    v209 = v193;
    v210 = v194;
    v211 = v195;
    v212 = v196;
    v213 = v197;
    v214 = v198;
    v215 = v199;
    v216 = v200;
    v21 = v19;
    v205 = v188;
    v206 = v189;
    v207 = v190;
    v208._0_16_ = v191._0_16_;
    v22._0_16_ = v192._0_16_;
    __RNvCswNYa5su7Pa_12agent_skills12skill_action(&mut v20,&mut v21);
    if v21 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v205,v21,1);
    }
    if v207 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v208._0_8_,v207,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(v22);
    if v20 == 2 {
      v29._0_16_ = a1[1];
      *((*a0).field_0x8 as *mut [u8; 16]) = *a1;
      *((*a0).field_0x18 as *mut [u8; 16]) = v29._0_16_;
      (*a0).field_0x0 = 3;
      if v201 != 2 {
        return;
      }
      /* kuna: unstructured goto to label_10542f564 */ panic!("kuna: unstructured goto to label_10542f564");
    }
    v25 = v203;
    v23 = v202;
    v26 = v201;
    if v20 != -1 {
      (*a0).field_0x0 = v20;
      *((*a0).field_0x8 as *mut u64) = v201;
      (*a0).field_0x10 = v202;
      *((*a0).field_0x18 as *mut i64) = v203;
      (*a0).field_0x20 = v204;
      v25 = *((*a1 as i64 + 8) as *mut i64);
      v130 = *(a1[1] as *mut u64);
      v23 = *(&mut a1[1][8] as *mut i64);
      *((*a0).field_0x28 as *mut u64) = *(*a1 as *mut u64);
      (*a0).field_0x30 = v25;
      *((*a0).field_0x38 as *mut u64) = v130;
      (*a0).field_0x40 = v23;
      return;
    }
  }
  else {
    v25 = v190;
    v23 = v189;
    v26 = v188;
  }
  v18 = dat_10774e81f;
  v17 = dat_10774e81e;
  v16 = dat_10774e81d;
  v15 = dat_10774e81c;
  v14 = dat_10774e81b;
  v13 = dat_10774e81a;
  v12 = dat_10774e819;
  v11 = dat_10774e818;
  v10 = dat_10774e817;
  v9 = dat_10774e816;
  v8 = dat_10774e815;
  v7 = dat_10774e814;
  v6 = dat_10774e813;
  v5 = dat_10774e812;
  v4 = dat_10774e811;
  v3 = dat_10774e810;
  v203 = v25;
  v202 = v23;
  if a3 < 0xd {
    if (a3 != 0xc || (*a2 != 0x63612d61746c6564 || *(&mut a2[1] as *mut i32) != 0x6e6f6974)) {
      /* kuna: unstructured goto to label_10542f220 */ panic!("kuna: unstructured goto to label_10542f220");
    }
    /* kuna: unstructured goto to label_10542f544 */ panic!("kuna: unstructured goto to label_10542f544");
  }
  if a3 <= 0x1a {
    a3 += 1;
    loop {
      if *a2 == 0x63612d61746c6564 && *(&mut a2[1] as *mut i32) == 0x6e6f6974 {
        /* kuna: unstructured goto to label_10542f544 */ panic!("kuna: unstructured goto to label_10542f544");
      }
      a2 = (a2 as i64 + 1) as *mut i64;
      a3 -= 1;
      if !(0xd <= a3) {
        break;
      }
    }
    v29._0_16_ = a1[1];
    *((*a0).field_0x28 as *mut [u8; 16]) = *a1;
    *((*a0).field_0x38 as *mut [u8; 16]) = v29._0_16_;
    (*a0).field_0x0 = 0;
    if v26 != 2 {
      return;
    }
    /* kuna: unstructured goto to label_10542f564 */ panic!("kuna: unstructured goto to label_10542f564");
  }
  v189 = 0x1090fb986;
  v190 = 0xb;
  v19 = a2;
  v188 = a3;
  if 0x4c <= a3 { // branch-flip
    v25 = 0;
    loop {
      v2 = (a2 as i64 + v25 + 0x20) as *mut [u8; 16];
      v156 = v2[-1][0];
      v157 = v2[-1][1];
      v158 = v2[-1][2];
      v159 = v2[-1][3];
      v160 = v2[-1][4];
      v161 = v2[-1][5];
      v162 = v2[-1][6];
      v163 = v2[-1][7];
      v164 = v2[-1][8];
      v165 = v2[-1][9];
      v166 = v2[-1][10];
      v167 = v2[-1][0xb];
      v168 = v2[-1][0xc];
      v169 = v2[-1][0xd];
      v170 = v2[-1][0xe];
      v171 = v2[-1][0xf];
      v131 = -(v2[-1][2] == b'n');
      v132 = -(v2[-1][3] == b'n');
      v133 = -(v2[-1][4] == b'n');
      v134 = -(v2[-1][5] == b'n');
      v135 = -(v2[-1][6] == b'n');
      v136 = -(v2[-1][7] == b'n');
      v137 = -(v2[-1][8] == b'n');
      v138 = -(v2[-1][9] == b'n');
      v139 = -(v2[-1][10] == b'n');
      v29[0] = -(v2[-2][0] == b'd') & -(v2[-2][0xb] == b'n');
      v29[1] = -(v2[-2][1] == b'd') & -(v2[-2][0xc] == b'n');
      v29[2] = -(v2[-2][2] == b'd') & -(v2[-2][0xd] == b'n');
      v29[3] = -(v2[-2][3] == b'd') & -(v2[-2][0xe] == b'n');
      v29[4] = -(v2[-2][4] == b'd') & -(v2[-2][0xf] == b'n');
      v29[5] = -(v2[-2][5] == b'd') & -(v2[-1][0] == b'n');
      v29[6] = -(v2[-2][6] == b'd') & -(v2[-1][1] == b'n');
      v29[7] = -(v2[-2][7] == b'd') & v131;
      v29[8] = -(v2[-2][8] == b'd') & v132;
      v29[9] = -(v2[-2][9] == b'd') & v133;
      v29[10] = -(v2[-2][10] == b'd') & v134;
      v29[0xb] = -(v2[-2][0xb] == b'd') & v135;
      v29[0xc] = -(v2[-2][0xc] == b'd') & v136;
      v29[0xd] = -(v2[-2][0xd] == b'd') & v137;
      v29[0xe] = -(v2[-2][0xe] == b'd') & v138;
      v29[0xf] = -(v2[-2][0xf] == b'd') & v139;
      v172 = v2[-1][0xb];
      v173 = v2[-1][0xc];
      v174 = v2[-1][0xd];
      v175 = v2[-1][0xe];
      v176 = v2[-1][0xf];
      v177 = (*v2)[0];
      v178 = (*v2)[1];
      v179 = (*v2)[2];
      v180 = (*v2)[3];
      v181 = (*v2)[4];
      v182 = (*v2)[5];
      v183 = (*v2)[6];
      v184 = (*v2)[7];
      v185 = (*v2)[8];
      v186 = (*v2)[9];
      v187 = (*v2)[10];
      v41._0_16_ = *v2;
      v43._0_16_ = v2[1];
      v140 = (*v2)[0xb];
      v141 = (*v2)[0xc];
      v142 = (*v2)[0xd];
      v143 = (*v2)[0xe];
      v144 = (*v2)[0xf];
      v145 = v2[1][0];
      v146 = v2[1][1];
      v147 = v2[1][2];
      v148 = v2[1][3];
      v149 = v2[1][4];
      v150 = v2[1][5];
      v151 = v2[1][6];
      v152 = v2[1][7];
      v153 = v2[1][8];
      v154 = v2[1][9];
      v155 = v2[1][10];
      v44._0_16_ = *(&mut v2[1][0xb] as *mut [u8; 16]);
      v128._1_15_ = SUB1615(ZEXT916(CONCAT18(v139,CONCAT17(v138,CONCAT16(v137,CONCAT15(v136,CONCAT14(v135,CONCAT13(v134,CONCAT12(v133,CONCAT11(v132,v131))))))))) << 0x38,1);
      v128[0] = NEON_umaxv(v29._0_16_,1);
      if SUB164(v128._0_16_,0) & 1 != 0 { // branch-flip
        v33 = v29[0] & v3;
        v45[1] = v29[1] & v4;
        v45[2] = v29[2] & v5;
        v45[3] = v29[3] & v6;
        v45[4] = v29[4] & v7;
        v45[5] = v29[5] & v8;
        v45[6] = v29[6] & v9;
        v45[7] = v29[7] & v10;
        v45[8] = v29[8] & v11;
        v45[9] = v29[9] & v12;
        v45[10] = v29[10] & v13;
        v45[0xb] = v29[0xb] & v14;
        v45[0xc] = v29[0xc] & v15;
        v45[0xd] = v29[0xd] & v16;
        v45[0xe] = v29[0xe] & v17;
        v45[0xf] = v29[0xf] & v18;
        v29._0_16_ = NEON_ext(v45._0_16_,v45._0_16_,8,1);
        v57._0_4_ = (v45[1] as u32) << 0x10;
        v57._5_11_ = SUB1611(v45._0_16_,5);
        v57[4] = v45[2];
        v70._7_9_ = SUB169(v45._0_16_,7);
        v70._0_6_ = SUB166(v57._0_16_,0);
        v70[6] = v45[3];
        v82._9_7_ = SUB167(v45._0_16_,9);
        v82._0_8_ = SUB168(v70._0_16_,0);
        v82[8] = v45[4];
        v95._11_5_ = SUB165(v45._0_16_,0xb);
        v95._0_10_ = SUB1610(v82._0_16_,0);
        v95[10] = v45[5];
        v107._13_3_ = SUB163(v45._0_16_,0xd);
        v107._0_12_ = SUB1612(v95._0_16_,0);
        v107[0xc] = v45[6];
        v119._0_14_ = SUB1614(v107._0_16_,0);
        v119[0xe] = v45[7];
        v119[0xf] = v45[0xf];
        v46._2_14_ = SUB1614(v119._0_16_,2);
        v46._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v33);
        v58._4_12_ = SUB1612(v119._0_16_,4);
        v58._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v46._0_16_,0));
        v69._6_10_ = SUB1610(v119._0_16_,6);
        v69._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v58._0_16_,0));
        v81._8_8_ = SUB168(v119._0_16_,8);
        v81._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v69._0_16_,0));
        v89._10_6_ = SUB166(v119._0_16_,10);
        v89._0_9_ = SUB169(v81._0_16_,0);
        v89[9] = SUB161(v29._0_16_,4);
        v101._12_4_ = SUB164(v119._0_16_,0xc);
        v101._0_11_ = SUB1611(v89._0_16_,0);
        v101[0xb] = SUB161(v29._0_16_,5);
        v113._14_2_ = SUB162(v119._0_16_,0xe);
        v113._0_13_ = SUB1613(v101._0_16_,0);
        v113[0xd] = SUB161(v29._0_16_,6);
        v125._0_15_ = SUB1615(v113._0_16_,0);
        v125[0xf] = SUB161(v29._0_16_,7);
        v24 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25,v46._0_2_ + ((v58._0_4_ as u32) >> 0x10) as i16 + ((v69._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v81._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v45[4]) + CONCAT11(SUB161(v29._0_16_,5),v45[5]) + CONCAT11(SUB161(v29._0_16_,6),v45[6]) + SUB162(v125._0_16_,0xe),0);
      }
      else {
        v24 = 0;
      }
      v30 = -(v156 == b'd') & -(v172 == b'n') & v3;
      v38[1] = -(v157 == b'd') & -(v173 == b'n') & v4;
      v38[2] = -(v158 == b'd') & -(v174 == b'n') & v5;
      v38[3] = -(v159 == b'd') & -(v175 == b'n') & v6;
      v38[4] = -(v160 == b'd') & -(v176 == b'n') & v7;
      v38[5] = -(v161 == b'd') & -(v177 == b'n') & v8;
      v38[6] = -(v162 == b'd') & -(v178 == b'n') & v9;
      v38[7] = -(v163 == b'd') & -(v179 == b'n') & v10;
      v38[8] = -(v164 == b'd') & -(v180 == b'n') & v11;
      v38[9] = -(v165 == b'd') & -(v181 == b'n') & v12;
      v38[10] = -(v166 == b'd') & -(v182 == b'n') & v13;
      v38[0xb] = -(v167 == b'd') & -(v183 == b'n') & v14;
      v38[0xc] = -(v168 == b'd') & -(v184 == b'n') & v15;
      v38[0xd] = -(v169 == b'd') & -(v185 == b'n') & v16;
      v38[0xe] = -(v170 == b'd') & -(v186 == b'n') & v17;
      v38[0xf] = -(v171 == b'd') & -(v187 == b'n') & v18;
      v29._0_16_ = NEON_ext(v38._0_16_,v38._0_16_,8,1);
      v51._0_4_ = (v38[1] as u32) << 0x10;
      v51._5_11_ = SUB1611(v38._0_16_,5);
      v51[4] = v38[2];
      v64._7_9_ = SUB169(v38._0_16_,7);
      v64._0_6_ = SUB166(v51._0_16_,0);
      v64[6] = v38[3];
      v76._9_7_ = SUB167(v38._0_16_,9);
      v76._0_8_ = SUB168(v64._0_16_,0);
      v76[8] = v38[4];
      v92._11_5_ = SUB165(v38._0_16_,0xb);
      v92._0_10_ = SUB1610(v76._0_16_,0);
      v92[10] = v38[5];
      v104._13_3_ = SUB163(v38._0_16_,0xd);
      v104._0_12_ = SUB1612(v92._0_16_,0);
      v104[0xc] = v38[6];
      v116._0_14_ = SUB1614(v104._0_16_,0);
      v116[0xe] = v38[7];
      v116[0xf] = v38[0xf];
      v39._2_14_ = SUB1614(v116._0_16_,2);
      v39._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v30);
      v52._4_12_ = SUB1612(v116._0_16_,4);
      v52._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v39._0_16_,0));
      v63._6_10_ = SUB1610(v116._0_16_,6);
      v63._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v52._0_16_,0));
      v75._8_8_ = SUB168(v116._0_16_,8);
      v75._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v63._0_16_,0));
      v86._10_6_ = SUB166(v116._0_16_,10);
      v86._0_9_ = SUB169(v75._0_16_,0);
      v86[9] = SUB161(v29._0_16_,4);
      v98._12_4_ = SUB164(v116._0_16_,0xc);
      v98._0_11_ = SUB1611(v86._0_16_,0);
      v98[0xb] = SUB161(v29._0_16_,5);
      v110._14_2_ = SUB162(v116._0_16_,0xe);
      v110._0_13_ = SUB1613(v98._0_16_,0);
      v110[0xd] = SUB161(v29._0_16_,6);
      v122._0_15_ = SUB1615(v110._0_16_,0);
      v122[0xf] = SUB161(v29._0_16_,7);
      v40 = v39._0_2_ + ((v52._0_4_ as u32) >> 0x10) as i16 + ((v63._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v75._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v38[4]) + CONCAT11(SUB161(v29._0_16_,5),v38[5]) + CONCAT11(SUB161(v29._0_16_,6),v38[6]) + SUB162(v122._0_16_,0xe);
      if v40 != 0 {
        v24 = (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25 + 0x10,v40,v24)) as u64;
      }
      v31 = -(SUB161(v41._0_16_,0) == b'd') & -(v140 == b'n') & v3;
      v41[1] = -(SUB161(v41._0_16_,1) == b'd') & -(v141 == b'n') & v4;
      v41[2] = -(SUB161(v41._0_16_,2) == b'd') & -(v142 == b'n') & v5;
      v41[3] = -(SUB161(v41._0_16_,3) == b'd') & -(v143 == b'n') & v6;
      v41[4] = -(SUB161(v41._0_16_,4) == b'd') & -(v144 == b'n') & v7;
      v41[5] = -(SUB161(v41._0_16_,5) == b'd') & -(v145 == b'n') & v8;
      v41[6] = -(SUB161(v41._0_16_,6) == b'd') & -(v146 == b'n') & v9;
      v41[7] = -(SUB161(v41._0_16_,7) == b'd') & -(v147 == b'n') & v10;
      v41[8] = -(SUB161(v41._0_16_,8) == b'd') & -(v148 == b'n') & v11;
      v41[9] = -(SUB161(v41._0_16_,9) == b'd') & -(v149 == b'n') & v12;
      v41[10] = -(SUB161(v41._0_16_,10) == b'd') & -(v150 == b'n') & v13;
      v41[0xb] = -(SUB161(v41._0_16_,0xb) == b'd') & -(v151 == b'n') & v14;
      v41[0xc] = -(SUB161(v41._0_16_,0xc) == b'd') & -(v152 == b'n') & v15;
      v41[0xd] = -(SUB161(v41._0_16_,0xd) == b'd') & -(v153 == b'n') & v16;
      v41[0xe] = -(SUB161(v41._0_16_,0xe) == b'd') & -(v154 == b'n') & v17;
      v41[0xf] = -(SUB161(v41._0_16_,0xf) == b'd') & -(v155 == b'n') & v18;
      v29._0_16_ = NEON_ext(v41._0_16_,v41._0_16_,8,1);
      v53._0_4_ = (v41[1] as u32) << 0x10;
      v53._5_11_ = SUB1611(v41._0_16_,5);
      v53[4] = v41[2];
      v66._7_9_ = SUB169(v41._0_16_,7);
      v66._0_6_ = SUB166(v53._0_16_,0);
      v66[6] = v41[3];
      v78._9_7_ = SUB167(v41._0_16_,9);
      v78._0_8_ = SUB168(v66._0_16_,0);
      v78[8] = v41[4];
      v93._11_5_ = SUB165(v41._0_16_,0xb);
      v93._0_10_ = SUB1610(v78._0_16_,0);
      v93[10] = v41[5];
      v105._13_3_ = SUB163(v41._0_16_,0xd);
      v105._0_12_ = SUB1612(v93._0_16_,0);
      v105[0xc] = v41[6];
      v117._0_14_ = SUB1614(v105._0_16_,0);
      v117[0xe] = v41[7];
      v117[0xf] = v41[0xf];
      v42._2_14_ = SUB1614(v117._0_16_,2);
      v42._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v31);
      v54._4_12_ = SUB1612(v117._0_16_,4);
      v54._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v42._0_16_,0));
      v65._6_10_ = SUB1610(v117._0_16_,6);
      v65._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v54._0_16_,0));
      v77._8_8_ = SUB168(v117._0_16_,8);
      v77._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v65._0_16_,0));
      v87._10_6_ = SUB166(v117._0_16_,10);
      v87._0_9_ = SUB169(v77._0_16_,0);
      v87[9] = SUB161(v29._0_16_,4);
      v99._12_4_ = SUB164(v117._0_16_,0xc);
      v99._0_11_ = SUB1611(v87._0_16_,0);
      v99[0xb] = SUB161(v29._0_16_,5);
      v111._14_2_ = SUB162(v117._0_16_,0xe);
      v111._0_13_ = SUB1613(v99._0_16_,0);
      v111[0xd] = SUB161(v29._0_16_,6);
      v123._0_15_ = SUB1615(v111._0_16_,0);
      v123[0xf] = SUB161(v29._0_16_,7);
      v40 = v42._0_2_ + ((v54._0_4_ as u32) >> 0x10) as i16 + ((v65._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v77._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v41[4]) + CONCAT11(SUB161(v29._0_16_,5),v41[5]) + CONCAT11(SUB161(v29._0_16_,6),v41[6]) + SUB162(v123._0_16_,0xe);
      if v40 != 0 {
        v24 = (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25 + 0x20,v40,v24)) as u64;
      }
      v32 = -(SUB161(v43._0_16_,0) == b'd') & -(SUB161(v44._0_16_,0) == b'n') & v3;
      v43[1] = -(SUB161(v43._0_16_,1) == b'd') & -(SUB161(v44._0_16_,1) == b'n') & v4;
      v43[2] = -(SUB161(v43._0_16_,2) == b'd') & -(SUB161(v44._0_16_,2) == b'n') & v5;
      v43[3] = -(SUB161(v43._0_16_,3) == b'd') & -(SUB161(v44._0_16_,3) == b'n') & v6;
      v43[4] = -(SUB161(v43._0_16_,4) == b'd') & -(SUB161(v44._0_16_,4) == b'n') & v7;
      v43[5] = -(SUB161(v43._0_16_,5) == b'd') & -(SUB161(v44._0_16_,5) == b'n') & v8;
      v43[6] = -(SUB161(v43._0_16_,6) == b'd') & -(SUB161(v44._0_16_,6) == b'n') & v9;
      v43[7] = -(SUB161(v43._0_16_,7) == b'd') & -(SUB161(v44._0_16_,7) == b'n') & v10;
      v43[8] = -(SUB161(v43._0_16_,8) == b'd') & -(SUB161(v44._0_16_,8) == b'n') & v11;
      v43[9] = -(SUB161(v43._0_16_,9) == b'd') & -(SUB161(v44._0_16_,9) == b'n') & v12;
      v43[10] = -(SUB161(v43._0_16_,10) == b'd') & -(SUB161(v44._0_16_,10) == b'n') & v13;
      v43[0xb] = -(SUB161(v43._0_16_,0xb) == b'd') & -(SUB161(v44._0_16_,0xb) == b'n') & v14;
      v43[0xc] = -(SUB161(v43._0_16_,0xc) == b'd') & -(SUB161(v44._0_16_,0xc) == b'n') & v15;
      v43[0xd] = -(SUB161(v43._0_16_,0xd) == b'd') & -(SUB161(v44._0_16_,0xd) == b'n') & v16;
      v43[0xe] = -(SUB161(v43._0_16_,0xe) == b'd') & -(SUB161(v44._0_16_,0xe) == b'n') & v17;
      v43[0xf] = -(SUB161(v43._0_16_,0xf) == b'd') & -(SUB161(v44._0_16_,0xf) == b'n') & v18;
      v29._0_16_ = NEON_ext(v43._0_16_,v43._0_16_,8,1);
      v55._0_4_ = (v43[1] as u32) << 0x10;
      v55._5_11_ = SUB1611(v43._0_16_,5);
      v55[4] = v43[2];
      v68._7_9_ = SUB169(v43._0_16_,7);
      v68._0_6_ = SUB166(v55._0_16_,0);
      v68[6] = v43[3];
      v80._9_7_ = SUB167(v43._0_16_,9);
      v80._0_8_ = SUB168(v68._0_16_,0);
      v80[8] = v43[4];
      v94._11_5_ = SUB165(v43._0_16_,0xb);
      v94._0_10_ = SUB1610(v80._0_16_,0);
      v94[10] = v43[5];
      v106._13_3_ = SUB163(v43._0_16_,0xd);
      v106._0_12_ = SUB1612(v94._0_16_,0);
      v106[0xc] = v43[6];
      v118._0_14_ = SUB1614(v106._0_16_,0);
      v118[0xe] = v43[7];
      v118[0xf] = v43[0xf];
      v44._2_14_ = SUB1614(v118._0_16_,2);
      v44._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v32);
      v56._4_12_ = SUB1612(v118._0_16_,4);
      v56._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v44._0_16_,0));
      v67._6_10_ = SUB1610(v118._0_16_,6);
      v67._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v56._0_16_,0));
      v79._8_8_ = SUB168(v118._0_16_,8);
      v79._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v67._0_16_,0));
      v88._10_6_ = SUB166(v118._0_16_,10);
      v88._0_9_ = SUB169(v79._0_16_,0);
      v88[9] = SUB161(v29._0_16_,4);
      v100._12_4_ = SUB164(v118._0_16_,0xc);
      v100._0_11_ = SUB1611(v88._0_16_,0);
      v100[0xb] = SUB161(v29._0_16_,5);
      v112._14_2_ = SUB162(v118._0_16_,0xe);
      v112._0_13_ = SUB1613(v100._0_16_,0);
      v112[0xd] = SUB161(v29._0_16_,6);
      v124._0_15_ = SUB1615(v112._0_16_,0);
      v124[0xf] = SUB161(v29._0_16_,7);
      v40 = v44._0_2_ + ((v56._0_4_ as u32) >> 0x10) as i16 + ((v67._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v79._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v43[4]) + CONCAT11(SUB161(v29._0_16_,5),v43[5]) + CONCAT11(SUB161(v29._0_16_,6),v43[6]) + SUB162(v124._0_16_,0xe);
      if v40 != 0 {
        v24 = (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v25 + 0x30,v40,v24)) as u64;
      }
      v23 = v25 + 0x40;
      if !((v25 + 0x8b < a3 && (v25 = v25 + 0x40, v23 = v25, v24 & 1 == 0))) {
        break;
      }
    }
  }
  else {
    v24 = 0;
    v23 = 0;
  }
  v18 = dat_10774e81f;
  v17 = dat_10774e81e;
  v16 = dat_10774e81d;
  v15 = dat_10774e81c;
  v14 = dat_10774e81b;
  v13 = dat_10774e81a;
  v12 = dat_10774e819;
  v11 = dat_10774e818;
  v10 = dat_10774e817;
  v9 = dat_10774e816;
  v8 = dat_10774e815;
  v7 = dat_10774e814;
  v6 = dat_10774e813;
  v5 = dat_10774e812;
  v4 = dat_10774e811;
  v3 = dat_10774e810;
  if (v24 & 1 == 0 && (v23 + 0x1b < a3)) {
    loop {
      v1 = (a2 as i64 + v23) as *mut u8;
      v27[0] = -(*v1 == b'd') & -(v1[0xb] == b'n');
      v27[1] = -(v1[1] == b'd') & -(v1[0xc] == b'n');
      v27[2] = -(v1[2] == b'd') & -(v1[0xd] == b'n');
      v27[3] = -(v1[3] == b'd') & -(v1[0xe] == b'n');
      v27[4] = -(v1[4] == b'd') & -(v1[0xf] == b'n');
      v27[5] = -(v1[5] == b'd') & -(v1[0x10] == b'n');
      v27[6] = -(v1[6] == b'd') & -(v1[0x11] == b'n');
      v27[7] = -(v1[7] == b'd') & -(v1[0x12] == b'n');
      v27[8] = -(v1[8] == b'd') & -(v1[0x13] == b'n');
      v27[9] = -(v1[9] == b'd') & -(v1[0x14] == b'n');
      v27[10] = -(v1[10] == b'd') & -(v1[0x15] == b'n');
      v27[0xb] = -(v1[0xb] == b'd') & -(v1[0x16] == b'n');
      v27[0xc] = -(v1[0xc] == b'd') & -(v1[0x17] == b'n');
      v27[0xd] = -(v1[0xd] == b'd') & -(v1[0x18] == b'n');
      v27[0xe] = -(v1[0xe] == b'd') & -(v1[0x19] == b'n');
      v27[0xf] = -(v1[0xf] == b'd') & -(v1[0x1a] == b'n');
      v127._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x1a] == b'n'),CONCAT17(-(v1[0x19] == b'n'),CONCAT16(-(v1[0x18] == b'n'),CONCAT15(-(v1[0x17] == b'n'),CONCAT14(-(v1[0x16] == b'n'),CONCAT13(-(v1[0x15] == b'n'),CONCAT12(-(v1[0x14] == b'n'),CONCAT11(-(v1[0x13] == b'n'),-(v1[0x12] == b'n')))))))))) << 0x38,1);
      v127[0] = NEON_umaxv(v27._0_16_,1);
      if SUB164(v127._0_16_,0) & 1 != 0 { // branch-flip
        v28 = v27[0] & v3;
        v36[1] = v27[1] & v4;
        v36[2] = v27[2] & v5;
        v36[3] = v27[3] & v6;
        v36[4] = v27[4] & v7;
        v36[5] = v27[5] & v8;
        v36[6] = v27[6] & v9;
        v36[7] = v27[7] & v10;
        v36[8] = v27[8] & v11;
        v36[9] = v27[9] & v12;
        v36[10] = v27[10] & v13;
        v36[0xb] = v27[0xb] & v14;
        v36[0xc] = v27[0xc] & v15;
        v36[0xd] = v27[0xd] & v16;
        v36[0xe] = v27[0xe] & v17;
        v36[0xf] = v27[0xf] & v18;
        v29._0_16_ = NEON_ext(v36._0_16_,v36._0_16_,8,1);
        v49._0_4_ = (v36[1] as u32) << 0x10;
        v49._5_11_ = SUB1611(v36._0_16_,5);
        v49[4] = v36[2];
        v62._7_9_ = SUB169(v36._0_16_,7);
        v62._0_6_ = SUB166(v49._0_16_,0);
        v62[6] = v36[3];
        v74._9_7_ = SUB167(v36._0_16_,9);
        v74._0_8_ = SUB168(v62._0_16_,0);
        v74[8] = v36[4];
        v91._11_5_ = SUB165(v36._0_16_,0xb);
        v91._0_10_ = SUB1610(v74._0_16_,0);
        v91[10] = v36[5];
        v103._13_3_ = SUB163(v36._0_16_,0xd);
        v103._0_12_ = SUB1612(v91._0_16_,0);
        v103[0xc] = v36[6];
        v115._0_14_ = SUB1614(v103._0_16_,0);
        v115[0xe] = v36[7];
        v115[0xf] = v36[0xf];
        v37._2_14_ = SUB1614(v115._0_16_,2);
        v37._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v28);
        v50._4_12_ = SUB1612(v115._0_16_,4);
        v50._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v37._0_16_,0));
        v61._6_10_ = SUB1610(v115._0_16_,6);
        v61._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v50._0_16_,0));
        v73._8_8_ = SUB168(v115._0_16_,8);
        v73._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v61._0_16_,0));
        v85._10_6_ = SUB166(v115._0_16_,10);
        v85._0_9_ = SUB169(v73._0_16_,0);
        v85[9] = SUB161(v29._0_16_,4);
        v97._12_4_ = SUB164(v115._0_16_,0xc);
        v97._0_11_ = SUB1611(v85._0_16_,0);
        v97[0xb] = SUB161(v29._0_16_,5);
        v109._14_2_ = SUB162(v115._0_16_,0xe);
        v109._0_13_ = SUB1613(v97._0_16_,0);
        v109[0xd] = SUB161(v29._0_16_,6);
        v121._0_15_ = SUB1615(v109._0_16_,0);
        v121[0xf] = SUB161(v29._0_16_,7);
        v24 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,v23,v37._0_2_ + ((v50._0_4_ as u32) >> 0x10) as i16 + ((v61._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v73._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v36[4]) + CONCAT11(SUB161(v29._0_16_,5),v36[5]) + CONCAT11(SUB161(v29._0_16_,6),v36[6]) + SUB162(v121._0_16_,0xe),0);
      }
      else {
        v24 = 0;
      }
      if !((v23 + 0x2b < a3 && (v23 = v23 + 0x10, v24 & 1 == 0))) {
        break;
      }
    }
  }
  v1 = (a2 as i64 + (a3 - 0x1b)) as *mut u8;
  v34[0] = -(*v1 == b'd') & -(v1[0xb] == b'n');
  v34[1] = -(v1[1] == b'd') & -(v1[0xc] == b'n');
  v34[2] = -(v1[2] == b'd') & -(v1[0xd] == b'n');
  v34[3] = -(v1[3] == b'd') & -(v1[0xe] == b'n');
  v34[4] = -(v1[4] == b'd') & -(v1[0xf] == b'n');
  v34[5] = -(v1[5] == b'd') & -(v1[0x10] == b'n');
  v34[6] = -(v1[6] == b'd') & -(v1[0x11] == b'n');
  v34[7] = -(v1[7] == b'd') & -(v1[0x12] == b'n');
  v34[8] = -(v1[8] == b'd') & -(v1[0x13] == b'n');
  v34[9] = -(v1[9] == b'd') & -(v1[0x14] == b'n');
  v34[10] = -(v1[10] == b'd') & -(v1[0x15] == b'n');
  v34[0xb] = -(v1[0xb] == b'd') & -(v1[0x16] == b'n');
  v34[0xc] = -(v1[0xc] == b'd') & -(v1[0x17] == b'n');
  v34[0xd] = -(v1[0xd] == b'd') & -(v1[0x18] == b'n');
  v34[0xe] = -(v1[0xe] == b'd') & -(v1[0x19] == b'n');
  v34[0xf] = -(v1[0xf] == b'd') & -(v1[0x1a] == b'n');
  v129._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x1a] == b'n'),CONCAT17(-(v1[0x19] == b'n'),CONCAT16(-(v1[0x18] == b'n'),CONCAT15(-(v1[0x17] == b'n'),CONCAT14(-(v1[0x16] == b'n'),CONCAT13(-(v1[0x15] == b'n'),CONCAT12(-(v1[0x14] == b'n'),CONCAT11(-(v1[0x13] == b'n'),-(v1[0x12] == b'n')))))))))) << 0x38,1);
  v129[0] = NEON_umaxv(v34._0_16_,1);
  if SUB164(v129._0_16_,0) & 1 != 0 { // branch-flip
    v35 = v34[0] & dat_10774e810;
    v47[1] = v34[1] & dat_10774e811;
    v47[2] = v34[2] & dat_10774e812;
    v47[3] = v34[3] & dat_10774e813;
    v47[4] = v34[4] & dat_10774e814;
    v47[5] = v34[5] & dat_10774e815;
    v47[6] = v34[6] & dat_10774e816;
    v47[7] = v34[7] & dat_10774e817;
    v47[8] = v34[8] & dat_10774e818;
    v47[9] = v34[9] & dat_10774e819;
    v47[10] = v34[10] & dat_10774e81a;
    v47[0xb] = v34[0xb] & dat_10774e81b;
    v47[0xc] = v34[0xc] & dat_10774e81c;
    v47[0xd] = v34[0xd] & dat_10774e81d;
    v47[0xe] = v34[0xe] & dat_10774e81e;
    v47[0xf] = v34[0xf] & dat_10774e81f;
    v29._0_16_ = NEON_ext(v47._0_16_,v47._0_16_,8,1);
    v59._0_4_ = (v47[1] as u32) << 0x10;
    v59._5_11_ = SUB1611(v47._0_16_,5);
    v59[4] = v47[2];
    v72._7_9_ = SUB169(v47._0_16_,7);
    v72._0_6_ = SUB166(v59._0_16_,0);
    v72[6] = v47[3];
    v84._9_7_ = SUB167(v47._0_16_,9);
    v84._0_8_ = SUB168(v72._0_16_,0);
    v84[8] = v47[4];
    v96._11_5_ = SUB165(v47._0_16_,0xb);
    v96._0_10_ = SUB1610(v84._0_16_,0);
    v96[10] = v47[5];
    v108._13_3_ = SUB163(v47._0_16_,0xd);
    v108._0_12_ = SUB1612(v96._0_16_,0);
    v108[0xc] = v47[6];
    v120._0_14_ = SUB1614(v108._0_16_,0);
    v120[0xe] = v47[7];
    v120[0xf] = v47[0xf];
    v48._2_14_ = SUB1614(v120._0_16_,2);
    v48._0_2_ = CONCAT11(SUB161(v29._0_16_,0),v35);
    v60._4_12_ = SUB1612(v120._0_16_,4);
    v60._0_4_ = CONCAT13(SUB161(v29._0_16_,1),SUB163(v48._0_16_,0));
    v71._6_10_ = SUB1610(v120._0_16_,6);
    v71._0_6_ = CONCAT15(SUB161(v29._0_16_,2),SUB165(v60._0_16_,0));
    v83._8_8_ = SUB168(v120._0_16_,8);
    v83._0_8_ = CONCAT17(SUB161(v29._0_16_,3),SUB167(v71._0_16_,0));
    v90._10_6_ = SUB166(v120._0_16_,10);
    v90._0_9_ = SUB169(v83._0_16_,0);
    v90[9] = SUB161(v29._0_16_,4);
    v102._12_4_ = SUB164(v120._0_16_,0xc);
    v102._0_11_ = SUB1611(v90._0_16_,0);
    v102[0xb] = SUB161(v29._0_16_,5);
    v114._14_2_ = SUB162(v120._0_16_,0xe);
    v114._0_13_ = SUB1613(v102._0_16_,0);
    v114[0xd] = SUB161(v29._0_16_,6);
    v126._0_15_ = SUB1615(v114._0_16_,0);
    v126[0xf] = SUB161(v29._0_16_,7);
    if (v24 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&mut v19,a3 - 0x1b,v48._0_2_ + ((v60._0_4_ as u32) >> 0x10) as i16 + ((v71._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v83._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v29._0_16_,4),v47[4]) + CONCAT11(SUB161(v29._0_16_,5),v47[5]) + CONCAT11(SUB161(v29._0_16_,6),v47[6]) + SUB162(v126._0_16_,0xe),v24)) & 1 == 0 {
      /* kuna: unstructured goto to label_10542f220 */ panic!("kuna: unstructured goto to label_10542f220");
    }
  }
  else if v24 & 1 == 0 {
// label_10542f220:
    v29._0_16_ = a1[1];
    *((*a0).field_0x28 as *mut [u8; 16]) = *a1;
    *((*a0).field_0x38 as *mut [u8; 16]) = v29._0_16_;
    (*a0).field_0x0 = 0;
    if v26 != 2 {
      return;
    }
    /* kuna: unstructured goto to label_10542f564 */ panic!("kuna: unstructured goto to label_10542f564");
  }
// label_10542f544:
  v29._0_16_ = a1[1];
  *((*a0).field_0x8 as *mut [u8; 16]) = *a1;
  *((*a0).field_0x18 as *mut [u8; 16]) = v29._0_16_;
  (*a0).field_0x0 = 3;
  if v26 != 2 {
    return;
  }
// label_10542f564:
  if v202 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v203,v202,1);
  return;
}
