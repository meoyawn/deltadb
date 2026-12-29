// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103ae3a90; symbol: __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot6format

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot6format(mut a0: i64, mut a1: u64, mut a2: *mut ())
{
  let mut v1: u64; // x14
  let mut v2: u8; // w10
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0x38d0 | stack - 0x6ec8 | stack - 0x6ed7 | stack - 0x6ed8 | stack - 0x6ede | stack - 0x6edf | stack - 0x6ee0 | stack - 0xc0 | w8 | x10 | x8
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x6e9f | stack - 0x6eb0 | stack - 0x6ebf | stack - 0x6ed7 | stack - 0x6ed8 | stack - 0x6ede | stack - 0x6edf | stack - 0x6ee0 | x1:x0
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x1f8 | stack - 0x200 | stack - 0x6eaf | x1:x0
  let mut v6: [u8; 16]; // q1 | stack - 0x160 | stack - 0x168
  let mut v7: [u8; 16]; // q0 | stack - 0x150 | stack - 0x158
  let mut v8: [u8; 16]; // q0 | stack - 0x38c0 | stack - 0x6ec0 | stack - 0x6edf | x1:x0
  let mut v9: i64; // stack - 0x3870 | x0 | x26
  let mut v10: u8; // stack - 0x298 | stack - 0x6ee0 | w20 | w8 | w9
  let mut v11: u8; // stack - 0x6ef1 | w24 | w8
  let mut v12: u64; // stack - 0x2d0 | x0 | x1 | x25 | x8 | x9
  let mut v13: u8; // stack - 0x6ed8
  let mut v14: u8; // stack - 0x298 | w8
  let mut v15: i64; // d0 | stack - 0x38d0 | stack - 0x6f28 | stack - 0xc0 | x23
  let mut v16: *mut i64; // stack - 0x1c8 | x0 | x20 | x8
  let mut v17: u64; // stack - 0x1f0
  let mut v18: i64; // stack - 0x6f28 | x0 | x21 | x22 | x23
  let mut v19: u64; // stack - 0xc8 | x1 | x8
  let mut v20: [u8; 16]; // q0 | stack - 0x6ef0 | stack - 0xd8 | stack - 0xe0 | tmpzr | x8 | zr
  let mut v21: u64; // stack - 0x6f10 | x8
  let mut v22: u64; // stack - 0xd0 | x1
  let mut v23: i64; // stack - 0x6f20 | x24
  let mut v24: bool; // cy | tmpcy | w20
  let mut v25: bool; // tmpzr | w20 | zr
  let mut v26: u32; // w0 | w8
  let mut v27: *mut i64; // stack - 0x38d0 | x0 | x1 | x20 | x22 | x9
  let mut v28: *mut u64; // stack - 0x1d8 | x0 | x10 | x20 | x24 | x25 | x8
  let mut v29: *mut (); // stack - 0x38b0 | x0 | x26
  let mut v30: i64; // stack - 0x3870 | stack - 0x3878 | stack - 0x3888 | stack - 0x6f20 | x0 | x24 | x25 | x26 | x9
  let mut v31: *mut u8; // stack - 0xd8 | x1 | x27 | x8 | x9
  let mut v32: i64; // x1
  let mut v33: i64; // x1
  let mut v34: i64; // x1
  let mut v35: u64; // x10 | x11 | x12 | x14 | x2
  let mut v36: u64; // d0 | d1 | d8 | stack - 0x3858 | stack - 0x38c0 | stack - 0x6e70 | stack - 0x6eaf | stack - 0x6ec0 | stack - 0x6ed0 | stack - 0x6edf | stack - 0x6ee0 | x0 | x25 | x26 | x3 | x4 | x8
  let mut v37: u8; // stack - 0x38c0 | stack - 0x6ed0 | stack - 0x6ee0 | w10 | w11 | w20 | w8
  let mut v38: i64; // stack - 0x6f28 | x0 | x10 | x21 | x22 | x23 | x8 | x9
  let mut v39: *mut i64; // stack - 0x6ed8 | x1 | x20 | x9
  let mut v40: *mut u8; // x28 | x9
  let mut v41: i32; // w10 | w24
  let mut v42: u32; // w20
  let mut v43: i64; // d1 | stack - 0x3870 | stack - 0x3878 | stack - 0x3888 | stack - 0x3890 | stack - 0x38a0 | stack - 0x6e70 | stack - 0x6f28 | tmp_ldxn | x0 | x1 | x10 | x2 | x20 | x23 | x25 | x26 | x28 | x8 | x9
  let mut v44: u64; // x0 | x1 | x10 | x11 | x12 | x14 | x21 | x23 | x25 | x8
  let mut v45: i64; // stack - 0x38a0 | stack - 0xa8 | x21
  let mut v46: u64; // stack - 0x6ed8 | stack - 0x6f08 | stack - 0x6f18 | x1 | x23
  let mut v47: u32; // stack - 0x6f40 | w24
  let mut v48: i64; // stack - 0x2c0 | stack - 0x3878 | stack - 0x3890 | stack - 0x6ee0 | stack - 0x6f20 | stack - 0x6f28 | x0 | x1 | x2 | x21 | x22 | x23 | x24 | x25 | x26 | x8 | x9
  let mut v49: u64; // x0 | x10 | x11 | x12 | x14 | x20 | x24
  let mut v50: *mut u8; // x10 | x24
  let mut v51: *mut u64; // x22 | x25
  let mut v52: *mut u64; // x25
  let mut v53: *mut u64; // x0 | x25 | x8 | x9
  let mut v54: u32; // w0 | w20 | w26 | w8
  let mut v55: i64; // stack - 0x6ed0 | x27
  let mut v56: u64; // d3 | stack - 0x6eaf
  let mut v57: u32; // s8 | stack - 0x1b8 | stack - 0x6eb0
  let mut v58: u32; // s9
  let mut v59: u64; // stack - 0x2d0 | stack - 0x6f18 | stack - 0x6f38 | stack - 0x6f50 | x0 | x1 | x10 | x11 | x12 | x25 | x26 | x8 | x9
  let mut v60: u64; // stack - 0x6f08 | stack - 0x6f18 | x1 | x23 | x26
  let mut v61: [u8; 16]; // q0 | stack - 0x6f00 | stack - 0x6f08 | stack - 0x6f18 | x1 | x23 | x8
  let mut v62: [u8; 16]; // q0 | stack - 0x6ef0 | stack - 0xe0
  let mut v63: u8; // stack - 0x6edf | w9
  let mut v64: [u8; 6]; // stack - 0x6ede
  let mut v65: [u8; 7]; // stack - 0x6ed7
  let mut v66: u8; // stack - 0x38c0 | stack - 0x6ed0 | w8
  let mut v67: [u8; 7]; // stack - 0x6ecf
  let mut v68: u8; // stack - 0x6ec8
  let mut v69: [u8; 7]; // stack - 0x6ec7
  let mut v70: u8; // stack - 0x6ec0
  let mut v71: [u8; 7]; // stack - 0x6ebf
  let mut v72: u8; // stack - 0x6eb8
  let mut v73: [u8; 7]; // stack - 0x6eb7
  let mut v74: u32; // s8 | stack - 0x6eaf | stack - 0x6eb0
  let mut v75: u32; // stack - 0x6eac
  let mut v76: u8; // stack - 0x6ea8
  let mut v77: [u8; 7]; // stack - 0x6ea7
  let mut v78: u8; // stack - 0x6ea0
  let mut v79: [u8; 7]; // stack - 0x6e9f
  let mut v80: u8; // stack - 0x6e98
  let mut v81: [u8; 7]; // stack - 0x6e97
  let mut v82: u8; // stack - 0x6e90
  let mut v83: [u8; 7]; // stack - 0x6e8f
  let mut v84: u8; // stack - 0x6e88
  let mut v85: [u8; 7]; // stack - 0x6e87
  let mut v86: u8; // stack - 0x6e80 | w9
  let mut v87: [u8; 7]; // stack - 0x6e7f
  let mut v88: u8; // stack - 0x6e78
  let mut v89: [u8; 7]; // stack - 0x6e77
  let mut v90: u8; // stack - 0x6e70
  let mut v91: i32; // stack - 0x6e6f | w13
  let mut v92: [u8; 3]; // stack - 0x6e6b
  let mut v93: i64; // q0 | q1 | q3 | stack - 0x100 | stack - 0x220 | stack - 0x6e68 | w9
  let mut v94: u64; // d1 | stack - 0x6e60 | stack - 0xf8
  let mut v95: u64; // q1 | stack - 0x6e58 | stack - 0xf0
  let mut v96: u64; // stack - 0x6e50 | stack - 0xe8 | x8
  let mut v97: u8; // stack - 0x6e48
  let mut v98: u64; // stack - 0x6e38 | x24
  let mut v99: u32; // s0 | stack - 0x6e08
  let mut v100: u64; // stack - 0x6070
  let mut v101: *mut u64; // stack - 0x38e0 | x11 | x8
  let mut v102: u8; // stack - 0x38d8
  let mut v103: [u8; 16]; // q1 | stack - 0x38b8 | stack - 0x38c0 | stack - 0x6ecf | stack - 0x6ed0 | stack - 0xa8 | w8 | x8
  let mut v104: *mut (); // d0 | stack - 0x38b0 | x0 | x26
  let mut v105: *mut u64; // q0 | stack - 0x38a8 | x8 | x9
  let mut v106: i64; // d1 | q0 | stack - 0x1a8 | stack - 0x38a0 | stack - 0xa8 | x21 | x28
  let mut v107: i64; // d0 | q1 | stack - 0x1a0 | stack - 0x3898
  let mut v108: i64; // d0 | q0 | stack - 0x198 | stack - 0x3890 | x2
  let mut v109: i64; // d0 | q0 | stack - 0x190 | stack - 0x3888 | x0
  let mut v110: i64; // d1 | q0 | stack - 0x188 | stack - 0x3880
  let mut v111: i64; // d1 | q1 | stack - 0x180 | stack - 0x3878 | x25
  let mut v112: i64; // q1 | stack - 0x178 | stack - 0x3870 | x0 | x26
  let mut v113: u64; // stack - 0x3868
  let mut v114: u64; // stack - 0x3860 | x24
  let mut v115: u64; // stack - 0x3858 | x0 | x25
  let mut v116: u64; // stack - 0x2c8 | x8
  let mut v117: i64; // stack - 0x2c0 | x0 | x1 | x25
  let mut v118: u64; // stack - 0x2a8 | x24
  let mut v119: u64; // stack - 0x2a0 | x25
  let mut v120: [u8; 7]; // stack - 0x297
  let mut v121: u64; // q0 | stack - 0x290 | stack - 0x6ed8
  let mut v122: u64; // d1 | stack - 0x288 | stack - 0x6ed0
  let mut v123: u64; // q1 | stack - 0x280 | stack - 0x6ec8
  let mut v124: [u8; 16]; // q0 | stack - 0x278 | stack - 0x6ec0
  let mut v125: [u8; 16]; // q1 | stack - 0x268 | stack - 0x6eb0
  let mut v126: u64; // d0 | stack - 0x258 | stack - 0x6ea0
  let mut v127: u64; // q0 | stack - 0x250 | stack - 0x6e98
  let mut v128: u64; // d1 | stack - 0x248 | stack - 0x6e90
  let mut v129: u64; // q1 | stack - 0x240 | stack - 0x6e88
  let mut v130: u64; // d0 | stack - 0x238 | stack - 0x6e80
  let mut v131: u64; // q0 | stack - 0x230 | stack - 0x6e78
  let mut v132: u64; // d1 | stack - 0x228 | stack - 0x6e70
  let mut v133: i64; // q1 | stack - 0x220
  let mut v134: [u8; 16]; // d0 | q0 | stack - 0x210
  let mut v135: u64; // d1 | stack - 0x200
  let mut v136: u64; // q1 | stack - 0x1f8
  let mut v137: u64; // stack - 0x1e8
  let mut v138: u64; // stack - 0x1e0
  let mut v139: *mut u64; // stack - 0x1d8 | x0
  let mut v140: u64; // stack - 0x1d0
  let mut v141: u64; // stack - 0x1c0
  let mut v142: u32; // s8 | stack - 0x1b8
  let mut v143: u8; // stack - 0x1b4 | w8
  let mut v144: u16; // stack - 0x1b3
  let mut v145: [u8; 16]; // d0 | d1 | q0 | stack - 0x1b0 | stack - 0x38a0 | stack - 0x38a8 | stack - 0xe0
  let mut v146: i64; // d0 | q1 | stack - 0x1a0 | stack - 0x3898
  let mut v147: i64; // d0 | q0 | stack - 0x198 | stack - 0x3890
  let mut v148: i64; // d0 | q0 | stack - 0x190 | stack - 0x3888
  let mut v149: i64; // d1 | q0 | stack - 0x188 | stack - 0x3880
  let mut v150: i64; // d1 | q1 | stack - 0x180 | stack - 0x3878
  let mut v151: i64; // q1 | stack - 0x178 | stack - 0x3870
  let mut v152: u64; // stack - 0x168
  let mut v153: i64; // d0 | stack - 0x160 | stack - 0x38d0 | stack - 0xc0
  let mut v154: u64; // stack - 0x158
  let mut v155: u64; // stack - 0x150
  let mut v156: i64; // d0 | q1 | stack - 0x148 | stack - 0x38b8 | stack - 0x6eb0 | stack - 0xa8
  let mut v157: *mut (); // d0 | q0 | stack - 0x140 | stack - 0x38b0 | stack - 0x6ea8 | x0 | x26
  let mut v158: u64; // d0 | d1 | q0 | stack - 0x138 | stack - 0x1b0 | stack - 0x38a8 | stack - 0x6ea0
  let mut v159: i64; // d1 | q0 | q1 | stack - 0x130 | stack - 0x1a8 | stack - 0x38a0 | stack - 0x6e98
  let mut v160: i64; // d0 | d1 | q1 | stack - 0x128 | stack - 0x1a0 | stack - 0x3898
  let mut v161: i64; // d0 | q0 | q1 | stack - 0x120 | stack - 0x198 | stack - 0x3890
  let mut v162: i64; // d0 | d2 | q0 | stack - 0x118 | stack - 0x190 | stack - 0x3888 | stack - 0x6e80
  let mut v163: i64; // d1 | q0 | q2 | stack - 0x110 | stack - 0x188 | stack - 0x3880 | stack - 0x6e78
  let mut v164: i64; // d0 | d1 | q1 | stack - 0x108 | stack - 0x180 | stack - 0x3878 | stack - 0x6e70
  let mut v165: [u8; 16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x178 | stack - 0x3870
  let mut v166: [u8; 16]; // q1 | stack - 0x3858 | stack - 0x3860 | stack - 0xf0 | x0 | x24 | x25 | x8
  let mut v167: *mut u8; // q0 | stack - 0x38c8 | stack - 0xb8 | x8
  let mut v168: *mut i64; // d1 | stack - 0x38c0 | stack - 0xb0 | x8
  let mut v169: i64; // q1 | stack - 0x38a0 | stack - 0x38b8 | stack - 0xa8 | x21
  
  v100 = 0;
  v59 = 0;
  v48 = 0;
  v31 = (*((a0 + 0x2230) as *mut i64) + 0x28) as *mut u8;
  v18 = a0;
  if (*((*((a0 + 0x2230) as *mut i64) + 0x10) as *mut i64) != 2 && (*v31 != 0xff)) {
    v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(a0 + 0x16d0,v31);
    v44 = SUB168(v8._0_16_,8);
    if SUB168(v8._0_16_,0) == 1 {
      v8._0_16_ = __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder5scope(a2);
      v46 = v44;
      if ((__RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder9pull_clip(a2,SUB168(v8._0_16_,0)) as u64) <= v44 && v44 <= SUB168(v8._0_16_,8) && (*((a0 + 0x1be0) as *mut u8) != 0xff)) {
        __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot19action_run_response(v3,a0,a0 + 0x1be0);
        v37 = v103[0];
        if v103[0] != 0x2 {
          v65 = SUB167(v3._0_16_,9);
          v13 = SUB161(v3._0_16_,8);
          v64 = SUB166(v3._0_16_,2);
          v63 = SUB161(v3._0_16_,1);
          v10 = SUB161(v3._0_16_,0);
          v67 = SUB167(v103._0_16_,1);
          v39 = SUB168(v3._0_16_,0);
          v27 = &mut v39[2];
          v66 = v37;
          if *v27 != -1 { // branch-flip
// label_103ae3bb0:
            v27 = __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot18resolve_action_run(a0,v27,SUB168(v3._0_16_,8),v103._0_8_ & 0xff,a1) as *mut i64;
            v48 = *v39;
            *v39 = v48 + -1;
            if v48 + -1 == 0 {
              /* kuna: unstructured goto to label_103ae3bd8 */ panic!("kuna: unstructured goto to label_103ae3bd8");
            }
          }
          else {
            v48 = *((v39[100] + 0x20) as *mut i64);
            if v48 != 0 {
              v27 = (*((*((v39[100] + 0x18) as *mut i64) + v48 * 8 + -8) as *mut i64) + 0x10) as *mut i64;
              /* kuna: unstructured goto to label_103ae3bb0 */ panic!("kuna: unstructured goto to label_103ae3bb0");
            }
            v48 = *v39;
            *v39 = v48 + -1;
            if v48 + -1 != 0 {
              /* kuna: unstructured goto to label_103ae3d14 */ panic!("kuna: unstructured goto to label_103ae3d14");
            }
            v27 = core::ptr::null_mut__;
// label_103ae3bd8:
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs5yj3heXl1W2_12delta_common13action_groups15ResponseActionsE9drop_slowBH_(&mut v10);
          }
          if v27 != core::ptr::null_mut__ {
            v3._0_8_ = v27 as u64;
            if *(&mut v27[0x1c] as *mut i32) != 0 { // branch-flip
              v49 = 0;
              if ((v27[0x18] as u64) <= v44 && (v35 = v27[0x19], v44 <= v35)) {
                v48 = v27[0x1b];
                v38 = v27[2];
                v2 = *(&mut v27[5] as *mut u8);
                v37 = v2 - 3;
                if v2 <= 2 {
                  v37 = 0x1;
                }
                if v37 != b'\0' { // branch-flip
                  if v37 != 0x1 { // branch-flip
                    v8._0_16_ = *((v27 as i64 + 0x29) as *mut [u8; 16]);
                    v66 = SUB161(v8._0_16_,0xf);
                    v65 = SUB167(v8._0_16_,8);
                    v13 = SUB161(v8._0_16_,7);
                    v64 = SUB166(v8._0_16_,1);
                    v63 = SUB161(v8._0_16_,0);
                    v10 = 0x5;
                  }
                  else {
                    v79 = ((v27[0xd] as u64) >> 8) as [u8; 7];
                    v78 = v27[0xd] as u8;
                    v81 = ((v27[0xe] as u64) >> 8) as [u8; 7];
                    v80 = v27[0xe] as u8;
                    v83 = ((v27[0xf] as u64) >> 8) as [u8; 7];
                    v82 = v27[0xf] as u8;
                    v85 = ((v27[0x10] as u64) >> 8) as [u8; 7];
                    v84 = v27[0x10] as u8;
                    v43 = v27[0x13];
                    v93 = v27[0x14];
                    v87 = ((v27[0x11] as u64) >> 8) as [u8; 7];
                    v86 = v27[0x11] as u8;
                    v89 = ((v27[0x12] as u64) >> 8) as [u8; 7];
                    v88 = v27[0x12] as u8;
                    v92 = ((v43 as u64) >> 0x28) as [u8; 3];
                    v91 = ((v43 as u64) >> 8) as i32;
                    v90 = v43 as u8;
                    v36 = v27[5];
                    v64 = ((v36 as u64) >> 0x10) as [u8; 6];
                    v63 = ((v36 as u64) >> 8) as u8;
                    v10 = v36 as u8;
                    v65 = ((v27[6] as u64) >> 8) as [u8; 7];
                    v13 = v27[6] as u8;
                    v67 = ((v27[7] as u64) >> 8) as [u8; 7];
                    v66 = v27[7] as u8;
                    v69 = ((v27[8] as u64) >> 8) as [u8; 7];
                    v68 = v27[8] as u8;
                    v8._0_16_ = *(&mut v27[9] as *mut [u8; 16]);
                    v4._0_16_ = *(&mut v27[0xb] as *mut [u8; 16]);
                    v73 = SUB167(v8._0_16_,9);
                    v72 = SUB161(v8._0_16_,8);
                    v71 = SUB167(v8._0_16_,1);
                    v70 = SUB161(v8._0_16_,0);
                    v77 = SUB167(v4._0_16_,9);
                    v76 = SUB161(v4._0_16_,8);
                    v75 = SUB164(v4._0_16_,4);
                    v74 = SUB164(v4._0_16_,0);
                  }
                }
                else {
                  v39 = v27[6] as *mut i64;
                  v43 = *v39;
                  *v39 = v43 + 1;
                  if v43 < 0 {
                    (*(SoftwareBreakpoint(1,0x103ae5420) as *mut *const ()))(); // jump-as-call, return-dupe
                    return;
                  }
                  v65 = ((v39 as u64) >> 8) as [u8; 7];
                  v13 = SUB81(v39,0);
                  v67 = ((v27[7] as u64) >> 8) as [u8; 7];
                  v66 = v27[7] as u8;
                  v10 = 0x3;
                }
                v43 = *((a0 + 0x2228) as *mut i64);
                if *((v43 + 0x10) as *mut i64) != 0 {
                  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109764cb0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                *((v43 + 0x10) as *mut u64) = 0xffffffffffffffff;
                v49 = __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder4foldNtNtCs5yj3heXl1W2_12delta_common13action_groups11ActionRunIdEBY_(a2,v48,v35,v38 == 0,&mut v10,v43 + 0x18);
                *((v43 + 0x10) as *mut i64) = *((v43 + 0x10) as *mut i64) + 1;
              }
            }
            else {
              v49 = 0;
            }
            v48 = *v27;
            *v27 = v48 + -1;
            if v48 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs5yj3heXl1W2_12delta_common16thread_formatter15ActionRunRenderE9drop_slowBH_(v3);
            }
            if v49 & 1 != 0 {
              v48 = 1;
              /* kuna: unstructured goto to label_103ae3d18 */ panic!("kuna: unstructured goto to label_103ae3d18");
            }
          }
        }
      }
    }
// label_103ae3d14:
    v48 = 0;
  }
// label_103ae3d18:
  v38 = v18;
  v43 = *((v18 + 0x2230) as *mut i64);
  v23 = v48;
  v60 = v46;
  if *((v43 + 0x10) as *mut i64) != 1 { // branch-flip
    if ((v48 != 0 && (v43 = v18 + 0x16d0, __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v43,v46) == v46)) && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(v38 + 0x16d0,v46,__nSecretcomment_avatar_group_subagent___subagent__,1) != 0)) {
      v61._8_8_ = v46 + 1;
      v61._0_8_ = v46;
      v21 = 1;
    }
    else {
      v21 = 0;
    }
    v43 = *((v38 + 0x2230) as *mut i64);
    v44 = *((v43 + 0xd0) as *mut u64);
    v41 = 0;
    if v46 == v44 {
      v41 = v48 as i32;
    }
    if *((v43 + 0x10) as *mut i64) != 2 {
      /* kuna: unstructured goto to label_103ae3dd4 */ panic!("kuna: unstructured goto to label_103ae3dd4");
    }
  }
  else {
    v61._0_16_ = *((v43 + 0x18) as *mut [u8; 16]);
    v21 = 1;
    v44 = *((v43 + 0xd0) as *mut u64);
    v41 = 0;
    if v46 == v44 {
      v41 = v48 as i32;
    }
// label_103ae3dd4:
    if (*((v43 + 200) as *mut u8) == 0x2 && (v41 == 0)) {
      v36 = *((v38 + 0x2290) as *mut u64);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v10,v43 + 0x158);
      v36 = NEON_rev64(v36,4);
      v71 = ((v36 as u64) >> 8) as [u8; 7];
      v70 = v36 as u8;
      __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder12push_elementNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementNCNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB1S_23ThreadFormatterSnapshot26add_streaming_indicator_at0EB1U_(a2,v44,v44,0,0,0,0,&mut v10,v59 & 0xffffffff00000000);
    }
  }
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v10,v38 + 0x1d70);
  __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder17with_content_sizeNCNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB1g_23ThreadFormatterSnapshot6formats1_0EB1i_(a2,&mut v10);
  v45 = *((a2 as i64 + 0x318) as *mut i64);
  __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot13trailer_actor(&mut v11,v38);
  v43 = *((v38 + 0x1570) as *mut i64);
  if v43 != 0 {
    v51 = *((v38 + 0x1568) as *mut *mut u64);
    v28 = v51;
    loop {
      __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder4omit(a2,*v28,v28[1],1);
      v52 = &mut v28[2];
      __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder9read_only(a2,*v28,v28[1],0,0,1);
      v28 = v52;
      if !(v52 != &mut v51[v43 * 2]) {
        break;
      }
    }
  }
  if (*((v38 + 0x16c8) as *mut u8) & 1 != 0 && (*((v38 + 0x22a3) as *mut u8) & 1 == 0)) {
    if *((v38 + 0x16c5) as *mut u8) != 0x2 { // branch-flip
      v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v38 + 0x16d0,v38 + 0x1590);
      v59 = SUB168(v8._0_16_,8);
      if SUB168(v8._0_16_,0) & 1 == 0 {
        /* kuna: unstructured goto to label_103ae407c */ panic!("kuna: unstructured goto to label_103ae407c");
      }
      v12 = v59;
      v8._0_16_ = __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapjNtNtCs5yj3heXl1W2_12delta_common13comment_index23CommentSummaryPlacementE10lookup_keyB1h_(*((v38 + 0x1d10) as *mut u64),v59);
      v43 = SUB168(v8._0_16_,8);
      if SUB168(v8._0_16_,0) == 0 {
        /* kuna: unstructured goto to label_103ae40a0 */ panic!("kuna: unstructured goto to label_103ae40a0");
      }
// label_103ae40b4:
      if v11 != 1 { // branch-flip
        v59 = v12;
      }
      else {
        v59 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45);
      }
    }
    else {
// label_103ae407c:
      v59 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v38 + 0x16d0);
      v12 = v59;
      v8._0_16_ = __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapjNtNtCs5yj3heXl1W2_12delta_common13comment_index23CommentSummaryPlacementE10lookup_keyB1h_(*((v38 + 0x1d10) as *mut u64),v59);
      v43 = SUB168(v8._0_16_,8);
      if SUB168(v8._0_16_,0) != 0 {
        /* kuna: unstructured goto to label_103ae40b4 */ panic!("kuna: unstructured goto to label_103ae40b4");
      }
