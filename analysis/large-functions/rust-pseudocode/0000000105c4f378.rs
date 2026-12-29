// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105c4f378
// Symbol: __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E5mergeB7_
// Demangled: <deltadb::fragment_index::WorktreeFragmentJoin<deltadb::storage::StorageAllocator, delta_collections::allocator::ArcAllocator, deltadb::storage::StorageAllocator>>::merge

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E5mergeB7_(mut a0: *mut (), mut a1: *mut i64, mut a2: u64, mut a3: u64) // return-dupe
{
  let mut v1: u8; // w11
  let mut v2: i64; // x9
  let mut v3: *mut u32; // x10
  let mut v4: *mut i64; // stack - 0x1f8 | stack - 0x210 | stack - 0x488 | stack - 0x4a0 | stack - 0x548 | x10 | x11 | x24 | x26 | x8 | x9
  let mut v5: u64; // x11 | x8
  let mut v6: *mut [u8; 16]; // x1 | x11 | x8
  let mut v7: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4a8 | x9
  let mut v8: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x180 | stack - 0x460 | stack - 0x468 | stack - 0x478 | stack - 0x52f | stack - 0x530 | stack - 0x538 | stack - 0xc8 | stack - 0xd0 | x9
  let mut v9: [u8; 8]; // d0 | d1 | q0 | q1 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x470 | stack - 0x480 | stack - 0x4c8 | stack - 0x527 | stack - 0x528 | stack - 0x52f | stack - 0x530 | x22
  let mut v10: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x450 | stack - 0x458 | stack - 0x51b | stack - 0x51f | stack - 0x520 | stack - 0x527 | stack - 0x528 | stack - 0xb8 | stack - 0xc0
  let mut v11: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0x190 | stack - 0x198 | stack - 0x458 | stack - 0x460 | stack - 0x4b8 | stack - 0x517 | stack - 0x51b | stack - 0x51f | stack - 0x520 | stack - 0xc0 | stack - 0xc8 | stack - 0xe0 | x22 | x8
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x160 | stack - 0x1c4 | stack - 0x1c8 | stack - 0x440 | x0
  let mut v13: [u8; 16]; // q1 | q2 | stack - 0x148 | stack - 0x150 | stack - 0x1b8 | stack - 0x430 | stack - 0x88
  let mut v14: [u8; 16]; // q0 | stack - 0x1a0
  let mut v15: [u8; 16]; // q0 | stack - 0x160 | stack - 0x188 | stack - 0xd0
  let mut v16: [u8; 16]; // q1 | stack - 0x88
  let mut v17: [u8; 16]; // q0 | stack - 0x78
  let mut v18: [u8; 16]; // q1 | stack - 0x458
  let mut v19: [u8; 16]; // q0 | stack - 0x100 | stack - 0x458 | stack - 0x480
  let mut v20: [u8; 16]; // stack - 0x458
  let mut v21: [u8; 16]; // tmp
  let mut v22: [u8; 16]; // tmp
  let mut v23: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x510 | x0 | x8 | x9
  let mut v24: u32; // stack - 0x1c8 | w8
  let mut v25: *mut i64; // q0 | stack - 0x1a8 | stack - 0x488 | x10 | x11 | x19 | x23 | x8 | x9
  let mut v26: *mut i64; // q0 | stack - 0x1c0 | stack - 0x4a0 | stack - 0x548 | stack - 0x558 | stack - 0x590 | x1 | x11 | x12 | x19 | x22 | x24 | x8 | x9
  let mut v27: u64; // stack - 0x550 | x24 | x8
  let mut v28: *mut i64; // stack - 0x558 | x1 | x11
  let mut v29: [u8; 8]; // d0 | q0 | stack - 0x100 | stack - 0x1b8 | stack - 0x1f0 | stack - 0x480 | x1:x0 | x22
  let mut v30: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x4a8 | x9
  let mut v31: i64; // stack - 0x4c7 | x11 | x12
  let mut v32: [u8; 7]; // stack - 0x52f
  let mut v33: u64; // stack - 0x4e8 | x25 | x28
  let mut v34: u64; // stack - 0x258 | x8 | x9
  let mut v35: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x1f0 | stack - 0x480 | x22 | x26 | x8
  let mut v36: *mut u8; // d0 | stack - 0xa0 | x8
  let mut v37: *mut i64; // d0 | q0 | stack - 0x130 | stack - 0x1b0 | stack - 0x468 | stack - 0x478 | stack - 0x548 | stack - 0x558 | stack - 0x590 | x1 | x22 | x24 | x8 | x9
  let mut v38: [u8; 16]; // q0 | stack - 0x100 | stack - 0x480 | stack - 0x590 | stack - 0xf8 | x10 | x8
  let mut v39: *mut i64; // stack - 0x1c0 | stack - 0x478 | stack - 0x548 | stack - 0x558 | stack - 0x590 | stack - 0xa8 | x1 | x11 | x19 | x22 | x24 | x8 | x9
  let mut v40: bool; // tmpzr | zr
  let mut v41: i32; // w0 | w8
  let mut v42: u64; // x0 | x10 | x2 | x8
  let mut v43: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x510 | x0 | x8 | x9
  let mut v44: u32; // stack - 0x560 | w10 | w2 | w8 | w9
  let mut v45: u32; // w28 | w3
  let mut v46: u32; // w8
  let mut v47: *mut i64; // stack - 0x1a8 | stack - 0x1d0 | stack - 0x218 | stack - 0x420 | stack - 0x488 | stack - 0x4a0 | stack - 0x4e0 | stack - 0x4f0 | stack - 0x508 | stack - 0x558 | stack - 0x590 | x0 | x1 | x10 | x11 | x19 | x22 | x23 | x27 | x28 | x8 | x9
  let mut v48: u64; // x10 | x8
  let mut v49: *mut *mut i64; // x8
  let mut v50: *mut u64; // x10 | x8
  let mut v51: u64; // x8
  let mut v52: i64; // x0 | x10 | x19 | x22 | x6 | x8 | x9
  let mut v53: u64; // stack - 0x1c8 | stack - 0x550 | x0 | x10 | x11 | x19 | x2 | x20 | x22 | x24 | x8 | x9
  let mut v54: u64; // x9
  let mut v55: *mut i64; // stack - 0x130 | stack - 0x1f8 | stack - 0x210 | stack - 0x478 | stack - 0x488 | stack - 0x4a0 | stack - 0x4f0 | stack - 0x548 | stack - 0x558 | stack - 0x590 | x1 | x10 | x11 | x22 | x23 | x24 | x26 | x8 | x9
  let mut v56: *mut i64; // q0 | stack - 0x168 | stack - 0x1a8 | stack - 0x1c0 | stack - 0x478 | stack - 0x488 | stack - 0x4a0 | stack - 0x4f0 | stack - 0x508 | stack - 0x548 | stack - 0x558 | stack - 0x590 | stack - 0xa8 | stack - 0xb0 | stack - 0xf8 | x1 | x10 | x11 | x12 | x19 | x2 | x22 | x23 | x24 | x28 | x8 | x9
  let mut v57: i64; // x9
  let mut v58: *mut u64; // x10 | x8 | x9
  let mut v59: *mut u64; // x10 | x11 | x9
  let mut v60: *mut u64; // x10
  let mut v61: u32; // stack - 0x468 | w11 | w26 | w8 | w9
  let mut v62: i64; // x11 | x8
  let mut v63: [u8; 8]; // d0 | stack - 0x1b8 | stack - 0x470 | stack - 0x480 | x22
  let mut v64: *mut i64; // stack - 0x1c0 | stack - 0x548 | stack - 0x558 | stack - 0x590 | x1 | x11 | x19 | x22 | x24 | x8 | x9
  let mut v65: *mut i64; // stack - 0x1c8 | stack - 0x1f8 | stack - 0x470 | x0 | x11 | x26 | x8 | x9
  let mut v66: *mut i64; // stack - 0x1c8 | stack - 0x1f8 | stack - 0x470 | stack - 0x488 | stack - 0x4a0 | stack - 0x548 | stack - 0x558 | stack - 0x580 | stack - 0x590 | x0 | x1 | x10 | x11 | x22 | x24 | x26 | x8 | x9
  let mut v67: *mut i64; // stack - 0x218 | stack - 0x470 | stack - 0x4e0 | stack - 0x540 | stack - 0x578 | x10 | x19 | x27 | x28 | x8
  let mut v68: *mut i64; // stack - 0x218 | stack - 0x470 | stack - 0x4e0 | stack - 0x540 | x10 | x19 | x23 | x27 | x28 | x8
  let mut v69: u64; // stack - 0x4e8 | stack - 0x590 | x10 | x11 | x19 | x22 | x25 | x27 | x28 | x8 | x9
  let mut v70: u64; // d0 | stack - 0x460 | stack - 0x470 | stack - 0xe0 | x22
  let mut v71: u64; // d0 | stack - 0x100 | stack - 0x460 | stack - 0x590 | x10 | x8
  let mut v72: *mut (); // stack - 0x1c8 | stack - 0x588 | x0 | x26
  let mut v73: *mut i64; // stack - 0x1c8 | stack - 0x580 | x0 | x26
  let mut v74: *mut i64; // stack - 0x1c8 | stack - 0x578 | x0 | x26
  let mut v75: *mut i64; // stack - 0x548 | x28 | x9
  let mut v76: *mut i64; // d0 | stack - 0x470 | stack - 0x480 | stack - 0x540 | x27
  let mut v77: u64; // q0 | stack - 0x478 | stack - 0x538 | x9
  let mut v78: u8; // stack - 0x530 | w10 | w8
  let mut v79: u8; // stack - 0x528
  let mut v80: [u8; 7]; // stack - 0x527
  let mut v81: u8; // stack - 0x520
  let mut v82: i32; // stack - 0x51f | w14
  let mut v83: u32; // stack - 0x51b
  let mut v84: [u8; 7]; // stack - 0x517
  let mut v85: *mut i64; // stack - 0x508 | x10 | x19
  let mut v86: i64; // d1 | stack - 0x1b8 | stack - 0x500
  let mut v87: *mut i64; // q1 | stack - 0x1b0 | stack - 0x4f8
  let mut v88: *mut i64; // stack - 0x420 | stack - 0x4f0 | x23 | x8 | x9
  let mut v89: *mut i64; // stack - 0x4e0 | x19 | x27 | x28
  let mut v90: i64; // d0 | stack - 0x480 | stack - 0x4d8 | x9
  let mut v91: u64; // q0 | stack - 0x478 | stack - 0x4d0 | x8
  let mut v92: u8; // stack - 0x4c8 | w11 | w9
  let mut v93: [u8; 7]; // stack - 0x4bf
  let mut v94: u8; // stack - 0x4b8
  let mut v95: i32; // stack - 0x4b7 | w15
  let mut v96: u32; // stack - 0x4b3 | w11
  let mut v97: [u8; 7]; // stack - 0x4af
  let mut v98: *mut i64; // q0 | stack - 0x1c0 | stack - 0x4a0 | x10 | x11 | x12
  let mut v99: i64; // d1 | stack - 0x1b8 | stack - 0x498
  let mut v100: *mut i64; // q1 | stack - 0x1b0 | stack - 0x490
  let mut v101: *mut i64; // stack - 0x1a8 | stack - 0x488 | x10 | x11 | x23 | x8 | x9
  let mut v102: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x478
  let mut v103: *mut i64; // d0 | d1 | q1 | stack - 0x130 | stack - 0x1a0 | stack - 0x468 | w8
  let mut v104: [u8; 8]; // q0 | stack - 0x450
  let mut v105: *mut i64; // stack - 0x448 | stack - 0xb0 | x8
  let mut v106: *mut i64; // stack - 0x140 | stack - 0x1a8 | stack - 0x420 | stack - 0x80 | x11 | x19 | x8 | x9
  let mut v107: i64; // stack - 0x250 | x11
  let mut v108: i64; // stack - 0x248 | x12
  let mut v109: *mut i64; // stack - 0x218 | x19 | x27
  let mut v110: *mut i64; // stack - 0x210 | x10
  let mut v111: *mut i64; // stack - 0x1f8 | x26
  let mut v112: [u8; 16]; // q1 | stack - 0x1e0 | stack - 0x470
  let mut v113: *mut i64; // stack - 0x1d0 | x22
  let mut v114: u32; // stack - 0x1c4
  let mut v115: i64; // d0 | d1 | stack - 0x1b8 | x22
  let mut v116: *mut i64; // d0 | q0 | q1 | stack - 0x1b0 | stack - 0x478
  let mut v117: u64; // d1 | stack - 0x1a0
  let mut v118: *mut i64; // q1 | stack - 0x198
  let mut v119: u64; // q0 | stack - 0x190 | stack - 0x458 | x8 | x9
  let mut v120: u64; // d0 | d1 | stack - 0x160 | stack - 0x188 | stack - 0xd0
  let mut v121: *mut i64; // stack - 0x180
  let mut v122: u64; // d0 | d1 | stack - 0x178 | stack - 0xc0
  let mut v123: u64; // q0 | q1 | stack - 0x170 | stack - 0xb8
  let mut v124: *mut i64; // stack - 0x168 | stack - 0xb0 | x8 | x9
  let mut v125: u64; // d0 | d1 | stack - 0x150 | stack - 0x178 | stack - 0xc0
  let mut v126: u64; // q0 | q1 | stack - 0x148 | stack - 0x170 | stack - 0xb8
  let mut v127: *mut i64; // stack - 0x140 | stack - 0x168 | stack - 0xb0 | x8 | x9
  let mut v128: *mut i64; // q0 | stack - 0x128 | stack - 0x1a8 | stack - 0x460
  let mut v129: u64; // d1 | stack - 0x120 | stack - 0x1a0 | stack - 0x458
  let mut v130: *mut i64; // q1 | stack - 0x118 | stack - 0x198 | stack - 0x450
  let mut v131: u64; // q0 | stack - 0x110 | stack - 0x190 | stack - 0x448 | stack - 0x458 | x8 | x9
  let mut v132: [u8; 16]; // q1 | stack - 0x470 | stack - 0xf0
  let mut v133: *mut i64; // stack - 0xe0
  let mut v134: *mut i64; // stack - 0x168 | stack - 0x448 | stack - 0xb0 | x8
  let mut v135: *mut i64; // d0 | q0 | stack - 0x130 | stack - 0x1b0 | stack - 0x478 | stack - 0x98
  let mut v136: *mut i64; // q0 | stack - 0x128 | stack - 0x1a8 | stack - 0x90
  let mut v137: u64; // d1 | stack - 0x120 | stack - 0x1a0 | stack - 0x88
  let mut v138: *mut i64; // q1 | stack - 0x118 | stack - 0x198 | stack - 0x80 | x8
  let mut v139: u64; // q0 | stack - 0x110 | stack - 0x190 | stack - 0x458 | stack - 0x78 | x8 | x9
  
  if a1 == core::ptr::null_mut__ {
    return;
  }
  v44 = a2 as u32;
  v45 = a3 as u32;
  v53 = a2;
  v28 = a1;
  while  {
    (((v44 | v45) & 1 == 0 && (*((a0 as i64 + 0x540) as *mut i64) != -1 && *((a0 as i64 + 0x6a0) as *mut i64) == 0)) && (*((a0 as i64 + 0x520) as *mut i64) == 0))
  } {
    v69 = *((a0 as i64 + 0x6b8) as *mut u64);
    v52 = *((a0 as i64 + 0x550) as *mut u64) - v69;
    if v69 <= *((a0 as i64 + 0x550) as *mut u64) && v52 != 0 {
      v59 = (*((a0 as i64 + 0x548) as *mut i64) + v69 * 0x10 + 8) as *mut u64;
      loop {
        v69 += 1;
        if *((a0 as i64 + 0x698) as *mut u64) < *v59 {
          v69 = v59[-1];
          if *((a0 as i64 + 0x698) as *mut u64) >= v69 {
            /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
          }
          /* kuna: unstructured goto to label_105c4f7ac */ panic!("kuna: unstructured goto to label_105c4f7ac");
        }
        *((a0 as i64 + 0x6b8) as *mut u64) = v69;
        v59 = &mut v59[2];
        v52 -= 1;
        if !(v52 != 0) {
          break;
        }
      }
    }
    v69 = 0xffffffffffffffff;
// label_105c4f7ac:
    if *((a0 as i64 + 0xe8) as *mut u32) == 0 {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v3 = (a0 as i64 + *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20 + 0xd0) as *mut u32;
    v47 = *(&mut v3[4] as *mut *mut i64);
    if ((*v47 != 1 || (v54 = *(&mut v3[6] as *mut u64), *(&mut v47[0x43] as *mut u32) <= v54)) || ((*v3 & 1 != 0 || (v67 = *(&mut v3[2] as *mut *mut i64), v67 != *((a0 as i64 + 0x698) as *mut *mut i64))))) {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    if *((a0 as i64 + 0x48) as *mut u32) == 0 {
      /* kuna: unstructured goto to label_105c50778 */ panic!("kuna: unstructured goto to label_105c50778");
    }
    v65 = &mut v47[v54 * 0xd + 0x44];
    v52 = (*((a0 as i64 + 0x48) as *mut u32) as u64) << 3;
    v56 = *((a0 as i64 + 0x40) as *mut *mut i64);
    v59 = (a0 as i64 + 0x50) as *mut u64;
    loop {
      v62 = *v56;
      v58 = &mut v59[1];
      v42 = *v59;
      v48 = *((v62 + 0x228) as *mut u32) as u64;
      if *((v62 + 0x10) as *mut u32) & 1 != 0 {
        break;
      }
      if v48 <= v42 {
        /* kuna: unstructured goto to label_105c50808 */ panic!("kuna: unstructured goto to label_105c50808");
      }
      v56 = (v62 + v42 * 8 + 0x230) as *mut i64;
      v52 -= 8;
      v59 = v58;
      if v52 == 0 {
        /* kuna: unstructured goto to label_105c50778 */ panic!("kuna: unstructured goto to label_105c50778");
      }
    }
    if v48 <= v42 {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v62 += v42 * 0x68;
    if ((*((v62 + 0x268) as *mut u8) != *(&mut v47[v54 * 0xd + 0x4b] as *mut u8) || (*((v62 + 0x248) as *mut i64) != v47[v54 * 0xd + 0x47])) || (*((v62 + 0x250) as *mut u8) != *(&mut v47[v54 * 0xd + 0x48] as *mut u8))) {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    if *((v62 + 0x250) as *mut u8) == b'\0' {
      if (*((v62 + 0x251) as *mut i64) == *((v47 as i64 + v54 * 0x68 + 0x241) as *mut i64) && *((v62 + 0x259) as *mut i64) == *((v47 as i64 + v54 * 0x68 + 0x249) as *mut i64)) && *((v62 + 0x261) as *mut i32) == *((v47 as i64 + v54 * 0x68 + 0x251) as *mut i32) {
        /* kuna: unstructured goto to label_105c50128 */ panic!("kuna: unstructured goto to label_105c50128");
      }
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    if *((v62 + 0x259) as *mut i64) != *((v47 as i64 + v54 * 0x68 + 0x249) as *mut i64) || *((v62 + 0x251) as *mut i64) != *((v47 as i64 + v54 * 0x68 + 0x241) as *mut i64) {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
// label_105c50128:
    if ((*((v62 + 0x240) as *mut i64) != v47[v54 * 0xd + 0x46] || (*((v62 + 0x230) as *mut i64) != *v65)) || ((*((v62 + 0x230) as *mut i64) == 0 && (*((v62 + 0x238) as *mut i64) != v47[v54 * 0xd + 0x45])))) {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v48 = *((v62 + 0x290) as *mut u64);
    v42 = *((v62 + 0x278) as *mut u64);
    if v48 <= 1 {
      v42 = v48;
    }
    v51 = v47[v54 * 0xd + 0x50];
    v5 = v47[v54 * 0xd + 0x4d];
    if v51 <= 1 {
      v5 = v51;
    }
    if v42 != v5 {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v56 = v47[v54 * 0xd + 0x4c] as *mut i64;
    if v51 <= 1 {
      v56 = &mut v47[v54 * 0xd + 0x4c];
    }
    v47 = *((v62 + 0x270) as *mut i64) as *mut i64;
    if v48 <= 1 {
      v47 = (v62 + 0x270) as *mut i64;
    }
    if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v47,v56,v42) == 0 || (*((a0 as i64 + 0x308) as *mut u32) == 0)) {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v52 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
    v47 = *((a0 as i64 + v52 + 0x300) as *mut *mut i64);
    if (*v47 != 1 || ((v54 = *((a0 as i64 + v52 + 0x308) as *mut u64), *(&mut v47[0x43] as *mut u32) <= v54 || (__RNvXs1A_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_8FragmentNtNtB8_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqB8_(&mut v47[v54 * 0xd + 0x44],v65) == 0)))) {
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v47 = *((a0 as i64 + 0x6a8) as *mut *mut i64);
    if a1 <= *((a0 as i64 + 0x6a8) as *mut *mut i64) {
      v47 = a1;
    }
    v53 = v67 as i64 + v47 as i64;
    if CARRY8(v67 as u64,v47 as u64) {
      v53 = 0xffffffffffffffff;
    }
    if v69 <= v53 {
      v53 = v69;
    }
    v52 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(*((a0 as i64 + 0x578) as *mut u64));
    if *((v52 + 0x10) as *mut u32) != 0 { // branch-flip
      v61 = 0;
      v69 = 0;
      v50 = (v52 + 0x18) as *mut u64;
      loop {
        v60 = &mut v50[2];
        v61 |= *v50 as u32;
        v69 += v50[1];
        v50 = v60;
        if !(v60 != &mut ((v52 + 0x18) as *mut u64)[*((v52 + 0x10) as *mut u32) as u64 * 2]) {
          break;
        }
      }
      if v53 <= v69 {
        v69 = v53;
      }
      if v61 & 1 == 0 {
        v53 = v69;
      }
    }
    else {
      v53 = 0;
    }
    v114 = (v53 >> 0x20) as u32;
    v24 = v53 as u32;
    v65 = *((a0 as i64 + 0x578) as *mut *mut i64);
    v29._0_16_ = __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB10_7storage16StorageAllocatorE14parent_trackerB10_(v65);
    v103._0_4_ = 0;
    v9._0_8_ = v65 as [u8; 8];
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB19_7storage16StorageAllocatorE12seek_forwardjEB19_(v29,&mut v24,0);
    if v103 as u32 == 0 {
// label_105c506ac:
      v53 = a2 & 0xffffffff;
      /* kuna: unstructured goto to label_105c4f3f4 */ panic!("kuna: unstructured goto to label_105c4f3f4");
    }
    v52 = (v103 as u32) as u64 * 0x20;
    v47 = *(&mut v9[v52] as *mut *mut i64);
    if ((*v47 != 1 || (v53 = *(&mut v9[v52 + 8] as *mut u64), *(&mut v47[0x43] as *mut u32) <= v53)) || (*(&mut v29[v52] as *mut u32) & 1 != 0)) {
      /* kuna: unstructured goto to label_105c506ac */ panic!("kuna: unstructured goto to label_105c506ac");
    }
    v52 = *(&mut v29[v52 + 8] as *mut i64);
    v61 = v103 as u32;
    if *((a0 as i64 + 0xe8) as *mut u32) <= (v103 as u32) {
      v61 = *((a0 as i64 + 0xe8) as *mut u32);
    }
    v62 = v61 as u64 + 1;
    v57 = 0x108;
    loop {
      v62 -= 1;
      if v62 == 0 {
        /* kuna: unstructured goto to label_105c506ac */ panic!("kuna: unstructured goto to label_105c506ac");
      }
      v58 = (a0 as i64 + v57) as *mut u64;
      v2 = v57 + 0x20;
      v59 = (&mut v27 as i64 + v57) as *mut u64;
      v57 = v2;
      if !(*v58 == *v59) {
        break;
      }
    }
    if *v59 <= *v58 {
      /* kuna: unstructured goto to label_105c506ac */ panic!("kuna: unstructured goto to label_105c506ac");
    }
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemB1b_(a0,&mut v47[v53 * 0xd + 0x46]);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE12seek_to_itemB18_(a0 as i64 + 0x2f0,&mut v47[v53 * 0xd + 0x46]);
    memcpy((a0 as i64 + 0xd0) as *mut (),v29,0x220);
    v62 = *((a0 as i64 + 0x698) as *mut i64);
    *((a0 as i64 + 0x698) as *mut i64) = v52;
    v52 -= v62;
    *((a0 as i64 + 0x6a8) as *mut i64) = *((a0 as i64 + 0x6a8) as *mut i64) - v52;
    a1 = (a1 as i64 - v52) as *mut i64;
    v53 = a2 & 0xffffffff;
// label_105c4f75c:
    v28 = a1;
    if a1 == core::ptr::null_mut__ {
      return;
    }
  }
// label_105c4f3f4:
  if *((a0 as i64 + 0x48) as *mut u32) == 0 {
// label_105c50778:
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
// label_105c50790:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v72);
// label_105c5079c:
    if v106 <= 1 {
      return;
    }
    v23 = v12._0_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
    v88 = v106;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(v88 as i64) << 5,8); // return-dupe
    return;
  }
  v52 = (*((a0 as i64 + 0x48) as *mut u32) as u64) << 3;
  v47 = *((a0 as i64 + 0x40) as *mut *mut i64);
  v59 = (a0 as i64 + 0x50) as *mut u64;
  loop {
    v62 = *v47;
    v58 = &mut v59[1];
    v42 = *v59;
    v48 = *((v62 + 0x228) as *mut u32) as u64;
    if *((v62 + 0x10) as *mut u32) & 1 != 0 {
      break;
    }
    if v48 <= v42 {
      /* kuna: unstructured goto to label_105c50808 */ panic!("kuna: unstructured goto to label_105c50808");
    }
    v47 = (v62 + v42 * 8 + 0x230) as *mut i64;
    v52 -= 8;
    v59 = v58;
    if v52 == 0 {
      /* kuna: unstructured goto to label_105c50778 */ panic!("kuna: unstructured goto to label_105c50778");
    }
  }
  if v42 < v48 {
    v62 += v42 * 0x68;
    v53 = *((v62 + 0x230) as *mut u64);
    v56 = *((v62 + 0x238) as *mut *mut i64);
    v47 = *((v62 + 0x278) as *mut *mut i64);
    v65 = *(((v62 + 0x270) as *mut i64) as *mut *mut i64);
    if *((v62 + 0x290) as *mut *mut i64) <= (0x1 as *mut i64) {
      v47 = *((v62 + 0x290) as *mut *mut i64);
      v65 = (v62 + 0x270) as *mut i64;
    }
    v67 = (v47 as i64 * 0x20) as *mut i64;
    if v47 <= 1 {
      memcpy(&mut v24,v65,v67 as u64);
      v49 = &mut v25;
      v66 = v65;
// label_105c4f56c:
      *v49 = v47;
      v76 = *(*((v62 + 0x240) as *mut [u8; 16]) as *mut *mut i64);
      v77 = *((v62 + 0x248) as *mut u64);
      v29._0_16_ = *((v62 + 0x240) as *mut [u8; 16]);
      v70 = *(*((v62 + 0x250) as *mut [u8; 16]) as *mut u64);
      v9._0_16_ = *((v62 + 0x250) as *mut [u8; 16]);
      v71 = *(*((v62 + 0x260) as *mut [u8; 16]) as *mut u64);
      v11._0_16_ = *((v62 + 0x260) as *mut [u8; 16]);
      v86 = v115;
      v87 = v116;
      v80 = ((*((v62 + 600) as *mut u64) as u64) >> 8) as [u8; 7];
      v79 = *((v62 + 600) as *mut u64) as u8;
      v32 = ((v70 as u64) >> 8) as [u8; 7];
      v78 = v70 as u8;
      v84 = ((*((v62 + 0x268) as *mut u64) as u64) >> 8) as [u8; 7];
      v83 = SUB164(v11._0_16_,5);
      v82 = ((v71 as u64) >> 8) as i32;
      v81 = v71 as u8;
      v27 = v53;
      v75 = v56;
      if *((a0 as i64 + 0x308) as *mut u32) == 0 {
// label_105c4f648:
        if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E20join_result_fragmentB7_(a0,&mut v27,v44,&mut v28,a3,0) & 1 != 0 {
// label_105c4f66c:
          if (0x2 as *mut i64) <= v88 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(v88 as i64) << 5,8);
          }
          v53 = a2 & 0xffffffff;
          v65 = v66;
          a1 = v28;
          /* kuna: unstructured goto to label_105c4f75c */ panic!("kuna: unstructured goto to label_105c4f75c");
        }
// label_105c507cc:
        if v88 <= 1 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(v88 as i64) << 5,8);
        return;
      }
      v52 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
      v47 = *((a0 as i64 + v52 + 0x300) as *mut *mut i64);
      if (*v47 != 1 || (v53 = *((a0 as i64 + v52 + 0x308) as *mut u64), *(&mut v47[0x43] as *mut u32) <= v53)) {
        /* kuna: unstructured goto to label_105c4f648 */ panic!("kuna: unstructured goto to label_105c4f648");
      }
      v69 = v47[v53 * 0xd + 0x44];
      v68 = v47[v53 * 0xd + 0x45] as *mut i64;
      v56 = v47[v53 * 0xd + 0x4d] as *mut i64;
      v55 = v47[v53 * 0xd + 0x4c] as *mut i64;
      if (v47[v53 * 0xd + 0x50] as *mut i64) <= (0x1 as *mut i64) {
        v56 = v47[v53 * 0xd + 0x50] as *mut i64;
        v55 = &mut v47[v53 * 0xd + 0x4c];
      }
      v66 = (v56 as i64 * 0x20) as *mut i64;
      if 2 <= v56 { // branch-flip
        if (v56 as u64) >> 0x3b != 0 || (0x7ffffffffffffff9 as *mut i64) <= v66 {
          /* kuna: unstructured goto to label_105c50790 */ panic!("kuna: unstructured goto to label_105c50790");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v66,8) as *mut ();
        if v72 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v72,v55,v66 as u64);
        v114 = ((v72 as u64) >> 0x20) as u32;
        v24 = v72 as u32;
        v49 = &mut v26;
        v25 = v56;
      }
      else {
        memcpy(&mut v24,v55,v66 as u64);
        v49 = &mut v25;
      }
      v67 = v76;
      *v49 = v56;
      v90 = *(*(&mut v47[v53 * 0xd + 0x46] as *mut [u8; 16]) as *mut i64);
      v91 = v47[v53 * 0xd + 0x47];
      v29._0_16_ = *(&mut v47[v53 * 0xd + 0x46] as *mut [u8; 16]);
      v9._0_16_ = *(&mut v47[v53 * 0xd + 0x48] as *mut [u8; 16]);
      v70 = *(*(&mut v47[v53 * 0xd + 0x4a] as *mut [u8; 16]) as *mut u64);
      v11._0_16_ = *(&mut v47[v53 * 0xd + 0x4a] as *mut [u8; 16]);
      v30 = CONCAT44(v114,v24) as *mut *mut *mut *mut *mut *mut *mut u64;
      v98 = v26;
      v99 = v115;
      v100 = v116;
      v101 = v25;
      v93 = ((v47[v53 * 0xd + 0x49] as u64) >> 8) as [u8; 7];
      v31 = SUB168(v9._0_16_,1);
      v92 = *(*(&mut v47[v53 * 0xd + 0x48] as *mut [u8; 16]) as *mut u64) as u8;
      v97 = ((v47[v53 * 0xd + 0x4b] as u64) >> 8) as [u8; 7];
      v96 = SUB164(v11._0_16_,5);
      v95 = ((v70 as u64) >> 8) as i32;
      v94 = v70 as u8;
      v96._3_1_ = v47[v53 * 0xd + 0x4b] as u8;
      v61 = v96._3_1_ as u32;
      v61 -= v83 >> 0x18;
      v65 = (v61 as u64) as *mut i64;
      v33 = v69;
      v89 = v68;
      if ((v61 != 0 || (v77 != v91)) || (v78 != v92)) {
// label_105c4fa7c:
        v46 = (v77 < v91) as u32;
        if v91 < v77 {
          v46 = 0xffffffff;
        }
        if v91 == v77 {
          v46 = v92 as u32 - v78 as u32;
          if v46 & 0xff == 0 {
            v53 = 0x10;
            if v92 == 0 {
              v53 = 0x14;
            }
            v41 = memcmp(&mut v31,&mut v32,v53);
            v46 = (0 < v41) as u32;
            if v41 <= -1 {
              v46 = 0xffffffff;
            }
          }
        }
        if v46 & 0xff != 0 {
          v61 = v46;
        }
        v53 = a2 & 0xffffffff;
        if 0x1 <= (v61 as u8) { // branch-flip
          if (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E22join_incoming_fragmentB7_(a0,&mut v33,v53,&mut v28,a3) & 1 != 0 || (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E20join_result_fragmentB7_(a0,&mut v27,v53,&mut v28,a3,0) != 0)) {
// label_105c4fb6c:
            if (0x2 as *mut i64) <= v101 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v101 as i64) << 5,8);
            }
            v67 = v68;
            a1 = v28;
            if v88 <= 1 {
              /* kuna: unstructured goto to label_105c4f75c */ panic!("kuna: unstructured goto to label_105c4f75c");
            }
            v43 = v23;
            v47 = v88;
            /* kuna: unstructured goto to label_105c4f74c */ panic!("kuna: unstructured goto to label_105c4f74c");
          }
        }
        else if (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E20join_result_fragmentB7_(a0,&mut v27,v53,&mut v28,a3,0) & 1 != 0 || (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E22join_incoming_fragmentB7_(a0,&mut v33,v53,&mut v28,a3) & 1 != 0)) {
          /* kuna: unstructured goto to label_105c4fb6c */ panic!("kuna: unstructured goto to label_105c4fb6c");
        }
// label_105c507b0:
        if (0x2 as *mut i64) <= v101 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v101 as i64) << 5,8);
        }
        /* kuna: unstructured goto to label_105c507cc */ panic!("kuna: unstructured goto to label_105c507cc");
      }
      if v78 & 1 != 0 { // branch-flip
        if CONCAT17(v81,v80) != CONCAT17(v94,v93) || CONCAT17(v79,v32) != v31 {
          /* kuna: unstructured goto to label_105c4fa7c */ panic!("kuna: unstructured goto to label_105c4fa7c");
        }
      }
      else if (CONCAT17(v79,v32) != v31 || CONCAT17(v81,v80) != CONCAT17(v94,v93)) || v82 != v95 {
        /* kuna: unstructured goto to label_105c4fa7c */ panic!("kuna: unstructured goto to label_105c4fa7c");
      }
      v52 = *((a0 as i64 + 0x6a0) as *mut i64);
      v47 = (v52 + v90) as *mut i64;
      v53 = v76 as i64 - v47 as i64;
      v1 = v47 <= v76 && v53 != 0;
      if v47 > v76 {
        v1 = 0xff;
      }
      if v1 != b'\0' {
        v66 = v65;
        if v1 != 0x1 { // branch-flip
          v52 = v47 as i64 - v76 as i64;
          if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E20join_result_fragmentB7_(a0,&mut v27,v44,&mut v28,a3,1,v52) & 1 == 0 {
            /* kuna: unstructured goto to label_105c507b0 */ panic!("kuna: unstructured goto to label_105c507b0");
          }
        }
        else {
          v47 = v68;
          if v69 as i32 != 0 {
            v47 = 0xffffffffffffffff as *mut i64;
          }
          v69 = v47 as i64 - v52;
          if v53 <= ((v47 as i64 - v52) as u64) {
            v69 = v53;
          }
          v56 = v26;
          if v25 <= (0x1 as *mut i64) {
            v56 = v25;
          }
          if v56 == core::ptr::null_mut__ {
            v62 = 0;
            if v69 <= *((a0 as i64 + 0x6a8) as *mut u64) {
              v62 = *((a0 as i64 + 0x6a8) as *mut u64) - v69;
            }
            *((a0 as i64 + 0x6a8) as *mut i64) = v62;
          }
          *((a0 as i64 + 0x6a0) as *mut *mut i64) = (v69 + v52) as *mut i64;
          if v47 <= ((v69 + v52) as *mut i64) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
            *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          }
        }
