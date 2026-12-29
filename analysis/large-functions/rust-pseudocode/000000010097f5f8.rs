// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10097f5f8
// Symbol: __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app
// Demangled: <deltadb::fragment_index::WorktreeFragmentJoin<delta_collections::allocator::ArcAllocator, delta_collections::allocator::ArcAllocator, delta_collections::allocator::ArcAllocator>>::merge

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: *mut *mut *mut *mut *mut *mut *mut i64, mut a2: u32, mut a3: u64) // return-dupe, ite-dedupe
{
  let mut v1: u8; // w11 | w8
  let mut v2: i64; // x9
  let mut v3: *mut u32; // x10
  let mut v4: *mut u8; // x1 | x9
  let mut v5: *mut [u8; 16]; // x1 | x11 | x8
  let mut v6: *mut i64; // x0 | x9
  let mut v7: u64; // x11 | x12 | x9
  let mut v8: *mut (); // x11 | x9
  let mut v9: [u8; 8]; // d1 | q0 | q1 | q2 | stack - 0x180 | stack - 0x190 | stack - 0x450 | stack - 0x460 | stack - 0x4c0 | stack - 0x517 | stack - 0x518 | stack - 0x51f | stack - 0x520 | x24
  let mut v10: [u8; 16]; // q0 | stack - 0x50b | stack - 0x50f | stack - 0x510 | stack - 0x90
  let mut v11: [u8; 16]; // q0 | stack - 0x440 | stack - 0x507 | stack - 0x50b
  let mut v12: [u8; 16]; // q0 | q3 | stack - 0x1d0 | stack - 0x460 | stack - 0x4b0 | stack - 0xd0
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x460 | stack - 0x4d0 | stack - 0x510
  let mut v14: [u8; 16]; // q2 | stack - 0x4a0
  let mut v15: [u8; 16]; // q0
  let mut v16: [u8; 16]; // q0
  let mut v17: [u8; 16]; // tmp
  let mut v18: [u8; 16]; // tmp
  let mut v19: u64; // stack - 0x570 | stack - 0xd0 | x10 | x8
  let mut v20: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x420 | stack - 0x500 | x0 | x25 | x8 | x9
  let mut v21: [*mut *mut *mut *mut *mut *mut *mut i64; 62]; // d0 | d1 | q0 | q1 | stack - 0x148 | stack - 0x150 | stack - 0x400 | stack - 0x408 | stack - 0x410 | stack - 0x418 | stack - 0x420 | stack - 0x428 | stack - 0x470 | stack - 0x478 | stack - 0x480 | stack - 0x488 | stack - 0x490 | stack - 0x80 | stack - 0xe0 | x0 | x10 | x11 | x12 | x19 | x20 | x24 | x25 | x8
  let mut v22: u64; // d0 | stack - 0x460 | stack - 0x540 | x27 | x8
  let mut v23: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x548 | x1 | x11 | x22
  let mut v24: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x1a0 | stack - 0x460 | x10 | x23 | x25 | x8
  let mut v25: [u8; 16]; // q1 | stack - 0x460 | stack - 0x4d0 | x10 | x9
  let mut v26: i64; // stack - 0x4af | x11 | x12
  let mut v27: [u8; 7]; // stack - 0x51f
  let mut v28: u64; // stack - 0x238 | x8 | x9
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x420 | stack - 0x490 | x0 | x25 | x9
  let mut v30: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x130 | stack - 0x160 | stack - 0x448 | stack - 0x458 | stack - 0x528 | stack - 0xa0 | x8
  let mut v31: [u8; 8]; // d1 | q0 | q1 | stack - 0x190 | stack - 0x1d0 | stack - 0x460 | stack - 0x4d0 | stack - 0xd0 | x1:x0 | x24
  let mut v32: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x1d0 | stack - 0x440 | stack - 0x460 | x22 | x23 | x8 | x9
  let mut v33: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x100 | stack - 0x188 | stack - 0x448 | stack - 0x458 | stack - 0x538 | stack - 0x548 | x1 | x10 | x22 | x23 | x8 | x9
  let mut v34: [u8; 16]; // q0 | stack - 0x440 | stack - 0x460 | stack - 0x570 | stack - 0xb0 | stack - 0xc8 | stack - 0xd0 | x10 | x24 | x8
  let mut v35: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x198 | stack - 0x458 | stack - 0x538 | stack - 0x548 | stack - 0xa8 | x1 | x10 | x11 | x19 | x22 | x23 | x8 | x9
  let mut v36: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | stack - 0x100 | stack - 0x448 | stack - 0xa0 | w8
  let mut v37: u64; // d0 | stack - 0x450 | stack - 0x460 | stack - 0x530 | x24
  let mut v38: bool; // cy | tmpcy
  let mut v39: bool; // tmpzr | w8 | zr
  let mut v40: bool; // tmpzr | zr
  let mut v41: i32; // w0 | w8
  let mut v42: u64; // stack - 0x460 | x0 | x10 | x11 | x19 | x2 | x8 | x9
  let mut v43: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x198 | stack - 0x1d8 | stack - 0x1f0 | stack - 0x440 | stack - 0x458 | stack - 0x470 | stack - 0x488 | stack - 0x4e0 | stack - 0x538 | stack - 0x548 | stack - 0xb0 | x0 | x1 | x10 | x11 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v44: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x500 | stack - 0x538 | x0 | x10 | x11 | x23 | x24 | x8 | x9
  let mut v45: u64; // x1 | x10
  let mut v46: u32; // w20 | w3
  let mut v47: u32; // w8 | w9
  let mut v48: i64; // x10 | x19 | x8 | x9
  let mut v49: *mut u64; // x10 | x8 | x9
  let mut v50: *mut u64; // x10 | x8 | x9
  let mut v51: *mut i64; // x10 | x8 | x9
  let mut v52: i64; // x10 | x11 | x8 | x9
  let mut v53: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x1d8 | stack - 0x400 | stack - 0x418 | stack - 0x470 | stack - 0x488 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x548 | x1 | x10 | x11 | x12 | x19 | x2 | x20 | x22 | x23 | x25 | x8 | x9
  let mut v54: u32; // stack - 0x448 | w11 | w12 | w23 | w8 | w9
  let mut v55: *mut u64; // x11
  let mut v56: *mut i64; // x1 | x11 | x12 | x13 | x8 | x9
  let mut v57: u64; // x11
  let mut v58: *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v59: *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v60: *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v61: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x128 | stack - 0x140 | stack - 0x158 | stack - 0x198 | stack - 0x1a0 | stack - 0x440 | stack - 0x458 | stack - 0x460 | stack - 0x490 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x500 | stack - 0x538 | stack - 0x548 | stack - 0x80 | stack - 0x98 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | x0 | x1 | x10 | x11 | x19 | x2 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v62: u64; // stack - 0x1d0 | stack - 0x1f8 | x22
  let mut v63: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x100 | stack - 0x198 | stack - 0x1b0 | stack - 0x440 | stack - 0x450 | stack - 0x458 | stack - 0x538 | stack - 0x548 | x1 | x10 | x11 | x19 | x22 | x23 | x8 | x9
  let mut v64: [u8; 8]; // d1 | stack - 0x190 | stack - 0x450 | stack - 0x460 | x24
  let mut v65: u64; // d0 | stack - 0x450 | stack - 0x460 | stack - 0x530 | stack - 0x540 | x0 | x10 | x11 | x12 | x2 | x22 | x24 | x27 | x8 | x9
  let mut v66: u64; // stack - 0x458 | stack - 0x4c8 | x10 | x24 | x27
  let mut v67: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x458 | stack - 0x538 | x10 | x19
  let mut v68: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | q1 | stack - 0x448 | stack - 0x458 | stack - 0x528 | x9
  let mut v69: u8; // stack - 0x520 | w10 | w8
  let mut v70: u8; // stack - 0x518
  let mut v71: [u8; 7]; // stack - 0x517
  let mut v72: u8; // stack - 0x510
  let mut v73: i32; // stack - 0x50f | w14
  let mut v74: u32; // stack - 0x50b
  let mut v75: [u8; 7]; // stack - 0x507
  let mut v76: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x418 | stack - 0x4f8 | x10 | x9
  let mut v77: u64; // stack - 0x4f0
  let mut v78: u64; // stack - 0x4e8
  let mut v79: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x400 | stack - 0x4e0 | x10 | x20 | x8 | x9
  let mut v80: [u8; 16]; // q0 | stack - 0x450 | stack - 0x4c0 | x8 | x9
  let mut v81: u8; // stack - 0x4b0 | w11 | w9
  let mut v82: [u8; 7]; // stack - 0x4a7
  let mut v83: u8; // stack - 0x4a0
  let mut v84: i32; // stack - 0x49f | w15
  let mut v85: u32; // stack - 0x49b | w11
  let mut v86: [u8; 7]; // stack - 0x497
  let mut v87: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x418 | stack - 0x488 | x10 | x11
  let mut v88: u64; // d1 | stack - 0x410 | stack - 0x480
  let mut v89: u64; // q1 | stack - 0x408 | stack - 0x478
  let mut v90: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x400 | stack - 0x470 | x10 | x12 | x20 | x8 | x9
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | q1 | stack - 0x188 | stack - 0x458 | stack - 0x528
  let mut v92: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | q0 | q1 | stack - 0x170 | stack - 0x1b0 | stack - 0x440 | stack - 0x98 | stack - 0xb0 | stack - 0xf8 | x23 | x24 | x8
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | q1 | stack - 0x168 | stack - 0x438 | stack - 0x90 | stack - 0xf0 | x8
  let mut v94: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x430 | stack - 0x88 | stack - 0xe8
  let mut v95: i64; // stack - 0x230 | x11
  let mut v96: i64; // stack - 0x228 | x12
  let mut v97: u64; // stack - 0x1f8 | x22
  let mut v98: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1f0 | x10
  let mut v99: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | x25
  let mut v100: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x450
  let mut v101: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b0 | stack - 0x440 | x23 | x8
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x198 | stack - 0x458 | stack - 0x538 | stack - 0x548 | stack - 0xa0 | x1 | x10 | x11 | x19 | x22 | x23 | x27 | x8 | x9
  let mut v103: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | stack - 0x190 | stack - 0x98 | x24
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | q1 | stack - 0x188 | stack - 0x448 | stack - 0x458 | stack - 0x90
  let mut v105: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x180 | stack - 0x440 | stack - 0x88 | stack - 0xf8 | x8
  let mut v106: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x178 | stack - 0x438 | stack - 0x80 | stack - 0xf0 | x8
  let mut v107: [u8; 16]; // q0 | q1 | stack - 0x170 | x9
  let mut v108: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x130 | stack - 0x160 | stack - 0x420 | stack - 0xa0 | x0 | x24
  let mut v109: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x128 | stack - 0x158 | stack - 0x418 | stack - 0x98 | x9
  let mut v110: [u8; 16]; // d1 | q1 | q3 | stack - 0x150
  let mut v111: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x140 | stack - 0x400 | stack - 0x80 | x10 | x19 | x8 | x9
  let mut v112: [u8; 16]; // q0 | stack - 0x130
  let mut v113: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x120 | stack - 0x150 | stack - 0x90
  let mut v114: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x118 | stack - 0x148 | stack - 0x88
  let mut v115: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x110 | stack - 0x140 | stack - 0x80 | x8 | x9
  let mut v116: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x180 | stack - 0xf8
  let mut v117: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x178 | stack - 0xf0
  let mut v118: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q1 | stack - 0x170 | stack - 0x440 | stack - 0xe8
  let mut v119: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x168 | stack - 0x438 | stack - 0xe0 | x8
  let mut v120: [u8; 16]; // q1 | stack - 0x450 | stack - 0xc0
  let mut v121: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x440 | stack - 0xb0 | x24
  let mut v122: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | q1 | stack - 0x100 | stack - 0x128 | stack - 0x158 | stack - 0x188 | stack - 0x458 | stack - 0x98 | x9
  let mut v123: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | q0 | stack - 0x150 | stack - 0x180 | stack - 0x90 | stack - 0xf8
  let mut v124: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q0 | q1 | stack - 0x148 | stack - 0x178 | stack - 0x88 | stack - 0xf0
  let mut v125: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | q1 | stack - 0x140 | stack - 0x170 | stack - 0x440 | stack - 0x80 | stack - 0xe8 | x8
  let mut v126: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x168 | stack - 0x438 | stack - 0x78 | stack - 0xe0 | x8
  
  if a1 == core::ptr::null_mut__ {
    return;
  }
  v46 = a3 as u32;
  v23 = a1;
  while  {
    (((a2 | v46) & 1 == 0 && (*((a0 as i64 + 0x540) as *mut i64) != -1 && *((a0 as i64 + 0x6a0) as *mut i64) == 0)) && (*((a0 as i64 + 0x520) as *mut i64) == 0))
  } {
    v65 = *((a0 as i64 + 0x6b8) as *mut u64);
    v48 = *((a0 as i64 + 0x550) as *mut u64) - v65;
    if v65 <= *((a0 as i64 + 0x550) as *mut u64) && v48 != 0 {
      v55 = (*((a0 as i64 + 0x548) as *mut i64) + v65 * 0x10 + 8) as *mut u64;
      loop {
        v65 += 1;
        if *((a0 as i64 + 0x698) as *mut *mut *mut *mut *mut *mut *mut *mut i64) < (*v55 as *mut *mut *mut *mut *mut *mut *mut i64) {
          v63 = v55[-1] as *mut *mut *mut *mut *mut *mut *mut i64;
          if v63 > *((a0 as i64 + 0x698) as *mut *mut *mut *mut *mut *mut *mut *mut i64) {
            /* kuna: unstructured goto to label_10097fa0c */ panic!("kuna: unstructured goto to label_10097fa0c");
          }
          /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
        }
        *((a0 as i64 + 0x6b8) as *mut u64) = v65;
        v55 = &mut v55[2];
        v48 -= 1;
        if !(v48 != 0) {
          break;
        }
      }
    }
    v63 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
// label_10097fa0c:
    if *((a0 as i64 + 0xe8) as *mut u32) == 0 {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v3 = (a0 as i64 + *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20 + 0xd0) as *mut u32;
    v51 = *(&mut v3[4] as *mut *mut i64);
    if ((*v51 != 1 || (v65 = *(&mut v3[6] as *mut u64), *(&mut v51[0x43] as *mut u32) <= v65)) || ((*v3 & 1 != 0 || (v66 = *(&mut v3[2] as *mut u64), v66 != *((a0 as i64 + 0x698) as *mut u64))))) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    if *((a0 as i64 + 0x48) as *mut u32) == 0 {
      /* kuna: unstructured goto to label_1009808e0 */ panic!("kuna: unstructured goto to label_1009808e0");
    }
    v48 = (*((a0 as i64 + 0x48) as *mut u32) as u64) << 3;
    v56 = *((a0 as i64 + 0x40) as *mut *mut i64);
    v49 = (a0 as i64 + 0x50) as *mut u64;
    loop {
      v52 = *v56;
      v50 = &mut v49[1];
      v42 = *v49;
      v45 = *((v52 + 0x228) as *mut u32) as u64;
      if *((v52 + 0x10) as *mut u32) & 1 != 0 {
        break;
      }
      if v45 <= v42 {
        /* kuna: unstructured goto to label_100980950 */ panic!("kuna: unstructured goto to label_100980950");
      }
      v56 = (v52 + v42 * 8 + 0x230) as *mut i64;
      v48 -= 8;
      v49 = v50;
      if v48 == 0 {
        /* kuna: unstructured goto to label_1009808e0 */ panic!("kuna: unstructured goto to label_1009808e0");
      }
    }
    if v45 <= v42 {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v52 += v42 * 0x68;
    if ((*((v52 + 0x268) as *mut u8) != *(&mut v51[v65 * 0xd + 0x4b] as *mut u8) || (*((v52 + 0x248) as *mut i64) != v51[v65 * 0xd + 0x47])) || (*((v52 + 0x250) as *mut u8) != *(&mut v51[v65 * 0xd + 0x48] as *mut u8))) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    if *((v52 + 0x250) as *mut u8) == b'\0' {
      if (*((v52 + 0x251) as *mut i64) == *((v51 as i64 + v65 * 0x68 + 0x241) as *mut i64) && *((v52 + 0x259) as *mut i64) == *((v51 as i64 + v65 * 0x68 + 0x249) as *mut i64)) && *((v52 + 0x261) as *mut i32) == *((v51 as i64 + v65 * 0x68 + 0x251) as *mut i32) {
        /* kuna: unstructured goto to label_1009804ec */ panic!("kuna: unstructured goto to label_1009804ec");
      }
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    if *((v52 + 0x259) as *mut i64) != *((v51 as i64 + v65 * 0x68 + 0x249) as *mut i64) || *((v52 + 0x251) as *mut i64) != *((v51 as i64 + v65 * 0x68 + 0x241) as *mut i64) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
// label_1009804ec:
    if ((*((v52 + 0x240) as *mut i64) != v51[v65 * 0xd + 0x46] || (*((v52 + 0x230) as *mut i64) != v51[v65 * 0xd + 0x44])) || ((*((v52 + 0x230) as *mut i64) == 0 && (*((v52 + 0x238) as *mut i64) != v51[v65 * 0xd + 0x45])))) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v45 = *((v52 + 0x290) as *mut u64);
    v42 = *((v52 + 0x278) as *mut u64);
    if v45 <= 1 {
      v42 = v45;
    }
    v57 = v51[v65 * 0xd + 0x50];
    v7 = v51[v65 * 0xd + 0x4d];
    if v57 <= 1 {
      v7 = v57;
    }
    if v42 != v7 {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v56 = v51[v65 * 0xd + 0x4c] as *mut i64;
    if v57 <= 1 {
      v56 = &mut v51[v65 * 0xd + 0x4c];
    }
    v6 = *((v52 + 0x270) as *mut i64) as *mut i64;
    if v45 <= 1 {
      v6 = (v52 + 0x270) as *mut i64;
    }
    if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8hsSsqM5tuH_9delta_app(v6,v56,v42) == 0 || (*((a0 as i64 + 0x308) as *mut u32) == 0)) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v48 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
    v56 = *((a0 as i64 + v48 + 0x300) as *mut *mut i64);
    if (*v56 != 1 || ((v42 = *((a0 as i64 + v48 + 0x308) as *mut u64), *(&mut v56[0x43] as *mut u32) <= v42 || (__RNvXs1A_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_8FragmentNtNtB8_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs8hsSsqM5tuH_9delta_app(&mut v56[v42 * 0xd + 0x44],&mut v51[v65 * 0xd + 0x44]) == 0)))) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v53 = *((a0 as i64 + 0x6a8) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    if a1 <= *((a0 as i64 + 0x6a8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) {
      v53 = a1;
    }
    v24 = (v66 + v53 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
    if CARRY8(v66,v53 as u64) {
      v24 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
    }
    if v63 <= v24 {
      v24 = v63;
    }
    v63 = *((a0 as i64 + 0x578) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    v54 = *(&mut (*v63)[4] as *mut u32);
    if v54 != 0 { // branch-flip
      v47 = 0;
      v53 = core::ptr::null_mut__;
      v60 = &mut (*v63)[5];
      v58 = v60;
      loop {
        v59 = &mut v58[2];
        v47 |= *v58 as u32;
        v53 = (v58[1] as i64 + v53 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
        v58 = v59;
        if !(v59 != &mut v60[v54 as u64 * 2]) {
          break;
        }
      }
      if v24 <= v53 {
        v53 = v24;
      }
      if v47 & 1 == 0 {
        v24 = v53;
      }
    }
    else {
      v24 = core::ptr::null_mut__;
    }
    v31._0_16_ = __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB7_9allocator12ArcAllocatorE14parent_trackerCs8hsSsqM5tuH_9delta_app(v63);
    v36._0_4_ = 0;
    v9._0_8_ = v63 as [u8; 8];
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v31,&mut v24,0);
    if v36 as u32 == 0 {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v48 = (v36 as u32) as u64 * 0x20;
    v51 = *(&mut v9[v48] as *mut *mut i64);
    if ((*v51 != 1 || (v60 = (&mut v36)[(v36 as u32) as u64 * 4] as *mut *mut *mut *mut *mut *mut i64, ((*(&mut v51[0x43] as *mut u32) as u64) as *mut *mut *mut *mut *mut *mut i64) <= v60)) || (*(&mut v31[v48] as *mut u32) & 1 != 0)) {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    v63 = *(&mut v9[v48 + -8] as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    v54 = v36 as u32;
    if *((a0 as i64 + 0xe8) as *mut u32) <= (v36 as u32) {
      v54 = *((a0 as i64 + 0xe8) as *mut u32);
    }
    v48 = v54 as u64 + 1;
    v52 = 0x108;
    loop {
      v48 -= 1;
      if v48 == 0 {
        /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
      }
      v50 = (a0 as i64 + v52) as *mut u64;
      v2 = v52 + 0x20;
      v49 = (&mut v37 as i64 + v52) as *mut u64;
      v52 = v2;
      if !(*v50 == *v49) {
        break;
      }
    }
    if *v49 <= *v50 {
      /* kuna: unstructured goto to label_10097f690 */ panic!("kuna: unstructured goto to label_10097f690");
    }
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(a0,&mut v51[v60 as i64 * 0xd + 0x46]);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0,&mut v51[v60 as i64 * 0xd + 0x46]);
    memcpy((a0 as i64 + 0xd0) as *mut (),v31,0x220);
    v48 = *((a0 as i64 + 0x698) as *mut i64);
    *((a0 as i64 + 0x698) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v63;
    v48 = v63 as i64 - v48;
    *((a0 as i64 + 0x6a8) as *mut i64) = *((a0 as i64 + 0x6a8) as *mut i64) - v48;
    a1 = (a1 as i64 - v48) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_10097f66c:
    v23 = a1;
    if a1 == core::ptr::null_mut__ {
      return;
    }
  }
// label_10097f690:
  if *((a0 as i64 + 0x48) as *mut u32) == 0 {
// label_1009808e0:
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
// label_1009808f8:
    if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v90 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(v90 as i64) << 5,8);
    }
    /* kuna: unstructured goto to label_100980914 */ panic!("kuna: unstructured goto to label_100980914");
  }
  v48 = (*((a0 as i64 + 0x48) as *mut u32) as u64) << 3;
  v51 = *((a0 as i64 + 0x40) as *mut *mut i64);
  v49 = (a0 as i64 + 0x50) as *mut u64;
  loop {
    v52 = *v51;
    v50 = &mut v49[1];
    v42 = *v49;
    v45 = *((v52 + 0x228) as *mut u32) as u64;
    if *((v52 + 0x10) as *mut u32) & 1 != 0 {
      break;
    }
    if v45 <= v42 {
      /* kuna: unstructured goto to label_100980950 */ panic!("kuna: unstructured goto to label_100980950");
    }
    v51 = (v52 + v42 * 8 + 0x230) as *mut i64;
    v48 -= 8;
    v49 = v50;
    if v48 == 0 {
      /* kuna: unstructured goto to label_1009808e0 */ panic!("kuna: unstructured goto to label_1009808e0");
    }
  }
  if v45 <= v42 {
    if *((a0 as i64 + 0x308) as *mut u32) == 0 {
      return;
    }
    v48 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
    v51 = *((a0 as i64 + v48 + 0x300) as *mut *mut i64);
    if *v51 != 1 {
      return;
    }
    v65 = *((a0 as i64 + v48 + 0x308) as *mut u64);
    if *(&mut v51[0x43] as *mut u32) <= v65 {
      return;
    }
    v9._0_16_ = *(&mut v51[v65 * 0xd + 0x46] as *mut [u8; 16]);
    v92 = v51[v65 * 0xd + 0x48] as *mut *mut *mut *mut *mut *mut *mut i64;
    v93 = v51[v65 * 0xd + 0x49] as *mut *mut *mut *mut *mut *mut *mut i64;
    v21[0] = SUB168(*(&mut v51[v65 * 0xd + 0x4a] as *mut [u8; 16]),8);
    v94 = SUB168(*(&mut v51[v65 * 0xd + 0x4a] as *mut [u8; 16]),0);
    v61 = *(*(&mut v51[v65 * 0xd + 0x44] as *mut [u8; 16]) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    v43 = v51[v65 * 0xd + 0x45] as *mut *mut *mut *mut *mut *mut *mut i64;
    v12._0_16_ = *(&mut v51[v65 * 0xd + 0x44] as *mut [u8; 16]);
    v53 = v51[v65 * 0xd + 0x4d] as *mut *mut *mut *mut *mut *mut *mut i64;
    v63 = v51[v65 * 0xd + 0x4c] as *mut *mut *mut *mut *mut *mut *mut i64;
    if (v51[v65 * 0xd + 0x50] as *mut *mut *mut *mut *mut *mut *mut i64) <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
      v53 = v51[v65 * 0xd + 0x50] as *mut *mut *mut *mut *mut *mut *mut i64;
      v63 = &mut v51[v65 * 0xd + 0x4c] as *mut *mut *mut *mut *mut *mut *mut i64;
    }
    a1 = ((v53 as i64) << 5) as *mut *mut *mut *mut *mut *mut *mut i64;
    if v53 <= 1 {
      memcpy(&mut v21[1],v63,a1 as u64);
      v48 = 0x20;
// label_10097f95c:
      *((v21 as i64 + v48 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v53;
      v108 = v21[1];
      v109 = v21[2];
      v110._8_8_ = v21[4] as u64;
      v110._0_8_ = v21[3] as u64;
      v111 = v21[5];
      v103 = v9._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
      v104 = v36;
      v107._8_8_ = v21[0] as u64;
      v107._0_8_ = v94 as u64;
      v106 = v93;
      v105 = v92;
      v31._0_16_ = v12._0_16_;
      v24 = v61;
      v102 = v43;
      v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(a0,&mut v24,a2,&mut v23,a3);
      if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v111 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v108,(v111 as i64) << 5,8);
      }
      a1 = v23;
      if v65 & 1 == 0 {
        return;
      }
      /* kuna: unstructured goto to label_10097f66c */ panic!("kuna: unstructured goto to label_10097f66c");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,8) as *mut *mut *mut *mut *mut *mut *mut i64;
    if v44 != core::ptr::null_mut__ {
      memcpy(v44,v63,a1 as u64);
      v21[1] = v44;
      v48 = 8;
      v21[5] = v53;
      /* kuna: unstructured goto to label_10097f95c */ panic!("kuna: unstructured goto to label_10097f95c");
    }
    /* kuna: unstructured goto to label_100980968 */ panic!("kuna: unstructured goto to label_100980968");
  }
  v52 += v42 * 0x68;
  v9._0_16_ = *((v52 + 0x240) as *mut [u8; 16]);
  v92 = *((v52 + 0x250) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
  v93 = *((v52 + 600) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
  v21[0] = SUB168(*((v52 + 0x260) as *mut [u8; 16]),8);
  v94 = SUB168(*((v52 + 0x260) as *mut [u8; 16]),0);
  v65 = *(*((v52 + 0x230) as *mut [u8; 16]) as *mut u64);
  v61 = *((v52 + 0x238) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
  v12._0_16_ = *((v52 + 0x230) as *mut [u8; 16]);
  v53 = *((v52 + 0x278) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
  v8 = *((v52 + 0x270) as *mut *mut ());
  if *((v52 + 0x290) as *mut *mut *mut *mut *mut *mut *mut *mut i64) <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
    v53 = *((v52 + 0x290) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
    v8 = (v52 + 0x270) as *mut ();
  }
  v63 = ((v53 as i64) << 5) as *mut *mut *mut *mut *mut *mut *mut i64;
  if v53 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
    memcpy(&mut v21[1],v8,v63 as u64);
    v48 = 0x20;
// label_10097f818:
    *((v21 as i64 + v48 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v53;
    v20 = v21[1];
    v76 = v21[2];
    v77 = v21[3] as u64;
    v78 = v21[4] as u64;
    v79 = v21[5];
    v37 = v9._0_8_ as u64;
    v68 = v36;
    v13._8_8_ = v21[0] as u64;
    v13._0_8_ = v94 as u64;
    v71 = ((v93 as u64) >> 8) as [u8; 7];
    v70 = SUB81(v93,0);
    v27 = ((v92 as u64) >> 8) as [u8; 7];
    v69 = v92 as u8;
    v75 = ((v21[0] as u64) >> 8) as [u8; 7];
    v74 = SUB164(v13._0_16_,5);
    v73 = ((v94 as u64) >> 8) as i32;
    v72 = SUB81(v94,0);
    v22 = v65; // branch-flip
    v67 = v61;
    v31._0_16_ = v12._0_16_;
    if *((a0 as i64 + 0x308) as *mut u32) != 0 {
      v48 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
      v51 = *((a0 as i64 + v48 + 0x300) as *mut *mut i64);
      if (*v51 != 1 || (v65 = *((a0 as i64 + v48 + 0x308) as *mut u64), *(&mut v51[0x43] as *mut u32) <= v65)) {
        /* kuna: unstructured goto to label_10097f8dc */ panic!("kuna: unstructured goto to label_10097f8dc");
      }
      v9._0_16_ = *(&mut v51[v65 * 0xd + 0x46] as *mut [u8; 16]);
      v92 = v51[v65 * 0xd + 0x48] as *mut *mut *mut *mut *mut *mut *mut i64;
      v93 = v51[v65 * 0xd + 0x49] as *mut *mut *mut *mut *mut *mut *mut i64;
      v21[0] = SUB168(*(&mut v51[v65 * 0xd + 0x4a] as *mut [u8; 16]),8);
      v94 = SUB168(*(&mut v51[v65 * 0xd + 0x4a] as *mut [u8; 16]),0);
      v42 = *(*(&mut v51[v65 * 0xd + 0x44] as *mut [u8; 16]) as *mut u64);
      v66 = v51[v65 * 0xd + 0x45];
      v13._0_16_ = *(&mut v51[v65 * 0xd + 0x44] as *mut [u8; 16]);
      v53 = v51[v65 * 0xd + 0x4d] as *mut *mut *mut *mut *mut *mut *mut i64;
      v56 = v51[v65 * 0xd + 0x4c] as *mut i64;
      if (v51[v65 * 0xd + 0x50] as *mut *mut *mut *mut *mut *mut *mut i64) <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
        v53 = v51[v65 * 0xd + 0x50] as *mut *mut *mut *mut *mut *mut *mut i64;
        v56 = &mut v51[v65 * 0xd + 0x4c];
      }
      v63 = ((v53 as i64) << 5) as *mut *mut *mut *mut *mut *mut *mut i64;
      if 2 <= v53 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v63,8) as *mut *mut *mut *mut *mut *mut *mut i64;
        if v61 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10098095c */ panic!("kuna: unstructured goto to label_10098095c");
        }
        memcpy(v61,v56,v63 as u64);
        v21[1] = v61;
        v48 = 8;
        v21[5] = v53;
      }
      else {
        memcpy(&mut v21[1],v56,v63 as u64);
        v48 = 0x20;
      }
      v65 = v37;
      *((v21 as i64 + v48 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v53;
      v12._8_8_ = v93 as u64;
      v12._0_8_ = v92 as u64;
      v14._8_8_ = v21[0] as u64;
      v14._0_8_ = v94 as u64;
      v86 = ((v21[0] as u64) >> 8) as [u8; 7];
      v85 = SUB164(v14._0_16_,5);
      v84 = ((v94 as u64) >> 8) as i32;
      v83 = SUB81(v94,0);
      v29 = v21[1];
      v87 = v21[2];
      v88 = v21[3];
      v89 = v21[4];
      v90 = v21[5];
      v80._0_16_ = v9._0_16_;
      v82 = ((v93 as u64) >> 8) as [u8; 7];
      v26 = SUB168(v12._0_16_,1);
      v81 = v92 as u8;
      v85._3_1_ = v21[0] as u8;
      v80._8_8_ = SUB168(v9._0_16_,8);
      v54 = v85._3_1_ as u32;
      v54 -= v74 >> 0x18;
      v63 = (v54 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
      v80._0_16_ = v9._0_16_;
      v25._0_16_ = v13._0_16_;
      v31._0_16_ = v13._0_16_;
      if ((v54 != 0 || (v39 = v68 != v80._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64, v39)) || (v69 != v81)) {
// label_10097fc30:
        v38 = (v80._8_8_ as u64) < v68;
        v40 = v80._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64 != v68;
        v39 = v68 < (v80._8_8_ as u64);
        v47 = v39 as u32;
        if v38 {
          v47 = 0xffffffff;
        }
        if (v40 || (v47 = v81 as u32 - v69 as u32, v47 & 0xff != 0)) {
          if v47 & 0xff != 0 {
            v54 = v47;
          }
        }
        else {
          v65 = 0x10;
          if v92 as u64 & 1 == 0 {
            v65 = 0x14;
          }
          v41 = memcmp(&mut v26,&mut v27,v65);
          v47 = (0 < v41) as u32;
          if v41 <= -1 {
            v47 = 0xffffffff;
          }
          if v47 & 0xff != 0 {
            v54 = v47;
          }
        }
        v1 = v54 as u8;
        if 0x1 <= v1 { // branch-flip
          if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(a0,v25,a2,&mut v23,a3) & 1 == 0 {
            v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&mut v22,a2,&mut v23,a3,0);
// label_10097fd24:
            if v65 & 1 == 0 {
              /* kuna: unstructured goto to label_1009808f8 */ panic!("kuna: unstructured goto to label_1009808f8");
            }
          }
        }
        else if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&mut v22,a2,&mut v23,a3,0) & 1 == 0 {
          v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(a0,v25,a2,&mut v23,a3);
          /* kuna: unstructured goto to label_10097fd24 */ panic!("kuna: unstructured goto to label_10097fd24");
        }
      }
      else {
        if v69 & 1 == 0 {
          if !((CONCAT17(v70,v27) != v26 || CONCAT17(v72,v71) != CONCAT17(v83,v82)) || v73 != v84) {
            /* kuna: unstructured goto to label_10097fb60 */ panic!("kuna: unstructured goto to label_10097fb60");
          }
          /* kuna: unstructured goto to label_10097fc30 */ panic!("kuna: unstructured goto to label_10097fc30");
        }
        if CONCAT17(v72,v71) != CONCAT17(v83,v82) || CONCAT17(v70,v27) != v26 {
          /* kuna: unstructured goto to label_10097fc30 */ panic!("kuna: unstructured goto to label_10097fc30");
        }
// label_10097fb60:
        v80._0_8_ = SUB168(v9._0_16_,0);
        v48 = *((a0 as i64 + 0x6a0) as *mut i64);
        v45 = v48 + v80._0_8_;
        v7 = v37 - v45;
        v1 = v45 <= v37 && v7 != 0;
        if v45 > v37 {
          v1 = 0xff;
        }
        if v1 != b'\0' {
          if v1 == 0x1 {
            if v42 & 1 != 0 {
              v66 = 0xffffffffffffffff;
            }
            v65 = v66 - v48;
            if v7 <= v66 - v48 {
              v65 = v7;
            }
            v53 = v21[2];
            if v21[5] <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v53 = v21[5];
            }
            if v53 == core::ptr::null_mut__ {
              v52 = 0;
              if v65 <= *((a0 as i64 + 0x6a8) as *mut u64) {
                v52 = *((a0 as i64 + 0x6a8) as *mut u64) - v65;
              }
              *((a0 as i64 + 0x6a8) as *mut i64) = v52;
            }
            *((a0 as i64 + 0x6a0) as *mut u64) = v65 + v48;
            if v66 <= v65 + v48 {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0);
              *((a0 as i64 + 0x6a0) as *mut u64) = 0;
            }
            /* kuna: unstructured goto to label_10097fbf0 */ panic!("kuna: unstructured goto to label_10097fbf0");
          }
          v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&mut v22,a2,&mut v23,a3,1,v45 - v37);
          /* kuna: unstructured goto to label_10097fd24 */ panic!("kuna: unstructured goto to label_10097fd24");
        }
        __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E26target_fragment_for_resultCs8hsSsqM5tuH_9delta_app(&mut v28,a0);
        v53 = v99;
        v62 = v97;
        if (v22 != 0 && (v25._0_8_ != 0)) {
          if a2 & 1 != 0 { // branch-flip
            v43 = v90;
            v61 = v29;
            v53 = v87;
            v44 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          else {
            v43 = v79;
            v61 = v20;
            v53 = v76;
            v44 = &mut v20 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          if v43 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v53 = v43;
            v61 = v44;
          }
          v92 = core::ptr::null_mut__;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(v31,v61,&mut v61[v53 as i64 * 4]);
          v63 = v92;
          v32._0_16_ = v31._0_16_;
          v12._0_16_ = v32._0_16_;
          v100._0_16_ = v9._0_16_;
          v101 = v92;
          v53 = v76;
          if v79 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v53 = v79;
          }
          v32._8_8_ = SUB168(v31._0_16_,8);
          if v92 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v32._8_8_ = v92;
          }
          v39 = v53 == v32._8_8_;
          v32._0_16_ = v12._0_16_;
          if v39 {
            v32._0_8_ = SUB168(v31._0_16_,0);
            v62 = v32._0_8_;
            v4 = v32._0_8_ as *mut u8;
            if v92 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v4 = v32;
            }
            v61 = v20;
            if v79 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v61 = &mut v20 as *mut *mut *mut *mut *mut *mut *mut i64;
            }
            if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8hsSsqM5tuH_9delta_app(v61,v4,v53) & 1 != 0 {
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
              if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
                v48 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
                v51 = *((a0 as i64 + v48 + 0xe0) as *mut *mut i64);
                if (*v51 == 1 && (*((a0 as i64 + v48 + 0xe8) as *mut u64) < (*(&mut v51[0x43] as *mut u32) as u64))) {
                  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0xd0);
                }
              }
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0);
              *((a0 as i64 + 0x6a0) as *mut u64) = 0;
              v23 = core::ptr::null_mut__;
              if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v63 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,(v63 as i64) << 5,8);
              }
              /* kuna: unstructured goto to label_10098028c */ panic!("kuna: unstructured goto to label_10098028c");
            }
          }
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0ECs8hsSsqM5tuH_9delta_app(a0,1,v32);
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v48 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v51 = *((a0 as i64 + v48 + 0xe0) as *mut *mut i64);
            if (*v51 == 1 && (*((a0 as i64 + v48 + 0xe8) as *mut u64) < (*(&mut v51[0x43] as *mut u32) as u64))) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0xd0);
            }
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          v23 = core::ptr::null_mut__;
// label_10098028c:
          if (v28 == 2 || (v99 <= 1)) {
            /* kuna: unstructured goto to label_10097fbf0 */ panic!("kuna: unstructured goto to label_10097fbf0");
          }
          v62 = v97;
          v53 = v99;
        }
        else {
          v61 = v67;
          if v22 & 1 != 0 {
            v61 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          v66 = v25._8_8_;
          if v25._0_8_ & 1 != 0 {
            v66 = 0xffffffffffffffff;
          }
          v63 = (v66 - *((a0 as i64 + 0x6a0) as *mut i64)) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v61 <= v63 {
            v63 = v61;
          }
          if v28 == 2 {
            v53 = v87; // branch-flip
            if a2 & 1 != 0 {
              v43 = v87;
              if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
                v43 = v90;
              }
              if v43 == core::ptr::null_mut__ {
                v43 = a1;
                if v63 <= a1 {
                  v43 = v63;
                }
                v23 = (a1 as i64 - v43 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
                v63 = v43;
                if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
                  v53 = v90;
                }
                /* kuna: unstructured goto to label_100980148 */ panic!("kuna: unstructured goto to label_100980148");
              }
              if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
                v53 = v90;
              }
              if v53 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_10097fe6c */ panic!("kuna: unstructured goto to label_10097fe6c");
              }
// label_10098014c:
              v48 = 0;
              if v63 <= *((a0 as i64 + 0x6a8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) {
                v48 = *((a0 as i64 + 0x6a8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) as i64 - v63 as i64;
              }
              *((a0 as i64 + 0x6a8) as *mut i64) = v48;
              if v63 == v61 {
                /* kuna: unstructured goto to label_10097fe74 */ panic!("kuna: unstructured goto to label_10097fe74");
              }
// label_100980164:
              v122 = CONCAT71(v27,v69) as *mut *mut *mut *mut *mut *mut *mut i64;
              v30 = v68;
              v123 = CONCAT71(v71,v70) as *mut *mut *mut *mut *mut *mut *mut i64;
              v10[8] = v72;
              v10._0_8_ = v123 as u64;
              v10._9_4_ = v73;
              v10._13_3_ = v74 as [u8; 3];
              v124 = SUB168(v10._0_16_,8);
              v125 = CONCAT71(v75,v74._3_1_) as *mut *mut *mut *mut *mut *mut *mut i64;
              v53 = v76;
              v61 = v20;
              if v79 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
                v53 = v79;
                v61 = &mut v20 as *mut *mut *mut *mut *mut *mut *mut i64;
              }
              v105 = core::ptr::null_mut__;
              __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&mut v24,v61,&mut v61[v53 as i64 * 4]);
              v102 = v30;
              v103 = v122;
              v105 = v124;
              v104 = v123;
              v106 = v125;
              v24 = (v63 as i64 + v65) as *mut *mut *mut *mut *mut *mut *mut i64;
              v33 = v63;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(a0,1,&mut v24,&mut v33);
              v17._8_8_ = 0;
              v17._0_8_ = v63 as u64;
              v31._0_16_ = v17._0_16_ << 0x40;
              v36 = v30;
              v9._0_8_ = v65 as [u8; 8];
              v92 = v122;
              v94 = v124;
              v93 = v123;
              v21[0] = v125;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v31,1);
              v48 = *((a0 as i64 + 0x538) as *mut i64);
              if v48 == *((a0 as i64 + 0x528) as *mut i64) {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(a0 as i64 + 0x528);
              }
              v49 = (*((a0 as i64 + 0x530) as *mut i64) + v48 * 0x30) as *mut u64;
              *v49 = v24 as u64;
              v49[1] = v102 as u64;
              v49[2] = v103 as u64;
              v49[3] = v104 as u64;
              v15._8_8_ = v106 as u64;
              v15._0_8_ = v105 as u64;
              *(&mut v49[4] as *mut [u8; 16]) = v15._0_16_;
              *((a0 as i64 + 0x538) as *mut i64) = v48 + 1;
            }
            else {
              if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
                v53 = v90;
              }
