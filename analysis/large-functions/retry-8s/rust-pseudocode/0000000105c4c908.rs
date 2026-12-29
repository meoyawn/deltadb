// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105c4c908; symbol: __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E5mergeB7_

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E5mergeB7_(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64) // return-dupe
{
  let mut v1: u8; // w11
  let mut v2: i64; // x9
  let mut v3: *mut u8; // x1 | x9
  let mut v4: u64; // x10 | x11
  let mut v5: *mut i64; // x1 | x10 | x11 | x12 | x8
  let mut v6: *mut u32; // x0 | x10 | x8 | x9
  let mut v7: *mut [u8; 16]; // x1 | x11 | x8
  let mut v8: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4a8 | x9
  let mut v9: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x180 | stack - 0x460 | stack - 0x468 | stack - 0x478 | stack - 0x52f | stack - 0x530 | stack - 0x538 | stack - 0xc8 | stack - 0xd0 | x9
  let mut v10: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x130 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x468 | stack - 0x470 | stack - 0x480 | stack - 0x4c8 | stack - 0x527 | stack - 0x528 | stack - 0x52f | stack - 0x530 | stack - 0x540 | stack - 0xd0 | w8 | x23 | x27 | x28
  let mut v11: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x450 | stack - 0x458 | stack - 0x51b | stack - 0x51f | stack - 0x520 | stack - 0x527 | stack - 0x528 | stack - 0xb8 | stack - 0xc0
  let mut v12: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0x128 | stack - 0x190 | stack - 0x198 | stack - 0x458 | stack - 0x460 | stack - 0x4b8 | stack - 0x517 | stack - 0x51b | stack - 0x51f | stack - 0x520 | stack - 0xc0 | stack - 0xc8 | stack - 0xe0 | x23 | x8
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x160 | stack - 0x1c0 | stack - 0x1c4 | stack - 0x1c8 | stack - 0x440 | stack - 0x98 | stack - 0xa0 | x0
  let mut v14: [u8; 16]; // q1 | q2 | stack - 0x148 | stack - 0x150 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x430 | stack - 0x88 | stack - 0x90
  let mut v15: [u8; 16]; // q0 | q1 | stack - 0x1a0 | stack - 0x1a8
  let mut v16: [u8; 16]; // q0 | stack - 0x160 | stack - 0x180 | stack - 0x188 | stack - 0xd0
  let mut v17: [u8; 16]; // q1 | stack - 0x88 | stack - 0x90
  let mut v18: [u8; 16]; // q0 | stack - 0x78 | stack - 0x80
  let mut v19: [u8; 16]; // stack - 0x458
  let mut v20: [u8; 16]; // stack - 0x458
  let mut v21: [u8; 16]; // stack - 0x458
  let mut v22: [u8; 16]; // q0 | stack - 0x100 | stack - 0x130 | stack - 0x478 | stack - 0x480 | stack - 0x548 | stack - 0x558 | x1 | x23 | x26 | x8 | x9
  let mut v23: [u8; 16]; // stack - 0x1c0 | stack - 0x478 | stack - 0x548 | stack - 0x558 | stack - 0xa8 | x1 | x11 | x19 | x23 | x26 | x28 | x8 | x9
  let mut v24: u64; // stack - 0x100 | stack - 0x598 | x10 | x8
  let mut v25: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x510 | x0 | x8 | x9
  let mut v26: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4a8 | x9
  let mut v27: u32; // stack - 0x1c8 | w8
  let mut v28: u64; // d1 | q0 | stack - 0x1a8 | stack - 0x470 | x10 | x11 | x19 | x25 | x8 | x9
  let mut v29: u64; // q0 | stack - 0x1c0 | stack - 0x548 | stack - 0x558 | x1 | x11 | x19 | x23 | x26 | x28 | x8 | x9
  let mut v30: [u64; 4]; // d0 | q0 | stack - 0x470 | stack - 0x478 | stack - 0x480 | stack - 0x538 | stack - 0x540 | stack - 0x548 | stack - 0x550 | x23 | x24 | x28 | x8 | x9
  let mut v31: u64; // stack - 0x558 | x1 | x11 | x26
  let mut v32: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1f0 | stack - 0x478 | stack - 0x480 | stack - 0x538 | stack - 0x540 | x1:x0 | x23
  let mut v33: i64; // stack - 0x4c7 | x11 | x12
  let mut v34: [u8; 7]; // stack - 0x52f
  let mut v35: u64; // stack - 0x4e8 | x19 | x23
  let mut v36: u64; // stack - 0x258 | x8 | x9
  let mut v37: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x1f0 | stack - 0x460 | stack - 0x480 | x23 | x26 | x8
  let mut v38: i64; // d0 | stack - 0xa0 | x8
  let mut v39: u64; // d0 | q0 | stack - 0x130 | stack - 0x1b0 | stack - 0x468 | stack - 0x478 | stack - 0x548 | stack - 0x558 | x1 | x23 | x26 | x8 | x9
  let mut v40: [u8; 16]; // q0 | stack - 0x100 | stack - 0x460 | stack - 0x480 | stack - 0x598 | stack - 0xe0 | stack - 0xf8 | x10 | x23 | x8
  let mut v41: u64; // stack - 0x1c0 | stack - 0x478 | stack - 0x548 | stack - 0x558 | stack - 0xa8 | x1 | x11 | x19 | x23 | x26 | x28 | x8 | x9
  let mut v42: bool; // tmpzr | zr
  let mut v43: i32; // w0 | w8
  let mut v44: *mut u32; // stack - 0x1f8 | stack - 0x210 | stack - 0x488 | stack - 0x4a0 | x0 | x10 | x11 | x12 | x27 | x8 | x9
  let mut v45: i64; // stack - 0x1c8 | x0 | x11 | x8
  let mut v46: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x510 | x0 | x8 | x9
  let mut v47: u64; // stack - 0x130 | stack - 0x1a8 | stack - 0x420 | stack - 0x478 | stack - 0x4f0 | stack - 0x548 | stack - 0x550 | stack - 0x558 | x1 | x10 | x11 | x19 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v48: u64; // x1
  let mut v49: u32; // stack - 0x560 | w10 | w2 | w20 | w8 | w9
  let mut v50: u32; // w25 | w3
  let mut v51: u32; // w8
  let mut v52: *mut i64; // x10 | x19 | x8 | x9
  let mut v53: u64; // stack - 0x470 | stack - 0x540 | x28 | x8
  let mut v54: *mut u64; // x11 | x23 | x24 | x8 | x9
  let mut v55: *mut u64; // x10 | x8
  let mut v56: u64; // x8
  let mut v57: u64; // q0 | q1 | stack - 0x158 | stack - 0x168 | stack - 0x180 | stack - 0x1a8 | stack - 0x1c0 | stack - 0x460 | stack - 0x478 | stack - 0x4e0 | stack - 0x4f0 | stack - 0x508 | stack - 0x548 | stack - 0x558 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | stack - 0xe0 | stack - 0xf8 | x0 | x1 | x10 | x11 | x19 | x2 | x20 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v58: u64; // x9
  let mut v59: i64; // x9
  let mut v60: u64; // x10
  let mut v61: *mut u64; // x10
  let mut v62: u32; // stack - 0x468 | w11 | w27 | w8 | w9
  let mut v63: i64; // d0 | stack - 0x1b8 | stack - 0x470 | stack - 0x480 | x0 | x10 | x19 | x23 | x6 | x8 | x9
  let mut v64: u64; // stack - 0x1c0 | stack - 0x4e8 | stack - 0x548 | stack - 0x558 | x1 | x10 | x11 | x19 | x2 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v65: *mut u64; // x23 | x24 | x8 | x9
  let mut v66: *mut u32; // stack - 0x1f8 | stack - 0x488 | stack - 0x4a0 | stack - 0x580 | x0 | x10 | x11 | x27 | x8 | x9
  let mut v67: u64; // d0 | stack - 0x1f0 | stack - 0x218 | stack - 0x460 | stack - 0x470 | x26 | x27
  let mut v68: u64; // stack - 0x1a8 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x460 | stack - 0x4e0 | stack - 0x4f0 | stack - 0x508 | x10 | x11 | x19 | x23 | x24 | x28 | x8 | x9
  let mut v69: u64; // d0 | stack - 0x460 | stack - 0xe0 | x23
  let mut v70: *mut (); // stack - 0x1c8 | stack - 0x590 | x0 | x27
  let mut v71: *mut (); // stack - 0x1c8 | stack - 0x588 | x0 | x26
  let mut v72: *mut (); // stack - 0x1c8 | stack - 0x580 | x0 | x27
  let mut v73: u8; // stack - 0x530 | w10 | w8
  let mut v74: u8; // stack - 0x528
  let mut v75: [u8; 7]; // stack - 0x527
  let mut v76: u8; // stack - 0x520
  let mut v77: i32; // stack - 0x51f | w14
  let mut v78: u32; // stack - 0x51b
  let mut v79: [u8; 7]; // stack - 0x517
  let mut v80: u64; // stack - 0x508 | x10 | x19
  let mut v81: i64; // d1 | stack - 0x1b8 | stack - 0x500
  let mut v82: u64; // q1 | stack - 0x1b0 | stack - 0x4f8
  let mut v83: u64; // stack - 0x420 | stack - 0x4f0 | x24 | x8 | x9
  let mut v84: u64; // stack - 0x4e0 | x19 | x23 | x28
  let mut v85: i64; // d0 | stack - 0x480 | stack - 0x4d8 | x9
  let mut v86: u64; // q0 | stack - 0x478 | stack - 0x4d0 | x8
  let mut v87: u8; // stack - 0x4c8 | w11 | w9
  let mut v88: [u8; 7]; // stack - 0x4bf
  let mut v89: u8; // stack - 0x4b8
  let mut v90: i32; // stack - 0x4b7 | w15
  let mut v91: u32; // stack - 0x4b3 | w11
  let mut v92: [u8; 7]; // stack - 0x4af
  let mut v93: *mut u32; // stack - 0x4a0 | x10 | x11 | x12
  let mut v94: i64; // d1 | stack - 0x1b8 | stack - 0x498
  let mut v95: u64; // q1 | stack - 0x1b0 | stack - 0x490
  let mut v96: *mut u32; // stack - 0x488 | x10 | x11 | x8 | x9
  let mut v97: [u8; 16]; // q0 | q1 | stack - 0x110 | stack - 0x118 | stack - 0x448 | stack - 0x450 | stack - 0xb0 | stack - 0xb8 | x8
  let mut v98: u64; // stack - 0x140 | stack - 0x1a8 | stack - 0x420 | stack - 0x80 | x11 | x19 | x8 | x9
  let mut v99: i64; // stack - 0x250 | x11
  let mut v100: i64; // stack - 0x248 | x12
  let mut v101: u64; // stack - 0x218 | x26
  let mut v102: *mut u32; // stack - 0x210 | x10
  let mut v103: *mut u32; // stack - 0x1f8 | x27
  let mut v104: [u8; 16]; // q1 | stack - 0x1e0 | stack - 0x470
  let mut v105: u64; // stack - 0x1d0 | stack - 0x460 | x23 | x8
  let mut v106: u32; // stack - 0x1c4
  let mut v107: i64; // d0 | d1 | stack - 0x1b8 | stack - 0x480 | x23
  let mut v108: u64; // d0 | q0 | q1 | stack - 0x1b0 | stack - 0x478
  let mut v109: u64; // d1 | q1 | stack - 0x1a0 | stack - 0x468
  let mut v110: u64; // d0 | q1 | stack - 0x198 | stack - 0x460
  let mut v111: u64; // q0 | stack - 0x190 | stack - 0x458 | x8 | x9
  let mut v112: u64; // d0 | d1 | stack - 0x160 | stack - 0x188 | stack - 0xd0
  let mut v113: u64; // q0 | q1 | stack - 0x158 | stack - 0x180 | stack - 0xc8 | x9
  let mut v114: u64; // d0 | d1 | stack - 0x178 | stack - 0xc0
  let mut v115: u64; // q0 | q1 | stack - 0x170 | stack - 0xb8
  let mut v116: u64; // stack - 0x168 | stack - 0xb0 | x8 | x9
  let mut v117: u64; // d0 | d1 | stack - 0x150 | stack - 0x178 | stack - 0xc0
  let mut v118: u64; // q0 | q1 | stack - 0x148 | stack - 0x170 | stack - 0xb8
  let mut v119: u64; // stack - 0x140 | stack - 0x168 | stack - 0xb0 | x8 | x9
  let mut v120: u64; // d1 | q0 | stack - 0x128 | stack - 0x1a8 | stack - 0x460 | stack - 0x470
  let mut v121: u64; // d1 | q1 | stack - 0x120 | stack - 0x1a0 | stack - 0x458 | stack - 0x468
  let mut v122: u64; // d0 | q1 | stack - 0x118 | stack - 0x198 | stack - 0x450 | stack - 0x460
  let mut v123: u64; // q0 | stack - 0x110 | stack - 0x190 | stack - 0x448 | stack - 0x458 | x8 | x9
  let mut v124: [u8; 16]; // q1 | stack - 0x470 | stack - 0xf0
  let mut v125: u64; // stack - 0x460 | stack - 0xe0 | x23
  let mut v126: u64; // stack - 0x168 | stack - 0x448 | stack - 0xb0 | x8
  let mut v127: u64; // d0 | q0 | stack - 0x130 | stack - 0x1b0 | stack - 0x478 | stack - 0x98
  let mut v128: u64; // d1 | q0 | stack - 0x128 | stack - 0x1a8 | stack - 0x470 | stack - 0x90
  let mut v129: u64; // d1 | q1 | stack - 0x120 | stack - 0x1a0 | stack - 0x468 | stack - 0x88
  let mut v130: u64; // d0 | q1 | stack - 0x118 | stack - 0x198 | stack - 0x460 | stack - 0x80 | x8
  let mut v131: u64; // q0 | stack - 0x110 | stack - 0x190 | stack - 0x458 | stack - 0x78 | x8 | x9
  
  if a1 == 0 {
    return;
  }
  v49 = a2 as u32;
  v50 = a3 as u32;
  v57 = a2;
  v31 = a1;
  while  {
    (((v49 | v50) & 1 == 0 && (*((a0 as i64 + 0x540) as *mut i64) != -1 && *((a0 as i64 + 0x6a0) as *mut i64) == 0)) && (*((a0 as i64 + 0x520) as *mut i64) == 0))
  } {
    v47 = *((a0 as i64 + 0x6b8) as *mut u64);
    v63 = *((a0 as i64 + 0x550) as *mut u64) - v47;
    if v47 <= *((a0 as i64 + 0x550) as *mut u64) && v63 != 0 {
      v54 = (*((a0 as i64 + 0x548) as *mut i64) + v47 * 0x10 + 8) as *mut u64;
      loop {
        v47 += 1;
        if *((a0 as i64 + 0x698) as *mut u64) < *v54 {
          v47 = v54[-1];
          if *((a0 as i64 + 0x698) as *mut u64) >= v47 {
            /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
          }
          /* kuna: unstructured goto to label_105c4cd88 */ panic!("kuna: unstructured goto to label_105c4cd88");
        }
        *((a0 as i64 + 0x6b8) as *mut u64) = v47;
        v54 = &mut v54[2];
        v63 -= 1;
        if !(v63 != 0) {
          break;
        }
      }
    }
    v47 = 0xffffffffffffffff;
// label_105c4cd88:
    if *((a0 as i64 + 0xe8) as *mut u32) == 0 {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v44 = (a0 as i64 + *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20 + 0xd0) as *mut u32;
    v52 = *(&mut v44[4] as *mut *mut i64);
    if ((*v52 != 1 || (v68 = *(&mut v44[6] as *mut u64), *(&mut v52[0x43] as *mut u32) <= v68)) || ((*v44 & 1 != 0 || (*(&mut v44[2] as *mut i64) != *((a0 as i64 + 0x698) as *mut i64))))) {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v44 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(*((a0 as i64 + 0x40) as *mut u64)) as *mut u32;
    if *((a0 as i64 + 0x48) as *mut u32) == 0 {
      /* kuna: unstructured goto to label_105c4dd50 */ panic!("kuna: unstructured goto to label_105c4dd50");
    }
    v66 = &mut v52[v68 * 0xd + 0x44] as *mut u32;
    v63 = (*((a0 as i64 + 0x48) as *mut u32) as u64) << 3;
    v54 = (a0 as i64 + 0x50) as *mut u64;
    loop {
      v65 = &mut v54[1];
      v53 = *v54;
      v64 = v44[0x86] as u64;
      if *v44 & 1 != 0 {
        break;
      }
      if v64 <= v53 {
        /* kuna: unstructured goto to label_105c4de68 */ panic!("kuna: unstructured goto to label_105c4de68");
      }
      v44 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut v44[v53 * 2 + 0x88]) as *mut u32;
      v63 -= 8;
      v54 = v65;
      if v63 == 0 {
        /* kuna: unstructured goto to label_105c4dd50 */ panic!("kuna: unstructured goto to label_105c4dd50");
      }
    }
    if ((v64 <= v53 || (*(&mut v44[v53 * 0x1a + 0x96] as *mut u8) != *(&mut v52[v68 * 0xd + 0x4b] as *mut u8))) || ((*(&mut v44[v53 * 0x1a + 0x8e] as *mut i64) != v52[v68 * 0xd + 0x47] || (*(&mut v44[v53 * 0x1a + 0x90] as *mut u8) != *(&mut v52[v68 * 0xd + 0x48] as *mut u8))))) {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    if *(&mut v44[v53 * 0x1a + 0x90] as *mut u8) == b'\0' {
      if (*((v44 as i64 + v53 * 0x68 + 0x241) as *mut i64) == *((v52 as i64 + v68 * 0x68 + 0x241) as *mut i64) && *((v44 as i64 + v53 * 0x68 + 0x249) as *mut i64) == *((v52 as i64 + v68 * 0x68 + 0x249) as *mut i64)) && *((v44 as i64 + v53 * 0x68 + 0x251) as *mut i32) == *((v52 as i64 + v68 * 0x68 + 0x251) as *mut i32) {
        /* kuna: unstructured goto to label_105c4d59c */ panic!("kuna: unstructured goto to label_105c4d59c");
      }
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    if *((v44 as i64 + v53 * 0x68 + 0x249) as *mut i64) != *((v52 as i64 + v68 * 0x68 + 0x249) as *mut i64) || *((v44 as i64 + v53 * 0x68 + 0x241) as *mut i64) != *((v52 as i64 + v68 * 0x68 + 0x241) as *mut i64) {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
// label_105c4d59c:
    if ((*(&mut v44[v53 * 0x1a + 0x8c] as *mut i64) != v52[v68 * 0xd + 0x46] || (*(&mut v44[v53 * 0x1a + 0x88] as *mut i64) != *(v66 as *mut i64))) || ((*(&mut v44[v53 * 0x1a + 0x88] as *mut i64) == 0 && (*(&mut v44[v53 * 0x1a + 0x8a] as *mut i64) != v52[v68 * 0xd + 0x45])))) {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v58 = *(&mut v44[v53 * 0x1a + 0xa0] as *mut u64);
    v64 = *(&mut v44[v53 * 0x1a + 0x9a] as *mut u64);
    if v58 <= 1 {
      v64 = v58;
    }
    v60 = v52[v68 * 0xd + 0x50];
    v4 = v52[v68 * 0xd + 0x4d];
    if v60 <= 1 {
      v4 = v60;
    }
    if v64 != v4 {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v5 = v52[v68 * 0xd + 0x4c] as *mut i64;
    if v60 <= 1 {
      v5 = &mut v52[v68 * 0xd + 0x4c];
    }
    v6 = *(&mut v44[v53 * 0x1a + 0x98] as *mut *mut u32);
    if v58 <= 1 {
      v6 = &mut v44[v53 * 0x1a + 0x98];
    }
    if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v6,v5,v64) == 0 || (*((a0 as i64 + 0x308) as *mut u32) == 0)) {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v63 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
    v52 = *((a0 as i64 + v63 + 0x300) as *mut *mut i64);
    if (*v52 != 1 || ((v68 = *((a0 as i64 + v63 + 0x308) as *mut u64), *(&mut v52[0x43] as *mut u32) <= v68 || (__RNvXs1A_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_8FragmentNtNtB8_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqB8_(&mut v52[v68 * 0xd + 0x44],v66) == 0)))) {
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v57 = *((a0 as i64 + 0x6a8) as *mut u64);
    if a1 <= *((a0 as i64 + 0x6a8) as *mut u64) {
      v57 = a1;
    }
    v68 = *((a0 as i64 + 0x698) as *mut u64) + v57;
    if CARRY8(*((a0 as i64 + 0x698) as *mut u64),v57) {
      v68 = 0xffffffffffffffff;
    }
    if v47 <= v68 {
      v68 = v47;
    }
    v63 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(*((a0 as i64 + 0x578) as *mut u64));
    if *((v63 + 0x10) as *mut u32) != 0 { // branch-flip
      v62 = 0;
      v57 = 0;
      v55 = (v63 + 0x18) as *mut u64;
      loop {
        v61 = &mut v55[2];
        v62 |= *v55 as u32;
        v57 = v55[1] + v57;
        v55 = v61;
        if !(v61 != &mut ((v63 + 0x18) as *mut u64)[*((v63 + 0x10) as *mut u32) as u64 * 2]) {
          break;
        }
      }
      if v68 <= v57 {
        v57 = v68;
      }
      if v62 & 1 == 0 {
        v68 = v57;
      }
    }
    else {
      v68 = 0;
    }
    v106 = (v68 >> 0x20) as u32;
    v27 = v68 as u32;
    v67 = *((a0 as i64 + 0x578) as *mut u64);
    v32._0_16_ = __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB10_7storage16StorageAllocatorE14parent_trackerB10_(v67);
    v10._8_4_ = 0;
    v10._0_8_ = v67;
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB19_7storage16StorageAllocatorE12seek_forwardjEB19_(v32,&mut v27,0);
    if v10._8_4_ == 0 {
// label_105c4dc94:
      v57 = a2 & 0xffffffff;
      /* kuna: unstructured goto to label_105c4c994 */ panic!("kuna: unstructured goto to label_105c4c994");
    }
    v63 = (v10._8_4_ as u32) as u64 * 0x20;
    v52 = *(&mut v10[v63] as *mut *mut i64);
    if ((*v52 != 1 || (v57 = *(&mut v10[v63 + 8] as *mut u64), *(&mut v52[0x43] as *mut u32) <= v57)) || (*(&mut v32[v63] as *mut u32) & 1 != 0)) {
      /* kuna: unstructured goto to label_105c4dc94 */ panic!("kuna: unstructured goto to label_105c4dc94");
    }
    v63 = *(&mut v32[v63 + 8] as *mut i64);
    v62 = v10._8_4_;
    if *((a0 as i64 + 0xe8) as *mut u32) <= (v10._8_4_ as u32) {
      v62 = *((a0 as i64 + 0xe8) as *mut u32);
    }
    v45 = v62 as u64 + 1;
    v59 = 0x108;
    loop {
      v45 -= 1;
      if v45 == 0 {
        /* kuna: unstructured goto to label_105c4dc94 */ panic!("kuna: unstructured goto to label_105c4dc94");
      }
      v65 = (a0 as i64 + v59) as *mut u64;
      v2 = v59 + 0x20;
      v54 = (v30 as i64 + v59) as *mut u64;
      v59 = v2;
      if !(*v65 == *v54) {
        break;
      }
    }
    if *v54 <= *v65 {
      /* kuna: unstructured goto to label_105c4dc94 */ panic!("kuna: unstructured goto to label_105c4dc94");
    }
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE12seek_to_itemB1b_(a0,&mut v52[v57 * 0xd + 0x46]);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE12seek_to_itemB18_(a0 as i64 + 0x2f0,&mut v52[v57 * 0xd + 0x46]);
    memcpy((a0 as i64 + 0xd0) as *mut (),v32,0x220);
    v45 = *((a0 as i64 + 0x698) as *mut i64);
    *((a0 as i64 + 0x698) as *mut i64) = v63;
    v63 -= v45;
    *((a0 as i64 + 0x6a8) as *mut i64) = *((a0 as i64 + 0x6a8) as *mut i64) - v63;
    a1 -= v63;
    v57 = a2 & 0xffffffff;
// label_105c4cd38:
    v31 = a1;
    if a1 == 0 {
      return;
    }
  }
// label_105c4c994:
  v44 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(*((a0 as i64 + 0x40) as *mut u64)) as *mut u32;
  if *((a0 as i64 + 0x48) as *mut u32) == 0 {
// label_105c4dd50:
    v45 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
// label_105c4dd68:
    v106 = ((v45 as u64) >> 0x20) as u32;
    v27 = v45 as u32;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v27,0x10994d4c0,0x10994d320);
// label_105c4dd90:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
// label_105c4dd9c:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10994d338);
// label_105c4dda8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v70);
// label_105c4ddb4:
    if v98 <= 1 {
      return;
    }
    v25 = v13._0_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
    v83 = v98;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v83 << 5,8); // return-dupe
    return;
  }
  v63 = (*((a0 as i64 + 0x48) as *mut u32) as u64) << 3;
  v54 = (a0 as i64 + 0x50) as *mut u64;
  loop {
    v65 = &mut v54[1];
    v68 = *v54;
    v47 = v44[0x86] as u64;
    if *v44 & 1 != 0 {
      break;
    }
    if v47 <= v68 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v68,v47,0x1099301d0);
// label_105c4de30:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transactiontoo_many_temporary_files_existunexpected_tagVec_is_sized_conservativelyInvalid_UTF8_,0x1c,0x10994f468);
      v66 = v44;
      /* kuna: unstructured goto to label_105c4de48 */ panic!("kuna: unstructured goto to label_105c4de48");
    }
    v45 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64);
    if v45 == 0 {
      /* kuna: unstructured goto to label_105c4de30 */ panic!("kuna: unstructured goto to label_105c4de30");
    }
    v45 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v45,&mut v44[v68 * 2 + 0x88]);
    if v45 != 0 {
      /* kuna: unstructured goto to label_105c4dd68 */ panic!("kuna: unstructured goto to label_105c4dd68");
    }
    v45 = *(&mut v44[v68 * 2 + 0x88] as *mut i64);
    v47 = *((v45 + 0x10) as *mut u64);
    if 0x7fffffffffffffff <= v47 {
      /* kuna: unstructured goto to label_105c4dd90 */ panic!("kuna: unstructured goto to label_105c4dd90");
    }
    *((v45 + 0x10) as *mut u64) = v47 + 1;
    v44 = *((v45 + 0x28) as *mut *mut u32);
    if v44 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105c4dd9c */ panic!("kuna: unstructured goto to label_105c4dd9c");
    }
    *((v45 + 0x10) as *mut u64) = v47;
    v63 -= 8;
    v54 = v65;
    if v63 == 0 {
      /* kuna: unstructured goto to label_105c4dd50 */ panic!("kuna: unstructured goto to label_105c4dd50");
    }
  }
  if v47 <= v68 {
    if *((a0 as i64 + 0x308) as *mut u32) == 0 {
      return;
    }
    v63 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
    v52 = *((a0 as i64 + v63 + 0x300) as *mut *mut i64);
    if *v52 != 1 {
      return;
    }
    v47 = *((a0 as i64 + v63 + 0x308) as *mut u64);
    if *(&mut v52[0x43] as *mut u32) <= v47 {
      return;
    }
    v22._0_16_ = *(&mut v52[v47 * 0xd + 0x44] as *mut [u8; 16]);
    v68 = v52[v47 * 0xd + 0x4d];
    v66 = v52[v47 * 0xd + 0x4c] as *mut u32;
    if (v52[v47 * 0xd + 0x50] as u64) <= 1 {
      v68 = v52[v47 * 0xd + 0x50];
      v66 = &mut v52[v47 * 0xd + 0x4c] as *mut u32;
    }
    a1 = v68 * 0x20;
    if 2 <= v68 { // branch-flip
      if v68 >> 0x3b != 0 || 0x7ffffffffffffff8 < a1 {
        /* kuna: unstructured goto to label_105c4dd44 */ panic!("kuna: unstructured goto to label_105c4dd44");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,8) as *mut ();
      if v71 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105c4de58 */ panic!("kuna: unstructured goto to label_105c4de58");
      }
      memcpy(v71,v66,a1);
      v106 = ((v71 as u64) >> 0x20) as u32;
      v27 = v71 as u32;
      v54 = &mut v29;
      v28 = v68;
    }
    else {
      memcpy(&mut v27,v66,a1);
      v54 = &mut v28;
    }
    *v54 = v68;
    v10._0_16_ = *(&mut v52[v47 * 0xd + 0x46] as *mut [u8; 16]);
    v12._0_16_ = *(&mut v52[v47 * 0xd + 0x48] as *mut [u8; 16]);
    v97._0_16_ = *(&mut v52[v47 * 0xd + 0x4a] as *mut [u8; 16]);
    v13._4_4_ = v106;
    v13._0_4_ = v27;
    v13._8_8_ = v29;
    v14._8_8_ = v108;
    v14._0_8_ = v107;
    v98 = v28;
    v32._0_16_ = v22._0_16_;
    if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E22join_incoming_fragmentB7_(a0,v32,v57,&mut v31,a3) & 1 == 0 {
      /* kuna: unstructured goto to label_105c4ddb4 */ panic!("kuna: unstructured goto to label_105c4ddb4");
    }
    a1 = v31;
    if v98 <= 1 {
      /* kuna: unstructured goto to label_105c4cd38 */ panic!("kuna: unstructured goto to label_105c4cd38");
    }
    v46 = v13._0_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
    v47 = v98;
