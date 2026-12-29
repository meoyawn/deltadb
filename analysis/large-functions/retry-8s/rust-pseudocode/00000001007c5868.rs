// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1007c5868; symbol: __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands18render_thread_tree

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands18render_thread_tree(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: u64, mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut [u8; 16], mut a6: *mut [u8; 16], mut a7: *mut [u8; 16], mut a8: *mut *mut *mut [u8; 16], mut a9: u8) // return-dupe
{
  let mut v1: u32; // w24 | w8
  let mut v2: u8; // stack - 0x218 | w23
  let mut v3: u8; // stack - 0x217 | w24
  let mut v4: *mut u8; // tmp
  let mut v5: [u8; 16]; // d1 | q0 | q1 | ram 0x10952dbb0 | ram 0x10952dbb8 | stack - 0x2c0 | stack - 0x398 | stack - 0x3a0
  let mut v6: [u8; 16]; // q0 | stack - 0x280 | stack - 0x288 | x8
  let mut v7: [u8; 16]; // d0 | q0 | q1 | stack - 0x140 | stack - 0x208 | stack - 0x210 | stack - 0x267 | stack - 0x268 | stack - 0x270 | w8 | w9 | x0 | x1 | x10 | x11 | x19 | x21 | x8
  let mut v8: [u8; 16]; // d0 | q0 | q1 | stack - 0x1f8 | stack - 0x200 | stack - 0x251 | stack - 0x252 | stack - 0x253 | stack - 0x254 | stack - 0x255 | stack - 0x256 | stack - 0x257 | stack - 0x258 | stack - 0x25c | stack - 0x260 | x0 | x20 | x24 | x8 | x9
  let mut v9: [u8; 16]; // q1 | stack - 0xb0
  let mut v10: [u8; 16]; // d0 | q0 | q1 | stack - 0x138 | stack - 0x13c | stack - 0x140 | stack - 0x188 | stack - 0x190 | x10 | x8 | x9
  let mut v11: [u8; 16]; // q0 | stack - 0xd7 | stack - 0xd8 | stack - 0xde | stack - 0xdf | stack - 0xe0
  let mut v12: [u8; 16]; // tmp
  let mut v13: u32; // stack - 0x260
  let mut v14: u64; // stack - 0x13c | stack - 0x140 | stack - 0x207 | w8 | w9
  let mut v15: *mut [u8; 16]; // d0 | stack - 0x270 | stack - 0x90 | x1 | x10 | x19 | x23 | x8
  let mut v16: u8; // stack - 0xe0 | w8
  let mut v17: *mut i64; // d0 | ram 0x10952dba0 | stack - 0x320 | stack - 0x390 | x10 | x21 | x22 | x9
  let mut v18: *mut *mut [u8; 16]; // stack - 0x300 | x0
  let mut v19: i64; // d0 | stack - 0x340 | x1
  let mut v20: i64; // stack - 0x288 | x1 | x8
  let mut v21: [u8; 8]; // stack - 0x257 | stack - 0x258 | stack - 0x267 | stack - 0x268
  let mut v22: *mut *mut [u8; 16]; // d1 | stack - 0x1e0 | stack - 0x240 | x1
  let mut v23: [u8; 16]; // q0 | q1 | ram 0x10952dba8 | stack - 0x2d0 | stack - 0x388 | x9
  let mut v24: *mut [u8; 16]; // stack - 0x3b0 | stack - 0xf8 | x20
  let mut v25: *mut [u8; 16]; // d0 | stack - 0x90 | x1 | x11 | x8 | x9
  let mut v26: *mut [u8; 16]; // stack - 0x2e8 | x8
  let mut v27: *mut [u8; 16]; // stack - 0x1a8 | x1 | x20 | x8
  let mut v28: u8; // stack - 0x218 | w23
  let mut v29: u8; // stack - 0x217 | w24
  let mut v30: u8; // stack - 0x216
  let mut v31: i64; // stack - 0x2a0 | x8
  let mut v32: [u8; 17]; // stack - 0x71
  let mut v33: bool; // tmpzr | w20 | zr
  let mut v34: bool; // tmpzr
  let mut v35: i32; // w0 | w24 | w8
  let mut v36: u64; // d1 | x0 | x11 | x15 | x16
  let mut v37: *mut [u8; 16]; // stack - 0x1a0 | x0 | x28
  let mut v38: *mut [u8; 16]; // stack - 0x3c8 | x0 | x19 | x20 | x22 | x26
  let mut v39: *mut u32; // x0
  let mut v40: *mut [u8; 16]; // stack - 0x358 | stack - 0x3e8 | x0 | x19 | x22 | x3 | x8
  let mut v41: *mut (); // stack - 0x260 | x0 | x22 | x26
  let mut v42: *mut [u8; 16]; // stack - 0x210 | stack - 0x350 | stack - 0x360 | x0 | x1 | x12 | x19 | x27 | x28 | x6 | x8
  let mut v43: *mut [u8; 16]; // x1
  let mut v44: *mut [u8; 16]; // stack - 0x1a0 | stack - 0x1a8 | stack - 0x200 | stack - 0x260 | stack - 0x270 | stack - 0x358 | stack - 0x88 | stack - 0xf0 | x0 | x11 | x19 | x22 | x26 | x27 | x3 | x8
  let mut v45: i64; // d0 | q1 | ram 0x10952dbb8 | stack - 0x208 | stack - 0x278 | stack - 0x290 | stack - 0x308 | stack - 0x398 | x0 | x1 | x19 | x20 | x21 | x26 | x8
  let mut v46: *mut u64; // x8 | x9
  let mut v47: *mut u64; // x0 | x10 | x20 | x21 | x8
  let mut v48: u8; // b0 | d0 | h0 | h1 | s0 | w11
  let mut v49: u8; // b0 | d0 | h0 | s0 | w11
  let mut v50: u64; // x15
  let mut v51: *mut [u8; 16]; // stack - 0x88 | stack - 0xf0 | x0 | x19 | x26
  let mut v52: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x220 | stack - 0x2d8 | stack - 0x350 | stack - 0x368 | stack - 0x3b0 | stack - 0x3c8 | stack - 0x3d8 | stack - 0xf8 | x0 | x1 | x19 | x2 | x20 | x22 | x24 | x25 | x26 | x28 | x5 | x6 | x8
  let mut v53: *mut [u8; 16]; // stack - 0x3b0 | stack - 0x3c8 | stack - 0x3d8 | stack - 0xf8 | x2 | x20 | x22 | x26
  let mut v54: *mut *mut *mut [u8; 16]; // stack - 0x380 | stack - 0x3a8 | x0 | x19 | x20 | x21
  let mut v55: *mut *const (); // stack - 0x228 | x21
  let mut v56: *mut i64; // d0 | ram 0x10952dba0 | stack - 0x320 | stack - 0x390 | x10 | x21 | x22
  let mut v57: *mut *mut *mut [u8; 16]; // stack - 0x260 | stack - 0x380 | stack - 0x3a8 | stack - 0xe0 | x0 | x19 | x20 | x21 | x27
  let mut v58: *mut *const (); // stack - 0x1c0 | stack - 0x3c8 | x22
  let mut v59: *mut i64; // x22
  let mut v60: *mut i64; // x22
  let mut v61: *mut [u8; 16]; // stack - 0x260 | stack - 0x270 | stack - 0x2d8 | stack - 0x348 | x0 | x23
  let mut v62: u32; // w24
  let mut v63: *mut [u8; 16]; // stack - 0x368 | x0 | x24 | x26 | x5 | x8
  let mut v64: u64; // d0 | d1 | ram 0x10952dbb0 | stack - 0x140 | stack - 0x3a0 | stack - 0xe0 | x0 | x10 | x20 | x24 | x8
  let mut v65: u64; // d1 | d2 | x1 | x12 | x14 | x24 | x8
  let mut v66: *mut [u8; 16]; // stack - 0x350 | x1 | x20 | x25 | x28 | x6 | x8
  let mut v67: *mut [u8; 16]; // stack - 0x258 | stack - 0x268 | stack - 0x3b8 | stack - 0xf0 | x0 | x19 | x25 | x26 | x4
  let mut v68: i64; // d0 | d1 | stack - 0x278 | x15 | x25 | x27 | x28 | x8
  let mut v69: u64; // q0 | ram 0x10952dba8 | stack - 0x198 | stack - 0x258 | stack - 0x268 | stack - 0x318 | stack - 0x388 | stack - 0x80 | stack - 0xe8 | x19 | x21 | x22 | x27 | x9
  let mut v70: [u8; 16]; // d0 | q0 | stack - 0x250 | stack - 0x257 | stack - 0xc0 | stack - 0xc7 | x1:x0
  let mut v71: u8; // b1 | w14
  let mut v72: i64; // d1 | stack - 0x290 | x20
  let mut v73: u8; // s1
  let mut v74: u8; // s1
  let mut v75: u8; // d1
  let mut v76: u8; // d1
  let mut v77: u8; // d1
  let mut v78: u8; // d1
  let mut v79: u64; // d2 | q0 | stack - 0x25f | x28
  let mut v80: i64; // stack - 0x3f0 | x8
  let mut v81: *mut [u8; 16]; // stack - 0x358 | stack - 0x3e8 | x19 | x22 | x3 | x8
  let mut v82: *mut [u8; 16]; // stack - 0x3c8 | x1 | x20 | x21 | x22 | x26 | x9
  let mut v83: u8; // stack + 0x0 | stack - 0x3bc | w8
  let mut v84: *mut [u8; 16]; // stack - 0x3b8 | x26 | x4
  let mut v85: u64; // d1 | ram 0x10952dbb0 | stack - 0x3a0
  let mut v86: i64; // q1 | ram 0x10952dbb8 | stack - 0x398
  let mut v87: *mut i64; // d0 | ram 0x10952dba0 | stack - 0x390
  let mut v88: u64; // q0 | ram 0x10952dba8 | stack - 0x388
  let mut v89: *mut *mut *mut [u8; 16]; // stack - 0x380 | x0 | x19 | x20 | x21
  let mut v90: *mut [u8; 16]; // stack - 0x350 | x1 | x28 | x6 | x8
  let mut v91: *mut [u8; 16]; // stack - 0x348 | x23 | x8 | x9
  let mut v92: u64; // q0 | stack - 0x338
  let mut v93: i64; // stack - 0x330 | x8
  let mut v94: u64; // q0 | ram 0x10952dba8 | stack - 0x318 | stack - 0x388 | x19 | x9
  let mut v95: u64; // d1 | ram 0x10952dbb0 | stack - 0x310 | stack - 0x3a0
  let mut v96: i64; // q1 | ram 0x10952dbb8 | stack - 0x308 | stack - 0x398 | x20 | x8
  let mut v97: *mut *mut [u8; 16]; // stack - 0x2f8 | x1
  let mut v98: i64; // stack - 0x2e0 | x8 | x9
  let mut v99: *mut [u8; 16]; // stack - 0x2d8 | x19 | x22 | x23 | x8
  let mut v100: *mut *mut [u8; 16]; // stack - 0x2b0 | x0
  let mut v101: *mut *mut [u8; 16]; // stack - 0x2a8 | x1
  let mut v102: i64; // stack - 0x298 | x8
  let mut v103: i64; // stack - 0x290 | x19 | x20 | x8
  let mut v104: i64; // stack - 0x280 | x8
  let mut v105: i64; // stack - 0x278 | x21 | x28 | x8
  let mut v106: u8; // stack - 0x258 | stack - 0x268 | w8
  let mut v107: [u8; 7]; // stack - 0x257 | stack - 0x267
  let mut v108: u32; // stack - 0x260
  let mut v109: i32; // stack - 0x25c
  let mut v110: *mut *mut *mut [u8; 16]; // d0 | stack - 0x1f0 | stack - 0x250
  let mut v111: u8; // stack - 0x248
  let mut v112: [u8; 7]; // stack - 0x247
  let mut v113: *mut *const (); // q1 | stack - 0x1d8 | stack - 0x238
  let mut v114: *mut u8; // d0 | stack - 0x1d0 | stack - 0x230 | x8
  let mut v115: *mut *const (); // q0 | stack - 0x228 | x21 | x3
  let mut v116: *mut [u8; 16]; // d1 | stack - 0x220 | x20 | x4
  let mut v117: [u8; 5]; // stack - 0x215
  let mut v118: *mut *mut *mut [u8; 16]; // d0 | d1 | q1 | stack - 0x1f0 | stack - 0x250 | stack - 0x400 | stack - 0xc8 | stack - 0xe0 | x10 | x8
  let mut v119: *mut *const (); // q0 | q1 | stack - 0x1e8 | stack - 0x248 | stack - 0xd8
  let mut v120: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x1e0 | stack - 0x240 | x8
  let mut v121: *mut *const (); // q0 | q1 | stack - 0x1d8 | stack - 0x238 | x13
  let mut v122: *mut u8; // d0 | stack - 0x1d0 | stack - 0x230 | x8 | x9
  let mut v123: *mut *const (); // q0 | stack - 0x1c8 | stack - 0x228 | x8
  let mut v124: *mut [u8; 16]; // d0 | d1 | stack - 0x1c0 | stack - 0x220
  let mut v125: *mut *const (); // q0 | q1 | stack - 0x1b8
  let mut v126: *mut [u8; 16]; // stack - 0x1a0 | x0 | x19 | x28 | x8
  let mut v127: u64; // stack - 0x198 | x21 | x8 | x9
  let mut v128: [u8; 16]; // q0 | stack - 0x130 | stack - 0x180 | x8
  let mut v129: u64; // d0 | stack - 0x120 | stack - 0x170
  let mut v130: u64; // q0 | stack - 0x118 | stack - 0x168
  let mut v131: u64; // d1 | stack - 0x110 | stack - 0x160
  let mut v132: *mut *mut [u8; 16]; // q1 | stack - 0x108 | stack - 0x158
  let mut v133: *mut *mut [u8; 16]; // stack - 0x100 | stack - 0x150 | x8
  let mut v134: *mut u32; // stack - 0x138 | x0 | x1 | x9
  let mut v135: u64; // stack - 0x130 | stack - 0x180 | x8
  let mut v136: *mut i64; // d0 | ram 0x10952dba0 | stack - 0x128 | stack - 0x390
  let mut v137: u64; // d0 | q0 | ram 0x10952dba8 | stack - 0x120 | stack - 0x388
  let mut v138: [u8; 16]; // d1 | q0 | q1 | ram 0x10952dbb0 | ram 0x10952dbb8 | stack - 0x118 | stack - 0x398 | stack - 0x3a0
  let mut v139: *mut *mut [u8; 16]; // q1 | stack - 0x108 | x0
  let mut v140: *mut *mut [u8; 16]; // stack - 0x100 | x1 | x8
  let mut v141: *mut [u8; 16]; // stack - 0xf0 | x0 | x19 | x26
  let mut v142: u64; // stack - 0xe8 | x27
  let mut v143: u8; // stack - 0xdf | w8
  let mut v144: [u8; 6]; // stack - 0xde
  let mut v145: u8; // stack - 0xd8 | w8
  let mut v146: [u8; 7]; // stack - 0xd7
  let mut v147: u8; // stack - 0xd0
  let mut v148: [u8; 7]; // stack - 0xcf
  let mut v149: u8; // stack - 0xc8
  let mut v150: [u8; 7]; // stack - 0xc7
  let mut v151: *mut *const (); // stack - 0x1e8 | stack - 0xc0
  let mut v152: u8; // stack - 0xb8
  let mut v153: [u8; 7]; // stack - 0xb7
  let mut v154: *mut *const (); // stack - 0x1c8 | stack - 0xa0 | x8
  let mut v155: *mut [u8; 16]; // q0 | stack - 0x268 | stack - 0x88 | x0 | x19 | x9
  let mut v156: u64; // stack - 0x258 | stack - 0x260 | stack - 0x268 | stack - 0x80 | x21 | x8
  
  __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands10tree_label(&mut v15);
  v7._0_8_ = *(*a1 as *mut *mut u64);
  v7._8_8_ = *(&mut (*a1)[8] as *mut *mut *const ());
  v8._0_16_ = a1[1];
  v119 = SUB168(a1[2],8);
  v118 = SUB168(a1[2],0);
  v64 = 0x1077816b5;
  v33 = __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands17is_current_thread(v7,a4,a5) == 0;
  if v33 {
    v64 = 1;
  }
  v134 = 0xa as *mut u32;
  if v33 {
    v134 = core::ptr::null_mut__;
  }
  v14._4_4_ = SUB84((v64 as u64) >> 0x20,0);
  v14._0_4_ = SUB84(v64,0);
  v7._8_8_ = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7._0_8_ = a1 as *mut u64;
  v8._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v8._0_8_ = &mut v15;
  v119 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v118 = &mut v14 as *mut *mut *mut [u8; 16];
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x10935a8fb,v7);
  if v15 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v107,v106),v15,1);
  }
  v19 = CONCAT62(v144,CONCAT11(v143,v16));
  v92 = CONCAT71(v146,v145);
  v93 = CONCAT71(v148,v147);
  v58 = a4 as *mut *const (); // branch-flip
  if a4 != core::ptr::null_mut__ {
    v7._0_16_ = *a1;
    v8._0_16_ = a1[1];
    v119 = SUB168(a1[2],8);
    v118 = SUB168(a1[2],0);
    v144 = 0;
    v143 = b'\0';
    v16 = 0;
    v146 = 0;
    v145 = 0x1;
    v148 = 0;
    v147 = 0;
    v108 = 0x60000020;
    v109 = 0;
    v15 = &mut v16 as *mut [u8; 16];
    v107 = 0x10952f2;
    v106 = 0xd8;
    v44 = &mut v15 as *mut [u8; 16];
    v52 = a3;
    v54 = &mut v14 as *mut *mut *mut [u8; 16];
    v42 = a7;
    if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v7,&mut v15) != 0 {
      /* kuna: unstructured goto to label_1007c7230 */ panic!("kuna: unstructured goto to label_1007c7230");
    }
    v45 = CONCAT62(v144,CONCAT11(v143,v16));
    v54 = CONCAT71(v146,v145) as *mut *mut *mut [u8; 16];
    if CONCAT71(v148,v147) as *mut [u8; 16] != a5 { // branch-flip
      v33 = 0;
    }
    else {
      v33 = memcmp(v54,a4,a5 as u64) == 0;
    }
    if v45 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v45,1);
    }
    v40 = a4;
    if !v33 {
      v52 = (a7 as i64 * 0x120) as *mut [u8; 16];
      v58 = 0x1 as *mut *const ();
      v61 = &mut v16 as *mut [u8; 16];
      v44 = a4;
      v63 = a6;
      loop {
        if v52 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1007c5abc */ panic!("kuna: unstructured goto to label_1007c5abc");
        }
        v7._0_16_ = *v63;
        v8._0_16_ = v63[1];
        v119 = SUB168(v63[2],8);
        v118 = SUB168(v63[2],0);
        v144 = 0;
        v143 = b'\0';
        v16 = 0;
        v146 = 0;
        v145 = 0x1;
        v148 = 0;
        v147 = 0;
        v108 = 0x60000020;
        v109 = 0;
        v107 = 0x10952f2;
        v106 = 0xd8;
        v15 = v61;
        if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v7,&mut v15) != 0 {
          /* kuna: unstructured goto to label_1007c7230 */ panic!("kuna: unstructured goto to label_1007c7230");
        }
        v44 = CONCAT62(v144,CONCAT11(v143,v16)) as *mut [u8; 16];
        v54 = CONCAT71(v146,v145) as *mut *mut *mut [u8; 16];
        if CONCAT71(v148,v147) as *mut [u8; 16] != a5 { // branch-flip
          v66 = core::ptr::null_mut__;
        }
        else {
          v66 = ((memcmp(v54,a4,a5 as u64) == 0) as u64) as *mut [u8; 16];
        }
        if v44 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v44,1);
        }
        v63 = &mut v63[0x12];
        v52 = &mut v52[-0x12];
        if !(v66 as i32 == 0) {
          break;
        }
      }
    }
  }
  else {
// label_1007c5abc:
    v40 = core::ptr::null_mut__;
  }
  v89 = (*dat_1099fcff8)() as *mut *mut *mut [u8; 16];
  if *(&mut v89[2] as *mut u8) != 0x1 { // branch-flip
    v70._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v97 = SUB168(v70._0_16_,8);
    v18 = SUB168(v70._0_16_,0);
    v89[1] = v97;
    *(&mut v89[2] as *mut u8) = 1;
  }
  else {
    v18 = *v89;
    v97 = v89[1];
  }
  *v89 = (v18 as i64 + 1) as *mut *mut [u8; 16];
  v45 = dat_10952dbb8;
  v64 = dat_10952dbb0;
  v69 = dat_10952dba8;
  v56 = dat_10952dba0;
  v85 = dat_10952dbb0;
  v86 = dat_10952dbb8;
  v87 = dat_10952dba0;
  v88 = dat_10952dba8;
  v17 = dat_10952dba0;
  v94 = dat_10952dba8;
  v95 = dat_10952dbb0;
  v96 = dat_10952dbb8;
  if a7 != core::ptr::null_mut__ { // branch-flip
    v58 = core::ptr::null_mut__;
    v61 = 0x8 as *mut [u8; 16];
    v52 = a6;
    loop {
      v106 = v52[0xf][0];
      if v106 != 0x2 { // branch-flip
        v15 = *(&mut v52[0xe][8] as *mut *mut [u8; 16]);
        v79 = *(&mut v52[0xf][9] as *mut u64);
        v108._0_1_ = ((*(&mut v52[0xf][1] as *mut u64) as u64) >> 0x38) as u8;
        v107 = SUB87(*(&mut v52[0xf][1] as *mut u64),0);
        v21[0] = ((v79 as u64) >> 0x38) as u8;
        v109 = ((v79 as u64) >> 0x18) as i32;
        v108._1_3_ = v79 as [u8; 3];
        v112 = ((*(v52[0x11] as *mut u64) as u64) >> 8) as [u8; 7];
        v70._0_16_ = *(&mut v52[0x10][1] as *mut [u8; 16]);
        v111 = SUB161(v70._0_16_,0xf);
        v110 = SUB168(v70._0_16_,7);
        v21._1_7_ = SUB167(v70._0_16_,0);
      }
      else {
        v15 = *(*a1 as *mut *mut [u8; 16]);
        v107 = SUB87((*(&mut (*a1)[8] as *mut u64) as u64) >> 8,0);
        v106 = *(&mut (*a1)[8] as *mut u64) as u8;
        v109 = ((*(a1[1] as *mut u64) as u64) >> 0x20) as i32;
        v108 = *(a1[1] as *mut u64) as u32;
        v21._1_7_ = SUB87((*(&mut a1[1][8] as *mut u64) as u64) >> 8,0);
        v21[0] = *(&mut a1[1][8] as *mut u64) as u8;
        v70._0_16_ = a1[2];
        v112 = SUB167(v70._0_16_,9);
        v111 = SUB161(v70._0_16_,8);
        v110 = SUB168(v70._0_16_,0);
      }
      __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdINtNtCshxvaOLs88l5_5alloc3vec3VecjENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryCs8hsSsqM5tuH_9delta_app(v7,&mut v17,&mut v15);
      if v7[8] != 0x2 { // branch-flip
        v14._4_3_ = SUB163(v7._0_16_,0xd);
        v144 = SUB86((v118 as u64) >> 0x10,0);
        v143 = ((v118 as u64) >> 8) as u8;
        v16 = v118 as u8;
        v146 = SUB87((v119 as u64) >> 8,0);
        v145 = v119 as u8;
        v44 = *v120;
        v42 = v120[1];
        v65 = v42 as u64 & v121 as u64;
        v68 = *(&mut (*v44)[v65] as *mut i64);
        v36 = CONCAT17(-(v68 < 0),CONCAT16(-((((v68 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v68 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v68 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v68 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v68 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v68 as u64) >> 8) as u8) < b'\0'),-((v68 as u8) < b'\0'))))))));
        if v36 == 0 {
          v68 = 8;
          loop {
            v65 = v65 + v68 & v42 as u64;
            v72 = *(&mut (*v44)[v65] as *mut i64);
            v36 = CONCAT17(-(v72 < 0),CONCAT16(-((((v72 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v72 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v72 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v72 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v72 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v72 as u64) >> 8) as u8) < b'\0'),-((v72 as u8) < b'\0'))))))));
            v68 += 8;
            if !(v36 == 0) {
              break;
            }
          }
        }
        v36 = (v36 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v36 & 0x5555555555555555) << 1;
        v36 = (v36 & 0xcccccccccccccccc) >> 2 | (v36 & 0x3333333333333333) << 2;
        v36 = (v36 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v36 & 0xf0f0f0f0f0f0f0f) << 4;
        v36 = (v36 & 0xff00ff00ff00ff00) >> 8 | (v36 & 0xff00ff00ff00ff) << 8;
        v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
        v36 = v65 + ((LZCOUNT(v36 >> 0x20 | v36 << 0x20) as u64) >> 3) & v42 as u64;
        v65 = ((*v44)[v36] as u8) as u64;
        if b'\0' <= ((*v44)[v36] as u8) {
          v68 = *(*v44 as *mut i64);
          v65 = CONCAT17(-(v68 < 0),CONCAT16(-((((v68 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v68 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v68 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v68 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v68 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v68 as u64) >> 8) as u8) < b'\0'),-((v68 as u8) < b'\0'))))))));
          v65 = (v65 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v65 & 0x5555555555555555) << 1;
          v65 = (v65 & 0xcccccccccccccccc) >> 2 | (v65 & 0x3333333333333333) << 2;
          v65 = (v65 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v65 & 0xf0f0f0f0f0f0f0f) << 4;
          v65 = (v65 & 0xff00ff00ff00ff00) >> 8 | (v65 & 0xff00ff00ff00ff) << 8;
          v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
          v36 = (LZCOUNT(v65 >> 0x20 | v65 << 0x20) as u64) >> 3;
          v65 = ((*v44)[v36] as u8) as u64;
        }
        v71 = ((v121 as u64) >> 0x38) as u8;
        (*v44)[v36] = v71 >> 1;
        (*v44)[(v36 - 8 & v42 as u64) + 8] = v71 >> 1;
        v63 = (v44 as i64 + v36 * -0x48) as *mut [u8; 16];
        *(&mut v63[-5][8] as *mut *mut u64) = v7._0_8_;
        v63[-4][0] = v7[8];
        *(&mut v63[-4][1] as *mut u32) = v7._9_4_;
        *(&mut v63[-4][4] as *mut i32) = SUB164(v7._0_16_,0xc);
        *(&mut v63[-4][8] as *mut *mut *mut [u8; 16]) = v8._0_8_;
        *(v63[-3] as *mut *mut *const ()) = v8._8_8_;
        *(&mut v63[-3][8] as *mut *mut *mut *mut [u8; 16]) = v118;
        *(v63[-2] as *mut *mut *const ()) = v119;
        *(&mut v63[-2][8] as *mut u64) = 0;
        *(v63[-1] as *mut u64) = 8;
        *(&mut v63[-1][8] as *mut u64) = 0;
        v70._0_8_ = v120[2] as i64 - (v65 & 1);
        v70._8_8_ = &mut (*v120[3])[1];
        *(&mut v120[2] as *mut [u8; 16]) = v70._0_16_;
        v68 = *(&mut v63[-1][8] as *mut i64);
        v14._0_4_ = v7._9_4_;
        if v68 == *(&mut v63[-2][8] as *mut i64) {
// label_1007c5b4c:
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecjE8grow_oneCs3pIKjI4cEDT_11apply_patch();
        }
      }
      else {
        v68 = *(&mut (*((v8._0_8_ as i64 + -0x10) as *mut [u8; 16]))[8] as *mut i64);
        v63 = v8._0_8_ as *mut [u8; 16];
        if v68 == *(&mut (*((v8._0_8_ as i64 + -0x20) as *mut [u8; 16]))[8] as *mut i64) {
          /* kuna: unstructured goto to label_1007c5b4c */ panic!("kuna: unstructured goto to label_1007c5b4c");
        }
      }
      *((*(v63[-1] as *mut i64) + v68 * 8) as *mut *mut *const ()) = v58;
      v52 = &mut v52[0x12];
      v58 = &mut (*(v58 as *mut [u8; 16]))[1] as *mut [u8; 16];
      *(&mut v63[-1][8] as *mut i64) = v68 + 1;
      if !(v52 != &mut a6[a7 as i64 * 0x12]) {
        break;
      }
    }
    v26 = core::ptr::null_mut__;
    v98 = 8;
    v99 = core::ptr::null_mut__;
    if v96 != 0 {
      v36 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(&mut v18,a1);
      v68 = 0;
      v48 = (v36 >> 0x39) as u8;
      v71 = (*a1)[8];
      v36 &= v94;
      v79 = *((v17 as i64 + v36) as *mut u64);
      v65 = CONCAT17(-(((v79 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v79 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v79 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v79 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v79 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v79 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v79 as u64) >> 8) as u8 == v48),-(v79 as u8 == v48))))))));
      loop {
        v65 &= 0x8080808080808080;
        if v65 != 0 {
          if v71 & 1 != 0 { // branch-flip
            loop {
              v50 = (v65 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v65 >> 7 & 0xff00ff00ff00ff) << 8;
              v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
              v52 = &mut v17[(v36 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v94) * -9] as *mut [u8; 16];
              if ((*(&mut a1[2][8] as *mut i64) == *(v52[-2] as *mut i64) && *(a1[2] as *mut i64) == *(&mut v52[-3][8] as *mut i64) && (*(*a1 as *mut i64) == *(&mut v52[-5][8] as *mut i64))) && ((v52[-4][0] == v71 && (*(&mut a1[1][1] as *mut i64) == *(&mut v52[-4][9] as *mut i64) && *(&mut (*a1)[9] as *mut i64) == *(&mut v52[-4][1] as *mut i64))))) {
                /* kuna: unstructured goto to label_1007c6d24 */ panic!("kuna: unstructured goto to label_1007c6d24");
              }
              v65 = v65 - 1 & v65;
              if !(v65 != 0) {
                break;
              }
            }
          }
          else {
            loop {
              v50 = (v65 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v65 >> 7 & 0xff00ff00ff00ff) << 8;
              v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
              v52 = &mut v17[(v36 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v94) * -9] as *mut [u8; 16];
              if (((*(&mut a1[2][8] as *mut i64) == *(v52[-2] as *mut i64) && *(a1[2] as *mut i64) == *(&mut v52[-3][8] as *mut i64) && (*(*a1 as *mut i64) == *(&mut v52[-5][8] as *mut i64))) && (v52[-4][0] == v71)) && ((*(&mut (*a1)[9] as *mut i64) == *(&mut v52[-4][1] as *mut i64) && *(&mut a1[1][1] as *mut i64) == *(&mut v52[-4][9] as *mut i64)) && *(&mut a1[1][9] as *mut i32) == *(&mut v52[-3][1] as *mut i32))) {
                /* kuna: unstructured goto to label_1007c6d24 */ panic!("kuna: unstructured goto to label_1007c6d24");
              }
              v65 = v65 - 1 & v65;
              if !(v65 != 0) {
                break;
              }
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v79 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v79 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v79 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v79 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v79 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v79 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v79 as u64) >> 8) as u8 == 0xff),-(v79 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v68 += 8;
        v36 = v36 + v68 & v94;
        v79 = *((v17 as i64 + v36) as *mut u64);
        v65 = CONCAT17(-(((v79 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v79 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v79 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v79 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v79 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v79 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v79 as u64) >> 8) as u8 == v48),-(v79 as u8 == v48))))))));
      }
    }
  }
  else {
    v26 = core::ptr::null_mut__;
    v98 = 8;
    v99 = core::ptr::null_mut__;
  }
  /* kuna: unstructured goto to label_1007c5e9c */ panic!("kuna: unstructured goto to label_1007c5e9c");