// label_100980148:
              if v53 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_10098014c */ panic!("kuna: unstructured goto to label_10098014c");
              }
// label_10097fe6c:
              if v63 != v61 {
                /* kuna: unstructured goto to label_100980164 */ panic!("kuna: unstructured goto to label_100980164");
              }
// label_10097fe74:
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
            }
            v65 = *((a0 as i64 + 0x6a0) as *mut i64) + v63 as i64;
            *((a0 as i64 + 0x6a0) as *mut u64) = v65;
            if v66 <= v65 {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0);
              *((a0 as i64 + 0x6a0) as *mut u64) = 0;
            }
            /* kuna: unstructured goto to label_10098028c */ panic!("kuna: unstructured goto to label_10098028c");
          }
          v43 = ((v95 - v65) + v96) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v63 <= v43 {
            v43 = v63;
          }
          v44 = v63;
          if v28 & 1 == 0 {
            v44 = v43;
          }
          if a2 & 1 != 0 { // branch-flip
            v43 = v87;
            if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v43 = v90;
            }
            v49 = v25 as *mut u64;
          }
          else {
            v43 = v98;
            if v99 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v43 = v99;
            }
            v49 = &mut v22;
          }
          v63 = v44;
          if v43 == core::ptr::null_mut__ {
            v63 = a1;
            if v44 <= a1 {
              v63 = v44;
            }
            v23 = (a1 as i64 - v63 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          v43 = v98;
          if v99 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v43 = v99;
          }
          if v43 != core::ptr::null_mut__ { // branch-flip
            v43 = v87;
            if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v43 = v90;
            }
            if v43 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1009802e0 */ panic!("kuna: unstructured goto to label_1009802e0");
            }