// label_105c50604:
        if (0x2 as *mut i64) <= v101 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v101 as i64) << 5,8);
        }
        /* kuna: unstructured goto to label_105c4f66c */ panic!("kuna: unstructured goto to label_105c4f66c");
      }
      __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E26target_fragment_for_resultB7_(&mut v34,a0);
      v66 = v111;
      v47 = v109;
      if v69 != 0 {
        v55 = v88;
        v56 = v85;
        if v27 == 0 {
          /* kuna: unstructured goto to label_105c4fc34 */ panic!("kuna: unstructured goto to label_105c4fc34");
        }
        if a2 & 1 != 0 { // branch-flip
          v47 = v98;
          v7 = v30;
          if v101 <= (0x1 as *mut i64) {
            v47 = v101;
            v7 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          v18._8_8_ = 0;
          v18._0_8_ = v11._8_8_;
          v11._0_16_ = v18._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v29,v7,&mut v7[v47 as i64 * 4]);
          v113 = v11._0_8_ as *mut i64;
          v56 = v85;
          v55 = v88;
        }
        else {
          v47 = v85;
          v43 = v23;
          if v88 <= (0x1 as *mut i64) {
            v47 = v88;
            v43 = &mut v23 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          v19._8_8_ = 0;
          v19._0_8_ = v11._8_8_;
          v11._0_16_ = v19._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v29,v43,&mut v43[v47 as i64 * 4]);
          v113 = v11._0_8_ as *mut i64;
        }
        v47 = v113;
        if v55 <= (0x1 as *mut i64) {
          v56 = v55;
        }
        v35._8_8_ = SUB168(v29._0_16_,8);
        if v113 <= (0x1 as *mut i64) {
          v35._8_8_ = v113;
        }
        v40 = v56 != v35._8_8_;
        v35._0_16_ = v29._0_16_;
        v112._0_16_ = v9._0_16_;
        if v40 { // branch-flip
// label_105c4ff18:
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinNtNtB1c_7storage16StorageAllocatorB2x_B3V_E20join_shared_fragment0EB1c_(a0,1,v35);
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextB1b_(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v52 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v47 = *((a0 as i64 + v52 + 0xe0) as *mut *mut i64);
            if (*v47 == 1 && (*((a0 as i64 + v52 + 0xe8) as *mut u64) < (*(&mut v47[0x43] as *mut u32) as u64))) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
            }
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          v28 = core::ptr::null_mut__;
        }
        else {
          v35._0_8_ = SUB168(v29._0_16_,0);
          v65 = v35._0_8_ as *mut i64;
          v66 = v35._0_8_ as *mut i64;
          if v113 <= (0x1 as *mut i64) {
            v66 = v35 as *mut i64;
          }
          v43 = v23;
          if v55 <= (0x1 as *mut i64) {
            v43 = &mut v23 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v43,v66,v56) & 1 == 0 {
            /* kuna: unstructured goto to label_105c4ff18 */ panic!("kuna: unstructured goto to label_105c4ff18");
          }
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextB1b_(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v52 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v56 = *((a0 as i64 + v52 + 0xe0) as *mut *mut i64);
            if (*v56 == 1 && (*((a0 as i64 + v52 + 0xe8) as *mut u64) < (*(&mut v56[0x43] as *mut u32) as u64))) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
            }
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          v28 = core::ptr::null_mut__;
          if (0x2 as *mut i64) <= v47 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,(v47 as i64) << 5,8);
          }
        }
