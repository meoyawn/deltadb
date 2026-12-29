// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10044b8b8; symbol: __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView25create_worktree_file_item

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView25create_worktree_file_item(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut [u8; 16], mut a6: *mut [u8; 16]) // return-dupe x2
{
  let mut v1: u32; // stack - 0x7e00 | w20 | w28
  let mut v2: u32; // w21
  let mut v3: u32; // stack - 0x3e70 | stack - 0x3f50 | stack - 0x7c80 | w19 | w22
  let mut v4: u32; // stack - 0x3f4c | w21 | w24
  let mut v5: u8; // stack - 0x3ec7 | stack - 0x3ec8 | stack - 0x7dc4 | stack - 0x7e88 | w8 | w9
  let mut v6: u8; // stack - 0x3ec7 | w21 | w9
  let mut v7: u8; // stack - 0x3ec8 | w22 | w8 | w9
  let mut v8: u8; // stack - 0x3de0 | w23
  let mut v9: [u8; 16]; // q1 | stack - 0x7c58 | stack - 0x7c60
  let mut v10: [u8; 16]; // q0 | stack - 0x7c48 | stack - 0x7c50
  let mut v11: [u8; 16]; // q1 | stack - 0x3e6c | stack - 0x3e70
  let mut v12: [u8; 16]; // q1 | stack - 0x3e6c | stack - 0x3e70
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x140 | stack - 0x3e6c | stack - 0x3e70 | stack - 0x7d30
  let mut v14: [u8; 16]; // q2
  let mut v15: [u8; 16]; // q2
  let mut v16: [u8; 16]; // q0 | stack - 0x3f4f | stack - 0x7c80 | stack - 0x7da0 | x1:x0
  let mut v17: [u8; 16]; // stack - 0x3f4f
  let mut v18: [u8; 16]; // stack - 0x3f4f
  let mut v19: u64; // stack - 0x7d78 | x23
  let mut v20: u32; // stack - 0x3e70 | w22
  let mut v21: [u8; 8]; // d0 | q0 | ram 0x1073977f0 | stack - 0x3e70 | stack - 0x3f50 | stack - 0x7da0 | w19 | w21 | w8
  let mut v22: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x107397800 | ram 0x107397810 | stack - 0x7c80 | stack - 0x7da0 | w22 | x8
  let mut v23: *mut [u8; 16]; // q0 | q1 | stack - 0x3e68 | stack - 0x3e70 | stack - 0x7e20 | x1 | x19 | x20 | x22 | x27 | x8 | x9
  let mut v24: [u8; 32]; // stack - 0x7dc0
  let mut v25: u64; // d0 | stack - 0x3f50 | stack - 0x7d50
  let mut v26: [u8; 32]; // stack - 0x7ca0
  let mut v27: *mut [u8; 16]; // d1 | d8 | stack - 0x3e90
  let mut v28: *mut u64; // stack - 0x3eb0 | x0
  let mut v29: i64; // stack - 0x3e70 | stack - 0x3eb8 | stack - 0x7e78 | x25
  let mut v30: *mut [u8; 16]; // stack - 0x3ee8 | stack - 0x7c38 | x27 | x8
  let mut v31: *mut i64; // stack - 0x3ee0 | stack - 0x7c30 | stack - 0x7e38 | x19 | x8 | x9
  let mut v32: *mut u64; // stack - 0x3ed8 | stack - 0x7c28 | x10 | x24 | x8
  let mut v33: *mut i64; // stack - 0x3ed0 | stack - 0x7c20 | stack - 0x7e00 | x11 | x26 | x8
  let mut v34: [u8; 16]; // q0 | stack - 0x7d70
  let mut v35: [u8; 16]; // q0 | stack - 0x3e70 | stack - 0x7c80 | stack - 0x7da0
  let mut v36: *mut [u8; 16]; // d0 | q0 | q1 | q2 | stack - 0x128 | stack - 0x3e58 | stack - 0x7e10 | x0 | x10 | x11 | x21 | x8
  let mut v37: [u8; 16]; // q0 | stack - 0x3e70 | stack - 0x7ce8
  let mut v38: u64; // d0 | stack - 0x98
  let mut v39: [u8; 32]; // stack - 0x3d58
  let mut v40: [u8; 15336]; // stack - 0x3d38
  let mut v41: [u8; 16]; // stack - 0x7cc0
  let mut v42: i64; // d0 | stack - 0x7cd0
  let mut v43: *mut [u8; 16]; // stack - 0x7d80 | x0 | x20 | x8
  let mut v44: [u8; 16]; // d0 | q0 | stack - 0xd0
  let mut v45: u64; // d0 | stack - 0xb0
  let mut v46: i64; // d1 | q0 | stack - 0x3e48 | stack - 0x7de0 | tmp_ldxn | x1 | x10 | x11 | x12 | x22 | x8 | x9
  let mut v47: i64; // q1 | stack - 0x3e40 | stack - 0x7dd8 | tmp_ldxn | x2 | x8
  let mut v48: *mut [u8; 16]; // stack - 0x3e58 | stack - 0x3e70 | stack - 0x7e40 | x0 | x21
  let mut v49: *mut u64; // stack - 0x3f40 | stack - 0x7c70 | x0
  let mut v50: *mut u32; // stack - 0x7c70 | x0
  let mut v51: u32; // stack - 0x7e44 | w1
  let mut v52: u64; // d1 | x10 | x11 | x8 | x9
  let mut v53: *mut i64; // stack - 0x3f30 | x8
  let mut v54: u64; // stack - 0x3e70 | x1 | x10 | x8
  let mut v55: *mut u64; // d0 | stack - 0x3e38 | stack - 0x3ed8 | stack - 0x3f28 | stack - 0x3f30 | stack - 0x7c28 | stack - 0x7df0 | x0 | x24 | x9
  let mut v56: *mut i64; // stack - 0x3f20 | x10
  let mut v57: *mut [u8; 16]; // stack - 0x3e58 | stack - 0x7e10 | x10 | x11 | x8
  let mut v58: *mut [u8; 16]; // stack - 0x3e28 | stack - 0x3e70 | stack - 0x3f20 | stack - 0x7c80 | stack - 0x7d80 | stack - 0x7e88 | x20 | x8
  let mut v59: *mut [u8; 16]; // x22
  let mut v60: *mut u64; // stack - 0x3e38 | stack - 0x3ed8 | stack - 0x3f30 | stack - 0x7c28 | x0 | x24
  let mut v61: i64; // stack - 0x3e70 | stack - 0x3eb8 | stack - 0x7e78 | tmp_ldxn | x25 | x8 | x9
  let mut v62: *mut i64; // stack - 0x3ed0 | stack - 0x7c20 | stack - 0x7e00 | x26
  let mut v63: *mut i64; // stack - 0x3ed0 | stack - 0x7c20 | stack - 0x7e00 | x26
  let mut v64: *mut [u8; 16]; // stack - 0x3e68 | stack - 0x3ee8 | stack - 0x7c38 | stack - 0x7e20 | stack - 0x7e28 | x1 | x20 | x22 | x27 | x28 | x6 | x9
  let mut v65: *mut [u8; 16]; // d8 | q0 | stack - 0x3e30 | stack - 0x3e68 | stack - 0x3e90 | stack - 0x3ee8 | stack - 0x3f28 | stack - 0x7c38 | stack - 0x7de8 | stack - 0x7e20 | stack - 0x7e28 | x1 | x20 | x22 | x27 | x28 | x6 | x9
  let mut v66: *mut [u8; 16]; // stack - 0x3e60 | stack - 0x7e28 | stack - 0x7e70 | x1 | x27 | x28 | x6
  let mut v67: *mut [u8; 16]; // stack - 0x3e60 | stack - 0x7e28 | stack - 0x7e70 | x1 | x27 | x28 | x6
  let mut v68: u64; // q1
  let mut v69: u64; // q0 | stack - 0x7e90 | tmp_ldxn | x8
  let mut v70: *mut [u8; 16]; // stack - 0x7c80 | stack - 0x7e88 | x20
  let mut v71: *mut [u8; 16]; // stack - 0x7df8 | stack - 0x7e80 | x19 | x5 | x8 | x9
  let mut v72: *mut [u8; 16]; // stack - 0x7e70 | x1 | x28 | x8
  let mut v73: u64; // stack - 0x7e68 | x1 | x8
  let mut v74: u64; // stack - 0x7e60 | x0 | x9
  let mut v75: u64; // stack - 0x7e58 | x0 | x9
  let mut v76: u64; // stack - 0x7e50 | x1 | x8
  let mut v77: u32; // stack - 0x7e44 | w1 | w8
  let mut v78: *mut [u8; 16]; // stack - 0x7e40 | x0 | x19 | x21
  let mut v79: *mut i64; // stack - 0x3ee0 | stack - 0x7c30 | stack - 0x7e38 | stack - 0x7e84 | w8 | x19 | x8 | x9
  let mut v80: *mut [u8; 16]; // stack - 0x7e30 | x11 | x14 | x8
  let mut v81: *mut [u8; 16]; // stack - 0x7e28 | x27 | x28 | x6 | x9
  let mut v82: *mut [u8; 16]; // stack - 0x3e68 | stack - 0x7e20 | x0 | x1 | x20 | x22 | x23 | x27 | x9
  let mut v83: *mut [u8; 16]; // stack - 0x3e50 | stack - 0x7e18 | x10 | x12 | x19 | x8
  let mut v84: *mut [u8; 16]; // stack - 0x3e58 | stack - 0x7e10 | x0 | x10 | x11 | x8
  let mut v85: *mut i64; // stack - 0x7e08 | x8
  let mut v86: *mut i64; // stack - 0x3ed0 | stack - 0x7c20 | stack - 0x7e00 | w8 | x26
  let mut v87: [u8; 16]; // q1 | ram 0x10956fca0 | stack - 0x3e38 | stack - 0x7df0 | x9
  let mut v88: [u8; 16]; // q0 | q1 | ram 0x10956fc90 | stack - 0x3e40 | stack - 0x3e48 | stack - 0x7dd8 | stack - 0x7de0 | x20
  let mut v89: [u8; 16]; // d1 | q1 | stack - 0x3e58 | stack - 0x3e60 | stack - 0x7c68 | stack - 0x7c70 | stack - 0x7d90
  let mut v90: u64; // stack - 0x7d78 | x1 | x23
  let mut v91: [u8; 16]; // q1 | stack - 0x7d60
  let mut v92: u64; // q0 | stack - 0x3f48 | stack - 0x7d48
  let mut v93: u64; // d1 | stack - 0x3f40 | stack - 0x7d40
  let mut v94: u64; // q1 | stack - 0x3f38 | stack - 0x7d38
  let mut v95: [u8; 16]; // q1 | stack - 0x7d30
  let mut v96: [u8; 16]; // q0 | stack - 0x130 | stack - 0x7d20
  let mut v97: *mut [u8; 16]; // d0 | stack - 0x7d10
  let mut v98: u64; // q0 | stack - 0x118 | stack - 0x7d08
  let mut v99: u64; // d1 | stack - 0x110 | stack - 0x7d00
  let mut v100: u64; // q1 | stack - 0x7cf8
  let mut v101: u64; // stack - 0x7cf0 | x12 | x8
  let mut v102: *mut [u8; 16]; // stack - 0x7cd8 | x8
  let mut v103: i64; // q0 | stack - 0x7cc8
  let mut v104: i64; // d0 | stack - 0x7cb0
  let mut v105: i64; // q0 | stack - 0x7ca8
  let mut v106: [u8; 16]; // d0 | d1 | q0 | q1 | q2 | stack - 0x3e40 | stack - 0x3e48 | stack - 0x7c70 | stack - 0x7d90 | x8
  let mut v107: u64; // d0 | stack - 0x7c60
  let mut v108: u64; // q0 | stack - 0x7c58
  let mut v109: u64; // d1 | stack - 0x7c50
  let mut v110: u64; // q1 | stack - 0x7c48
  let mut v111: u64; // d0 | stack - 0x7c40 | x8
  let mut v112: *mut [u8; 16]; // q0 | stack - 0x3ee8 | stack - 0x7c38 | x27
  let mut v113: *mut i64; // d1 | stack - 0x3ee0 | stack - 0x7c30 | stack - 0x7e38 | x19 | x8 | x9
  let mut v114: *mut u64; // q1 | stack - 0x3ed8 | stack - 0x7c28 | x24
  let mut v115: *mut i64; // stack - 0x3ed0 | stack - 0x7c20 | stack - 0x7e00 | x26 | x8
  let mut v116: u64; // stack - 0x7070
  let mut v117: u64; // q0 | stack - 0x3f48 | stack - 0x7d48 | x0
  let mut v118: [u8; 16]; // d1 | q1 | stack - 0x118 | stack - 0x3f38 | stack - 0x3f40 | stack - 0x7d38 | stack - 0x7d40 | stack - 0x7d90 | x8
  let mut v119: [u8; 16]; // d0 | q0 | q1 | stack - 0x3f30 | stack - 0x7d30
  let mut v120: [u8; 16]; // q0 | stack - 0x3f20 | stack - 0x7d20 | x8
  let mut v121: *mut [u8; 16]; // d0 | stack - 0x3f10 | stack - 0x7d10
  let mut v122: u64; // q0 | stack - 0x3f08 | stack - 0x7d08
  let mut v123: u64; // d1 | stack - 0x3f00 | stack - 0x7d00
  let mut v124: u64; // q1 | stack - 0x3ef8 | stack - 0x7cf8
  let mut v125: u64; // stack - 0x3ef0 | stack - 0x7cf0 | x8
  let mut v126: u8; // stack - 0x3ec7 | stack - 0x3ec8 | stack - 0x7dc4 | stack - 0x7e88 | w8 | w9
  let mut v127: u8; // stack - 0x3ec7 | stack - 0x3ec8 | stack - 0x7dc4 | stack - 0x7e88 | w21 | w8 | w9
  let mut v128: i64; // stack - 0x3ea8 | x0
  let mut v129: i64; // q1 | stack - 0x3e88 | x0
  let mut v130: [u8; 16]; // q2 | stack - 0x3e40 | stack - 0x3e80
  let mut v131: u32; // stack - 0x3e6c | w24
  let mut v132: *mut [u8; 16]; // d0 | d1 | d2 | stack - 0x130 | stack - 0x3e60 | stack - 0x7cd8 | x0 | x13 | x19 | x28 | x8
  let mut v133: *mut [u8; 16]; // d0 | d1 | d3 | stack - 0x120 | stack - 0x3e50 | stack - 0x3e90 | stack - 0x7e18 | x10 | x11 | x12 | x8
  let mut v134: i64; // d1 | q0 | q1 | q3 | stack - 0x118 | stack - 0x3e48 | stack - 0x3e88 | stack - 0x7c70 | stack - 0x7c78 | stack - 0x7d90 | stack - 0x7de0 | x8
  let mut v135: i64; // d4 | q1 | stack - 0x110 | stack - 0x3e40 | stack - 0x7c68 | stack - 0x7d88 | stack - 0x7dd8 | x10 | x8
  let mut v136: *mut u64; // d0 | q4 | stack - 0x3e38 | stack - 0x3ed8 | stack - 0x3f30 | stack - 0x7c28 | stack - 0x7df0 | x0 | x24
  let mut v137: *mut [u8; 16]; // d0 | q0 | stack - 0x3e30 | stack - 0x3e68 | stack - 0x3ee8 | stack - 0x3f28 | stack - 0x7c38 | stack - 0x7de8 | stack - 0x7e20 | stack - 0x7e28 | x1 | x20 | x22 | x27 | x28 | x6 | x9
  let mut v138: *mut [u8; 16]; // q0 | stack - 0x3e28 | stack - 0x3e70 | stack - 0x3f20 | stack - 0x7c80 | stack - 0x7d80 | stack - 0x7e88 | x10 | x20 | x8 | x9
  let mut v139: i64; // d0 | d2 | stack - 0x3e20 | stack - 0xd0
  let mut v140: i64; // q0 | q2 | stack - 0x3e18 | stack - 0xc8
  let mut v141: i64; // d3 | stack - 0x3e10 | stack - 0xc0 | x8
  let mut v142: u64; // d0 | q3 | stack - 0x3e08 | stack - 0xb0
  let mut v143: i64; // d4 | q0 | stack - 0x3e00 | stack - 0xa8
  let mut v144: i64; // q4 | stack - 0x3df8 | stack - 0xa0 | x9
  let mut v145: [u8; 16]; // d1 | q0 | q1 | stack - 0x3df0 | stack - 0x7ca8 | stack - 0x7cb0
  let mut v146: u8; // stack - 0x3de0 | w23
  let mut v147: [u8; 7]; // stack - 0x3ddf
  let mut v148: i64; // q2 | stack - 0x3dd8
  let mut v149: i64; // d3 | q0 | stack - 0x3dd0 | stack - 0x3f48
  let mut v150: i64; // d1 | q3 | stack - 0x3dc8 | stack - 0x3f40
  let mut v151: i64; // d4 | q1 | stack - 0x3dc0 | stack - 0x3f38
  let mut v152: i64; // d0 | q4 | stack - 0x3db8 | stack - 0x3f30
  let mut v153: i64; // d0 | q0 | stack - 0x3db0 | stack - 0x3f28
  let mut v154: i64; // q0 | stack - 0x3da8 | stack - 0x3f20 | x8
  let mut v155: i64; // d1 | stack - 0x3da0
  let mut v156: i64; // q1 | stack - 0x3d98
  let mut v157: i64; // d0 | d2 | stack - 0x3d90
  let mut v158: i64; // q0 | q2 | stack - 0x3d88
  let mut v159: i64; // d0 | d3 | stack - 0x3d80
  let mut v160: i64; // q0 | q3 | stack - 0x3d78
  let mut v161: i64; // d1 | stack - 0x3d70
  let mut v162: i64; // q1 | stack - 0x3d68
  let mut v163: i64; // stack - 0x3d60 | x8
  let mut v164: u32; // stack - 0x150
  let mut v165: *mut [u8; 16]; // d0 | stack - 0x130 | stack - 0x3e60 | x8
  let mut v166: *mut [u8; 16]; // d0 | q0 | stack - 0x128
  let mut v167: *mut [u8; 16]; // d0 | q0 | stack - 0x120 | stack - 0x7d10
  let mut v168: [u8; 16]; // d1 | q0 | q1 | stack - 0x110 | stack - 0x118 | stack - 0x7d00 | stack - 0x7d08 | x8
  let mut v169: u64; // q1 | stack - 0x108 | stack - 0x7cf8
  let mut v170: u64; // stack - 0x100 | stack - 0x7cf0 | x12
  let mut v171: *mut [u8; 16]; // stack - 0x3ee8 | stack - 0xf8 | x8
  let mut v172: *mut i64; // stack - 0x3ee0 | stack - 0xf0 | x9
  let mut v173: *mut u64; // stack - 0x3ed8 | stack - 0xe8 | x10
  let mut v174: *mut i64; // stack - 0x3ed0 | stack - 0xe0 | x11
  let mut v175: i64; // stack - 0xc0 | x8
  let mut v176: i64; // q0 | stack - 0xa8
  let mut v177: i64; // stack - 0xa0 | x8 | x9
  let mut v178: u64; // q0 | stack - 0x90
  let mut v179: u64; // stack - 0x88 | x8
  
  v116 = 0;
  v69 = 0;
  v58 = &mut v20 as *mut [u8; 16];
  v5 = a3[9][0];
  v61 = *(*a6 as *mut i64);
  *((v61 + 0x568) as *mut i64) = *((v61 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6GMvA002GQE_4pane20FileDisplayOverridesECs8hsSsqM5tuH_9delta_app(v21,v61 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v22,v21);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v23,v21);
  v131 = ((v61 as u64) >> 0x20) as u32;
  v20 = SUB84(v61,0);
  if v132 != 0xffffffffffffffff as *mut [u8; 16] {
    v46 = *((v132 as i64 + 8) as *mut i64);
    *((v132 as i64 + 8) as *mut i64) = v46 + -1;
    LORelease();
    if v46 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,0x50,8);
    }
  }
  if *((v61 + 0x148) as *mut i64) != 0 { // branch-flip
    v36 = *((*((v61 + 0x140) as *mut i64) + *((v61 + 0x148) as *mut i64) * 8 + -8) as *mut *mut [u8; 16]);
  }
  else {
    v36 = core::ptr::null_mut__;
  }
  v133 = v22._0_8_ as *mut [u8; 16];
  v134 = v22._8_8_;
  v136 = SUB168(v106._0_16_,8);
  v135 = SUB168(v106._0_16_,0);
  v132 = SUB168(dat_107397830,8);
  v23 = SUB168(dat_107397830,0);
  v20 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v61,&mut v20);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6GMvA002GQE_4pane20FileDisplayOverridesECs8hsSsqM5tuH_9delta_app(v24,v61 + 0x28,v21,a4);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v61);
  v60 = *(*(&mut a2[5][8] as *mut [u8; 16]) as *mut *mut u64);
  v48 = a0; // branch-flip
  v66 = a6;
  if v60[2] != 0 {
// label_10044cc60:
    a6 = v64;
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109570338);
// label_10044cc6c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x98);
  }
  else {
    v60[2] = 0xffffffffffffffff;
    v23 = &mut v60[3] as *mut [u8; 16];
    v138 = v60[0xb] as *mut [u8; 16];
    v133 = &mut a2[6];
    v63 = *(*v133 as *mut *mut i64);
    a4 = &mut a2[5];
    v131 = ((&mut v63[2] as u64) >> 0x20) as u32;
    v20 = SUB84(&mut v63[2],0);
    v87._0_16_ = dat_10956fca0;
    v88._0_16_ = dat_10956fc90;
    v135 = SUB168(dat_10956fc90,8);
    v47 = v135;
    v134 = SUB168(dat_10956fc90,0);
    v46 = v134;
    v137 = SUB168(dat_10956fca0,8);
    v65 = v137;
    v136 = SUB168(dat_10956fca0,0);
    v55 = v136;
    v139 = 0;
    v132 = a4;
    v36 = &mut a2[5][8] as *mut [u8; 16];
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v20);
    if ((v134 != 0 && (v135 != 0)) && (v54 = v135 * 0x21 + 0x29, v54 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134 + v135 * -0x20 + -0x20,v54,8);
    }
    v60[2] = v60[2] + 1;
    v57 = &mut a3[4];
    v58 = *(*v57 as *mut *mut [u8; 16]);
    v62 = v63;
    if *(v58[1] as *mut i64) != 0 {
      /* kuna: unstructured goto to label_10044cc60 */ panic!("kuna: unstructured goto to label_10044cc60");
    }
    *(v58[1] as *mut u64) = 0xffffffffffffffff;
    v80 = (a3[1] as i64 + 8) as *mut [u8; 16];
    v23 = &mut v58[1][8] as *mut [u8; 16];
    v138 = *(&mut v58[5][8] as *mut *mut [u8; 16]);
    v83 = (a3[4] as i64 + 8) as *mut [u8; 16];
    v54 = *(*v83 as *mut i64) + 0x10;
    v132 = (a3[3] as i64 + 8) as *mut [u8; 16];
    v131 = (v54 >> 0x20) as u32;
    v20 = SUB84(v54,0);
    v85 = (a3[3] as i64 + 8) as *mut i64;
    v139 = 0;
    v22._0_16_ = *v80;
    v106._0_16_ = *((a3[2] as i64 + 8) as *mut [u8; 16]);
    v36 = v57;
    v133 = v83;
    v134 = v46;
    v135 = v47;
    v136 = v55;
    v137 = v65;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v20);
    if ((v134 != 0 && (v135 != 0)) && (v46 = v135 * 0x21 + 0x29, v46 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134 + v135 * -0x20 + -0x20,v46,8);
    }
    *(v58[1] as *mut i64) = *(v58[1] as *mut i64) + 1;
    v16._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(*((*a3 as i64 + 8) as *mut i64),*(a3[1] as *mut i64));
    v90 = SUB168(v16._0_16_,8);
    v43 = SUB168(v16._0_16_,0);
    v35._0_16_ = v22._0_16_;
    v89._0_16_ = v106._0_16_;
    v64 = *(&mut a2[4][8] as *mut *mut [u8; 16]);
    if (v64 != core::ptr::null_mut__ && (v52 = *(*v64 as *mut u64), *(*v64 as *mut u64) = v52 + 1, 0xffffffffffffffff <= v52)) {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v79 = *(*a4 as *mut *mut i64);
    v46 = *v79;
    *v79 = v46 + 1;
    if (v46 < 0 || (v52 = *v60, *v60 = v52 + 1, 0xffffffffffffffff <= v52)) {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    v88._8_8_ = v47;
    v88._0_8_ = a3 as u64;
    v46 = *v63;
    *v63 = v46 + 1;
    if v46 < 0 {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25,v24);
    v97 = *(a2[2] as *mut *mut [u8; 16]);
    v98 = *(&mut a2[2][8] as *mut u64);
    v99 = *(a2[3] as *mut u64);
    v100 = *(&mut a2[3][8] as *mut u64);
    v101 = *(a2[4] as *mut u64);
    v95._0_16_ = *a2;
    v96._0_16_ = a2[1];
    v87._8_8_ = v65 as u64;
    v87._0_8_ = a2 as u64;
    *((v61 + 0x568) as *mut i64) = *((v61 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCsjU9zNRQX3kr_7editor66EditorECs8hsSsqM5tuH_9delta_app(v26,v61 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v27,v26);
    v121 = v97;
    v122 = v98;
    v123 = v99;
    v124 = v100;
    v117 = v92;
    v21._0_8_ = v25 as [u8; 8];
    v118._8_8_ = v94;
    v118._0_8_ = v93;
    v120._0_16_ = v96._0_16_;
    v119._0_16_ = v95._0_16_;
    v125 = v101;
    v30 = v64;
    v31 = v79;
    v32 = v60;
    v33 = v63;
    v126 = v5;
    v127 = v5;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v28,v26);
    v3 = v21._0_4_;
    v4 = v21._4_4_;
    v29 = v61;
    v16._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v61 + 0x28,v21._0_4_,v21._4_4_);
    if SUB168(v16._0_16_,0) == 0 {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1a,0x109507858); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v66 = 0x233370eaf40119db as *mut [u8; 16];
    (**((SUB168(v16._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v20);
    if v23 != 0xfeacd800025b2033 as *mut [u8; 16] || CONCAT44(v131,v20) != 0x233370eaf40119db {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1a,0x109507858);
    }
    v6 = *((SUB168(v16._0_16_,0) + 2) as *mut u8);
    v7 = v126;
    if v6 != 2 {
      v7 = v6;
    }
    if (((v30 != core::ptr::null_mut__ && (v52 = *(*v30 as *mut u64), *(*v30 as *mut u64) = v52 + 1, 0xffffffffffffffff <= v52)) || (v46 = *v31, *v31 = v46 + 1, v46 < 0)) || ((v52 = *v32, *v32 = v52 + 1, 0xffffffffffffffff <= v52 || (v46 = *v33, *v33 = v46 + 1, v46 < 0)))) {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    v167 = v97;
    v168._8_8_ = v99;
    v168._0_8_ = v98;
    v169 = v100;
    v166 = SUB168(v96._0_16_,8);
    v165 = SUB168(v96._0_16_,0);
    v13._0_16_ = v95._0_16_;
    v170 = v101;
    v171 = v30;
    v172 = v31;
    v173 = v32;
    v174 = v33;
    v16._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v61 + 0x28,v3,v4);
    if (SUB168(v16._0_16_,0) == 0 || ((**((SUB168(v16._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v20), v23 != 0xfeacd800025b2033 as *mut [u8; 16] || CONCAT44(v131,v20) != 0x233370eaf40119db)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1a,0x109507858);
    }
    v6 = v127;
    __RNvMs0_Cs6GMvA002GQE_4paneNtB5_20FileDisplayOverrides17editor_base_style(v22,SUB168(v16._0_16_,0),v127,v61);
    __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor20new_with_search_mode(&mut v20,v13,v22,v7 & 1,&mut v29);
    __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor31set_show_active_line_background(&mut v20,1,&mut v29);
    if v6 & 1 != 0 {
      v164 = 0x3fc00000;
    }
    memcpy(v22,&mut v20,0x3d30);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v21);
    if v117 != -1 {
      v46 = *((v117 + 8) as *mut i64);
      *((v117 + 8) as *mut i64) = v46 + -1;
      LORelease();
      if v46 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,0x50,8);
      }
    }
    if (v30 != core::ptr::null_mut__ && (v46 = *(*v30 as *mut i64) + -1, *(*v30 as *mut i64) = v46, v46 == 0)) {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client8OpenFileE9drop_slowBH_(&mut v30);
      v46 = *v31;
      *v31 = v46 + -1;
      LORelease();
      if v46 != 1 {
        /* kuna: unstructured goto to label_10044bed8 */ panic!("kuna: unstructured goto to label_10044bed8");
      }
// label_10044bf2c:
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v31);
      v52 = *v32;
      *v32 = v52 - 1;
      if v52 - 1 != 0 {
        /* kuna: unstructured goto to label_10044beec */ panic!("kuna: unstructured goto to label_10044beec");
      }
// label_10044bf4c:
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v32);
      v46 = *v33;
      *v33 = v46 + -1;
      LORelease();
    }
    else {
      v46 = *v31;
      *v31 = v46 + -1;
      LORelease();
      if v46 == 1 {
        /* kuna: unstructured goto to label_10044bf2c */ panic!("kuna: unstructured goto to label_10044bf2c");
      }
// label_10044bed8:
      v52 = *v32;
      *v32 = v52 - 1;
      if v52 - 1 == 0 {
        /* kuna: unstructured goto to label_10044bf4c */ panic!("kuna: unstructured goto to label_10044bf4c");
      }
// label_10044beec:
      v46 = *v33;
      *v33 = v46 + -1;
      LORelease();
    }
    if v46 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v33);
    }
    if v128 != -1 {
      v46 = *((v128 + 8) as *mut i64);
      *((v128 + 8) as *mut i64) = v46 + -1;
      LORelease();
      if v46 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128,0x50,8);
      }
    }
    if *((v61 + 0x148) as *mut i64) != 0 { // branch-flip
      v36 = *((*((v61 + 0x140) as *mut i64) + *((v61 + 0x148) as *mut i64) * 8 + -8) as *mut *mut [u8; 16]);
    }
    else {
      v36 = core::ptr::null_mut__;
    }
    v133 = v27;
    v134 = v129;
    v136 = SUB168(v130._0_16_,8);
    v135 = SUB168(v130._0_16_,0);
    v132 = SUB168(dat_107397880,8);
    v23 = SUB168(dat_107397880,0);
    v20 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v61,&mut v20);
    v48 = &mut v22;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCsjU9zNRQX3kr_7editor66EditorECs8hsSsqM5tuH_9delta_app(v34,v61 + 0x28,v26,v22);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v61);
    a4 = (a1[0x30d] as i64 + 8) as *mut [u8; 16];
    v22._8_8_ = v35 as u64;
    v22._0_8_ = v34 as u64;
    v58 = v21 as *mut [u8; 16];
    v16[0xf] = 0;
    v16._0_15_ = v21._1_15_;
    v21._0_16_ = v16._0_16_ << 8;
    v131 = ((v48 as u64) >> 0x20) as u32;
    v20 = SUB84(v48,0);
    v132 = v21 as *mut [u8; 16];
    v23 = a4;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v61,a4,_thread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x17,&mut v20,0x10950c080);
    v86 = v63;
    v78 = a0;
    v81 = a6;
    v84 = v57;
    if v21[0] & 1 == 0 {
// label_10044cc54:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8);
      /* kuna: unstructured goto to label_10044cc60 */ panic!("kuna: unstructured goto to label_10044cc60");
    }
    v66 = (a1[0x310] as i64 + 8) as *mut [u8; 16];
    if v5 != 0 { // branch-flip
      v53 = *v85 as *mut i64;
      v46 = *v53;
      *v53 = v46 + 1;
      if v46 < 0 {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      v55 = *(*v57 as *mut *mut u64);
      v52 = *v55;
      *v55 = v52 + 1;
      if 0xffffffffffffffff <= v52 {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      v56 = *(*v83 as *mut *mut i64);
      v46 = *v56;
      *v56 = v46 + 1;
      if v46 < 0 {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      v21._0_16_ = *v80;
      v118._0_16_ = *((a3[2] as i64 + 8) as *mut [u8; 16]);
      v119._8_8_ = v55 as u64;
      v119._0_8_ = v53 as u64;
      v120._0_8_ = v56 as u64;
      if (((v64 != core::ptr::null_mut__ && (v52 = *(*v64 as *mut u64), *(*v64 as *mut u64) = v52 + 1, 0xffffffffffffffff <= v52)) || (v46 = *v79, *v79 = v46 + 1, v46 < 0)) || ((v52 = *v60, *v60 = v52 + 1, 0xffffffffffffffff <= v52 || (v46 = *v63, *v63 = v46 + 1, v46 < 0)))) {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      v107 = *(a2[2] as *mut u64);
      v108 = *(&mut a2[2][8] as *mut u64);
      v109 = *(a2[3] as *mut u64);
      v110 = *(&mut a2[3][8] as *mut u64);
      v111 = *(a2[4] as *mut u64);
      v22._0_16_ = *a2;
      v106._0_16_ = a2[1];
      v46 = **(*v66 as *mut *mut i64);
      **(*v66 as *mut *mut i64) = v46 + 1;
      v112 = v64;
      v113 = v79;
      v114 = v60;
      v115 = v63;
      if v46 < 0 {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      __RNvMNtCs8hsSsqM5tuH_9delta_app20worktree_file_assetsNtB2_18WorktreeFileAssets3new(&mut v20,v21,v22,*((a1[0x310] as i64 + 8) as *mut i64),*(a1[0x311] as *mut i64),*((*a3 as i64 + 8) as *mut i64),*(a3[1] as *mut i64));
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8) as *mut [u8; 16];
      if v48 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1a,0x109507858);
      }
      *(v48[0xe] as *mut i64) = v155;
      *((v48[0xe] as i64 + 8) as *mut i64) = v156;
      *(v48[0xf] as *mut i64) = v157;
      *((v48[0xf] as i64 + 8) as *mut i64) = v158;
      *(v48[0x10] as *mut i64) = v159;
      *((v48[0x10] as i64 + 8) as *mut i64) = v160;
      *(v48[10] as *mut i64) = CONCAT71(v147,v146);
      *((v48[10] as i64 + 8) as *mut i64) = v148;
      *(v48[0xb] as *mut i64) = v149;
      *((v48[0xb] as i64 + 8) as *mut i64) = v150;
      *(v48[0xc] as *mut i64) = v151;
      *((v48[0xc] as i64 + 8) as *mut i64) = v152;
      *(v48[0xd] as *mut i64) = v153;
      *((v48[0xd] as i64 + 8) as *mut i64) = v154;
      *(v48[6] as *mut i64) = v139;
      *((v48[6] as i64 + 8) as *mut i64) = v140;
      *(v48[7] as *mut i64) = v141;
      *((v48[7] as i64 + 8) as *mut u64) = v142;
      *(v48[8] as *mut i64) = v143;
      *((v48[8] as i64 + 8) as *mut i64) = v144;
      *(v48[9] as *mut u64) = v145._0_8_;
      *((v48[9] as i64 + 8) as *mut u64) = v145._8_8_;
      *(v48[2] as *mut *mut [u8; 16]) = v132;
      *((v48[2] as i64 + 8) as *mut *mut [u8; 16]) = v36;
      *(v48[3] as *mut *mut [u8; 16]) = v133;
      *((v48[3] as i64 + 8) as *mut i64) = v134;
      *(v48[4] as *mut i64) = v135;
      *((v48[4] as i64 + 8) as *mut *mut u64) = v136;
      *(v48[5] as *mut *mut [u8; 16]) = v137;
      *((v48[5] as i64 + 8) as *mut *mut [u8; 16]) = v138;
      *v48 = dat_106fe7120;
      *(v48[1] as *mut i64) = CONCAT44(v131,v20);
      *((v48[1] as i64 + 8) as *mut *mut [u8; 16]) = v23;
    }
    else {
      v48 = core::ptr::null_mut__;
    }
    v54 = *((a1[0x317] as i64 + 8) as *mut i64);
    v46 = *((*a3 as i64 + 8) as *mut i64);
    v47 = *(a3[1] as *mut i64);
    v79 = ((__RNvMs1_Cs6GMvA002GQE_4paneNtB5_15FileIndentation8for_path(v54 + 0x10,v46,v47) as u32) as u64) as *mut i64;
    v77 = v51;
    v46 = *((*a3 as i64 + 8) as *mut i64);
    v60 = *(a3[1] as *mut *mut u64);
    v47 = **((a1[0x317] as i64 + 8) as *mut *mut i64);
    **((a1[0x317] as i64 + 8) as *mut *mut i64) = v47 + 1;
    if v47 < 0 {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    v62 = *((a1[0x317] as i64 + 8) as *mut *mut i64);
    v58 = &mut v20 as *mut [u8; 16];
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v24);
    v70 = v58;
    v71 = a5;
    __RNvNtCs6GMvA002GQE_4pane9formatter17install_formatter(v26,v34,a2,v46,v60,v62,v5,v48,0x109516820,v69 & 0xffffffffffffff00,v58,a5,v61);
    v131 = ((a4 as u64) >> 0x20) as u32;
    v20 = SUB84(a4,0);
    v17[0xf] = 0;
    v17._0_15_ = v21._1_15_;
    v21._0_16_ = v17._0_16_ << 8;
    v22._8_8_ = v34 as u64;
    v22._0_8_ = v58 as u64;
    v106._0_8_ = v21 as u64;
    v23 = a1;
    v132 = v66;
    v36 = v48;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v61,v34,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,v22,0x10950d020);
    a4 = v21 as *mut [u8; 16];
    v64 = a1;
    if v21[0] & 1 == 0 {
      /* kuna: unstructured goto to label_10044cc54 */ panic!("kuna: unstructured goto to label_10044cc54");
    }
    if ((CONCAT44(v131,v20) != 0 && (v36 != core::ptr::null_mut__)) && (v46 = *(*v36 as *mut i64) + -1, *(*v36 as *mut i64) = v46, v46 == 0)) {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs8hsSsqM5tuH_9delta_app20worktree_file_assets18WorktreeFileAssetsE9drop_slowBH_(&mut v36);
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v37,a3);
    v19 = v90;
    v58 = v43;
    v42 = *(a3[8] as *mut i64);
    v103 = *((a3[8] as i64 + 8) as *mut i64);
    v22._0_16_ = v35._0_16_;
    v16._0_16_ = v22._0_16_;
    v106._0_16_ = v89._0_16_;
    v46 = *(*v43 as *mut i64);
    *(*v43 as *mut i64) = v46 + 1;
    if v46 < 0 {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    v22._0_8_ = SUB168(v35._0_16_,0);
    v22._8_8_ = SUB168(v35._0_16_,8);
    v36 = v22._0_8_ as *mut [u8; 16];
    v133 = v22._8_8_ as *mut [u8; 16];
    v135 = v89._8_8_;
    v134 = v89._0_8_;
    v23 = SUB168(v37._0_16_,8);
    v131 = SUB164(v37._0_16_,4);
    v20 = SUB164(v37._0_16_,0);
    v132 = v102;
    v3 = *(a5[0x1a2] as *mut u32);
    v4 = *((a5[0x1a2] as i64 + 4) as *mut u32);
    v22._0_16_ = v16._0_16_;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v22,v34);
    v1 = *((*a6 as i64 + 8) as *mut u32);
    v66 = (v1 as u64) as *mut [u8; 16];
    v2 = *((*a6 as i64 + 0xc) as *mut u32);
    v48 = (v2 as u64) as *mut [u8; 16];
    v62 = *(a6[1] as *mut *mut i64);
    if (v62 != 0xffffffffffffffff as *mut i64 && (v46 = v62[1], v62[1] = v46 + 1, v46 < 0)) {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13ensure_window(v61,v66,v48,v3,v4);
    v3 = v22._0_4_;
    v60 = ((v22._4_4_ as u32) as u64) as *mut u64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x98,8) as *mut u64;
    a4 = a5;
    if v49 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10044cc6c */ panic!("kuna: unstructured goto to label_10044cc6c");
    }
    *v49 = CONCAT44(v131,v20);
    v49[1] = v23 as u64;
    v49[2] = v132 as u64;
    v49[3] = v36 as u64;
    v49[4] = v133 as u64;
    v49[5] = v134;
    v49[9] = v42;
    v49[10] = v103;
    v46 = *(a6[2] as *mut i64);
    v49[0xd] = *((a6[1] as i64 + 8) as *mut i64);
    v49[0xe] = v46;
    v49[0x11] = v106._0_8_;
    v49[0x12] = v106._8_8_;
    v49[6] = v135;
    v49[7] = v58 as u64;
    v49[8] = v19;
    v86 = (v1 as u64) as *mut i64;
    *(&mut v49[0xb] as *mut u32) = v1;
    *((v49 as i64 + 0x5c) as *mut u32) = v2;
    v49[0xc] = v62 as u64;
    *(&mut v49[0xf] as *mut [u8; 16]) = v22._0_16_;
    v21._0_16_ = dat_1073977f0;
    v118._8_8_ = 0x109507120;
    v118._0_8_ = v49 as u64;
    v16._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App16new_subscription(v61,v3,v60,v21);
    v19 = v90;
    v58 = v43;
    v76 = SUB168(v16._0_16_,8);
    v75 = SUB168(v16._0_16_,0);
    v23 = SUB168(v35._0_16_,8);
    v131 = SUB164(v35._0_16_,4);
    v20 = SUB164(v35._0_16_,0);
    v132 = v89._0_8_ as *mut [u8; 16];
    v36 = v89._8_8_ as *mut [u8; 16];
    v46 = *(*v43 as *mut i64);
    *(*v43 as *mut i64) = v46 + 1;
    if v46 < 0 {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    v21._0_16_ = v35._0_16_;
    v118._0_16_ = v89._0_16_;
    v3 = *(a5[0x1a2] as *mut u32);
    v4 = *((a5[0x1a2] as i64 + 4) as *mut u32);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v20,v34);
    if (v62 != 0xffffffffffffffff as *mut i64 && (v46 = v62[1], v62[1] = v46 + 1, v46 < 0)) {
      (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
      return;
    }
    v66 = (v1 as u64) as *mut [u8; 16];
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13ensure_window(v61,v66,v48,v3,v4);
    v3 = v20;
    v60 = (v131 as u64) as *mut u64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if v49 != core::ptr::null_mut__ {
      *v49 = v21._0_8_;
      v49[1] = v117;
      v49[2] = v118._0_8_;
      v49[3] = v118._8_8_;
      v46 = *(a6[2] as *mut i64);
      v11._4_4_ = v131;
      v11._0_4_ = v20;
      v11._8_8_ = v23 as u64;
      v14._8_8_ = v36 as u64;
      v14._0_8_ = v132 as u64;
      v49[8] = *((a6[1] as i64 + 8) as *mut i64);
      v49[9] = v46;
      *(&mut v49[10] as *mut [u8; 16]) = v11._0_16_;
      v49[4] = v58 as u64;
      v49[5] = v19;
      *(&mut v49[6] as *mut u32) = v1;
      *((v49 as i64 + 0x34) as *mut u32) = v2;
      v49[7] = v62 as u64;
      *(&mut v49[0xc] as *mut [u8; 16]) = v14._0_16_;
      v22._0_16_ = dat_107397800;
      v106._8_8_ = 0x109507170;
      v106._0_8_ = v49 as u64;
      v16._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App16new_subscription(v61,v3,v60,v22);
      v66 = SUB168(v16._0_16_,8);
      v82 = SUB168(v16._0_16_,0);
      v3 = *(a5[0x1a2] as *mut u32);
      v4 = *((a5[0x1a2] as i64 + 4) as *mut u32);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v20,v34);
      if (v62 != 0xffffffffffffffff as *mut i64 && (v46 = v62[1], v62[1] = v46 + 1, v46 < 0)) {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      v58 = (v1 as u64) as *mut [u8; 16];
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13ensure_window(v61,v58,v48,v3,v4);
      v3 = v20;
      v60 = (v131 as u64) as *mut u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u32;
      if v50 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10044cc84 */ panic!("kuna: unstructured goto to label_10044cc84");
      }
      v46 = *(a6[2] as *mut i64);
      v12._4_4_ = v131;
      v12._0_4_ = v20;
      v12._8_8_ = v23 as u64;
      v15._8_8_ = v36 as u64;
      v15._0_8_ = v132 as u64;
      *(&mut v50[4] as *mut i64) = *((a6[1] as i64 + 8) as *mut i64);
      *(&mut v50[6] as *mut i64) = v46;
      *(&mut v50[8] as *mut [u8; 16]) = v12._0_16_;
      *v50 = v1;
      v50[1] = v2;
      *(&mut v50[2] as *mut *mut i64) = v62;
      *(&mut v50[0xc] as *mut [u8; 16]) = v15._0_16_;
      v22._0_16_ = dat_107397810;
      v106._8_8_ = 0x1095071c0;
      v106._0_8_ = v50 as u64;
      v58 = &mut v22;
      v16._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App16new_subscription(v61,v3,v60,v22);
      v73 = SUB168(v16._0_16_,8);
      v74 = SUB168(v16._0_16_,0);
      v22._8_8_ = v35 as u64;
      v22._0_8_ = (a1[0x30f] as i64 + 8) as u64;
      v18[0xf] = 0;
      v18._0_15_ = v21._1_15_;
      v21._0_16_ = v18._0_16_ << 8;
      v23 = &mut v34;
      v131 = ((v58 as u64) >> 0x20) as u32;
      v20 = SUB84(v58,0);
      v132 = v21 as *mut [u8; 16];
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v61,v34,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,&mut v20,0x10950d048);
      a4 = a3;
      v64 = a6;
      if v21[0] & 1 != 0 {
        v55 = *v85 as *mut u64;
        v69 = *v55;
        *v55 = v69 + 1;
        if 0 <= (v69 as i64) {
          v65 = *(*v57 as *mut *mut [u8; 16]);
          v46 = *(*v65 as *mut i64);
          *(*v65 as *mut i64) = v46 + 1;
          if v46 != -1 {
            v58 = *(*v83 as *mut *mut [u8; 16]);
            v46 = *(*v58 as *mut i64);
            *(*v58 as *mut i64) = v46 + 1;
            if 0 <= v46 {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,a3);
              v67 = &mut a3[5];
              v72 = v66;
              if (*v67)[0] == 0x19 {
                /* kuna: unstructured goto to label_10044ccb4 */ panic!("kuna: unstructured goto to label_10044ccb4");
              }
              v44._0_16_ = *v67;
              v175 = *(a3[6] as *mut i64);
              v59 = (a3[6] as i64 + 8) as *mut [u8; 16];
              if (*v59)[0] == 0x19 {
                /* kuna: unstructured goto to label_10044ccd8 */ panic!("kuna: unstructured goto to label_10044ccd8");
              }
              /* kuna: unstructured goto to label_10044c760 */ panic!("kuna: unstructured goto to label_10044c760");
            }
          }
        }
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      /* kuna: unstructured goto to label_10044cc54 */ panic!("kuna: unstructured goto to label_10044cc54");
    }
  }
  a3 = a4;
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_10044cc84:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  v82 = a1;
// label_10044cc90:
  v55 = v60;
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x848);
  loop {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
    v65 = a6;
    v67 = v66;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_10044ccb4:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v44,v67);
      v59 = (a3[6] as i64 + 8) as *mut [u8; 16];
      if (*v59)[0] != 0x19 { // branch-flip
// label_10044c760:
        v45 = *(*v59 as *mut u64);
        v176 = *((*v59 as i64 + 8) as *mut i64);
        v177 = *(v59[1] as *mut i64);
        v60 = v55;
        a6 = v65;
        v66 = v67;
      }
      else {
// label_10044ccd8:
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v45,v59);
        v60 = v55;
        a6 = v65;
        v66 = v67;
      }
      v8 = a3[9][0];
      v166 = *(*v80 as *mut *mut [u8; 16]);
      v167 = *((*v80 as i64 + 8) as *mut *mut [u8; 16]);
      v168._0_16_ = v80[1];
      v104 = *(a3[8] as *mut i64);
      v105 = *((a3[8] as i64 + 8) as *mut i64);
      v13._4_4_ = v131;
      v13._0_4_ = v20;
      v13._8_8_ = v23 as u64;
      v165 = v132;
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v27,v34);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,v24);
      v69 = *v60;
      *v60 = v69 + 1;
      if (((v69 as i64) < 0 || (v69 = *(*a6 as *mut u64), *(*a6 as *mut u64) = v69 + 1, 0xffffffffffffffff <= v69)) || (v46 = *(*v58 as *mut i64), *(*v58 as *mut i64) = v46 + 1, v46 < 0)) {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      v117 = v167 as i64;
      v21._0_8_ = v166 as [u8; 8];
      v118._0_16_ = v168._0_16_;
      v119._8_8_ = a6 as u64;
      v119._0_8_ = v60 as u64;
      v120._0_8_ = v58 as u64;
      __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtNtB8_8worktree8WorktreeE6updateINtNtCs5msrwDcjMdD_5watch8snapshot8ReceiverINtNtB8_7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB26_12WorktreeFileEENCNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB46_16NativeThreadView34watch_replacement_of_worktree_file0EB48_(&mut v38,v21);
      v65 = v27;
      a3 = &mut v20 as *mut [u8; 16];
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v39,&mut v27);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v40,&mut v29);
      v148 = v21._0_8_ as i64;
      v149 = v117;
      v150 = v118._0_8_;
      v151 = v118._8_8_;
      v152 = v119._0_8_;
      v153 = v119._8_8_;
      v154 = v120._0_8_;
      v159 = *((v87._0_8_ + 0x20) as *mut i64);
      v160 = *((v87._0_8_ + 0x28) as *mut i64);
      v161 = *((v87._0_8_ + 0x30) as *mut i64);
      v162 = *((v87._0_8_ + 0x38) as *mut i64);
      v163 = *((v87._0_8_ + 0x40) as *mut i64);
      v155 = *(v87._0_8_ as *mut i64);
      v156 = *((v87._0_8_ + 8) as *mut i64);
      v157 = *((v87._0_8_ + 0x10) as *mut i64);
      v158 = *((v87._0_8_ + 0x18) as *mut i64);
      v133 = v167;
      v134 = v168._0_8_;
      v132 = v165;
      v36 = v166;
      v23 = SUB168(v13._0_16_,8);
      v131 = SUB164(v13._0_16_,4);
      v20 = SUB164(v13._0_16_,0);
      v135 = v168._8_8_;
      v139 = v44._0_8_;
      v140 = v44._8_8_;
      v142 = v45;
      v143 = v176;
      v141 = v175;
      v144 = v177;
      v145._8_8_ = v105;
      v145._0_8_ = v104;
      v136 = v60;
      v137 = a6;
      v138 = v58;
      v146 = v8;
      if (v62 != 0xffffffffffffffff as *mut i64 && (v46 = v62[1], v62[1] = v46 + 1, v46 < 0)) {
        (*(SoftwareBreakpoint(1,0x10044cc54) as *mut *const ()))();
        return;
      }
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v22,v61,0x109516938);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x848,8) as *mut u64;
      v58 = v88._0_8_ as *mut [u8; 16];
      if v55 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10044cc90 */ panic!("kuna: unstructured goto to label_10044cc90");
      }
      a3 = &mut a5[0x1a2];
      memcpy(v55,&mut v20,0x158);
      v55[0x2b] = v65 as u64;
      v55[0x2c] = v38;
      v55[0x2d] = v178;
      v55[0x2e] = v179;
      *(&mut v55[0x2f] as *mut u32) = v86._0_4_;
      *((v55 as i64 + 0x17c) as *mut i32) = v48 as i32;
      v55[0x30] = v62 as u64;
      v69 = *(v81[2] as *mut u64);
      v55[0x31] = *((v81[1] as i64 + 8) as *mut u64);
      v55[0x32] = v69;
      v69 = *((a5[0x1a2] as i64 + 8) as *mut u64);
      v52 = *(a5[0x1a3] as *mut u64);
      v68 = *((a5[0x1a3] as i64 + 8) as *mut u64);
      v55[0x33] = *(*a3 as *mut u64);
      v55[0x34] = v69;
      v55[0x35] = v52;
      v55[0x36] = v68;
      v55[0x37] = *(a5[0x1a4] as *mut u64);
      v55[0x40] = v111;
      v55[0x41] = v112 as u64;
      v55[0x42] = v113 as u64;
      v55[0x43] = v114 as u64;
      v55[0x44] = v115 as u64;
      v55[0x38] = v22._0_8_;
      v55[0x39] = v22._8_8_;
      v55[0x3a] = v106._0_8_;
      v55[0x3b] = v106._8_8_;
      v9._8_8_ = v108;
      v9._0_8_ = v107;
      v10._8_8_ = v110;
      v10._0_8_ = v109;
      *(&mut v55[0x3c] as *mut [u8; 16]) = v9._0_16_;
      *(&mut v55[0x3e] as *mut [u8; 16]) = v10._0_16_;
      *(&mut v55[0x108] as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v49 == core::ptr::null_mut__ {
        break;
      }
      *v49 = v55 as u64;
      v49[1] = 0x109508d08;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(v41,v61 + 0x298,v49,0x109506578,0x109516938);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v29);
      if v28 != 0xffffffffffffffff as *mut u64 {
        v46 = v28[1];
        v28[1] = v46 + -1;
        LORelease();
        if v46 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,0x50,8);
        }
      }
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v27);
      if v129 != -1 {
        v46 = *((v129 + 8) as *mut i64);
        *((v129 + 8) as *mut i64) = v46 + -1;
        LORelease();
        if v46 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,0x50,8);
        }
      }
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v34);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
      v65 = a6;
      v67 = v66;
      if v49 != core::ptr::null_mut__ {
        *v49 = v75;
        v49[1] = v76;
        v49[2] = v74;
        v49[3] = v73;
        v49[4] = v82 as u64;
        v49[5] = v72 as u64;
        v29 = 3;
        v28 = v49;
        v128 = 3;
        v13._0_16_ = *(v88._0_8_ as *mut [u8; 16]);
        v165 = *(*((v88._0_8_ + 0x10) as *mut [u8; 16]) as *mut *mut [u8; 16]);
        v21._0_16_ = *v66;
        v118._0_8_ = *(v66[1] as *mut i64);
        v22._0_16_ = *v59;
        v106._0_8_ = *(v59[1] as *mut i64);
        __RNvMs3_Cs6GMvA002GQE_4paneNtB5_8OpenFile3new(v78,v87._0_8_,&mut v20,v26,&mut v29,v41,&mut v42,v13,v21,v22,CONCAT71((CONCAT44(v79._0_4_,v70 as i32) >> 8) as [u8; 7],v5),CONCAT71(((v71 as u64) >> 8) as [u8; 7],v77 as u8) & 0xffffffffffffff01,v24);
        v78[0x1a] = v34._0_16_;
        v78[0x1b] = v91._0_16_;
        v61 = *(*v43 as *mut i64);
        *(*v43 as *mut i64) = v61 + -1;
        LORelease();
        if v61 != 1 { // branch-flip
          v61 = *(*v85 as *mut i64);
          *(*v85 as *mut i64) = v61 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v43);
          v61 = *(*v85 as *mut i64);
          *(*v85 as *mut i64) = v61 + -1;
          LORelease();
        }
        if v61 != 1 { // branch-flip
          v61 = **(*v84 as *mut *mut i64) + -1;
          **(*v84 as *mut *mut i64) = v61;
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v83[-1]);
          v61 = **(*v84 as *mut *mut i64) + -1;
          **(*v84 as *mut *mut i64) = v61;
        }
        if v61 != 0 { // branch-flip
          v61 = **(*v83 as *mut *mut i64);
          **(*v83 as *mut *mut i64) = v61 + -1;
          LORelease();
          if v61 != 1 {
            return;
          }
        }
        else {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(v84);
          v61 = **(*v83 as *mut *mut i64);
          **(*v83 as *mut *mut i64) = v61 + -1;
          LORelease();
          if v61 != 1 {
            return;
          }
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(v83);
        return;
      }
    }
  }
}