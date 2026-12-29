// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10093b474
// Symbol: __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECs8hsSsqM5tuH_9delta_app
// Demangled: deltadb::worktree_text::content_projection::plan_content_changes::<delta_collections::allocator::ArcAllocator, delta_collections::allocator::ArcAllocator>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut i64, mut a6: u32) // return-dupe x3
{
  let mut v1: u8; // w9
  let mut v2: *mut u64; // stack - 0x2848 | x8
  let mut v3: *mut u64; // x8
  let mut v4: u64; // x20 | x25 | x8
  let mut v5: u64; // stack - 0x2308 | x19 | x21 | x22
  let mut v6: u8; // stack - 0x1098 | w24
  let mut v7: [u8; 16]; // q0 | stack - 0x10c0 | stack - 0x1110 | stack - 0x11c0 | stack - 0x11c8
  let mut v8: [u8; 16]; // q0 | q1 | stack - 0x10a7 | stack - 0x10a8 | stack - 0x1137 | stack - 0x1138 | stack - 0x113f | stack - 0x1140 | stack - 0x2278 | x8
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x1094 | stack - 0x1098 | stack - 0x109c | stack - 0x10a0 | stack - 0x1127 | stack - 0x1128 | stack - 0x1130 | stack - 0x1190
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x10b4 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x1144 | stack - 0x1148 | stack - 0x1150 | stack - 0x11a8 | stack - 0x11b0 | stack - 0x11d8 | stack - 0x11e0 | stack - 0x2830 | stack - 0x2838 | w8 | w9 | x0 | x10 | x8 | x9
  let mut v11: [u8; 16]; // q0 | stack - 0x10a8 | stack - 0x10af | stack - 0x10b0 | stack - 0x10b4 | stack - 0x10b7
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x10a7 | stack - 0x10a8 | stack - 0x10af | stack - 0x10b0 | stack - 0x10d0 | stack - 0x1137 | stack - 0x1138 | stack - 0x113f | stack - 0x1140 | stack - 0x11a0 | stack - 0x11d0 | x8
  let mut v13: [u8; 16]; // q0 | stack - 0x1098 | stack - 0x109c | stack - 0x10a0 | stack - 0x10a7 | stack - 0x10a8 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x1150 | x1:x0
  let mut v14: [u8; 16]; // q1 | stack - 0x1094 | stack - 0x1098 | stack - 0x1130
  let mut v15: [u8; 16]; // q1 | stack - 0x1094 | stack - 0x1098 | stack - 0x1130
  let mut v16: [u8; 16]; // q0 | q1 | stack - 0x1094 | stack - 0x1098 | stack - 0x109c | stack - 0x10a0 | stack - 0x10a8 | stack - 0x10b0 | stack - 0x1140 | x1:x0
  let mut v17: u64; // stack - 0x11f0 | x11 | x20 | x25
  let mut v18: u64; // stack - 0x11a8 | stack - 0x2838 | x0 | x10 | x9
  let mut v19: i64; // d0 | d1 | q1 | stack - 0x2268 | stack - 0x22e8 | x9
  let mut v20: u64; // d0 | stack - 0x10c0 | stack - 0x1150 | stack - 0x11b0 | stack - 0x1220 | stack - 0x2308 | stack - 0x2338 | stack - 0x27e8 | x10 | x21 | x25 | x26 | x8 | x9
  let mut v21: [u8; 544]; // stack - 0x2788
  let mut v22: [u8; 544]; // stack - 0x2560
  let mut v23: i64; // d0 | stack - 0x2300 | x8
  let mut v24: u64; // d0 | stack - 0x10c0 | stack - 0x1150 | stack - 0x11b0 | stack - 0x11c8 | x22 | x23 | x8
  let mut v25: [u64; 5]; // stack - 0x1e30
  let mut v26: i64; // d0 | stack - 0x10e0 | stack - 0x11b0 | stack - 0x11e0 | x8
  let mut v27: u64; // d0 | stack - 0x2338 | x8
  let mut v28: [u8; 16]; // d0 | q0 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x11d8 | stack - 0x11e0 | x0
  let mut v29: u64; // stack - 0x11c8 | x8
  let mut v30: u64; // d1 | stack - 0x10c0 | stack - 0x2290 | x8
  let mut v31: [u8; 3032]; // stack - 0x1e08
  let mut v32: bool; // cy | tmpcy
  let mut v33: bool; // stack - 0x27fc | tmpzr | w9 | zr
  let mut v34: u64; // stack - 0x10c0 | stack - 0x1210 | stack - 0x1220 | stack - 0x27e8 | x1 | x12 | x21 | x25 | x26 | x9
  let mut v35: u64; // stack - 0x11b0 | stack - 0x2830 | x3 | x8
  let mut v36: i64; // stack - 0x10e0 | x0 | x8
  let mut v37: *mut i64; // stack - 0x2260 | x10 | x8
  let mut v38: *mut [u8; 16]; // stack - 0x2860 | x11 | x8
  let mut v39: u64; // stack - 0x1150 | stack - 0x1200 | x20 | x22 | x23 | x25 | x8
  let mut v40: u64; // stack - 0x1150 | stack - 0x11e8 | stack - 0x1230 | stack - 0x27f8 | stack - 0x2808 | x0 | x1 | x10 | x11 | x19 | x22 | x23 | x24 | x8
  let mut v41: u32; // w19 | w9
  let mut v42: *mut u64; // x10 | x12 | x13 | x14 | x20 | x9
  let mut v43: *mut u64; // stack - 0x2810 | x8 | x9
  let mut v44: *mut u64; // x10 | x12 | x13 | x14
  let mut v45: *mut u64; // x10
  let mut v46: i64; // x10
  let mut v47: u64; // stack - 0x11e8 | x10 | x23 | x24
  let mut v48: u32; // w11
  let mut v49: i64; // stack - 0x22f0 | stack - 0x27e0 | x12 | x19 | x9
  let mut v50: i64; // x13
  let mut v51: i64; // stack - 0x2818 | x10 | x14 | x20 | x9
  let mut v52: u32; // w15
  let mut v53: u32; // w16
  let mut v54: u64; // stack - 0x10a8 | stack - 0x1218 | stack - 0x1230 | stack - 0x2798 | stack - 0x27c8 | x0 | x10 | x12 | x13 | x19 | x22 | x24 | x26 | x8 | x9
  let mut v55: u64; // stack - 0x1210 | stack - 0x1220 | stack - 0x27a0 | stack - 0x27e8 | x1 | x19 | x21 | x26 | x9
  let mut v56: u32; // w11 | w13 | w15 | w16 | w17 | w19 | w21
  let mut v57: u64; // stack - 0x11f0 | x10 | x11 | x20 | x21 | x25
  let mut v58: *mut u8; // x22
  let mut v59: *mut u32; // x22
  let mut v60: u64; // stack - 0x10a8 | stack - 0x1100 | stack - 0x11b8 | stack - 0x1208 | stack - 0x2790 | stack - 0x2798 | stack - 0x27c8 | x10 | x11 | x19 | x20 | x22 | x24 | x26 | x8 | x9
  let mut v61: u64; // stack - 0x1220 | stack - 0x27e8 | x21 | x26 | x27 | x9
  let mut v62: u64; // stack - 0x11f8 | x14 | x23 | x24 | x25 | x28
  let mut v63: i64; // stack - 0x2818 | stack - 0x2828 | x19 | x2 | x22 | x9
  let mut v64: u64; // stack - 0x10b0 | stack - 0x1210 | stack - 0x1220 | stack - 0x27e8 | stack - 0x2820 | x12 | x21 | x26 | x8 | x9
  let mut v65: i64; // stack - 0x2818 | stack - 0x2828 | x10 | x22 | x8 | x9
  let mut v66: u64; // stack - 0x11f8 | stack - 0x27f8 | stack - 0x2808 | x14 | x19 | x23 | x24 | x25
  let mut v67: u64; // stack - 0x11f8 | stack - 0x27f8 | stack - 0x2808 | x10 | x14 | x19 | x23 | x24 | x25 | x8 | x9
  let mut v68: u64; // stack - 0x1220 | stack - 0x27e8 | x10 | x21 | x26 | x8 | x9
  let mut v69: i64; // stack - 0x27c0 | x8
  let mut v70: i64; // stack - 0x27a8 | x8
  let mut v71: u64; // stack - 0x10b8 | stack - 0x1218 | stack - 0x2798 | x10 | x12 | x13 | x19 | x20 | x22 | x8 | x9
  let mut v72: u64; // stack - 0x10a8 | stack - 0x1208 | stack - 0x2790 | x11 | x12 | x13 | x19 | x22 | x8 | x9
  let mut v73: *mut i64; // stack - 0x2258 | stack - 0x2568 | stack - 0x27f0 | x10 | x23 | x24 | x4
  let mut v74: *mut i64; // stack - 0x2258 | stack - 0x2340 | stack - 0x27b0 | x10 | x20 | x5
  let mut v75: u64; // q0 | stack - 0x10b8 | stack - 0x2330
  let mut v76: u64; // stack - 0x2328
  let mut v77: i64; // stack - 0x2320 | x1
  let mut v78: u64; // stack - 0x2318
  let mut v79: u64; // stack - 0x2310
  let mut v80: u64; // stack - 0x2308 | x21 | x8
  let mut v81: i64; // q0 | stack - 0x22f8 | x8
  let mut v82: i64; // d1 | stack - 0x22f0 | x19
  let mut v83: i64; // d0 | stack - 0x2268 | stack - 0x22e8 | x8
  let mut v84: *mut i64; // q0 | stack - 0x2260 | stack - 0x22e0
  let mut v85: *mut i64; // d1 | stack - 0x2258 | stack - 0x22d8
  let mut v86: u64; // q1 | stack - 0x22d0
  let mut v87: i64; // d0 | stack - 0x2248 | stack - 0x22c8
  let mut v88: i64; // q0 | stack - 0x2240 | stack - 0x22c0
  let mut v89: i64; // d1 | stack - 0x2238 | stack - 0x22b8
  let mut v90: i64; // q1 | stack - 0x2230 | stack - 0x22b0 | x8
  let mut v91: i64; // d0 | stack - 0x2228 | stack - 0x22a8
  let mut v92: i64; // q0 | stack - 0x2220 | stack - 0x22a0
  let mut v93: i64; // stack - 0x2218 | stack - 0x2298 | x9
  let mut v94: u64; // d0 | q1 | stack - 0x1150 | stack - 0x2288
  let mut v95: i64; // d0 | q0 | stack - 0x2280
  let mut v96: *mut i64; // d0 | q0 | q1 | stack - 0x2260 | stack - 0x22e0 | w8 | x10 | x8
  let mut v97: *mut i64; // d0 | d1 | q0 | stack - 0x2258 | stack - 0x22d8 | stack - 0x2340 | stack - 0x2568 | stack - 0x27b0 | stack - 0x27f0 | x10 | x20 | x23 | x24 | x4 | x5
  let mut v98: u32; // stack - 0x2250
  let mut v99: u32; // stack - 0x224c
  let mut v100: i64; // d0 | d1 | q1 | stack - 0x2248 | stack - 0x22c8
  let mut v101: i64; // d0 | q0 | q1 | stack - 0x2240 | stack - 0x22c0
  let mut v102: i64; // d0 | d1 | q0 | stack - 0x2238 | stack - 0x22b8
  let mut v103: i64; // d1 | q0 | q1 | stack - 0x2230 | stack - 0x22b0
  let mut v104: i64; // d0 | q1 | stack - 0x2228 | stack - 0x22a8
  let mut v105: i64; // d0 | q0 | stack - 0x2220 | stack - 0x22a0
  let mut v106: i64; // q0 | stack - 0x2218 | stack - 0x2298 | x8 | x9
  let mut v107: u64; // stack - 0x2060
  let mut v108: u32; // stack - 0x1e38
  let mut v109: u64; // stack - 0x1230 | x0 | x8
  let mut v110: u64; // stack - 0x1220 | stack - 0x27e8 | x21 | x26 | x9
  let mut v111: u64; // stack - 0x1218 | stack - 0x2798 | x10 | x13 | x19 | x22
  let mut v112: u64; // stack - 0x1210 | x12 | x21 | x26
  let mut v113: u64; // stack - 0x1208 | stack - 0x2790 | x12 | x13 | x19 | x22 | x8
  let mut v114: u64; // stack - 0x1200 | x20 | x25 | x8
  let mut v115: u64; // stack - 0x11f8 | x14 | x23 | x24 | x25
  let mut v116: u64; // stack - 0x11f0 | x11 | x20 | x25
  let mut v117: u64; // stack - 0x11e8 | x10 | x23 | x24
  let mut v118: u64; // q0 | stack - 0x10d8 | stack - 0x11a8 | stack - 0x11d8
  let mut v119: u64; // stack - 0x10d0 | stack - 0x11a0 | stack - 0x11d0 | x8
  let mut v120: i64; // stack - 0x11c0 | x8
  let mut v121: u64; // stack - 0x1100 | stack - 0x1140 | stack - 0x11b8 | x20 | x8
  let mut v122: [u8; 16]; // q0 | stack - 0x10b8 | stack - 0x1180
  let mut v123: [u8; 16]; // q1 | stack - 0x10a8 | stack - 0x1170
  let mut v124: u64; // stack - 0x1098 | stack - 0x1160 | x8 | x9
  let mut v125: u32; // stack - 0x10b8 | stack - 0x1148
  let mut v126: u32; // stack - 0x10b4 | stack - 0x1144 | w9
  let mut v127: u8; // stack - 0x10a8 | stack - 0x10b0 | stack - 0x1140
  let mut v128: [u8; 7]; // stack - 0x10a7 | stack - 0x10af | stack - 0x113f
  let mut v129: u8; // stack - 0x10a8 | stack - 0x1138
  let mut v130: [u8; 7]; // stack - 0x10a7 | stack - 0x1137
  let mut v131: i64; // d0 | stack - 0x1130 | x8
  let mut v132: u8; // stack - 0x1098 | stack - 0x1128
  let mut v133: [u8; 7]; // stack - 0x1127
  let mut v134: u32; // stack - 0x1097 | stack - 0x1118 | w8 | w9
  let mut v135: [u8; 3]; // stack - 0x1114
  let mut v136: [u8; 16]; // q1 | stack - 0x10b0 | stack - 0x1100 | stack - 0x11b8 | x8
  let mut v137: u64; // stack - 0x10a0 | stack - 0x10f0 | x8 | x9
  let mut v138: [u8; 16]; // q1 | stack - 0x10d0 | stack - 0x11d0 | x8
  let mut v139: u32; // stack - 0x10b8 | stack - 0x1148 | stack - 0x11a8 | w8 | w9
  let mut v140: u32; // stack - 0x10b4 | stack - 0x1144 | w10 | w9
  let mut v141: u8; // stack - 0x10b0 | stack - 0x1140
  let mut v142: [u8; 7]; // stack - 0x10af | stack - 0x113f
  let mut v143: u8; // stack - 0x10a8 | stack - 0x1128 | stack - 0x1138
  let mut v144: [u8; 7]; // stack - 0x10a7 | stack - 0x1127 | stack - 0x1137
  let mut v145: u32; // stack - 0x10a0
  let mut v146: u32; // stack - 0x109c
  let mut v147: u32; // stack - 0x1098 | stack - 0x1128
  let mut v148: u32; // stack - 0x1094 | w8
  let mut v149: u64; // stack - 0x1090 | stack - 0x2308 | x8
  let mut v150: i64; // stack - 0x1088 | stack - 0x10b0 | x8
  let mut v151: u64; // stack - 0x1080
  let mut v152: u64; // stack - 0x1060
  let mut v153: u32; // stack - 0xe98
  let mut v154: [u8; 16]; // q0 | stack - 0x1098 | stack - 0xe90
  let mut v155: i64; // stack - 0x10a8 | stack - 0xe80 | x9
  let mut v156: u64; // stack - 0xe78
  let mut v157: u32; // stack - 0xc90
  let mut v158: u64; // stack - 0x88
  let mut v159: u8; // stack - 0x80
  
  v152 = 0;
  v107 = 0;
  v51 = a4[0x23];
  v49 = *a5;
  v56 = *((*a4 + 0x20) as *mut u32);
  if v56 != 0 { // branch-flip
    v41 = 0;
    v36 = 0;
    v42 = (*a4 + 0x28) as *mut u64;
    v44 = v42;
    loop {
      v45 = &mut v44[2];
      v41 |= *v44 as u32;
      v36 = v44[1] + v36;
      v44 = v45;
      if !(v45 != &mut v42[v56 as u64 * 2]) {
        break;
      }
    }
    v50 = a5[0x23];
    v56 = *((v51 + 0x20) as *mut u32);
    if v56 == 0 {
      /* kuna: unstructured goto to label_10093b5b0 */ panic!("kuna: unstructured goto to label_10093b5b0");
    }
// label_10093b508:
    v48 = 0;
    v46 = 0;
    v42 = (v51 + 0x28) as *mut u64;
    loop {
      v44 = &mut v42[2];
      v48 |= *v42 as u32;
      v46 = v42[1] + v46;
      v42 = v44;
      if !(v44 != &mut ((v51 + 0x28) as *mut u64)[v56 as u64 * 2]) {
        break;
      }
    }
    v56 = *((v49 + 0x20) as *mut u32);
    if v56 == 0 {
      /* kuna: unstructured goto to label_10093b5c0 */ panic!("kuna: unstructured goto to label_10093b5c0");
    }
// label_10093b534:
    v52 = 0;
    v51 = 0;
    v42 = (v49 + 0x28) as *mut u64;
    loop {
      v44 = &mut v42[2];
      v52 |= *v42 as u32;
      v51 = v42[1] + v51;
      v42 = v44;
      if !(v44 != &mut ((v49 + 0x28) as *mut u64)[v56 as u64 * 2]) {
        break;
      }
    }
    v56 = *((v50 + 0x20) as *mut u32);
    if v56 == 0 {
      /* kuna: unstructured goto to label_10093b5d0 */ panic!("kuna: unstructured goto to label_10093b5d0");
    }
// label_10093b560:
    v53 = 0;
    v49 = 0;
    v42 = (v50 + 0x28) as *mut u64;
    loop {
      v44 = &mut v42[2];
      v53 |= *v42 as u32;
      v49 = v42[1] + v49;
      v42 = v44;
      if !(v44 != &mut ((v50 + 0x28) as *mut u64)[v56 as u64 * 2]) {
        break;
      }
    }
    if (v41 | v48) & 1 == 0 {
      /* kuna: unstructured goto to label_10093b5e8 */ panic!("kuna: unstructured goto to label_10093b5e8");
    }
// label_10093b5f0:
    if ((v52 | v53) & 1 == 0 && (v49 != v51)) {
      /* kuna: unstructured goto to label_10093b600 */ panic!("kuna: unstructured goto to label_10093b600");
    }
  }
  else {
    v36 = 0;
    v41 = 0;
    v50 = a5[0x23];
    v56 = *((v51 + 0x20) as *mut u32);
    if v56 != 0 {
      /* kuna: unstructured goto to label_10093b508 */ panic!("kuna: unstructured goto to label_10093b508");
    }
// label_10093b5b0:
    v46 = 0;
    v48 = 0;
    v56 = *((v49 + 0x20) as *mut u32);
    if v56 != 0 {
      /* kuna: unstructured goto to label_10093b534 */ panic!("kuna: unstructured goto to label_10093b534");
    }
// label_10093b5c0:
    v51 = 0;
    v52 = 0;
    v56 = *((v50 + 0x20) as *mut u32);
    if v56 != 0 {
      /* kuna: unstructured goto to label_10093b560 */ panic!("kuna: unstructured goto to label_10093b560");
    }
// label_10093b5d0:
    v49 = 0;
    v53 = 0;
    if (v41 | v48) & 1 != 0 {
      /* kuna: unstructured goto to label_10093b5f0 */ panic!("kuna: unstructured goto to label_10093b5f0");
    }
// label_10093b5e8:
    if v46 == v36 {
      /* kuna: unstructured goto to label_10093b5f0 */ panic!("kuna: unstructured goto to label_10093b5f0");
    }
// label_10093b600:
    v13._0_16_ = *a1;
    v16._0_16_ = a1[1];
    v140 = SUB164(v13._0_16_,0xc);
    v139 = SUB164(v13._0_16_,8);
    v20 = SUB168(v13._0_16_,0);
    v144 = SUB167(v16._0_16_,9);
    v143 = SUB161(v16._0_16_,8);
    v142 = SUB167(v16._0_16_,1);
    v141 = SUB161(v16._0_16_,0);
    __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v19,&mut v20);
    if v96 as u8 != 0x2 {
      a0[1] = v19;
      a0[2] = v96 as i64;
      a0[3] = v97 as i64;
      a0[4] = CONCAT44(v99,v98);
      a0[5] = v100;
      a0[6] = v101;
      *a0 = -1;
      return;
    }
  }
  v37 = a4[4] as *mut i64;
  if a4[1] != 0 { // branch-flip
    if v37 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10093cb9c */ panic!("kuna: unstructured goto to label_10093cb9c");
    }
    v19 = 0;
    v37 = &mut a4[1];
  }
  else {
    v19 = 1;
    if v37 == core::ptr::null_mut__ {
      v19 = 2;
    }
  }
  v98 = 0;
  v96 = v37;
  v97 = a4;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&mut v19);
  memcpy(v21,&mut v19,0x220);
  v37 = a5[4] as *mut i64;
  v73 = a4; // branch-flip
  if a5[1] != 0 {
    if v37 != core::ptr::null_mut__ {
// label_10093cb9c:
      v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
      v34 = SUB168(v13._0_16_,8);
      v40 = SUB168(v13._0_16_,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v34,0x10953b650); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v19 = 0;
    v37 = &mut a5[1];
  }
  else {
    v19 = 1;
    if v37 == core::ptr::null_mut__ {
      v19 = 2;
    }
  }
  v98 = 0;
  v96 = v37;
  v97 = a5;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&mut v19);
  memcpy(v22,&mut v19,0x220);
  v27 = 0;
  v75 = 8;
  v77 = 0;
  v76 = 0;
  v80 = 0;
  v78 = 1;
  v79 = 0;
  v20 = 0;
  v140 = 0;
  v139 = 8;
  v144 = 0;
  v143 = b'\0';
  v142 = 0;
  v141 = 0;
  v149 = 0;
  v146 = 0;
  v145 = 1;
  v148 = 0;
  v147 = 0;
  v74 = a5;
  __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent6finish(&mut v19,&mut v20,a1);
  v30 = 0;
  if a4[0x5d] != 0 {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&mut v20,&mut a4[0x5d]);
    v24 = CONCAT44(v140,v139);
    v126 = ((v142 as [u8; 7]) >> 0x18) as u32;
    v125 = CONCAT71(v142,v141) as u32;
    v128 = v144;
    v127 = v143;
    v130 = (CONCAT44(v146,v145) >> 8) as [u8; 7];
    v129 = v145 as u8;
    v30 = v20;
  }
  v23 = 0;
  v81 = 8;
  v87 = v100;
  v88 = v101;
  v89 = v102;
  v90 = v103;
  v91 = v104;
  v92 = v105;
  v82 = 0;
  v93 = v106;
  v86 = CONCAT44(v99,v98);
  v83 = v19;
  v84 = v96;
  v85 = v97;
  v95 = CONCAT44(v126,v125);
  v8._1_7_ = v128;
  v8[0] = v127;
  v8[8] = v129;
  v8._9_7_ = v130;
  v94 = v24;
  v150 = *a3 + 0x10;
  v155 = a2 + 0x10;
  v144 = ((v155 as u64) >> 8) as [u8; 7];
  v143 = v155 as u8;
  v157 = 0;
  v158 = 0;
  v142 = ((v150 as u64) >> 8) as [u8; 7];
  v141 = v150 as u8;
  v20 = 0;
  v159 = 0;
  v154._0_16_ = ZEXT816(0);
  v149 = 0;
  v148 = 0;
  v147 = 0;
  v151 = 0;
  v145 = 1;
  v156 = 0;
  v153 = 1;
  __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(&mut v20);
  memcpy(&mut v19,&mut v20,0x1048);
  v110 = 2;
  v38 = (v10 as u64 | 9) as *mut [u8; 16];
  loop {
    v34 = v108 as u64;
    if v34 <= v109 { // branch-flip
      v71 = v111;
      v72 = v113;
      if v110 == 2 {
        /* kuna: unstructured goto to label_10093c900 */ panic!("kuna: unstructured goto to label_10093c900");
      }
      v39 = v114;
      v64 = v110;
      v40 = v117;
      v57 = v116;
      v66 = v115;
      v62 = v115;
      v55 = v112;
      v54 = v111;
      v60 = v113;
      if v110 == v112 {
        /* kuna: unstructured goto to label_10093b9d4 */ panic!("kuna: unstructured goto to label_10093b9d4");
      }
// label_10093bbe8:
      v110 = 2;
      v71 = v54;
      v72 = v60;
      v66 = v62;
      v68 = v64;
      v34 = v55;
// label_10093bc18:
      v64 = v34;
      if v39 & 1 != 0 {
        v13._0_16_ = *a1;
        v16._0_16_ = a1[1];
        v140 = SUB164(v13._0_16_,0xc);
        v139 = SUB164(v13._0_16_,8);
        v20 = SUB168(v13._0_16_,0);
        v144 = SUB167(v16._0_16_,9);
        v143 = SUB161(v16._0_16_,8);
        v142 = SUB167(v16._0_16_,1);
        v141 = SUB161(v16._0_16_,0);
        __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut a0[1],&mut v20);
        *a0 = -1;
// label_10093caa8:
        if v82 != 0 {
          v42 = (v81 + 0x28) as *mut u64;
          v49 = v82;
          loop {
            if v42[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v42,v42[-1] << 6,8);
            }
            v42 = &mut v42[7];
            v49 -= 1;
            if !(v49 != 0) {
              break;
            }
          }
        }
        if v23 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v23 * 0x38,8);
        }
        if v83 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v83 * 0x38,8);
        }
        (**((v90 + 0x20) as *mut *mut *const ()))(v93,v91,v92);
        if v30 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&mut v30);
        }
        if v27 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v27 * 0x38,8);
        }
        if v77 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v77,1);
        return;
      }
      if v57 & 1 == 0 {
        v47 = v40;
        /* kuna: unstructured goto to label_10093bc54 */ panic!("kuna: unstructured goto to label_10093bc54");
      }
      v35 = 1;
    }
    else {
      loop {
        v54 = v109;
        v40 = v109;
        if v34 <= v109 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v34,0x10953b650);
        }
        v61 = v25[v109 * 6 + 2];
        v5 = v25[v109 * 6 + 3];
        v56 = v61 as u32; // branch-flip
        if v31[v109 * 0x30] != b'\0' {
          v42 = v25[v109 * 6 + 4] as *mut u64;
          v40 = v42[9];
          if (v42[0xc] as u64) <= 1 {
            v40 = v42[0xc];
          }
          v49 = v42[1];
          if v40 != 0 {
            v49 = 0;
          }
          v4 = v25[v109 * 6];
          v62 = v25[v109 * 6 + 1];
          v57 = (v4 as u32 | (v40 == 0) as u32 & *v42 as u32) as u64;
          v40 = v49 + v62;
          v109 += 1;
          v55 = v61;
          v60 = v5;
        }
        else {
          v42 = v25[v109 * 6 + 4] as *mut u64;
          v40 = v42[9];
          if (v42[0xc] as u64) <= 1 {
            v40 = v42[0xc];
          }
          v49 = v42[1];
          if v40 != 0 {
            v49 = 0;
          }
          v4 = v25[v109 * 6];
          v62 = v25[v109 * 6 + 1];
          v109 += 1;
          v55 = (v56 | (v40 == 0) as u32 & *v42 as u32) as u64;
          v60 = v49 + v5;
          v57 = v4;
          v40 = v62;
        }
        v109 = v54 + 1;
        if v34 <= v109 {
          v108 = 0;
          v109 = 0;
          __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(&mut v19);
        }
        v47 = v117;
        v17 = v116;
        v66 = v115;
        v39 = v114;
        v72 = v113;
        v34 = v112;
        v54 = v111;
        v64 = v110;
        v71 = v111;
        v110 = v61;
        v111 = v5;
        v112 = v55;
        v113 = v60;
        v114 = v4;
        v115 = v62;
        v116 = v57;
        v117 = v40;
        if v64 != 2 { // branch-flip
          if v34 != v61 { // branch-flip
// label_10093bb08:
            if ((v64 != v34 || (v34 = v64, (v64 as u32 | (v54 == v72) as u32) & 1 == 0)) || (v39 != v17)) {
              v71 = v54;
              v57 = v17;
              v40 = v47;
              v68 = v64;
              /* kuna: unstructured goto to label_10093bc18 */ panic!("kuna: unstructured goto to label_10093bc18");
            }
            if v39 & 1 != 0 {
              /* kuna: unstructured goto to label_10093ba04 */ panic!("kuna: unstructured goto to label_10093ba04");
            }
            v68 = v64;
            v39 = v4;
            v54 = v5;
            if v66 != v47 {
              /* kuna: unstructured goto to label_10093bc54 */ panic!("kuna: unstructured goto to label_10093bc54");
            }
          }
          else {
            if v72 == v5 {
              v56 = 1;
            }
            if (v56 != 1 || v17 != v4 || ((v4 == 0 && (v47 != v62)))) {
              /* kuna: unstructured goto to label_10093bb08 */ panic!("kuna: unstructured goto to label_10093bb08");
            }
            v110 = v64;
            v111 = v54;
            v114 = v39;
            v115 = v66;
            v61 = v64;
            v62 = v66;
          }
        }
        else {
// label_10093ba04:
          v39 = v4;
          v54 = v5;
        }
        v64 = v61;
        v34 = v108 as u64;
        if !(v109 < v34) {
          break;
        }
      }
      v66 = v62;
      v71 = v54;
      v72 = v60;
      if v64 != v55 {
        /* kuna: unstructured goto to label_10093bbe8 */ panic!("kuna: unstructured goto to label_10093bbe8");
      }