// label_103ae40a0:
      if *((v43 + 0x50) as *mut u64) != v59 {
        /* kuna: unstructured goto to label_103ae40b4 */ panic!("kuna: unstructured goto to label_103ae40b4");
      }
      v59 = *((v43 + 0x28) as *mut u64);
    }
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17items_from_offset(v3,v38 + 0x16d0,v12 - (v12 != 0));
    memcpy(&mut v10,v3,0x3600);
    v102 = 0;
    v101 = &mut v12;
    __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v3,&mut v10);
    if v103._0_8_ != 0xffffffffffffffff { // branch-flip
      v55 = 2;
      loop {
        v9 = v112;
        v30 = v111;
        v43 = v106;
        if *v101 < (v3._0_8_ as u64) {
          v102 = 1;
          v48 = 2;
          if 2 <= v103._0_8_ {
            v48 = v103._0_8_ - 2;
          }
          if v48 == 2 {
            if 2 <= v105 {
              (**((v106 + 0x20) as *mut *mut *const ()))(v109,v107);
            }
            break;
          }
          if v48 != 1 { // branch-flip
            if v48 != 0 {
              break;
            }
            v24 = 0;
            if (v106 == 2 || (v111 == 0)) {
              /* kuna: unstructured goto to label_103ae4430 */ panic!("kuna: unstructured goto to label_103ae4430");
            }
            v43 = v112;
            v48 = v111;
          }
          else {
            v43 = v109;
            v48 = v108;
            if v108 == 0 {
              /* kuna: unstructured goto to label_103ae440c */ panic!("kuna: unstructured goto to label_103ae440c");
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v48 * 0x15,1);
          v24 = 0;
          /* kuna: unstructured goto to label_103ae4430 */ panic!("kuna: unstructured goto to label_103ae4430");
        }
        if v103._0_8_ - 2 != 0 { // branch-flip
          v43 = 2;
          if 2 <= v103._0_8_ {
            v43 = v103._0_8_ - 2;
          }
          if v43 != 2 { // branch-flip
            if v43 != 1 { // branch-flip
              if v43 == 0 {
                /* kuna: unstructured goto to label_103ae432c */ panic!("kuna: unstructured goto to label_103ae432c");
              }
            }
            else {
              v30 = v109;
              v43 = v108;
              if v108 != 0 {
                /* kuna: unstructured goto to label_103ae4354 */ panic!("kuna: unstructured goto to label_103ae4354");
              }
            }
          }
          else if 2 <= v105 {
            (**((v106 + 0x20) as *mut *mut *const ()))(v109,v107);
          }
        }
        else if v3._8_8_ != v12 { // branch-flip
// label_103ae432c:
          if (v106 != 2 && (v111 != 0)) {
            v30 = v112;
            v43 = v111;
// label_103ae4354:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v43 * 0x15,1);
          }
        }
        else {
          if (v3._0_8_ != 0 || (v103._8_8_ != 1)) {
            v24 = 1;
            if (v106 != 2 && (v111 != 0)) {
              v24 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v112,v111 * 0x15,1);
            }
            /* kuna: unstructured goto to label_103ae4430 */ panic!("kuna: unstructured goto to label_103ae4430");
          }
          v44 = __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot29message_holds_separator_start(v38,0,v48,v46);
          if (v43 != 2 && (v30 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v30 * 0x15,1);
          }
          if v44 & 1 != 0 {
            v24 = 1;
            /* kuna: unstructured goto to label_103ae4430 */ panic!("kuna: unstructured goto to label_103ae4430");
          }
        }
        __RNvXsf_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalkNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v3,&mut v10);
        if !(v103._0_8_ != 0xffffffffffffffff) {
          break;
        }
      }
      v24 = 0;
    }
    else {
// label_103ae440c:
      v24 = 0;
    }