// label_1007c6d24:
  if *(&mut v52[-1][8] as *mut i64) != 0 {
    v61 = (*(&mut v52[-1][8] as *mut i64) * 8 + -8) as *mut [u8; 16];
    v68 = *(v52[-1] as *mut i64);
    v63 = core::ptr::null_mut__;
    v62 = 0;
    loop {
      v67 = (((v61 as u64) >> 3) + 1) as *mut [u8; 16];
      v44 = *(&mut v52[-1][8] as *mut *mut [u8; 16]);
      v58 = (0x10778ce88 as *mut [u8; 16]) as *mut *const ();
      if v67 != v44 {
        v58 = (0x1077816c9 as *mut [u8; 16]) as *mut *const ();
      }
      v51 = 0x4 as *mut [u8; 16];
      if v67 != v44 {
        v51 = 0x6 as *mut [u8; 16];
      }
      v79 = *(&mut (*v61)[v68] as *mut u64);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u64;
      v1 = 0;
      if v47 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007c7478 */ panic!("kuna: unstructured goto to label_1007c7478");
      }
      v46 = 0x1077816cf as *mut u64;
      if v67 != v44 {
        v46 = 0x1077816bf as *mut u64;
      }
      *v47 = *v46;
      *(&mut v47[1] as *mut u16) = *(&mut v46[1] as *mut u16);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1) as *mut ();
      if v41 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007c7484 */ panic!("kuna: unstructured goto to label_1007c7484");
      }
      memcpy(v41,v58,v51 as u64);
      v58 = v99 as *mut *const ();
      if v99 == v26 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemE8grow_oneCs8hsSsqM5tuH_9delta_app(&mut v26);
      }
      v46 = (v98 + v58 as i64 * 0x38) as *mut u64;
      *v46 = 10;
      v46[1] = v47 as u64;
      v46[2] = 10;
      v46[3] = v79;
      v46[4] = v51 as u64;
      v46[5] = v41 as u64;
      v46[6] = v51 as u64;
      v99 = &mut (*(v58 as *mut [u8; 16]))[1] as *mut [u8; 16];
      v61 = &mut v61[-1][8] as *mut [u8; 16];
      if !(v61 != 0xfffffffffffffff8 as *mut [u8; 16]) {
        break;
      }
    }
  }
