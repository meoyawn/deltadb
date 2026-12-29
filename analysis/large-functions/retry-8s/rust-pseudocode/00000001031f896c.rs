// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1031f896c; symbol: __RNvNtCsjRfj4QlNGuc_5tools12delta_thread21format_thread_outputs

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools12delta_thread21format_thread_outputs(mut a0: *mut *const (), mut a1: i64, mut a2: u64, mut a3: *mut (), mut a4: i64, mut a5: u32, mut a6: i64, mut a7: u64) // return-dupe x7
{
  let mut v1: i32; // tmp
  let mut v2: [u8; 16]; // q0 | ram 0x107e85c62 | ram 0x107e85c70
  let mut v3: [u8; 16]; // q0
  let mut v4: [u8; 16]; // q0 | stack - 0x2d8 | stack - 0x380 | stack - 0x3a0
  let mut v5: [u8; 16]; // q0 | stack - 0x2c8
  let mut v6: [u8; 16]; // q0 | stack - 0x247 | stack - 0x248 | stack - 0x2d0
  let mut v7: [u8; 16]; // d1 | q1 | stack - 0x236 | stack - 0x237 | stack - 0x238 | stack - 0x2c0 | x1
  let mut v8: [u8; 16]; // q0
  let mut v9: [u8; 16]; // q0 | stack - 0x130 | stack - 0x138
  let mut v10: [u8; 16]; // q0 | stack - 0x118 | stack - 0x120
  let mut v11: [u8; 16]; // q0
  let mut v12: [u8; 16]; // tmp
  let mut v13: [u8; 16]; // stack - 0x258 | stack - 0x268 | x9
  let mut v14: [u8; 16]; // stack - 0x128 | stack - 0x248 | stack - 0x258 | stack - 0x268 | x19
  let mut v15: [u8; 16]; // stack - 0x258 | stack - 0x268 | x8
  let mut v16: [u8; 16]; // q0 | stack - 0x258 | stack - 0x260 | stack - 0x268 | stack - 0x338 | stack - 0xd0 | x1:x0 | x9
  let mut v17: [u8; 16]; // stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0xd0 | x21
  let mut v18: [u8; 16]; // stack - 0x258 | stack - 0x268 | x9
  let mut v19: [u8; 16]; // stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0xd0 | x21
  let mut v20: [u8; 16]; // stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0xd0 | x21
  let mut v21: [u8; 16]; // stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0xd0 | x21
  let mut v22: [u8; 16]; // stack - 0x248 | stack - 0x258 | stack - 0x260 | stack - 0x268 | x8
  let mut v23: [u8; 8]; // stack - 0x2f0 | x21 | x23
  let mut v24: u64; // stack - 0x268 | stack - 0x270 | stack - 0x3f0 | stack - 0xc8 | x19 | x2 | x20 | x22 | x24
  let mut v25: u64; // stack - 0xc8 | x25
  let mut v26: u8; // stack - 0x248
  let mut v27: u8; // stack - 0x248
  let mut v28: [u8; 7]; // stack - 0x247
  let mut v29: [u8; 7]; // stack - 0x247
  let mut v30: *mut *const (); // stack - 0x340 | x1 | x10 | x19 | x8 | x9
  let mut v31: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x340 | stack - 0xd0 | w8 | x0 | x1 | x19 | x20 | x24 | x26 | x8 | x9
  let mut v32: [u8; 8]; // d7 | q0 | stack - 0x270 | stack - 0x2f0 | w8 | x1 | x20 | x21 | x23 | x8
  let mut v33: [u8; 16]; // d0 | q0 | q1 | stack - 0x248 | stack - 0x258 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0x338 | stack - 0x3f0 | stack - 0x3f8 | stack - 0xd0 | w8 | x1 | x19 | x2 | x20 | x21 | x22 | x24 | x25 | x8 | x9
  let mut v34: [u8; 16]; // q0 | ram 0x10968e240 | stack - 0x360 | stack - 0xd0 | w8 | x1 | x19 | x21 | x22 | x8 | x9
  let mut v35: *mut *const (); // stack - 0xf0 | x1 | x27 | x8
  let mut v36: [u8; 17]; // stack - 0x81
  let mut v37: i64; // q7 | stack - 0x2e8 | x0 | x19 | x20 | x21 | x24 | x9
  let mut v38: i64; // stack - 0x108 | x1 | x8
  let mut v39: u64; // d0 | d6 | stack - 0x260 | stack - 0x270 | stack - 0x2e0 | stack - 0x2f0 | x1 | x19 | x20 | x21 | x8
  let mut v40: i64; // stack - 0x138 | x1
  let mut v41: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe7120 | stack - 0x128 | stack - 0x130 | stack - 0x248 | stack - 0x250 | stack - 0x258 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x3a8 | stack - 0x3f0 | stack - 0xc0 | stack - 0xd0 | x0 | x12 | x19 | x21 | x22 | x23 | x24 | x6 | x8 | x9
  let mut v42: i64; // stack - 0x120 | x1
  let mut v43: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x270 | x1
  let mut v44: u64; // d0 | stack - 0x168 | x8
  let mut v45: *mut *const (); // stack - 0x180 | x8 | x9
  let mut v46: *mut *const (); // stack - 0x150 | stack - 0x3d0 | stack - 0xf0 | x27 | x8
  let mut v47: *mut *const (); // stack - 0x1d0 | x8 | x9
  let mut v48: *mut *const (); // stack - 0x1b8 | x8
  let mut v49: i64; // stack - 0x188 | x19
  let mut v50: *mut *const (); // stack - 0xd8 | x26
  let mut v51: i64; // q0 | q6 | stack - 0x258 | stack - 0x2d8 | x1
  let mut v52: i64; // stack - 0x1e8 | stack - 0x3f8 | stack - 0xd0 | x9
  let mut v53: *mut *const (); // q0 | q3 | stack - 0x218 | stack - 0x298
  let mut v54: [u8; 16]; // d2 | q0 | q2 | stack - 0x22e | stack - 0x22f | stack - 0x230 | stack - 0x2b0 | x1
  let mut v55: *mut u64; // d0 | d3 | stack - 0x220 | stack - 0x2a0
  let mut v56: *mut u8; // stack - 0xc8 | x0
  let mut v57: *mut *const (); // stack - 0x140 | stack - 0x148 | stack - 0x1c0 | stack - 0x240 | stack - 0x258 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0x2e8 | stack - 0x340 | stack - 0x3b0 | stack - 0x3d8 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | x0 | x1 | x19 | x20 | x21 | x23 | x24 | x25 | x26 | x27 | x28 | x8
  let mut v58: u64; // x1
  let mut v59: *mut *const (); // x1
  let mut v60: u64; // stack - 0x250 | stack - 0x260 | stack - 0x270 | stack - 0x358 | stack - 0x3f8 | stack - 0xd0 | x0 | x19 | x2 | x21 | x8 | x9
  let mut v61: i64; // d0 | stack - 0x188 | stack - 0x1c8 | stack - 0x248 | stack - 0x260 | stack - 0x2c8 | stack - 0x2e8 | stack - 0x330 | stack - 0x348 | stack - 0x350 | stack - 0x3b0 | stack - 0xc0 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x24 | x26 | x27 | x28 | x8 | x9
  let mut v62: *mut *const (); // stack - 0x148 | stack - 0x2d0 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x338 | stack - 0x3b0 | stack - 0x3e0 | stack - 0xe8 | x0 | x20 | x21 | x23 | x26 | x27 | x28 | x8
  let mut v63: *mut u64; // stack - 0x178 | stack - 0x358 | stack - 0x3e8 | x0 | x19 | x20 | x21 | x22 | x8 | x9
  let mut v64: *mut u64; // stack - 0x2e8 | x0 | x8
  let mut v65: u64; // stack - 0x2e0 | stack - 0x2f0 | x1 | x19 | x20 | x8
  let mut v66: *mut i64; // x21 | x9
  let mut v67: u64; // stack - 0x248 | stack - 0x258 | stack - 0x268 | stack - 0x2f0 | stack - 0x3c8 | stack - 0x3e0 | stack - 0xd0 | x1 | x10 | x2 | x21 | x22 | x23 | x24 | x27 | x7 | x8 | x9
  let mut v68: *mut u8; // x19
  let mut v69: *mut *const (); // stack - 0x1c0 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0x2e8 | stack - 0xd0 | x0 | x19 | x20
  let mut v70: *mut *const (); // stack - 0xd0 | x20 | x22
  let mut v71: *mut [u8; 16]; // x0 | x19 | x20
  let mut v72: *mut *const (); // stack - 0x150 | stack - 0x1a8 | stack - 0x1c0 | stack - 0x340 | stack - 0x3d0 | stack - 0xf0 | x1 | x20 | x27 | x8
  let mut v73: *mut i64; // x15 | x22
  let mut v74: *mut i64; // x22
  let mut v75: u64; // stack - 0x260 | stack - 0x270 | stack - 0xc8 | x0 | x1 | x19 | x22 | x23
  let mut v76: i64; // stack - 0x250 | stack - 0x258 | stack - 0x260 | x19 | x21 | x22 | x24 | x9
  let mut v77: *mut *const (); // stack - 0x148 | stack - 0x1a8 | stack - 0x1c0 | stack - 0x3b0 | stack - 0xd8 | stack - 0xe8 | x0 | x19 | x20 | x22 | x23 | x24 | x26 | x28 | x8
  let mut v78: *mut [u8; 16]; // x0 | x19 | x20 | x22 | x25 | x28 | x8
  let mut v79: i64; // x25
  let mut v80: *mut *const (); // stack - 0x170 | stack - 0x1c0 | stack - 0x3c0 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x25
  let mut v81: i64; // d0 | stack - 0x1c8 | stack - 0x248 | stack - 0x250 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0xc8 | x10 | x16 | x19 | x2 | x20 | x21 | x22 | x25 | x26 | x8 | x9
  let mut v82: *mut *const (); // stack - 0x150 | stack - 0x3d0 | stack - 0xf0 | x27 | x8
  let mut v83: *mut *const (); // stack - 0x140 | stack - 0x3d8 | stack - 0xe0 | x19 | x28 | x8
  let mut v84: *mut *const (); // stack - 0x140 | stack - 0x148 | stack - 0x3b0 | stack - 0x3d8 | stack - 0xe0 | stack - 0xe8 | x19 | x23 | x26 | x28 | x8
  let mut v85: *mut *const (); // stack - 0x340 | stack - 0x3d8 | x8 | x9
  let mut v86: *mut *const (); // stack - 0x1c0 | stack - 0x3d0 | x0 | x8
  let mut v87: *mut *const (); // stack - 0x338 | stack - 0x3b0 | x8
  let mut v88: i64; // d1 | ram 0x10968e250 | stack - 0x350 | stack - 0xc0 | x1 | x19 | x20 | x21 | x8
  let mut v89: i64; // q1 | ram 0x10968e258 | stack - 0x348 | x20
  let mut v90: *mut *const (); // stack - 0x268 | stack - 0x338 | x20 | x8
  let mut v91: i64; // stack - 0x260 | stack - 0x330 | stack - 0xc0 | x24 | x27 | x8 | x9
  let mut v92: u64; // stack - 0x328 | stack - 0xc0 | x8
  let mut v93: u64; // d0 | stack - 0x320
  let mut v94: [u8; 16]; // d1 | q0 | q2 | stack - 0x318
  let mut v95: [u8; 16]; // q1 | q3 | stack - 0x308 | x8
  let mut v96: *mut *const (); // d1 | stack - 0x2d0 | stack - 0x2f0 | stack - 0x338 | x0 | x20
  let mut v97: i64; // q1 | stack - 0x2c8 | stack - 0x2e8 | stack - 0x330 | stack - 0x370 | stack - 0x390 | stack - 0xc0 | x24 | x8
  let mut v98: i64; // d1 | d4 | stack - 0x210 | stack - 0x290 | x1
  let mut v99: u64; // q1 | q4 | stack - 0x208 | stack - 0x288
  let mut v100: u64; // d0 | d5 | stack - 0x200 | stack - 0x280
  let mut v101: u64; // q0 | q5 | stack - 0x1f8 | stack - 0x278
  let mut v102: u8; // stack - 0x250
  let mut v103: [u8; 7]; // stack - 0x24f
  let mut v104: u8; // stack - 0x248
  let mut v105: [u8; 7]; // stack - 0x247
  let mut v106: *mut *const (); // d0 | stack - 0x148 | stack - 0x240 | stack - 0x2c0 | stack - 0x3b0 | stack - 0xe8 | x23 | x26 | x27 | x28 | x8
  let mut v107: u8; // stack - 0x238
  let mut v108: u8; // stack - 0x237
  let mut v109: [u8; 6]; // stack - 0x236
  let mut v110: u8; // stack - 0x230 | w8
  let mut v111: u8; // stack - 0x22f | w8
  let mut v112: [u8; 6]; // stack - 0x22e
  let mut v113: *mut *const (); // q1 | stack - 0x228 | stack - 0x2a8
  let mut v114: *mut u64; // d0 | stack - 0x220 | x8
  let mut v115: *mut *const (); // q0 | stack - 0x218
  let mut v116: i64; // d1 | stack - 0x210
  let mut v117: u64; // q1 | stack - 0x208
  let mut v118: u64; // d0 | stack - 0x200
  let mut v119: u64; // q0 | stack - 0x1f8
  let mut v120: *mut *const (); // stack - 0x1e0
  let mut v121: i64; // stack - 0x1d8 | stack - 0xc0 | x8
  let mut v122: i64; // stack - 0x1c8 | x0 | x26 | x8
  let mut v123: *mut *const (); // stack - 0x1c0 | x1 | x19 | x20 | x21 | x22 | x25 | x8
  let mut v124: i64; // stack - 0x1b0 | x8
  let mut v125: *mut *const (); // stack - 0x1a8 | x19 | x20 | x8
  let mut v126: u64; // stack - 0x190 | stack - 0x260 | x8
  let mut v127: *mut u64; // stack - 0x178 | x0 | x19 | x8 | x9
  let mut v128: *mut *const (); // stack - 0x170 | x19 | x22 | x8
  let mut v129: u64; // q0 | stack - 0x160 | x9
  let mut v130: u64; // stack - 0x158 | x8
  let mut v131: *mut *const (); // stack - 0x148 | stack - 0x3b0 | stack - 0xe8 | x23 | x26 | x28 | x8
  let mut v132: *mut *const (); // stack - 0x140 | stack - 0x3d8 | stack - 0xe0 | x19 | x28 | x8
  let mut v133: u64; // stack - 0x130 | stack - 0x260 | stack - 0x3f0 | x22
  let mut v134: u64; // stack - 0x128 | stack - 0x248 | stack - 0x258 | stack - 0x268 | x19 | x9
  let mut v135: u64; // stack - 0x118
  let mut v136: u64; // stack - 0x110 | x9
  let mut v137: *mut [u8; 16]; // stack - 0x100 | x0 | x8
  let mut v138: i64; // stack - 0x260 | stack - 0xf8 | x1 | x8
  let mut v139: *mut *const (); // stack - 0xe8 | x0 | x23 | x26 | x8
  let mut v140: *mut *const (); // stack - 0xe0 | x1 | x19 | x28 | x8 | x9
  let mut v141: [u8; 16]; // q0 | stack - 0x260 | stack - 0x270 | stack - 0x328 | stack - 0x330 | stack - 0xc0 | x1 | x22 | x24 | x8
  let mut v142: u64; // d0 | stack - 0x320 | stack - 0xb0 | stack - 0xd0 | x8
  let mut v143: u64; // q0 | stack - 0x318 | stack - 0xa8 | stack - 0xc8 | x9
  let mut v144: u64; // d1 | stack - 0x310 | stack - 0xa0
  let mut v145: u64; // q1 | stack - 0x308 | stack - 0x98
  let mut v146: u64; // stack - 0x300 | stack - 0x90 | x8
  
  if a5 & 1 != 0 { // branch-flip
    if a7 != 0 {
      /* kuna: unstructured goto to label_1031f89ac */ panic!("kuna: unstructured goto to label_1031f89ac");
    }
// label_1031faefc:
    v86 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_non_discovery_output_has_exactly_one_commanddelta_thread_returned_invalid_thread_status_JSONfailed_to_serialize_filtered_thread_status_JSON_commands__must_contain_at_least_one_thread_command__load_the__delta_threads__skill_for_usagea____help__or___h__command_must_run_by_itself_,0x2c,0x10968f7b8) as *mut *const ();
    v80 = a0;
// label_1031faf14:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v86,&mut v80[-2],v80,0x10968f800);
// label_1031faf28:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
// label_1031faf34:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
    v72 = v59;
// label_1031faf40:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v69,v72,0x10968f818);
// label_1031faf50:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v80);
  }
  else {
    if a4 != 0 {
      v61 = a4 * 0x18;
      v66 = (a3 as i64 + 0x10) as *mut i64;
      loop {
        v73 = v66[-1] as *mut i64;
        v81 = *v66;
        if v81 != 4 { // branch-flip
          if v81 != 6 { // branch-flip
            if (v81 != 0xd || (*v73 != 0x6c65722d646e6966 || *((v73 as i64 + 5) as *mut i64) != 0x746e6176656c6572)) {
// label_1031f8a9c:
              if a7 == 0 {
                /* kuna: unstructured goto to label_1031faefc */ panic!("kuna: unstructured goto to label_1031faefc");
              }
              if a4 != 1 {
                /* kuna: unstructured goto to label_1031f89ac */ panic!("kuna: unstructured goto to label_1031f89ac");
              }
              v61 = *((a3 as i64 + 0x10) as *mut i64);
              if v61 != 4 {
                /* kuna: unstructured goto to label_1031faccc */ panic!("kuna: unstructured goto to label_1031faccc");
              }
              if **((a3 as i64 + 8) as *mut *mut i32) != 0x776f6873 {
                /* kuna: unstructured goto to label_1031f89ac */ panic!("kuna: unstructured goto to label_1031f89ac");
              }
              v60 = *(*((a6 + 8) as *mut [u8; 16]) as *mut u64);
              v31._0_16_ = *((a6 + 8) as *mut [u8; 16]);
              v41._0_16_ = ZEXT816(0);
              v103 = ((v60 as u64) >> 8) as [u8; 7];
              v102 = v60 as u8;
              v105 = ((*((a6 + 0x10) as *mut u64) as u64) >> 8) as [u8; 7];
              v104 = *((a6 + 0x10) as *mut u64) as u8;
              __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB4_5value5ValueEECsjRfj4QlNGuc_5tools(v33,v31);
              v60 = v33._0_8_;
              if v33._0_8_ == -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtB1y_5error5ErrorEECsjRfj4QlNGuc_5tools(v33);
                /* kuna: unstructured goto to label_1031f89ac */ panic!("kuna: unstructured goto to label_1031f89ac");
              }
              v24 = v33._8_8_;
              v61 = v141._0_8_;
              if v141._0_8_ == 0 {
                /* kuna: unstructured goto to label_1031f8b5c */ panic!("kuna: unstructured goto to label_1031f8b5c");
              }
              v79 = v141._0_8_ * 0x48;
              v76 = v33._8_8_ + v79;
              v75 = v58;
              v81 = v33._8_8_;
              /* kuna: unstructured goto to label_1031f8b20 */ panic!("kuna: unstructured goto to label_1031f8b20");
            }
          }
          else if *(v73 as *mut i32) != 0x72616573 || *((v73 as i64 + 4) as *mut i16) != 0x6863 {
            /* kuna: unstructured goto to label_1031f8a9c */ panic!("kuna: unstructured goto to label_1031f8a9c");
          }
        }
        else if *(v73 as *mut i32) != 0x7473696c {
          /* kuna: unstructured goto to label_1031f8a9c */ panic!("kuna: unstructured goto to label_1031f8a9c");
        }
        v66 = &mut v66[3];
        v61 -= 0x18;
        if !(v61 != 0) {
          break;
        }
      }
    }
    v34._0_16_ = dat_10968e240;
    v88 = dat_10968e250;
    v89 = dat_10968e258;
    v35 = core::ptr::null_mut__;
    v139 = 0x8 as *mut *const ();
    v140 = core::ptr::null_mut__;
    if a7 != 0 { // branch-flip
      v61 = a6 + a7 * 0x18;
      loop {
        v60 = *(*((a6 + 8) as *mut [u8; 16]) as *mut u64);
        v31._0_16_ = *((a6 + 8) as *mut [u8; 16]);
        v41._0_16_ = ZEXT816(0);
        v103 = ((v60 as u64) >> 8) as [u8; 7];
        v102 = v60 as u8;
        v105 = ((*((a6 + 0x10) as *mut u64) as u64) >> 8) as [u8; 7];
        v104 = *((a6 + 0x10) as *mut u64) as u8;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB4_5value5ValueEECsjRfj4QlNGuc_5tools(v32,v31);
        v23 = v32._0_8_;
        v69 = v37;
        if v32._0_8_ == 0xffffffffffffffff {
          v77 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECsjRfj4QlNGuc_5tools(v37,0x107e85cbf,0x29) as *mut *const ();
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsjRfj4QlNGuc_5tools12delta_thread21ThreadDiscoveryResultENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v35);
// label_1031f9e0c:
          if v35 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,(v35 as i64) << 7,8);
          }
          v60 = v34._8_8_;
          if v34._8_8_ != 0 {
            if v89 != 0 {
              v73 = (v34._0_8_ + 8) as *mut i64;
              v61 = *(v34._0_8_ as *mut i64);
              v67 = CONCAT17(-(0 <= v61),CONCAT16(-(b'\0' <= (((v61 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v61 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v61 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v61 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v61 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v61 as u64) >> 8) as u8)),-(b'\0' <= (v61 as u8))))))))) & 0x8080808080808080;
              v66 = v34._0_8_ as *mut i64;
              v61 = v89;
              loop {
                while v67 == 0 {
                  v74 = &mut v73[1];
                  v81 = *v73;
                  v66 = &mut v66[-0x18];
                  v67 = CONCAT17(-(0 <= v81),CONCAT16(-(b'\0' <= (((v81 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v81 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v81 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v81 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v81 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v81 as u64) >> 8) as u8)),-(b'\0' <= (v81 as u8))))))))) & 0x8080808080808080;
                  v73 = v74;
                }
                v65 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
                v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
                v1 = ((LZCOUNT(v65 >> 0x20 | v65 << 0x20) as u64) >> 3) as i32;
                if v66[-v1 as i64 * 3 + -3] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66[-v1 as i64 * 3 + -2],v66[-v1 as i64 * 3 + -3],1);
                }
                v67 = v67 - 1 & v67;
                v61 -= 1;
                if !(v61 != 0) {
                  break;
                }
              }
            }
            v61 = v60 * 0x19 + 0x21;
            if v61 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._0_8_ + v60 * -0x18 + -0x18,v61,8);
            }
          }
          /* kuna: unstructured goto to label_1031f9660 */ panic!("kuna: unstructured goto to label_1031f9660");
        }
        v81 = v39 * 0x48;
        v57 = v37;
        if v39 != 0 {
          v76 = 0;
// label_1031f8c5c:
          v57 = *(&mut v69[v76] as *mut *mut *const ());
          if v57 != 0xffffffffffffffff as *mut *const () {
            v16._0_16_ = *(&mut v69[v76 + 8] as *mut [u8; 16]);
            v94._0_16_ = *(&mut v69[v76 + 0x28] as *mut [u8; 16]);
            v95._0_16_ = *(&mut v69[v76 + 0x38] as *mut [u8; 16]);
            v93 = SUB168(*(&mut v69[v76 + 0x18] as *mut [u8; 16]),8);
            v92 = SUB168(*(&mut v69[v76 + 0x18] as *mut [u8; 16]),0);
            v91 = SUB168(v16._0_16_,8);
            v90 = SUB168(v16._0_16_,0);
            v67 = v57 as u64 ^ 0x8000000000000000;
            if 0 <= (v57 as i64) {
              v67 = 5;
            }
            v30 = v57;
            if v67 != 4 { // branch-flip
              if v67 != 5 { // branch-flip
                v31._8_8_ = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECsjRfj4QlNGuc_5tools(&mut v30,v36,0x10969a1c0) as *mut *const ();
                v31._0_8_ = 0xffffffffffffffff as *mut u8;
                v57 = v30;
              }
              else {
                v142 = v93;
                v143 = v94._0_8_;
                v144 = v94._8_8_;
                v145 = v95._0_8_;
                v146 = v95._8_8_;
                v33._8_8_ = v90 as u64;
                v33._0_8_ = v57 as u64;
                v141._8_8_ = v92;
                v141._0_8_ = v91;
                __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtCsjRfj4QlNGuc_5tools12delta_threads0_1__NtB2W_21ThreadDiscoveryResultNtB1P_11Deserialize11deserialize9___VisitorEB2Y_(v31,v33);
              }
            }
            else {
              v141._0_8_ = v92;
              v33._0_16_ = v16._0_16_;
              __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvNtCsjRfj4QlNGuc_5tools12delta_threads0_1__NtBZ_21ThreadDiscoveryResultNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorEB11_(v31,v33);
            }
            if (v57 as i64) < 0 {
              if v57 != 0x8000000000000004 as *mut *const () {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&mut v30);
              }
            }
            v60 = v31._0_8_ as u64;
            v24 = v31._8_8_ as u64;
            if v31._0_8_ != 0xffffffffffffffff as *mut u8 {
              /* kuna: unstructured goto to label_1031f8d18 */ panic!("kuna: unstructured goto to label_1031f8d18");
            }
            v77 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECsjRfj4QlNGuc_5tools(v31._8_8_,0x107e85ce8,0x2e) as *mut *const ();
            if v81 + -0x48 != v76 {
              v57 = &mut v69[v76];
              v67 = ((v81 - v76) - 0x48) as u64 / 0x48;
              loop {
                v57 = &mut v57[0x48];
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v57);
                v67 -= 1;
                if !(v67 != 0) {
                  break;
                }
              }
            }
            if v23 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v23 as i64 * 0x48,8);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsjRfj4QlNGuc_5tools12delta_thread21ThreadDiscoveryResultENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v35);
            /* kuna: unstructured goto to label_1031f9e0c */ panic!("kuna: unstructured goto to label_1031f9e0c");
          }
          v57 = &mut v69[v76 + 0x48];
          /* kuna: unstructured goto to label_1031f8e24 */ panic!("kuna: unstructured goto to label_1031f8e24");
        }