// label_103ae4430:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index8ItemWalkECs5yj3heXl1W2_12delta_common(&mut v10);
    if v59 != __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45) {
      v59 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v45,v59);
    }
    if *((v38 + 0x1578) as *mut i64) != -1 { // branch-flip
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEENtNtBK_5clone5Clone5cloneCs5yj3heXl1W2_12delta_common(&mut v10,v38 + 0x1578);
      v48 = CONCAT62(v64,CONCAT11(v63,v10));
      v46 = CONCAT71(v65,v13);
      v55 = CONCAT71(v67,v66);
      v57 = *((v38 + 0x2290) as *mut u32);
      if *((v38 + 0x20c0) as *mut u8) == 0x19 {
        /* kuna: unstructured goto to label_103ae4534 */ panic!("kuna: unstructured goto to label_103ae4534");
      }
// label_103ae4494:
      v36 = *(((v38 + 0x20c0) as *mut [u8; 9]) as *mut u64);
      v64 = ((v36 as u64) >> 0x10) as [u8; 6];
      v63 = ((v36 as u64) >> 8) as u8;
      v10 = v36 as u8;
      v65 = ((*((v38 + 0x20c8) as *mut u64) as u64) >> 8) as [u8; 7];
      v13 = *((v38 + 0x20c8) as *mut u64) as u8;
      v36 = *((v38 + 0x20d0) as *mut u64);
      v67 = ((v36 as u64) >> 8) as [u8; 7];
      v66 = v36 as u8;
      v3._9_7_ = v65;
      v3._0_9_ = *((v38 + 0x20c0) as *mut [u8; 9]);
      v103._0_8_ = v36;
      if !v24 {
        /* kuna: unstructured goto to label_103ae44b4 */ panic!("kuna: unstructured goto to label_103ae44b4");
      }
// label_103ae4570:
      if 0x19 <= v3[0] {
        v43 = *(v3._8_8_ as *mut i64);
        *(v3._8_8_ as *mut i64) = v43 + -1;
        LORelease();
        if v43 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
        }
      }
      if v48 != -1 {
        if v55 != 0 {
          v28 = (v46 + 8) as *mut u64;
          loop {
            if *(&mut v28[-1] as *mut u8) != 0xff && 0x19 <= *(&mut v28[-1] as *mut u8) {
              v43 = *(*v28 as *mut i64);
              *(*v28 as *mut i64) = v43 + -1;
              LORelease();
              if v43 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v28);
              }
            }
            v28 = &mut v28[3];
            v55 -= 1;
            if !(v55 != 0) {
              break;
            }
          }
        }
        if v48 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v48 * 0x18,8);
          v48 = v18;
          /* kuna: unstructured goto to label_103ae3ea4 */ panic!("kuna: unstructured goto to label_103ae3ea4");
        }
      }
    }
    else {
      v48 = -1;
      v57 = *((v38 + 0x2290) as *mut u32);
      if *((v38 + 0x20c0) as *mut u8) != 0x19 {
        /* kuna: unstructured goto to label_103ae4494 */ panic!("kuna: unstructured goto to label_103ae4494");
      }
// label_103ae4534:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v10,v38 + 0x20c0);
      v8._0_16_ = v103._0_16_;
      v3[1] = v63;
      v3[0] = v10;
      v3._2_6_ = v64;
      v3[8] = v13;
      v3._9_7_ = v65;
      v103._1_7_ = v67;
      v103[0] = v66;
      v103._8_8_ = SUB168(v8._0_16_,8);
      if v24 {
        /* kuna: unstructured goto to label_103ae4570 */ panic!("kuna: unstructured goto to label_103ae4570");
      }
// label_103ae44b4:
      if *((v38 + 0x2008) as *mut u8) != 0xff { // branch-flip
        v49 = *((v38 + 0x2088) as *mut u64);
        __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot33turn_boundary_at_or_before_offset(&mut v10,v38 + 0x16d0,v49 - (v49 != 0));
        v44 = CONCAT62(v64,CONCAT11(v63,v10));
        if v44 != 0xffffffffffffffff {
          if 2 <= v44 {
            (**((CONCAT71(v65,v13) + 0x20) as *mut *mut *const ()))(CONCAT71(v71,v70),CONCAT71(v67,v66),CONCAT71(v69,v68));
          }
          v44 = (v98 < v49) as u64;
          /* kuna: unstructured goto to label_103ae4568 */ panic!("kuna: unstructured goto to label_103ae4568");
        }
        if v48 == -1 {
          /* kuna: unstructured goto to label_103ae4570 */ panic!("kuna: unstructured goto to label_103ae4570");
        }
      }
      else {
        v44 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot8has_turn(v38 + 0x16d0);
// label_103ae4568:
        if (v48 == -1 && (v44 & 1 == 0)) {
          /* kuna: unstructured goto to label_103ae4570 */ panic!("kuna: unstructured goto to label_103ae4570");
        }
      }
      v71 = SUB167(v3._0_16_,9);
      v70 = SUB161(v3._0_16_,8);
      v69 = SUB167(v3._0_16_,1);
      v68 = SUB161(v3._0_16_,0);
      v73 = SUB167(v103._0_16_,1);
      v72 = SUB161(v103._0_16_,0);
      v64 = ((v48 as u64) >> 0x10) as [u8; 6];
      v63 = ((v48 as u64) >> 8) as u8;
      v10 = v48 as u8;
      v65 = (v46 >> 8) as [u8; 7];
      v13 = v46 as u8;
      v67 = ((v55 as u64) >> 8) as [u8; 7];
      v66 = v55 as u8;
      v74 = v57;
      __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder18block_element_implNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNCNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB1X_23ThreadFormatterSnapshot6formats7_0EB1Z_(a2,v59,v59,&mut v10,0,1);
    }
    v48 = v18;
  }
  else {
    v48 = v38;
  }