// label_1007c5e9c:
  if *(&mut v89[2] as *mut u8) != 0x1 { // branch-flip
    v70._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v101 = SUB168(v70._0_16_,8);
    v100 = SUB168(v70._0_16_,0);
    v89[1] = v101;
    *(&mut v89[2] as *mut u8) = 1;
  }
  else {
    v100 = *v89;
    v101 = v89[1];
  }
  v83 = a9;
  *v89 = (v100 as i64 + 1) as *mut *mut [u8; 16];
  v5._8_8_ = v45;
  v5._0_8_ = v64;
  v23._8_8_ = v69;
  v23._0_8_ = v56 as u64;
  v31 = 0;
  v102 = 8;
  v103 = 0;
  v80 = v93 + 0x100;
  v7._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7._0_8_ = &mut v19;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v20,0x10935a902,v7);
  v66 = core::ptr::null_mut__;
  v54 = core::ptr::null_mut__;
// label_1007c5f30:
  v62 = v63 as u32;
  v42 = a1; // branch-flip
  v81 = v40;
  v84 = a5;
  v90 = a7;
  if v99 != core::ptr::null_mut__ {
    v99 = &mut v99[-1][0xf] as *mut [u8; 16];
    v47 = (v98 + v99 as i64 * 0x38) as *mut u64;
    v44 = *v47 as *mut [u8; 16];
    if v44 == 0xffffffffffffffff as *mut [u8; 16] {
      /* kuna: unstructured goto to label_1007c5f68 */ panic!("kuna: unstructured goto to label_1007c5f68");
    }
    v37 = v47[1] as *mut [u8; 16];
    v127 = v47[2];
    v67 = v47[3] as *mut [u8; 16];
    v53 = v47[4] as *mut [u8; 16];
    v69 = v47[6];
    v51 = v47[5] as *mut [u8; 16];
  }
  else {
// label_1007c5f68:
    v52 = v66;
    if v66 <= a7 {
      v52 = a7;
    }
    v51 = &mut a6[v66 as i64 * 0x12 + -0x12];
    loop {
      v67 = v66;
      if v52 == v67 {
        v57 = v54;
        v66 = v52;
        v67 = a5;
        /* kuna: unstructured goto to label_1007c6964 */ panic!("kuna: unstructured goto to label_1007c6964");
      }
      v66 = &mut (*v67)[1] as *mut [u8; 16];
      v51 = &mut v51[0x12];
      if !(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE12contains_keyBO_ECs8hsSsqM5tuH_9delta_app(v23,v51) & 1 != 0) {
        break;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut [u8; 16];
    v44 = v51;
    if v37 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1007c74a0 */ panic!("kuna: unstructured goto to label_1007c74a0");
    }
    *(*v37 as *mut u64) = 0x208094e28094e23f;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut [u8; 16];
    if v38 == core::ptr::null_mut__ {
// label_1007c746c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
      v1 = v62;
      /* kuna: unstructured goto to label_1007c7478 */ panic!("kuna: unstructured goto to label_1007c7478");
    }
    *(*v38 as *mut u32) = 0x20202020;
    v53 = 0x4 as *mut [u8; 16];
    v127 = 8;
    v44 = 0x8 as *mut [u8; 16];
    v69 = 4;
    v51 = v38;
  }
  v52 = v53;
  v27 = v44;
  v126 = v37;
  v24 = v53;
  v141 = v51;
  v142 = v69;
  if v67 < a7 {
    v38 = &mut a6[v67 as i64 * 0x12];
    v7._0_16_ = *v38;
    v8._0_16_ = v38[1];
    v119 = SUB168(v38[2],8);
    v118 = SUB168(v38[2],0);
    v58 = v38 as *mut *const ();
    if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs8hsSsqM5tuH_9delta_app(v23,v7) & 1 == 0 {
      v82 = v38;
      if v96 != 0 {
        v36 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(&mut v18,v38);
        v56 = v17;
        v45 = 0;
        v49 = (v36 >> 0x39) as u8;
        v36 &= v94;
        v4 = (v17 as i64 + v36) as *mut u8;
        v71 = *v4;
        v48 = v4[1];
        v73 = v4[2];
        v74 = v4[3];
        v75 = v4[4];
        v76 = v4[5];
        v77 = v4[6];
        v78 = v4[7];
        v65 = CONCAT17(-(v78 == v49),CONCAT16(-(v77 == v49),CONCAT15(-(v76 == v49),CONCAT14(-(v75 == v49),CONCAT13(-(v74 == v49),CONCAT12(-(v73 == v49),CONCAT11(-(v48 == v49),-(v71 == v49))))))));
        loop {
          v65 &= 0x8080808080808080;
          v52 = v38;
          if v65 != 0 {
            loop {
              v50 = (v65 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v65 >> 7 & 0xff00ff00ff00ff) << 8;
              v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
              v50 = v36 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v94;
              if ((*(&mut v38[2][8] as *mut i64) == v17[v50 * -9 + -4] && *(v38[2] as *mut i64) == v17[v50 * -9 + -5] && (*(*v38 as *mut i64) == v17[v50 * -9 + -9])) && ((*v38)[8] == *(&mut v17[v50 * -9 + -8] as *mut u8))) {
                if (*v38)[8] != b'\0' { // branch-flip
                  if *(&mut v38[1][1] as *mut i64) == *((v17 as i64 + v50 * -0x48 + -0x37) as *mut i64) && *(&mut (*v38)[9] as *mut i64) == *((v17 as i64 + v50 * -0x48 + -0x3f) as *mut i64) {
// label_1007c61ac:
                    if v17[v50 * -9 + -1] == 0 {
                      /* kuna: unstructured goto to label_1007c6360 */ panic!("kuna: unstructured goto to label_1007c6360");
                    }
                    v91 = v17[v50 * -9 + -2] as *mut [u8; 16];
                    v52 = (v17[v50 * -9 + -1] * 8 + -8) as *mut [u8; 16];
                    /* kuna: unstructured goto to label_1007c61d8 */ panic!("kuna: unstructured goto to label_1007c61d8");
                  }
                }
                else if (*(&mut (*v38)[9] as *mut i64) == *((v17 as i64 + v50 * -0x48 + -0x3f) as *mut i64) && *(&mut v38[1][1] as *mut i64) == *((v17 as i64 + v50 * -0x48 + -0x37) as *mut i64)) && *(&mut v38[1][9] as *mut i32) == *((v17 as i64 + v50 * -0x48 + -0x2f) as *mut i32) {
                  /* kuna: unstructured goto to label_1007c61ac */ panic!("kuna: unstructured goto to label_1007c61ac");
                }
              }
              v65 = v65 - 1 & v65;
              if !(v65 != 0) {
                break;
              }
            }
          }
          if NEON_umaxv(CONCAT17(-(v78 == 0xff),CONCAT16(-(v77 == 0xff),CONCAT15(-(v76 == 0xff),CONCAT14(-(v75 == 0xff),CONCAT13(-(v74 == 0xff),CONCAT12(-(v73 == 0xff),CONCAT11(-(v48 == 0xff),-(v71 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v45 += 8;
          v36 = v36 + v45 & v94;
          v4 = (v17 as i64 + v36) as *mut u8;
          v71 = *v4;
          v48 = v4[1];
          v73 = v4[2];
          v74 = v4[3];
          v75 = v4[4];
          v76 = v4[5];
          v77 = v4[6];
          v78 = v4[7];
          v65 = CONCAT17(-(v78 == v49),CONCAT16(-(v77 == v49),CONCAT15(-(v76 == v49),CONCAT14(-(v75 == v49),CONCAT13(-(v74 == v49),CONCAT12(-(v73 == v49),CONCAT11(-(v48 == v49),-(v71 == v49))))))));
        }
      }
      /* kuna: unstructured goto to label_1007c6360 */ panic!("kuna: unstructured goto to label_1007c6360");
    }
    /* kuna: unstructured goto to label_1007c637c */ panic!("kuna: unstructured goto to label_1007c637c");
  }
  /* kuna: unstructured goto to label_1007c7490 */ panic!("kuna: unstructured goto to label_1007c7490");
// label_1007c61d8:
  loop {
    v62 = v63 as u32;
    v33 = ((v52 as u64) >> 3) + 1 != v56[v50 * -9 + -1];
    v25 = 0x1077816cf as *mut [u8; 16];
    if v33 {
      v25 = 0x1077816bf as *mut [u8; 16];
    }
    v10._0_8_ = 0x10778ce88;
    if v33 {
      v10._0_8_ = 0x1077816c9;
    }
    v155 = 0xa as *mut [u8; 16];
    v10._8_8_ = 0x4 as *mut u32;
    if v33 {
      v10._8_8_ = 0x6 as *mut u32;
    }
    if 0x20 <= v69 { // branch-flip
      if (__RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v51,v69) as u64) > 0x3f {
        /* kuna: unstructured goto to label_1007c6248 */ panic!("kuna: unstructured goto to label_1007c6248");
      }
// label_1007c6288:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v24);
    }
    else {
      if 0x40 > (__RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case() as u64) {
        /* kuna: unstructured goto to label_1007c6288 */ panic!("kuna: unstructured goto to label_1007c6288");
      }
// label_1007c6248:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
      v67 = v51;
      if v39 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007c746c */ panic!("kuna: unstructured goto to label_1007c746c");
      }
      *v39 = 0x202e2e2e;
      v14._4_4_ = 0;
      v14._0_4_ = 4;
      v134 = v39;
      v135 = 4;
    }
    v63 = *(&mut (*v52)[*v91 as i64] as *mut *mut [u8; 16]);
    v7._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v8._0_8_ = &mut v25;
    v58 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v8._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v7._0_8_ = &mut v14;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v15,0x109358348,v7);
    v7._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7._0_8_ = &mut v14;
    v8._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v8._0_8_ = v10 as *mut *mut [u8; 16];
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x109358348,v7);
    v61 = v99;
    if v99 == v26 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu8MenuItemE8grow_oneCs8hsSsqM5tuH_9delta_app(&mut v26);
    }
    v47 = (v98 + v61 as i64 * 0x38) as *mut u64;
    *v47 = v15 as u64;
    v47[1] = CONCAT71(v107,v106);
    v47[2] = CONCAT44(v109,v108);
    v47[3] = v63 as u64;
    v11[1] = v143;
    v11[0] = v16;
    v11._2_6_ = v144;
    v11[8] = v145;
    v11._9_7_ = v146;
    *(&mut v47[4] as *mut [u8; 16]) = v11._0_16_;
    v47[6] = CONCAT71(v148,v147);
    v99 = &mut (*v61)[1] as *mut [u8; 16];
    if CONCAT44(v14._4_4_,v14._0_4_) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134,CONCAT44(v14._4_4_,v14._0_4_),1);
    }
    v52 = &mut v52[-1][8] as *mut [u8; 16];
    if !(v52 != 0xfffffffffffffff8 as *mut [u8; 16]) {
      break;
    }
  }
// label_1007c6360:
  if v54 < a8 {
    v54 = (v54 as i64 + 1) as *mut *mut *mut [u8; 16];
// label_1007c637c:
    if v53 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v53,1);
    }
    if v27 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126,v27,1);
    }
    /* kuna: unstructured goto to label_1007c5f30 */ panic!("kuna: unstructured goto to label_1007c5f30");
  }
  v144 = 0;
  v143 = b'\0';
  v16 = 0;
  v146 = 0;
  v145 = 0x1;
  v148 = 0;
  v147 = 0;
  v8._0_8_ = 0x60000020 as *mut *mut [u8; 16];
  v7._8_8_ = 0x10952f2d8 as *mut *const ();
  v7._0_8_ = &mut v16 as *mut u64;
  v44 = v51;
  if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v38,v7) != 0 {
    /* kuna: unstructured goto to label_1007c7230 */ panic!("kuna: unstructured goto to label_1007c7230");
  }
  v25 = CONCAT62(v144,CONCAT11(v143,v16)) as *mut [u8; 16];
  v155 = CONCAT71(v146,v145) as *mut [u8; 16];
  v156 = CONCAT71(v148,v147);
  v145 = v38[0xf][0];
  if v145 != 0x2 { // branch-flip
    v64 = *(&mut v38[0xe][8] as *mut u64);
    v144 = SUB86((v64 as u64) >> 0x10,0);
    v143 = ((v64 as u64) >> 8) as u8;
    v16 = v64 as u8;
    v147 = ((*(&mut v38[0xf][1] as *mut u64) as u64) >> 0x38) as u8;
    v146 = SUB87(*(&mut v38[0xf][1] as *mut u64),0);
    v149 = ((*(&mut v38[0xf][9] as *mut u64) as u64) >> 0x38) as u8;
    v148 = *(&mut v38[0xf][9] as *mut u64) as [u8; 7];
    v153 = ((*(v38[0x11] as *mut u64) as u64) >> 8) as [u8; 7];
    v70._0_16_ = *(&mut v38[0x10][1] as *mut [u8; 16]);
    v152 = SUB161(v70._0_16_,0xf);
    v151 = SUB168(v70._0_16_,7);
    v150 = SUB167(v70._0_16_,0);
  }
  else {
    v64 = *(*a1 as *mut u64);
    v144 = SUB86((v64 as u64) >> 0x10,0);
    v143 = ((v64 as u64) >> 8) as u8;
    v16 = v64 as u8;
    v146 = SUB87((*(&mut (*a1)[8] as *mut u64) as u64) >> 8,0);
    v145 = *(&mut (*a1)[8] as *mut u64) as u8;
    v148 = ((*(a1[1] as *mut u64) as u64) >> 8) as [u8; 7];
    v147 = *(a1[1] as *mut u64) as u8;
    v150 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
    v149 = *(&mut a1[1][8] as *mut u64) as u8;
    v70._0_16_ = a1[2];
    v153 = SUB167(v70._0_16_,9);
    v152 = SUB161(v70._0_16_,8);
    v151 = SUB168(v70._0_16_,0);
  }
  v14._4_4_ = 0;
  v14._0_4_ = 0;
  v134 = 0x1 as *mut u32;
  v135 = 0;
  v8._0_8_ = 0x60000020 as *mut *mut [u8; 16];
  v7._8_8_ = 0x10952f2d8 as *mut *const ();
  v7._0_8_ = &mut v14;
  v58 = &mut v14 as *mut [u8; 16];
  if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v16,v7) != 0 {
    /* kuna: unstructured goto to label_1007c7230 */ panic!("kuna: unstructured goto to label_1007c7230");
  }
  v10._0_8_ = CONCAT44(v14._4_4_,v14._0_4_);
  v10._8_8_ = v134;
  v128._0_8_ = v135;
  __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands10tree_label(&mut v14,*(v38[6] as *mut u64),*(&mut v38[6][8] as *mut u64));
  v52 = *((*(v38[3] as *mut i64) * 8 + 0x10778cc30) as *mut *mut [u8; 16]);
  v55 = *((*(v38[3] as *mut i64) * 8 + 0x1095363d0) as *mut *mut *const ());
  v2 = v38[0x11][8];
  v3 = v38[0x11][9];
  v7._0_8_ = *(*v38 as *mut *mut u64);
  v7._8_8_ = *(&mut (*v38)[8] as *mut *mut *const ());
  v8._0_16_ = v38[1];
  v119 = SUB168(v38[2],8);
  v118 = SUB168(v38[2],0);
  v35 = __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands17is_current_thread(v7,a4,a5);
  v15 = v25;
  v107 = SUB87((v155 as u64) >> 8,0);
  v106 = v155 as u8;
  v109 = (v156 >> 0x20) as i32;
  v108 = v156 as u32;
  v30 = v35 as u8;
  v25 = 0x1077816b5 as *mut [u8; 16];
  if v35 == 0 {
    v25 = 0x1 as *mut [u8; 16];
  }
  v155 = 0xa as *mut [u8; 16];
  if v35 == 0 {
    v155 = core::ptr::null_mut__;
  }
  v10._0_8_ = 0x1077816e4;
  if v2 == b'\0' {
    v10._0_8_ = 1;
  }
  v10._8_8_ = 0xb as *mut u32;
  if v2 == b'\0' {
    v10._8_8_ = core::ptr::null_mut__;
  }
  v64 = 0x10776b930;
  if v3 == b'\0' {
    v64 = 1;
  }
  v134 = 0x10 as *mut u32;
  if v3 == b'\0' {
    v134 = core::ptr::null_mut__;
  }
  v14._4_4_ = SUB84((v64 as u64) >> 0x20,0);
  v14._0_4_ = SUB84(v64,0);
  v7._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7._0_8_ = &mut v27 as *mut u64;
  v8._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v8._0_8_ = &mut v15;
  v119 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v120 = &mut v25;
  v121 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v122 = v10;
  v123 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v125 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v115 = v55;
  v116 = v52;
  v28 = v2;
  v29 = v3;
  v118 = &mut v22;
  v124 = v58 as *mut [u8; 16];
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x10935a906,v7);
  v58 = CONCAT62(v144,CONCAT11(v143,v16)) as *mut [u8; 16];
  v61 = CONCAT71(v146,v145) as *mut [u8; 16];
  v69 = CONCAT71(v148,v147);
  if (v127 != 8 || (*(*v126 as *mut i64) != 0x208094e28094e23f)) {
    v63 = core::ptr::null_mut__;
    v82 = v58 as *mut [u8; 16];
    v91 = v61;
    if v83 == 0 {
      /* kuna: unstructured goto to label_1007c6804 */ panic!("kuna: unstructured goto to label_1007c6804");
    }
// label_1007c6620:
    v62 = v63 as u32;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
    if v45 == 0 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v7._8_8_ = v45 as *mut *const ();
    v7._0_8_ = 0x80 as *mut u64;
    v12._8_8_ = 0;
    v12._0_8_ = v8._8_8_ as u64;
    v8._0_16_ = v12._0_16_ << 0x40;
    v14._4_4_ = SUB84((v7 as u64) >> 0x20,0);
    v14._0_4_ = SUB84(v7,0);
    __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs8hsSsqM5tuH_9delta_app(v7,0x10776d7ed,1);
    v143 = 0x1;
    v16 = 0;
    v146 = SUB87((&mut v14 as u64) >> 8,0);
    v145 = &mut v14 as u8;
    __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,_idnameraw_inputinputis_input_completethought_signatureLanguageModelProviderIdstatussynceddiscoveredfailederrorlocalaccountthread_idjoin_iddelta_urlweb_urlmodeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,2,&mut v15);
    if (((v16 & 1 != 0 || (__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,_parent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,9,v21), v16 & 1 != 0)) || (__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v16,_nameraw_inputinputis_input_completethought_signatureLanguageModelProviderIdstatussynceddiscoveredfailederrorlocalaccountthread_idjoin_iddelta_urlweb_urlmodeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,4,&mut v22), v16 & 1 != 0)) || (((__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeReECs8hsSsqM5tuH_9delta_app(&mut v16,_kindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,4,v115,v116), v16 & 1 != 0 || (__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryebECs8hsSsqM5tuH_9delta_app(&mut v16,_archivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,8,&mut v28), v16 & 1 != 0)) || (__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryebECs8hsSsqM5tuH_9delta_app(&mut v16,_agent_spawnedcurrentcreated_at_utcindexIncludeExclude_,0xd,&mut v29), v16 & 1 != 0)))) {
      v64 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value();
      if v7._0_8_ != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
      }
