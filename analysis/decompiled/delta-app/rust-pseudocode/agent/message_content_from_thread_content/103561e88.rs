// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::message_content_from_thread_content
// Address: 0x103561e88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent35message_content_from_thread_content(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe x6
{
  let mut v1: [u8; 16]; // q0 | q2 | ram 0x107eb0f5f | ram 0x107eb0f64 | stack - 0x240
  let mut v2: [u8; 16]; // q0 | stack - 0x261 | stack - 0x263 | stack - 0x264 | stack - 0x268 | stack - 0x269 | stack - 0x26b | stack - 0x26c | stack - 0x26d | stack - 0x26f | stack - 0x270
  let mut v3: [u8; 16]; // q1 | stack - 0x254 | stack - 0x258 | stack - 0x259 | stack - 0x260
  let mut v4: [u8; 16]; // q0 | stack - 0x110
  let mut v5: [u8; 16]; // q1 | stack - 0x100 | stack - 0x230
  let mut v6: [u8; 16]; // q1 | q3 | ram 0x1096ec218 | stack - 0xc8 | x1:x0
  let mut v7: u32; // stack - 0x268
  let mut v8: u32; // stack - 0x268
  let mut v9: u8; // stack - 0x264
  let mut v10: u16; // stack - 0x263
  let mut v11: u16; // stack - 0x263
  let mut v12: u8; // stack - 0x261
  let mut v13: u8; // stack - 0x261
  let mut v14: [u8; 7]; // stack - 0x260
  let mut v15: [u8; 7]; // stack - 0x260
  let mut v16: u8; // stack - 0x259
  let mut v17: u8; // stack - 0x259
  let mut v18: i64; // d1 | stack - 0x1f0 | x8
  let mut v19: u8; // stack - 0x270 | w27
  let mut v20: [u8; 16]; // q0 | ram 0x107bc1a10 | stack - 0xd0 | x1:x0 | x8
  let mut v21: u32; // stack - 0x88 | w8
  let mut v22: u32; // ram 0x1096ec2a1 | stack - 0x1a8 | stack - 0x80 | stack - 0x88 | w8 | w9
  let mut v23: u32; // stack - 0x258 | w23
  let mut v24: [u8; 16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | stack - 0x259 | stack - 0x260 | x22 | x23 | x8
  let mut v25: *mut i64; // stack - 0x178 | stack - 0x1e8 | x0
  let mut v26: [u8; 17]; // stack - 0x71
  let mut v27: u32; // stack - 0x1a8 | stack - 0x268
  let mut v28: i64; // stack - 0x140 | x0
  let mut v29: u64; // stack - 0xe8
  let mut v30: *mut [u8; 16]; // stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0xb8 | stack - 0xc8 | x0 | x21 | x22 | x23 | x24 | x26 | x27 | x9
  let mut v31: *mut [u8; 16]; // stack - 0x188 | stack - 0x280 | stack - 0x290 | stack - 0xb0 | x26 | x9
  let mut v32: *mut [u8; 16]; // stack - 0x130 | stack - 0x198 | stack - 0x268 | stack - 0x280 | stack - 0xd0 | x24 | x26 | x8
  let mut v33: i64; // stack - 0x268 | tmp_ldxn | x8
  let mut v34: i32; // w0
  let mut v35: *mut u64; // x0 | x20
  let mut v36: *mut struct_15; // x0
  let mut v37: *mut [u8; 16]; // stack - 0x180 | stack - 0x248 | stack - 0x268 | stack - 0xa8 | stack - 0xb0 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x28 | x8
  let mut v38: *mut i64; // stack - 0x178 | stack - 0x1e8 | x0 | x19
  let mut v39: *mut u8; // x0 | x20
  let mut v40: *mut struct_16; // x0
  let mut v41: *mut [u8; 16]; // stack - 0x188 | stack - 0x250 | stack - 0x260 | stack - 0x270 | stack - 0x280 | stack - 0xb0 | x0 | x20 | x21 | x28 | x9
  let mut v42: *mut [u8; 16]; // stack - 0x180 | stack - 0x240 | stack - 0x248 | stack - 0x260 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | stack - 0xe0 | x0 | x20 | x22 | x23 | x24 | x26 | x27
  let mut v43: u64; // d0 | q0 | stack - 0x128 | stack - 0x250 | x0 | x23 | x24 | x26 | x8
  let mut v44: *mut (); // stack - 0xc0 | x0 | x23
  let mut v45: u64; // x8 | x9
  let mut v46: *mut [u8; 16]; // stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x188 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0xa8 | stack - 0xb0 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v47: *mut [u8; 16]; // stack - 0x180 | stack - 0x268 | stack - 0xa8 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x28 | x8
  let mut v48: *mut [u8; 16]; // stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0x268 | stack - 0xa8 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v49: *mut [u8; 16]; // stack - 0x250 | stack - 0x270 | x20 | x21
  let mut v50: *mut [u8; 16]; // stack - 0x128 | stack - 0x190 | stack - 0x260 | stack - 0xb8 | stack - 0xc8 | stack - 0xd0 | x21 | x22 | x23 | x24 | x26 | x27 | x9
  let mut v51: *mut [u8; 16]; // stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x9
  let mut v52: u8; // stack - 0x264 | w25
  let mut v53: *mut *mut i64; // x1 | x25
  let mut v54: *mut [u8; 16]; // stack - 0x188 | stack - 0x198 | stack - 0x290 | x0 | x26 | x9
  let mut v55: *mut [u8; 16]; // stack - 0x128 | stack - 0x188 | stack - 0x190 | stack - 0x260 | stack - 0x290 | stack - 0xb8 | stack - 0xc8 | stack - 0xe0 | x0 | x10 | x21 | x22 | x23 | x24 | x26 | x27 | x28 | x9
  let mut v56: *mut [u8; 16]; // stack - 0x248 | stack - 0x268 | stack - 0xb0 | stack - 0xc0 | x20 | x21 | x28 | x8
  let mut v57: u64; // d1 | q0
  let mut v58: u64; // q1
  let mut v59: [u8; 16]; // q4 | stack - 0x230
  let mut v60: *mut [u8; 16]; // stack - 0x120 | stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0x288 | stack - 0xa8 | stack - 0xc8 | x10 | x20 | x21 | x22 | x24 | x26 | x9
  let mut v61: *mut [u8; 16]; // stack - 0x130 | stack - 0x188 | stack - 0x198 | stack - 0x238 | stack - 0x268 | stack - 0x280 | stack - 0xb0 | stack - 0xd0 | x0 | x24 | x26 | x8 | x9
  let mut v62: u8; // stack - 0x274 | w22 | w23 | w8
  let mut v63: u16; // stack - 0x26f
  let mut v64: u8; // stack - 0x26d | stack - 0x75 | stack - 0x7d | stack - 0x85
  let mut v65: u8; // stack - 0x19d | stack - 0x26c
  let mut v66: u16; // stack - 0x26b
  let mut v67: u8; // stack - 0x269
  let mut v68: u8; // stack - 0x1a5 | stack - 0x264
  let mut v69: u16; // stack - 0x263
  let mut v70: u8; // stack - 0x261
  let mut v71: [u8; 7]; // stack - 0x260
  let mut v72: u8; // stack - 0x259
  let mut v73: u32; // stack - 0x254 | stack - 0x75 | w8
  let mut v74: u32; // stack - 0x250 | w23
  let mut v75: u32; // stack - 0x24c | stack - 0x75 | w8
  let mut v76: *mut [u8; 16]; // d0 | ram 0x107397500 | stack - 0x248 | stack - 0x268 | x26 | x28 | x8
  let mut v77: *mut [u8; 16]; // q0 | ram 0x107397508 | stack - 0x240 | x26
  let mut v78: *mut [u8; 16]; // stack - 0x238 | x8
  let mut v79: u64; // stack - 0x230
  let mut v80: u64; // d0 | ram 0x107eb0ba0 | stack - 0x228 | x8
  let mut v81: u64; // d3 | stack - 0x220
  let mut v82: *mut u8; // q3 | stack - 0x218 | x10
  let mut v83: *mut u8; // d2 | stack - 0x210 | x8
  let mut v84: u64; // q2 | stack - 0x208
  let mut v85: u64; // stack - 0x200 | x8
  let mut v86: *mut i64; // q1 | stack - 0x1e8 | x0
  let mut v87: u64; // d0 | stack - 0x1e0
  let mut v88: u64; // q0 | stack - 0x1d8
  let mut v89: [u8; 16]; // q0 | stack - 0x1d0
  let mut v90: u64; // d2 | stack - 0x1c0
  let mut v91: u64; // q2 | stack - 0x1b8
  let mut v92: u64; // stack - 0x1b0 | x8
  let mut v93: u8; // stack - 0x1a5
  let mut v94: [u8; 3]; // ram 0x1096ec2a5 | stack - 0x1a4 | stack - 0x7c
  let mut v95: u8; // stack - 0x19d
  let mut v96: [u8; 3]; // stack - 0x19c
  let mut v97: *mut [u8; 16]; // stack - 0x128 | stack - 0x190 | stack - 0x260 | stack - 0xc8 | x21 | x22 | x24 | x9
  let mut v98: *mut [u8; 16]; // stack - 0x180 | stack - 0xa8 | stack - 0xc8 | x20 | x22 | x24 | x26
  let mut v99: u64; // stack - 0x170
  let mut v100: u64; // stack - 0x168
  let mut v101: u64; // stack - 0x138 | x1 | x8
  let mut v102: *mut [u8; 16]; // d1 | stack - 0x120 | x24
  let mut v103: u64; // q1 | stack - 0x118
  let mut v104: u64; // stack - 0x228 | stack - 0xf0 | x8
  let mut v105: *mut [u8; 16]; // stack - 0xe0 | x0
  let mut v106: u64; // stack - 0xd8 | x8
  let mut v107: *mut [u8; 16]; // stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v108: *mut [u8; 16]; // stack - 0x188 | stack - 0x280 | stack - 0xb0 | x28 | x9
  let mut v109: *mut [u8; 16]; // stack - 0x180 | stack - 0xa8 | x20 | x24 | x26
  let mut v110: u8; // stack - 0x85
  let mut v111: [u8; 3]; // stack - 0x84
  let mut v112: [u8; 3]; // stack - 0x7c
  let mut v113: u32; // stack - 0x78 | w8
  let mut v114: [u8; 3]; // stack - 0x74
  let mut v115: u32; // stack - 0x1a0 | w8
  let mut v116: u32; // stack - 0x1a8 | stack - 0x80 | w8
  
  v17 = v72;
  v14 = v71;
  v12 = v70;
  v10 = v69;
  v52 = v68;
  v7 = v27;
  v55 = 0x8000000000000004 as *mut [u8; 16];
  v45 = *(*a1 as *mut u64) ^ 0x8000000000000000;
  if 0 <= (*(*a1 as *mut u64) as i64) {
    v45 = 4;
  }
  if 3 <= (v45 as i64) { // branch-flip
    if 5 <= (v45 as i64) { // branch-flip
      if v45 != 5 { // branch-flip
        v46 = &mut v21 as *mut [u8; 16];
        v56 = &mut v22 as *mut [u8; 16];
        v33 = *(&mut (*a1)[8] as *mut i64);
        v55 = &mut a1[1];
        v51 = *(*v55 as *mut *mut [u8; 16]);
        v50 = *(&mut a1[1][8] as *mut *mut [u8; 16]);
        v37 = *(a1[2] as *mut *mut [u8; 16]);
        v42 = *(&mut a1[2][8] as *mut *mut [u8; 16]);
        v41 = *(a1[3] as *mut *mut [u8; 16]);
        v47 = *(&mut a1[3][8] as *mut *mut [u8; 16]);
        if 2 <= v33 {
          v68 = ((v37 as u64) >> 0x20) as u8;
          v9 = v68;
          v70 = ((v37 as u64) >> 0x38) as u8;
          v13 = v70;
          v69 = ((v37 as u64) >> 0x28) as u16;
          v11 = v69;
          v27 = SUB84(v37,0);
          v8 = v27;
          v72 = ((v42 as u64) >> 0x38) as u8;
          v16 = v72;
          v71 = SUB87(v42,0);
          v15 = v71;
          a1 = v42;
          v27 = v7;
          v68 = v52;
          v69 = v10;
          v70 = v12;
          v71 = v14;
          if v33 != 2 { // branch-flip
            if v33 == 3 {
              v72 = v17;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v23,0x107eb0f24,0x1f);
              v94 = dat_1096ec2a5;
              v22 = dat_1096ec2a1;
              a1 = ((v23 as u8) as u64) as *mut [u8; 16];
              v114 = ((v73 as u32) >> 8) as [u8; 3];
              v113._0_3_ = ((v23 as u32) >> 8) as [u8; 3];
              v113._3_1_ = v73 as u8;
              v55 = 0xfe as *mut [u8; 16];
              v62 = 0x18;
              v47 = v37;
              v48 = 0x6 as *mut [u8; 16];
              v60 = v50;
              v46 = 0x107eb0f74 as *mut [u8; 16];
              v42 = v76;
              v37 = CONCAT44(v75,v74) as *mut [u8; 16];
              v61 = v51;
              /* kuna: unstructured goto to label_103562c08 */ panic!("kuna: unstructured goto to label_103562c08");
            }
            v32 = v51;
            v97 = v50;
            v31 = v41;
            v98 = v47;
            if v42 <= (0x17 as *mut [u8; 16]) {
              v67 = 0;
              v66 = 0;
              v65 = 0;
              v64 = 0;
              v63 = 0;
              v19 = 0;
              v69 = 0;
              v68 = 0;
              v27 = 0;
              v71 = 0;
              v70 = 0;
              memcpy(&mut v19,&mut v37[1],v42 as u64);
              v111 = SUB43(CONCAT22(v66,CONCAT11(v65,v64)) >> 8,0);
              v21 = CONCAT13(v64,CONCAT21(v63,v19));
              v49 = CONCAT26(v69,CONCAT15(v68,CONCAT41(v27,v67))) as *mut [u8; 16];
              v55 = CONCAT71(v71,v70) as *mut [u8; 16];
// label_103562458:
              v19 = 0x19;
              v33 = *(*v37 as *mut i64);
              *(*v37 as *mut i64) = v33 + -1;
              LORelease();
              v27 = v8;
              v68 = v9;
              v69 = v11;
              v70 = v13;
              v71 = v15;
              if v33 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
              }
              v37 = v49;
              v50 = v55;
              v42 = v55;
              /* kuna: unstructured goto to label_1035626c4 */ panic!("kuna: unstructured goto to label_1035626c4");
            }
            if (0xa1 as *mut [u8; 16]) <= v42 {
// label_1035626c0:
              a1 = 0x19 as *mut [u8; 16];
              v72 = v17;
// label_1035626c4:
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
              v55 = v50;
              if v41 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_103562d58 */ panic!("kuna: unstructured goto to label_103562d58");
              }
              v55 = (*dat_1099fcff8)() as *mut [u8; 16];
              if v55[1][0] != 0x1 {
                /* kuna: unstructured goto to label_103562d64 */ panic!("kuna: unstructured goto to label_103562d64");
              }
              v28 = *(*v55 as *mut i64);
              v101 = *(&mut (*v55)[8] as *mut u64);
              v50 = v42;
              /* kuna: unstructured goto to label_103562700 */ panic!("kuna: unstructured goto to label_103562700");
            }
            v55 = core::ptr::null_mut__;
            v46 = v42;
            if (0x20 as *mut [u8; 16]) <= v42 {
              v46 = 0x20 as *mut [u8; 16];
            }
            loop {
              if (*v55)[v37[1] as i64] != b'\n' {
                /* kuna: unstructured goto to label_103562690 */ panic!("kuna: unstructured goto to label_103562690");
              }
              v55 = &mut (*v55)[1] as *mut [u8; 16];
              if !(v46 != v55) {
                break;
              }
            }
            v55 = v46;
// label_103562690:
            if 0x80 < ((v42 as i64 - v55 as i64) as u64) {
              /* kuna: unstructured goto to label_1035626c0 */ panic!("kuna: unstructured goto to label_1035626c0");
            }
            v46 = v41;
            v48 = v47;
            if v55 <= v42 {
              v46 = v55;
              loop {
                if v42 == v46 {
                  if (v42 as i64 - v55 as i64) + 0x20 < -(v55 as i64) + 0x20 {
                    /* kuna: unstructured goto to label_103562dc8 */ panic!("kuna: unstructured goto to label_103562dc8");
                  }
                  v49 = (-(v55 as i64) + 0x107eb1670) as *mut [u8; 16];
                  a1 = 0x18 as *mut [u8; 16];
                  v55 = v42;
                  /* kuna: unstructured goto to label_103562458 */ panic!("kuna: unstructured goto to label_103562458");
                }
                v39 = *v46;
                v46 = &mut (*v46)[1] as *mut [u8; 16];
                if !(v39[v37[1] as i64] == b' ') {
                  break;
                }
              }
              /* kuna: unstructured goto to label_1035626c0 */ panic!("kuna: unstructured goto to label_1035626c0");
            }
// label_103562db4:
            v98 = v48;
            v31 = v46;
            v72 = v17;
            __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v55,v42,v42,0x1096ec6c8);
            v17 = v72;
// label_103562dc8:
            v72 = v17;
            v55 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(0x107eb1650,0xa0) as *mut [u8; 16];
          }
          else {
            if v50 <= (0x17 as *mut [u8; 16]) {
              v67 = 0;
              v66 = 0;
              v65 = 0;
              v64 = 0;
              v63 = 0;
              v19 = 0;
              v69 = 0;
              v68 = 0;
              v27 = 0;
              v71 = 0;
              v70 = 0;
              memcpy(&mut v19,&mut v51[1],v50 as u64);
              v112 = SUB43(CONCAT22(v66,CONCAT11(v65,v64)) >> 8,0);
              v116 = CONCAT13(v64,CONCAT21(v63,v19));
              v55 = CONCAT26(v69,CONCAT15(v68,CONCAT41(v27,v67))) as *mut [u8; 16];
              v62 = SUB81(v50,0);
              v46 = CONCAT71(v71,v70) as *mut [u8; 16];
// label_1035623d8:
              v70 = ((v51 as u64) >> 0x38) as u8;
              v69 = ((v51 as u64) >> 0x28) as u16;
              v68 = ((v51 as u64) >> 0x20) as u8;
              v27 = SUB84(v51,0);
              v72 = ((v50 as u64) >> 0x38) as u8;
              v71 = SUB87(v50,0);
              v19 = 0x19;
              v33 = *(*v51 as *mut i64);
              *(*v51 as *mut i64) = v33 + -1;
              LORelease();
              if v33 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
              }
              v50 = v46;
              v51 = v55;
// label_1035625dc:
              if v42 <= (0x17 as *mut [u8; 16]) {
                v67 = 0;
                v66 = 0;
                v65 = 0;
                v64 = 0;
                v63 = 0;
                v19 = 0;
                v69 = 0;
                v68 = 0;
                v27 = 0;
                v71 = 0;
                v70 = 0;
                memcpy(&mut v19,&mut v37[1],v42 as u64);
                v114 = (CONCAT22(v66,CONCAT11(v65,v64)) >> 8) as [u8; 3];
                v113 = CONCAT13(v64,CONCAT21(v63,v19));
                v55 = CONCAT26(v69,CONCAT15(v68,CONCAT41(v27,v67))) as *mut [u8; 16];
                v42 = CONCAT71(v71,v70) as *mut [u8; 16];
// label_103562624:
                v19 = 0x19;
                v33 = *(*v37 as *mut i64);
                *(*v37 as *mut i64) = v33 + -1;
                LORelease();
                v27 = v8;
                v68 = v9;
                v69 = v11;
                v70 = v13;
                v71 = v15;
                v72 = v16;
                if v33 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
                }
                v37 = v55;
                /* kuna: unstructured goto to label_1035628f8 */ panic!("kuna: unstructured goto to label_1035628f8");
              }
              if v42 <= (0xa0 as *mut [u8; 16]) {
                v55 = core::ptr::null_mut__;
                v46 = v42;
                if (0x20 as *mut [u8; 16]) <= v42 {
                  v46 = 0x20 as *mut [u8; 16];
                }
                loop {
                  if (*v55)[v37[1] as i64] != b'\n' {
                    /* kuna: unstructured goto to label_1035628b4 */ panic!("kuna: unstructured goto to label_1035628b4");
                  }
                  v55 = &mut (*v55)[1] as *mut [u8; 16];
                  if !(v46 != v55) {
                    break;
                  }
                }
                v55 = v46;
// label_1035628b4:
                if ((v42 as i64 - v55 as i64) as u64) <= 0x80 {
                  v17 = v72;
                  v46 = v31;
                  v48 = v98;
                  if v42 < v55 {
                    /* kuna: unstructured goto to label_103562db4 */ panic!("kuna: unstructured goto to label_103562db4");
                  }
                  v46 = v55;
                  loop {
                    if v42 == v46 {
                      if (v42 as i64 - v55 as i64) + 0x20 < -(v55 as i64) + 0x20 {
                        /* kuna: unstructured goto to label_103562dc8 */ panic!("kuna: unstructured goto to label_103562dc8");
                      }
                      v55 = (-(v55 as i64) + 0x107eb1670) as *mut [u8; 16];
                      a1 = 0x18 as *mut [u8; 16];
                      /* kuna: unstructured goto to label_103562624 */ panic!("kuna: unstructured goto to label_103562624");
                    }
                    v39 = *v46;
                    v46 = &mut (*v46)[1] as *mut [u8; 16];
                    if !(v39[v37[1] as i64] == b' ') {
                      break;
                    }
                  }
                }
              }
              a1 = 0x19 as *mut [u8; 16];
// label_1035628f8:
              v94 = v112;
              v22 = v116;
              v55 = 0xfe as *mut [u8; 16];
              v48 = v50;
              v60 = v47;
              v46 = v51;
              v61 = v41;
              /* kuna: unstructured goto to label_103562c08 */ panic!("kuna: unstructured goto to label_103562c08");
            }
            if (0xa1 as *mut [u8; 16]) <= v50 {
// label_1035625d4:
              v62 = 0x19;
              v72 = v17;
              /* kuna: unstructured goto to label_1035625dc */ panic!("kuna: unstructured goto to label_1035625dc");
            }
            v55 = core::ptr::null_mut__;
            v46 = v50;
            if (0x20 as *mut [u8; 16]) <= v50 {
              v46 = 0x20 as *mut [u8; 16];
            }
            loop {
              if (*v55)[v51[1] as i64] != b'\n' {
                /* kuna: unstructured goto to label_1035625a4 */ panic!("kuna: unstructured goto to label_1035625a4");
              }
              v55 = &mut (*v55)[1] as *mut [u8; 16];
              if !(v46 != v55) {
                break;
              }
            }
            v55 = v46;
// label_1035625a4:
            if 0x80 < ((v50 as i64 - v55 as i64) as u64) {
              /* kuna: unstructured goto to label_1035625d4 */ panic!("kuna: unstructured goto to label_1035625d4");
            }
            v72 = v17;
            if v55 <= v50 {
              v46 = v55;
              loop {
                if v50 == v46 {
                  if (v50 as i64 - v55 as i64) + 0x20 < -(v55 as i64) + 0x20 {
                    /* kuna: unstructured goto to label_103562dc8 */ panic!("kuna: unstructured goto to label_103562dc8");
                  }
                  v55 = (-(v55 as i64) + 0x107eb1670) as *mut [u8; 16];
                  v62 = 0x18;
                  v46 = v50;
                  /* kuna: unstructured goto to label_1035623d8 */ panic!("kuna: unstructured goto to label_1035623d8");
                }
                v39 = *v46;
                v46 = &mut (*v46)[1] as *mut [u8; 16];
                if !(v39[v51[1] as i64] == b' ') {
                  break;
                }
              }
              /* kuna: unstructured goto to label_1035625d4 */ panic!("kuna: unstructured goto to label_1035625d4");
            }
          }
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v55,v50,v50,0x1096ec6c8);
          (*(SoftwareBreakpoint(1,0x103562df8) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        if v33 != 0 {
          v60 = *(a1[4] as *mut *mut [u8; 16]);
          v48 = *(&mut a1[4][8] as *mut *mut [u8; 16]);
          if v51 == core::ptr::null_mut__ {
            v55 = 0xff as *mut [u8; 16];
            v42 = v47;
            /* kuna: unstructured goto to label_103562c04 */ panic!("kuna: unstructured goto to label_103562c04");
          }
          v20._0_16_ = *v55;
          v107 = v37;
          v30 = v42;
          v108 = v41;
          v109 = v47;
          __RNCNvCsdNV5Aq88hmr_5agent35message_content_from_thread_contents_0B3_(&mut v19,v20);
          v55 = (v19 as u64) as *mut [u8; 16];
          v96 = SUB43(CONCAT13(v67,CONCAT21(v66,v65)) >> 8,0);
          v115 = CONCAT13(v65,CONCAT12(v64,v63));
          v62 = v27 as u8;
          v94 = SUB43(CONCAT13(v70,CONCAT21(v69,v68)) >> 8,0);
          v22 = CONCAT13(v68,v27._1_3_);
          v46 = CONCAT17(v72,v71) as *mut [u8; 16];
          v50 = CONCAT44(v73,v23) as *mut [u8; 16];
          a1 = ((v74 as u8) as u64) as *mut [u8; 16];
          v114 = ((v75 as u32) >> 8) as [u8; 3];
          v113._0_3_ = ((v74 as u32) >> 8) as [u8; 3];
          v113._3_1_ = v75 as u8;
          v61 = v78;
          v42 = v77;
          v56 = v76;
          /* kuna: unstructured goto to label_103562c04 */ panic!("kuna: unstructured goto to label_103562c04");
        }
        v24._0_16_ = *v55;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
        v47 = v37;
        v55 = v42;
        if v35 != core::ptr::null_mut__ {
          v20._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsdNV5Aq88hmr_5agent(&mut v51[1],v50);
          v67 = ((v20 as u64) >> 0x38) as u8;
          v66 = ((v20 as u64) >> 0x28) as u16;
          v65 = ((v20 as u64) >> 0x20) as u8;
          v64 = ((v20 as u64) >> 0x18) as u8;
          v63 = ((v20 as u64) >> 8) as u16;
          v19 = v20 as u8;
          v70 = 0;
          v69 = 0;
          v68 = 1;
          v27 = 0x3579090;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v35[1],0x107eb0e81,&mut v19);
          *v35 = 0x8000000000000001;
          *a0 = 1;
          a0[1] = v35 as u64;
          a0[2] = 1;
          v33 = *(*v51 as *mut i64);
          *(*v51 as *mut i64) = v33 + -1;
          LORelease();
          if v33 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v24);
          return;
        }
      }
      else {
        v47 = *(&mut (*a1)[8] as *mut *mut [u8; 16]);
        v49 = *(a1[1] as *mut *mut [u8; 16]);
        v76 = *(&mut a1[1][8] as *mut *mut [u8; 16]);
        v67 = ((v49 as u64) >> 0x38) as u8;
        v66 = ((v49 as u64) >> 0x28) as u16;
        v65 = ((v49 as u64) >> 0x20) as u8;
        v64 = ((v49 as u64) >> 0x18) as u8;
        v63 = ((v49 as u64) >> 8) as u16;
        v19 = v49 as u8;
        v70 = ((v76 as u64) >> 0x38) as u8;
        v69 = ((v76 as u64) >> 0x28) as u16;
        v68 = ((v76 as u64) >> 0x20) as u8;
        v27 = SUB84(v76,0);
        v72 = 0;
        v71 = 0;
        v73 = 0;
        v23 = 0;
        v75 = ((v49 as u64) >> 0x20) as u32;
        v74 = SUB84(v49,0);
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v18,&mut v19);
        if v18 == -1 {
          v25 = v86;
          v38 = v86;
          if dat_109a3e0f8 != 0 {
            v24._8_8_ = __RNvXs3_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
            v24._0_8_ = &mut v25 as i64;
            v6._8_8_ = 0;
            v6._0_8_ = v20._8_8_;
            v20._0_16_ = v6._0_16_ << 0x40;
            v78 = 0x107eb0f6f as *mut [u8; 16];
            v79 = 5;
            v82 = v24;
            v81 = 0x1093ae435;
            v67 = 0;
            v66 = 0;
            v65 = 0;
            v64 = 0;
            v63 = 0;
            v19 = 0;
            v70 = 0;
            v69 = 0;
            v68 = 1;
            v27 = 0x7eb0f6f;
            v72 = ((dat_10774e6b0 as u64) >> 0x38) as u8;
            v71 = dat_10774e6b0 as [u8; 7];
            v73 = ((dat_10774e6b8 as u64) >> 0x20) as u32;
            v23 = dat_10774e6b8 as u32;
            v75 = 1;
            v74 = 0x9350fd7;
            v76 = dat_107397500;
            v77 = dat_107397508;
            v80 = dat_107eb0ba0;
            v83 = v20;
            v84 = 0x1096ed418;
            __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v26,&mut v19);
            v38 = v25;
          }
          *a0 = 0;
          a0[1] = 8;
          a0[2] = 0;
          if *v38 != 1 { // branch-flip
            if (*v38 == 0 && (v38[2] != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[1],v38[2],1);
            }
          }
          else {
            v45 = v38[1] & 3;
            if 2 <= v45 - 2 && v45 != 0 {
              v33 = v38[1] - 1;
              v70 = ((v33 as u64) >> 0x38) as u8;
              v69 = ((v33 as u64) >> 0x28) as u16;
              v68 = ((v33 as u64) >> 0x20) as u8;
              v27 = v33 as u32;
              v19 = 3;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v27);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,0x28,8);
          if v47 == core::ptr::null_mut__ {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v47,1); // return-dupe
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut struct_15;
        if v36 != core::ptr::null_mut__ {
          (*v36).field_0x18 = v87;
          (*v36).field_0x20 = v88;
          *&mut (*v36).field_0x28 = v89._0_16_;
          (*v36).field_0x38 = v90;
          (*v36).field_0x40 = v91;
          (*v36).field_0x48 = v92;
          (*v36).field_0x8 = v18;
          (*v36).field_0x10 = v86;
          (*v36).field_0x0 = 0x8000000000000007;
          *a0 = 1;
          a0[1] = v36 as u64;
          a0[2] = 1;
          if v47 == core::ptr::null_mut__ {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v47,1);
          return;
        }
      }
    }
    else if v45 != 3 { // branch-flip
      v49 = *(&mut a1[9][8] as *mut *mut [u8; 16]);
      v50 = *(a1[10] as *mut *mut [u8; 16]);
      v20._0_16_ = *a1;
      v107 = *(a1[1] as *mut *mut [u8; 16]);
      v51 = *(a1[3] as *mut *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut [u8; 16];
      if v37 != core::ptr::null_mut__ {
        v33 = *(*v49 as *mut i64);
        *(*v49 as *mut i64) = v33 + 1;
        if 0 <= v33 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,v20);
          v43 = *(a1[2] as *mut u64);
          v73 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 0x20) as u32;
          v23 = *(&mut a1[1][8] as *mut u64) as u32;
          v75 = ((v43 as u64) >> 0x20) as u32;
          v74 = v43 as u32;
          v76 = *(&mut a1[2][8] as *mut *mut [u8; 16]);
          v6._0_16_ = a1[2];
          v2._1_2_ = v63;
          v2[0] = v19;
          v2[3] = v64;
          v2[4] = v65;
          v2._5_2_ = v66;
          v2[7] = v67;
          v2._8_4_ = v27;
          v2[0xc] = v68;
          v2._13_2_ = v69;
          v2[0xf] = v70;
          v3[7] = v72;
          v3._0_7_ = v71;
          v3._8_4_ = v23;
          v3._12_4_ = v73;
          v85 = *(a1[9] as *mut u64);
          v81 = *(a1[7] as *mut u64);
          v82 = *(&mut a1[7][8] as *mut *mut u8);
          v83 = *(a1[8] as *mut *mut u8);
          v84 = *(&mut a1[8][8] as *mut u64);
          *(v37[5] as *mut u64) = v81;
          *(&mut v37[5][8] as *mut *mut u8) = v82;
          *(v37[6] as *mut *mut u8) = v83;
          *(&mut v37[6][8] as *mut u64) = v84;
          v1._0_16_ = a1[5];
          v59 = a1[6];
          v78 = SUB168(v1._0_16_,8);
          v77 = SUB168(v1._0_16_,0);
          v80 = SUB168(v59,8);
          v79 = SUB168(v59,0);
          v37[3] = v1._0_16_;
          v37[4] = v59;
          v37[1] = v3._0_16_;
          v37[2] = v6._0_16_;
          *v37 = v2._0_16_;
          *(v37[7] as *mut u64) = v85;
          *(&mut v37[7][8] as *mut *mut [u8; 16]) = v49;
          *(v37[8] as *mut *mut [u8; 16]) = v50;
          v67 = 0;
          v66 = 0;
          v65 = 0;
          v64 = 0;
          v63 = 0;
          v19 = 1;
          v70 = ((v37 as u64) >> 0x38) as u8;
          v69 = ((v37 as u64) >> 0x28) as u16;
          v68 = ((v37 as u64) >> 0x20) as u8;
          v27 = SUB84(v37,0);
          v72 = 0;
          v71 = 1;
          if v51 != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
            v39 = *(&mut a1[3][8] as *mut *mut u8);
            v43 = *(a1[4] as *mut u64);
            v52 = a1[4][8];
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u8;
            v42 = v55;
            if v39 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103562d4c */ panic!("kuna: unstructured goto to label_103562d4c");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1b,1) as *mut struct_16;
            if v40 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b);