// label_105c4cd28:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v47 << 5,8);
    a1 = v31;
    /* kuna: unstructured goto to label_105c4cd38 */ panic!("kuna: unstructured goto to label_105c4cd38");
  }
  v47 = *(&mut v44[v68 * 0x1a + 0x88] as *mut u64);
  v64 = *(&mut v44[v68 * 0x1a + 0x8a] as *mut u64);
  v57 = *(&mut v44[v68 * 0x1a + 0x9a] as *mut u64);
  v6 = *(&mut v44[v68 * 0x1a + 0x98] as *mut *mut u32);
  if *(&mut v44[v68 * 0x1a + 0xa0] as *mut u64) <= 1 {
    v57 = *(&mut v44[v68 * 0x1a + 0xa0] as *mut u64);
    v6 = &mut v44[v68 * 0x1a + 0x98];
  }
  v66 = (v57 * 0x20) as *mut u32;
  if 2 <= v57 {
    if v57 >> 0x3b != 0 || (0x7ffffffffffffff8 as *mut u32) < v66 {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v72);
// label_105c4dd44:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v71);
      /* kuna: unstructured goto to label_105c4dd50 */ panic!("kuna: unstructured goto to label_105c4dd50");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v66,8) as *mut ();
    if v72 != core::ptr::null_mut__ {
      memcpy(v72,v6,v66 as u64);
      v106 = ((v72 as u64) >> 0x20) as u32;
      v27 = v72 as u32;
      v54 = &mut v29;
      v28 = v57;
      /* kuna: unstructured goto to label_105c4cb48 */ panic!("kuna: unstructured goto to label_105c4cb48");
    }