// label_103ae3ea4:
  if *((v48 + 0x1ec0) as *mut i64) != 0 { // branch-flip
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(&mut v12,v48 + 0x16d0,*((v48 + 0x1eb8) as *mut i64) + *((v48 + 0x1ec0) as *mut i64) * 0x138 + -0x138);
    v48 = v18;
    if *((v18 + 0x1ec0) as *mut i64) != 0 { // branch-flip
      v43 = *((v18 + 0x1eb8) as *mut i64) + *((v18 + 0x1ec0) as *mut i64) * 0x138;
      v24 = *((v43 + -0x38) as *mut u64) < *((v43 + -0x30) as *mut u64);
    }
    else {
      v24 = 0;
    }
    if v12 == 1 {
      __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder9read_only(a2,v118,v119,1,1,1);
      if ((v24 || (v11 & 1 == 0)) || (v43 = *((v48 + 0x1ec0) as *mut i64), v43 == 0)) {
        if v24 {
          v36 = 0;
          __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder4omit(a2,v118,v119,v36); // crossjump-dupe
        }
      }
      else {
        v30 = *((v48 + 0x1eb8) as *mut i64);
        if __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot27trailer_owns_empty_composer(v48,v30 + v43 * 0x138 + -0x138) & 1 != 0 {
          v36 = 1;
          __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder4omit(a2,v118,v119,v36);
        }
      }
    }
  }
  else {
    v24 = 0;
    v12 = 0;
  }
  v43 = v18;
  v31 = (v18 + 0x1590) as *mut u8;
  v40 = (v18 + 0x16c5) as *mut u8;
  v8._0_16_ = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24ends_with_turn_separator(v18 + 0x16d0);
  v48 = SUB168(v8._0_16_,8);
  if SUB168(v8._0_16_,0) & 1 != 0 { // branch-flip
    v54 = 1;
    v47 = v11 as u32;
    if v11 == 1 {
      /* kuna: unstructured goto to label_103ae403c */ panic!("kuna: unstructured goto to label_103ae403c");
    }
// label_103ae4018:
    v37 = *v40;
    if v37 != 0x2 {
      /* kuna: unstructured goto to label_103ae4fbc */ panic!("kuna: unstructured goto to label_103ae4fbc");
    }
// label_103ae5018:
    v31 = (v38 + 0x1ec8) as *mut u8;
    if *((v38 + 0x1f65) as *mut u8) != 0x1 { // branch-flip
      if *((v38 + 0x2005) as *mut u8) != 0x2 { // branch-flip
        v31 = (v38 + 0x1f68) as *mut u8;
      }
      else if *((v38 + 0x1f65) as *mut u8) == 0x2 {
        v10 = 0xff;
        /* kuna: unstructured goto to label_103ae5010 */ panic!("kuna: unstructured goto to label_103ae5010");
      }
      v50 = &mut v31[1];
      v10 = *v31;
    }
    else {
      v50 = (v38 + 0x1ec9) as *mut u8;
      v10 = *v31;
    }
    if v10 != 0xff {
      v36 = *(v50 as *mut u64);
      v56 = *(&mut v50[0x30] as *mut u64);
      v76 = ((v56 as u64) >> 0x38) as u8;
      v75 = ((v56 as u64) >> 0x18) as u32;
      v74._1_3_ = v56 as [u8; 3];
      v78 = ((*(&mut v50[0x38] as *mut u64) as u64) >> 0x38) as u8;
      v77 = *(&mut v50[0x38] as *mut u64) as [u8; 7];
      v72 = ((*(&mut v50[0x20] as *mut u64) as u64) >> 0x38) as u8;
      v71 = *(&mut v50[0x20] as *mut u64) as [u8; 7];
      v74._0_1_ = ((*(&mut v50[0x28] as *mut u64) as u64) >> 0x38) as u8;
      v73 = *(&mut v50[0x28] as *mut u64) as [u8; 7];
      v68 = ((*(&mut v50[0x10] as *mut u64) as u64) >> 0x38) as u8;
      v67 = *(&mut v50[0x10] as *mut u64) as [u8; 7];
      v70 = ((*(&mut v50[0x18] as *mut u64) as u64) >> 0x38) as u8;
      v69 = *(&mut v50[0x18] as *mut u64) as [u8; 7];
      v13 = ((v36 as u64) >> 0x38) as u8;
      v64 = ((v36 as u64) >> 8) as [u8; 6];
      v63 = v36 as u8;
      v66 = ((*(&mut v50[8] as *mut u64) as u64) >> 0x38) as u8;
      v65 = *(&mut v50[8] as *mut u64) as [u8; 7];
      v4._0_16_ = *(&mut v50[0x40] as *mut [u8; 16]);
      v93 = *(&mut v50[0x77] as *mut i64);
      v92 = ((*(&mut v50[0x6f] as *mut u64) as u64) >> 0x28) as [u8; 3];
      v91 = ((*(&mut v50[0x6f] as *mut u64) as u64) >> 8) as i32;
      v88 = ((*(&mut v50[0x60] as *mut u64) as u64) >> 0x38) as u8;
      v87 = *(&mut v50[0x60] as *mut u64) as [u8; 7];
      v90 = ((*(&mut v50[0x68] as *mut u64) as u64) >> 0x38) as u8;
      v89 = *(&mut v50[0x68] as *mut u64) as [u8; 7];
      v84 = ((*(&mut v50[0x50] as *mut u64) as u64) >> 0x38) as u8;
      v83 = *(&mut v50[0x50] as *mut u64) as [u8; 7];
      v86 = ((*(&mut v50[0x58] as *mut u64) as u64) >> 0x38) as u8;
      v85 = *(&mut v50[0x58] as *mut u64) as [u8; 7];
      v82 = SUB161(v4._0_16_,0xf);
      v81 = SUB167(v4._0_16_,8);
      v80 = SUB161(v4._0_16_,7);
      v79 = SUB167(v4._0_16_,0);
    }
  }
  else {
    v54 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot25ends_with_block_separator(v43 + 0x16d0);
    v47 = v11 as u32;
    v48 = v32;
    if v11 != 1 {
      /* kuna: unstructured goto to label_103ae4018 */ panic!("kuna: unstructured goto to label_103ae4018");
    }
// label_103ae403c:
    v20._0_16_ = v62._0_16_;
    if *((v43 + 0x1ec0) as *mut i64) != 0 { // branch-flip
      v50 = (*((v43 + 0x1eb8) as *mut i64) + *((v43 + 0x1ec0) as *mut i64) * 0x138 + -0x138) as *mut u8;
      if *((v43 + 0x1f65) as *mut u8) == 0x2 {
        /* kuna: unstructured goto to label_103ae41cc */ panic!("kuna: unstructured goto to label_103ae41cc");
      }
// label_103ae40e0:
      if (v50 == core::ptr::null_mut__ || (v37 = *((v43 + 0x1ec8) as *mut u8), v37 == 0xff)) {
        /* kuna: unstructured goto to label_103ae41cc */ panic!("kuna: unstructured goto to label_103ae41cc");
      }
      v80 = ((*((v43 + 0x1f09) as *mut u64) as u64) >> 0x38) as u8;
      v79 = *((v43 + 0x1f09) as *mut u64) as [u8; 7];
      v82 = ((*((v43 + 0x1f11) as *mut u64) as u64) >> 0x38) as u8;
      v81 = *((v43 + 0x1f11) as *mut u64) as [u8; 7];
      v84 = ((*((v43 + 0x1f19) as *mut u64) as u64) >> 0x38) as u8;
      v83 = *((v43 + 0x1f19) as *mut u64) as [u8; 7];
      v86 = ((*((v43 + 0x1f21) as *mut u64) as u64) >> 0x38) as u8;
      v85 = *((v43 + 0x1f21) as *mut u64) as [u8; 7];
      v88 = ((*((v43 + 0x1f29) as *mut u64) as u64) >> 0x38) as u8;
      v87 = *((v43 + 0x1f29) as *mut u64) as [u8; 7];
      v89 = *((v43 + 0x1f31) as *mut u64) as [u8; 7];
      v36 = *((v43 + 0x1f38) as *mut u64);
      v93 = *((v43 + 8000) as *mut i64);
      v92 = ((v36 as u64) >> 0x28) as [u8; 3];
      v91 = ((v36 as u64) >> 8) as i32;
      v90 = v36 as u8;
      v36 = *((v43 + 0x1ec9) as *mut u64);
      v13 = ((v36 as u64) >> 0x38) as u8;
      v64 = ((v36 as u64) >> 8) as [u8; 6];
      v63 = v36 as u8;
      v66 = ((*((v43 + 0x1ed1) as *mut u64) as u64) >> 0x38) as u8;
      v65 = *((v43 + 0x1ed1) as *mut u64) as [u8; 7];
      v68 = ((*((v43 + 0x1ed9) as *mut u64) as u64) >> 0x38) as u8;
      v67 = *((v43 + 0x1ed9) as *mut u64) as [u8; 7];
      v70 = ((*((v43 + 0x1ee1) as *mut u64) as u64) >> 0x38) as u8;
      v69 = *((v43 + 0x1ee1) as *mut u64) as [u8; 7];
      v4._0_16_ = *((v43 + 0x1ee9) as *mut [u8; 16]);
      v5._0_16_ = *((v43 + 0x1ef9) as *mut [u8; 16]);
      v74._0_1_ = SUB161(v4._0_16_,0xf);
      v73 = SUB167(v4._0_16_,8);
      v72 = SUB161(v4._0_16_,7);
      v71 = SUB167(v4._0_16_,0);
      v48 = *((v43 + 0x1f48) as *mut i64);
      v78 = SUB161(v5._0_16_,0xf);
      v77 = SUB167(v5._0_16_,8);
      v76 = SUB161(v5._0_16_,7);
      v75 = SUB164(v5._0_16_,3);
      v74._1_3_ = SUB163(v5._0_16_,0);
      v10 = v37;
      if (*(&mut v50[0x108] as *mut u64) <= *(&mut v50[0x100] as *mut u64) && (*v50 == v37)) {
        v26 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v50[8],&mut v13);
        if (v37 != 0x2 || (v26 == 0)) {
          v26 ^= 1;
          if v37 == 0x2 {
            v26 = 1;
          }
          if v26 & 1 != 0 {
            /* kuna: unstructured goto to label_103ae46c8 */ panic!("kuna: unstructured goto to label_103ae46c8");
          }
// label_103ae4670:
          v4._0_16_ = __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapjNtNtCs5yj3heXl1W2_12delta_common13comment_index23CommentSummaryPlacementE10lookup_keyB1h_(*((v43 + 0x1d10) as *mut u64),v48);
          if SUB168(v4._0_16_,0) != 0 { // branch-flip
            v26 = 0;
          }
          else {
            v26 = (*((SUB168(v4._0_16_,8) + 0x50) as *mut i64) == v48) as u32;
          }
        }
        else {
          if (v50[0x78] == v93 as u8 && ((*(&mut v50[0x58] as *mut i64) == CONCAT71(v85,v84) && (v50[0x60] == v86)))) {
            if v50[0x60] != b'\0' { // branch-flip
              if *(&mut v50[0x69] as *mut i64) == CONCAT17(v90,v89) && *(&mut v50[0x61] as *mut i64) == CONCAT17(v88,v87) {
// label_103ae53e0:
                if (*(&mut v50[0x50] as *mut i64) == CONCAT71(v83,v82) && (v50[1] == v63)) {
                  /* kuna: unstructured goto to label_103ae4670 */ panic!("kuna: unstructured goto to label_103ae4670");
                }
              }
            }
            else if (*(&mut v50[0x61] as *mut i64) == CONCAT17(v88,v87) && *(&mut v50[0x69] as *mut i64) == CONCAT17(v90,v89)) && *(&mut v50[0x71] as *mut i32) == v91 {
              /* kuna: unstructured goto to label_103ae53e0 */ panic!("kuna: unstructured goto to label_103ae53e0");
            }
          }
// label_103ae46c8:
          v26 = 0;
        }
        v54 = v54 | v26 | *((v43 + 0x16c8) as *mut u8) as u32;
      }
      else {
        v54 |= *((v43 + 0x16c8) as *mut u8);
      }
    }
    else {
      v50 = core::ptr::null_mut__;
      if *((v43 + 0x1f65) as *mut u8) != 0x2 {
        /* kuna: unstructured goto to label_103ae40e0 */ panic!("kuna: unstructured goto to label_103ae40e0");
      }
// label_103ae41cc:
      v54 |= *((v43 + 0x16c8) as *mut u8);
    }
    v57 = 0;
    if v54 & 1 == 0 {
      v57 = 0;
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v10,v43);
      if (__RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun29has_active_composer_for_actor(v38 + 0x1e98,&mut v10) & 1 == 0 && (v57 = 0x3f800000, *((v45 + 400) as *mut u64) <= *((v45 + 0x188) as *mut u64))) {
        v57 = 0;
      }
    }
    v48 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45);
    v4._0_16_ = __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapjNtNtCs5yj3heXl1W2_12delta_common13comment_index23CommentSummaryPlacementE10lookup_keyB1h_(*((v43 + 0x1d10) as *mut u64),v48);
    if (SUB168(v4._0_16_,0) != 0 || (*((SUB168(v4._0_16_,8) + 0x50) as *mut i64) != v48)) {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v10,v43);
      __RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun34active_composer_boundary_for_actor(&mut v14,v43 + 0x1e98,&mut v10);
      if v14 != 0xff { // branch-flip
        v79 = ((v126 as u64) >> 8) as [u8; 7];
        v78 = v126 as u8;
        v81 = ((v127 as u64) >> 8) as [u8; 7];
        v80 = v127 as u8;
        v83 = ((v128 as u64) >> 8) as [u8; 7];
        v82 = v128 as u8;
        v85 = ((v129 as u64) >> 8) as [u8; 7];
        v84 = v129 as u8;
        v87 = ((v130 as u64) >> 8) as [u8; 7];
        v86 = v130 as u8;
        v89 = ((v131 as u64) >> 8) as [u8; 7];
        v88 = v131 as u8;
        v92 = ((v132 as u64) >> 0x28) as [u8; 3];
        v91 = ((v132 as u64) >> 8) as i32;
        v90 = v132 as u8;
        v93 = v133;
        v64 = ((v120 as [u8; 7]) >> 8) as [u8; 6];
        v63 = v120 as u8;
        v10 = v14;
        v65 = ((v121 as u64) >> 8) as [u8; 7];
        v13 = v121 as u8;
        v67 = ((v122 as u64) >> 8) as [u8; 7];
        v66 = v122 as u8;
        v69 = ((v123 as u64) >> 8) as [u8; 7];
        v68 = v123 as u8;
        v73 = SUB167(v124._0_16_,9);
        v72 = SUB161(v124._0_16_,8);
        v71 = SUB167(v124._0_16_,1);
        v70 = SUB161(v124._0_16_,0);
        v77 = SUB167(v125._0_16_,9);
        v76 = SUB161(v125._0_16_,8);
        v75 = SUB164(v125._0_16_,4);
        v74 = SUB164(v125._0_16_,0);
        v4._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v43 + 0x16d0,&mut v10);
        if SUB168(v4._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_103ae4838 */ panic!("kuna: unstructured goto to label_103ae4838");
        }
        v5._0_16_ = __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapjNtNtCs5yj3heXl1W2_12delta_common13comment_index23CommentSummaryPlacementE10lookup_keyB1h_(*((v43 + 0x1d10) as *mut u64),SUB168(v4._0_16_,8));
        if SUB168(v5._0_16_,0) != 0 {
          /* kuna: unstructured goto to label_103ae4838 */ panic!("kuna: unstructured goto to label_103ae4838");
        }
        v54 = (*((SUB168(v5._0_16_,8) + 0x50) as *mut i64) == SUB168(v4._0_16_,8)) as u32;
        v37 = *((v43 + 0x22a0) as *mut u8);
      }
      else {
// label_103ae4838:
        v54 = 0;
        v37 = *((v43 + 0x22a0) as *mut u8);
      }
      if v37 != 0x1 {
        /* kuna: unstructured goto to label_103ae4934 */ panic!("kuna: unstructured goto to label_103ae4934");
      }