// label_10093b9d4:
      v110 = 2;
      v62 = v66;
      v55 = v64;
      v54 = v71;
      v60 = v72;
      if v71 != v72 && v64 == 0 || v39 != v57 {
        /* kuna: unstructured goto to label_10093bbe8 */ panic!("kuna: unstructured goto to label_10093bbe8");
      }
      if v39 != 0 {
// label_10093c900:
        v110 = 2;
        v20 = v27;
        v140 = ((v75 as u64) >> 0x20) as u32;
        v139 = v75 as u32;
        v144 = ((v77 as u64) >> 8) as [u8; 7];
        v143 = v77 as u8;
        v142 = ((v76 as u64) >> 8) as [u8; 7];
        v141 = v76 as u8;
        v148 = ((v79 as u64) >> 0x20) as u32;
        v147 = v79 as u32;
        v146 = ((v78 as u64) >> 0x20) as u32;
        v145 = v78 as u32;
        v149 = v80;
        __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent6finish(&mut v19,&mut v20,a1);
        if v83 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v83 * 0x38,8);
        }
        (**((v90 + 0x20) as *mut *mut *const ()))(v93,v91,v92);
        a0[0xc] = v105;
        a0[0xd] = v106;
        a0[0xe] = v30;
        a0[0xf] = v94;
        a0[0x10] = v95;
        a0[0x11] = v8._0_8_;
        a0[0x12] = v8._8_8_;
        a0[4] = v96 as i64;
        a0[5] = v97 as i64;
        a0[6] = CONCAT44(v99,v98);
        a0[7] = v100;
        a0[8] = v101;
        a0[9] = v102;
        a0[10] = v103;
        a0[0xb] = v104;
        *a0 = v23;
        a0[1] = v81;
        a0[2] = v82;
        a0[3] = v19;
        return;
      }
      v47 = v40;
      v68 = v64;
      if v66 == v40 {
        /* kuna: unstructured goto to label_10093c900 */ panic!("kuna: unstructured goto to label_10093c900");
      }