// label_1031f8e24:
        if &mut v69[v81 - v57 as i64] != core::ptr::null_mut__ {
          v67 = &mut v69[v81 - v57 as i64] as u64 / 0x48;
          loop {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v57);
            v57 = &mut v57[0x48];
            v67 -= 1;
            if !(v67 != 0) {
              break;
            }
          }
        }
// label_1031f8e5c:
        if v23 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v23 as i64 * 0x48,8);
        }
        v83 = v140;
        v77 = v139;
        v72 = v35;
        a6 += 0x18;
        if !(a6 != v61) {
          break;
        }
      }
      v60 = v34._8_8_;
      if v34._8_8_ != 0 {
        if v89 != 0 {
          v73 = (v34._0_8_ + 8) as *mut i64;
          v61 = *(v34._0_8_ as *mut i64);
          v67 = CONCAT17(-(0 <= v61),CONCAT16(-(b'\0' <= (((v61 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v61 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v61 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v61 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v61 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v61 as u64) >> 8) as u8)),-(b'\0' <= (v61 as u8))))))))) & 0x8080808080808080;
          v66 = v34._0_8_ as *mut i64;
          v61 = v89;
          loop {
            while v67 == 0 {
              v74 = &mut v73[1];
              v81 = *v73;
              v66 = &mut v66[-0x18];
              v67 = CONCAT17(-(0 <= v81),CONCAT16(-(b'\0' <= (((v81 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v81 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v81 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v81 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v81 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v81 as u64) >> 8) as u8)),-(b'\0' <= (v81 as u8))))))))) & 0x8080808080808080;
              v73 = v74;
            }
            v65 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
            v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
            v1 = ((LZCOUNT(v65 >> 0x20 | v65 << 0x20) as u64) >> 3) as i32;
            if v66[-v1 as i64 * 3 + -3] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66[-v1 as i64 * 3 + -2],v66[-v1 as i64 * 3 + -3],1);
            }
            v67 = v67 - 1 & v67;
            v61 -= 1;
            if !(v61 != 0) {
              break;
            }
          }
        }
        v69 = core::ptr::null_mut__;
        v61 = v60 * 0x19 + 0x21;
        if v61 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._0_8_ + v60 * -0x18 + -0x18,v61,8);
        }
      }
      if v72 == 0xffffffffffffffff as *mut *const () {
// label_1031f9660:
        *(a0 as *mut u64) = 2;
        *(&mut a0[8] as *mut *mut *const ()) = v77;
        return;
      }
    }
    else {
      v72 = core::ptr::null_mut__;
      v83 = core::ptr::null_mut__;
      v77 = 0x8 as *mut *const ();
    }
    v46 = v72;
    v131 = v77;
    v132 = v83;
    __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&mut v38);
    v62 = v77;
    v82 = v72;
    v84 = v83;
    if v83 != core::ptr::null_mut__ {
      v35 = core::ptr::null_mut__;
      v139 = 0x1 as *mut *const ();
      v140 = core::ptr::null_mut__;
      v69 = 0x2 as *mut *const ();
      v80 = 0x10968f830 as *mut *const ();
      v84 = v77;
      loop {
        v61 = 0x28;
        if *(&mut v84[0x48] as *mut i64) != -1 {
          v61 = 0x58;
        }
        v81 = 0x20;
        if *(&mut v84[0x48] as *mut i64) != -1 {
          v81 = 0x50;
        }
        v81 = *(&mut v84[v81] as *mut i64);
        v57 = *(&mut v84[v61] as *mut *mut *const ());
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
        if v63 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1031fab5c */ panic!("kuna: unstructured goto to label_1031fab5c");
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v33,v84);
        v12._8_8_ = 0;
        v12._0_8_ = v57 as u64;
        v31._0_16_ = v12._0_16_ << 0x40;
        v41._8_8_ = v57 as u64;
        v41._0_8_ = v81;
        v103 = ((v81 as u64) >> 8) as [u8; 7];
        v102 = v81 as u8;
        v105 = ((&mut v57[v81] as u64) >> 8) as [u8; 7];
        v104 = SUB81(&mut v57[v81],0);
        v106 = core::ptr::null_mut__;
        v108 = 0;
        v107 = 1;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(v32,v31);
        v57 = v37;
        __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(v31,v37,v39,0x107e7621f,1);
        *v63 = v33._0_8_;
        v63[1] = v33._8_8_;
        v63[2] = v141._0_8_;
        *(&mut v63[3] as *mut [u8; 16]) = v31._0_16_;
        v63[5] = v41._0_8_;
        v34._8_8_ = v63 as u64;
        v34._0_8_ = 2;
        v88 = 2;
        if v32._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,(v32._0_8_ as i64) << 4,8);
        }
        if *(&mut v84[0x30] as *mut i64) != -1 { // branch-flip
          __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive8datetimeNtB2_13NaiveDateTime14parse_from_str(v31,*(&mut v84[0x38] as *mut u64),*(&mut v84[0x40] as *mut u64),0x107e8596c,0x15);
          if v31._0_4_ != 0 {
            v32._0_12_ = SUB1612(v31._0_16_,0);
            __RNvNtCs5yj3heXl1W2_12delta_common13relative_time20format_relative_time(&mut v30,v32,&mut v38);
            if v30 != 0xffffffffffffffff as *mut *const () {
              v61 = v88;
              if v88 == v34._0_8_ {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(v34);
              }
              v78 = (v34._8_8_ + v61 * 0x18) as *mut [u8; 16];
              v3._8_8_ = v90 as u64;
              v3._0_8_ = v30 as u64;
              *v78 = v3._0_16_;
              *(v78[1] as *mut i64) = v91;
              v88 = v61 + 1;
            }
            /* kuna: unstructured goto to label_1031f9334 */ panic!("kuna: unstructured goto to label_1031f9334");
          }
          v30 = 0xffffffffffffffff as *mut *const ();
          if v84[0x78] as u8 & 1 == 0 {
            /* kuna: unstructured goto to label_1031f93b4 */ panic!("kuna: unstructured goto to label_1031f93b4");
          }
// label_1031f933c:
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
          if v63 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1031faf34 */ panic!("kuna: unstructured goto to label_1031faf34");
          }
          v61 = v88;
          *v63 = 0x6465766968637261;
          if v88 == v34._0_8_ {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(v34);
          }
          v64 = (v34._8_8_ + v61 * 0x18) as *mut u64;
          *v64 = 8;
          v64[1] = v63 as u64;
          v64[2] = 8;
          v88 = v61 + 1;
          v61 = v88;
        }
        else {
// label_1031f9334:
          if v84[0x78] as u8 & 1 != 0 {
            /* kuna: unstructured goto to label_1031f933c */ panic!("kuna: unstructured goto to label_1031f933c");
          }
// label_1031f93b4:
          v61 = v88;
        }
        __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(v31,v34._8_8_,v61,0x107e85d55,3);
        v32._0_16_ = v31._0_16_;
        v39 = v41._0_8_;
        v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v31._0_8_ = v32;
        __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v35,0x10968f830,0x10935a902,v31);
        if v32._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v32._0_8_,1);
        }
        if *(&mut v84[0x60] as *mut i64) != -1 {
          v81 = *(*(&mut v84[0x68] as *mut [u8; 16]) as *mut i64);
          v41._0_16_ = *(&mut v84[0x68] as *mut [u8; 16]);
          v61 = v81 + *(&mut v84[0x70] as *mut u64);
          v13._8_8_ = 0;
          v13._0_8_ = *(&mut v84[0x70] as *mut u64);
          v31._0_16_ = v13._0_16_ << 0x40;
          v103 = ((v81 as u64) >> 8) as [u8; 7];
          v102 = v81 as u8;
          v105 = ((v61 as u64) >> 8) as [u8; 7];
          v104 = v61 as u8;
          v106 = core::ptr::null_mut__;
          v108 = 0;
          v107 = 1;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(v32,v31);
          v57 = v37;
          __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(v31,v37,v39,0x107e7621f,1);
          v33._0_16_ = v31._0_16_;
          v141._0_8_ = v41._0_8_;
          if v32._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,(v32._0_8_ as i64) << 4,8);
          }
          if v141._0_8_ != 0 {
            v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v31._0_8_ = v33;
            __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v35,0x10968f830,0x1093a9893,v31);
          }
          if v33._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33._8_8_,v33._0_8_,1);
          }
        }
        if v35 == v140 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v35,v140,1,1,1);
        }
        v139[v140 as i64] = 10;
        v140 = &mut v140[1];
        if v88 != 0 {
          v63 = (v34._8_8_ + 8) as *mut u64;
          v61 = v88;
          loop {
            if v63[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v63,v63[-1],1);
            }
            v63 = &mut v63[3];
            v61 -= 1;
            if !(v61 != 0) {
              break;
            }
          }
        }
        if v34._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._8_8_,v34._0_8_ * 0x18,8);
        }
        v84 = &mut v84[0x80];
        if !(v84 != &mut v77[v83 as i64 * 0x80]) {
          break;
        }
      }
      v16._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v139,v140);
      v67 = SUB168(v16._0_16_,8);
      if (v67 as i64) <= -1 {
        v69 = core::ptr::null_mut__;
        v62 = 0x107e7621f as *mut *const ();
        v82 = 0x1 as *mut *const ();
// label_1031f9570:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v69,v67);
        /* kuna: unstructured goto to label_1031f957c */ panic!("kuna: unstructured goto to label_1031f957c");
      }
      if v67 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v69 = 0x1 as *mut *const ();
        v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v67,1) as *mut u64;
        v84 = v83;
        if v63 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1031f9570 */ panic!("kuna: unstructured goto to label_1031f9570");
        }
        memcpy(v63,SUB168(v16._0_16_,0),v67);
      }
      else {
        v63 = 0x1 as *mut u64;
      }
      v84 = v83;
      if v35 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,v35,1);
      }