// label_1007c7378:
      v64 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs8hsSsqM5tuH_9delta_app(v64);
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      *(&mut (*a0)[8] as *mut u64) = v64;
      v52 = v53;
      /* kuna: unstructured goto to label_1007c7390 */ panic!("kuna: unstructured goto to label_1007c7390");
    }
    __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryebECs8hsSsqM5tuH_9delta_app(&mut v16,_currentcreated_at_utcindexIncludeExclude_,7,&mut v30);
    if (v16 & 1 == 0 && (v143 != b'\0')) {
      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs8hsSsqM5tuH_9delta_app(*(CONCAT71(v146,v145) as *mut u64),0x10776d7eb,1);
    }
    v64 = v7._8_8_ as u64;
    if v7._0_8_ == 0xffffffffffffffff as *mut u64 {
      /* kuna: unstructured goto to label_1007c7378 */ panic!("kuna: unstructured goto to label_1007c7378");
    }
    v64 = v8._0_8_ as u64;
    if v7._0_8_ != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
    }
    v45 = v64 + 0x60;
    v65 = v45 + v80;
  }
  else {
    v70._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v61,v69);
    v134 = SUB168(v70._0_16_,8);
    v14._4_4_ = SUB164(v70._0_16_,4);
    v14._0_4_ = SUB164(v70._0_16_,0);
    v7._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v7._0_8_ = &mut v14;
    v8._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v8._0_8_ = v21 as *mut *mut [u8; 16];
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x10935a912,v7);
    v82 = CONCAT62(v144,CONCAT11(v143,v16)) as *mut [u8; 16];
    v91 = CONCAT71(v146,v145) as *mut [u8; 16];
    v63 = 0x1 as *mut [u8; 16];
    v69 = CONCAT71(v148,v147);
    if v83 != 0 {
      /* kuna: unstructured goto to label_1007c6620 */ panic!("kuna: unstructured goto to label_1007c6620");
    }