// label_10097fef8:
            if v63 >= v61 {
              /* kuna: unstructured goto to label_100980300 */ panic!("kuna: unstructured goto to label_100980300");
            }
// label_10097ff08:
            v9._1_7_ = v27;
            v9[0] = v69;
            v9[8] = v70;
            v9._9_7_ = v71;
            v91 = v68;
            v31._0_8_ = v37 as [u8; 8];
            v11._5_4_ = v74;
            v11._0_5_ = CONCAT41(v73,v72);
            v11._9_7_ = v75;
            v93 = SUB168(v11._0_16_,8);
            v92 = CONCAT35(v74 as [u8; 3],CONCAT41(v73,v72)) as *mut *mut *mut *mut *mut *mut *mut i64;
            v42 = v49[9];
            v50 = v49[8] as *mut u64;
            if v49[0xc] <= 1 {
              v42 = v49[0xc];
              v50 = &mut v49[8];
            }
            v125 = core::ptr::null_mut__;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&mut v30,v50,&mut v50[v42 * 4]);
            v111 = v125;
            v110._8_8_ = v124 as u64;
            v110._0_8_ = v123 as u64;
            v103 = v31._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
            v104 = v91;
            v106 = SUB168(v9._0_16_,8);
            v105 = SUB168(v9._0_16_,0);
            v108 = v30;
            v109 = v122;
            v107._8_8_ = v93 as u64;
            v107._0_8_ = v92 as u64;
            v24 = core::ptr::null_mut__;
            v61 = v122;
            if v125 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v61 = v125;
            }
            v102 = v63;
            if (v46 != 0 && (v61 == core::ptr::null_mut__)) {
              v31._0_16_ = *((a0 as i64 + 0x558) as *mut [u8; 16]);
              v9._0_16_ = *((a0 as i64 + 0x568) as *mut [u8; 16]);
              __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(&mut v24,v31);
              v33 = v104;
              v116 = v105;
              v117 = v106;
              v118 = v107._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
              v119 = v107._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
              v112._8_8_ = v109 as u64;
              v112._0_8_ = v108 as u64;
              v113 = v110._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
              v114 = v110._8_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
              v115 = v111;
              v61 = v102;
              v64 = v103 as [u8; 8];
              if v24 as u64 & 1 != 0 {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_split_prefixes_are_boundedinternal_error__entered_unreachable_code__empty_internal_node_,0x1a,0x10953c608); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
            }
            else {
              v33 = v91;
              v118 = v92;
              v119 = v93;
              v112._8_8_ = v122 as u64;
              v112._0_8_ = v30 as u64;
              v113 = v123;
              v114 = v124;
              v115 = v125;
              v61 = v63;
              v64 = v31._0_8_;
            }
            v123 = v105;
            v122 = v33;
            v125 = v118;
            v124 = v106;
            v126 = v119;
            v30 = (v61 as i64 + v64 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
            v116 = v105;
            v117 = v106;
            v35 = v61;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(a0,1,&mut v30,&mut v35);
            v18._8_8_ = 0;
            v18._0_8_ = v61 as u64;
            v31._0_16_ = v18._0_16_ << 0x40;
            v36 = v33;
            v9._0_8_ = v64;
            v92 = v116;
            v93 = v117;
            v94 = v118;
            v21[0] = v119;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v31,1);
            v48 = *((a0 as i64 + 0x538) as *mut i64);
            if v48 == *((a0 as i64 + 0x528) as *mut i64) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(a0 as i64 + 0x528);
            }
            v49 = (*((a0 as i64 + 0x530) as *mut i64) + v48 * 0x30) as *mut u64;
            *v49 = v30 as u64;
            v49[1] = v122 as u64;
            v49[2] = v123 as u64;
            v49[3] = v124 as u64;
            v16._8_8_ = v126 as u64;
            v16._0_8_ = v125 as u64;
            *(&mut v49[4] as *mut [u8; 16]) = v16._0_16_;
            *((a0 as i64 + 0x538) as *mut i64) = v48 + 1;
            if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
              v48 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
              v51 = *((a0 as i64 + v48 + 0xe0) as *mut *mut i64);
              if (((*v51 == 1 && (v42 = *((a0 as i64 + v48 + 0xe8) as *mut u64), v42 < *(&mut v51[0x43] as *mut u32))) && (*(&mut v51[v42 * 0xd + 0x44] as *mut u32) & 1 == 0)) && (((v51[v42 * 0xd + 0x46] + v51[v42 * 0xd + 0x45]) as u64) <= v63 as i64 + v65)) {
// label_100980764:
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0xd0);
              }
            }
          }
          else {
            *((a0 as i64 + 0x698) as *mut i64) = *((a0 as i64 + 0x698) as *mut i64) + v63 as i64;
            v43 = v87;
            if v90 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v43 = v90;
            }
            if v43 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10097fef8 */ panic!("kuna: unstructured goto to label_10097fef8");
            }