// label_1031f960c:
      v80 = (a2 * 0x18) as *mut *const ();
      if a2 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v80,8);
        if v61 == 0 {
          /* kuna: unstructured goto to label_1031faf50 */ panic!("kuna: unstructured goto to label_1031faf50");
        }
      }
      else {
        v61 = 8;
      }
      v37 = v61 as *mut *const ();
      v32._0_8_ = a2 as [u8; 8];
      v39 = 0;
      v41._0_8_ = v61;
      v31._8_8_ = core::ptr::null_mut__;
      v31._0_8_ = &mut v39 as *mut u8;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtNtCshxvaOLs88l5_5alloc6string6StringENCNvNtCsjRfj4QlNGuc_5tools12delta_thread24format_discovery_display0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB36_8for_each4callB1n_NCINvMsj_NtB1r_3vecINtB4m_3VecB1n_E14extend_trustedBN_E0E0EB26_(a1,&mut v80[a1],v31);
      v65 = v39;
      v23 = v32._0_8_;
      v57 = v37;
      __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(&mut v40,v37,v39,__n_,1);
      if v65 != 0 {
        v70 = &mut v57[8];
        loop {
          if *(&mut v70[-8] as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v70 as *mut u64),*(&mut v70[-8] as *mut i64),1);
          }
          v70 = &mut v70[0x18];
          v65 -= 1;
          if !(v65 != 0) {
            break;
          }
        }
      }
      if v23 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v23 as i64 * 0x18,8);
      }
      v69 = core::ptr::null_mut__;
      v14._8_8_ = 0;
      v14._0_8_ = v134;
      v31._0_16_ = v14._0_16_ << 0x40;
      v107 = 1;
      v41._8_8_ = v134;
      v41._0_8_ = v133;
      v103 = 0;
      v102 = 0;
      v105 = (v134 >> 8) as [u8; 7];
      v104 = v134 as u8;
      v106 = 0xa0000000a as *mut *const ();
      v111 = 0;
      v110 = 0;
      loop {
        __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v32,v41);
        if v32._0_4_ & 1 == 0 {
          if (v111 & 1 == 0 && ((v110 & 1 != 0 || (v31._8_8_ != v31._0_8_ as *mut *const ())))) {
            v69 = &mut v69[1];
          }
          break;
        }
        v31._0_8_ = v39 as *mut u8;
        v69 = &mut v69[1];
        if !(v111 != 1) {
          break;
        }
      }
      v45 = 0x107e85c4c as *mut *const ();
      if v69 != 0x1 as *mut *const () {
        v45 = _CommandsExplicitDeepSeekthe_fileapi_z_aihas_moregrok_4_5grok_4_6grok_4_7API_moderoleZ_aihighBackName_ as *mut *const ();
      }
      v127 = 0x7 as *mut u64;
      if v69 != 0x1 as *mut *const () {
        v127 = 0x8 as *mut u64;
      }
      __RNvNtCsjRfj4QlNGuc_5tools12delta_thread19markdown_code_block(&mut v42,v133,v134,0x1077665ac);
      __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(v43);
      v57 = core::ptr::null_mut__; // branch-flip
      if v84 != core::ptr::null_mut__ {
        v38 = 0;
        v137 = 0x1 as *mut [u8; 16];
        v61 = -0x500;
        v138 = 0;
        v70 = 0x1 as *mut *const ();
        v57 = v62;
        loop {
          if v84 as i64 * -0x80 + v61 == -0x500 {
            break;
          }
          v81 = 0x28;
          if *(&mut v57[0x48] as *mut i64) != -1 {
            v81 = 0x58;
          }
          v76 = 0x20;
          if *(&mut v57[0x48] as *mut i64) != -1 {
            v76 = 0x50;
          }
          __RNvNtCsjRfj4QlNGuc_5tools12delta_thread20escape_markdown_text(&mut v35,*(&mut v62[v76 + v61 + 0x500] as *mut u64),*(&mut v62[v81 + v61 + 0x500] as *mut u64));
          if *(&mut v57[0x30] as *mut i64) != -1 { // branch-flip
            __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive8datetimeNtB2_13NaiveDateTime14parse_from_str(v31,*(&mut v62[v61 + 0x538] as *mut u64),*(&mut v62[v61 + 0x540] as *mut u64),0x107e8596c,0x15);
            if v31._0_4_ == 0 {
              /* kuna: unstructured goto to label_1031f9914 */ panic!("kuna: unstructured goto to label_1031f9914");
            }
            v33._0_12_ = SUB1612(v31._0_16_,0);
            __RNvNtCs5yj3heXl1W2_12delta_common13relative_time20format_relative_time(v32,v33,v43);
            if v32._0_8_ == 0xffffffffffffffff {
              /* kuna: unstructured goto to label_1031f9914 */ panic!("kuna: unstructured goto to label_1031f9914");
            }
            v31._0_16_ = v32._0_16_;
            v41._0_8_ = v39;
            v30 = v31 as *mut *const ();
            v90 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v33,0x1093a92db,&mut v30);
            if v31._0_8_ != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31._8_8_,v31._0_8_,1);
            }
            v34._0_16_ = v33._0_16_;
            v88 = v141._0_8_;
          }
          else {
// label_1031f9914:
            v34._0_16_ = ZEXT816(1) << 0x40;
            v88 = 0;
          }
          v44 = 0x107e85d44;
          if v57[0x78] == 0 {
            v44 = 1;
          }
          v129 = 0xc;
          if v57[0x78] == 0 {
            v129 = 0;
          }
          v33._0_8_ = v70 as u64;
          v32._0_8_ = v33 as *mut u8;
          v37 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v31,0x1093a986a,v32);
          v90 = SUB168(v31._0_16_,8);
          v30 = SUB168(v31._0_16_,0);
          v91 = v41._0_8_;
          v37 = 0x5 as *mut *const ();
          v32._0_8_ = 0x107e85d50;
          v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v31._0_8_ = &mut v30 as *mut u8;
          v41._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
          v41._0_8_ = &mut v35 as i64;
          v103 = ((v32 as u64) >> 8) as [u8; 7];
          v102 = SUB81(v32,0);
          v105 = 0x103357c;
          v104 = 0xf8;
          v109 = 0x10320;
          v108 = 0x1f;
          v107 = 0x40;
          v112 = ((v34 as u64) >> 0x10) as [u8; 6];
          v111 = ((v34 as u64) >> 8) as u8;
          v110 = v34 as u8;
          v113 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v114 = &mut v44;
          v115 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
          v106 = v57;
          __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v38,0x10968f830,0x1093a986e,v31);
          if *(&mut v57[0x60] as *mut i64) != -1 {
            v76 = *(*(&mut v62[v61 + 0x568] as *mut [u8; 16]) as *mut i64);
            v41._0_16_ = *(&mut v62[v61 + 0x568] as *mut [u8; 16]);
            v81 = v76 + *(&mut v62[v61 + 0x570] as *mut u64);
            v15._8_8_ = 0;
            v15._0_8_ = *(&mut v62[v61 + 0x570] as *mut u64);
            v31._0_16_ = v15._0_16_ << 0x40;
            v103 = ((v76 as u64) >> 8) as [u8; 7];
            v102 = v76 as u8;
            v105 = ((v81 as u64) >> 8) as [u8; 7];
            v104 = v81 as u8;
            v106 = core::ptr::null_mut__;
            v108 = 0;
            v107 = 1;
            __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(v32,v31);
            v62 = v37;
            __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(v31,v37,v39,0x107e7621f,1);
            v60 = v31._0_8_ as u64;
            v24 = v31._8_8_ as u64;
            v75 = v41._0_8_;
            if v32._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,(v32._0_8_ as i64) << 4,8);
            }
            if v75 != 0 {
              __RNvMNtCshxvaOLs88l5_5alloc5sliceSh6repeatCsjRfj4QlNGuc_5tools(v31,0x107e7621f,1,v91 + 1);
              v33._0_16_ = v31._0_16_;
              v141._0_8_ = v41._0_8_;
              __RNvNtCsjRfj4QlNGuc_5tools12delta_thread20escape_markdown_text(v32,v24,v75);
              v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              v31._0_8_ = v33;
              v41._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
              v41._0_8_ = v32 as i64;
              __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v38,0x10968f830,0x1093a988e,v31);
              if v32._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v32._0_8_,1);
              }
              if v33._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33._8_8_,v33._0_8_,1);
              }
            }
            v62 = v77;
            if v60 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v60,1);
            }
          }
          if v38 == v138 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v38,v138,1,1,1);
          }
          (*v137)[v138] = 10;
          v138 += 1;
          if v30 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v30,1);
          }
          if v34._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._8_8_,v34._0_8_,1);
          }
          if v35 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,v35,1);
          }
          v57 = &mut v57[0x80];
          v70 = &mut v70[1];
          v61 += 0x80;
          if !(v61 != 0) {
            break;
          }
        }
        v57 = core::ptr::null_mut__;
        if (0xa as *mut *const ()) <= v83 {
          v57 = &mut v83[-10];
        }
        v33._0_8_ = v57 as u64;
        if (0xa as *mut *const ()) <= v83 && &mut v83[-10] != core::ptr::null_mut__ {
          v32._0_8_ = 0x107e85d34 as [u8; 8];
          if v57 != 0x1 as *mut *const () {
            v32._0_8_ = 0x107e85d3b as [u8; 8];
          }
          v37 = 0x7 as *mut *const ();
          if v57 != 0x1 as *mut *const () {
            v37 = 0x9 as *mut *const ();
          }
          v31._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v31._0_8_ = v33;
          v41._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools as u64;
          v41._0_8_ = v32 as i64;
          __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v38,0x10968f830,0x1093a9854,v31);
        }
        v16._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v137,v138);
        v65 = SUB168(v16._0_16_,8);
        if (v65 as i64) <= -1 {
          v62 = core::ptr::null_mut__;
// label_1031f9c0c:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v62,v65);
          v69 = v70;
          v82 = v72;
          v57 = v83;
          /* kuna: unstructured goto to label_1031f9c18 */ panic!("kuna: unstructured goto to label_1031f9c18");
        }
        if v65 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v62 = 0x1 as *mut *const ();
          v69 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v65,1) as *mut *const ();
          if v69 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1031f9c0c */ panic!("kuna: unstructured goto to label_1031f9c0c");
          }
          memcpy(v69,SUB168(v16._0_16_,0),v65);
          v62 = v77;
        }
        else {
          v69 = 0x1 as *mut *const ();
        }
        v37 = v69;
        v32._0_8_ = v65 as [u8; 8];
        v39 = v65;
        if v38 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v137,v38,1);
        }
      }
      else {
// label_1031f9c18:
        v72 = v82;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u64;
        if v64 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1031faf5c */ panic!("kuna: unstructured goto to label_1031faf5c");
        }
        *(&mut v64[2] as *mut u32) = 0x2e736461;
        *v64 = dat_107e85d20;
        v64[1] = dat_107e85d28;
        v37 = v64 as *mut *const ();
        v32._0_8_ = 0x14;
        v39 = 0x14;
        v83 = v57;
      }
      v31._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
      v31._0_8_ = &mut v45 as *mut u8;
      v41._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
      v41._0_8_ = &mut v42 as i64;
      v103 = ((v32 as u64) >> 8) as [u8; 7];
      v102 = SUB81(v32,0);
      v105 = 0x103201f;
      v104 = 0x40;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v33,0x1093a97c1,v31);
      if v32._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v32._0_8_,1);
      }
      if v42 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v135,v42,1);
      }
      if v40 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v40,1);
      }
      if a2 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v80,8) as *mut [u8; 16];
        if v78 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1031faf50 */ panic!("kuna: unstructured goto to label_1031faf50");
        }
        v71 = v78;
        loop {
          if v80 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1031f9d9c */ panic!("kuna: unstructured goto to label_1031f9d9c");
          }
          v61 = a1 + 0x18;
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v31,a1);
          *v71 = v31._0_16_;
          *(v71[1] as *mut i64) = v41._0_8_;
          v71 = &mut v71[1][8] as *mut [u8; 16];
          v80 = &mut v80[-0x18];
          a1 = v61;
          if !(v80 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      else {
        v78 = 0x8 as *mut [u8; 16];
      }
// label_1031f9d9c:
      *(&mut a0[0x28] as *mut [u8; 16]) = v33._0_16_;
      *(a0 as *mut u64) = 1;
      *(&mut a0[8] as *mut *mut *const ()) = v83;
      *(&mut a0[0x10] as *mut u64) = v67;
      *(&mut a0[0x18] as *mut *mut u64) = v63;
      *(&mut a0[0x20] as *mut u64) = v67;
      *(&mut a0[0x38] as *mut u64) = v141._0_8_;
      *(&mut a0[0x40] as *mut u64) = a2;
      *(&mut a0[0x48] as *mut *mut [u8; 16]) = v78;
      *(&mut a0[0x50] as *mut u64) = a2;
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsjRfj4QlNGuc_5tools12delta_thread21ThreadDiscoveryResultENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v46);
      if v72 == core::ptr::null_mut__ {
        return;
      }
      v72 = ((v72 as i64) << 7) as *mut *const ();
      v60 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v72,v60); // return-dupe
      return;
    }