// label_1007c6804:
    v45 = 0;
    v65 = v69 + v105 + 0x50;
  }
  if 0x3000 < v65 {
    /* kuna: unstructured goto to label_1007c7254 */ panic!("kuna: unstructured goto to label_1007c7254");
  }
  if v69 <= ((v20 - v105) as u64) { // branch-flip
    v68 = v105;
    if v69 == 0 {
      /* kuna: unstructured goto to label_1007c684c */ panic!("kuna: unstructured goto to label_1007c684c");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v20,v105,v69,1,1);
  }
  v68 = v105;
  memcpy((v104 + v105) as *mut (),v91,v69);
// label_1007c684c:
  v72 = v103;
  v105 = v68 + v69;
  v119 = CONCAT71(v112,v111) as *mut *const ();
  v118 = v110;
  v120 = v22;
  v121 = v113;
  v125 = CONCAT53(v117,CONCAT12(v30,CONCAT11(v29,v28))) as *mut *const ();
  v122 = v114;
  v123 = v115;
  v124 = v116;
  v7[8] = v106;
  v7._0_8_ = v15 as *mut u64;
  v7._9_7_ = v107;
  v8._4_4_ = v109;
  v8._0_4_ = v108;
  v8[8] = v21[0];
  v8[9] = v21[1];
  v8[10] = v21[2];
  v8[0xb] = v21[3];
  v8[0xc] = v21[4];
  v8[0xd] = v21[5];
  v8[0xe] = v21[6];
  v8[0xf] = v21[7];
  if v103 == v31 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCs8hsSsqM5tuH_9delta_app3app13thread_mounts15DesiredWorktreeE8grow_oneBS_(&mut v31);
  }
  v47 = (v102 + v72 * 0x60) as *mut u64;
  *v47 = v7._0_8_ as u64;
  v47[1] = v7._8_8_ as u64;
  v47[4] = v118 as u64;
  v47[5] = v119 as u64;
  v47[6] = v120 as u64;
  v47[7] = v121 as u64;
  v47[8] = v122 as u64;
  v47[9] = v123 as u64;
  v47[10] = v124 as u64;
  v47[0xb] = v125 as u64;
  *(&mut v47[2] as *mut [u8; 16]) = v8._0_16_;
  v103 = v72 + 1;
  if v82 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v82,1);
  }
  v35 = 0;
  if v58 as *mut [u8; 16] != core::ptr::null_mut__ {
    v35 = v63 as i32;
  }
  if v35 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v58,1);
  }
  if v53 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v53,1);
  }
  if v27 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126,v27,1);
  }
  v80 = v45 + v80;
  v54 = (v54 as i64 + 1) as *mut *mut *mut [u8; 16];
  /* kuna: unstructured goto to label_1007c5f30 */ panic!("kuna: unstructured goto to label_1007c5f30");
