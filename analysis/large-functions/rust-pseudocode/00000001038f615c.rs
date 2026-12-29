// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1038f615c
// Symbol: __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme19load_bundled_themes
// Demangled: delta_common::delta_theme::load_bundled_themes

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme19load_bundled_themes(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // w11 | w12
  let mut v2: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1158 | stack - 0x1178 | stack - 0x1180 | stack - 0x180 | stack - 0x2278 | x10 | x20 | x28 | x9
  let mut v3: *mut *mut *mut *mut *mut *mut u128; // x11
  let mut v4: *mut *mut *mut *mut *mut *mut u128; // stack - 0x2268 | x25
  let mut v5: *mut *mut *mut *mut *mut *mut u128; // stack - 0x2280 | x8 | x9
  let mut v6: *mut *mut *mut *mut *mut *mut u128; // x10
  let mut v7: u64; // tmp
  let mut v8: u32; // w9
  let mut v9: *mut u8; // tmp
  let mut v10: [u8; 16]; // b4 | d4 | h4 | q4 | s4
  let mut v11: [u8; 16]; // b5 | d5 | h5 | q5 | s5
  let mut v12: [u8; 16]; // b6 | d6 | h6 | q6 | s6
  let mut v13: [u8; 16]; // tmp
  let mut v14: [u8; 16]; // tmp
  let mut v15: [u8; 16]; // tmp
  let mut v16: [u8; 16]; // q0 | q1 | stack - 0x1148
  let mut v17: [u8; 16]; // q0 | stack - 0x11a0 | stack - 0x187 | stack - 0x188
  let mut v18: [u8; 16]; // d0 | q0 | q1 | stack - 0x1168 | stack - 0x1178 | stack - 0x1180 | stack - 0x130 | stack - 0x2158 | stack - 0x2160 | stack - 0x2208 | stack - 0xb0 | stack - 0xc7 | stack - 0xc8 | x0 | x19 | x24 | x26 | x8 | x9
  let mut v19: [u8; 16]; // q0 | stack - 0x1158 | stack - 0x188 | stack - 0xa8 | x1:x0
  let mut v20: [u8; 16]; // q2 | stack - 0xa8
  let mut v21: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | ram 0x107397570 | stack - 0x21e0 | stack - 0x22e0
  let mut v22: *mut *mut *mut *mut *mut *mut *mut u128; // q0 | ram 0x107397578 | stack - 0x21d8 | stack - 0x22d8
  let mut v23: u64; // d0 | ram 0x1073975b0 | stack - 0x1158 | stack - 0x2200 | stack - 0x22f0
  let mut v24: u64; // q0 | ram 0x1073975b8 | stack - 0x1150 | stack - 0x21f8 | stack - 0x22e8
  let mut v25: u64; // d8 | ram 0x10778cca8 | ram 0x108291468 | stack - 0x1138
  let mut v26: u64; // d10 | ram 0x108291478 | stack - 0x10f8 | stack - 0x1138 | stack - 0x188 | x25
  let mut v27: u64; // stack - 0x10e0 | stack - 0x188 | stack - 0x2160 | stack - 0x2208 | x1 | x24 | x8
  let mut v28: u64; // stack - 0x10c8 | stack - 0x188 | stack - 0x2158 | stack - 0x2208 | stack - 0x2218 | stack - 0xc8 | x1 | x26 | x8 | x9
  let mut v29: [u8; 8]; // stack - 0x1158 | stack - 0x188 | x27
  let mut v30: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1150 | stack - 0x2248 | x1 | x8
  let mut v31: u64; // stack - 0x1148 | stack - 0x198 | stack - 0x21c8 | x0 | x22 | x9
  let mut v32: u64; // stack - 0x1140 | stack - 0x188 | x21
  let mut v33: u64; // stack - 0x1138 | stack - 0x2240 | x1 | x10
  let mut v34: u64; // stack - 0x1130 | stack - 0x21d0 | x0 | x8
  let mut v35: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1120 | stack - 0x2238 | x1 | x8
  let mut v36: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1118 | stack - 0x21e0 | x0 | x8
  let mut v37: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1100 | stack - 0x2200 | x10 | x26
  let mut v38: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x10e8 | x21 | x26
  let mut v39: i64; // stack - 0x10d8 | stack - 0x2220 | x1 | x10
  let mut v40: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x10d0 | x19 | x28
  let mut v41: u8; // stack - 0x1180 | stack - 0xc8 | w2 | w9
  let mut v42: [u8; 8]; // d0 | q0 | stack - 0x1180 | stack - 0x190 | stack - 0x2160 | stack - 0x2258 | w2 | w8 | w9 | x1 | x20 | x8
  let mut v43: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x10d0 | stack - 0x10e8 | stack - 0x1100 | stack - 0x1118 | stack - 0x1170 | stack - 0x1178 | stack - 0x1180 | stack - 0x190 | stack - 0x2148 | stack - 0x21e0 | stack - 0x2200 | stack - 0x2210 | stack - 0x2260 | stack - 0x2278 | x0 | x1 | x10 | x19 | x20 | x21 | x26 | x28 | x8 | x9
  let mut v44: *mut *mut *mut *mut *mut *mut *mut u128; // q0 | stack - 0x1178 | stack - 0x1180 | stack - 0x2180 | stack - 0x2260 | stack - 0x2278 | x0 | x10 | x20 | x28 | x8 | x9
  let mut v45: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | stack - 0x1180 | stack - 0x2190 | x19 | x8
  let mut v46: [u8; 16]; // q0 | stack - 0xe0
  let mut v47: [u8; 31]; // q0 | q1 | stack - 0x2158 | stack - 0xa8 | stack - 0xb0 | x0 | x19
  let mut v48: [u8; 17]; // stack - 0x91
  let mut v49: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1a8 | x1 | x8 | x9
  let mut v50: *mut i64; // stack - 0xc0 | x1 | x8
  let mut v51: [u8; 16]; // d0 | q0 | ram 0x109751248 | stack - 0x21c0
  let mut v52: u8; // stack - 0x188 | w8
  let mut v53: u64; // d0 | stack - 0x100 | stack - 0x2130
  let mut v54: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | q0 | stack - 0x1150 | stack - 0x160 | stack - 0x2148 | stack - 0x2248 | x1 | x8
  let mut v55: *mut *mut *mut *mut *mut *mut u128; // stack - 0x140 | x8
  let mut v56: *mut *mut *mut *mut *mut u128; // tmp_ldxn | x10 | x14 | x8
  let mut v57: i32; // w0 | w9
  let mut v58: *mut i64; // stack - 0xc0 | x0 | x1 | x19 | x8
  let mut v59: *mut *mut *mut *mut *mut *mut u128; // stack - 0x22b0 | x0 | x1 | x11 | x22
  let mut v60: u64; // x0 | x11 | x12
  let mut v61: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x10d0 | stack - 0x1128 | stack - 0x1160 | stack - 0x1170 | stack - 0x180 | stack - 0x188 | stack - 0x2140 | stack - 0x2158 | stack - 0x2190 | stack - 0x22a0 | stack - 0xb8 | x0 | x11 | x19 | x2 | x20 | x28 | x8 | x9
  let mut v62: i64; // stack - 0x22c8 | x19 | x23 | x8
  let mut v63: i64; // stack - 0x1108 | stack - 0x188 | stack - 0x2230 | tmp_ldxn | x0 | x1 | x8 | x9
  let mut v64: *mut u64; // x8
  let mut v65: *mut *mut *mut *mut *mut *mut u128; // x8
  let mut v66: *mut *mut *mut *mut *mut *mut *mut u128; // x21 | x8
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u128; // x11 | x8
  let mut v68: *mut u8; // x8
  let mut v69: *mut u8; // x8
  let mut v70: u64; // d9 | ram 0x108291470 | stack - 0x1110 | stack - 0x1138 | stack - 0x188 | x2 | x22 | x8
  let mut v71: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1170 | stack - 0x180 | stack - 0x22a0 | x11 | x2 | x8 | x9
  let mut v72: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1160 | stack - 0x1178 | stack - 0x180 | stack - 0x190 | stack - 0x1a8 | stack - 0x2140 | stack - 0x2148 | stack - 0x2158 | stack - 0x2260 | stack - 0xb0 | x0 | x19 | x20 | x21 | x8 | x9
  let mut v73: u64; // d0 | x12 | x13 | x19 | x8 | x9
  let mut v74: i64; // stack - 0x10f0 | stack - 0x2228 | x1 | x8 | x9
  let mut v75: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1178 | stack - 0x2178 | stack - 0x22d0 | x10 | x8
  let mut v76: *mut *mut *mut *mut *mut *mut u128; // stack - 0x22b8 | x1 | x10
  let mut v77: *mut *mut *mut *mut *mut *mut u128; // stack - 0x2290 | x0 | x10 | x26
  let mut v78: *mut *mut *mut *mut *mut *mut u128; // stack - 0x2298 | x1 | x10
  let mut v79: *mut *mut *mut *mut *mut *mut u128; // stack - 0x22c0 | x10
  let mut v80: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1170 | stack - 0x22a8 | x10 | x9
  let mut v81: *mut [u8; 16]; // x10
  let mut v82: *mut u64; // x10
  let mut v83: *mut u8; // x10
  let mut v84: *mut u8; // x10
  let mut v85: *mut [u8; 16]; // x10 | x11
  let mut v86: *mut [u8; 16]; // x11
  let mut v87: *mut u64; // x10 | x11
  let mut v88: *mut u64; // x11
  let mut v89: u8; // b0 | d0 | h0 | q3 | s0 | w12
  let mut v90: [u8; 8]; // d0 | stack - 0x1180 | stack - 0x190 | stack - 0x2258 | x1 | x20 | x8
  let mut v91: *mut [u8; 16]; // x24 | x26 | x27
  let mut v92: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1178 | stack - 0x1180 | stack - 0x190 | stack - 0x2210 | stack - 0x2278 | x10 | x28 | x9
  let mut v93: u8; // b1 | b3
  let mut v94: u8; // h1 | h3
  let mut v95: u8; // s1 | s3
  let mut v96: u8; // s1 | s3
  let mut v97: u8; // d1 | d3
  let mut v98: u8; // d1 | d3
  let mut v99: u8; // d1 | d3
  let mut v100: u8; // d1 | d3
  let mut v101: u8; // q3
  let mut v102: u8; // q3
  let mut v103: u8; // q3
  let mut v104: u8; // q3
  let mut v105: u8; // q3
  let mut v106: u8; // q3
  let mut v107: u8; // q3
  let mut v108: [u8; 16]; // d1 | q1 | ram 0x109751258 | stack - 0x21b0
  let mut v109: i64; // d0 | stack - 0x21a0 | x0 | x8
  let mut v110: i64; // q0 | stack - 0x2198 | x1
  let mut v111: *mut *mut *mut *mut *mut *mut *mut u128; // q0 | stack - 0x1178 | stack - 0x1180 | stack - 0x2188 | stack - 0xe0 | x20 | x8 | x9
  let mut v112: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1178 | stack - 0x1a8 | stack - 0x2180 | x8
  let mut v113: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x2178 | stack - 0x22d0 | x10
  let mut v114: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x2170
  let mut v115: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | stack - 0x1158 | stack - 0x2150 | stack - 0xb8 | x8
  let mut v116: *mut *mut *mut *mut *mut *mut *mut u128; // q0 | stack - 0x1150 | stack - 0x190 | stack - 0x2148 | x21
  let mut v117: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1160 | stack - 0x2140 | x19 | x8
  let mut v118: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1158 | stack - 0x180 | stack - 0x2138 | x20
  let mut v119: u64; // q0 | stack - 0x2128 | stack - 0xf8
  let mut v120: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x2120 | x8
  let mut v121: u64; // q1 | stack - 0x2118 | stack - 0xe8
  let mut v122: [u8; 16]; // q0 | stack - 0x2110 | stack - 0xe0
  let mut v123: [u8; 16]; // q1 | stack - 0x2100 | stack - 0xb0
  let mut v124: [u8; 16]; // q2 | stack - 0x20f0
  let mut v125: u64; // stack - 0x2080
  let mut v126: u64; // d0 | stack - 0x1180 | stack - 0x11b8
  let mut v127: *mut *mut *mut *mut *mut *mut u128; // stack - 0x11b0
  let mut v128: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1170 | stack - 0x11a8 | x8
  let mut v129: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1190 | stack - 0x180 | x8
  let mut v130: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | d1 | ram 0x107397570 | stack - 0x1170 | stack - 0x180 | stack - 0x188 | stack - 0x2150 | stack - 0x2180 | stack - 0x21e0 | stack - 0x22a8 | stack - 0x22e0 | x1 | x10 | x19 | x8 | x9
  let mut v131: *mut *mut *mut *mut *mut *mut *mut u128; // q1 | stack - 0x1168 | stack - 0x178 | stack - 0x2250 | x1 | x8 | x9
  let mut v132: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | stack - 0x1160 | stack - 0x170 | x20 | x23 | x8
  let mut v133: [u8; 8]; // q0 | q1 | ram 0x1097097f8 | stack - 0x1158 | stack - 0x168 | stack - 0x188 | x27
  let mut v134: [u8; 16]; // d0 | q0 | stack - 0x1148 | stack - 0x188 | stack - 0x21c8 | x0 | x21 | x9
  let mut v135: [u8; 16]; // d0 | d10 | d8 | d9 | q0 | q2 | ram 0x10774ea48 | ram 0x10778cca8 | ram 0x108291468 | ram 0x108291470 | ram 0x108291478 | stack - 0x1138 | stack - 0x2128 | stack - 0x2130 | stack - 0x21d0 | stack - 0x2240 | x0 | x1 | x10 | x8
  let mut v136: *mut *mut *mut *mut *mut *mut *mut u128; // q0 | stack - 0x1128 | stack - 0x188 | stack - 0x2120 | x19 | x8
  let mut v137: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1120 | stack - 0x2238 | x1 | x8
  let mut v138: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1118 | stack - 0x21e0 | x0 | x8
  let mut v139: u64; // stack - 0x1110 | stack - 0x188 | x22
  let mut v140: i64; // stack - 0x1108 | stack - 0x2230 | x1 | x9
  let mut v141: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x1100 | stack - 0x2200 | x10 | x26
  let mut v142: u64; // stack - 0x10f8 | stack - 0x188 | x25
  let mut v143: i64; // stack - 0x10f0 | stack - 0x2228 | x1 | x8
  let mut v144: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x10e8 | x21 | x26
  let mut v145: u64; // stack - 0x10e0 | stack - 0x188 | stack - 0x2208 | x1 | x8
  let mut v146: i64; // stack - 0x10d8 | stack - 0x2220 | x1 | x10
  let mut v147: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0x10d0 | x19 | x28
  let mut v148: u64; // stack - 0x10c8 | stack - 0x188 | stack - 0x2218 | x1 | x8
  let mut v149: u64; // stack - 0x1080
  let mut v150: [u8; 16]; // q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x2170 | x11 | x22 | x8 | x9
  let mut v151: [u8; 7]; // stack - 0x187
  let mut v152: *mut *mut *mut *mut *mut *mut *mut u128; // d1 | stack - 0x1158 | stack - 0x1170 | stack - 0x180 | x0 | x19 | x20 | x8 | x9
  let mut v153: *mut *mut *mut *mut *mut *mut *mut u128; // q1 | stack - 0x1168 | stack - 0x178 | x21 | x9
  let mut v154: *mut *mut *mut *mut *mut *mut *mut u128; // d0 | stack - 0x170 | x9
  let mut v155: u64; // q0 | stack - 0x1158 | stack - 0x168
  let mut v156: *mut *mut *mut *mut *mut *mut u128; // stack - 0x160 | x8
  let mut v157: [u8; 16]; // q0 | stack - 0x158
  let mut v158: *mut *mut *mut *mut *mut *mut u128; // stack - 0x138 | x9
  let mut v159: [u8; 16]; // q0 | stack - 0x130
  let mut v160: [u8; 16]; // d0 | q0 | stack - 0x120
  let mut v161: [u8; 16]; // d1 | q0 | q1 | stack - 0x110
  let mut v162: [u8; 16]; // d0 | q0 | stack - 0x100
  let mut v163: [u8; 16]; // d1 | q0 | q1 | stack - 0xf0
  let mut v164: [u8; 7]; // stack - 0xc7
  let mut v165: *mut *mut *mut *mut *mut *mut *mut u128; // stack - 0xb8 | x2 | x8
  
  v149 = 0;
  v125 = 0;
  v58 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v58[2] as *mut u8) != 0x1 {
    /* kuna: unstructured goto to label_1038f7664 */ panic!("kuna: unstructured goto to label_1038f7664");
  }
  v109 = *v58;
  v110 = v58[1];
  loop {
    *v58 = v109 + 1;
    v51._0_16_ = dat_109751248;
    v108._0_16_ = dat_109751258;
    (**((a1[1] + 0x20) as *mut *mut *const ()))(v18,*a1,0x10829128d,7);
    v26 = dat_108291478;
    v70 = dat_108291470;
    v25 = dat_108291468;
    v24 = dat_1073975b8;
    v23 = dat_1073975b0;
    v22 = dat_107397578;
    v21 = dat_107397570;
    v27 = v18._0_8_;
    v28 = v18._8_8_;
    if v18._0_8_ == -1 {
      break;
    }
    v49 = core::ptr::null_mut__;
    v150._0_16_ = ZEXT816(8);
    if v115 != core::ptr::null_mut__ {
      v62 = v115 as i64 * 0x18;
      v92 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u128;
      v91 = v18._8_8_ as *mut [u8; 16];
      loop {
        v62 -= 0x18;
        v42._0_16_ = *v91;
        v151 = SUB167(v42._0_16_,9);
        v52 = SUB161(v42._0_16_,8);
        v43 = SUB168(v42._0_16_,0);
        v130 = *(v91[1] as *mut *mut *mut *mut *mut *mut *mut *mut u128);
        v61 = (v42[0] as u64) as *mut *mut *mut *mut *mut *mut *mut u128;
        v63 = v61 as i64 + -0x17;
        if v42[0] <= 0x17 {
          v63 = 0;
        }
        v71 = v61; // branch-flip
        v75 = (v42 as u64 | 1) as *mut *mut *mut *mut *mut *mut *mut u128;
        v152 = v130;
        if v63 != 0 {
          v71 = v130;
          if v63 == 1 {
            v75 = v44;
            /* kuna: unstructured goto to label_1038f62f4 */ panic!("kuna: unstructured goto to label_1038f62f4");
          }
          v75 = &mut v44[2];
          if (0x5 as *mut *mut *mut *mut *mut *mut *mut u128) <= v130 {
            /* kuna: unstructured goto to label_1038f6314 */ panic!("kuna: unstructured goto to label_1038f6314");
          }
// label_1038f632c:
          if 0x19 <= v42[0] {
            v56 = *v44 as *mut *mut *mut *mut *mut u128;
            *v44 = (v56 as i64 + -1) as *mut *mut *mut *mut *mut *mut u128;
            LORelease();
            if v56 == 0x1 as *mut *mut *mut *mut *mut u128 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v44);
            }
          }
        }
        else {
// label_1038f62f4:
          if v71 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u128) {
            /* kuna: unstructured goto to label_1038f632c */ panic!("kuna: unstructured goto to label_1038f632c");
          }
// label_1038f6314:
          if *((v75 as i64 + v71 as i64 + -5) as *mut i32) != 0x6f736a2e || *((v75 as i64 + v71 as i64 + -1) as *mut u8) != b'n' {
            /* kuna: unstructured goto to label_1038f632c */ panic!("kuna: unstructured goto to label_1038f632c");
          }
          *((&mut v41 as u64 | 1) as *mut [u8; 16]) = *((&mut v43 as u64 | 1) as *mut [u8; 16]);
          *(&mut (*((&mut v41 as u64 | 1) as *mut [u8; 16]))[0xf] as *mut u64) = *(&mut (*((&mut v43 as u64 | 1) as *mut [u8; 16]))[0xf] as *mut u64);
          v41 = v42[0];
          v58 = (&mut v41 as u64 | 1) as *mut i64;
          if v63 != 0 {
            v61 = v165;
            if v63 != 1 { // branch-flip
              v58 = &mut v50[2];
            }
            else {
              v58 = v50;
            }
          }
          (**((a1[1] + 0x18) as *mut *mut *const ()))(&mut v45,*a1,v58,v61);
          v61 = v45;
          if v45 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut u128 { // branch-flip
            v75 = v111 as *mut *mut *mut *mut *mut *mut *mut u128;
            if v45 != 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut u128 { // branch-flip
              v44 = v112;
              v42._0_8_ = v111 as [u8; 8];
              v130 = core::ptr::null_mut__;
              v131 = core::ptr::null_mut__;
              __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCs5yj3heXl1W2_12delta_common11delta_theme19ThemeFamilyDocumentEB19_(v18,v42);
              if v18._0_8_ != -1 { // branch-flip
                v45 = core::ptr::null_mut__;
                v111 = 0x1 as *mut *const ();
                v112 = core::ptr::null_mut__;
                v152 = 0x60000020 as *mut *mut *mut *mut *mut *mut *mut u128;
                v43 = &mut v45 as *mut *mut *mut *mut *mut *mut *mut u128;
                v151 = 0x1097519;
                v52 = 8;
                v57 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v41,&mut v43);
                if v57 != 0 {
                  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_,0x37,v48,0x109751678,0x109751938);
// label_1038f76a8:
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v44);
                  v44 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs5yj3heXl1W2_12delta_common as *mut *mut *mut *mut *mut *mut *mut u128;
                  v42._0_8_ = &mut v43 as [u8; 8];
                  v130 = &mut v55;
                  v131 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs5yj3heXl1W2_12delta_common;
                  v72 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093b75d7,v42,0x109751558) as *mut *mut *mut *mut *mut *mut *mut u128;
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v72,v61,s_1097514b0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v44 = v111 as *mut *mut *mut *mut *mut *mut *mut u128;
                v42._0_8_ = v45 as [u8; 8];
                v54 = v116;
                v133._0_8_ = v115 as [u8; 8];
                v134._8_8_ = v118 as u64;
                v134._0_8_ = v117 as u64;
                v135._8_8_ = v119;
                v135._0_8_ = v53;
                v130 = v112;
                v136 = v120;
                v132 = SUB168(v18._0_16_,8);
                v131 = SUB168(v18._0_16_,0);
                v31 = v150._8_8_;
                if v150._8_8_ as *mut *mut *mut *mut *mut *mut *mut u128 == v49 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsjU9zNRQX3kr_7editor611comment_set15CommentsSummaryE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v49);
                }
                v64 = (v150._0_8_ + v31 * 0x60) as *mut u64;
                *v64 = v42._0_8_;
                v64[1] = v44 as u64;
                v64[4] = v132 as u64;
                v64[5] = v133._0_8_;
                v64[6] = v54 as u64;
                v64[7] = v134._0_8_;
                v64[8] = v134._8_8_;
                v64[9] = v135._0_8_;
                v64[10] = v135._8_8_;
                v64[0xb] = v136 as u64;
                v16._8_8_ = v131 as u64;
                v16._0_8_ = v130 as u64;
                *(&mut v64[2] as *mut [u8; 16]) = v16._0_16_;
                v150._8_8_ = v31 + 1;
              }
              else {
                v47._0_8_ = v18._8_8_;
                v59 = v18._8_8_ as *mut *mut *mut *mut *mut *mut u128;
                if dat_109a3e0f8 != 0 {
                  v43 = &mut v41 as *mut *mut *mut *mut *mut *mut *mut u128;
                  v151 = 0x106a007;
                  v52 = 0x90;
                  v152 = v47 as *mut *mut *mut *mut *mut *mut *mut u128;
                  v153 = __RNvXs3_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                  v45 = core::ptr::null_mut__;
                  v136 = &mut v43 as *mut *mut *mut *mut *mut *mut *mut u128;
                  v42._0_16_ = ZEXT816(0x108291202) << 0x40;
                  v130 = v21;
                  v131 = v22 as *mut *const ();
                  v134._8_8_ = 0x19;
                  v134._0_8_ = 0x108291202;
                  v132 = _crates_delta_common_src_delta_theme_rs_;
                  v54 = v24 as *mut *mut *mut *mut *mut *mut *mut u128;
                  v133._0_8_ = v23 as [u8; 8];
                  v135._8_8_ = 0x108291264;
                  v135._0_8_ = v26;
                  v137 = &mut v45 as *mut *mut *mut *mut *mut *mut *mut u128;
                  v138 = 0x109766d00 as *mut *mut *mut *mut *mut *mut *mut u128;
                  __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v48,v42);
                  v59 = v47._0_8_ as *mut *mut *mut *mut *mut *mut u128;
                }
                if *v59 != 0x1 as *mut *mut *mut *mut *mut u128 { // branch-flip
                  if (*v59 == core::ptr::null_mut__ && (v59[2] != core::ptr::null_mut__)) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59[1],v59[2],1);
                  }
                }
                else {
                  v73 = v59[1] as u64 & 3;
                  if (2 <= v73 - 2 && (v73 != 0)) {
                    v44 = (v59[1] as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut u128;
                    v42[0] = 3;
                    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v44);
                  }
                }
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,0x28,8);
              }
              if ((v61 as i64 - 1) as u64) < 0xfffffffffffffffe {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v61,1);
              }
            }
            else {
              v46._0_8_ = v111 as u64;
              if dat_109a3e0f8 != 0 {
                v43 = &mut v41 as *mut *mut *mut *mut *mut *mut *mut u128;
                v151 = 0x106a007;
                v52 = 0x90;
                v152 = v46 as *mut *mut *mut *mut *mut *mut *mut u128;
                v153 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                v19._8_8_ = 0;
                v19._0_8_ = v47._8_8_;
                v47._0_16_ = v19._0_16_ << 0x40;
                v136 = &mut v43 as *mut *mut *mut *mut *mut *mut *mut u128;
                v42._0_16_ = ZEXT816(0x108291202) << 0x40;
                v130 = v21;
                v131 = v22 as *mut *const ();
                v134._8_8_ = 0x19;
                v134._0_8_ = 0x108291202;
                v132 = _crates_delta_common_src_delta_theme_rs_;
                v54 = v24 as *mut *mut *mut *mut *mut *mut *mut u128;
                v133._0_8_ = v23 as [u8; 8];
                v135._8_8_ = 0x108291294;
                v135._0_8_ = v70;
                v137 = v47 as *mut *mut *mut *mut *mut *mut *mut u128;
                v138 = 0x109766d00 as *mut *mut *mut *mut *mut *mut *mut u128;
                __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v48,v42);
              }
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v46);
            }
          }
          else if dat_109a3e0f8 != 0 {
            v47._8_8_ = __RNvXs4_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
            v47._0_8_ = &mut v41 as u64;
            v43 = core::ptr::null_mut__;
            v136 = v47 as *mut *mut *mut *mut *mut *mut *mut u128;
            v42._0_16_ = ZEXT816(0x108291202) << 0x40;
            v130 = v21;
            v131 = v22 as *mut *const ();
            v134._8_8_ = 0x19;
            v134._0_8_ = 0x108291202;
            v132 = _crates_delta_common_src_delta_theme_rs_;
            v54 = v24 as *mut *mut *mut *mut *mut *mut *mut u128;
            v133._0_8_ = v23 as [u8; 8];
            v135._8_8_ = 0x1093b76fb;
            v135._0_8_ = v25;
            v137 = &mut v43 as *mut *mut *mut *mut *mut *mut *mut u128;
            v138 = 0x109766d00 as *mut *mut *mut *mut *mut *mut *mut u128;
            __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v48,v42);
          }
          if 0x19 <= v41 {
            v63 = *v50;
            *v50 = v63 + -1;
            LORelease();
            if v63 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v50);
            }
          }
        }
        if v62 == 0 {
          break;
        }
        v91 = &mut v91[1][8] as *mut [u8; 16];
      }
    }
    if v27 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v27 * 0x18,8);
    }
    v25 = dat_10778cca8;
    v24 = dat_1073975b8;
    v23 = dat_1073975b0;
    v22 = dat_107397578;
    v21 = dat_107397570;
    v45 = v150._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
    v111 = v150._0_8_ as *mut *const ();
    v75 = (v150._0_8_ + v150._8_8_ * 0xc * 8) as *mut *mut *mut *mut *mut *mut *mut u128;
    v112 = v49;
    v62 = 0;
    v113 = v75;
    if v150._8_8_ == 0 {
      /* kuna: unstructured goto to label_1038f7598 */ panic!("kuna: unstructured goto to label_1038f7598");
    }
    v62 = 0;
    v91 = (v42 as u64 | 4) as *mut [u8; 16];
    v71 = v150._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