// label_1031f957c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1) as *mut u64;
    if v63 != core::ptr::null_mut__ {
      *(&mut v63[2] as *mut u32) = 0x2e736461;
      *v63 = dat_107e85d20;
      v63[1] = dat_107e85d28;
      v67 = 0x14;
      /* kuna: unstructured goto to label_1031f960c */ panic!("kuna: unstructured goto to label_1031f960c");
    }
  }
// label_1031faf5c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
// label_1031faf68:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
// label_1031faf74:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
// label_1031faf80:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x22);
// label_1031faf8c:
  v31._0_8_ = v69;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e85c94,0x2b,v31,0x10968f698,0x10968f7e8);
// label_1031fafb4:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
// label_1031fafc0:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x16);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10); // return-dupe
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  loop {
    v81 += 0x48;
    v16._0_16_ = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_buffer_,6);
    v75 = SUB168(v16._0_16_,8);
    v79 -= 0x48;
    if SUB168(v16._0_16_,0) == 0 {
      break;
    }
// label_1031f8b20:
    if v79 == 0 {
      v31._8_8_ = v24 as *mut *const ();
      v31._0_8_ = v24 as *mut u8;
      v41._8_8_ = v76;
      v41._0_8_ = v60;
      __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtNtCsiplOEWqr4uH_10serde_json5value5ValueENCNvNtCsjRfj4QlNGuc_5tools12delta_thread26format_full_thread_resultss_0ENtB2F_16FullThreadResultINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B4c_IB4a_INtB1b_3VecB3L_EB4W_EINtNtNtB4_6traits7collect12FromIteratorIB4a_B3L_B4W_EE9from_iterBQ_E0B5I_EB2H_(v33,v31,v75,v81);
      v60 = v33._0_8_;
      v24 = v33._8_8_;
      v57 = v33._8_8_ as *mut *const ();
      if v33._0_8_ == -1 {
        /* kuna: unstructured goto to label_1031fac48 */ panic!("kuna: unstructured goto to label_1031fac48");
      }
      v52 = v33._0_8_;
      v120 = v33._8_8_ as *mut *const ();
      v121 = v141._0_8_;
      v61 = 8;
      v47 = core::ptr::null_mut__;
      v122 = 8;
      v123 = core::ptr::null_mut__;
      v48 = core::ptr::null_mut__;
      v124 = 8;
      v125 = core::ptr::null_mut__;
      if v141._0_8_ == 0 {
        v57 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_1031fab80 */ panic!("kuna: unstructured goto to label_1031fab80");
      }
      v62 = (v33._8_8_ + v141._0_8_ * 0xf0) as *mut *const ();
      /* kuna: unstructured goto to label_1031f9eb4 */ panic!("kuna: unstructured goto to label_1031f9eb4");
    }
  }
  v81 = v24;
  loop {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v81);
    v81 += 0x48;
    v61 -= 1;
    if !(v61 != 0) {
      break;
    }
  }