// label_103562e04:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
// label_103562e10:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
// label_103562e1c:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,2);
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            (*v40).field_0x0 = dat_107eb0f54;
            (*v40).field_0x8 = CONCAT53(dat_107eb0f5f,dat_107eb0f5c);
            v1._5_11_ = dat_107eb0f64;
            v1._0_5_ = dat_107eb0f5f;
            *((&mut (*v40).field_0x8 as i64 + 3) as *mut [u8; 16]) = v1._0_16_;
            *v39 = 0;
            *(&mut v39[8] as *mut u64) = 0x1b;
            *(&mut v39[0x10] as *mut *mut struct_16) = v40;
            *(&mut v39[0x18] as *mut u64) = 0x1b;
            v52 = 1;
            v43 = 1;
            v51 = 0x1 as *mut [u8; 16];
          }
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&mut v19);
          v33 = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
          *((v33 + 0x88) as *mut u64) = 0x8000000000000004;
          v57 = *(&mut (*a1)[8] as *mut u64);
          *((v33 + 0x90) as *mut u64) = *(*a1 as *mut u64);
          *((v33 + 0x98) as *mut u64) = v57;
          *((v33 + 0xa0) as *mut u64) = *(a1[1] as *mut u64);
          *((v33 + 0xa8) as *mut *mut [u8; 16]) = v51;
          *((v33 + 0xb0) as *mut *mut u8) = v39;
          *((v33 + 0xb8) as *mut u64) = v43;
          *((v33 + 0xc0) as *mut *mut [u8; 16]) = v49;
          *((v33 + 200) as *mut *mut [u8; 16]) = v50;
          *((v33 + 0xd0) as *mut u8) = v52;
          a0[2] = 2;
          *a0 = CONCAT17(v67,CONCAT25(v66,CONCAT14(v65,CONCAT13(v64,CONCAT21(v63,v19)))));
          a0[1] = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
          return;
        }
        (*(SoftwareBreakpoint(1,0x103562df8) as *mut *const ()))();
        return;
      }
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
      if v35 != core::ptr::null_mut__ {
        v43 = *(a1[1] as *mut u64);
        v35[1] = *(&mut (*a1)[8] as *mut u64);
        v35[2] = v43;
        v35[3] = *(&mut a1[1][8] as *mut u64);
        v43 = *(&mut a1[2][8] as *mut u64);
        v35[4] = *(a1[2] as *mut u64);
        v35[5] = v43;
        v35[6] = *(a1[3] as *mut u64);
        v43 = 0x8000000000000006;
        /* kuna: unstructured goto to label_103562000 */ panic!("kuna: unstructured goto to label_103562000");
      }
    }
  }
  else if v45 != 0 { // branch-flip
    if v45 != 1 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
      if v35 != core::ptr::null_mut__ {
        v43 = *(a1[1] as *mut u64);
        *((v35 as i64 + 9) as *mut u64) = *(&mut (*a1)[8] as *mut u64);
        *((v35 as i64 + 0x11) as *mut u64) = v43;
        *((v35 as i64 + 0x19) as *mut u32) = *(&mut a1[1][8] as *mut u32);
        *v35 = 0x8000000000000003;
        *(&mut v35[1] as *mut u8) = 0;
        /* kuna: unstructured goto to label_103562c84 */ panic!("kuna: unstructured goto to label_103562c84");
      }
    }
    else {
      v47 = *(&mut (*a1)[8] as *mut *mut [u8; 16]);
      v49 = *(a1[1] as *mut *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
      if v35 != core::ptr::null_mut__ {
        *v35 = 0x8000000000000002;
        v35[1] = v47 as u64;
        v35[2] = v49 as u64;
        /* kuna: unstructured goto to label_103562c84 */ panic!("kuna: unstructured goto to label_103562c84");
      }
    }
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
    if v35 != core::ptr::null_mut__ {
      v43 = *(a1[1] as *mut u64);
      v35[1] = *(&mut (*a1)[8] as *mut u64);
      v35[2] = v43;
      v35[3] = *(&mut a1[1][8] as *mut u64);
      v43 = 0x8000000000000000;
// label_103562000:
      *v35 = v43;
      /* kuna: unstructured goto to label_103562c84 */ panic!("kuna: unstructured goto to label_103562c84");
    }
  }
  loop {
    v37 = v47;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
    v42 = v55;
// label_103562d4c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
    v55 = v50;
// label_103562d58:
    v41 = v49;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_103562d64:
    v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v101 = SUB168(v6._0_16_,8);
    v28 = SUB168(v6._0_16_,0);
    *(&mut (*v55)[8] as *mut u64) = v101;
    v55[1][0] = 1;
    v50 = v42;
// label_103562700:
    *(*v55 as *mut i64) = v28 + 1;
    v6._0_16_ = dat_1096ec218;
    v25 = core::ptr::null_mut__;
    v99 = 8;
    *(&mut v56[4][8] as *mut [u8; 16]) = dat_1096ec208;
    *(&mut v56[5][8] as *mut [u8; 16]) = v6._0_16_;
    v100 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut [u8; 16];
    if v42 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562e04 */ panic!("kuna: unstructured goto to label_103562e04");
    }
    *(*v42 as *mut u32) = 0x65707974;
    v29 = 4;
    v105 = v42;
    v106 = 4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut [u8; 16];
    if v42 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562e10 */ panic!("kuna: unstructured goto to label_103562e10");
    }
    v53 = &mut v25;
    *(&mut (*v42)[8] as *mut u16) = 0x6e6f;
    *(*v42 as *mut u64) = dat_107eb0f7a;
    v20._0_16_ = dat_107bc1a10;
    v107 = v42;
    v30 = 0xa as *mut [u8; 16];
    v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v28,&mut v29);
    v24._0_16_ = v56[0xc];
    v102 = v106 as *mut [u8; 16];
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&mut v19,&mut v25,v43,v24,v20);
    v24._0_8_ = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
    v24[0xf] = v72;
    v24._8_7_ = v71;
    v102 = CONCAT44(v73,v23) as *mut [u8; 16];
    v103 = CONCAT44(v75,v74);
    v4._8_8_ = v77 as u64;
    v4._0_8_ = v76 as u64;
    v5._8_8_ = v79;
    v5._0_8_ = v78 as u64;
    v104 = v80;
    if v24._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(2,1) as *mut [u8; 16];
    if v42 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562e1c */ panic!("kuna: unstructured goto to label_103562e1c");
    }
    v46 = v97;
    v54 = v32;
    *(*v42 as *mut u16) = 0x6469;
    v29 = 2;
    v105 = v42;
    v106 = 2;
    v62 = SUB81(a1,0);
    if v32 != core::ptr::null_mut__ {
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsdNV5Aq88hmr_5agent(&mut v19,v97,0,1,1);
      a1 = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27))) as *mut [u8; 16];
      if v19 & 1 == 0 {
        v51 = CONCAT17(v72,v71) as *mut [u8; 16];
        if v46 != core::ptr::null_mut__ {
          memcpy(v51,&mut v54[1],v46 as u64);
        }
        v20._0_8_ = 0x8000000000000003;
        v55 = v46;
        /* kuna: unstructured goto to label_103562928 */ panic!("kuna: unstructured goto to label_103562928");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,CONCAT17(v72,v71));