// label_105c4de48:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66);
// label_105c4de58:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a1);
    v64 = v48;
    v53 = v56;
// label_105c4de68:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v64,0x1099301d0);
// label_105c4de78:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_split_prefixes_are_boundedassertion_failed__new_cap____lenassertion_failed__index___lenindex_exceeds_lengthfile_tree_should_have_a_root_directorycreated_entry_path_has_no_parentnon_root_entry_path_has_no_parentnon_root_entry_path_has_no_basenamerelocated_child_inode_not_foundrelocated_child_is_not_located_under_its_parentcoalesced_inodes_must_both_be_directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x1a,0x109931420);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  memcpy(&mut v27,v6,v66 as u64);
  v54 = &mut v28;
// label_105c4cb48:
  *v54 = v57;
  v30[2] = *(*(&mut v44[v68 * 0x1a + 0x8c] as *mut [u8; 16]) as *mut u64);
  v30[3] = *(&mut v44[v68 * 0x1a + 0x8e] as *mut u64);
  v32._0_16_ = *(&mut v44[v68 * 0x1a + 0x8c] as *mut [u8; 16]);
  v67 = *(*(&mut v44[v68 * 0x1a + 0x90] as *mut [u8; 16]) as *mut u64);
  v10._0_16_ = *(&mut v44[v68 * 0x1a + 0x90] as *mut [u8; 16]);
  v69 = *(*(&mut v44[v68 * 0x1a + 0x94] as *mut [u8; 16]) as *mut u64);
  v12._0_16_ = *(&mut v44[v68 * 0x1a + 0x94] as *mut [u8; 16]);
  v81 = v107;
  v82 = v108;
  v75 = ((*(&mut v44[v68 * 0x1a + 0x92] as *mut u64) as u64) >> 8) as [u8; 7];
  v74 = *(&mut v44[v68 * 0x1a + 0x92] as *mut u64) as u8;
  v34 = ((v67 as u64) >> 8) as [u8; 7];
  v73 = v67 as u8;
  v79 = ((*(&mut v44[v68 * 0x1a + 0x96] as *mut u64) as u64) >> 8) as [u8; 7];
  v78 = SUB164(v12._0_16_,5);
  v77 = ((v69 as u64) >> 8) as i32;
  v76 = v69 as u8;
  v30[0] = v47; // branch-flip
  v30[1] = v64;
  if *((a0 as i64 + 0x308) as *mut u32) != 0 {
    v63 = *((a0 as i64 + 0x308) as *mut u32) as u64 * 0x20;
    v52 = *((a0 as i64 + v63 + 0x300) as *mut *mut i64);
    if (*v52 != 1 || (v57 = *((a0 as i64 + v63 + 0x308) as *mut u64), *(&mut v52[0x43] as *mut u32) <= v57)) {
      /* kuna: unstructured goto to label_105c4cc24 */ panic!("kuna: unstructured goto to label_105c4cc24");
    }
    v64 = v52[v57 * 0xd + 0x44];
    v68 = v52[v57 * 0xd + 0x45];
    v47 = v52[v57 * 0xd + 0x4d];
    v5 = v52[v57 * 0xd + 0x4c] as *mut i64;
    if (v52[v57 * 0xd + 0x50] as u64) <= 1 {
      v47 = v52[v57 * 0xd + 0x50];
      v5 = &mut v52[v57 * 0xd + 0x4c];
    }
    v66 = (v47 * 0x20) as *mut u32;
    if 2 <= v47 { // branch-flip
      if v47 >> 0x3b != 0 || (0x7ffffffffffffff9 as *mut u32) <= v66 {
        /* kuna: unstructured goto to label_105c4dda8 */ panic!("kuna: unstructured goto to label_105c4dda8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v66,8) as *mut ();
      if v70 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66);
      }
      memcpy(v70,v5,v66 as u64);
      v106 = ((v70 as u64) >> 0x20) as u32;
      v27 = v70 as u32;
      v54 = &mut v29;
      v28 = v47;
    }
    else {
      memcpy(&mut v27,v5,v66 as u64);
      v54 = &mut v28;
    }
    v53 = v30[2];
    *v54 = v47;
    v85 = *(*(&mut v52[v57 * 0xd + 0x46] as *mut [u8; 16]) as *mut i64);
    v86 = v52[v57 * 0xd + 0x47];
    v32._0_16_ = *(&mut v52[v57 * 0xd + 0x46] as *mut [u8; 16]);
    v10._0_16_ = *(&mut v52[v57 * 0xd + 0x48] as *mut [u8; 16]);
    v67 = *(*(&mut v52[v57 * 0xd + 0x4a] as *mut [u8; 16]) as *mut u64);
    v12._0_16_ = *(&mut v52[v57 * 0xd + 0x4a] as *mut [u8; 16]);
    v94 = v107;
    v95 = v108;
    v88 = ((v52[v57 * 0xd + 0x49] as u64) >> 8) as [u8; 7];
    v33 = SUB168(v10._0_16_,1);
    v87 = *(*(&mut v52[v57 * 0xd + 0x48] as *mut [u8; 16]) as *mut u64) as u8;
    v92 = ((v52[v57 * 0xd + 0x4b] as u64) >> 8) as [u8; 7];
    v91 = SUB164(v12._0_16_,5);
    v90 = ((v67 as u64) >> 8) as i32;
    v89 = v67 as u8;
    v91._3_1_ = v52[v57 * 0xd + 0x4b] as u8;
    v62 = v91._3_1_ as u32;
    v62 -= v78 >> 0x18;
    v35 = v64;
    v84 = v68;
    if ((v62 == 0 && (v30[3] == v86)) && (v73 == v87)) {
      if v73 & 1 == 0 {
        if (CONCAT17(v74,v34) == v33 && CONCAT17(v76,v75) == CONCAT17(v89,v88)) && v77 == v90 {
          /* kuna: unstructured goto to label_105c4cf3c */ panic!("kuna: unstructured goto to label_105c4cf3c");
        }
        /* kuna: unstructured goto to label_105c4d06c */ panic!("kuna: unstructured goto to label_105c4d06c");
      }
      if CONCAT17(v76,v75) != CONCAT17(v89,v88) || CONCAT17(v74,v34) != v33 {
        /* kuna: unstructured goto to label_105c4d06c */ panic!("kuna: unstructured goto to label_105c4d06c");
      }
// label_105c4cf3c:
      v63 = *((a0 as i64 + 0x6a0) as *mut i64);
      v57 = v63 + v85;
      v47 = v30[2] - v57;
      v1 = v57 <= v30[2] && v47 != 0;
      if v57 > v30[2] {
        v1 = 0xff;
      }
      if v1 != b'\0' {
        if v1 == 0x1 {
          v57 = v68;
          if v64 as i32 != 0 {
            v57 = 0xffffffffffffffff;
          }
          v68 = v57 - v63;
          if v47 <= v57 - v63 {
            v68 = v47;
          }
          v44 = v93;
          if v96 <= (0x1 as *mut u32) {
            v44 = v96;
          }
          if v44 == core::ptr::null_mut__ {
            v45 = 0;
            if v68 <= *((a0 as i64 + 0x6a8) as *mut u64) {
              v45 = *((a0 as i64 + 0x6a8) as *mut u64) - v68;
            }
            *((a0 as i64 + 0x6a8) as *mut i64) = v45;
          }
          *((a0 as i64 + 0x6a0) as *mut u64) = v68 + v63;
          if v57 <= v68 + v63 {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
            *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          }
          /* kuna: unstructured goto to label_105c4dbec */ panic!("kuna: unstructured goto to label_105c4dbec");
        }
        v63 = v57 - v30[2];
        if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E20join_result_fragmentB7_(a0,v30,v49,&mut v31,a3,1,v63) & 1 != 0 {
          /* kuna: unstructured goto to label_105c4dbec */ panic!("kuna: unstructured goto to label_105c4dbec");
        }
        /* kuna: unstructured goto to label_105c4ddc8 */ panic!("kuna: unstructured goto to label_105c4ddc8");
      }
      __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E26target_fragment_for_resultB7_(&mut v36,a0);
      v66 = v103;
      v67 = v101;
      if v64 != 0 { // branch-flip
        v47 = v83;
        v57 = v80;
        if v30[0] == 0 {
          /* kuna: unstructured goto to label_105c4d228 */ panic!("kuna: unstructured goto to label_105c4d228");
        }
        if a2 & 1 != 0 { // branch-flip
          v44 = v93;
          v8 = v26;
          if v96 <= (0x1 as *mut u32) {
            v44 = v96;
            v8 = &mut v26 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          v19._8_8_ = 0;
          v19._0_8_ = v12._8_8_;
          v12._0_16_ = v19._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v32,v8,&mut v8[v44 as i64 * 4]);
          v105 = v12._0_8_;
          v57 = v80;
          v47 = v83;
        }
        else {
          v68 = v80;
          v46 = v25;
          if v83 <= 1 {
            v68 = v83;
            v46 = &mut v25 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          v20._8_8_ = 0;
          v20._0_8_ = v12._8_8_;
          v12._0_16_ = v20._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v32,v46,&mut v46[v68 * 4]);
          v105 = v12._0_8_;
        }
        v68 = v105;
        if v47 <= 1 {
          v57 = v47;
        }
        v37._8_8_ = SUB168(v32._0_16_,8);
        if v105 <= 1 {
          v37._8_8_ = v105;
        }
        v42 = v57 != v37._8_8_;
        v37._0_16_ = v32._0_16_;
        v104._0_16_ = v10._0_16_;
        if v42 { // branch-flip
// label_105c4d510:
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0EB1c_(a0,1,v37);
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v63 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v52 = *((a0 as i64 + v63 + 0xe0) as *mut *mut i64);
            if (*v52 == 1 && (*((a0 as i64 + v63 + 0xe8) as *mut u64) < (*(&mut v52[0x43] as *mut u32) as u64))) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
            }
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          v31 = 0;
        }
        else {
          v37._0_8_ = SUB168(v32._0_16_,0);
          v67 = v37._0_8_;
          v3 = v37._0_8_ as *mut u8;
          if v105 <= 1 {
            v3 = v37;
          }
          v46 = v25;
          if v47 <= 1 {
            v46 = &mut v25 as *mut *mut *mut *mut *mut *mut *mut u64;
          }
          if __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v46,v3,v57) & 1 == 0 {
            /* kuna: unstructured goto to label_105c4d510 */ panic!("kuna: unstructured goto to label_105c4d510");
          }
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(a0);
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v63 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v52 = *((a0 as i64 + v63 + 0xe0) as *mut *mut i64);
            if (*v52 == 1 && (*((a0 as i64 + v63 + 0xe8) as *mut u64) < (*(&mut v52[0x43] as *mut u32) as u64))) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
            }
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          v31 = 0;
          if 2 <= v68 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v68 << 5,8);
          }
        }