// label_103ae4848:
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot13trailer_actor(&mut v10,v43);
      if v10 != 0x1 {
        /* kuna: unstructured goto to label_103ae4934 */ panic!("kuna: unstructured goto to label_103ae4934");
      }
      if *v40 == 0x2 {
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v10,v43);
        v48 = __RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun25active_composer_for_actor(v43 + 0x1e98,&mut v10);
        if (v48 != 0 && (*((v48 + 0x108) as *mut u64) <= *((v48 + 0x100) as *mut u64))) {
          /* kuna: unstructured goto to label_103ae48b0 */ panic!("kuna: unstructured goto to label_103ae48b0");
        }
        /* kuna: unstructured goto to label_103ae4934 */ panic!("kuna: unstructured goto to label_103ae4934");
      }
      v48 = v43 + 0x1590;
      if *((v43 + 0x1690) as *mut u64) < *((v43 + 0x1698) as *mut u64) {
        /* kuna: unstructured goto to label_103ae4934 */ panic!("kuna: unstructured goto to label_103ae4934");
      }
// label_103ae48b0:
      if *((v48 + 0x135) as *mut u8) & 1 == 0 {
        /* kuna: unstructured goto to label_103ae4934 */ panic!("kuna: unstructured goto to label_103ae4934");
      }
      v53 = __RINvMs0_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB6_19ComposerPlaceholder5plainReEB8_(0x10829c924,0x60) as *mut u64;
      v48 = *((v43 + 0x2238) as *mut i64);
      v134._0_16_ = *((v48 + 0x86c) as *mut [u8; 16]);
      v135 = *((v48 + 0x35c) as *mut u64);
      v136 = *((v48 + 0x364) as *mut u64);
      v42 = 1;
      v58 = *((v43 + 0x2294) as *mut u32);
      if *((v43 + 0x20c0) as *mut u8) != 0x19 {
        /* kuna: unstructured goto to label_103ae4980 */ panic!("kuna: unstructured goto to label_103ae4980");
      }