// label_1038f695c:
    v61 = v71;
// label_1038f6964:
    v111 = &mut v61[0xc] as *mut *mut *mut *mut *mut *mut *mut u128;
    v72 = *v61 as *mut *mut *mut *mut *mut *mut *mut u128;
    v114._0_16_ = *(&mut v61[1] as *mut [u8; 16]);
    if v72 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u128 {
      /* kuna: unstructured goto to label_1038f7598 */ panic!("kuna: unstructured goto to label_1038f7598");
    }
    v71 = &mut v61[0xc];
    v76 = v61[3];
    v77 = v61[4];
    v78 = v61[5];
    v59 = v61[6];
    v4 = v61[7];
    v79 = v61[8];
    v80 = v61[9] as *mut *mut *mut *mut *mut *mut *mut u128;
    v2 = v61[10] as *mut *mut *mut *mut *mut *mut *mut u128;
    v5 = v61[0xb];
    v49 = v72;
    v150._0_16_ = v114._0_16_;
    if v5 != core::ptr::null_mut__ {
      v92 = v2;
      loop {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v41,v92);
        v61 = v92[5] as *mut *mut *mut *mut *mut *mut *mut u128;
        if v61 != 0x1 as *mut *mut *mut *mut *mut *mut *mut u128 { // branch-flip
          if v61 == core::ptr::null_mut__ {
// label_1038f75e4:
            v44 = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as *mut *mut *mut *mut *mut *mut *mut u128;
            v42._0_8_ = v92 as [u8; 8];
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093b76ca,v42,0x109751778);
            /* kuna: unstructured goto to label_1038f7610 */ panic!("kuna: unstructured goto to label_1038f7610");
          }
          v60 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECs5yj3heXl1W2_12delta_common(&mut v92[10],0x10829121b,0x12);
          v63 = 0;
          v65 = v92[4];
          v3 = v92[6];
          v6 = v92[7];
          v89 = (v60 >> 0x39) as u8;
          v60 &= v6 as u64;
          v9 = (v3 as i64 + v60) as *mut u8;
          v93 = *v9;
          v94 = v9[1];
          v95 = v9[2];
          v96 = v9[3];
          v97 = v9[4];
          v98 = v9[5];
          v99 = v9[6];
          v100 = v9[7];
          v73 = CONCAT17(-(v100 == v89),CONCAT16(-(v99 == v89),CONCAT15(-(v98 == v89),CONCAT14(-(v97 == v89),CONCAT13(-(v96 == v89),CONCAT12(-(v95 == v89),CONCAT11(-(v94 == v89),-(v93 == v89)))))))) & 0x8080808080808080;
// label_1038f6a58:
          if v73 == 0 {
            if NEON_umaxv(CONCAT17(-(v100 == 0xff),CONCAT16(-(v99 == 0xff),CONCAT15(-(v98 == 0xff),CONCAT14(-(v97 == 0xff),CONCAT13(-(v96 == 0xff),CONCAT12(-(v95 == 0xff),CONCAT11(-(v94 == 0xff),-(v93 == 0xff)))))))),1) & 1 == 0 {
              v63 += 8;
              v60 = v60 + v63 & v6 as u64;
              v9 = (v3 as i64 + v60) as *mut u8;
              v93 = *v9;
              v94 = v9[1];
              v95 = v9[2];
              v96 = v9[3];
              v97 = v9[4];
              v98 = v9[5];
              v99 = v9[6];
              v100 = v9[7];
              v73 = CONCAT17(-(v100 == v89),CONCAT16(-(v99 == v89),CONCAT15(-(v98 == v89),CONCAT14(-(v97 == v89),CONCAT13(-(v96 == v89),CONCAT12(-(v95 == v89),CONCAT11(-(v94 == v89),-(v93 == v89)))))))) & 0x8080808080808080;
              /* kuna: unstructured goto to label_1038f6a58 */ panic!("kuna: unstructured goto to label_1038f6a58");
            }
            /* kuna: unstructured goto to label_1038f75e4 */ panic!("kuna: unstructured goto to label_1038f75e4");
          }
          v7 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
          v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
          v72 = v3[0xffffffffffffffff - (v60 + ((LZCOUNT(v7 >> 0x20 | v7 << 0x20) as u64) >> 3) & v6 as u64)] as *mut *mut *mut *mut *mut *mut *mut u128;
          if v61 <= v72 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v72,v61,s_1097514b0);
          }
          if (v65[v72 as i64 * 0xd + 2] != 0x12 as *mut *mut *mut *mut *mut u128 || (v56 = v65[v72 as i64 * 0xd + 1], (*v56 != 0x6c6f635f66666964 as *mut *mut *mut *mut u128 || v56[1] != 0x6d656863735f726f as *mut *mut *mut *mut u128) || *(&mut v56[2] as *mut i16) != 0x7365)) {
            v73 = v73 - 1 & v73;
            /* kuna: unstructured goto to label_1038f6a58 */ panic!("kuna: unstructured goto to label_1038f6a58");
          }
        }
        else {
          v65 = v92[4];
          if v65[2] != 0x12 as *mut *mut *mut *mut *mut u128 {
            /* kuna: unstructured goto to label_1038f75e4 */ panic!("kuna: unstructured goto to label_1038f75e4");
          }
          v56 = v65[1];
          v73 = (*v56 as u64 & 0xff00ff00ff00ff00) >> 8 | (*v56 as u64 & 0xff00ff00ff00ff) << 8;
          v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
          v73 = v73 >> 0x20 | v73 << 0x20;
          v60 = 0x646966665f636f6c;
          if v73 != 0x646966665f636f6c { // branch-flip
// label_1038f6b90:
            v57 = 1;
            if v60 < v73 {
              v57 = -1;
            }
          }
          else {
            v73 = (v56[1] as u64 & 0xff00ff00ff00ff00) >> 8 | (v56[1] as u64 & 0xff00ff00ff00ff) << 8;
            v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
            v73 = v73 >> 0x20 | v73 << 0x20;
            v60 = 0x6f725f736368656d;
            if v73 != 0x6f725f736368656d {
              /* kuna: unstructured goto to label_1038f6b90 */ panic!("kuna: unstructured goto to label_1038f6b90");
            }
            v8 = (*(&mut v56[2] as *mut u16) >> 8) as u32 | (*(&mut v56[2] as *mut u16) & 0xff00ff) << 8;
            v73 = v8 as u64;
            if v8 != 0x6573 {
              v60 = 0x6573;
              /* kuna: unstructured goto to label_1038f6b90 */ panic!("kuna: unstructured goto to label_1038f6b90");
            }
            v57 = 0;
          }
          if v57 != 0 {
            /* kuna: unstructured goto to label_1038f75e4 */ panic!("kuna: unstructured goto to label_1038f75e4");
          }
          v72 = core::ptr::null_mut__;
        }
        v73 = v65[v72 as i64 * 0xd + 3] as u64 ^ 0x8000000000000000;
        if 0 <= (v65[v72 as i64 * 0xd + 3] as i64) {
          v73 = 5;
        }
        if 3 <= (v73 as i64) { // branch-flip
          if v73 == 3 {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v52,&mut v65[v72 as i64 * 0xd + 4]);
            v43 = 0x8000000000000003 as *mut *mut *mut *mut *mut *mut *mut u128;
            /* kuna: unstructured goto to label_1038f6c54 */ panic!("kuna: unstructured goto to label_1038f6c54");
          }
          if v73 == 4 {
            __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs5yj3heXl1W2_12delta_common(&mut v52,&mut v65[v72 as i64 * 0xd + 4]);
            v43 = 0x8000000000000004 as *mut *mut *mut *mut *mut *mut *mut u128;
            /* kuna: unstructured goto to label_1038f6c54 */ panic!("kuna: unstructured goto to label_1038f6c54");
          }
          v132 = SUB168(dat_1097097e8,8);
          v131 = SUB168(dat_1097097e8,0);
          v133._0_16_ = dat_1097097f8;
          v42._0_16_ = ZEXT816(8) << 0x40;
          v130 = core::ptr::null_mut__;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs5yj3heXl1W2_12delta_common(v42);
          v152 = v130;
          v153 = v131;
          v43 = v42._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
          v151 = SUB167(v42._0_16_,9);
          v52 = SUB161(v42._0_16_,8);
          v154 = v132 as *mut *mut *mut *mut *mut *mut *mut u128;
          v155 = v133._0_8_;
          v156 = v54 as *mut *mut *mut *mut *mut *mut u128;
          v157._0_16_ = *(&mut v65[v72 as i64 * 0xd + 10] as *mut [u8; 16]);
          v73 = v42._0_8_ as u64 ^ 0x8000000000000000;
          v90 = v42._0_8_;
          if (v42._0_8_ as i64) < 0 {
            /* kuna: unstructured goto to label_1038f6c5c */ panic!("kuna: unstructured goto to label_1038f6c5c");
          }