// label_105c4d81c:
        if (v36 == 2 || (v103 <= (0x1 as *mut u32))) {
          /* kuna: unstructured goto to label_105c4dbec */ panic!("kuna: unstructured goto to label_105c4dbec");
        }
        v67 = v101;
        v66 = v103;
      }
      else {
// label_105c4d228:
        v57 = v30[1];
        if v30[0] as i32 != 0 {
          v57 = 0xffffffffffffffff;
        }
        if v64 as i32 != 0 {
          v68 = 0xffffffffffffffff;
        }
        v47 = v68 - *((a0 as i64 + 0x6a0) as *mut i64);
        if v57 <= v47 {
          v47 = v57;
        }
        if v36 == 2 {
          v44 = v93; // branch-flip
          if a2 & 1 != 0 {
            v66 = v93;
            if v96 <= (0x1 as *mut u32) {
              v66 = v96;
            }
            if v66 == core::ptr::null_mut__ {
              v64 = a1;
              if v47 <= a1 {
                v64 = v47;
              }
              v31 = a1 - v64;
              v47 = v64;
              if v96 <= (0x1 as *mut u32) {
                v44 = v96;
              }
              /* kuna: unstructured goto to label_105c4d6d8 */ panic!("kuna: unstructured goto to label_105c4d6d8");
            }
            if v96 <= (0x1 as *mut u32) {
              v44 = v96;
            }
            if v44 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105c4d6dc */ panic!("kuna: unstructured goto to label_105c4d6dc");
            }
// label_105c4d280:
            if v47 != v57 {
              /* kuna: unstructured goto to label_105c4d6f4 */ panic!("kuna: unstructured goto to label_105c4d6f4");
            }
// label_105c4d288:
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(a0);
          }
          else {
            if v96 <= (0x1 as *mut u32) {
              v44 = v96;
            }
// label_105c4d6d8:
            if v44 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105c4d280 */ panic!("kuna: unstructured goto to label_105c4d280");
            }
// label_105c4d6dc:
            v63 = 0;
            if v47 <= *((a0 as i64 + 0x6a8) as *mut u64) {
              v63 = *((a0 as i64 + 0x6a8) as *mut u64) - v47;
            }
            *((a0 as i64 + 0x6a8) as *mut i64) = v63;
            if v47 == v57 {
              /* kuna: unstructured goto to label_105c4d288 */ panic!("kuna: unstructured goto to label_105c4d288");
            }
// label_105c4d6f4:
            v9[8] = v73;
            v9._0_8_ = v30[3];
            v9._9_7_ = v34;
            v11._1_7_ = v75;
            v11[0] = v74;
            v11[8] = v76;
            v11._9_4_ = v77;
            v11._13_3_ = v78 as [u8; 3];
            v126 = CONCAT71(v79,v78._3_1_);
            v57 = v80;
            v46 = v25;
            if v83 <= 1 {
              v57 = v83;
              v46 = &mut v25 as *mut *mut *mut *mut *mut *mut *mut u64;
            }
            v130 = 0;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v38,v46,&mut v46[v57 * 4]);
            v106 = (v47 + v53 >> 0x20) as u32;
            v27 = (v47 + v53) as u32;
            v39 = v47;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0EB1c_(a0,1,&mut v27,&mut v39);
            v22._8_8_ = 0;
            v22._0_8_ = v47;
            v32._0_16_ = v22._0_16_ << 0x40;
            v10._8_8_ = v9._0_8_;
            v10._0_8_ = v53;
            v12._8_8_ = v11._0_8_;
            v12._0_8_ = v9._8_8_;
            v97._8_8_ = v126;
            v97._0_8_ = v11._8_8_;
            v13._8_8_ = v127;
            v13._0_8_ = v38;
            v14._8_8_ = v129;
            v14._0_8_ = v128;
            v98 = v130;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11extend_withAB17_j1_EB1c_(a0,v32,1);
            v63 = *((a0 as i64 + 0x538) as *mut i64);
            if v63 == *((a0 as i64 + 0x528) as *mut i64) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(a0 as i64 + 0x528);
            }
            v55 = (*((a0 as i64 + 0x530) as *mut i64) + v63 * 0x30) as *mut u64;
            *v55 = CONCAT44(v106,v27);
            v55[1] = v29;
            v55[2] = v107;
            v55[3] = v108;
            v15._8_8_ = v109;
            v15._0_8_ = v28;
            *(&mut v55[4] as *mut [u8; 16]) = v15._0_16_;
            *((a0 as i64 + 0x538) as *mut i64) = v63 + 1;
          }
          v47 = *((a0 as i64 + 0x6a0) as *mut i64) + v47;
          *((a0 as i64 + 0x6a0) as *mut u64) = v47;
          if v68 <= v47 {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
            *((a0 as i64 + 0x6a0) as *mut u64) = 0;
          }
          /* kuna: unstructured goto to label_105c4d81c */ panic!("kuna: unstructured goto to label_105c4d81c");
        }
        v64 = (v99 - v53) + v100;
        if v47 <= v64 {
          v64 = v47;
        }
        if v36 & 1 == 0 {
          v47 = v64;
        }
        if a2 & 1 != 0 { // branch-flip
          v44 = v93;
          if v96 <= (0x1 as *mut u32) {
            v44 = v96;
          }
          v54 = &mut v35;
        }
        else {
          v44 = v102;
          if v103 <= (0x1 as *mut u32) {
            v44 = v103;
          }
          v54 = v30;
        }
        v64 = v47;
        if v44 == core::ptr::null_mut__ {
          v64 = a1;
          if v47 <= a1 {
            v64 = v47;
          }
          v31 = a1 - v64;
        }
        v44 = v102;
        if v103 <= (0x1 as *mut u32) {
          v44 = v103;
        }
        if v44 != core::ptr::null_mut__ { // branch-flip
          v44 = v93;
          if v96 <= (0x1 as *mut u32) {
            v44 = v96;
          }
          if v44 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105c4d870 */ panic!("kuna: unstructured goto to label_105c4d870");
          }