// label_103562d84:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorOutputOther_,0x37,v26,0x1096ec2f0,0x1096ec3d0);
// label_103562da8:
      v55 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v54,v53) as *mut [u8; 16];
      v50 = v46;
      v42 = v50;
      v17 = v72;
      v46 = v31;
      v48 = v98;
      /* kuna: unstructured goto to label_103562db4 */ panic!("kuna: unstructured goto to label_103562db4");
    }
    v20._0_8_ = 0x8000000000000000;
// label_103562928:
    v20._8_8_ = a1 as u64;
    v107 = v51;
    v30 = v55;
    v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v28,&mut v29);
    v24._0_16_ = v56[0xc];
    v102 = v106 as *mut [u8; 16];
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&mut v19,&mut v25,v43,v24,v20);
    v24._0_8_ = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
    v24[0xf] = v72;
    v24._8_7_ = v71;
    v102 = CONCAT44(v73,v23) as *mut [u8; 16];
    v103 = CONCAT44(v75,v74);
    v4._8_8_ = v77 as u64;
    v4._0_8_ = v76 as u64;
    v5._8_8_ = v79;
    v5._0_8_ = v78 as u64;
    v104 = v80;
    if v24._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut [u8; 16];
    if v55 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
    }
    v42 = v98;
    v55[1][0] = 0x74;
    *v55 = dat_107eb0f43;
    v29 = 0x11;
    v105 = v55;
    v106 = 0x11;
    if 0 <= (v98 as i64) {
      /* kuna: unstructured goto to label_1035629e8 */ panic!("kuna: unstructured goto to label_1035629e8");
    }
    v43 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v42);