// label_103ae4904:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v3,v43 + 0x20c0);
    }
    else {
      v54 = 1;
      if *((v43 + 0x22a0) as *mut u8) == 0x1 {
        /* kuna: unstructured goto to label_103ae4848 */ panic!("kuna: unstructured goto to label_103ae4848");
      }
// label_103ae4934:
      if v54 & __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(v43) != 0 { // branch-flip
        v53 = core::ptr::null_mut__;
      }
      else {
        v53 = *((v43 + 0x2248) as *mut *mut u64);
        if (v53 != core::ptr::null_mut__ && (v59 = *v53, *v53 = v59 + 1, 0xffffffffffffffff <= v59)) {
          (*(SoftwareBreakpoint(1,0x103ae5420) as *mut *const ()))();
          return;
        }
      }
      v42 = 0;
      v58 = *((v43 + 0x2294) as *mut u32);
      if *((v43 + 0x20c0) as *mut u8) == 0x19 {
        /* kuna: unstructured goto to label_103ae4904 */ panic!("kuna: unstructured goto to label_103ae4904");
      }
// label_103ae4980:
      v3._0_16_ = *((v43 + 0x20c0) as *mut [u8; 16]);
      v103._0_8_ = *((v43 + 0x20d0) as *mut u64);
    }
    v65 = SUB167(v3._0_16_,9);
    v13 = SUB161(v3._0_16_,8);
    v64 = SUB166(v3._0_16_,2);
    v63 = SUB161(v3._0_16_,1);
    v10 = SUB161(v3._0_16_,0);
    v67 = SUB167(v103._0_16_,1);
    v66 = SUB161(v103._0_16_,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
    if v28 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
// label_103ae5410:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1420);
      (*(SoftwareBreakpoint(1,0x103ae5420) as *mut *const ()))();
      return;
    }
    v4[1] = v63;
    v4[0] = v10;
    v4._2_6_ = v64;
    v4[8] = v13;
    v4._9_7_ = v65;
    *v28 = 1;
    v28[1] = 1;
    *(&mut v28[2] as *mut [u8; 16]) = v4._0_16_;
    v28[4] = CONCAT71(v67,v66);
    v28[5] = v53 as u64;
    *(&mut v28[6] as *mut u32) = v42;
    *((v28 as i64 + 0x34) as *mut u64) = v134._0_8_;
    *((v28 as i64 + 0x3c) as *mut u64) = v134._8_8_;
    v5._8_8_ = v136;
    v5._0_8_ = v135;
    *((v28 as i64 + 0x44) as *mut [u8; 16]) = v5._0_16_;
    *((v28 as i64 + 0x54) as *mut u32) = v58;
    v140 = 0x109764ea8;
    v16 = core::ptr::null_mut__;
    v17 = 0;
    v137 = 8;
    v139 = v28;
    v138 = 0;
    v144 = 1;
    v143 = *((v43 + 0x22a4) as *mut u8);
    v142 = v57; // branch-flip
    if v54 != 0 {
// label_103ae4d48:
      if v24 {
        /* kuna: unstructured goto to label_103ae4d50 */ panic!("kuna: unstructured goto to label_103ae4d50");
      }
// label_103ae4f6c:
      v54 = 0;
      v25 = 0;
      v48 = *((v43 + 0x2230) as *mut i64);
      if *((v48 + 0x10) as *mut i64) == 2 || *((v48 + 200) as *mut u8) != 0x2 {
        /* kuna: unstructured goto to label_103ae4f8c */ panic!("kuna: unstructured goto to label_103ae4f8c");
      }
// label_103ae4e50:
      v59 = v60;
      v30 = v23;
      v44 = *((v48 + 0xd0) as *mut u64);
      if v44 == __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45) {
        v54 = (v54 | v30 as u32 ^ 1 | (v59 != v44) as u32) & 1;
      }
      if v54 != 0 {
        /* kuna: unstructured goto to label_103ae4f94 */ panic!("kuna: unstructured goto to label_103ae4f94");
      }
    }
    else {
      v145._0_16_ = v20._0_16_;
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,v43 + 0x1db0);
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v10,v43);
      v36 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1420,8) as *mut ();
      if v29 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103ae5410 */ panic!("kuna: unstructured goto to label_103ae5410");
      }
      memcpy(v29,&mut v10,0x1420);
      v105 = v145._0_8_ as *mut u64;
      v106 = v145._8_8_;
      v107 = v146;
      v108 = v147;
      v109 = v148;
      v110 = v149;
      v111 = v150;
      v112 = v151;
      v3._8_8_ = v167 as u64;
      v3._0_8_ = v15;
      v103._8_8_ = v169;
      v103._0_8_ = v168 as u64;
      v113 = 1;
      v104 = v29;
      v114 = 0;
      v115 = v36;
      v53 = *((v43 + 0x2240) as *mut *mut u64);
      if v53 != core::ptr::null_mut__ { // branch-flip
        v59 = *v53;
        *v53 = v59 + 1;
        if 0xffffffffffffffff <= v59 {
          (*(SoftwareBreakpoint(1,0x103ae5420) as *mut *const ()))();
          return;
        }
        v114 = *((v43 + 0x2240) as *mut u64);
      }
      else {
        v114 = 0;
      }
      v161 = v147;
      v162 = v148;
      v163 = v149;
      v164 = v150;
      v153 = v15;
      v154 = v167 as u64;
      v155 = v168 as u64;
      v156 = v169;
      v157 = v104;
      v158 = v145._0_8_;
      v159 = v145._8_8_;
      v160 = v146;
      v165._8_8_ = 1;
      v165._0_8_ = v151;
      v166._8_8_ = v115;
      v166._0_8_ = v114;
      if *((v43 + 0x22a1) as *mut u8) & 1 == 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe8,8) as *mut i64;
        if v27 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe8);
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109764cb0);
        }
        *v27 = 1;
        v27[1] = 1;
        v27[2] = dat_107397510;
        v27[3] = dat_107397518;
        v27[0x10] = v164;
        v27[0x11] = v165._0_8_;
        v27[0x12] = v165._8_8_;
        v27[0x13] = v166._0_8_;
        v27[0x14] = v166._8_8_;
        v27[8] = v156;
        v27[9] = v157 as i64;
        v27[10] = v158;
        v27[0xb] = v159;
        v27[0xc] = v160;
        v27[0xd] = v161;
        v27[0xe] = v162;
        v27[0xf] = v163;
        v7._8_8_ = v155;
        v7._0_8_ = v154;
        v6._8_8_ = v153;
        v6._0_8_ = v152;
        *(&mut v27[4] as *mut [u8; 16]) = v6._0_16_;
        *(&mut v27[6] as *mut [u8; 16]) = v7._0_16_;
        *(&mut v27[0x15] as *mut u8) = 0xff;
        if (v16 != core::ptr::null_mut__ && (v48 = *v16, *v16 = v48 + -1, v48 + -1 == 0)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtCslcihR9Z1ZAY_8document13GutterMetricsQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB2a_3app3AppEEp6OutputNtNtB2a_7element10AnyElementEL_E9drop_slowB1q_(&mut v16);
        }
        v16 = v27;
        v141 = 0x109753cb8;
        /* kuna: unstructured goto to label_103ae4d48 */ panic!("kuna: unstructured goto to label_103ae4d48");
      }
      v48 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45);
      if *((v43 + 0x22a1) as *mut u8) & 1 != 0 { // branch-flip
        v36 = *((a2 as i64 + 0x318) as *mut u64);
        if v48 != __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v36) {
          v48 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v36,v48);
        }
        v87 = ((v162 as u64) >> 8) as [u8; 7];
        v86 = v162 as u8;
        v89 = ((v163 as u64) >> 8) as [u8; 7];
        v88 = v163 as u8;
        v92 = ((v164 as u64) >> 0x28) as [u8; 3];
        v91 = ((v164 as u64) >> 8) as i32;
        v90 = v164 as u8;
        v93 = v165._0_8_;
        v94 = v165._8_8_;
        v95 = v166._0_8_;
        v73 = ((v155 as u64) >> 8) as [u8; 7];
        v72 = v155 as u8;
        v71 = ((v154 as u64) >> 8) as [u8; 7];
        v70 = v154 as u8;
        v75 = ((v156 as u64) >> 0x20) as u32;
        v74 = v156 as u32;
        v77 = ((v157 as u64) >> 8) as [u8; 7];
        v76 = SUB81(v157,0);
        v99 = *((v43 + 0x2290) as *mut u32);
        v79 = (v158 >> 8) as [u8; 7];
        v78 = v158 as u8;
        v81 = ((v159 as u64) >> 8) as [u8; 7];
        v80 = v159 as u8;
        v85 = ((v161 as u64) >> 8) as [u8; 7];
        v84 = v161 as u8;
        v83 = ((v160 as u64) >> 8) as [u8; 7];
        v82 = v160 as u8;
        v96 = v166._8_8_;
        v65 = ((dat_107397518 as u64) >> 8) as [u8; 7];
        v13 = dat_107397518 as u8;
        v64 = ((dat_107397510 as u64) >> 0x10) as [u8; 6];
        v63 = ((dat_107397510 as u64) >> 8) as u8;
        v10 = dat_107397510 as u8;
        v69 = ((v153 as u64) >> 8) as [u8; 7];
        v68 = v153 as u8;
        v67 = ((v152 as u64) >> 8) as [u8; 7];
        v66 = v152 as u8;
        v97 = 0xff;
        __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder18block_element_implNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementNCNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB1Y_23ThreadFormatterSnapshot14declare_avatar0EB20_(a2,v48,v48,&mut v10,0,1);
      }
      else {
        v87 = ((v162 as u64) >> 8) as [u8; 7];
        v86 = v162 as u8;
        v89 = ((v163 as u64) >> 8) as [u8; 7];
        v88 = v163 as u8;
        v92 = ((v164 as u64) >> 0x28) as [u8; 3];
        v91 = ((v164 as u64) >> 8) as i32;
        v90 = v164 as u8;
        v93 = v165._0_8_;
        v94 = v165._8_8_;
        v95 = v166._0_8_;
        v73 = ((v155 as u64) >> 8) as [u8; 7];
        v72 = v155 as u8;
        v71 = ((v154 as u64) >> 8) as [u8; 7];
        v70 = v154 as u8;
        v75 = ((v156 as u64) >> 0x20) as u32;
        v74 = v156 as u32;
        v77 = ((v157 as u64) >> 8) as [u8; 7];
        v76 = SUB81(v157,0);
        v81 = ((v159 as u64) >> 8) as [u8; 7];
        v80 = v159 as u8;
        v79 = (v158 >> 8) as [u8; 7];
        v78 = v158 as u8;
        v85 = ((v161 as u64) >> 8) as [u8; 7];
        v84 = v161 as u8;
        v83 = ((v160 as u64) >> 8) as [u8; 7];
        v82 = v160 as u8;
        v96 = v166._8_8_;
        v65 = ((dat_107397518 as u64) >> 8) as [u8; 7];
        v13 = dat_107397518 as u8;
        v64 = ((dat_107397510 as u64) >> 0x10) as [u8; 6];
        v63 = ((dat_107397510 as u64) >> 8) as u8;
        v10 = dat_107397510 as u8;
        v69 = ((v153 as u64) >> 8) as [u8; 7];
        v68 = v153 as u8;
        v67 = ((v152 as u64) >> 8) as [u8; 7];
        v66 = v152 as u8;
        v97 = 0xff;
        __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder17gutter_decorationNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementNCNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB1X_23ThreadFormatterSnapshot14declare_avatars_0EB1Z_(a2,v48,&mut v10);
      }
      if !v24 {
        /* kuna: unstructured goto to label_103ae4f6c */ panic!("kuna: unstructured goto to label_103ae4f6c");
      }