// label_1038f6d1c:
          __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtCs5yj3heXl1W2_12delta_common11delta_themes3_1__NtB2W_24DiffColorSchemesDocumentNtB1P_11Deserialize11deserialize9___VisitorEB2Y_(v42,&mut v43);
        }
        else {
          if v73 != 0 { // branch-flip
            if v73 != 1 { // branch-flip
              v19._0_16_ = *(&mut v65[v72 as i64 * 0xd + 4] as *mut [u8; 16]);
              v152 = SUB168(v19._0_16_,8);
              v151 = SUB167(v19._0_16_,1);
              v52 = SUB161(v19._0_16_,0);
              v43 = 0x8000000000000002 as *mut *mut *mut *mut *mut *mut *mut u128;
            }
            else {
              v52 = *(&mut v65[v72 as i64 * 0xd + 4] as *mut u8);
              v43 = 0x8000000000000001 as *mut *mut *mut *mut *mut *mut *mut u128;
            }
          }
          else {
            v43 = 0x8000000000000000 as *mut *mut *mut *mut *mut *mut *mut u128;
          }
// label_1038f6c54:
          v73 = v43 as u64 & 7;
          v90 = v43 as [u8; 8];
// label_1038f6c5c:
          if v73 != 4 { // branch-flip
            if v73 == 5 {
              /* kuna: unstructured goto to label_1038f6d1c */ panic!("kuna: unstructured goto to label_1038f6d1c");
            }
            v44 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECs5yj3heXl1W2_12delta_common(&mut v43,v48,0x109759500) as *mut *mut *mut *mut *mut *mut *mut u128;
            v42._0_8_ = 0xffffffffffffffff;
          }
          else {
            __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvNtCs5yj3heXl1W2_12delta_common11delta_themes3_1__NtBZ_24DiffColorSchemesDocumentNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorEB11_(v42,&mut v52);
          }
        }
        v61 = v152;
        if (((v90 as i64) <= -1 && (v90 != 0x8000000000000004)) && (3 <= v73)) {
          if v73 != 3 { // branch-flip
            if v73 != 4 { // branch-flip
              if v154 != core::ptr::null_mut__ {
                v63 = v154 as i64 * 9 + 0x11;
                if v63 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v153 as i64 - (v154 as i64 * 8 + 8),v63,8);
                }
              }
              v61 = CONCAT71(v151,v52) as *mut *mut *mut *mut *mut *mut *mut u128;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSINtCsdUSM20XaA0S_8indexmap6BucketNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs5yj3heXl1W2_12delta_common(v61,v152);
              v63 = v90 as i64 * 0x68;
            }
            else {
              if v153 as *mut *mut *mut *mut *mut *mut *mut u128 != core::ptr::null_mut__ {
                v72 = v152;
                v66 = v153 as *mut *mut *mut *mut *mut *mut *mut u128;
                loop {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(v72);
                  v72 = &mut v72[9];
                  v66 = (v66 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u128;
                  if !(v66 != core::ptr::null_mut__) {
                    break;
                  }
                }
              }
              if CONCAT71(v151,v52) == 0 {
                /* kuna: unstructured goto to label_1038f6df4 */ panic!("kuna: unstructured goto to label_1038f6df4");
              }
              v63 = CONCAT71(v151,v52) * 0x48;
            }
            v70 = 8;
          }
          else {
            v63 = CONCAT71(v151,v52);
            if v63 == 0 {
              /* kuna: unstructured goto to label_1038f6df4 */ panic!("kuna: unstructured goto to label_1038f6df4");
            }
            v70 = 1;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v63,v70);
        }