// label_1007c7254:
  v62 = v63 as u32;
  v52 = v53;
  if v103 == 0 {
    /* kuna: unstructured goto to label_1007c74b8 */ panic!("kuna: unstructured goto to label_1007c74b8");
  }
  if v82 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v82,1);
  }
  v1 = 0;
  if v58 as *mut [u8; 16] != core::ptr::null_mut__ {
    v1 = v62;
  }
  if v1 & 1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v58,1);
  }
  if v15 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v107,v106),v15,1);
  }
  if CONCAT71(v21._1_7_,v21[0]) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110,CONCAT71(v21._1_7_,v21[0]),1);
  }
  if v22 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v113,v22,1);
  }
  if v53 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v53,1);
  }
  v57 = v54;
  v67 = v84;
  if v27 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126,v27,1);
  }
// label_1007c6964:
  v62 = v63 as u32;
  v44 = 0x60000020 as *mut [u8; 16];
  if v57 < a8 {
    v64 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_tree_cursor_is_beyond_the_end_of_the_treenode_compressed_bytesnode_typesscanned_nodesfile_counttotal_content_bytes_,0x29);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v64;
    /* kuna: unstructured goto to label_1007c7218 */ panic!("kuna: unstructured goto to label_1007c7218");
  }
  v33 = v99 != core::ptr::null_mut__;
  v34 = v66 != v90;
  v52 = ((v33 || v34) as u64) as *mut [u8; 16];
  if v83 & 1 == 0 {
// label_1007c6a64:
    if v33 || v34 {
      v144 = SUB86((v57 as u64) >> 0x10,0);
      v143 = ((v57 as u64) >> 8) as u8;
      v16 = v57 as u8;
      v15 = &mut v16 as *mut [u8; 16];
      v107 = 0x106d3c2;
      v106 = b't';
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10778171a,&mut v15);
      v64 = v7._8_8_ as u64;
      v79 = v8._0_8_ as u64;
      if v8._0_8_ <= ((v20 - v105) as u64) { // branch-flip
        v45 = v105;
        if v8._0_8_ != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1007c6ab0 */ panic!("kuna: unstructured goto to label_1007c6ab0");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v20,v105,v8._0_8_,1,1);
// label_1007c6ab0:
        v45 = v105;
        memcpy((v104 + v105) as *mut (),v64 as *mut (),v79);
      }
      v105 = v45 + v79;
      if v7._0_8_ != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v7._0_8_,1);
      }
    }
    v6._8_8_ = v104;
    v6._0_8_ = v20;
    *a0 = v6._0_16_;
    *(a0[1] as *mut i64) = v105;
    /* kuna: unstructured goto to label_1007c6af4 */ panic!("kuna: unstructured goto to label_1007c6af4");
  }
  if *(&mut v89[2] as *mut u8) != 0x1 { // branch-flip
    v70._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v140 = SUB168(v70._0_16_,8);
    v139 = SUB168(v70._0_16_,0);
    v89[1] = v140;
    *(&mut v89[2] as *mut u8) = 1;
  }
  else {
    v139 = *v89;
    v140 = v89[1];
  }
  *v89 = (v139 as i64 + 1) as *mut *mut [u8; 16];
  v14._4_4_ = 0;
  v14._0_4_ = 0;
  v134 = 0x8 as *mut u32;
  v138._8_8_ = v86;
  v138._0_8_ = v85;
  v137 = v88;
  v136 = v87;
  v135 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut [u8; 16];
  if v40 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1007c74ac */ panic!("kuna: unstructured goto to label_1007c74ac");
  }
  *(&mut (*v40)[3] as *mut u32) = 0x64695f74;
  *(*v40 as *mut u32) = 0x746f6f72;
  v25 = 0x7 as *mut [u8; 16];
  v155 = v40;
  v156 = 7;
  v15 = core::ptr::null_mut__;
  v107 = 0;
  v106 = 0x1;
  v109 = 0;
  v108 = 0;
  v8._0_8_ = 0x60000020 as *mut *mut [u8; 16];
  v7._8_8_ = 0x10952f2d8 as *mut *const ();
  v7._0_8_ = &mut v15 as *mut u64;
  v35 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v42,v7);
  v13 = v108;
  v54 = v89;
  if v35 == 0 {
    v44 = v15;
    v69 = CONCAT44(v109,v108);
    if v109 <= -1 {
      v64 = 0;
// label_1007c6a58:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v64,v69);
      v57 = v89;
      /* kuna: unstructured goto to label_1007c6a64 */ panic!("kuna: unstructured goto to label_1007c6a64");
    }
    v89 = CONCAT71(v107,v106) as *mut *mut *mut [u8; 16];
    if v69 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v64 = 1;
      v62 = 1;
      v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v69,1) as *mut [u8; 16];
      if v61 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1007c6a58 */ panic!("kuna: unstructured goto to label_1007c6a58");
      }
      memcpy(v61,v89,v69);
    }
    else {
      v61 = 0x1 as *mut [u8; 16];
    }
    v15 = 0x8000000000000003 as *mut [u8; 16];
    v107 = SUB87(v69 >> 8,0);
    v106 = v13 as u8;
    v109 = ((v61 as u64) >> 0x20) as i32;
    v108 = SUB84(v61,0);
    v21[0] = v106;
    v21._1_7_ = v107;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v7,&mut v14,&mut v25,&mut v15);
    v144 = SUB166(v7._0_16_,10);
    v143 = SUB161(v7._0_16_,9);
    v16 = SUB161(v7._0_16_,8);
    v146 = SUB167(v8._0_16_,1);
    v145 = SUB161(v8._0_16_,0);
    v148 = SUB167(v8._0_16_,9);
    v147 = SUB161(v8._0_16_,8);
    v150 = ((v118 as u64) >> 8) as [u8; 7];
    v149 = SUB81(v118,0);
    v9._8_8_ = v122 as u64;
    v9._0_8_ = v121 as u64;
    v153 = ((v120 as u64) >> 8) as [u8; 7];
    v152 = SUB81(v120,0);
    v151 = v119;
    v154 = v123;
    if SUB168(v7._0_16_,8) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v16);
    }
    if v44 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v44,1);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut [u8; 16];
    if v44 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
      /* kuna: unstructured goto to label_1007c74e8 */ panic!("kuna: unstructured goto to label_1007c74e8");
    }
    (*v44)[8] = 0x65;
    *(*v44 as *mut u64) = s_107781748._0_8_;
    v24 = 0x9 as *mut [u8; 16];
    v141 = v44;
    v142 = 9;
    __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands10tree_label(&mut v25,a2,a3);
    v69 = v156;
    if 0 <= (v156 as i64) {
      /* kuna: unstructured goto to label_1007c6ee8 */ panic!("kuna: unstructured goto to label_1007c6ee8");
    }
    v61 = core::ptr::null_mut__;
    /* kuna: unstructured goto to label_1007c6edc */ panic!("kuna: unstructured goto to label_1007c6edc");
  }