// label_105c4d30c:
          if v64 >= v57 {
            /* kuna: unstructured goto to label_105c4d890 */ panic!("kuna: unstructured goto to label_105c4d890");
          }
// label_105c4d31c:
          v10._1_7_ = v34;
          v10[0] = v73;
          v10[8] = v74;
          v10._9_7_ = v75;
          v32._8_8_ = v30[3];
          v32._0_8_ = v30[2];
          v12._1_4_ = v77;
          v12[0] = v76;
          v12._5_4_ = v78;
          v12._9_7_ = v79;
          v57 = v54[9];
          v65 = v54[8] as *mut u64;
          if v54[0xc] <= 1 {
            v57 = v54[0xc];
            v65 = &mut v54[8];
          }
          v126 = 0;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v9,v65,&mut v65[v57 * 4]);
          v107 = v32._0_8_;
          v108 = v32._8_8_;
          v28 = v10._0_8_;
          v109 = v10._8_8_;
          v112 = v9._0_8_;
          v113 = v9._8_8_;
          v114 = v11._0_8_;
          v115 = v11._8_8_;
          v106 = 0;
          v27 = 0;
          v116 = v126;
          v110 = v12._0_8_;
          v111 = v12._8_8_;
          v57 = v9._8_8_;
          if v126 <= 1 {
            v57 = v126;
          }
          v29 = v64;
          if (v50 != 0 && (v57 == 0)) {
            v32._0_16_ = *((a0 as i64 + 0x558) as *mut [u8; 16]);
            v10._0_16_ = *((a0 as i64 + 0x568) as *mut [u8; 16]);
            __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteB7_(&mut v27,v32);
            v39 = v108;
            v120 = v28;
            v121 = v109;
            v122 = v110;
            v123 = v111;
            v16._8_8_ = v113;
            v16._0_8_ = v112;
            v117 = v114;
            v118 = v115;
            v119 = v116;
            v57 = v29;
            v63 = v107;
            if v27 & 1 != 0 {
              /* kuna: unstructured goto to label_105c4de78 */ panic!("kuna: unstructured goto to label_105c4de78");
            }
          }
          else {
            v39 = v32._8_8_;
            v120 = v10._0_8_;
            v121 = v10._8_8_;
            v122 = v12._0_8_;
            v123 = v12._8_8_;
            v16._0_16_ = v9._0_16_;
            v117 = v11._0_8_;
            v118 = v11._8_8_;
            v119 = v126;
            v57 = v64;
            v63 = v32._0_8_;
          }
          v128 = v120;
          v127 = v39;
          v130 = v122;
          v129 = v121;
          v131 = v123;
          v38 = v57 + v63;
          v41 = v57;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0EB1c_(a0,1,&mut v38,&mut v41);
          v23._8_8_ = 0;
          v23._0_8_ = v57;
          v32._0_16_ = v23._0_16_ << 0x40;
          v10._8_8_ = v39;
          v10._0_8_ = v63;
          v12._8_8_ = v121;
          v12._0_8_ = v120;
          v97._8_8_ = v123;
          v97._0_8_ = v122;
          v14._8_8_ = v118;
          v14._0_8_ = v117;
          v13._0_16_ = v16._0_16_;
          v98 = v119;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11extend_withAB17_j1_EB1c_(a0,v32,1);
          v63 = *((a0 as i64 + 0x538) as *mut i64);
          if v63 == *((a0 as i64 + 0x528) as *mut i64) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(a0 as i64 + 0x528);
          }
          v52 = (*((a0 as i64 + 0x530) as *mut i64) + v63 * 0x30) as *mut i64;
          v17._8_8_ = v129;
          v17._0_8_ = v128;
          *v52 = v38;
          v52[1] = v127;
          *(&mut v52[2] as *mut [u8; 16]) = v17._0_16_;
          v18._8_8_ = v131;
          v18._0_8_ = v130;
          *(&mut v52[4] as *mut [u8; 16]) = v18._0_16_;
          *((a0 as i64 + 0x538) as *mut i64) = v63 + 1;
          if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
            v63 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
            v52 = *((a0 as i64 + v63 + 0xe0) as *mut *mut i64);
            if (((*v52 == 1 && (v57 = *((a0 as i64 + v63 + 0xe8) as *mut u64), v57 < *(&mut v52[0x43] as *mut u32))) && (*(&mut v52[v57 * 0xd + 0x44] as *mut u32) & 1 == 0)) && (((v52[v57 * 0xd + 0x46] + v52[v57 * 0xd + 0x45]) as u64) <= v64 + v53)) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
            }
          }
        }
        else {
          *((a0 as i64 + 0x698) as *mut u64) = *((a0 as i64 + 0x698) as *mut i64) + v64;
          v44 = v93;
          if v96 <= (0x1 as *mut u32) {
            v44 = v96;
          }
          if v44 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105c4d30c */ panic!("kuna: unstructured goto to label_105c4d30c");
          }