// label_1009802e0:
            v48 = 0;
            if v63 <= *((a0 as i64 + 0x6a8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) {
              v48 = *((a0 as i64 + 0x6a8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) as i64 - v63 as i64;
            }
            *((a0 as i64 + 0x6a8) as *mut i64) = v48;
            if v61 > v63 {
              /* kuna: unstructured goto to label_10097ff08 */ panic!("kuna: unstructured goto to label_10097ff08");
            }
// label_100980300:
            v42 = v49[9];
            v50 = v49[8] as *mut u64;
            if v49[0xc] <= 1 {
              v42 = v49[0xc];
              v50 = &mut v49[8];
            }
            v92 = core::ptr::null_mut__;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(v31,v50,&mut v50[v42 * 4]);
            v43 = v92;
            v121 = v92;
            v34._0_16_ = v31._0_16_;
            v12._0_16_ = v34._0_16_;
            v120._0_16_ = v9._0_16_;
            v34._8_8_ = SUB168(v31._0_16_,8);
            v61 = v34._8_8_;
            if v92 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v61 = v92;
            }
            v34._0_8_ = SUB168(v31._0_16_,0);
            v19 = v34._0_8_;
            if (v46 != 0 && (v61 == core::ptr::null_mut__)) {
              v48 = 8;
              v5 = v34._0_8_ as *mut [u8; 16];
              if v92 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
                v48 = 0x20;
                v5 = &mut v34;
              }
              v13._0_16_ = *((a0 as i64 + 0x568) as *mut [u8; 16]);
              *v5 = *((a0 as i64 + 0x558) as *mut [u8; 16]);
              v5[1] = v13._0_16_;
              *(&mut v34[v48] as *mut u64) = 1;
            }
            v61 = v76;
            if v79 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v61 = v79;
            }
            if v92 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v34._8_8_ = v92;
            }
            if v61 != v34._8_8_ {
// label_100980454:
              v34._0_16_ = v12._0_16_;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0ECs8hsSsqM5tuH_9delta_app(a0,1,v34);
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
              if *((a0 as i64 + 0xe8) as *mut u32) == 0 {
                /* kuna: unstructured goto to label_10098076c */ panic!("kuna: unstructured goto to label_10098076c");
              }
              v48 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
              v51 = *((a0 as i64 + v48 + 0xe0) as *mut *mut i64);
              if (((*v51 != 1 || (v42 = *((a0 as i64 + v48 + 0xe8) as *mut u64), *(&mut v51[0x43] as *mut u32) <= v42)) || (*(&mut v51[v42 * 0xd + 0x44] as *mut u32) & 1 != 0)) || (v63 as i64 + v65 < ((v51[v42 * 0xd + 0x46] + v51[v42 * 0xd + 0x45]) as u64))) {
                /* kuna: unstructured goto to label_10098076c */ panic!("kuna: unstructured goto to label_10098076c");
              }
              /* kuna: unstructured goto to label_100980764 */ panic!("kuna: unstructured goto to label_100980764");
            }
            v5 = v34._0_8_ as *mut [u8; 16];
            if v92 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v5 = &mut v34;
            }
            v44 = v20;
            if v79 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
              v44 = &mut v20 as *mut *mut *mut *mut *mut *mut *mut i64;
            }
            v34._0_16_ = v12._0_16_;
            v42 = __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8hsSsqM5tuH_9delta_app(v44,v5,v61);
            v12._0_16_ = v34._0_16_;
            if v42 & 1 == 0 {
              /* kuna: unstructured goto to label_100980454 */ panic!("kuna: unstructured goto to label_100980454");
            }
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
            if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
              v48 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
              v51 = *((a0 as i64 + v48 + 0xe0) as *mut *mut i64);
              if ((*v51 == 1 && (v42 = *((a0 as i64 + v48 + 0xe8) as *mut u64), v42 < *(&mut v51[0x43] as *mut u32))) && ((*(&mut v51[v42 * 0xd + 0x44] as *mut u32) & 1 == 0 && (((v51[v42 * 0xd + 0x46] + v51[v42 * 0xd + 0x45]) as u64) <= v63 as i64 + v65)))) {
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0xd0);
              }
            }
            if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v43 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,(v43 as i64) << 5,8);
            }
          }