// label_1038f6df4:
        v28 = v148;
        v40 = v147;
        v39 = v146;
        v27 = v145;
        v38 = v144;
        v74 = v143;
        v26 = v142;
        v37 = v141;
        v63 = v140;
        v70 = v139;
        v36 = v138;
        v35 = v137;
        v61 = v136;
        v16._0_16_ = v134._0_16_;
        v19._0_16_ = v133._0_16_;
        v67 = v132 as *mut *mut *mut *mut *mut *mut *mut u128;
        v66 = v131 as *mut *mut *mut *mut *mut *mut *mut u128;
        v90 = v42._0_8_;
        v72 = v44;
        if v42._0_8_ == 0xffffffffffffffff {
          /* kuna: unstructured goto to label_1038f7620 */ panic!("kuna: unstructured goto to label_1038f7620");
        }
        v29 = v133._0_8_;
        v30 = v54;
        v31 = v134._0_8_;
        v32 = v134._8_8_;
        v33 = v135._0_8_;
        v34 = v135._8_8_;
        v55 = v92[1];
        v158 = v92[2];
        v43 = v44;
        v151 = ((v130 as u64) >> 8) as [u8; 7];
        v52 = SUB81(v130,0);
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v159._0_16_ = *v91;
        v43 = v67;
        v151 = SUB167(v19._0_16_,1);
        v52 = SUB161(v19._0_16_,0);
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v67,v29);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v160._0_16_ = *v91;
        v43 = v31 as *mut *mut *mut *mut *mut *mut *mut u128;
        v151 = SUB167(v16._0_16_,9);
        v52 = SUB161(v16._0_16_,8);
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v31,v32);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v161._0_16_ = *v91;
        v43 = v34 as *mut *mut *mut *mut *mut *mut *mut u128;
        v151 = ((v61 as u64) >> 8) as [u8; 7];
        v52 = SUB81(v61,0);
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v34,v61);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v162._0_16_ = *v91;
        v43 = v36;
        v151 = ((v70 as u64) >> 8) as [u8; 7];
        v52 = v70 as u8;
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v36,v70);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v163._0_16_ = *v91;
        v43 = v37;
        v151 = ((v26 as u64) >> 8) as [u8; 7];
        v52 = v26 as u8;
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v37,v26);
        v61 = v40;
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v46._0_16_ = *v91;
        v43 = v38;
        v151 = ((v27 as u64) >> 8) as [u8; 7];
        v52 = v27 as u8;
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v38);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v47._0_16_ = *v91;
        v43 = v40;
        v151 = ((v28 as u64) >> 8) as [u8; 7];
        v52 = v28 as u8;
        __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(v42,v40);
        if v42._0_4_ == 1 {
          /* kuna: unstructured goto to label_1038f76a8 */ panic!("kuna: unstructured goto to label_1038f76a8");
        }
        v124._0_16_ = *v91;
        v18._0_16_ = v159._0_16_;
        v115 = v160._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
        v116 = v160._8_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
        v117 = v161._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
        v118 = v161._8_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
        v53 = v162._0_8_;
        v119 = v162._8_8_;
        v120 = v163._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
        v121 = v163._8_8_;
        v122._0_16_ = v46._0_16_;
        v123._0_16_ = v47._0_16_;
        if v90 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v90,1);
        }
        if v66 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v66,1);
        }
        if v30 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v30,1);
        }
        if v33 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v33,1);
        }
        if v35 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v35,1);
        }
        if v63 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v63,1);
        }
        if v74 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v74,1);
        }
        if v39 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v39,1);
        }
        v92 = &mut v92[0xd];
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringNtCse8sEpx4w0MC_14delta_settings16DiffColorPaletteNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs5yj3heXl1W2_12delta_common(v42,v51,&mut v41,v18);
        if !(v92 != &mut v2[v5 as i64 * 0xd]) {
          break;
        }
      }
    }
    __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(v42,v77,v78);
    v61 = v130;
    if 0 <= (v130 as i64) {
      v72 = v44;
      if v130 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v61,1);
        v70 = 1;
        if v63 == 0 {
          /* kuna: unstructured goto to label_1038f7614 */ panic!("kuna: unstructured goto to label_1038f7614");
        }
        v66 = core::ptr::null_mut__;
        if ((0x8 as *mut *mut *mut *mut *mut *mut *mut u128) <= v61 && (0x40 <= ((v63 - v72 as i64) as u64))) {
          if 0x40 <= v61 { // branch-flip
            v66 = (v61 as u64 & 0x7fffffffffffffc0) as *mut *mut *mut *mut *mut *mut *mut u128;
            v73 = v61 as u64 & 0x7fffffffffffffc0;
            v81 = (v63 + 0x20) as *mut [u8; 16];
            v85 = &mut v72[4] as *mut [u8; 16];
            loop {
              v19._0_16_ = v85[-2];
              v16._0_16_ = v85[-1];
              v86 = &mut v85[4];
              v20._0_16_ = *v85;
              v93 = v85[1][0];
              v94 = v85[1][1];
              v95 = v85[1][2];
              v96 = v85[1][3];
              v97 = v85[1][4];
              v98 = v85[1][5];
              v99 = v85[1][6];
              v100 = v85[1][7];
              v89 = v85[1][8];
              v101 = v85[1][9];
              v102 = v85[1][10];
              v103 = v85[1][0xb];
              v104 = v85[1][0xc];
              v105 = v85[1][0xd];
              v106 = v85[1][0xe];
              v107 = v85[1][0xf];
              v13[8] = 0x2d;
              v13._0_8_ = 0x2d2d2d2d2d2d2d2d;
              v13[9] = 0x2d;
              v13[10] = 0x2d;
              v13[0xb] = 0x2d;
              v13[0xc] = 0x2d;
              v13[0xd] = 0x2d;
              v13[0xe] = 0x2d;
              v13[0xf] = 0x2d;
              v10[1] = -(SUB161(v19._0_16_,1) == b' ');
              v10[0] = -(SUB161(v19._0_16_,0) == b' ');
              v10[2] = -(SUB161(v19._0_16_,2) == b' ');
              v10[3] = -(SUB161(v19._0_16_,3) == b' ');
              v10[4] = -(SUB161(v19._0_16_,4) == b' ');
              v10[5] = -(SUB161(v19._0_16_,5) == b' ');
              v10[6] = -(SUB161(v19._0_16_,6) == b' ');
              v10[7] = -(SUB161(v19._0_16_,7) == b' ');
              v10[8] = -(SUB161(v19._0_16_,8) == b' ');
              v10[9] = -(SUB161(v19._0_16_,9) == b' ');
              v10[10] = -(SUB161(v19._0_16_,10) == b' ');
              v10[0xb] = -(SUB161(v19._0_16_,0xb) == b' ');
              v10[0xc] = -(SUB161(v19._0_16_,0xc) == b' ');
              v10[0xd] = -(SUB161(v19._0_16_,0xd) == b' ');
              v10[0xe] = -(SUB161(v19._0_16_,0xe) == b' ');
              v10[0xf] = -(SUB161(v19._0_16_,0xf) == b' ');
              v14[8] = 0x2d;
              v14._0_8_ = 0x2d2d2d2d2d2d2d2d;
              v14[9] = 0x2d;
              v14[10] = 0x2d;
              v14[0xb] = 0x2d;
              v14[0xc] = 0x2d;
              v14[0xd] = 0x2d;
              v14[0xe] = 0x2d;
              v14[0xf] = 0x2d;
              v11[1] = -(SUB161(v16._0_16_,1) == b' ');
              v11[0] = -(SUB161(v16._0_16_,0) == b' ');
              v11[2] = -(SUB161(v16._0_16_,2) == b' ');
              v11[3] = -(SUB161(v16._0_16_,3) == b' ');
              v11[4] = -(SUB161(v16._0_16_,4) == b' ');
              v11[5] = -(SUB161(v16._0_16_,5) == b' ');
              v11[6] = -(SUB161(v16._0_16_,6) == b' ');
              v11[7] = -(SUB161(v16._0_16_,7) == b' ');
              v11[8] = -(SUB161(v16._0_16_,8) == b' ');
              v11[9] = -(SUB161(v16._0_16_,9) == b' ');
              v11[10] = -(SUB161(v16._0_16_,10) == b' ');
              v11[0xb] = -(SUB161(v16._0_16_,0xb) == b' ');
              v11[0xc] = -(SUB161(v16._0_16_,0xc) == b' ');
              v11[0xd] = -(SUB161(v16._0_16_,0xd) == b' ');
              v11[0xe] = -(SUB161(v16._0_16_,0xe) == b' ');
              v11[0xf] = -(SUB161(v16._0_16_,0xf) == b' ');
              v15[8] = 0x2d;
              v15._0_8_ = 0x2d2d2d2d2d2d2d2d;
              v15[9] = 0x2d;
              v15[10] = 0x2d;
              v15[0xb] = 0x2d;
              v15[0xc] = 0x2d;
              v15[0xd] = 0x2d;
              v15[0xe] = 0x2d;
              v15[0xf] = 0x2d;
              v12[1] = -(SUB161(v20._0_16_,1) == b' ');
              v12[0] = -(SUB161(v20._0_16_,0) == b' ');
              v12[2] = -(SUB161(v20._0_16_,2) == b' ');
              v12[3] = -(SUB161(v20._0_16_,3) == b' ');
              v12[4] = -(SUB161(v20._0_16_,4) == b' ');
              v12[5] = -(SUB161(v20._0_16_,5) == b' ');
              v12[6] = -(SUB161(v20._0_16_,6) == b' ');
              v12[7] = -(SUB161(v20._0_16_,7) == b' ');
              v12[8] = -(SUB161(v20._0_16_,8) == b' ');
              v12[9] = -(SUB161(v20._0_16_,9) == b' ');
              v12[10] = -(SUB161(v20._0_16_,10) == b' ');
              v12[0xb] = -(SUB161(v20._0_16_,0xb) == b' ');
              v12[0xc] = -(SUB161(v20._0_16_,0xc) == b' ');
              v12[0xd] = -(SUB161(v20._0_16_,0xd) == b' ');
              v12[0xe] = -(SUB161(v20._0_16_,0xe) == b' ');
              v12[0xf] = -(SUB161(v20._0_16_,0xf) == b' ');
              v81[-2] = v19._0_16_ ^ (v19._0_16_ ^ v13._0_16_) & v10._0_16_;
              v81[-1] = v16._0_16_ ^ (v16._0_16_ ^ v14._0_16_) & v11._0_16_;
              v85 = &mut v81[4];
              *v81 = v20._0_16_ ^ (v20._0_16_ ^ v15._0_16_) & v12._0_16_;
              v81[1][0] = v93 ^ (v93 ^ 0x2d) & -(v93 == 0x20);
              v81[1][1] = v94 ^ (v94 ^ 0x2d) & -(v94 == 0x20);
              v81[1][2] = v95 ^ (v95 ^ 0x2d) & -(v95 == 0x20);
              v81[1][3] = v96 ^ (v96 ^ 0x2d) & -(v96 == 0x20);
              v81[1][4] = v97 ^ (v97 ^ 0x2d) & -(v97 == 0x20);
              v81[1][5] = v98 ^ (v98 ^ 0x2d) & -(v98 == 0x20);
              v81[1][6] = v99 ^ (v99 ^ 0x2d) & -(v99 == 0x20);
              v81[1][7] = v100 ^ (v100 ^ 0x2d) & -(v100 == 0x20);
              v81[1][8] = v89 ^ (v89 ^ 0x2d) & -(v89 == 0x20);
              v81[1][9] = v101 ^ (v101 ^ 0x2d) & -(v101 == 0x20);
              v81[1][10] = v102 ^ (v102 ^ 0x2d) & -(v102 == 0x20);
              v81[1][0xb] = v103 ^ (v103 ^ 0x2d) & -(v103 == 0x20);
              v81[1][0xc] = v104 ^ (v104 ^ 0x2d) & -(v104 == 0x20);
              v81[1][0xd] = v105 ^ (v105 ^ 0x2d) & -(v105 == 0x20);
              v81[1][0xe] = v106 ^ (v106 ^ 0x2d) & -(v106 == 0x20);
              v81[1][0xf] = v107 ^ (v107 ^ 0x2d) & -(v107 == 0x20);
              v73 -= 0x40;
              v81 = v85;
              v85 = v86;
              if !(v73 != 0) {
                break;
              }
            }
            if v61 == v66 {
              /* kuna: unstructured goto to label_1038f723c */ panic!("kuna: unstructured goto to label_1038f723c");
            }
            v67 = v66;
            if v61 as u64 & 0x38 == 0 {
              /* kuna: unstructured goto to label_1038f7218 */ panic!("kuna: unstructured goto to label_1038f7218");
            }
          }
          else {
            v67 = core::ptr::null_mut__;
          }
          v66 = (v61 as u64 & 0x7ffffffffffffff8) as *mut *mut *mut *mut *mut *mut *mut u128;
          v74 = v67 as i64 - v66 as i64;
          v82 = (v63 + v67 as i64) as *mut u64;
          v87 = (v72 as i64 + v67 as i64) as *mut u64;
          loop {
            v88 = &mut v87[1];
            v73 = *v87;
            v87 = &mut v82[1];
            *v82 = v73 ^ (v73 ^ 0x2d2d2d2d2d2d2d2d) & CONCAT17(-((v73 >> 0x38) as u8 == b' '),CONCAT16(-((v73 >> 0x30) as u8 == b' '),CONCAT15(-((v73 >> 0x28) as u8 == b' '),CONCAT14(-((v73 >> 0x20) as u8 == b' '),CONCAT13(-((v73 >> 0x18) as u8 == b' '),CONCAT12(-((v73 >> 0x10) as u8 == b' '),CONCAT11(-((v73 >> 8) as u8 == b' '),-(v73 as u8 == b' '))))))));
            v74 += 8;
            v82 = v87;
            v87 = v88;
            if !(v74 != 0) {
              break;
            }
          }
          if v61 == v66 {
            /* kuna: unstructured goto to label_1038f723c */ panic!("kuna: unstructured goto to label_1038f723c");
          }
        }