// label_1007c7230:
  v53 = v52;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107782916,0x37,v32,0x1095337f8,0x1095352a8);
  /* kuna: unstructured goto to label_1007c7254 */ panic!("kuna: unstructured goto to label_1007c7254");
  loop {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v61 = 0x1 as *mut [u8; 16];
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v69,1) as *mut ();
    if v41 != core::ptr::null_mut__ {
      break;
    }
// label_1007c6edc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v61,v69);
// label_1007c6ee8:
    v51 = v155;
    if v69 == 0 {
      v41 = 0x1 as *mut ();
      /* kuna: unstructured goto to label_1007c6f20 */ panic!("kuna: unstructured goto to label_1007c6f20");
    }
  }
  memcpy(v41,v51,v69);
// label_1007c6f20:
  v15 = 0x8000000000000003 as *mut [u8; 16];
  v107 = SUB87(v69 >> 8,0);
  v106 = v69 as u8;
  v109 = ((v41 as u64) >> 0x20) as i32;
  v108 = SUB84(v41,0);
  v21[0] = v106;
  v21._1_7_ = v107;
  __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v7,&mut v14,&mut v24,&mut v15);
  v144 = SUB166(v7._0_16_,10);
  v143 = SUB161(v7._0_16_,9);
  v16 = SUB161(v7._0_16_,8);
  v146 = SUB167(v8._0_16_,1);
  v145 = SUB161(v8._0_16_,0);
  v148 = SUB167(v8._0_16_,9);
  v147 = SUB161(v8._0_16_,8);
  v150 = ((v118 as u64) >> 8) as [u8; 7];
  v149 = SUB81(v118,0);
  v9._8_8_ = v122 as u64;
  v9._0_8_ = v121 as u64;
  v153 = ((v120 as u64) >> 8) as [u8; 7];
  v152 = SUB81(v120,0);
  v151 = v119;
  v154 = v123;
  if SUB168(v7._0_16_,8) != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v16);
  }
  if v25 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v25,1);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut [u8; 16];
  v58 = v81 as *mut *const (); // branch-flip
  v1 = v62;
  if v44 != core::ptr::null_mut__ {
    *(&mut (*v44)[8] as *mut u16) = 0x6469;
    *(*v44 as *mut u64) = s_107781748._9_8_;
    v25 = 0xa as *mut [u8; 16];
    v155 = v44;
    v156 = 10;
    if v81 != core::ptr::null_mut__ { // branch-flip
      if (v67 as i64) <= -1 {
        v54 = core::ptr::null_mut__;
// label_1007c6fcc:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v54,v67);
        v57 = v54;
        /* kuna: unstructured goto to label_1007c6fd8 */ panic!("kuna: unstructured goto to label_1007c6fd8");
      }
      if v67 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v54 = 0x1 as *mut *mut *mut [u8; 16];
        v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v67,1) as *mut [u8; 16];
        if v44 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1007c6fcc */ panic!("kuna: unstructured goto to label_1007c6fcc");
        }
        memcpy(v44,v81,v67 as u64);
        v15 = 0x8000000000000003 as *mut [u8; 16];
      }
      else {
        v15 = 0x8000000000000003 as *mut [u8; 16];
        v44 = 0x1 as *mut [u8; 16];
      }
    }
    else {
// label_1007c6fd8:
      v15 = 0x8000000000000000 as *mut [u8; 16];
      v44 = v51;
    }
    v107 = SUB87((v67 as u64) >> 8,0);
    v106 = v67 as u8;
    v109 = ((v44 as u64) >> 0x20) as i32;
    v108 = SUB84(v44,0);
    v21[0] = v106;
    v21._1_7_ = v107;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v7,&mut v14,&mut v25,&mut v15);
    v144 = SUB166(v7._0_16_,10);
    v143 = SUB161(v7._0_16_,9);
    v16 = SUB161(v7._0_16_,8);
    v146 = SUB167(v8._0_16_,1);
    v145 = SUB161(v8._0_16_,0);
    v148 = SUB167(v8._0_16_,9);
    v147 = SUB161(v8._0_16_,8);
    v150 = ((v118 as u64) >> 8) as [u8; 7];
    v149 = SUB81(v118,0);
    v9._8_8_ = v122 as u64;
    v9._0_8_ = v121 as u64;
    v153 = ((v120 as u64) >> 8) as [u8; 7];
    v152 = SUB81(v120,0);
    v151 = v119;
    v154 = v123;
    if SUB168(v7._0_16_,8) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v16);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut [u8; 16];
    if v42 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1007c74ac */ panic!("kuna: unstructured goto to label_1007c74ac");
    }
    *(&mut (*v42)[3] as *mut u32) = 0x73646165;
    *(*v42 as *mut u32) = 0x65726874;
    v25 = 0x7 as *mut [u8; 16];
    v155 = v42;
    v156 = 7;
    __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13ThreadTreeRowEEB2u_(v7,&mut v31);
    if v7._0_8_ as *mut [u8; 16] != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
      v110 = v118;
      v112 = ((v119 as u64) >> 8) as [u8; 7];
      v111 = SUB81(v119,0);
      v22 = v120;
      v113 = v121;
      v114 = v122;
      v107 = SUB167(v7._0_16_,9);
      v106 = SUB161(v7._0_16_,8);
      v21._1_7_ = SUB167(v8._0_16_,9);
      v21[0] = SUB161(v8._0_16_,8);
      v109 = SUB164(v8._0_16_,4);
      v108 = SUB164(v8._0_16_,0);
      v15 = v7._0_8_ as *mut [u8; 16];
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v7,&mut v14,&mut v25,&mut v15);
      v144 = SUB166(v7._0_16_,10);
      v143 = SUB161(v7._0_16_,9);
      v16 = SUB161(v7._0_16_,8);
      v146 = SUB167(v8._0_16_,1);
      v145 = SUB161(v8._0_16_,0);
      v148 = SUB167(v8._0_16_,9);
      v147 = SUB161(v8._0_16_,8);
      v150 = ((v118 as u64) >> 8) as [u8; 7];
      v149 = SUB81(v118,0);
      v9._8_8_ = v122 as u64;
      v9._0_8_ = v121 as u64;
      v153 = ((v120 as u64) >> 8) as [u8; 7];
      v152 = SUB81(v120,0);
      v151 = v119;
      v154 = v123;
      if SUB168(v7._0_16_,8) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v16);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut [u8; 16];
      if v52 == core::ptr::null_mut__ {
// label_1007c74e8:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
      }
      *(&mut (*v52)[7] as *mut u32) = 0x726f7372;
      *(*v52 as *mut u64) = s_107781748._26_8_;
      v25 = 0xb as *mut [u8; 16];
      v155 = v52;
      v156 = 0xb;
      v15 = 0x8000000000000002 as *mut [u8; 16];
      if !v33 && !v34 {
        v15 = 0x8000000000000000 as *mut [u8; 16];
      }
      v107 = 0;
      v106 = b'\0';
      v109 = ((v57 as u64) >> 0x20) as i32;
      v108 = SUB84(v57,0);
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v7,&mut v14,&mut v25,&mut v15);
      v144 = SUB166(v7._0_16_,10);
      v143 = SUB161(v7._0_16_,9);
      v16 = SUB161(v7._0_16_,8);
      v146 = SUB167(v8._0_16_,1);
      v145 = SUB161(v8._0_16_,0);
      v148 = SUB167(v8._0_16_,9);
      v147 = SUB161(v8._0_16_,8);
      v150 = ((v118 as u64) >> 8) as [u8; 7];
      v149 = SUB81(v118,0);
      v9._8_8_ = v122 as u64;
      v9._0_8_ = v121 as u64;
      v153 = ((v120 as u64) >> 8) as [u8; 7];
      v152 = SUB81(v120,0);
      v151 = v119;
      v154 = v123;
      if SUB168(v7._0_16_,8) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v16);
      }
      v129 = v137;
      v130 = v138._0_8_;
      v131 = v138._8_8_;
      v132 = v139;
      v133 = v140;
      v10._4_4_ = v14._4_4_;
      v10._0_4_ = v14._0_4_;
      v10._8_8_ = v134;
      v128._8_8_ = v136 as u64;
      v128._0_8_ = v135;
      __RINvNtCs8hsSsqM5tuH_9delta_app15thread_commands11format_jsonNtNtCsiplOEWqr4uH_10serde_json5value5ValueEB4_(&mut v27,v10);
      v44 = v126;
      v52 = v27;
      if v27 == 0xffffffffffffffff as *mut [u8; 16] {
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        *(&mut (*a0)[8] as *mut *mut [u8; 16]) = v126;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(v10);
        /* kuna: unstructured goto to label_1007c7218 */ panic!("kuna: unstructured goto to label_1007c7218");
      }
      v69 = v127;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(v10);
      if v69 <= 0x3000 {
        *(*a0 as *mut *mut [u8; 16]) = v52;
        *(&mut (*a0)[8] as *mut *mut [u8; 16]) = v44;
        *(a0[1] as *mut u64) = v69;
        /* kuna: unstructured goto to label_1007c7218 */ panic!("kuna: unstructured goto to label_1007c7218");
      }
    }
    else {
      v15 = v7._8_8_ as *mut [u8; 16];
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuerefresh_local_usageRefreshStored_only_in_this_Delta_databaseAPI_equivalent_estimate__OpenAI_cache_write_cost_and_Anthropic_automatic_compression_usage_may_be_undercounted_BasisModelToken_typeStartEndusage_pricing_rowsShow_Pricing_AssumptionsHide_Pricing_Assumptionstoggle_usage_pricingSourceTokensModel_breakdownclear_local_usage_rowClear_usage_historyDeletes_local_usage_aggregates__Bundled_pricing_assumptions_remain__b___dDaily_usageusage_chart_tokens_,0x2b,&mut v15,0x1095337d8,0x109534c70);
    }
    v64 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_tree_page_exceeds_the_byte_budgettree_cursor_is_beyond_the_end_of_the_treenode_compressed_bytesnode_typesscanned_nodesfile_counttotal_content_bytes_,0x21);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v64;
    if v52 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1007c7218 */ panic!("kuna: unstructured goto to label_1007c7218");
    }
  }
  else {
// label_1007c7478:
    v62 = v1;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
// label_1007c7484:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v51);
    a7 = v43;
// label_1007c7490:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v67,a7,0x109534c58);
    v44 = v51;
// label_1007c74a0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
// label_1007c74ac:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
// label_1007c74b8:
    v64 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(0x1077816ef,0x2b);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v64;
// label_1007c7390:
    if v82 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v82,1);
    }
    v1 = 0;
    if v58 as *mut [u8; 16] != core::ptr::null_mut__ {
      v1 = v62;
    }
    if v1 & 1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v58,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app15thread_commands13ThreadTreeRowEBF_(&mut v15);
    if v52 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v52,1);
    }
    if v27 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1007c7218 */ panic!("kuna: unstructured goto to label_1007c7218");
    }
    v44 = v126;
    v52 = v27;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v52,1);