// label_1035629e8:
      v55 = v31;
      if v42 == core::ptr::null_mut__ {
        v44 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_103562a20 */ panic!("kuna: unstructured goto to label_103562a20");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v43 = 1;
      v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v42,1) as *mut ();
      if !(v44 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v44,&mut v55[1],v42 as u64);
// label_103562a20:
    v20._8_8_ = v42 as u64;
    v20._0_8_ = 0x8000000000000003;
    v30 = v42;
    v107 = v44;
    v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v28,&mut v29);
    v24._0_16_ = v56[0xc];
    v102 = v106 as *mut [u8; 16];
    v46 = &mut v24;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&mut v19,&mut v25,v43,v24,v20);
    v24._0_8_ = CONCAT17(v70,CONCAT25(v69,CONCAT14(v68,v27)));
    v24[0xf] = v72;
    v24._8_7_ = v71;
    v102 = CONCAT44(v73,v23) as *mut [u8; 16];
    v103 = CONCAT44(v75,v74);
    v4._8_8_ = v77 as u64;
    v4._0_8_ = v76 as u64;
    v5._8_8_ = v79;
    v5._0_8_ = v78 as u64;
    v104 = v80;
    if v24._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    }
    v43 = *(&mut v56[5][8] as *mut u64);
    v57 = *(v56[6] as *mut u64);
    v58 = *(&mut v56[6][8] as *mut u64);
    *(v41[2] as *mut u64) = *(v56[5] as *mut u64);
    *(&mut v41[2][8] as *mut u64) = v43;
    *(v41[3] as *mut u64) = v57;
    *(&mut v41[3][8] as *mut u64) = v58;
    *(v41[4] as *mut u64) = v101;
    v43 = *(v56[4] as *mut u64);
    v57 = *(&mut v56[4][8] as *mut u64);
    *v41 = v56[3];
    *(v41[1] as *mut u64) = v43;
    *(&mut v41[1][8] as *mut u64) = v57;
    v72 = ((v41 as u64) >> 0x38) as u8;
    v71 = SUB87(v41,0);
    v73 = 0;
    v23 = 1;
    v70 = SUB161(dat_107e08d20,0xf);
    v69 = SUB162(dat_107e08d20,0xd);
    v68 = SUB161(dat_107e08d20,0xc);
    v27 = SUB164(dat_107e08d20,8);
    v67 = SUB161(dat_107e08d20,7);
    v66 = SUB162(dat_107e08d20,5);
    v65 = SUB161(dat_107e08d20,4);
    v64 = SUB161(dat_107e08d20,3);
    v63 = SUB162(dat_107e08d20,1);
    v19 = SUB161(dat_107e08d20,0);
    v24._0_16_ = ZEXT816(1) << 0x40;
    v102 = core::ptr::null_mut__;
    v107 = 0x60000020 as *mut [u8; 16];
    v20._8_8_ = 0x1096ec3a0;
    v20._0_8_ = v46 as u64;
    v34 = __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v19,v20);
    v60 = v102;
    v54 = v55;
    if v34 != 0 {
      /* kuna: unstructured goto to label_103562d84 */ panic!("kuna: unstructured goto to label_103562d84");
    }
    v46 = v24._0_8_ as *mut [u8; 16];
    v43 = v24._8_8_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x107eb0f24,0x1f);
    v6._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v60);
    v53 = SUB168(v6._0_16_,8);
    v54 = SUB168(v6._0_16_,0);
    if v53 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v53,v54) as *mut [u8; 16];
    }
    else {
      v61 = v54;
    }
    if v61 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562da8 */ panic!("kuna: unstructured goto to label_103562da8");
    }
    *(*v61 as *mut u64) = 1;
    *(&mut (*v61)[8] as *mut u64) = 1;
    memcpy(&mut v61[1],v43 as *mut (),v60 as u64);
    if v46 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v46,1);
    }
    v42 = v109;
    v41 = v108;
    v22 = v21;
    *(&mut (*v56)[3] as *mut u32) = CONCAT31(v111,v110);
    a1 = (v30 as u64 & 0xff) as *mut [u8; 16];
    v114 = ((v30 as u64) >> 0x28) as [u8; 3];
    v113._0_3_ = *(&mut v56[0xf][1] as *mut u32) as [u8; 3];
    v113._3_1_ = ((v30 as u64) >> 0x20) as u8;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v19);
    v33 = *(*v55 as *mut i64);
    *(*v55 as *mut i64) = v33 + -1;
    LORelease();
    if v33 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v31);
    }
    if v32 != core::ptr::null_mut__ {
      v33 = *(*v32 as *mut i64);
      *(*v32 as *mut i64) = v33 + -1;
      LORelease();
      if v33 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v32);
      }
    }
    v55 = 0xfe as *mut [u8; 16];
    v48 = v37;
    v46 = v37;
    v56 = v41;