// label_10098076c:
          v65 = *((a0 as i64 + 0x6a0) as *mut i64) + v63 as i64;
          *((a0 as i64 + 0x6a0) as *mut u64) = v65;
          if v66 <= v65 {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2f0);
            *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          }
          if v53 <= 1 {
            /* kuna: unstructured goto to label_10097fbf0 */ panic!("kuna: unstructured goto to label_10097fbf0");
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,(v53 as i64) << 5,8);
      }
// label_10097fbf0:
      if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v90 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(v90 as i64) << 5,8);
      }
    }
    else {
// label_10097f8dc:
      if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&mut v22,a2,&mut v23,a3,0) & 1 == 0 {
// label_100980914:
        if v79 > 1 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(v79 as i64) << 5,8);
          return;
        }
        return;
      }
    }
    a1 = v23;
    if 2 <= v79 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(v79 as i64) << 5,8);
      a1 = v23;
    }
    /* kuna: unstructured goto to label_10097f66c */ panic!("kuna: unstructured goto to label_10097f66c");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v63,8) as *mut *mut *mut *mut *mut *mut *mut i64;
  if v43 != core::ptr::null_mut__ {
    memcpy(v43,v8,v63 as u64);
    v21[1] = v43;
    v48 = 8;
    v21[5] = v53;
    /* kuna: unstructured goto to label_10097f818 */ panic!("kuna: unstructured goto to label_10097f818");
  }
// label_10098095c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v63);
// label_100980968:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a1);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_split_prefixes_are_boundedinternal_error__entered_unreachable_code__empty_internal_node_,0x1a,0x10953c608);
// label_100980950:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v42,v45,0x10953b050);
  /* kuna: unstructured goto to label_10098095c */ panic!("kuna: unstructured goto to label_10098095c");
}