// label_1038f7218:
        v74 = v61 as i64 - v66 as i64;
        v69 = (v72 as i64 + v66 as i64) as *mut u8;
        v83 = (v63 + v66 as i64) as *mut u8;
        loop {
          v68 = &mut v69[1];
          v1 = b'-';
          if *v69 != b' ' {
            v1 = *v69;
          }
          v84 = &mut v83[1];
          *v83 = v1;
          v74 -= 1;
          v69 = v68;
          v83 = v84;
          if !(v74 != 0) {
            break;
          }
        }
      }
      else {
        v63 = 1;
      }
// label_1038f723c:
      v43 = v61;
      v151 = ((v63 as u64) >> 8) as [u8; 7];
      v52 = v63 as u8;
      v152 = v61;
      if v42._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v42._0_8_,1);
      }
      v44 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut *mut *mut *mut *mut u128;
      v42._0_8_ = &mut v43 as [u8; 8];
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v41,0x1093b76b9,v42);
      if v43 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v151,v52),v43,1);
      }
      v20._8_8_ = 0;
      v20._0_8_ = v47._8_8_;
      v47._0_16_ = v20._0_16_ << 0x40;
      v131 = &mut v2[v5 as i64 * 0xd] as *mut *mut *mut *mut *mut *mut *mut u128;
      v44 = v2;
      v42._0_8_ = v2 as [u8; 8];
      v132 = &mut v41 as *mut *mut *mut *mut *mut *mut *mut u128;
      v133._0_8_ = v47 as [u8; 8];
      v130 = v80;
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecNtCsl6pDUPZQ0oq_5theme5ThemeEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB29_3map3MapINtNtB6_9into_iter8IntoIterNtNtCs5yj3heXl1W2_12delta_common11delta_theme13ThemeDocumentENCNvB3I_18build_theme_family0EINtNtB2d_6result6ResultNtNtB2d_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterB3K_(&mut v43,v42);
      v61 = v47._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
      if v47._0_8_ as *mut *mut *mut *mut *mut *mut *mut u128 != core::ptr::null_mut__ { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsl6pDUPZQ0oq_5theme5ThemeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs5yj3heXl1W2_12delta_common(&mut v43);
        if v43 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v151,v52),v43 as i64 * 0xc50,8);
        }