// label_105c4d870:
          v63 = 0;
          if v64 <= *((a0 as i64 + 0x6a8) as *mut u64) {
            v63 = *((a0 as i64 + 0x6a8) as *mut u64) - v64;
          }
          *((a0 as i64 + 0x6a8) as *mut i64) = v63;
          if v57 > v64 {
            /* kuna: unstructured goto to label_105c4d31c */ panic!("kuna: unstructured goto to label_105c4d31c");
          }
// label_105c4d890:
          v57 = v54[9];
          v65 = v54[8] as *mut u64;
          if v54[0xc] <= 1 {
            v57 = v54[0xc];
            v65 = &mut v54[8];
          }
          v21._8_8_ = 0;
          v21._0_8_ = v12._8_8_;
          v12._0_16_ = v21._0_16_ << 0x40;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(v32,v65,&mut v65[v57 * 4]);
          v69 = v12._0_8_;
          v125 = v12._0_8_;
          v40._0_16_ = v32._0_16_;
          v22._0_16_ = v40._0_16_;
          v124._0_16_ = v10._0_16_;
          v40._8_8_ = SUB168(v32._0_16_,8);
          v57 = v40._8_8_;
          if (v12._0_8_ as u64) <= 1 {
            v57 = v12._0_8_;
          }
          v40._0_8_ = SUB168(v32._0_16_,0);
          v24 = v40._0_8_;
          if (v50 != 0 && (v57 == 0)) {
            v63 = 8;
            v7 = v40._0_8_ as *mut [u8; 16];
            if (v12._0_8_ as u64) <= 1 {
              v63 = 0x20;
              v7 = &mut v40;
            }
            v15._0_16_ = *((a0 as i64 + 0x568) as *mut [u8; 16]);
            *v7 = *((a0 as i64 + 0x558) as *mut [u8; 16]);
            v7[1] = v15._0_16_;
            *(&mut v40[v63] as *mut u64) = 1;
          }
          v57 = v80;
          if v83 <= 1 {
            v57 = v83;
          }
          if (v12._0_8_ as u64) <= 1 {
            v40._8_8_ = v12._0_8_;
          }
          if v57 != v40._8_8_ { // branch-flip
// label_105c4d9f0:
            v40._0_16_ = v22._0_16_;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB1c_7storage16StorageAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0EB1c_(a0,1,v40);
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(a0);
            if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
              v63 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
              v52 = *((a0 as i64 + v63 + 0xe0) as *mut *mut i64);
              if ((*v52 == 1 && (v57 = *((a0 as i64 + v63 + 0xe8) as *mut u64), v57 < *(&mut v52[0x43] as *mut u32))) && ((*(&mut v52[v57 * 0xd + 0x44] as *mut u32) & 1 == 0 && (((v52[v57 * 0xd + 0x46] + v52[v57 * 0xd + 0x45]) as u64) <= v64 + v53)))) {
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
              }
            }
          }
          else {
            v7 = v40._0_8_ as *mut [u8; 16];
            if (v12._0_8_ as u64) <= 1 {
              v7 = &mut v40;
            }
            v46 = v25;
            if v83 <= 1 {
              v46 = &mut v25 as *mut *mut *mut *mut *mut *mut *mut u64;
            }
            v40._0_16_ = v22._0_16_;
            v57 = __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v46,v7,v57);
            v22._0_16_ = v40._0_16_;
            if v57 & 1 == 0 {
              /* kuna: unstructured goto to label_105c4d9f0 */ panic!("kuna: unstructured goto to label_105c4d9f0");
            }
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB1b_7storage16StorageAllocatorE4nextB1b_(a0);
            if *((a0 as i64 + 0xe8) as *mut u32) != 0 {
              v63 = *((a0 as i64 + 0xe8) as *mut u32) as u64 * 0x20;
              v52 = *((a0 as i64 + v63 + 0xe0) as *mut *mut i64);
              if (((*v52 == 1 && (v57 = *((a0 as i64 + v63 + 0xe8) as *mut u64), v57 < *(&mut v52[0x43] as *mut u32))) && (*(&mut v52[v57 * 0xd + 0x44] as *mut u32) & 1 == 0)) && (((v52[v57 * 0xd + 0x46] + v52[v57 * 0xd + 0x45]) as u64) <= v64 + v53)) {
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0xd0);
              }
            }
            if 2 <= (v69 as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v69 << 5,8);
            }
          }
        }
        v64 = *((a0 as i64 + 0x6a0) as *mut i64) + v64;
        *((a0 as i64 + 0x6a0) as *mut u64) = v64;
        if v68 <= v64 {
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB18_7storage16StorageAllocatorE4nextB18_(a0 as i64 + 0x2f0);
          *((a0 as i64 + 0x6a0) as *mut u64) = 0;
        }
        if v66 < (0x2 as *mut u32) {
          /* kuna: unstructured goto to label_105c4dbec */ panic!("kuna: unstructured goto to label_105c4dbec");
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,(v66 as i64) << 5,8);
// label_105c4dbec:
      if (0x2 as *mut u32) <= v96 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,(v96 as i64) << 5,8);
      }
      /* kuna: unstructured goto to label_105c4cc48 */ panic!("kuna: unstructured goto to label_105c4cc48");
    }