// label_1031f8b5c:
  if v60 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v60 * 0x48,8);
  }
// label_1031f89ac:
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v30,a6);
  v62 = v90;
  v61 = v91;
// label_1031f89bc:
  v37 = v61 as *mut *const ();
  v32._0_8_ = v62 as [u8; 8];
  v39 = 0;
  v51 = 0;
  v96 = v62;
  v97 = v61;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsjRfj4QlNGuc_5tools(v31,v32);
  if v31._0_8_ != 0xffffffffffffffff as *mut u8 { // branch-flip
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v31);
    v68 = _json_gitHEADETagNoneSome_;
  }
  else {
    v60 = v31._8_8_ as u64;
    if *(v31._8_8_ as *mut i64) != 1 { // branch-flip
      if (*(v31._8_8_ as *mut i64) == 0 && (*((v31._8_8_ as i64 + 0x10) as *mut i64) != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v31._8_8_ as i64 + 8) as *mut i64),*((v31._8_8_ as i64 + 0x10) as *mut i64),1);
      }
    }
    else {
      v67 = *((v31._8_8_ as i64 + 8) as *mut u64) & 3;
      if 2 <= v67 - 2 && v67 != 0 {
        v37 = (*((v31._8_8_ as i64 + 8) as *mut u64) - 1) as *mut *const ();
        v32[0] = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v37);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,0x28,8);
    v68 = _textstoptruepath_x03_;
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[0x10],&mut v30);
  __RNvNtCsjRfj4QlNGuc_5tools12delta_thread19markdown_code_block(&mut a0[0x28],v62,v61,v68);
  v31._8_8_ = (a1 + a2 * 0x18) as *mut *const ();
  v31._0_8_ = a1 as *mut u8;
  v41._8_8_ = a6 + a7 * 0x18;
  v41._0_8_ = a6;
  if a2 <= a7 {
    a7 = a2;
  }
  v103 = 0;
  v102 = 0;
  v105 = (a7 >> 8) as [u8; 7];
  v104 = a7 as u8;
  __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtB8_6string6StringEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1Y_3zip3ZipINtNtNtB22_5slice4iter4IterB13_EB2Y_ENCNvNtCsjRfj4QlNGuc_5tools12delta_thread21format_thread_outputss0_0EE9from_iterB3F_(&mut a0[0x40],v31);
  *(a0 as *mut u64) = 0;
  if v30 == core::ptr::null_mut__ {
    return;
  }
  v60 = 1;
  v72 = v30;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v72,v60);
  return;