// label_105c500cc:
        v66 = v65;
        if (v34 != 2 && (v66 = v111, (0x2 as *mut i64) <= v111)) {
          v47 = v109;
// label_105c505f4:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,(v66 as i64) << 5,8);
        }
        /* kuna: unstructured goto to label_105c50604 */ panic!("kuna: unstructured goto to label_105c50604");
      }
// label_105c4fc34:
      v56 = v75;
      if v27 as i32 != 0 {
        v56 = 0xffffffffffffffff as *mut i64;
      }
      if v69 as i32 != 0 {
        v68 = 0xffffffffffffffff as *mut i64;
      }
      v55 = (v68 as i64 - *((a0 as i64 + 0x6a0) as *mut i64)) as *mut i64;
      if v56 <= v55 {
        v55 = v56;
      }
      if v34 == 2 {
        v47 = v98; // branch-flip
        if a2 & 1 != 0 {
          v66 = v98;
          if v101 <= (0x1 as *mut i64) {
            v66 = v101;
          }
          if v66 == core::ptr::null_mut__ {
            v66 = a1;
            if v55 <= a1 {
              v66 = v55;
            }
            v28 = (a1 as i64 - v66 as i64) as *mut i64;
            v55 = v66;
            if v101 <= (0x1 as *mut i64) {
              v47 = v101;
            }
            /* kuna: unstructured goto to label_105c4ff88 */ panic!("kuna: unstructured goto to label_105c4ff88");
          }
          if v101 <= (0x1 as *mut i64) {
            v47 = v101;
          }
          if v47 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105c4ff8c */ panic!("kuna: unstructured goto to label_105c4ff8c");
          }
// label_105c4fc90:
          if v55 != v56 {
            /* kuna: unstructured goto to label_105c4ffa4 */ panic!("kuna: unstructured goto to label_105c4ffa4");
          }
// label_105c4fc98:
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextB1b_(a0);
        }
        else {
          if v101 <= (0x1 as *mut i64) {
            v47 = v101;
          }
// label_105c4ff88:
          if v47 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105c4fc90 */ panic!("kuna: unstructured goto to label_105c4fc90");
          }