// label_103ae4d50:
      v30 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45);
      v48 = v117;
      v59 = v30 - (v30 != 0) as u64;
      v30 = *((v43 + 0x1568) as *mut i64);
      v44 = *((v43 + 0x1570) as *mut u64);
      if v44 != 0 { // branch-flip
        if v44 != 1 { // branch-flip
          v49 = 0;
          v35 = v44;
          loop {
            v1 = (v35 >> 1) + v49;
            if *((v30 + v1 * 0x10 + 8) as *mut u64) <= v59 {
              v49 = v1;
            }
            v35 -= v35 >> 1;
            if !(1 < v35) {
              break;
            }
          }
        }
        else {
          v49 = 0;
        }
        if *((v30 + v49 * 0x10 + 8) as *mut u64) <= v59 {
          v49 += 1;
        }
        if (v44 <= v49 || (v53 = (v30 + v49 * 0x10) as *mut u64, v59 < *v53 || v53[1] <= v59)) {
          /* kuna: unstructured goto to label_103ae4dec */ panic!("kuna: unstructured goto to label_103ae4dec");
        }
        v54 = 0;
        v25 = 0;
        v48 = *((v43 + 0x2230) as *mut i64);
        if *((v48 + 0x10) as *mut i64) != 2 && *((v48 + 200) as *mut u8) == 0x2 {
          /* kuna: unstructured goto to label_103ae4e50 */ panic!("kuna: unstructured goto to label_103ae4e50");
        }
      }
      else {
// label_103ae4dec:
        if v12 != 1 { // branch-flip
          v48 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v45,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45));
          v25 = v48 == __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45);
        }
        else {
          v25 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v45,v117) == v48;
        }
        v54 = v25 as u32;
        v48 = *((v43 + 0x2230) as *mut i64);
        if !(*((v48 + 0x10) as *mut i64) == 2 || *((v48 + 200) as *mut u8) != 0x2) {
          /* kuna: unstructured goto to label_103ae4e50 */ panic!("kuna: unstructured goto to label_103ae4e50");
        }
      }
// label_103ae4f8c:
      if v25 != 0 {
// label_103ae4f94:
        v144 &= 0xff00;
      }
    }
    __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder7trailer(a2,&mut v17);
    v37 = *v40;
    v48 = v33;
    if v37 == 0x2 {
      /* kuna: unstructured goto to label_103ae5018 */ panic!("kuna: unstructured goto to label_103ae5018");
    }