// label_1038f73e4:
        v18._8_8_ = v61 as u64;
        v18._0_8_ = 0xffffffffffffffff;
        if CONCAT71(v164,v41) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,CONCAT71(v164,v41),1);
        }
        if v76 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v76,1);
        }
        v72 = v61;
        if v59 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v59,1);
        }
      }
      else {
        v2 = v152;
        v72 = v43;
        v61 = CONCAT71(v151,v52) as *mut *mut *mut *mut *mut *mut *mut u128;
        if v43 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u128 {
          /* kuna: unstructured goto to label_1038f73e4 */ panic!("kuna: unstructured goto to label_1038f73e4");
        }
        v18._1_7_ = v164;
        v18[0] = v41;
        v18._8_8_ = v50 as u64;
        v115 = v165;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v42,v77,v78);
        if v76 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v76,1);
        }
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v43,v4,v79);
        if v59 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v59,1);
        }
        __RNvNtCsl6pDUPZQ0oq_5theme14default_colors20default_color_scales(&mut v53);
        v116 = v72;
        v118 = v2;
        v126 = v42._0_8_;
        v127 = v44 as *mut *mut *mut *mut *mut *mut u128;
        v128 = v130;
        v17[8] = v52;
        v17._0_8_ = v43 as u64;
        v17._9_7_ = v151;
        v129 = v152;
        v117 = v61;
        if v18._0_8_ != -1 {
          /* kuna: unstructured goto to label_1038f7520 */ panic!("kuna: unstructured goto to label_1038f7520");
        }
        v72 = v18._8_8_ as *mut *mut *mut *mut *mut *mut *mut u128;
      }
      v47._0_8_ = v72 as u64;
      if dat_109a3e0f8 != 0 {
        v43 = &mut v49 as *mut *mut *mut *mut *mut *mut *mut u128;
        v151 = 0x1039001;
        v52 = 0xb0;
        v152 = v47 as *mut *mut *mut *mut *mut *mut *mut u128;
        v153 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v164 = 0;
        v41 = 0;
        v136 = &mut v43 as *mut *mut *mut *mut *mut *mut *mut u128;
        v42._0_16_ = ZEXT816(0x108291202) << 0x40;
        v54 = v24 as *mut *mut *mut *mut *mut *mut *mut u128;
        v133._0_8_ = v23 as [u8; 8];
        v131 = v22 as *mut *const ();
        v130 = v21;
        v134._8_8_ = 0x19;
        v134._0_8_ = 0x108291202;
        v132 = _crates_delta_common_src_delta_theme_rs_;
        v135._8_8_ = 0x108291264;
        v135._0_8_ = v25;
        v137 = &mut v41 as *mut *mut *mut *mut *mut *mut *mut u128;
        v138 = 0x109766d00 as *mut *mut *mut *mut *mut *mut *mut u128;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v48,v42);
      }
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v47);
      if v49 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v150._0_8_,v49,1);
      }
      v61 = v71;
      if v71 == v75 {
        /* kuna: unstructured goto to label_1038f7598 */ panic!("kuna: unstructured goto to label_1038f7598");
      }
      /* kuna: unstructured goto to label_1038f6964 */ panic!("kuna: unstructured goto to label_1038f6964");
    }