// label_1031f8d18:
  v55 = v114;
  v53 = v115;
  v98 = v116;
  v99 = v117;
  v100 = v118;
  v101 = v119;
  v96 = CONCAT71(v103,v102) as *mut *const ();
  v97 = CONCAT71(v105,v104);
  v39 = v41._0_8_;
  v51 = v41._8_8_;
  v7[8] = v107;
  v7._0_8_ = v106 as u64;
  v7[9] = v108;
  v7._10_6_ = v109;
  v54[1] = v111;
  v54[0] = v110;
  v54._2_6_ = v112;
  v54._8_8_ = v113 as u64;
  v32._0_16_ = v31._0_16_;
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v31,v32);
  if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsjRfj4QlNGuc_5tools(v34,v31) != 0 { // branch-flip
    if v60 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v60,1);
    }
    if v51 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96,v51,1);
    }
    if (v7._0_8_ != -1 && (v7._0_8_ != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
    }
    if (v54._8_8_ != -1 && (v54._8_8_ != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v54._8_8_,1);
    }
    if (v98 != -1 && (v98 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v98,1);
    }
  }
  else {
    v57 = v140;
    if v140 == v35 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsjRfj4QlNGuc_5tools12delta_thread21ThreadDiscoveryResultE8grow_oneBQ_(&mut v35);
    }
    v62 = &mut v139[v57 as i64 * 0x80];
    v5._8_8_ = v97;
    v5._0_8_ = v96 as u64;
    *(&mut v62[0x60] as *mut i64) = v98;
    *(&mut v62[0x68] as *mut u64) = v99;
    *(&mut v62[0x70] as *mut u64) = v100;
    *(&mut v62[0x78] as *mut u64) = v101;
    *(&mut v62[0x40] as *mut u64) = v54._0_8_;
    *(&mut v62[0x48] as *mut u64) = v54._8_8_;
    *(&mut v62[0x50] as *mut *mut u64) = v55;
    *(&mut v62[0x58] as *mut *mut *const ()) = v53;
    *(&mut v62[0x20] as *mut [u8; 16]) = v5._0_16_;
    *(&mut v62[0x30] as *mut u64) = v7._0_8_;
    *(&mut v62[0x38] as *mut u64) = v7._8_8_;
    *(v62 as *mut [u8; 8]) = v32._0_8_;
    *(&mut v62[8] as *mut *mut *const ()) = v37;
    *(&mut v62[0x10] as *mut u64) = v39;
    *(&mut v62[0x18] as *mut i64) = v51;
    v140 = &mut v57[1];
  }
  v76 += 0x48;
  if v81 - v76 == 0 {
    /* kuna: unstructured goto to label_1031f8e5c */ panic!("kuna: unstructured goto to label_1031f8e5c");
  }
  /* kuna: unstructured goto to label_1031f8c5c */ panic!("kuna: unstructured goto to label_1031f8c5c");
// label_1031fab5c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_1031fac48:
  *(a0 as *mut u64) = 2;
  *(&mut a0[8] as *mut *mut *const ()) = v57;
  return;
// label_1031f9eb4:
  loop {
    v80 = v123;
    v69 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    if v123 != core::ptr::null_mut__ { // branch-flip
      if v123 == v47 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
      }
      v77 = v125;
      v63 = (v122 + v80 as i64 * 0x18) as *mut u64;
      *v63 = 0;
      v63[1] = 1;
      v63[2] = 0;
      v123 = &mut v80[1];
      if v125 == v48 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v48);
      }
      v63 = (v124 + v77 as i64 * 0x18) as *mut u64;
      *v63 = 0;
      v63[1] = 1;
      v63[2] = 0;
      v125 = &mut v77[1];
      v86 = v123;
    }
    else {
      v86 = core::ptr::null_mut__;
    }
    v61 = 0x20;
    if *(&mut v57[0x78] as *mut i64) != -1 {
      v61 = 0x80;
    }
    v41._0_8_ = *(&mut v57[v61] as *mut i64);
    v61 = 0x28;
    if *(&mut v57[0x78] as *mut i64) != -1 {
      v61 = 0x88;
    }
    v41._8_8_ = *(&mut v57[v61] as *mut u64);
    v16._8_8_ = 0;
    v16._0_8_ = v41._8_8_;
    v31._0_16_ = v16._0_16_ << 0x40;
    v103 = ((v41._0_8_ as u64) >> 8) as [u8; 7];
    v102 = v41._0_8_ as u8;
    v105 = (v41._0_8_ + v41._8_8_ >> 8) as [u8; 7];
    v104 = (v41._0_8_ + v41._8_8_) as u8;
    v106 = core::ptr::null_mut__;
    v108 = 0;
    v107 = 1;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(v33,v31);
    v75 = v33._8_8_;
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(v31,v33._8_8_,v141._0_8_,0x107e7621f,1);
    v43._0_16_ = v31._0_16_;
    v126 = v41._0_8_;
    if v33._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v33._0_8_ << 4,8);
    }
    v28 = v105;
    v26 = v104;
    v67 = *(&mut v57[0x40] as *mut u64);
    v104 = v67 as u8; // branch-flip
    v27 = v104;
    v105 = (v67 >> 8) as [u8; 7];
    v29 = v105;
    if v67 != 0 {
      v61 = 0;
      v17._8_8_ = 0;
      v17._0_8_ = v67;
      v31._0_16_ = v17._0_16_ << 0x40;
      v41._8_8_ = v67;
      v41._0_8_ = *(&mut v57[0x38] as *mut u64);
      v103 = 0;
      v102 = 0;
      v106 = 0xa0000000a as *mut *const ();
      v107 = 1;
      v111 = 0;
      v110 = 1;
      loop {
        __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v33,v41);
        if v33._0_4_ & 1 == 0 {
          if (v111 & 1 == 0 && ((v110 & 1 != 0 || (v31._8_8_ != v31._0_8_ as *mut *const ())))) {
            v61 += 1;
          }
          break;
        }
        v31._0_8_ = v141._0_8_ as *mut u8;
        v61 += 1;
        if !(v111 != 1) {
          break;
        }
      }
      v49 = v61;
    }
    else {
      v49 = 0;
      v104 = v26;
      v105 = v28;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
    if v63 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1031fab5c */ panic!("kuna: unstructured goto to label_1031fab5c");
    }
    v31._0_8_ = v43;
    v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v44,0x1093a97e5,v31);
    v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v31._0_8_ = v57;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v46,0x1093a97f0,v31);
    *v63 = v44;
    v63[1] = v129;
    v63[2] = v130;
    v63[5] = v132 as u64;
    v8._8_8_ = v131 as u64;
    v8._0_8_ = v46 as u64;
    *(&mut v63[3] as *mut [u8; 16]) = v8._0_16_;
    v45 = 0x2 as *mut *const ();
    v127 = v63;
    v128 = 0x2 as *mut *const ();
    if *(&mut v57[0x70] as *mut i64) != 0 {
      __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(v31,*(&mut v57[0x68] as *mut u64),*(&mut v57[0x70] as *mut i64),0x107e859a8,2);
      v33._0_16_ = v31._0_16_;
      v141._0_8_ = v41._0_8_;
      v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v31._0_8_ = v33;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v40,0x1093a97f7,v31);
      if v33._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33._8_8_,v33._0_8_,1);
      }
      v80 = v128;
      if v128 == v45 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v45);
      }
      v9._8_8_ = v133;
      v9._0_8_ = v40;
      *(&mut v127[v80 as i64 * 3] as *mut [u8; 16]) = v9._0_16_;
      *((&mut v127[v80 as i64 * 3] as *mut [u8; 16])[1] as *mut u64) = v134;
      v128 = &mut v80[1];
    }
    v33._0_8_ = v67;
    v31._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v31._0_8_ = &mut v49 as *mut u8;
    v41._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
    v41._0_8_ = v33 as i64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v42,0x1093a9808,v31);
    v80 = v128;
    if v128 == v45 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v45);
    }
    v10._8_8_ = v135;
    v10._0_8_ = v42;
    *(&mut v127[v80 as i64 * 3] as *mut [u8; 16]) = v10._0_16_;
    *((&mut v127[v80 as i64 * 3] as *mut [u8; 16])[1] as *mut u64) = v136;
    v128 = &mut v80[1];
    if *(&mut v57[0x90] as *mut i64) != -1 { // branch-flip
      v81 = *(*(&mut v57[0x98] as *mut [u8; 16]) as *mut i64);
      v41._0_16_ = *(&mut v57[0x98] as *mut [u8; 16]);
      v61 = v81 + *(&mut v57[0xa0] as *mut u64);
      v18._8_8_ = 0;
      v18._0_8_ = *(&mut v57[0xa0] as *mut u64);
      v31._0_16_ = v18._0_16_ << 0x40;
      v103 = ((v81 as u64) >> 8) as [u8; 7];
      v102 = v81 as u8;
      v105 = ((v61 as u64) >> 8) as [u8; 7];
      v104 = v61 as u8;
      v106 = core::ptr::null_mut__;
      v108 = 0;
      v107 = 1;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(v33,v31);
      v75 = v33._8_8_;
      __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(v31,v33._8_8_,v141._0_8_,0x107e7621f,1);
      if v33._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v33._0_8_ << 4,8);
      }
      if v31._0_8_ == 0xffffffffffffffff as *mut u8 {
        /* kuna: unstructured goto to label_1031fa270 */ panic!("kuna: unstructured goto to label_1031fa270");
      }
      if v41._0_8_ == 0 {
        if v31._0_8_ != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31._8_8_,v31._0_8_,1);
        }
        /* kuna: unstructured goto to label_1031fa270 */ panic!("kuna: unstructured goto to label_1031fa270");
      }
      v137 = v31._8_8_ as *mut [u8; 16];
      v138 = v41._0_8_;
      v38 = v31._0_8_ as i64;
    }
    else {
// label_1031fa270:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22,1) as *mut [u8; 16];
      if v78 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1031faf80 */ panic!("kuna: unstructured goto to label_1031faf80");
      }
      *(v78[2] as *mut u16) = 0x2e65;
      *v78 = dat_107e76220;
      *(v78[1] as *mut u64) = dat_107e76230;
      *(&mut v78[1][8] as *mut u64) = dat_107e76238;
      v38 = 0x22;
      v137 = v78;
      v138 = 0x22;
    }
    v31._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v31._0_8_ = &mut v38 as *mut u8;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v35,0x1093a9828,v31);
    v80 = v128;
    if v128 == v45 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v45);
    }
    v63 = v127;
    v11._8_8_ = v139 as u64;
    v11._0_8_ = v35 as u64;
    *(&mut v127[v80 as i64 * 3] as *mut [u8; 16]) = v11._0_16_;
    *((&mut v127[v80 as i64 * 3] as *mut [u8; 16])[1] as *mut *mut *const ()) = v140;
    v128 = &mut v80[1];
    if v128 <= &mut v47[-(v123 as i64)] { // branch-flip
      v69 = v123;
      if v128 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1031fa318 */ panic!("kuna: unstructured goto to label_1031fa318");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v47,v123,&mut v80[1],8,0x18);