// label_105c4ff8c:
          v52 = 0;
          if v55 <= *((a0 as i64 + 0x6a8) as *mut *mut i64) {
            v52 = *((a0 as i64 + 0x6a8) as *mut *mut i64) as i64 - v55 as i64;
          }
          *((a0 as i64 + 0x6a8) as *mut i64) = v52;
          if v55 == v56 {
            /* kuna: unstructured goto to label_105c4fc98 */ panic!("kuna: unstructured goto to label_105c4fc98");
          }
// label_105c4ffa4:
          v8[8] = v78;
          v8._0_8_ = v77;
          v8._9_7_ = v32;
          v10._1_7_ = v80;
          v10[0] = v79;
          v10[8] = v81;
          v10._9_4_ = v82;
          v10._13_3_ = v83 as [u8; 3];
          v134 = CONCAT71(v84,v83._3_1_) as *mut i64;
          v47 = v85;
          v43 = v23;
          if v88 <= (0x1 as *mut i64) {
            v47 = v88;
            v43 = &mut v23 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          v138 = core::ptr::null_mut__;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v36,v43,&mut v43[v47 as i64 * 4]);
          v114 = (((v55 as i64 + v67 as i64) as u64) >> 0x20) as u32;
          v24 = (v55 as i64 + v67 as i64) as u32;
          v37 = v55;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0EB1c_(a0,1,&mut v24,&mut v37);
          v21._8_8_ = 0;
          v21._0_8_ = v55 as u64;
          v29._0_16_ = v21._0_16_ << 0x40;
          v103 = v8._0_8_ as *mut i64;
          v9._0_8_ = v67 as [u8; 8];
          v11._8_8_ = v10._0_8_;
          v11._0_8_ = v8._8_8_;
          v105 = v134;
          v104._0_8_ = v10._8_8_ as [u8; 8];
          v12._8_8_ = v135 as u64;
          v12._0_8_ = v36 as u64;
          v13._8_8_ = v137;
          v13._0_8_ = v136 as u64;
          v106 = v138;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_EB1c_(a0,v29,1);
          v52 = *((a0 as i64 + 0x538) as *mut i64);
          if v52 == *((a0 as i64 + 0x528) as *mut i64) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(a0 as i64 + 0x528);
          }
          v50 = (*((a0 as i64 + 0x530) as *mut i64) + v52 * 0x30) as *mut u64;
          *v50 = CONCAT44(v114,v24);
          v50[1] = v26 as u64;
          v50[2] = v115;
          v50[3] = v116 as u64;
          v14._8_8_ = v117;
          v14._0_8_ = v25 as u64;
          *(&mut v50[4] as *mut [u8; 16]) = v14._0_16_;
          *((a0 as i64 + 0x538) as *mut i64) = v52 + 1;
        }
        v55 = (*((a0 as i64 + 0x6a0) as *mut i64) + v55 as i64) as *mut i64;
        *((a0 as i64 + 0x6a0) as *mut *mut i64) = v55;
        if v68 <= v55 {
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
        }
        /* kuna: unstructured goto to label_105c500cc */ panic!("kuna: unstructured goto to label_105c500cc");
      }
      v4 = ((v107 - v67 as i64) + v108) as *mut i64;
      if v55 <= v4 {
        v4 = v55;
      }
      if v34 & 1 == 0 {
        v55 = v4;
      }
      if a2 & 1 != 0 { // branch-flip
        v4 = v98;
        if v101 <= (0x1 as *mut i64) {
          v4 = v101;
        }
        v59 = &mut v33;
      }
      else {
        v4 = v110;
        if v111 <= (0x1 as *mut i64) {
          v4 = v111;
        }
        v59 = &mut v27;
      }
      v64 = v55;
      if v4 == core::ptr::null_mut__ {
        v64 = a1;
        if v55 <= a1 {
          v64 = v55;
        }
        v28 = (a1 as i64 - v64 as i64) as *mut i64;
      }
      v55 = v110;
      if v111 <= (0x1 as *mut i64) {
        v55 = v111;
      }
      if v55 == core::ptr::null_mut__ {
        *((a0 as i64 + 0x698) as *mut i64) = *((a0 as i64 + 0x698) as *mut i64) + v64 as i64;
        v55 = v98;
        if v101 <= (0x1 as *mut i64) {
          v55 = v101;
        }
        if v55 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105c4fd20 */ panic!("kuna: unstructured goto to label_105c4fd20");
        }