// label_10093bc54:
      if v47 < v66 {
        v13._0_16_ = *a1;
        v16._0_16_ = a1[1];
        v126 = SUB164(v13._0_16_,0xc);
        v125 = SUB164(v13._0_16_,8);
        v24 = SUB168(v13._0_16_,0);
        v130 = SUB167(v16._0_16_,9);
        v129 = SUB161(v16._0_16_,8);
        v128 = SUB167(v16._0_16_,1);
        v127 = SUB161(v16._0_16_,0);
        __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,&mut v24);
        *((a0 as i64 + 0x11) as *mut u64) = CONCAT17(v141,CONCAT43(v140,v139._1_3_));
        *((a0 as i64 + 0x19) as *mut u64) = CONCAT17(v143,v142);
        v13._7_4_ = v145;
        v13._0_7_ = v144;
        v13._11_4_ = v146;
        v13[0xf] = v147 as u8;
        *((a0 as i64 + 0x21) as *mut [u8; 16]) = v13._0_16_;
        a0[6] = CONCAT44(v148,v147);
        *(&mut a0[2] as *mut u8) = v139 as u8;
        *a0 = -1;
        a0[1] = v20;
        /* kuna: unstructured goto to label_10093caa8 */ panic!("kuna: unstructured goto to label_10093caa8");
      }
      v35 = 0;
    }
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansCs8hsSsqM5tuH_9delta_app(v10,a3,v66,v35);
    v35 = v10._0_8_;
    if v10._0_8_ == -1 {
      v13._0_16_ = *a1;
      v16._0_16_ = a1[1];
      v126 = SUB164(v13._0_16_,0xc);
      v125 = SUB164(v13._0_16_,8);
      v24 = SUB168(v13._0_16_,0);
      v130 = SUB167(v16._0_16_,9);
      v129 = SUB161(v16._0_16_,8);
      v128 = SUB167(v16._0_16_,1);
      v127 = SUB161(v16._0_16_,0);
      __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,&mut v24);
      *((a0 as i64 + 0x11) as *mut u32) = CONCAT13(v140 as u8,v139._1_3_);
      *((a0 as i64 + 0x14) as *mut u32) = v140;
      v16._4_4_ = v146;
      v16._0_4_ = v145;
      v16._8_4_ = v147;
      v16._12_4_ = v148;
      *(&mut a0[2] as *mut u8) = v139 as u8;
      a0[3] = CONCAT71(v142,v141);
      a0[4] = CONCAT71(v144,v143);
      *(&mut a0[5] as *mut [u8; 16]) = v16._0_16_;
      *a0 = -1;
      a0[1] = v20;
      /* kuna: unstructured goto to label_10093caa8 */ panic!("kuna: unstructured goto to label_10093caa8");
    }
    v18 = v10._8_8_;
    v26 = 0;
    v118 = 8;
    v119 = 0;
    v29 = 0;
    v120 = 8;
    v121 = 0;
    if v12._0_8_ != 0 { // branch-flip
      v63 = 0;
      v65 = 0;
      v33 = 0;
      v2 = (v10._8_8_ + v12._0_8_ * 8 * 8) as *mut u64;
      v43 = v10._8_8_ as *mut u64;
      v67 = v66;
      loop {
        v40 = v43[6];
        if v40 == 2 {
          break;
        }
        v34 = *v43;
        v62 = v43[7];
        v122._0_16_ = *(&mut v43[1] as *mut [u8; 16]);
        v123._0_16_ = *(&mut v43[3] as *mut [u8; 16]);
        v124 = v43[5];
        if v33 {
          v13._0_16_ = *a1;
          v16._0_16_ = a1[1];
          v140 = SUB164(v13._0_16_,0xc);
          v139 = SUB164(v13._0_16_,8);
          v20 = SUB168(v13._0_16_,0);
          v144 = SUB167(v16._0_16_,9);
          v143 = SUB161(v16._0_16_,8);
          v142 = SUB167(v16._0_16_,1);
          v141 = SUB161(v16._0_16_,0);
          __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(v10,&mut v20);
// label_10093c780:
          if v35 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v35 << 6,8);
          }
          if v10[8] == 0x2 {
            /* kuna: unstructured goto to label_10093b910 */ panic!("kuna: unstructured goto to label_10093b910");
          }
          a0[1] = v10._0_8_;
          a0[2] = v10._8_8_;
          *(&mut a0[3] as *mut [u8; 16]) = v12._0_16_;
          *(&mut a0[5] as *mut [u8; 16]) = v9._0_16_;
          *a0 = -1;
          if v29 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v29 << 5,8);
          }
          if v26 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v118,v26 << 6,8);
          }
          /* kuna: unstructured goto to label_10093caa8 */ panic!("kuna: unstructured goto to label_10093caa8");
        }
        v33 = v40 != 0;
        if v40 != 0 {
          v140 = (v43[1] >> 0x20) as u32;
          v139 = v43[1] as u32;
          v142 = (v43[2] >> 8) as [u8; 7];
          v141 = v43[2] as u8;
          v13._0_16_ = *(&mut v43[3] as *mut [u8; 16]);
          v146 = SUB164(v13._0_16_,0xc);
          v145 = SUB164(v13._0_16_,8);
          v144 = SUB167(v13._0_16_,1);
          v143 = SUB161(v13._0_16_,0);
          v148 = (v43[5] >> 0x20) as u32;
          v147 = v43[5] as u32;
          v20 = v34;
          v13._0_16_ = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&mut v20,a4);
          v40 = SUB168(v13._0_16_,8);
          if SUB168(v13._0_16_,0) != 2 {
            v16._0_16_ = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&mut v20,a5);
            v55 = SUB168(v16._0_16_,8);
            if SUB168(v16._0_16_,0) != 2 {
              if SUB168(v13._0_16_,0) != 1 { // branch-flip
                if SUB168(v16._0_16_,0) & 1 == 0 {
                  v49 = 1;
                  /* kuna: unstructured goto to label_10093bddc */ panic!("kuna: unstructured goto to label_10093bddc");
                }
                v62 = v55 - v34;
// label_10093bdb4:
                if v34 <= v55 {
                  /* kuna: unstructured goto to label_10093bdc8 */ panic!("kuna: unstructured goto to label_10093bdc8");
                }
              }
              else if SUB164(v16._0_16_,0) & (v40 != v55) as u32 == 0 {
                v62 = v40 - v34;
                v55 = v40;
                /* kuna: unstructured goto to label_10093bdb4 */ panic!("kuna: unstructured goto to label_10093bdb4");
              }
            }
          }