// label_1007c7218:
  if v20 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v20,1);
  }
// label_1007c6af4:
  if v103 != 0 {
    v47 = (v102 + 0x20) as *mut u64;
    v45 = v103;
    loop {
      if v47[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[-3],v47[-4],1);
      }
      if v47[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v47,v47[-1],1);
      }
      if v47[2] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[3],v47[2],1);
      }
      v47 = &mut v47[0xc];
      v45 -= 1;
      if !(v45 != 0) {
        break;
      }
    }
  }
  if v31 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v102,v31 * 0x60,8);
  }
  if (v23._8_8_ != 0 && (v45 = v23._8_8_ * 0x31 + 0x39, v45 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23._0_8_ + v23._8_8_ * -0x30 + -0x30,v45,8);
  }
  if v99 != core::ptr::null_mut__ {
    v47 = (v98 + 0x28) as *mut u64;
    v52 = v99;
    loop {
      if v47[-5] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[-4],v47[-5],1);
      }
      if v47[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v47,v47[-1],1);
      }
      v47 = &mut v47[7];
      v52 = &mut v52[-1][0xf] as *mut [u8; 16];
      if !(v52 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v26 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v26 as i64 * 0x38,8);
  }
  v69 = v94;
  if v94 != 0 {
    if v96 != 0 {
      v59 = &mut v17[1];
      v45 = *v17;
      v65 = CONCAT17(-(0 <= v45),CONCAT16(-(b'\0' <= (((v45 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v45 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v45 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v45 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v45 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v45 as u64) >> 8) as u8)),-(b'\0' <= (v45 as u8))))))))) & 0x8080808080808080;
      v56 = v17;
      v45 = v96;
      loop {
        while v65 == 0 {
          v60 = &mut v59[1];
          v68 = *v59;
          v56 = &mut v56[-0x48];
          v65 = CONCAT17(-(0 <= v68),CONCAT16(-(b'\0' <= (((v68 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v68 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v68 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v68 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v68 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v68 as u64) >> 8) as u8)),-(b'\0' <= (v68 as u8))))))))) & 0x8080808080808080;
          v59 = v60;
        }
        v36 = (v65 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v65 >> 7 & 0xff00ff00ff00ff) << 8;
        v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
        v35 = ((LZCOUNT(v36 >> 0x20 | v36 << 0x20) as u64) >> 3) as i32;
        if v56[-v35 as i64 * 9 + -3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56[-v35 as i64 * 9 + -2],v56[-v35 as i64 * 9 + -3] << 3,8);
        }
        v65 = v65 - 1 & v65;
        v45 -= 1;
        if !(v45 != 0) {
          break;
        }
      }
    }
    v45 = v69 * 0x49 + 0x51;
    if v45 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v17[v69 * -9 + -9],v45,8);
    }
  }
  if v19 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v19,1);
    return;
  }
  return;
}