// label_105c50284:
        v52 = 0;
        if v64 <= *((a0 as i64 + 0x6a8) as *mut *mut i64) {
          v52 = *((a0 as i64 + 0x6a8) as *mut *mut i64) as i64 - v64 as i64;
        }
        *((a0 as i64 + 0x6a8) as *mut i64) = v52;
        if v56 > v64 {
          /* kuna: unstructured goto to label_105c4fd30 */ panic!("kuna: unstructured goto to label_105c4fd30");
        }
// label_105c502a4:
        v67 = (v64 as i64 + v67 as i64) as *mut i64;
        v53 = v59[9];
        v58 = v59[8] as *mut u64;
        if v59[0xc] <= 1 {
          v53 = v59[0xc];
          v58 = &mut v59[8];
        }
        v20._8_8_ = 0;
        v20._0_8_ = v11._8_8_;
        v11._0_16_ = v20._0_16_ << 0x40;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v29,v58,&mut v58[v53 * 4]);
        v70 = v11._0_8_;
        v133 = v11._0_8_ as *mut i64;
        v38._0_16_ = v29._0_16_;
        v19._0_16_ = v38._0_16_;
        v132._0_16_ = v9._0_16_;
        v38._8_8_ = SUB168(v29._0_16_,8);
        v56 = v38._8_8_;
        if (v11._0_8_ as u64) <= (0x1 as *mut i64) {
          v56 = v11._0_8_ as *mut i64;
        }
        v38._0_8_ = SUB168(v29._0_16_,0);
        v71 = v38._0_8_;
        if (v45 != 0 && (v56 == core::ptr::null_mut__)) {
          v52 = 8;
          v6 = v38._0_8_ as *mut [u8; 16];
          if (v11._0_8_ as u64) <= (0x1 as *mut i64) {
            v52 = 0x20;
            v6 = &mut v38;
          }
          v18._0_16_ = *((a0 as i64 + 0x568) as *mut [u8; 16]);
          *v6 = *((a0 as i64 + 0x558) as *mut [u8; 16]);
          v6[1] = v18._0_16_;
          *(&mut v38[v52] as *mut u64) = 1;
        }
        v56 = v85;
        if v88 <= (0x1 as *mut i64) {
          v56 = v88;
        }
        if (v11._0_8_ as u64) <= (0x1 as *mut i64) {
          v38._8_8_ = v11._0_8_ as *mut i64;
        }
        if v56 != v38._8_8_ { // branch-flip
// label_105c50404:
          v38._0_16_ = v19._0_16_;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinNtNtB1c_7storage16StorageAllocatorB2x_B3V_E20join_shared_fragment0EB1c_(a0,1,v38);
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextB1b_(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v52 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v56 = *((a0 as i64 + v52 + 0xe0) as *mut *mut i64);
            if *v56 == 1 {
              v53 = *((a0 as i64 + v52 + 0xe8) as *mut u64);
              if ((v53 < *(&mut v56[0x43] as *mut u32) && (*(&mut v56[v53 * 0xd + 0x44] as *mut u32) & 1 == 0)) && (((v56[v53 * 0xd + 0x46] + v56[v53 * 0xd + 0x45]) as *mut i64) <= v67)) {
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
              }
            }
          }
        }
        else {
          v6 = v38._0_8_ as *mut [u8; 16];
          if (v11._0_8_ as u64) <= (0x1 as *mut i64) {
            v6 = &mut v38;
          }
          v43 = v23;
          if v88 <= (0x1 as *mut i64) {
            v43 = &mut v23 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          v38._0_16_ = v19._0_16_;
          v53 = __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v43,v6,v56);
          v19._0_16_ = v38._0_16_;
          if v53 & 1 == 0 {
            /* kuna: unstructured goto to label_105c50404 */ panic!("kuna: unstructured goto to label_105c50404");
          }
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextB1b_(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v52 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v56 = *((a0 as i64 + v52 + 0xe0) as *mut *mut i64);
            if (((*v56 == 1 && (v53 = *((a0 as i64 + v52 + 0xe8) as *mut u64), v53 < *(&mut v56[0x43] as *mut u32))) && (*(&mut v56[v53 * 0xd + 0x44] as *mut u32) & 1 == 0)) && (((v56[v53 * 0xd + 0x46] + v56[v53 * 0xd + 0x45]) as *mut i64) <= v67)) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
            }
          }
          if (0x2 as *mut i64) <= (v70 as u64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v70 << 5,8);
          }
        }