// label_10093c6b4:
          v13._0_16_ = *a1;
          v16._0_16_ = a1[1];
          v126 = SUB164(v13._0_16_,0xc);
          v125 = SUB164(v13._0_16_,8);
          v24 = SUB168(v13._0_16_,0);
          v130 = SUB167(v16._0_16_,9);
          v129 = SUB161(v16._0_16_,8);
          v128 = SUB167(v16._0_16_,1);
          v127 = SUB161(v16._0_16_,0);
          __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,&mut v24);
          *(*v38 as *mut u32) = CONCAT13(v140 as u8,v139._1_3_);
          *(&mut (*v38)[3] as *mut u32) = v140;
          v9._4_4_ = v146;
          v9._0_4_ = v145;
          v9._12_4_ = v148;
          v9._8_4_ = v147;
          v12._1_7_ = v142;
          v12[0] = v141;
          v12[8] = v143;
          v12._9_7_ = v144;
          v10[8] = v139 as u8;
          v10._0_8_ = v20;
          /* kuna: unstructured goto to label_10093c780 */ panic!("kuna: unstructured goto to label_10093c780");
        }
// label_10093bdc8:
        v49 = 0;
        if !v34 < v62 {
          /* kuna: unstructured goto to label_10093c6b4 */ panic!("kuna: unstructured goto to label_10093c6b4");
        }