// label_105c4d06c:
    v51 = (v30[3] < v86) as u32;
    if v86 < v30[3] {
      v51 = 0xffffffff;
    }
    if v86 == v30[3] {
      v51 = v87 as u32 - v73 as u32;
      if v51 & 0xff == 0 {
        v57 = 0x10;
        if v87 == 0 {
          v57 = 0x14;
        }
        v43 = memcmp(&mut v33,&mut v34,v57);
        v51 = (0 < v43) as u32;
        if v43 <= -1 {
          v51 = 0xffffffff;
        }
      }
    }
    v57 = a2 & 0xffffffff;
    if v51 & 0xff != 0 {
      v62 = v51;
    }
    if 0x1 <= (v62 as u8) { // branch-flip
      if (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E22join_incoming_fragmentB7_(a0,&mut v35,v57,&mut v31,a3) & 1 != 0 || (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E20join_result_fragmentB7_(a0,v30,v57,&mut v31,a3,0) != 0)) {
// label_105c4d15c:
        if (0x2 as *mut u32) <= v96 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,(v96 as i64) << 5,8);
        }
        a1 = v31;
        if v83 <= 1 {
          /* kuna: unstructured goto to label_105c4cd38 */ panic!("kuna: unstructured goto to label_105c4cd38");
        }
        v46 = v25;
        v47 = v83;
        /* kuna: unstructured goto to label_105c4cd28 */ panic!("kuna: unstructured goto to label_105c4cd28");
      }
    }
    else if (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E20join_result_fragmentB7_(a0,v30,v57,&mut v31,a3,0) & 1 != 0 || (__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E22join_incoming_fragmentB7_(a0,&mut v35,v57,&mut v31,a3) & 1 != 0)) {
      /* kuna: unstructured goto to label_105c4d15c */ panic!("kuna: unstructured goto to label_105c4d15c");
    }
// label_105c4ddc8:
    if (0x2 as *mut u32) <= v96 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,(v96 as i64) << 5,8);
    }
  }
  else {
// label_105c4cc24:
    if __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtB7_7storage16StorageAllocatorB1b_B1b_E20join_result_fragmentB7_(a0,v30,v49,&mut v31,a3,0) & 1 != 0 {
// label_105c4cc48:
      if 2 <= v83 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v83 << 5,8);
      }
      v57 = a2 & 0xffffffff;
      a1 = v31;
      /* kuna: unstructured goto to label_105c4cd38 */ panic!("kuna: unstructured goto to label_105c4cd38");
    }
  }
  if v83 <= 1 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v83 << 5,8);
  return;
}