// label_105c505cc:
        v64 = (*((a0 as i64 + 0x6a0) as *mut i64) + v64 as i64) as *mut i64;
        *((a0 as i64 + 0x6a0) as *mut *mut i64) = v64;
        if v68 <= v64 {
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
        }
        if v66 < (0x2 as *mut i64) {
          /* kuna: unstructured goto to label_105c50604 */ panic!("kuna: unstructured goto to label_105c50604");
        }
        /* kuna: unstructured goto to label_105c505f4 */ panic!("kuna: unstructured goto to label_105c505f4");
      }
      v55 = v98;
      if v101 <= (0x1 as *mut i64) {
        v55 = v101;
      }
      if v55 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105c50284 */ panic!("kuna: unstructured goto to label_105c50284");
      }
// label_105c4fd20:
      if v64 >= v56 {
        /* kuna: unstructured goto to label_105c502a4 */ panic!("kuna: unstructured goto to label_105c502a4");
      }
// label_105c4fd30:
      v69 = v64 as i64 + v67 as i64;
      v9._1_7_ = v32;
      v9[0] = v78;
      v9[8] = v79;
      v9._9_7_ = v80;
      v102 = v77 as *mut i64;
      v29._0_8_ = v76 as [u8; 8];
      v11._1_4_ = v82;
      v11[0] = v81;
      v11._5_4_ = v83;
      v11._9_7_ = v84;
      v53 = v59[9];
      v58 = v59[8] as *mut u64;
      if v59[0xc] <= 1 {
        v53 = v59[0xc];
        v58 = &mut v59[8];
      }
      v134 = core::ptr::null_mut__;
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v8,v58,&mut v58[v53 * 4]);
      v115 = v29._0_8_ as i64;
      v116 = v102;
      v25 = v9._0_8_ as *mut i64;
      v117 = v103 as u64;
      v120 = v8._0_8_;
      v121 = v8._8_8_ as *mut i64;
      v122 = v10._0_8_;
      v123 = v10._8_8_;
      v114 = 0;
      v24 = 0;
      v124 = v134;
      v118 = v11._0_8_ as *mut i64;
      v119 = v11._8_8_;
      v56 = v8._8_8_ as *mut i64;
      if v134 <= (0x1 as *mut i64) {
        v56 = v134;
      }
      v26 = v64;
      if (v45 == 0 || (v56 != core::ptr::null_mut__)) {
        v37 = v102;
        v128 = v9._0_8_ as *mut i64;
        v129 = v103 as u64;
        v130 = v11._0_8_ as *mut i64;
        v131 = v11._8_8_;
        v15._0_16_ = v8._0_16_;
        v125 = v10._0_8_;
        v126 = v10._8_8_;
        v127 = v134;
        v56 = v64;
        v63 = v29._0_8_;
// label_105c504b0:
        v136 = v128;
        v135 = v37;
        v138 = v130;
        v137 = v129;
        v139 = v131;
        v36 = (v56 as i64 + v63 as i64) as *mut u8;
        v39 = v56;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0EB1c_(a0,1,&mut v36,&mut v39);
        v22._8_8_ = 0;
        v22._0_8_ = v56 as u64;
        v29._0_16_ = v22._0_16_ << 0x40;
        v103 = v37;
        v9._0_8_ = v63;
        v11._8_8_ = v129;
        v11._0_8_ = v128 as u64;
        v105 = v131 as *mut i64;
        v104._0_8_ = v130 as [u8; 8];
        v13._8_8_ = v126;
        v13._0_8_ = v125;
        v12._0_16_ = v15._0_16_;
        v106 = v127;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_EB1c_(a0,v29,1);
        v52 = *((a0 as i64 + 0x538) as *mut i64);
        if v52 == *((a0 as i64 + 0x528) as *mut i64) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(a0 as i64 + 0x528);
        }
        v56 = (*((a0 as i64 + 0x530) as *mut i64) + v52 * 0x30) as *mut i64;
        v16._8_8_ = v137;
        v16._0_8_ = v136 as u64;
        *v56 = v36 as i64;
        v56[1] = v135 as i64;
        *(&mut v56[2] as *mut [u8; 16]) = v16._0_16_;
        v17._8_8_ = v139;
        v17._0_8_ = v138 as u64;
        *(&mut v56[4] as *mut [u8; 16]) = v17._0_16_;
        *((a0 as i64 + 0x538) as *mut i64) = v52 + 1;
        v67 = v47;
        if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
          v52 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
          v56 = *((a0 as i64 + v52 + 0xe0) as *mut *mut i64);
          if (((*v56 == 1 && (v53 = *((a0 as i64 + v52 + 0xe8) as *mut u64), v53 < *(&mut v56[0x43] as *mut u32))) && (*(&mut v56[v53 * 0xd + 0x44] as *mut u32) & 1 == 0)) && (((v56[v53 * 0xd + 0x46] + v56[v53 * 0xd + 0x45]) as u64) <= v69)) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
          }
        }
        /* kuna: unstructured goto to label_105c505cc */ panic!("kuna: unstructured goto to label_105c505cc");
      }
      v29._0_16_ = *((a0 as i64 + 0x558) as *mut [u8; 16]);
      v9._0_16_ = *((a0 as i64 + 0x568) as *mut [u8; 16]);
      __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteB7_(&mut v24,v29);
      v37 = v116;
      v128 = v25;
      v129 = v117;
      v130 = v118;
      v131 = v119;
      v15._8_8_ = v121 as u64;
      v15._0_8_ = v120;
      v125 = v122;
      v126 = v123;
      v127 = v124;
      v56 = v26;
      v63 = v115 as [u8; 8];
      if v24 & 1 == 0 {
        /* kuna: unstructured goto to label_105c504b0 */ panic!("kuna: unstructured goto to label_105c504b0");
      }
      /* kuna: unstructured goto to label_105c50838 */ panic!("kuna: unstructured goto to label_105c50838");
    }
    if (v47 as u64) >> 0x3b != 0 || (0x7ffffffffffffff8 as *mut i64) < v67 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v74);
      /* kuna: unstructured goto to label_105c5076c */ panic!("kuna: unstructured goto to label_105c5076c");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v67,8) as *mut i64;
    if v66 != core::ptr::null_mut__ {
      memcpy(v66,v65,v67 as u64);
      v74 = v66;
      v114 = ((v66 as u64) >> 0x20) as u32;
      v24 = v66 as u32;
      v49 = &mut v26;
      v25 = v47;
      /* kuna: unstructured goto to label_105c4f56c */ panic!("kuna: unstructured goto to label_105c4f56c");
    }
    /* kuna: unstructured goto to label_105c50818 */ panic!("kuna: unstructured goto to label_105c50818");
  }
  if *((a0 as i64 + 0x308) as *mut u32) == 0 {
    return;
  }
  v52 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
  v47 = *((a0 as i64 + v52 + 0x300) as *mut *mut i64);
  if *v47 != 1 {
    return;
  }
  v69 = *((a0 as i64 + v52 + 0x308) as *mut u64);
  if *(&mut v47[0x43] as *mut u32) <= v69 {
    return;
  }
  v19._0_16_ = *(&mut v47[v69 * 0xd + 0x44] as *mut [u8; 16]);
  v56 = v47[v69 * 0xd + 0x4d] as *mut i64;
  v68 = v47[v69 * 0xd + 0x4c] as *mut i64;
  if (v47[v69 * 0xd + 0x50] as *mut i64) <= (0x1 as *mut i64) {
    v56 = v47[v69 * 0xd + 0x50] as *mut i64;
    v68 = &mut v47[v69 * 0xd + 0x4c];
  }
  v66 = (v56 as i64 * 0x20) as *mut i64;
  if v56 <= (0x1 as *mut i64) {
    memcpy(&mut v24,v68,v66 as u64);
    v49 = &mut v25;
    v65 = v66;
    v68 = v67;
// label_105c4f6e0:
    *v49 = v56;
    v9._0_16_ = *(&mut v47[v69 * 0xd + 0x46] as *mut [u8; 16]);
    v11._0_16_ = *(&mut v47[v69 * 0xd + 0x48] as *mut [u8; 16]);
    v104._0_16_ = *(&mut v47[v69 * 0xd + 0x4a] as *mut [u8; 16]);
    v12._4_4_ = v114;
    v12._0_4_ = v24;
    v12._8_8_ = v26 as u64;
    v13._8_8_ = v116 as u64;
    v13._0_8_ = v115;
    v106 = v25;
    v29._0_16_ = v19._0_16_;
    if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_E22join_incoming_fragmentB7_(a0,v29,v53,&mut v28,a3) & 1 != 0 {
      v67 = v68;
      a1 = v28;
      if (0x2 as *mut i64) <= v106 {
        v43 = v12._0_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
        v47 = v106;
// label_105c4f74c:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,(v47 as i64) << 5,8);
        v67 = v68;
        a1 = v28;
      }
      /* kuna: unstructured goto to label_105c4f75c */ panic!("kuna: unstructured goto to label_105c4f75c");
    }
    /* kuna: unstructured goto to label_105c5079c */ panic!("kuna: unstructured goto to label_105c5079c");
  }
  if (v56 as u64) >> 0x3b != 0 || (0x7ffffffffffffff8 as *mut i64) < v66 {
// label_105c5076c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v73);
    /* kuna: unstructured goto to label_105c50778 */ panic!("kuna: unstructured goto to label_105c50778");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v66,8) as *mut i64;
  if v65 != core::ptr::null_mut__ {
    memcpy(v65,v68,v66 as u64);
    v73 = v65;
    v114 = ((v65 as u64) >> 0x20) as u32;
    v24 = v65 as u32;
    v49 = &mut v26;
    v25 = v56;
    /* kuna: unstructured goto to label_105c4f6e0 */ panic!("kuna: unstructured goto to label_105c4f6e0");
  }
// label_105c50828:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66);
// label_105c50838:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_split_prefixes_are_boundedassertion_failed__new_cap____lenassertion_failed__index___lenindex_exceeds_lengthfile_tree_should_have_a_root_directorycreated_entry_path_has_no_parentnon_root_entry_path_has_no_parentnon_root_entry_path_has_no_basenamerelocated_child_inode_not_foundrelocated_child_is_not_located_under_its_parentcoalesced_inodes_must_both_be_directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x1a,0x109931420);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66);
// label_105c50808:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v42,v48,0x1099301d0);
// label_105c50818:
  v66 = v65;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v67);
  /* kuna: unstructured goto to label_105c50828 */ panic!("kuna: unstructured goto to label_105c50828");
}