// label_1038f7610:
    v70 = 0;
// label_1038f7614:
    v72 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v70,v61) as *mut *mut *mut *mut *mut *mut *mut u128;
// label_1038f7620:
    v47._0_8_ = v72 as u64;
    v151 = 0x1039001;
    v52 = 0xb0;
    v152 = v47 as *mut *mut *mut *mut *mut *mut *mut u128;
    v153 = __RNvXs3_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v43 = v92;
    v58 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10829122d,&mut v43,0x109751790) as *mut i64;
// label_1038f7664:
    v19._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v110 = SUB168(v19._0_16_,8);
    v109 = SUB168(v19._0_16_,0);
    v58[1] = v110;
    *(&mut v58[2] as *mut u8) = 1;
  }
  v164 = SUB167(v18._0_16_,9);
  v41 = SUB161(v18._0_16_,8);
  if dat_109a3e0f8 != 0 {
    v45 = &mut v41 as *mut *mut *mut *mut *mut *mut *mut u128;
    v111 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v43 = core::ptr::null_mut__;
    v136 = &mut v45 as *mut *mut *mut *mut *mut *mut *mut u128;
    v42._0_16_ = ZEXT816(0x108291202) << 0x40;
    v130 = dat_107397570;
    v131 = dat_107397578 as *mut *const ();
    v134._8_8_ = 0x19;
    v134._0_8_ = 0x108291202;
    v132 = _crates_delta_common_src_delta_theme_rs_;
    v54 = dat_1073975b8 as *mut *mut *mut *mut *mut *mut *mut u128;
    v133._0_8_ = dat_1073975b0 as [u8; 8];
    v135._8_8_ = 0x1082912bc;
    v135._0_8_ = dat_10774ea48;
    v137 = &mut v43 as *mut *mut *mut *mut *mut *mut *mut u128;
    v138 = 0x109766d00 as *mut *mut *mut *mut *mut *mut *mut u128;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v48,v42);
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v41);
  v45 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u128;
  v111 = 0x8 as *mut *const ();
  v112 = core::ptr::null_mut__;
  v113 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u128;
  v62 = 0;