// label_10093bddc:
        if v49 != 0 || v62 != 0 {
// label_10093bde8:
          v142 = SUB167(v122._0_16_,9);
          v141 = SUB161(v122._0_16_,8);
          v140 = SUB164(v122._0_16_,4);
          v139 = SUB164(v122._0_16_,0);
          v146 = SUB164(v123._0_16_,0xc);
          v145 = SUB164(v123._0_16_,8);
          v144 = SUB167(v123._0_16_,1);
          v143 = SUB161(v123._0_16_,0);
          v148 = (v124 >> 0x20) as u32;
          v147 = v124 as u32;
          v20 = v34;
          __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&mut v24,&mut v20,v49,v62,a4,v21,a4,1);
          v40 = v24;
          if v24 == 0xffffffffffffffff {
            v7._0_16_ = *a1;
            v136._0_16_ = a1[1];
            __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,v7);
            v10._8_4_ = v139;
            v10._0_8_ = v20;
            v10._12_4_ = v140;
            v12._1_7_ = v142;
            v12[0] = v141;
            v12._9_7_ = v144;
            v12[8] = v143;
            v9._4_4_ = v146;
            v9._0_4_ = v145;
            v9._12_4_ = v148;
            v9._8_4_ = v147;
            /* kuna: unstructured goto to label_10093c780 */ panic!("kuna: unstructured goto to label_10093c780");
          }
          if v24 != 2 { // branch-flip
            v55 = CONCAT44(v126,v125);
            v70 = CONCAT71(v128,v127);
            v69 = CONCAT71(v130,v129);
          }
          else {
            v142 = SUB167(v122._0_16_,9);
            v141 = SUB161(v122._0_16_,8);
            v140 = SUB164(v122._0_16_,4);
            v139 = SUB164(v122._0_16_,0);
            v146 = SUB164(v123._0_16_,0xc);
            v145 = SUB164(v123._0_16_,8);
            v144 = SUB167(v123._0_16_,1);
            v143 = SUB161(v123._0_16_,0);
            v148 = (v124 >> 0x20) as u32;
            v147 = v124 as u32;
            v20 = v34;
            __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&mut v24,&mut v20,v49,v62,a5,v22,a4,a6);
            if v24 == 0xffffffffffffffff {
              v7._0_16_ = *a1;
              v136._0_16_ = a1[1];
              __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,v7);
              v10._8_4_ = v139;
              v10._0_8_ = v20;
              v10._12_4_ = v140;
              v12._1_7_ = v142;
              v12[0] = v141;
              v12._9_7_ = v144;
              v12[8] = v143;
              v9._4_4_ = v146;
              v9._0_4_ = v145;
              v9._12_4_ = v148;
              v9._8_4_ = v147;
              /* kuna: unstructured goto to label_10093c780 */ panic!("kuna: unstructured goto to label_10093c780");
            }
            if v24 == 2 {
              v13._0_16_ = *a1;
              v16._0_16_ = a1[1];
              v126 = SUB164(v13._0_16_,0xc);
              v125 = SUB164(v13._0_16_,8);
              v24 = SUB168(v13._0_16_,0);
              v130 = SUB167(v16._0_16_,9);
              v129 = SUB161(v16._0_16_,8);
              v128 = SUB167(v16._0_16_,1);
              v127 = SUB161(v16._0_16_,0);
              __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,&mut v24);
              v10._8_4_ = v139;
              v10._0_8_ = v20;
              v10._12_4_ = v140;
              v12._1_7_ = v142;
              v12[0] = v141;
              v12._9_7_ = v144;
              v12[8] = v143;
              v9._4_4_ = v146;
              v9._0_4_ = v145;
              v9._12_4_ = v148;
              v9._8_4_ = v147;
              /* kuna: unstructured goto to label_10093c780 */ panic!("kuna: unstructured goto to label_10093c780");
            }
            v55 = CONCAT44(v126,v125);
            v70 = CONCAT71(v128,v127);
            v69 = CONCAT71(v130,v129);
          }
          v39 = v24;
          v54 = CONCAT71(v133,v132);
          v60 = v54 + v55;
          v57 = 2;
          if !CARRY8(v54,v55) {
            v57 = 0;
          }
          if v24 == 0 {
            if !CARRY8(v54,v55) {
              /* kuna: unstructured goto to label_10093bf94 */ panic!("kuna: unstructured goto to label_10093bf94");
            }
            v7._0_16_ = *a1;
            v136._0_16_ = a1[1];
            __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,v7);
            v56 = v139 & 0xff;
            v131 = CONCAT44(v146,v145);
            v14._8_4_ = v147;
            v14._0_8_ = v131;
            v14._12_4_ = v148;
            v133 = SUB167(v14._0_16_,9);
            v132 = v147 as u8;
            v41 = v139 & 0xff;
            v24 = v20;
            v125 = v139;
            v126 = v140;
            v127 = v141;
            v128 = v142;
            v129 = v143;
            v130 = v144;