// label_1031fa318:
      v80 = &mut v80[1];
      v69 = &mut v80[v123 as i64];
      v78 = (v122 + v123 as i64 * 0x18) as *mut [u8; 16];
      loop {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v31,v63);
        *(v78[1] as *mut i64) = v41._0_8_;
        *v78 = v31._0_16_;
        v63 = &mut v63[3];
        v80 = &mut v80[-1];
        v78 = &mut v78[1][8] as *mut [u8; 16];
        if !(v80 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    v80 = 0x18 as *mut *const ();
    if v69 == v47 {
      v123 = v69;
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
    }
    v63 = (v122 + v69 as i64 * 0x18) as *mut u64;
    *v63 = 0;
    v63[1] = 1;
    v63[2] = 0;
    v123 = &mut v69[1];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u64;
    if v63 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1031faf68 */ panic!("kuna: unstructured goto to label_1031faf68");
    }
    v77 = v123;
    *v63 = CONCAT17(dat_107e85c5a,dat_107e85c53);
    *((v63 as i64 + 7) as *mut u64) = CONCAT71(dat_107e85c5b,dat_107e85c5a);
    if v123 == v47 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
    }
    v64 = (v122 + v77 as i64 * 0x18) as *mut u64;
    *v64 = 0xf;
    v64[1] = v63 as u64;
    v64[2] = 0xf;
    v69 = &mut v77[1];
    v123 = v69; // branch-flip
    if v67 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1031faf28 */ panic!("kuna: unstructured goto to label_1031faf28");
      }
      *v63 = 0;
      v34._8_8_ = v63 as u64;
      v34._0_8_ = 1;
      v88 = 1;
      v75 = *(&mut v57[0x38] as *mut u64);
      v31._8_8_ = v67 as *mut *const ();
      v31._0_8_ = v75 as *mut u8;
      v19._8_8_ = 0;
      v19._0_8_ = v67;
      v41._0_16_ = v19._0_16_ << 0x40;
      v103 = 0xa000000;
      v102 = 10;
      v104 = 1;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v33,v31);
      if v33._0_8_ == 1 {
        v61 = 1;
        loop {
          v25 = v33._8_8_;
          if v61 == v34._0_8_ {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(v34,v61,1,8,8);
            v63 = v34._8_8_ as *mut u64;
          }
          v63[v61] = v25 + 1;
          v61 += 1;
          v88 = v61;
          __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v33,v31);
          if !(v33._0_4_ & 1 != 0) {
            break;
          }
        }
      }
      v31._8_8_ = (*(&mut v57[0x50] as *mut i64) + *(&mut v57[0x58] as *mut i64) * 0x28) as *mut *const ();
      v31._0_8_ = *(&mut v57[0x50] as *mut i64) as *mut u8;
      v41._8_8_ = v34 as u64;
      v41._0_8_ = v57 as i64;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTjjNtNtB6_6string6StringEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB24_5slice4iter4IterNtNtCsjRfj4QlNGuc_5tools12delta_thread27FullThreadTranscriptSectionENCNvB3q_25full_thread_section_liness_0EE9from_iterB3s_(&mut v30,v31);
      v61 = v91;
      if v91 == 0 {
        v61 = 0;
        v20._8_8_ = 0;
        v20._0_8_ = v67;
        v31._0_16_ = v20._0_16_ << 0x40;
        v41._8_8_ = v67;
        v41._0_8_ = v75;
        v103 = 0;
        v102 = 0;
        v106 = 0xa0000000a as *mut *const ();
        v107 = 1;
        v111 = 0;
        v110 = 1;
        v104 = v27;
        v105 = v29;
        loop {
          __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v33,v41);
          if v33._0_4_ & 1 == 0 {
            if (v111 & 1 == 0 && ((v110 & 1 != 0 || (v31._8_8_ != v31._0_8_ as *mut *const ())))) {
              v61 += 1;
            }
            break;
          }
          v31._0_8_ = v141._0_8_ as *mut u8;
          v61 += 1;
          if !(v111 != 1) {
            break;
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut u64;
        if v63 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
        }
        *(&mut v63[1] as *mut u16) = 0x7470;
        *v63 = dat_107e85d16;
        if v30 == core::ptr::null_mut__ {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCsdUSM20XaA0S_8indexmap6BucketNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsjRfj4QlNGuc_5tools20PendingWorktreeMountEE8grow_oneB29_(&mut v30);
        }
        *(v90 as *mut u64) = 1;
        *(&mut v90[8] as *mut i64) = v61;
        *(&mut v90[0x10] as *mut u64) = 10;
        *(&mut v90[0x18] as *mut *mut u64) = v63;
        *(&mut v90[0x20] as *mut u64) = 10;
        v61 = 1;
      }
      v85 = v30;
      v87 = v90;
      if v34._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._8_8_,v34._0_8_ << 3,8);
      }
      v69 = v123;
      v76 = v61 * 0x28;
      v81 = v123 as i64 * 0x18;
      v80 = v123;
      loop {
        if v80 == v47 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
        }
        v63 = (v122 + v81) as *mut u64;
        *v63 = 0;
        v63[1] = 1;
        v63[2] = 0;
        v80 = &mut v80[1];
        v81 += 0x18;
        v76 -= 0x28;
        v123 = v80;
        if !(v76 != 0) {
          break;
        }
      }
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut [u8; 16];
      if v78 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1031fafc0 */ panic!("kuna: unstructured goto to label_1031fafc0");
      }
      v80 = v123;
      v2._14_2_ = dat_107e85c70;
      v2._0_14_ = dat_107e85c62;
      *v78 = v2._0_16_;
      *(&mut (*v78)[0xe] as *mut u64) = CONCAT62(dat_107e85c72,dat_107e85c70);
      if v123 == v47 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
      }
      v85 = core::ptr::null_mut__;
      v61 = 0;
      v63 = (v122 + v80 as i64 * 0x18) as *mut u64;
      *v63 = 0x16;
      v63[1] = v78 as u64;
      v63[2] = 0x16;
      v80 = &mut v80[1];
      v87 = 0x8 as *mut *const ();
    }
    if v80 == v47 {
      v123 = v80;
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
    }
    v63 = (v122 + v80 as i64 * 0x18) as *mut u64;
    *v63 = 0;
    v63[1] = 1;
    v63[2] = 0;
    v123 = &mut v80[1];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u64;
    if v63 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1031faf74 */ panic!("kuna: unstructured goto to label_1031faf74");
    }
    v80 = v123;
    *((v63 as i64 + 7) as *mut u32) = 0x3a747069;
    *v63 = dat_107e85c78;
    if v123 == v47 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
    }
    v64 = (v122 + v80 as i64 * 0x18) as *mut u64;
    *v64 = 0xb;
    v64[1] = v63 as u64;
    v64[2] = 0xb;
    v80 = &mut v80[1];
    v123 = v80;
    if v67 != 0 {
      v76 = v61 * 0x28;
      v81 = v69 as i64 * 0x18;
      v77 = &mut v87[0x10];
      loop {
        v34._0_8_ = &mut v80[*(&mut v77[-0x10] as *mut i64)] as u64;
        v30 = &mut v80[*(&mut v77[-8] as *mut i64)];
        if *(&mut v77[-0x10] as *mut i64) != *(&mut v77[-8] as *mut i64) { // branch-flip
          v41._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
          v41._0_8_ = &mut v30 as i64;
          v103 = ((&mut v50 as u64) >> 8) as [u8; 7];
          v102 = SUB81(&mut v50,0);
          v105 = 0x1030f9e;
          v104 = 0xb4;
          v75 = 0x1093a9834;
        }
        else {
          v41._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCsjRfj4QlNGuc_5tools as u64;
          v41._0_8_ = &mut v50 as i64;
          v75 = 0x1093a9846;
        }
        v31._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v31._0_8_ = v34;
        v50 = v77;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v33,v75,v31);
        v72 = v123;
        if v123 <= v69 {
          /* kuna: unstructured goto to label_1031faf40 */ panic!("kuna: unstructured goto to label_1031faf40");
        }
        v78 = (v122 + v81) as *mut [u8; 16];
        if *(*v78 as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v78)[8] as *mut u64),*(*v78 as *mut i64),1);
        }
        v77 = &mut v77[0x28];
        *v78 = v33._0_16_;
        *(v78[1] as *mut u64) = v141._0_8_;
        v69 = &mut v69[1];
        v81 += 0x18;
        v76 -= 0x28;
        if !(v76 != 0) {
          break;
        }
      }
      v80 = v123;
    }
    v81 = v122;
    v77 = &mut v80[-2];
    v65 = v77 as i64 - v86 as i64;
    if (v77 < v86 || (v80 < (0x2 as *mut *const ()))) {
      /* kuna: unstructured goto to label_1031faf14 */ panic!("kuna: unstructured goto to label_1031faf14");
    }
    if ((v48 as i64 - v125 as i64) as u64) < v65 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v48,v125,v65,8,0x18);
    }
    v72 = v125;
    if v77 != v86 {
      v81 += v86 as i64 * 0x18;
      v78 = (v124 + v125 as i64 * 0x18) as *mut [u8; 16];
      v72 = &mut v80[&mut v125[0xfffffffffffffffe - v86 as i64] as i64];
      loop {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v31,v81);
        *v78 = v31._0_16_;
        *(v78[1] as *mut i64) = v41._0_8_;
        v78 = &mut v78[1][8] as *mut [u8; 16];
        v81 += 0x18;
        v65 -= 1;
        if !(v65 != 0) {
          break;
        }
      }
    }
    v125 = v72;
    if v67 != 0 {
      v21._8_8_ = 0;
      v21._0_8_ = v67;
      v31._0_16_ = v21._0_16_ << 0x40;
      v41._8_8_ = v67;
      v41._0_8_ = *(&mut v57[0x38] as *mut u64);
      v103 = 0;
      v102 = 0;
      v106 = 0xa0000000a as *mut *const ();
      v107 = 1;
      v111 = 0;
      v110 = 1;
      v104 = v27;
      v105 = v29;
      __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecNtNtB8_6string6StringE16extend_desugaredINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1t_3str4iter5SplitcENvYeNtBI_8ToString9to_stringEECsjRfj4QlNGuc_5tools(&mut v47,v31);
    }
    v80 = v123;
    v65 = *(&mut v57[0xa8] as *mut u64);
    v67 = v65 ^ 0x8000000000000000;
    if 0 <= (v65 as i64) {
      v67 = 5;
    }
    if v67 != 0 {
      if v67 != 5 { // branch-flip
        if v67 == 4 {
          v81 = *(&mut v57[0xc0] as *mut i64);
          /* kuna: unstructured goto to label_1031fa938 */ panic!("kuna: unstructured goto to label_1031fa938");
        }
      }
      else {
        v81 = *(&mut v57[0xd8] as *mut i64);
// label_1031fa938:
        if v81 == 0 {
          /* kuna: unstructured goto to label_1031faa34 */ panic!("kuna: unstructured goto to label_1031faa34");
        }
      }
      if v123 == v47 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
      }
      v63 = (v122 + v80 as i64 * 0x18) as *mut u64;
      *v63 = 0;
      v63[1] = 1;
      v63[2] = 0;
      v123 = &mut v80[1];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut [u8; 16];
      if v78 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1031fafb4 */ panic!("kuna: unstructured goto to label_1031fafb4");
      }
      v80 = v123;
      v78[1][0] = 0x3a;
      *v78 = dat_107e85c83;
      if v123 == v47 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v47);
      }
      v63 = (v122 + v80 as i64 * 0x18) as *mut u64;
      *v63 = 0x11;
      v63[1] = v78 as u64;
      v63[2] = 0x11;
      v123 = &mut v80[1];
      __RINvNtCsiplOEWqr4uH_10serde_json3ser13to_vec_prettyNtNtB4_5value5ValueECsjRfj4QlNGuc_5tools(v31,&mut v57[0xa8]);
      v16._0_16_ = v41._0_16_;
      v75 = v31._0_8_ as u64;
      v25 = v31._8_8_ as u64;
      v69 = v31._8_8_;
      if v31._0_8_ == 0xffffffffffffffff as *mut u8 {
        /* kuna: unstructured goto to label_1031faf8c */ panic!("kuna: unstructured goto to label_1031faf8c");
      }
      v22._8_8_ = 0;
      v22._0_8_ = v41._0_8_;
      v31._0_16_ = v22._0_16_ << 0x40;
      v41._8_8_ = v41._0_8_;
      v41._0_8_ = v25;
      v103 = 0;
      v102 = 0;
      v105 = SUB167(v16._0_16_,1);
      v104 = SUB161(v16._0_16_,0);
      v106 = 0xa0000000a as *mut *const ();
      v107 = 1;
      v111 = 0;
      v110 = 0;
      __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecNtNtB8_6string6StringE16extend_desugaredINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapNtNtNtB1t_3str4iter5LinesNvYeNtBI_8ToString9to_stringEECsjRfj4QlNGuc_5tools(&mut v47,v31);
      if v75 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v75,1);
      }
    }