// label_103562c04:
    v47 = v48;
    v48 = v50;
    v37 = v56;
// label_103562c08:
    v49 = &mut v21 as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
    v50 = v48;
    v51 = v60;
    v56 = v37;
    if !(v35 == core::ptr::null_mut__) {
      break;
    }
  }
  *((v35 as i64 + 9) as *mut u32) = v115;
  *((v35 as i64 + 0xc) as *mut u32) = CONCAT31(v96,v95);
  *(&mut v35[2] as *mut u8) = v62;
  *((v35 as i64 + 0x11) as *mut u32) = v22;
  *((v35 as i64 + 0x14) as *mut u32) = CONCAT31(v94,v93);
  v35[3] = v46 as u64;
  v35[4] = v48 as u64;
  *(&mut v35[5] as *mut u8) = a1 as u8;
  *((v35 as i64 + 0x29) as *mut u32) = v113;
  *((v35 as i64 + 0x2c) as *mut u32) = CONCAT31(v114,v113._3_1_);
  v35[6] = v37 as u64;
  v35[7] = v42 as u64;
  *v35 = 0x8000000000000008;
  *(&mut v35[1] as *mut u8) = v55 as u8;
  v35[8] = v61 as u64;
  v35[9] = v60 as u64;
  v35[10] = v47 as u64;
// label_103562c84:
  *a0 = 1;
  a0[1] = v35 as u64;
  a0[2] = 1;
  return;
}