// label_10093bf7c:
            v20 = v24;
            v139 = v125;
            v140 = v126;
            v141 = v127;
            v142 = v128;
            v143 = v129;
            v144 = v130;
            if v70 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
              v56 = v41;
            }
            /* kuna: unstructured goto to label_10093c564 */ panic!("kuna: unstructured goto to label_10093c564");
          }
          v57 = 1;
// label_10093bf94:
          if v40 != 2 {
            if (v68 != 0 || (v54 < v71)) {
// label_10093c35c:
              if v131 != 0 {
                v51 = v131 << 6;
                v59 = (v69 + 0x28) as *mut u32;
                v60 = v54;
                loop {
                  v57 = *(&mut v59[2] as *mut u64);
                  if v57 == 2 {
                    break;
                  }
                  v61 = *(&mut v59[4] as *mut u64);
                  v13._0_16_ = *(&mut v59[-10] as *mut [u8; 16]);
                  v16._0_16_ = *(&mut v59[-6] as *mut [u8; 16]);
                  v146 = ((*(&mut v59[-2] as *mut u64) as u64) >> 0x20) as u32;
                  v145 = *(&mut v59[-2] as *mut u64) as u32;
                  v140 = SUB164(v13._0_16_,0xc);
                  v139 = SUB164(v13._0_16_,8);
                  v20 = SUB168(v13._0_16_,0);
                  v144 = SUB167(v16._0_16_,9);
                  v143 = SUB161(v16._0_16_,8);
                  v142 = SUB167(v16._0_16_,1);
                  v141 = SUB161(v16._0_16_,0);
                  v147 = *v59;
                  v148._1_3_ = (v59[1] >> 8) as [u8; 3];
                  v148._0_1_ = ((*((v59 as i64 + 1) as *mut u32) as u32) >> 0x18) as u8;
                  if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v26,&mut v20,v57,v61) & 1 != 0 {
                    /* kuna: unstructured goto to label_10093c16c */ panic!("kuna: unstructured goto to label_10093c16c");
                  }
                  if (v57 & 1 == 0 && (v32 = CARRY8(v61,v60), v60 = v61 + v60, v32)) {
                    /* kuna: unstructured goto to label_10093c3f4 */ panic!("kuna: unstructured goto to label_10093c3f4");
                  }
                  v59 = &mut v59[0x10];
                  v51 -= 0x40;
                  if !(v51 != 0) {
                    break;
                  }
                }
              }
              /* kuna: unstructured goto to label_10093c474 */ panic!("kuna: unstructured goto to label_10093c474");
            }
            if v57 != v64 { // branch-flip
              v1 = v57 as u8 - v64 as u8;
// label_10093c358:
              if 0x1 <= v1 {
                /* kuna: unstructured goto to label_10093c35c */ panic!("kuna: unstructured goto to label_10093c35c");
              }
            }
            else if v64 == 0 {
              v1 = v72 < v60;
              if v60 < v72 {
                v1 = 0xff;
              }
              /* kuna: unstructured goto to label_10093c358 */ panic!("kuna: unstructured goto to label_10093c358");
            }
            v20 = 0;
            v140 = (v71 >> 0x20) as u32;
            v139 = v71 as u32;
            v142 = 0;
            v141 = b'\0';
            v144 = v133;
            v143 = v132;
            v28._8_8_ = v118;
            v28._0_8_ = v26;
            v138._0_8_ = v119;
            v26 = 0;
            v118 = 8;
            v119 = 0;
            v7._8_8_ = v120;
            v7._0_8_ = v29;
            v136._0_8_ = v121;
            v29 = 0;
            v120 = 8;
            v121 = 0;
            __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceB1l_ECs8hsSsqM5tuH_9delta_app(&mut v23,&mut v20,v63,v66,v28,v7,a4,a5);
            v40 = v55 + v67;
            v68 = v57;
            v71 = v60;
            if (v39 == 0 && v65 == 0 && (CARRY8(v55,v67))) {
              v7._0_16_ = *a1;
              v136._0_16_ = a1[1];
              __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,v7);
              v56 = v139 & 0xff;
              v131 = CONCAT44(v146,v145);
              v15._8_4_ = v147;
              v15._0_8_ = v131;
              v15._12_4_ = v148;
              v133 = SUB167(v15._0_16_,9);
              v132 = v147 as u8;
              v41 = v56;
              v24 = v20;
              v125 = v139;
              v126 = v140;
              v127 = v141;
              v128 = v142;
              v129 = v143;
              v130 = v144;
              /* kuna: unstructured goto to label_10093bf7c */ panic!("kuna: unstructured goto to label_10093bf7c");
            }
            v63 = 2;
            if v67 <= v40 {
              v63 = 0;
            }
            if v39 != 0 || v65 != 0 {
              v63 = 1;
            }
            v65 = v63;
            v66 = v40;
            v67 = v40;
            if v70 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
            }
            /* kuna: unstructured goto to label_10093c570 */ panic!("kuna: unstructured goto to label_10093c570");
          }
          if v131 != 0 {
            v51 = v131 << 6;
            v58 = (v69 + 0x28) as *mut u8;
            v60 = v54;
            loop {
              v57 = *(&mut v58[8] as *mut u64);
              if v57 == 2 {
                break;
              }
              v6 = *v58;
              v61 = *(&mut v58[0x10] as *mut u64);
              v7._0_16_ = *(&mut v58[-0x28] as *mut [u8; 16]);
              v136._0_16_ = *(&mut v58[-0x18] as *mut [u8; 16]);
              v137 = *(&mut v58[-8] as *mut u64);
              v134 = *(&mut v58[1] as *mut u32);
              v135 = ((*(&mut v58[4] as *mut u32) as u32) >> 8) as [u8; 3];
              if a6 & 1 != 0 { // branch-flip
// label_10093c00c:
                v140 = SUB164(v7._0_16_,0xc);
                v139 = SUB164(v7._0_16_,8);
                v20 = SUB168(v7._0_16_,0);
                v144 = SUB167(v136._0_16_,9);
                v143 = SUB161(v136._0_16_,8);
                v142 = SUB167(v136._0_16_,1);
                v141 = SUB161(v136._0_16_,0);
                v146 = ((v137 as u64) >> 0x20) as u32;
                v145 = v137 as u32;
                v147._1_3_ = v134 as [u8; 3];
                v147 = CONCAT31(v147._1_3_,v6);
                v148 = CONCAT31(v135,v134._3_1_);
                if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v26,&mut v20,v57,v61) & 1 != 0 {
                  /* kuna: unstructured goto to label_10093c16c */ panic!("kuna: unstructured goto to label_10093c16c");
                }
                if v57 & 1 == 0 {
                  /* kuna: unstructured goto to label_10093bfb0 */ panic!("kuna: unstructured goto to label_10093bfb0");
                }
              }
              else {
                if v6 & 1 != 0 {
                  v13._0_16_ = *(&mut v58[-0x28] as *mut [u8; 16]);
                  v16._0_16_ = *(&mut v58[-0x18] as *mut [u8; 16]);
                  v146 = ((*(&mut v58[-8] as *mut u64) as u64) >> 0x20) as u32;
                  v145 = *(&mut v58[-8] as *mut u64) as u32;
                  v140 = SUB164(v13._0_16_,0xc);
                  v139 = SUB164(v13._0_16_,8);
                  v20 = SUB168(v13._0_16_,0);
                  v144 = SUB167(v16._0_16_,9);
                  v143 = SUB161(v16._0_16_,8);
                  v142 = SUB167(v16._0_16_,1);
                  v141 = SUB161(v16._0_16_,0);
                  v148._1_3_ = ((*(&mut v58[4] as *mut u32) as u32) >> 8) as [u8; 3];
                  v148._0_1_ = ((*(&mut v58[1] as *mut u32) as u32) >> 0x18) as u8;
                  v147._1_3_ = *(&mut v58[1] as *mut u32) as [u8; 3];
                  v147 = CONCAT31(v147._1_3_,1);
                  if __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection13validate_baseNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1g_ECs8hsSsqM5tuH_9delta_app(&mut v20,a5,a4) == 0 {
                    /* kuna: unstructured goto to label_10093c00c */ panic!("kuna: unstructured goto to label_10093c00c");
                  }
                }
                v5 = v80;
                if v57 & 1 != 0 {
                  /* kuna: unstructured goto to label_10093c16c */ panic!("kuna: unstructured goto to label_10093c16c");
                }
                v140 = SUB164(v7._0_16_,0xc);
                v139 = SUB164(v7._0_16_,8);
                v20 = SUB168(v7._0_16_,0);
                v144 = SUB167(v136._0_16_,9);
                v143 = SUB161(v136._0_16_,8);
                v142 = SUB167(v136._0_16_,1);
                v141 = SUB161(v136._0_16_,0);
                v146 = ((v137 as u64) >> 0x20) as u32;
                v145 = v137 as u32;
                v147._1_3_ = v134 as [u8; 3];
                v147 = CONCAT31(v147._1_3_,v6);
                v148 = CONCAT31(v135,v134._3_1_);
                v36 = __RINvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_15CapturedContent14capture_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&mut v27,a5,&mut v20,v61,v60);
                if v36 != 0 {
                  v28._0_8_ = v36;
                  v13._0_16_ = *a1;
                  v16._0_16_ = a1[1];
                  v140 = SUB164(v13._0_16_,0xc);
                  v139 = SUB164(v13._0_16_,8);
                  v20 = SUB168(v13._0_16_,0);
                  v144 = SUB167(v16._0_16_,9);
                  v143 = SUB161(v16._0_16_,8);
                  v142 = SUB167(v16._0_16_,1);
                  v141 = SUB161(v16._0_16_,0);
                  __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v24,&mut v20);
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28);
                  /* kuna: unstructured goto to label_10093c1b4 */ panic!("kuna: unstructured goto to label_10093c1b4");
                }
                v13._0_16_ = *a1;
                v16._0_16_ = a1[1];
                v142 = SUB167(v13._0_16_,9);
                v141 = SUB161(v13._0_16_,8);
                v140 = SUB164(v13._0_16_,4);
                v139 = SUB164(v13._0_16_,0);
                v146 = SUB164(v16._0_16_,0xc);
                v145 = SUB164(v16._0_16_,8);
                v144 = SUB167(v16._0_16_,1);
                v143 = SUB161(v16._0_16_,0);
                v147 &= 0xffffff00;
                v20 = v5;
                if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v26,&mut v20,0,v61) != 0 {
                  /* kuna: unstructured goto to label_10093c16c */ panic!("kuna: unstructured goto to label_10093c16c");
                }