// label_103ae4fbc:
    v10 = *v31;
    if v10 == 0xff {
      /* kuna: unstructured goto to label_103ae5018 */ panic!("kuna: unstructured goto to label_103ae5018");
    }
    v93 = *((v43 + 0x1608) as *mut i64);
    v92 = ((*((v43 + 0x1600) as *mut u64) as u64) >> 0x28) as [u8; 3];
    v91 = ((*((v43 + 0x1600) as *mut u64) as u64) >> 8) as i32;
    v80 = ((*((v43 + 0x15d1) as *mut u64) as u64) >> 0x38) as u8;
    v79 = *((v43 + 0x15d1) as *mut u64) as [u8; 7];
    v82 = ((*((v43 + 0x15d9) as *mut u64) as u64) >> 0x38) as u8;
    v81 = *((v43 + 0x15d9) as *mut u64) as [u8; 7];
    v84 = ((*((v43 + 0x15e1) as *mut u64) as u64) >> 0x38) as u8;
    v83 = *((v43 + 0x15e1) as *mut u64) as [u8; 7];
    v86 = ((*((v43 + 0x15e9) as *mut u64) as u64) >> 0x38) as u8;
    v85 = *((v43 + 0x15e9) as *mut u64) as [u8; 7];
    v88 = ((*((v43 + 0x15f1) as *mut u64) as u64) >> 0x38) as u8;
    v87 = *((v43 + 0x15f1) as *mut u64) as [u8; 7];
    v90 = ((*((v43 + 0x15f9) as *mut u64) as u64) >> 0x38) as u8;
    v89 = *((v43 + 0x15f9) as *mut u64) as [u8; 7];
    v36 = *((v43 + 0x1591) as *mut u64);
    v13 = ((v36 as u64) >> 0x38) as u8;
    v64 = ((v36 as u64) >> 8) as [u8; 6];
    v63 = v36 as u8;
    v66 = ((*((v43 + 0x1599) as *mut u64) as u64) >> 0x38) as u8;
    v65 = *((v43 + 0x1599) as *mut u64) as [u8; 7];
    v68 = ((*((v43 + 0x15a1) as *mut u64) as u64) >> 0x38) as u8;
    v67 = *((v43 + 0x15a1) as *mut u64) as [u8; 7];
    v70 = ((*((v43 + 0x15a9) as *mut u64) as u64) >> 0x38) as u8;
    v69 = *((v43 + 0x15a9) as *mut u64) as [u8; 7];
    v4._0_16_ = *((v43 + 0x15b1) as *mut [u8; 16]);
    v36 = *((v43 + 0x15c1) as *mut u64);
    v74._0_1_ = SUB161(v4._0_16_,0xf);
    v73 = SUB167(v4._0_16_,8);
    v72 = SUB161(v4._0_16_,7);
    v71 = SUB167(v4._0_16_,0);
    v76 = ((v36 as u64) >> 0x38) as u8;
    v75 = ((v36 as u64) >> 0x18) as u32;
    v74._1_3_ = v36 as [u8; 3];
    v78 = ((*((v43 + 0x15c9) as *mut u64) as u64) >> 0x38) as u8;
    v77 = *((v43 + 0x15c9) as *mut u64) as [u8; 7];
  }
// label_103ae5010:
  if (v37 != 0x2 && (v47 & 1 == 0)) {
    __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder10retain_row(a2,*((v43 + 0x1698) as *mut u64));
    v48 = v34;
  }
  if v12 != 1 { // branch-flip
// label_103ae5174:
    if *v40 != 0x2 { // branch-flip
      v47 = SUB164(v8._0_16_,0) & v47 & 1;
// label_103ae519c:
      if v47 != 0 {
        /* kuna: unstructured goto to label_103ae51a0 */ panic!("kuna: unstructured goto to label_103ae51a0");
      }
    }
    else if (SUB164(v8._0_16_,0) & v47 & 1 != 0 || (*((v43 + 0x2008) as *mut u8) != 0xff)) {
// label_103ae51a0:
      v117 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v45,v48);
      __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder10retain_row(a2,v117); // crossjump-dupe
    }
  }
  else {
    v38 = *((v43 + 0x1568) as *mut i64);
    v59 = *((v43 + 0x1570) as *mut u64);
    v48 = v117;
    if v59 != 0 {
      if v59 != 1 { // branch-flip
        v44 = 0;
        v49 = v59;
        loop {
          v35 = (v49 >> 1) + v44;
          if *((v38 + v35 * 0x10 + 8) as *mut u64) <= v116 {
            v44 = v35;
          }
          v49 -= v49 >> 1;
          if !(1 < v49) {
            break;
          }
        }
      }
      else {
        v44 = 0;
      }
      if *((v38 + v44 * 0x10 + 8) as *mut u64) <= v116 {
        v44 += 1;
      }
      if (v44 < v59 && (v53 = (v38 + v44 * 0x10) as *mut u64, *v53 <= v116 && v116 < v53[1])) {
        /* kuna: unstructured goto to label_103ae5174 */ panic!("kuna: unstructured goto to label_103ae5174");
      }
    }
    if !v24 {
      /* kuna: unstructured goto to label_103ae519c */ panic!("kuna: unstructured goto to label_103ae519c");
    }
    __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder10retain_row(a2,v117);
  }
  v59 = *((v43 + 0x2258) as *mut u64);
  v28 = *((v43 + 0x2250) as *mut *mut u64);
  if *((v43 + 0x2280) as *mut u64) <= 2 {
    v59 = *((v43 + 0x2280) as *mut u64);
    v28 = (v43 + 0x2250) as *mut u64;
  }
  if v59 != 0 {
    v51 = &mut v28[v59 * 3];
    loop {
      __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder9read_only(a2,*v28,v28[1],*(&mut v28[2] as *mut u8),*((v28 as i64 + 0x11) as *mut u8),*((v28 as i64 + 0x12) as *mut u8));
      v28 = &mut v28[3];
      if !(v28 != v51) {
        break;
      }
    }
  }
  if *((v43 + 0x1430) as *mut i64) == 1 {
    __RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder4omit(a2,0,*((v43 + 0x1438) as *mut u64),1);
  }
  if *((v43 + 0x2008) as *mut u8) != 0xff { // branch-flip
    v20._8_8_ = *((v43 + 0x2088) as *mut u64);
    v20._0_8_ = 1;
    v48 = *((v43 + 0x2238) as *mut i64);
    v38 = *((v43 + 0x1430) as *mut i64);
  }
  else {
    v31 = (v43 + 0x1ec8) as *mut u8;
    if *((v43 + 0x1f65) as *mut u8) != 0x1 { // branch-flip
      if *((v43 + 0x2005) as *mut u8) != 0x2 { // branch-flip
        v31 = (v43 + 0x1f68) as *mut u8;
      }
      else if *((v43 + 0x1f65) as *mut u8) == 0x2 {
        v8._8_8_ = 0;
        v8._0_8_ = v31 as u64;
        v20._0_16_ = v8._0_16_ << 0x40;
        v48 = *((v43 + 0x2238) as *mut i64);
        v38 = *((v43 + 0x1430) as *mut i64);
        /* kuna: unstructured goto to label_103ae52a0 */ panic!("kuna: unstructured goto to label_103ae52a0");
      }
      v40 = &mut v31[0x80];
    }
    else {
      v40 = (v43 + 0x1f48) as *mut u8;
    }
    v20._1_7_ = 0;
    v20[0] = *v31 != 0xff;
    v20._8_8_ = *(v40 as *mut u64);
    v48 = *((v43 + 0x2238) as *mut i64);
    v38 = *((v43 + 0x1430) as *mut i64);
  }
// label_103ae52a0:
  if v38 != 1 { // branch-flip
    v36 = 0;
  }
  else {
    v36 = *((v43 + 0x1438) as *mut u64);
  }
  __RNvNtCs5yj3heXl1W2_12delta_common16thread_formatter18format_skill_links(v43 + 0x16d0,0,v48 + 0x10,v43 + 0x20d8,v36,a2);
  v22 = SUB168(__RNvMs1_CslcihR9Z1ZAY_8documentNtB5_15DocumentBuilder5scope(a2),8);
  if *((v43 + 0x1450) as *mut i64) != -1 { // branch-flip
    v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v45,v43 + 0x14a8);
    v19 = SUB168(v8._0_16_,8);
    if SUB168(v8._0_16_,0) & 1 == 0 {
      v19 = 0;
    }
  }
  else {
    v19 = 0;
  }
  v15 = v43;
  v3._8_8_ = &mut v19 as u64;
  v3._0_8_ = &mut v18 as u64;
  v103._8_8_ = &mut v21 as u64;
  v103._0_8_ = v20 as u64;
  v105 = &mut v22;
  v167 = &mut v10;
  v168 = &mut v23;
  v104 = a1 as *mut ();
  v106 = v45;
  v169 = v45;
  __RINvMs1_CslcihR9Z1ZAY_8documentNtB6_15DocumentBuilder5itemsINtNtCs5yj3heXl1W2_12delta_common16thread_formatter16ThreadFormatItemNtBY_11ThreadEventEINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvBY_25merge_thread_format_itemsB22_IB2m_NCNvMs3_BY_NtBY_23ThreadFormatterSnapshot31redaction_render_spans_in_range0ENtBY_13GroupedEventsIB2m_NCINvBY_20merge_ordered_eventsB22_INtNtNtB2s_8adapters3map3MapINtNtB6d_6filter6FilterIB69_IB2m_NCNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB7f_11CowBTreeMapjNtNtB10_13comment_index23CommentSummaryPlacementE30iter_from_key_with_predecessor0ENCNvMs_B8q_NtB8q_24CommentSummaryPlacements11from_offset0ENCNCNvB41_6formatsn_0s_0ENCBaH_s0_0EINtNtB2u_6option8IntoIterTINtNtNtB2u_3ops5range5RangejEB22_EEE0ENCBaH_s3_0NvBY_40thread_event_formats_interior_redactionsE0ENCBaJ_sn_0NCBaJ_so_0EB10_(a2,v3,&mut v15);
  return;
}