// label_1038f7598:
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtB9_6string6StringNtNtCs5yj3heXl1W2_12delta_common11delta_theme19ThemeFamilyDocumentEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1m_(&mut v45);
  *a0 = v51._0_8_;
  a0[1] = v51._8_8_;
  a0[2] = v108._0_8_;
  a0[3] = v108._8_8_;
  a0[4] = v109;
  a0[5] = v110;
  a0[6] = v62;
  return;
// label_1038f7520:
  v42._0_16_ = v18._0_16_;
  v131 = v72 as *mut *const ();
  v130 = v115;
  v132 = v61 as *mut u8;
  memcpy(&mut v54,&mut v53,0xfa8);
  v133._0_8_ = v2 as [u8; 8];
  __RINvMs1_NtCsl6pDUPZQ0oq_5theme8registryNtB6_13ThemeRegistry21insert_theme_familiesANtB8_11ThemeFamilyj1_ECs5yj3heXl1W2_12delta_common(a1,v42);
  if v49 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v150._0_8_,v49,1);
  }
  v62 = v2 as i64 + v62;
  if v71 == v75 {
    /* kuna: unstructured goto to label_1038f7598 */ panic!("kuna: unstructured goto to label_1038f7598");
  }
  /* kuna: unstructured goto to label_1038f695c */ panic!("kuna: unstructured goto to label_1038f695c");
}