// label_10093bfb0:
                v32 = CARRY8(v61,v60);
                v60 = v61 + v60;
                if v32 {
                  /* kuna: unstructured goto to label_10093c3f4 */ panic!("kuna: unstructured goto to label_10093c3f4");
                }
              }
              v58 = &mut v58[0x40];
              v51 -= 0x40;
              if !(v51 != 0) {
                break;
              }
            }
          }
// label_10093c474:
          if v70 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
          }
          v60 = v121;
          if v121 == v29 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v29);
          }
          v3 = (v120 + v60 * 0x20) as *mut u64;
          *v3 = v39;
          v3[1] = v55;
          v3[2] = v54;
          *(&mut v3[3] as *mut bool) = v40 == 2;
          v121 = v60 + 1;
          v40 = v55 + v67;
          if (v39 == 0 && v65 == 0 && (CARRY8(v55,v67))) {
            v7._0_16_ = *a1;
            v136._0_16_ = a1[1];
            __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,v7);
            v56 = v139 & 0xff;
            v126 = v140;
            v131 = CONCAT44(v146,v145);
            v133 = (CONCAT44(v148,v147) >> 8) as [u8; 7];
            v132 = v147 as u8;
            v24 = v20;
            v125 = v139;
            v130 = v144;
            v129 = v143;
            v128 = v142;
            v127 = v141;
            /* kuna: unstructured goto to label_10093c564 */ panic!("kuna: unstructured goto to label_10093c564");
          }
          v51 = 2;
          if v67 <= v40 {
            v51 = 0;
          }
          if v39 != 0 || v65 != 0 {
            v51 = 1;
          }
          v65 = v51;
          v67 = v40;
          if v39 & 1 == 0 {
            /* kuna: unstructured goto to label_10093c574 */ panic!("kuna: unstructured goto to label_10093c574");
          }
          /* kuna: unstructured goto to label_10093bce8 */ panic!("kuna: unstructured goto to label_10093bce8");
        }