// label_1031faa34:
    if v61 != 0 {
      v80 = &mut v87[0x18];
      loop {
        if *(&mut v80[-8] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v80 as *mut u64),*(&mut v80[-8] as *mut i64),1);
        }
        v80 = &mut v80[0x28];
        v61 -= 1;
        if !(v61 != 0) {
          break;
        }
      }
    }
    if v85 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v85 as i64 * 0x28,8);
    }
    if v38 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v137,v38,1);
    }
    if v128 != core::ptr::null_mut__ {
      v63 = &mut v127[1];
      v80 = v128;
      loop {
        if v63[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v63,v63[-1],1);
        }
        v63 = &mut v63[3];
        v80 = &mut v80[-1];
        if !(v80 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if v45 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v45 as i64 * 0x18,8);
    }
    if v43._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43._8_8_,v43._0_8_,1);
    }
    v57 = &mut v57[0xf0];
    if !(v57 != v62) {
      break;
    }
  }
  v61 = v122;
  v57 = v123;
// label_1031fab80:
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(v32,v61,v57,__n_,1);
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsjRfj4QlNGuc_5tools(&mut v51,v124,v125,__n_,1);
  v4._8_8_ = v96 as u64;
  v4._0_8_ = v51;
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsjRfj4QlNGuc_5tools(&mut v48);
  if v48 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124,v48 as i64 * 0x18,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsjRfj4QlNGuc_5tools(&mut v47);
  if v47 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122,v47 as i64 * 0x18,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsjRfj4QlNGuc_5tools12delta_thread16FullThreadResultENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v52);
  if v60 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v60 * 0xf0,8);
  }
  v57 = v37;
  if v32._0_8_ == 0xfffffffffffffffe {
    /* kuna: unstructured goto to label_1031fac48 */ panic!("kuna: unstructured goto to label_1031fac48");
  }
  if v32._0_8_ != 0xffffffffffffffff {
    *(&mut a0[0x28] as *mut [u8; 16]) = v4._0_16_;
    *(&mut a0[0x38] as *mut i64) = v97;
    v67 = a7;
    if a2 <= a7 {
      v67 = a2;
    }
    v31._8_8_ = (a1 + a2 * 0x18) as *mut *const ();
    v31._0_8_ = a1 as *mut u8;
    v41._8_8_ = a6 + a7 * 0x18;
    v41._0_8_ = a6;
    v103 = 0;
    v102 = 0;
    v105 = (v67 >> 8) as [u8; 7];
    v104 = v67 as u8;
    __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtB8_6string6StringEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1Y_3zip3ZipINtNtNtB22_5slice4iter4IterB13_EB2Y_ENCNvNtCsjRfj4QlNGuc_5tools12delta_thread21format_thread_outputss0_0EE9from_iterB3F_(&mut a0[0x40],v31);
    *(a0 as *mut u64) = 0;
    *(&mut a0[0x10] as *mut [u8; 8]) = v32._0_8_;
    *(&mut a0[0x18] as *mut *mut *const ()) = v37;
    *(&mut a0[0x20] as *mut u64) = v39;
    return;
  }
  v61 = *((a3 as i64 + 0x10) as *mut i64);
// label_1031faccc:
  if (v61 != 6 || (**((a3 as i64 + 8) as *mut *mut i32) != 0x74617473 || *(&mut (*((a3 as i64 + 8) as *mut *mut i32))[1] as *mut i16) != 0x7375)) {
    /* kuna: unstructured goto to label_1031f89ac */ panic!("kuna: unstructured goto to label_1031f89ac");
  }
  v142 = *(*((a6 + 8) as *mut [u8; 16]) as *mut u64);
  v143 = *((a6 + 0x10) as *mut u64);
  v33._0_16_ = *((a6 + 8) as *mut [u8; 16]);
  v141._0_16_ = ZEXT816(0);
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCsjRfj4QlNGuc_5tools12delta_thread18ThreadStatusResultEB17_(v31,v33);
  if v31._0_8_ == 0xffffffffffffffff as *mut u8 {
    v60 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECsjRfj4QlNGuc_5tools(v31._8_8_,_delta_thread_returned_invalid_thread_status_JSONfailed_to_serialize_filtered_thread_status_JSON_commands__must_contain_at_least_one_thread_command__load_the__delta_threads__skill_for_usagea____help__or___h__command_must_run_by_itself_,0x30);
    *(a0 as *mut u64) = 2;
    *(&mut a0[8] as *mut u64) = v60;
    return;
  }
  v7[9] = v108;
  v7[8] = v107;
  v7._10_6_ = v109;
  v54[1] = v111;
  v54[0] = v110;
  v54._2_6_ = v112;
  v7._0_8_ = v106 as u64;
  v54._8_8_ = v113 as u64;
  v55 = v114;
  v53 = v115;
  v96 = CONCAT71(v103,v102) as *mut *const ();
  v6[8] = v104;
  v6._0_8_ = v96 as u64;
  v6._9_7_ = v105;
  v51 = SUB168(v41._0_16_,8);
  v39 = SUB168(v41._0_16_,0);
  v97 = SUB168(v6._0_16_,8);
  v32._0_16_ = v31._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut u8;
  if v56 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
  }
  v33._8_8_ = v56 as u64;
  v33._0_8_ = 0x80;
  v31._8_8_ = 0x107e757dc as *mut *const ();
  v31._0_8_ = v33;
  v41._0_16_ = dat_106fe7120;
  v102 = 0;
  *v56 = 0x7b;
  v141._0_8_ = 1;
  v34._0_2_ = 0x100;
  v34._8_8_ = v31 as u64;
  v57 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECsjRfj4QlNGuc_5tools(v34,_idnamerequires_reloadrequires_reload_causerequires_reload_flag_age_msunpushed_delta_countbuffer_,2,v32) as *mut *const ();
  if v57 == core::ptr::null_mut__ {
    if v34[0] & 1 != 0 { // branch-flip
// label_1031fae7c:
      v57 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value() as *mut *const ();
    }
    else {
      v57 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECsjRfj4QlNGuc_5tools(v34,_namerequires_reloadrequires_reload_causerequires_reload_flag_age_msunpushed_delta_countbuffer_,4,&mut v51) as *mut *const ();
      if v57 == core::ptr::null_mut__ {
        if v34[0] & 1 != 0 {
          /* kuna: unstructured goto to label_1031fae7c */ panic!("kuna: unstructured goto to label_1031fae7c");
        }
        v57 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryebECsjRfj4QlNGuc_5tools(v34,_requires_reloadrequires_reload_causerequires_reload_flag_age_msunpushed_delta_countbuffer_,0xf,&mut v53) as *mut *const ();
        if v57 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1031fae80 */ panic!("kuna: unstructured goto to label_1031fae80");
        }
        if v34[0] & 1 != 0 {
          /* kuna: unstructured goto to label_1031fae7c */ panic!("kuna: unstructured goto to label_1031fae7c");
        }
        v57 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECsjRfj4QlNGuc_5tools(v34,_requires_reload_causerequires_reload_flag_age_msunpushed_delta_countbuffer_,0x15,v7) as *mut *const ();
        if ((v57 != core::ptr::null_mut__ || (v57 = __RINvXs7_NtCsiplOEWqr4uH_10serde_json3serINtB6_8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldyECsjRfj4QlNGuc_5tools(v34,&mut v54[8]) as *mut *const (), v57 != core::ptr::null_mut__)) || (v57 = __RINvXs7_NtCsiplOEWqr4uH_10serde_json3serINtB6_8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldjECsjRfj4QlNGuc_5tools(v34,&mut v55) as *mut *const (), v57 != core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_1031fae80 */ panic!("kuna: unstructured goto to label_1031fae80");
        }
        __RNvXs7_NtCsiplOEWqr4uH_10serde_json3serINtB5_8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct3endCsjRfj4QlNGuc_5tools(v34);
        v62 = v33._8_8_ as *mut *const ();
        v57 = v33._8_8_ as *mut *const ();
        if v33._0_8_ as *mut *const () == 0xffffffffffffffff as *mut *const () {
          /* kuna: unstructured goto to label_1031fae98 */ panic!("kuna: unstructured goto to label_1031fae98");
        }
        v61 = v141._0_8_;
        v30 = v33._0_8_ as *mut *const ();
        v90 = v33._8_8_ as *mut *const ();
        v91 = v141._0_8_;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools12delta_thread18ThreadStatusResultEBF_(v32);
        /* kuna: unstructured goto to label_1031f89bc */ panic!("kuna: unstructured goto to label_1031f89bc");
      }
    }
  }
// label_1031fae80:
  if v33._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33._8_8_,v33._0_8_,1);
  }
// label_1031fae98:
  v60 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECsjRfj4QlNGuc_5tools(v57,_failed_to_serialize_filtered_thread_status_JSON_commands__must_contain_at_least_one_thread_command__load_the__delta_threads__skill_for_usagea____help__or___h__command_must_run_by_itself_,0x2f);
  *(a0 as *mut u64) = 2;
  *(&mut a0[8] as *mut u64) = v60;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools12delta_thread18ThreadStatusResultEBF_(v32);
  return;
}