// label_10093bce8:
        v43 = &mut v43[8];
        if !(v43 != v2) {
          break;
        }
      }
    }
    else {
      v63 = 0;
    }
    if v35 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v35 << 6,8);
    }
// label_10093b910:
    v20 = v68;
    v140 = (v71 >> 0x20) as u32;
    v139 = v71 as u32;
    v142 = (v64 >> 8) as [u8; 7];
    v144 = (v72 >> 8) as [u8; 7];
    v143 = v72 as u8;
    v10._8_8_ = v118;
    v10._0_8_ = v26;
    v12._0_8_ = v119;
    v126 = ((v120 as u64) >> 0x20) as u32;
    v125 = v120 as u32;
    v24 = v29;
    v128 = (v121 >> 8) as [u8; 7];
    v127 = v121 as u8;
    v141 = v64 as u8;
    __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceB1l_ECs8hsSsqM5tuH_9delta_app(&mut v23,&mut v20,v63,v66,v10,&mut v24,a4,a5);
  }
// label_10093c16c:
  v13._0_16_ = *a1;
  v16._0_16_ = a1[1];
  v140 = SUB164(v13._0_16_,0xc);
  v139 = SUB164(v13._0_16_,8);
  v20 = SUB168(v13._0_16_,0);
  v144 = SUB167(v16._0_16_,9);
  v143 = SUB161(v16._0_16_,8);
  v142 = SUB167(v16._0_16_,1);
  v141 = SUB161(v16._0_16_,0);
  __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v24,&mut v20);
  /* kuna: unstructured goto to label_10093c1b4 */ panic!("kuna: unstructured goto to label_10093c1b4");
// label_10093c3f4:
  v28._0_16_ = *a1;
  v138._0_16_ = a1[1];
  __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,v28);
  v131 = CONCAT44(v146,v145);
  v133 = (CONCAT44(v148,v147) >> 8) as [u8; 7];
  v24 = v20;
  v125 = v139;
  v126 = v140;
  v127 = v141;
  v128 = v142;
  v129 = v143;
  v130 = v144;
  v132 = v147 as u8;
// label_10093c1b4:
  if v70 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
  }
  v56 = v125 & 0xff;
// label_10093c564:
  if v56 != 2 {
    v10._12_4_ = v126;
    v10._8_4_ = v125;
    v12._1_7_ = v128;
    v12[0] = v127;
    v12._9_7_ = v130;
    v12[8] = v129;
    v10._0_8_ = v24;
    v9[8] = v132;
    v9._0_8_ = v131;
    v9._9_7_ = v133;
    /* kuna: unstructured goto to label_10093c780 */ panic!("kuna: unstructured goto to label_10093c780");
  }
// label_10093c570:
  if v39 & 1 != 0 {
    /* kuna: unstructured goto to label_10093bce8 */ panic!("kuna: unstructured goto to label_10093bce8");
  }
// label_10093c574:
  v32 = CARRY8(v55,v34);
  v34 = v55 + v34;
  if v32 {
    v13._0_16_ = *a1;
    v16._0_16_ = a1[1];
    v126 = SUB164(v13._0_16_,0xc);
    v125 = SUB164(v13._0_16_,8);
    v24 = SUB168(v13._0_16_,0);
    v130 = SUB167(v16._0_16_,9);
    v129 = SUB161(v16._0_16_,8);
    v128 = SUB167(v16._0_16_,1);
    v127 = SUB161(v16._0_16_,0);
    __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&mut v20,&mut v24);
    v11._3_4_ = v140;
    v11._0_3_ = v139._1_3_;
    v11[7] = v141;
    v11._8_7_ = v142;
    v11[0xf] = v143;
    *v38 = v11._0_16_;
    *(v38[1] as *mut u64) = CONCAT17(v145 as u8,v144);
    *(&mut v38[1][8] as *mut u64) = CONCAT17(v147 as u8,CONCAT43(v146,v145._1_3_));
    *(&mut v38[1][0xf] as *mut u64) = CONCAT44(v148,v147);
    v10[8] = v139 as u8;
    v10._0_8_ = v20;
    /* kuna: unstructured goto to label_10093c780 */ panic!("kuna: unstructured goto to label_10093c780");
  }
  v62 -= v55;
  if v49 == 0 && v62 == 0 {
    /* kuna: unstructured goto to label_10093bce8 */ panic!("kuna: unstructured goto to label_10093bce8");
  }
  /* kuna: unstructured goto to label_10093bde8 */ panic!("kuna: unstructured goto to label_10093bde8");
}