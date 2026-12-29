// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105082a6c
// Symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector8evaluate
// Demangled: <thread::item_projector::ItemProjector>::evaluate

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector8evaluate(mut a0: i64, mut a1: *mut (), mut a2: u64, mut a3: *mut i64, mut a4: *mut i64) -> u64 // return-dupe x3
{
  let mut v1: i32; // stack - 0x468 | w16
  let mut v2: u32; // stack - 0x85 | w8 | w9
  let mut v3: u8; // stack - 0x34f | stack - 0x478 | stack - 0x488 | stack - 0x490 | w10 | w6 | w8 | w9
  let mut v4: u64; // tmp
  let mut v5: i32; // tmp
  let mut v6: bool; // tmpzr | zr
  let mut v7: [u8; 16]; // q0 | stack - 0x1e0 | stack - 0x3b8 | stack - 0x3c0
  let mut v8: [u8; 16]; // q1 | stack - 0x1d0 | stack - 0x3a8 | stack - 0x3b0
  let mut v9: [u8; 16]; // d0 | d2 | d3 | q0 | q1 | q2 | stack - 0x120 | stack - 0x2e7 | stack - 0x2e8 | stack - 0x2ef | stack - 0x2f0 | stack - 0x450 | stack - 0xa0 | stack - 0xa8 | w8 | w9
  let mut v10: i64; // stack - 0x468 | x10 | x9
  let mut v11: [u8; 3]; // d0 | q0 | q1 | ram 0x1098a9780 | stack - 0x17f | stack - 0x180 | stack - 0x28e | stack - 0x290 | stack - 0x350 | stack - 0x500 | w10 | w8 | w9
  let mut v12: [u8; 16]; // q1 | stack - 0x17f | stack - 0x180
  let mut v13: [u8; 16]; // q1 | stack - 0x17f | stack - 0x180
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x168 | stack - 0x170
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x168 | stack - 0x170
  let mut v16: [u8; 16]; // q0 | q1 | ram 0x1098a9790 | stack - 0x510
  let mut v17: u64; // stack - 0x418 | x23 | x24
  let mut v18: [u8; 7]; // stack - 0x17f
  let mut v19: u8; // stack - 0x180 | w8
  let mut v20: i64; // d0 | stack - 0x290 | stack - 0x440 | x8
  let mut v21: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0x420 | stack - 0x500 | x23 | x24 | x25 | x26 | x9
  let mut v22: i64; // stack - 0x400 | stack - 0x4a0 | x8
  let mut v23: [u8; 8]; // q1 | stack - 0x350 | stack - 0x490 | w21 | w8 | w9
  let mut v24: *mut i64; // q1 | stack - 0x348
  let mut v25: i64; // d0 | stack - 0x270 | stack - 0x330
  let mut v26: [u8; 16]; // q0 | stack - 0x290 | stack - 0x2c0 | x9
  let mut v27: u64; // d0 | stack - 0x200 | stack - 0x3e0
  let mut v28: u32; // w0
  let mut v29: u32; // stack - 0x2d0 | stack - 0x468 | w0 | w10 | w12 | w20 | w21 | w8 | w9
  let mut v30: u32; // stack - 0x468 | w0 | w10 | w12 | w8
  let mut v31: i64; // stack - 0x4c0 | stack - 0x4d8 | x10 | x19 | x21 | x23 | x8 | x9
  let mut v32: *mut i64; // q0 | stack - 0x178 | stack - 0x438 | stack - 0x460 | stack - 0x520 | x14 | x19 | x20 | x22 | x24 | x26 | x28 | x8 | x9
  let mut v33: *mut i64; // stack - 0x478 | x19 | x26 | x8
  let mut v34: *mut u8; // stack - 0x4a0 | x1 | x20 | x21 | x23 | x8
  let mut v35: *mut u8; // x24 | x25 | x8
  let mut v36: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x498 | x22 | x8 | x9
  let mut v37: *mut [u8; 16]; // stack - 0x460 | x8
  let mut v38: u8; // b8 | d8 | h8 | s8 | stack - 0x2cc | stack - 0x4a0 | w10 | w20 | w28 | w8 | w9
  let mut v39: u8; // b8 | d8 | h8 | s8 | s9 | w9
  let mut v40: u8; // b8 | d8 | h8 | h9 | s8 | stack - 0x2f0 | stack - 0x450 | stack - 0x4a8 | stack - 0x4c0 | w10 | w20 | w27 | w8 | w9
  let mut v41: *mut i64; // d0 | stack - 0x178 | x10 | x19 | x22 | x26 | x8
  let mut v42: i64; // d0 | d1 | stack - 0x300 | stack - 0x450 | stack - 0x478 | stack - 0x4c8 | stack - 0x4e0 | x1 | x10 | x11 | x12 | x14 | x26 | x8 | x9
  let mut v43: i64; // d0 | stack - 0x3f0 | stack - 0x400 | stack - 0x470 | stack - 0x478 | stack - 0x4a0 | stack - 0x4d8 | x11 | x12 | x15 | x20 | x21 | x23 | x25 | x8 | x9
  let mut v44: *mut u8; // stack - 0x4a0 | x1 | x20 | x23 | x9
  let mut v45: *mut i64; // x20 | x23
  let mut v46: *mut i64; // x20
  let mut v47: *mut i64; // q0 | stack - 0x178 | stack - 0x438 | stack - 0x460 | stack - 0x520 | x14 | x20 | x24 | x9
  let mut v48: i64; // d9 | stack - 0x470 | x21 | x8
  let mut v49: u64; // d1 | stack - 0x468 | x14 | x15 | x21 | x23 | x25 | x26 | x27 | x8 | x9
  let mut v50: u64; // x21 | x23
  let mut v51: i64; // d1 | stack - 0x2f8 | stack - 0x4b8 | x10 | x21 | x24 | x9
  let mut v52: *mut i64; // q0 | stack - 0x178 | stack - 0x438 | stack - 0x460 | stack - 0x520 | x14 | x19 | x20 | x22 | x24 | x27 | x28 | x9
  let mut v53: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x498 | x22 | x9
  let mut v54: *mut i64; // x20 | x23 | x26
  let mut v55: u64; // d9 | stack - 0x420 | x0 | x19 | x24 | x25 | x26
  let mut v56: u64; // d0 | d1 | stack - 0x518 | x11 | x13 | x20 | x21 | x22 | x23 | x24 | x26 | x27 | x8
  let mut v57: u64; // stack - 0x470 | x12 | x24 | x25 | x26 | x8 | x9
  let mut v58: i64; // d0 | stack - 0x170 | stack - 0x280 | stack - 0x430 | stack - 0x450 | stack - 0x488 | x1 | x10 | x19 | x22 | x23 | x26 | x27 | x8 | x9
  let mut v59: i64; // d0 | d9 | stack - 0x3f0 | stack - 0x478 | stack - 0x4e8 | x15 | x19 | x21 | x23 | x26 | x27 | x9
  let mut v60: [u8; 16]; // d0 | q0
  let mut v61: u8; // b9 | d9 | s9
  let mut v62: u64; // d9
  let mut v63: u8; // d9 | h9
  let mut v64: u8; // h9 | stack - 0x2d8 | stack - 0x4a8 | stack - 0x4b0 | w20 | w21 | w22 | w23 | w8 | w9
  let mut v65: u8; // h9 | s9 | stack - 0x350 | w21 | w8
  let mut v66: u8; // d9 | s9
  let mut v67: u8; // s9 | stack - 0x4c8 | stack - 0x4d0 | w9
  let mut v68: u8; // d9 | s9
  let mut v69: u8; // s9
  let mut v70: u8; // d9
  let mut v71: u8; // d9
  let mut v72: u8; // d9
  let mut v73: u8; // d9
  let mut v74: u8; // d9
  let mut v75: u8; // d9
  let mut v76: u8; // d9
  let mut v77: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0x500 | x1:x0
  let mut v78: u64; // stack - 0x518 | x11
  let mut v79: i64; // d0 | stack - 0x510
  let mut v80: i64; // q0 | stack - 0x508
  let mut v81: i64; // d1 | stack - 0x500
  let mut v82: i64; // q1 | stack - 0x4f8
  let mut v83: i64; // stack - 0x168 | stack - 0x498 | x9
  let mut v84: i64; // stack - 0x460 | x8 | x9
  let mut v85: i64; // stack - 0x450 | x10 | x8
  let mut v86: *mut i64; // q0 | stack - 0x178 | stack - 0x438 | stack - 0x460 | stack - 0x520 | x14 | x20 | x24 | x27 | x9
  let mut v87: i64; // stack - 0x170 | stack - 0x280 | stack - 0x430 | stack - 0x488 | x8 | x9
  let mut v88: [u8; 16]; // d0 | q0 | q1 | ram 0x1098a9790 | stack - 0x410 | stack - 0x510 | x8
  let mut v89: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x498 | x22 | x8 | x9
  let mut v90: i64; // stack - 0x3f0 | x20 | x26 | x8
  let mut v91: u16; // stack - 0x2cb | stack - 0x3e4 | w8
  let mut v92: u8; // stack - 0x2c9 | stack - 0x3e2 | w8
  let mut v93: u64; // d0 | d1 | stack - 0x3e0
  let mut v94: u64; // q0 | q1 | stack - 0x3d8
  let mut v95: [u8; 16]; // d1 | q0 | q1 | stack - 0x340 | stack - 0x3d0
  let mut v96: i64; // d0 | stack - 0x330 | stack - 0x3c0
  let mut v97: i64; // q0 | stack - 0x328 | stack - 0x3b8
  let mut v98: i64; // d1 | stack - 0x320 | stack - 0x3b0
  let mut v99: i64; // q1 | stack - 0x318 | stack - 0x3a8
  let mut v100: u64; // d0 | d1 | stack - 0x310 | stack - 0x3a0
  let mut v101: u64; // q0 | q1 | stack - 0x308 | stack - 0x398
  let mut v102: i64; // d0 | d1 | stack - 0x300 | stack - 0x390
  let mut v103: i64; // q0 | q1 | stack - 0x2f8 | stack - 0x388
  let mut v104: u64; // d0 | stack - 0x2f0 | stack - 0x380
  let mut v105: u64; // q0 | stack - 0x2e8 | stack - 0x378
  let mut v106: u64; // d1 | stack - 0x2e0 | stack - 0x370
  let mut v107: u64; // q1 | stack - 0x2d8 | stack - 0x368
  let mut v108: u32; // stack - 0x2d0 | stack - 0x360 | w8
  let mut v109: [u8; 16]; // d0 | q0 | stack - 0x340 | stack - 0x3d0
  let mut v110: i64; // d0 | stack - 0x330 | stack - 0x3c0
  let mut v111: i64; // q0 | stack - 0x328 | stack - 0x3b8
  let mut v112: i64; // d1 | stack - 0x320 | stack - 0x3b0
  let mut v113: i64; // q1 | stack - 0x318 | stack - 0x3a8
  let mut v114: u64; // d1 | stack - 0x140 | stack - 0x310 | stack - 0x3a0
  let mut v115: u64; // q1 | stack - 0x138 | stack - 0x308 | stack - 0x398
  let mut v116: i64; // d0 | stack - 0x130 | stack - 0x300 | stack - 0x390 | stack - 0x478 | x8 | x9
  let mut v117: i64; // q0 | stack - 0x128 | stack - 0x2f8 | stack - 0x388 | x24
  let mut v118: u8; // stack - 0x2f0 | stack - 0x450 | w8 | w9
  let mut v119: [u8; 7]; // stack - 0x2ef
  let mut v120: u8; // stack - 0x2e8
  let mut v121: [u8; 7]; // stack - 0x2e7
  let mut v122: u8; // stack - 0x2e0
  let mut v123: i32; // stack - 0x2df | w13
  let mut v124: [u8; 3]; // stack - 0x2db
  let mut v125: u64; // q1 | stack - 0x108 | stack - 0x2d8 | stack - 0x368 | w23
  let mut v126: u32; // stack - 0x2d0 | stack - 0x360 | w20 | w8
  let mut v127: u8; // stack - 0x2cc | w28
  let mut v128: u16; // stack - 0x2cb | stack - 0x3e4 | w8
  let mut v129: u8; // stack - 0x2c9 | stack - 0x3e2 | w8
  let mut v130: [u8; 16]; // q1 | stack - 0x280 | stack - 0x2b0
  let mut v131: u8; // stack - 0x2a0
  let mut v132: [u8; 13]; // q0 | stack - 0x28d
  let mut v133: [u8; 16]; // q0 | q1 | ram 0x1098a9790 | stack - 0x170 | stack - 0x280 | stack - 0x340 | stack - 0x510 | x8
  let mut v134: i64; // q0 | stack - 0x268 | stack - 0x328
  let mut v135: i64; // d1 | stack - 0x260 | stack - 0x320
  let mut v136: i64; // q1 | stack - 0x258 | stack - 0x318
  let mut v137: u64; // d1 | stack - 0x250 | stack - 0x310
  let mut v138: u64; // q1 | stack - 0x248 | stack - 0x308
  let mut v139: i64; // d0 | stack - 0x240 | stack - 0x300
  let mut v140: i64; // q0 | stack - 0x238 | stack - 0x2f8
  let mut v141: u64; // d0 | stack - 0x230
  let mut v142: u64; // q0 | stack - 0x228
  let mut v143: u64; // d1 | stack - 0x220
  let mut v144: u64; // q1 | stack - 0x218 | stack - 0x2d8
  let mut v145: u64; // stack - 0x210 | x8
  let mut v146: u64; // q0 | stack - 0x1f8 | stack - 0x3d8
  let mut v147: u64; // d1 | stack - 0x1f0 | stack - 0x3d0
  let mut v148: u64; // q1 | stack - 0x1e8 | stack - 0x3c8
  let mut v149: u64; // d0 | stack - 0x1c0 | stack - 0x3a0
  let mut v150: u64; // q0 | stack - 0x1b8 | stack - 0x398
  let mut v151: i64; // d1 | stack - 0x1b0 | stack - 0x390
  let mut v152: i64; // q1 | stack - 0x1a8 | stack - 0x388
  let mut v153: u64; // d0 | stack - 0x1a0 | stack - 0x380
  let mut v154: u64; // q0 | stack - 0x198 | stack - 0x378
  let mut v155: u64; // d1 | stack - 0x190 | stack - 0x370
  let mut v156: u64; // q1 | stack - 0x188 | stack - 0x368
  let mut v157: [u8; 7]; // stack - 0x17f
  let mut v158: *mut i64; // d0 | q0 | q1 | stack - 0x178 | stack - 0x348 | stack - 0x438 | stack - 0x460 | x10 | x14
  let mut v159: i64; // d0 | q0 | stack - 0x170 | stack - 0x280 | stack - 0x340 | stack - 0x430 | x8
  let mut v160: i64; // d1 | d2 | q0 | stack - 0x168 | stack - 0x338 | stack - 0xf0 | x9
  let mut v161: i64; // d0 | d1 | q1 | q2 | stack - 0x160 | stack - 0x330 | stack - 0xe8
  let mut v162: i64; // d2 | d3 | q0 | q1 | stack - 0x158 | stack - 0x328 | stack - 0xe0
  let mut v163: i64; // d1 | d2 | q2 | q3 | stack - 0x150 | stack - 0x320 | stack - 0xd8
  let mut v164: i64; // d2 | d4 | q1 | q2 | stack - 0x148 | stack - 0x318 | stack - 0xd0
  let mut v165: [u8; 16]; // d1 | d3 | q1 | q2 | q3 | q4 | stack - 0x138 | stack - 0x140 | stack - 0x308 | stack - 0x310 | stack - 0xc0 | stack - 0xc8
  let mut v166: [u8; 16]; // d0 | d1 | d2 | q0 | q1 | q3 | stack - 0x128 | stack - 0x130 | stack - 0x2f8 | stack - 0x300 | stack - 0x478 | stack - 0xb0 | stack - 0xb8 | x24 | x8 | x9
  let mut v167: [u8; 16]; // d1 | q1 | q2 | q3 | stack - 0x108 | stack - 0x110 | stack - 0x2d8 | stack - 0x2db | stack - 0x2df | stack - 0x2e0 | stack - 0x90 | stack - 0x98 | w13 | x8 | x9
  let mut v168: *mut i64; // stack - 0x100 | w9 | x8 | x9
  let mut v169: u64; // stack - 0xf8 | x11
  let mut v170: i64; // d1 | d2 | stack - 0x168 | stack - 0xf0
  let mut v171: i64; // q1 | q2 | stack - 0x160 | stack - 0xe8
  let mut v172: i64; // d2 | d3 | stack - 0x158 | stack - 0xe0
  let mut v173: i64; // q2 | q3 | stack - 0x150 | stack - 0xd8
  let mut v174: i64; // d2 | d4 | stack - 0x148 | stack - 0xd0
  let mut v175: i64; // q2 | q4 | stack - 0x140 | stack - 0xc8
  let mut v176: i64; // d1 | d3 | stack - 0x138 | stack - 0xc0
  let mut v177: i64; // q1 | q3 | stack - 0x130 | stack - 0xb8
  let mut v178: i64; // d1 | d2 | stack - 0x128 | stack - 0xb0
  let mut v179: i64; // q1 | q2 | stack - 0x120 | stack - 0xa8
  let mut v180: i64; // d2 | d3 | stack - 0x118 | stack - 0xa0
  let mut v181: i64; // q2 | q3 | stack - 0x110 | stack - 0x98
  let mut v182: i64; // stack - 0x108 | stack - 0x90 | x8 | x9
  let mut v183: u32; // stack - 0x85 | stack - 0x88 | w8
  let mut v184: [u8; 3]; // stack - 0x84
  
  v55 = *((a1 as i64 + 0x40) as *mut u64);
  if __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(v55,a2) != 0 {
    v77 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v55,a2);
    v34 = SUB168(v77,8);
    if SUB168(v77,0) & 1 != 0 {
      v3 = *(&mut a3[4] as *mut u8);
      __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6locate(&mut v19,a0,*((a1 as i64 + 0x40) as *mut u64),*((a1 as i64 + 0x48) as *mut u64),a3,v34,v3);
      v47 = v158;
      v20 = CONCAT71(v157,v19);
      v86 = v158;
      v83 = v160;
      v87 = v159;
      v52 = *a3 as *mut i64;
      v57 = a3[1];
      v41 = &mut v52[1];
      v58 = *v52;
      v85 = a3[3];
      v44 = v34;
      if v85 != 0 {
        v56 = CONCAT17(-(0 <= v58),CONCAT16(-(b'\0' <= (((v58 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v58 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v58 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v58 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v58 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v58 as u64) >> 8) as u8)),-(b'\0' <= (v58 as u8))))))))) & 0x8080808080808080;
        if v159 != 0 { // branch-flip
          v43 = v159 * 0x2b8;
          v32 = v52;
          v33 = v41;
          v58 = v85;
          loop {
            while v56 == 0 {
              v54 = &mut v33[1];
              v59 = *v33;
              v32 = &mut v32[-0x88];
              v56 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8))))))))) & 0x8080808080808080;
              v33 = v54;
            }
            v49 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
            v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
            v5 = ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) as i32;
            v38 = *((v32 as i64 + -v5 as i64 * 0x88 + -4) as *mut u8);
            v44 = (v38 as u64) as *mut u8;
            v1 = *(&mut v32[-v5 as i64 * 0x11 + -1] as *mut i32);
            v40 = *(&mut v32[-v5 as i64 * 0x11 + -0x11] as *mut u8);
            if v40 != 2 { // branch-flip
              v35 = (v47 as i64 + 0x214) as *mut u8;
              v59 = v43;
              while  {
                (((*v35 != v38 || (*(&mut v35[-4] as *mut i32) != v1)) || (v35[-0x84] != v40)) || (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v35[-0x7c],&mut v32[-v5 as i64 * 0x11 + -0x10]) & 1 == 0))
              } {
                v35 = &mut v35[0x2b8];
                v59 -= 0x2b8;
                if v59 == 0 {
                  /* kuna: unstructured goto to label_105082efc */ panic!("kuna: unstructured goto to label_105082efc");
                }
              }
            }
            else {
              v64 = *(&mut v32[-v5 as i64 * 0x11 + -2] as *mut u8);
              v40 = *(&mut v32[-v5 as i64 * 0x11 + -5] as *mut u8);
              v42 = v32[-v5 as i64 * 0x11 + -7];
              v51 = v32[-v5 as i64 * 0x11 + -6];
              v67 = *((v32 as i64 + -v5 as i64 * 0x88 + -0x87) as *mut u8);
              v59 = 0;
              if v40 & 1 != 0 { // branch-flip
                v31 = *((v32 as i64 + -v5 as i64 * 0x88 + -0x1f) as *mut i64);
                v48 = *((v32 as i64 + -v5 as i64 * 0x88 + -0x27) as *mut i64);
                while  {
                  ((((*((v47 as i64 + v59 + 0x214) as *mut u8) != v38 || (*((v47 as i64 + v59 + 0x210) as *mut i32) != v1)) || (*((v47 as i64 + v59 + 400) as *mut u8) != 0x2)) || (((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v47 as i64 + v59 + 0x198,&mut v32[-v5 as i64 * 0x11 + -0x10]) == 0 || (*((v47 as i64 + v59 + 0x208) as *mut u8) != v64)) || ((*((v47 as i64 + v59 + 0x1e8) as *mut i64) != v51 || ((*((v47 as i64 + v59 + 0x1f0) as *mut u8) != v40 || (*((v47 as i64 + v59 + 0x1f9) as *mut i64) != v31 || *((v47 as i64 + v59 + 0x1f1) as *mut i64) != v48)))))))) || ((*((v47 as i64 + v59 + 0x1e0) as *mut i64) != v42 || (*((v47 as i64 + v59 + 0x191) as *mut u8) != v67))))
                } {
                  v59 += 0x2b8;
                  if v43 == v59 {
                    /* kuna: unstructured goto to label_105082efc */ panic!("kuna: unstructured goto to label_105082efc");
                  }
                }
              }
              else {
                while  {
                  (((((*((v47 as i64 + v59 + 0x214) as *mut u8) != v38 || (*((v47 as i64 + v59 + 0x210) as *mut i32) != v1)) || (*((v47 as i64 + v59 + 400) as *mut u8) != 0x2)) || (((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v47 as i64 + v59 + 0x198,&mut v32[-v5 as i64 * 0x11 + -0x10]) == 0 || (*((v47 as i64 + v59 + 0x208) as *mut u8) != v64)) || ((*((v47 as i64 + v59 + 0x1e8) as *mut i64) != v51 || ((*((v47 as i64 + v59 + 0x1f0) as *mut u8) != v40 || ((*((v47 as i64 + v59 + 0x1f1) as *mut i64) != *((v32 as i64 + -v5 as i64 * 0x88 + -0x27) as *mut i64) || *((v47 as i64 + v59 + 0x1f9) as *mut i64) != *((v32 as i64 + -v5 as i64 * 0x88 + -0x1f) as *mut i64)) || *((v47 as i64 + v59 + 0x201) as *mut i32) != *((v32 as i64 + -v5 as i64 * 0x88 + -0x17) as *mut i32))))))))) || (*((v47 as i64 + v59 + 0x1e0) as *mut i64) != v42)) || (*((v47 as i64 + v59 + 0x191) as *mut u8) != v67))
                } {
                  v59 += 0x2b8;
                  if v43 == v59 {
                    /* kuna: unstructured goto to label_105082efc */ panic!("kuna: unstructured goto to label_105082efc");
                  }
                }
              }
            }
            v56 = v56 - 1 & v56;
            v58 -= 1;
            if !(v58 != 0) {
              break;
            }
          }
        }
        else {
          if v56 == 0 {
            v32 = v41;
            loop {
              v33 = &mut v32[1];
              v58 = *v32;
              v32 = v33;
              if !(CONCAT17(-(0 <= v58),CONCAT16(-(b'\0' <= (((v58 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v58 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v58 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v58 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v58 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v58 as u64) >> 8) as u8)),-(b'\0' <= (v58 as u8))))))))) & 0x8080808080808080 == 0) {
                break;
              }
            }
          }
// label_105082efc:
          if v3 == b'\0' {
            __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6locate(&mut v19,a0,*((a1 as i64 + 0x40) as *mut u64),*((a1 as i64 + 0x48) as *mut u64),a3,v34,1);
            v11._1_7_ = v157;
            v11[0] = v19;
            v132._5_8_ = v158 as u64;
            v83 = v160;
            v133._0_8_ = v159;
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v20);
            if v20 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v20 * 0x2b8,8);
            }
            v20 = v11._0_8_;
            v86 = v132._5_8_ as *mut i64;
            v87 = v133._0_8_;
          }
        }
      }
      v47 = v86;
      v16 = dat_1098a9790;
      v77 = dat_1098a9780;
      v21._0_16_ = dat_1098a9780;
      v88._0_16_ = dat_1098a9790;
      v22 = 0;
      v89 = 0x8 as *mut [u8; 16];
      v90 = 0;
      if v87 != 0 {
        v58 = 0;
        v33 = &mut v86[v87 * 0x57];
        v84 = *a4;
        v32 = v86;
// label_105082fd4:
        if v85 != 0 {
          v157 = 0;
          v19 = b'\0';
          __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32[0x32],&mut v19);
          v44 = core::ptr::null_mut__;
          v56 = *((v32 as i64 + 0x214) as *mut u8) as u64 ^ ((v157 >> 0x33) as u64 | CONCAT71(v157,v19) << 5);
          v34 = ((*(&mut v32[0x42] as *mut u32) as u64 ^ (v56 * 0x517cc1b727220a95 >> 0x3b | v56 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95) as *mut u8;
          v38 = ((v34 as u64) >> 0x39) as u8;
          loop {
            v49 = v34 as u64 & v57;
            v55 = *((v52 as i64 + v49) as *mut u64);
            v40 = ((v55 as u64) >> 8) as u8;
            v65 = ((v55 as u64) >> 0x10) as u8;
            v39 = ((v55 as u64) >> 0x18) as u8;
            v61 = ((v55 as u64) >> 0x20) as u8;
            v63 = ((v55 as u64) >> 0x28) as u8;
            v66 = ((v55 as u64) >> 0x30) as u8;
            v68 = ((v55 as u64) >> 0x38) as u8;
            v56 = CONCAT17(-(v68 == v38),CONCAT16(-(v66 == v38),CONCAT15(-(v63 == v38),CONCAT14(-(v61 == v38),CONCAT13(-(v39 == v38),CONCAT12(-(v65 == v38),CONCAT11(-(v40 == v38),-(v55 as u8 == v38)))))))) & 0x8080808080808080;
            while v56 != 0 {
              v50 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
              v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
              if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(&mut v32[0x32],&mut v52[(v49 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v57) * -0x11 + -0x11]) & 1 != 0 {
                v157 = 0;
                v19 = b'\0';
                __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32[0x32],&mut v19);
                v18 = v157;
                v38 = *((v32 as i64 + 0x214) as *mut u8);
                v43 = CONCAT71(v157,v19);
                v29 = *(&mut v32[0x42] as *mut u32);
                v56 = v29 as u64;
                if v88._0_8_ != 0 { // branch-flip
                  v40 = v38;
                }
                else {
                  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTRNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBV_(v21,1,&mut v22,1);
                  v40 = *((v32 as i64 + 0x214) as *mut u8);
                  v29 = *(&mut v32[0x42] as *mut u32);
                }
                v49 = v38 as u64 ^ ((v18 >> 0x33) as u64 | v43 << 5);
                v34 = ((v56 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95) as *mut u8;
                v55 = v21._0_8_;
                v17 = v21._8_8_;
                v65 = ((v34 as u64) >> 0x38) as u8;
                v39 = v65 >> 1;
                v38 = *(&mut v32[0x32] as *mut u8);
                v44 = (v38 as u64) as *mut u8;
                if v38 != 2 {
                  v6 = 0;
                  v43 = 0;
                  v49 = v34 as u64 & v21._8_8_;
                  v59 = *((v21._0_8_ + v49) as *mut i64);
                  v56 = CONCAT17(-(((v59 as u64) >> 0x38) as u8 == v39),CONCAT16(-(((v59 as u64) >> 0x30) as u8 == v39),CONCAT15(-(((v59 as u64) >> 0x28) as u8 == v39),CONCAT14(-(((v59 as u64) >> 0x20) as u8 == v39),CONCAT13(-(((v59 as u64) >> 0x18) as u8 == v39),CONCAT12(-(((v59 as u64) >> 0x10) as u8 == v39),CONCAT11(-(((v59 as u64) >> 8) as u8 == v39),-(v59 as u8 == v39))))))));
                  /* kuna: unstructured goto to label_1050833a8 */ panic!("kuna: unstructured goto to label_1050833a8");
                }
                v6 = 0;
                v43 = 0;
                v64 = *(&mut v32[0x41] as *mut u8);
                v38 = *(&mut v32[0x3e] as *mut u8);
                v59 = *((v32 as i64 + 0x1f1) as *mut i64);
                v42 = *((v32 as i64 + 0x1f9) as *mut i64);
                v51 = v32[0x3d];
                v31 = v32[0x3c];
                v67 = *((v32 as i64 + 0x191) as *mut u8);
                /* kuna: unstructured goto to label_10508315c */ panic!("kuna: unstructured goto to label_10508315c");
              }
              v56 = v56 - 1 & v56;
            }
            if NEON_umaxv(CONCAT17(-(v68 == 0xff),CONCAT16(-(v66 == 0xff),CONCAT15(-(v63 == 0xff),CONCAT14(-(v61 == 0xff),CONCAT13(-(v39 == 0xff),CONCAT12(-(v65 == 0xff),CONCAT11(-(v40 == 0xff),-(v55 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v44 = &mut v44[8];
            v34 = &mut v44[v49];
          }
        }
        v29 = 1;
        v43 = *((a0 + 0x16c8) as *mut i64);
        v30 = v29;
        /* kuna: unstructured goto to label_105083648 */ panic!("kuna: unstructured goto to label_105083648");
      }
// label_105083cb8:
      if v85 != 0 {
        v58 = *v52;
        v57 = CONCAT17(-(0 <= v58),CONCAT16(-(b'\0' <= (((v58 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v58 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v58 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v58 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v58 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v58 as u64) >> 8) as u8)),-(b'\0' <= (v58 as u8))))))))) & 0x8080808080808080;
        v58 = *a4;
        loop {
          while v57 == 0 {
            v32 = &mut v41[1];
            v43 = *v41;
            v52 = &mut v52[-0x88];
            v57 = CONCAT17(-(0 <= v43),CONCAT16(-(b'\0' <= (((v43 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v43 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v43 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v43 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v43 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v43 as u64) >> 8) as u8)),-(b'\0' <= (v43 as u8))))))))) & 0x8080808080808080;
            v41 = v32;
          }
          v56 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
          v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
          v1 = ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) as i32;
          if v88._8_8_ != 0 {
            v157 = 0;
            v19 = b'\0';
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v52[-v1 as i64 * 0x11 + -0x11],&mut v19);
            v43 = 0;
            v56 = *((v52 as i64 + -v1 as i64 * 0x88 + -4) as *mut u8) as u64 ^ ((v157 >> 0x33) as u64 | CONCAT71(v157,v19) << 5);
            v56 = (*(&mut v52[-v1 as i64 * 0x11 + -1] as *mut u32) as u64 ^ (v56 * 0x517cc1b727220a95 >> 0x3b | v56 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v55 = v21._0_8_;
            v17 = v21._8_8_;
            v38 = (v56 >> 0x39) as u8;
            loop {
              v56 &= v17;
              v62 = *((v55 + v56) as *mut u64);
              v40 = ((v62 as u64) >> 8) as u8;
              v65 = ((v62 as u64) >> 0x10) as u8;
              v39 = ((v62 as u64) >> 0x18) as u8;
              v61 = ((v62 as u64) >> 0x20) as u8;
              v63 = ((v62 as u64) >> 0x28) as u8;
              v66 = ((v62 as u64) >> 0x30) as u8;
              v68 = ((v62 as u64) >> 0x38) as u8;
              v49 = CONCAT17(-(v68 == v38),CONCAT16(-(v66 == v38),CONCAT15(-(v63 == v38),CONCAT14(-(v61 == v38),CONCAT13(-(v39 == v38),CONCAT12(-(v65 == v38),CONCAT11(-(v40 == v38),-(v62 as u8 == v38)))))))) & 0x8080808080808080;
              if v49 != 0 {
                v3 = *((v52 as i64 + -v1 as i64 * 0x88 + -4) as *mut u8);
                loop {
                  v50 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                  v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                  v34 = *((v55 + (v56 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v17) * -8 + -8) as *mut *mut u8);
                  if ((v3 == v34[0x84] && (*(&mut v52[-v1 as i64 * 0x11 + -1] as *mut i32) == *(&mut v34[0x80] as *mut i32))) && (v64 = *(&mut v52[-v1 as i64 * 0x11 + -0x11] as *mut u8), v64 == *v34)) {
                    v29 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v52[-v1 as i64 * 0x11 + -0x10],&mut v34[8]);
                    if (v64 != 0x2 || (v29 == 0)) {
                      v30 = 0;
                      if v64 != 0x2 {
                        v30 = v29;
                      }
                      if v30 & 1 != 0 {
                        /* kuna: unstructured goto to label_105083e4c */ panic!("kuna: unstructured goto to label_105083e4c");
                      }
                    }
                    else if (*(&mut v52[-v1 as i64 * 0x11 + -2] as *mut u8) == v34[0x78] && ((v52[-v1 as i64 * 0x11 + -6] == *(&mut v34[0x58] as *mut i64) && (*(&mut v52[-v1 as i64 * 0x11 + -5] as *mut u8) == v34[0x60])))) {
                      if *(&mut v52[-v1 as i64 * 0x11 + -5] as *mut u8) != b'\0' { // branch-flip
                        if *((v52 as i64 + -v1 as i64 * 0x88 + -0x1f) as *mut i64) == *(&mut v34[0x69] as *mut i64) && *((v52 as i64 + -v1 as i64 * 0x88 + -0x27) as *mut i64) == *(&mut v34[0x61] as *mut i64) {
// label_105083df0:
                          if (v52[-v1 as i64 * 0x11 + -7] == *(&mut v34[0x50] as *mut i64) && (*((v52 as i64 + -v1 as i64 * 0x88 + -0x87) as *mut u8) == v34[1])) {
                            /* kuna: unstructured goto to label_105083e4c */ panic!("kuna: unstructured goto to label_105083e4c");
                          }
                        }
                      }
                      else if (*((v52 as i64 + -v1 as i64 * 0x88 + -0x27) as *mut i64) == *(&mut v34[0x61] as *mut i64) && *((v52 as i64 + -v1 as i64 * 0x88 + -0x1f) as *mut i64) == *(&mut v34[0x69] as *mut i64)) && *((v52 as i64 + -v1 as i64 * 0x88 + -0x17) as *mut i32) == *(&mut v34[0x71] as *mut i32) {
                        /* kuna: unstructured goto to label_105083df0 */ panic!("kuna: unstructured goto to label_105083df0");
                      }
                    }
                  }
                  v49 = v49 - 1 & v49;
                  if !(v49 != 0) {
                    break;
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(v68 == 0xff),CONCAT16(-(v66 == 0xff),CONCAT15(-(v63 == 0xff),CONCAT14(-(v61 == 0xff),CONCAT13(-(v39 == 0xff),CONCAT12(-(v65 == 0xff),CONCAT11(-(v40 == 0xff),-(v62 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v43 += 8;
              v56 += v43;
            }
          }
          if (v58 == 0 && ((*((a0 + 0x1438) as *mut i64) != 0 || (((*((a0 + 0x17d8) as *mut u64) <= 1 && (*((a0 + 0x17e0) as *mut i64) == 0)) && (*((a0 + 0x17e8) as *mut i64) == 0)))))) {
            /* kuna: unstructured goto to label_105084598 */ panic!("kuna: unstructured goto to label_105084598");
          }
          v56 = *((a1 as i64 + 0x38) as *mut u64);
          __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6remove(a0,a1,&mut v52[-v1 as i64 * 0x11 + -0x11]);
          if v56 < *((a1 as i64 + 0x38) as *mut u64) {
            v58 -= (v58 != 0) as u64;
            *a4 = v58;
          }
// label_105083e4c:
          v57 = v57 - 1 & v57;
          v85 -= 1;
          if !(v85 != 0) {
            break;
          }
        }
      }
      v36 = v89;
      v43 = v22;
      v58 = v87;
      v52 = v86;
      if v90 != 0 {
        v37 = (v89 as i64 + v90 * 0x88) as *mut [u8; 16];
        v59 = v87 * 0x2b8;
        v53 = v89;
// label_105084434:
        v104 = *(v53[6] as *mut u64);
        v105 = *(&mut v53[6][8] as *mut u64);
        v106 = *(v53[7] as *mut u64);
        v107 = *(&mut v53[7][8] as *mut u64);
        v108 = *(v53[8] as *mut u32);
        v96 = *(v53[2] as *mut i64);
        v97 = *(&mut v53[2][8] as *mut i64);
        v98 = *(v53[3] as *mut i64);
        v99 = *(&mut v53[3][8] as *mut i64);
        v100 = *(v53[4] as *mut u64);
        v101 = *(&mut v53[4][8] as *mut u64);
        v102 = *(v53[5] as *mut i64);
        v103 = *(&mut v53[5][8] as *mut i64);
        v93 = *(*v53 as *mut u64);
        v94 = *(&mut (*v53)[8] as *mut u64);
        v95._0_16_ = v53[1];
        v38 = v53[8][4];
        v91 = *(&mut v53[8][5] as *mut u16);
        v92 = v53[8][7];
        if v38 != 2 {
          v119 = ((v104 as u64) >> 8) as [u8; 7];
          v118 = v104 as u8;
          v121 = ((v105 as u64) >> 8) as [u8; 7];
          v120 = v105 as u8;
          v124 = ((v106 as u64) >> 0x28) as [u8; 3];
          v123 = ((v106 as u64) >> 8) as i32;
          v122 = v106 as u8;
          v23._0_16_ = *v53;
          v109._0_16_ = v95._0_16_;
          v110 = v96;
          v111 = v97;
          v112 = v98;
          v113 = v99;
          v114 = v100;
          v115 = v101;
          v116 = v102;
          v117 = v103;
          v125 = v107;
          v126 = v108;
          v127 = v38;
          v128 = v91;
          v129 = v92;
          if *((a0 + 0x16c8) as *mut i64) != 0 {
            v157 = 0;
            v19 = b'\0';
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v23,&mut v19);
            v29 = v126;
            v42 = 0;
            v57 = v38 as u64 ^ ((v157 >> 0x33) as u64 | CONCAT71(v157,v19) << 5);
            v57 = (v126 as u64 ^ (v57 * 0x517cc1b727220a95 >> 0x3b | v57 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v56 = *((a0 + 0x16b8) as *mut u64);
            v51 = *((a0 + 0x16b0) as *mut i64);
            v40 = (v57 >> 0x39) as u8;
            loop {
              v57 &= v56;
              v55 = *((v51 + v57) as *mut u64);
              v65 = ((v55 as u64) >> 8) as u8;
              v39 = ((v55 as u64) >> 0x10) as u8;
              v61 = ((v55 as u64) >> 0x18) as u8;
              v63 = ((v55 as u64) >> 0x20) as u8;
              v66 = ((v55 as u64) >> 0x28) as u8;
              v68 = ((v55 as u64) >> 0x30) as u8;
              v70 = ((v55 as u64) >> 0x38) as u8;
              v49 = CONCAT17(-(v70 == v40),CONCAT16(-(v68 == v40),CONCAT15(-(v66 == v40),CONCAT14(-(v63 == v40),CONCAT13(-(v61 == v40),CONCAT12(-(v39 == v40),CONCAT11(-(v65 == v40),-(v55 as u8 == v40)))))))) & 0x8080808080808080;
              if v49 != 0 {
                loop {
                  v50 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                  v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                  if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(v23,v51 + (v57 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v56) * -0x3d8 + -0x3d8) & 1 != 0 {
                    v40 = v118;
                    v51 = v117;
                    v42 = v116;
                    if v58 == 0 {
                      /* kuna: unstructured goto to label_1050841a4 */ panic!("kuna: unstructured goto to label_1050841a4");
                    }
                    v65 = v23[0];
                    v35 = (v52 as i64 + 0x214) as *mut u8;
                    v31 = v59;
                    if v23[0] != 2 {
                      /* kuna: unstructured goto to label_105084080 */ panic!("kuna: unstructured goto to label_105084080");
                    }
                    v31 = 0;
                    v64 = v125 as u8;
                    v10 = CONCAT17(v122,v121);
                    v48 = CONCAT17(v120,v119);
                    v3 = v23[1];
                    /* kuna: unstructured goto to label_1050840ec */ panic!("kuna: unstructured goto to label_1050840ec");
                  }
                  v49 = v49 - 1 & v49;
                  if !(v49 != 0) {
                    break;
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(v70 == 0xff),CONCAT16(-(v68 == 0xff),CONCAT15(-(v66 == 0xff),CONCAT14(-(v63 == 0xff),CONCAT13(-(v61 == 0xff),CONCAT12(-(v39 == 0xff),CONCAT11(-(v65 == 0xff),-(v55 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v42 += 8;
              v57 += v42;
            }
          }
          /* kuna: unstructured goto to label_10508451c */ panic!("kuna: unstructured goto to label_10508451c");
        }
        /* kuna: unstructured goto to label_10508452c */ panic!("kuna: unstructured goto to label_10508452c");
      }
// label_10508452c:
      if v43 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v43 * 0x88,8);
      }
      if (v21._8_8_ != 0 && (v58 = v21._8_8_ * 9 + 0x11, v58 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21._0_8_ + v21._8_8_ * -8 + -8,v58,8);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v20);
      if v20 == 0 {
        return 1;
      }
      v55 = 1;
      v47 = v86;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v20 * 0x2b8,8); // return-dupe
      return v55;
    }
  }
  v58 = a3[3];
  if v58 != 0 {
    a3 = *a3 as *mut i64;
    v52 = &mut a3[1];
    v43 = *a3;
    v57 = CONCAT17(-(0 <= v43),CONCAT16(-(b'\0' <= (((v43 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v43 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v43 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v43 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v43 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v43 as u64) >> 8) as u8)),-(b'\0' <= (v43 as u8))))))))) & 0x8080808080808080;
    v43 = *a4;
    loop {
      while v57 == 0 {
        v41 = &mut v52[1];
        v59 = *v52;
        a3 = &mut a3[-0x88];
        v57 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8))))))))) & 0x8080808080808080;
        v52 = v41;
      }
      if (v43 == 0 && ((*((a0 + 0x1438) as *mut i64) != 0 || (((*((a0 + 0x17d8) as *mut u64) <= 1 && (*((a0 + 0x17e0) as *mut i64) == 0)) && (*((a0 + 0x17e8) as *mut i64) == 0)))))) {
        return 0;
      }
      v56 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
      v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
      v49 = *((a1 as i64 + 0x38) as *mut u64);
      __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6remove(a0,a1,&mut a3[-(((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) as i32) as i64 * 0x11 + -0x11]);
      if v49 < *((a1 as i64 + 0x38) as *mut u64) {
        v43 -= (v43 != 0) as u64;
        *a4 = v43;
      }
      v57 = v57 - 1 & v57;
      v58 -= 1;
      if !(v58 != 0) {
        break;
      }
    }
  }
  return 1;
// label_10508315c:
  v44 = (v34 as u64 & v17) as *mut u8;
  v48 = *((v55 + v44 as i64) as *mut i64);
  v61 = v48 as u8;
  v63 = ((v48 as u64) >> 8) as u8;
  v66 = ((v48 as u64) >> 0x10) as u8;
  v68 = ((v48 as u64) >> 0x18) as u8;
  v70 = ((v48 as u64) >> 0x20) as u8;
  v72 = ((v48 as u64) >> 0x28) as u8;
  v74 = ((v48 as u64) >> 0x30) as u8;
  v76 = ((v48 as u64) >> 0x38) as u8;
  v56 = CONCAT17(-(v76 == v39),CONCAT16(-(v74 == v39),CONCAT15(-(v72 == v39),CONCAT14(-(v70 == v39),CONCAT13(-(v68 == v39),CONCAT12(-(v66 == v39),CONCAT11(-(v63 == v39),-(v61 == v39)))))))) & 0x8080808080808080;
  if v56 != 0 {
    if v38 & 1 != 0 { // branch-flip
      loop {
        v49 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
        v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
        v34 = *((v55 + (0xffffffffffffffff - (&mut v44[(LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3] as u64 & v17)) * 8) as *mut *mut u8);
        if (((v40 == v34[0x84] as u8 && (v29 == *(&mut v34[0x80] as *mut u32))) && (((*v34 == 0x2 && ((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v32[0x33],&mut v34[8]) != 0 && (v64 == v34[0x78])))) && ((v51 == *(&mut v34[0x58] as *mut i64) && (((v34[0x60] as u8 == v38 && (v42 == *(&mut v34[0x69] as *mut i64) && v59 == *(&mut v34[0x61] as *mut i64))) && (v31 == *(&mut v34[0x50] as *mut i64))))))))) && (v67 == v34[1])) {
          /* kuna: unstructured goto to label_10508348c */ panic!("kuna: unstructured goto to label_10508348c");
        }
        v56 = v56 - 1 & v56;
        if !(v56 != 0) {
          break;
        }
      }
    }
    else {
      loop {
        v49 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
        v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
        v34 = *((v55 + (0xffffffffffffffff - (&mut v44[(LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3] as u64 & v17)) * 8) as *mut *mut u8);
        if ((((v40 == v34[0x84] as u8 && (v29 == *(&mut v34[0x80] as *mut u32))) && ((*v34 == 0x2 && ((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v32[0x33],&mut v34[8]) != 0 && (v64 == v34[0x78])))))) && (v51 == *(&mut v34[0x58] as *mut i64))) && ((((v34[0x60] as u8 == v38 && ((*((v32 as i64 + 0x1f1) as *mut i64) == *(&mut v34[0x61] as *mut i64) && *((v32 as i64 + 0x1f9) as *mut i64) == *(&mut v34[0x69] as *mut i64)) && *((v32 as i64 + 0x201) as *mut i32) == *(&mut v34[0x71] as *mut i32))) && (v31 == *(&mut v34[0x50] as *mut i64))) && (v67 == v34[1])))) {
          /* kuna: unstructured goto to label_10508348c */ panic!("kuna: unstructured goto to label_10508348c");
        }
        v56 = v56 - 1 & v56;
        if !(v56 != 0) {
          break;
        }
      }
    }
  }
  v56 = v78;
  if v6 {
// label_105083358:
    if NEON_umaxv(CONCAT17(-(v76 == 0xff),CONCAT16(-(v74 == 0xff),CONCAT15(-(v72 == 0xff),CONCAT14(-(v70 == 0xff),CONCAT13(-(v68 == 0xff),CONCAT12(-(v66 == 0xff),CONCAT11(-(v63 == 0xff),-(v61 == 0xff)))))))),1) & 1 != 0 {
      /* kuna: unstructured goto to label_1050835fc */ panic!("kuna: unstructured goto to label_1050835fc");
    }
    v6 = 1;
    v78 = v56;
  }
  else {
    v56 = CONCAT17(-(v48 < 0),CONCAT16(-((v74 as u8) < b'\0'),CONCAT15(-((v72 as u8) < b'\0'),CONCAT14(-((v70 as u8) < b'\0'),CONCAT13(-((v68 as u8) < b'\0'),CONCAT12(-((v66 as u8) < b'\0'),CONCAT11(-((v63 as u8) < b'\0'),-((v61 as u8) < b'\0'))))))));
    if v56 != 0 {
      v56 = (v56 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v56 & 0x5555555555555555) << 1;
      v56 = (v56 & 0xcccccccccccccccc) >> 2 | (v56 & 0x3333333333333333) << 2;
      v56 = (v56 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v56 & 0xf0f0f0f0f0f0f0f) << 4;
      v56 = (v56 & 0xff00ff00ff00ff00) >> 8 | (v56 & 0xff00ff00ff00ff) << 8;
      v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
      v56 = &mut v44[(LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3] as u64 & v17;
      /* kuna: unstructured goto to label_105083358 */ panic!("kuna: unstructured goto to label_105083358");
    }
    v6 = 0;
  }
  v43 += 8;
  v34 = &mut v44[v43];
  /* kuna: unstructured goto to label_10508315c */ panic!("kuna: unstructured goto to label_10508315c");
// label_1050833a8:
  v56 &= 0x8080808080808080;
  if v56 != 0 {
    loop {
      v50 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
      v35 = *((v55 + (0xffffffffffffffff - (v49 + ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) & v17)) * 8) as *mut *mut u8);
      if ((v40 == v35[0x84] && (v29 == *(&mut v35[0x80] as *mut u32))) && ((*v35 == v38 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v32[0x33],&mut v35[8]) & 1 != 0)))) {
        /* kuna: unstructured goto to label_10508348c */ panic!("kuna: unstructured goto to label_10508348c");
      }
      v56 = v56 - 1 & v56;
      if !(v56 != 0) {
        break;
      }
    }
  }
  v64 = ((v59 as u64) >> 8) as u8;
  v67 = ((v59 as u64) >> 0x10) as u8;
  v69 = ((v59 as u64) >> 0x18) as u8;
  v71 = ((v59 as u64) >> 0x20) as u8;
  v73 = ((v59 as u64) >> 0x28) as u8;
  v75 = ((v59 as u64) >> 0x30) as u8;
  v56 = v78;
  if v6 {
// label_105083444:
    if NEON_umaxv(CONCAT17(-(((v59 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(v75 == 0xff),CONCAT15(-(v73 == 0xff),CONCAT14(-(v71 == 0xff),CONCAT13(-(v69 == 0xff),CONCAT12(-(v67 == 0xff),CONCAT11(-(v64 == 0xff),-(v59 as u8 == 0xff)))))))),1) & 1 != 0 {
      /* kuna: unstructured goto to label_1050835fc */ panic!("kuna: unstructured goto to label_1050835fc");
    }
    v6 = 1;
    v78 = v56;
  }
  else {
    v56 = CONCAT17(-(v59 < 0),CONCAT16(-(v75 < b'\0'),CONCAT15(-(v73 < b'\0'),CONCAT14(-(v71 < b'\0'),CONCAT13(-(v69 < b'\0'),CONCAT12(-(v67 < b'\0'),CONCAT11(-(v64 < b'\0'),-((v59 as u8) < b'\0'))))))));
    if v56 != 0 {
      v56 = (v56 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v56 & 0x5555555555555555) << 1;
      v56 = (v56 & 0xcccccccccccccccc) >> 2 | (v56 & 0x3333333333333333) << 2;
      v56 = (v56 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v56 & 0xf0f0f0f0f0f0f0f) << 4;
      v56 = (v56 & 0xff00ff00ff00ff00) >> 8 | (v56 & 0xff00ff00ff00ff) << 8;
      v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
      v56 = v49 + ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) & v17;
      /* kuna: unstructured goto to label_105083444 */ panic!("kuna: unstructured goto to label_105083444");
    }
    v6 = 0;
  }
  v43 += 8;
  v49 = v43 + v49 & v17;
  v59 = *((v55 + v49) as *mut i64);
  v56 = CONCAT17(-(((v59 as u64) >> 0x38) as u8 == v39),CONCAT16(-(((v59 as u64) >> 0x30) as u8 == v39),CONCAT15(-(((v59 as u64) >> 0x28) as u8 == v39),CONCAT14(-(((v59 as u64) >> 0x20) as u8 == v39),CONCAT13(-(((v59 as u64) >> 0x18) as u8 == v39),CONCAT12(-(((v59 as u64) >> 0x10) as u8 == v39),CONCAT11(-(((v59 as u64) >> 8) as u8 == v39),-(v59 as u8 == v39))))))));
  /* kuna: unstructured goto to label_1050833a8 */ panic!("kuna: unstructured goto to label_1050833a8");
// label_10508348c:
  v29 = 0;
  v43 = *((a0 + 0x16c8) as *mut i64);
  v30 = v29;
  /* kuna: unstructured goto to label_105083648 */ panic!("kuna: unstructured goto to label_105083648");
// label_1050835fc:
  v49 = *((v55 + v56) as *mut u8) as u64;
  if b'\0' <= *((v55 + v56) as *mut u8) {
    v43 = *(v55 as *mut i64);
    v56 = CONCAT17(-(v43 < 0),CONCAT16(-((((v43 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v43 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v43 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v43 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v43 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v43 as u64) >> 8) as u8) < b'\0'),-((v43 as u8) < b'\0'))))))));
    v56 = (v56 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v56 & 0x5555555555555555) << 1;
    v56 = (v56 & 0xcccccccccccccccc) >> 2 | (v56 & 0x3333333333333333) << 2;
    v56 = (v56 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v56 & 0xf0f0f0f0f0f0f0f) << 4;
    v56 = (v56 & 0xff00ff00ff00ff00) >> 8 | (v56 & 0xff00ff00ff00ff) << 8;
    v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
    v56 = (LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3;
    v49 = *((v55 + v56) as *mut u8) as u64;
  }
  v29 = 0;
  v65 >>= 1;
  *((v55 + v56) as *mut u8) = v65;
  *((v55 + (v56 - 8 & v17) + 8) as *mut u8) = v65;
  v88._0_8_ -= v49 & 1;
  v88._8_8_ += 1;
  *((v55 + (0xffffffffffffffff - v56) * 8) as *mut *mut i64) = &mut v32[0x32];
  v43 = *((a0 + 0x16c8) as *mut i64);
  v30 = 0;
// label_105083648:
  if v43 != 0 {
    v157 = 0;
    v19 = b'\0';
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32[0x32],&mut v19);
    v44 = core::ptr::null_mut__;
    v56 = *((v32 as i64 + 0x214) as *mut u8) as u64 ^ ((v157 >> 0x33) as u64 | CONCAT71(v157,v19) << 5);
    v49 = (*(&mut v32[0x42] as *mut u32) as u64 ^ (v56 * 0x517cc1b727220a95 >> 0x3b | v56 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v50 = *((a0 + 0x16b8) as *mut u64);
    v43 = *((a0 + 0x16b0) as *mut i64);
    v38 = (v49 >> 0x39) as u8;
    v49 &= v50;
    v55 = *((v43 + v49) as *mut u64);
    v56 = CONCAT17(-(((v55 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v55 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v55 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v55 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v55 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v55 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v55 as u64) >> 8) as u8 == v38),-(v55 as u8 == v38)))))))) & 0x8080808080808080;
    loop {
      if v56 == 0 {
        if NEON_umaxv(CONCAT17(-(((v55 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v55 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v55 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v55 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v55 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v55 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v55 as u64) >> 8) as u8 == 0xff),-(v55 as u8 == 0xff)))))))),1) & 1 == 0 {
          v44 = &mut v44[8];
          v49 = &mut v44[v49] as u64 & v50;
          v55 = *((v43 + v49) as *mut u64);
          v56 = CONCAT17(-(((v55 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v55 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v55 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v55 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v55 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v55 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v55 as u64) >> 8) as u8 == v38),-(v55 as u8 == v38)))))))) & 0x8080808080808080;
          continue;
        }
        v38 = 1;
        if v29 == 0 {
          /* kuna: unstructured goto to label_1050837bc */ panic!("kuna: unstructured goto to label_1050837bc");
        }
        /* kuna: unstructured goto to label_105082fc0 */ panic!("kuna: unstructured goto to label_105082fc0");
      }
      v4 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v59 = v43 + (v49 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v50) * -0x3d8;
      if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(&mut v32[0x32],v59 + -0x3d8) & 1 != 0 {
        v64 = *((v59 + -0x244) as *mut u8);
        v34 = (v59 + -0x2c8) as *mut u8;
        v44 = core::ptr::null_mut__;
        if v64 != 0x2 {
          v44 = v34;
        }
        if (v83 != 0 && (v58 == 0)) {
          v38 = 0;
          v30 = v29;
          /* kuna: unstructured goto to label_1050835ac */ panic!("kuna: unstructured goto to label_1050835ac");
        }
        if *((v32 as i64 + 0x29c) as *mut u8) != 0x2 {
          if v64 == 0x2 {
            v38 = 0;
            v44 = core::ptr::null_mut__;
            /* kuna: unstructured goto to label_1050837bc */ panic!("kuna: unstructured goto to label_1050837bc");
          }
          if (v64 == *((v32 as i64 + 0x29c) as *mut u8) && (*((v59 + -0x248) as *mut i32) == *(&mut v32[0x53] as *mut i32))) {
            v64 = *v34;
            if v64 != *(&mut v32[0x43] as *mut u8) {
              v38 = 0;
              v44 = v34;
              /* kuna: unstructured goto to label_1050837bc */ panic!("kuna: unstructured goto to label_1050837bc");
            }
            v28 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v59 + -0x2c0,&mut v32[0x44]);
            v30 = v28;
            if v64 == 0x2 {
              v30 = 0;
            }
            if v64 != 0x2 || v28 == 0 {
              /* kuna: unstructured goto to label_1050835e8 */ panic!("kuna: unstructured goto to label_1050835e8");
            }
            if ((*((v59 + -0x250) as *mut u8) == *(&mut v32[0x52] as *mut u8) && (*((v59 + -0x270) as *mut i64) == v32[0x4e])) && (*((v59 + -0x268) as *mut u8) == *(&mut v32[0x4f] as *mut u8))) {
              if *((v59 + -0x268) as *mut u8) != b'\0' { // branch-flip
                if *((v59 + -0x25f) as *mut i64) == *((v32 as i64 + 0x281) as *mut i64) && *((v59 + -0x267) as *mut i64) == *((v32 as i64 + 0x279) as *mut i64) {
// label_10508378c:
                  if *((v59 + -0x278) as *mut i64) == v32[0x4d] {
                    v30 = (*((v59 + -0x2c7) as *mut u8) == *((v32 as i64 + 0x219) as *mut u8)) as u32;
                    /* kuna: unstructured goto to label_1050835e8 */ panic!("kuna: unstructured goto to label_1050835e8");
                  }
                }
              }
              else if (*((v59 + -0x267) as *mut i64) == *((v32 as i64 + 0x279) as *mut i64) && *((v59 + -0x25f) as *mut i64) == *((v32 as i64 + 0x281) as *mut i64)) && *((v59 + -599) as *mut i32) == *((v32 as i64 + 0x289) as *mut i32) {
                /* kuna: unstructured goto to label_10508378c */ panic!("kuna: unstructured goto to label_10508378c");
              }
            }
          }
// label_1050837b8:
          v38 = 0;
          v44 = v34;
          /* kuna: unstructured goto to label_1050837bc */ panic!("kuna: unstructured goto to label_1050837bc");
        }
        if v64 != 0x2 {
          /* kuna: unstructured goto to label_1050837b8 */ panic!("kuna: unstructured goto to label_1050837b8");
        }
        v30 = 1;
// label_1050835e8:
        if v29 & v30 != 0 {
          /* kuna: unstructured goto to label_105082fc0 */ panic!("kuna: unstructured goto to label_105082fc0");
        }
        v38 = 0;
        /* kuna: unstructured goto to label_1050837bc */ panic!("kuna: unstructured goto to label_1050837bc");
      }
      v56 = v56 - 1 & v56;
    }
  }
  v38 = 1;
// label_1050835ac:
  if v30 != 0 {
    /* kuna: unstructured goto to label_105082fc0 */ panic!("kuna: unstructured goto to label_105082fc0");
  }
// label_1050837bc:
  if (v84 == 0 && ((*((a0 + 0x1438) as *mut i64) != 0 || (((*((a0 + 0x17d8) as *mut u64) <= 1 && (*((a0 + 0x17e0) as *mut i64) == 0)) && (*((a0 + 0x17e8) as *mut i64) == 0)))))) {
    /* kuna: unstructured goto to label_105084598 */ panic!("kuna: unstructured goto to label_105084598");
  }
  if ((v44 != core::ptr::null_mut__) & (v38 ^ 1)) as bool {
    if ((*((v32 as i64 + 0x29c) as *mut u8) != 0x2 && (v44[0x84] == *((v32 as i64 + 0x29c) as *mut u8))) && ((*(&mut v44[0x80] as *mut i32) == *(&mut v32[0x53] as *mut i32) && (v64 = *v44, v64 == *(&mut v32[0x43] as *mut u8))))) {
      v29 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v44[8],&mut v32[0x44]);
      if (v64 != 0x2 || (v29 == 0)) {
        v30 = 0;
        if v64 != 0x2 {
          v30 = v29;
        }
        if v30 & 1 != 0 {
          /* kuna: unstructured goto to label_105083940 */ panic!("kuna: unstructured goto to label_105083940");
        }
      }
      else if (v44[0x78] == *(&mut v32[0x52] as *mut u8) && ((*(&mut v44[0x58] as *mut i64) == v32[0x4e] && (v44[0x60] == *(&mut v32[0x4f] as *mut u8))))) {
        if v44[0x60] != b'\0' { // branch-flip
          if *(&mut v44[0x69] as *mut i64) == *((v32 as i64 + 0x281) as *mut i64) && *(&mut v44[0x61] as *mut i64) == *((v32 as i64 + 0x279) as *mut i64) {
// label_105083c74:
            if (*(&mut v44[0x50] as *mut i64) == v32[0x4d] && (v44[1] == *((v32 as i64 + 0x219) as *mut u8))) {
              /* kuna: unstructured goto to label_105083940 */ panic!("kuna: unstructured goto to label_105083940");
            }
          }
        }
        else if (*(&mut v44[0x61] as *mut i64) == *((v32 as i64 + 0x279) as *mut i64) && *(&mut v44[0x69] as *mut i64) == *((v32 as i64 + 0x281) as *mut i64)) && *(&mut v44[0x71] as *mut i32) == *((v32 as i64 + 0x289) as *mut i32) {
          /* kuna: unstructured goto to label_105083c74 */ panic!("kuna: unstructured goto to label_105083c74");
        }
      }
    }
    v43 = v90;
    v158 = *(&mut v44[8] as *mut *mut i64);
    v157 = ((*(v44 as *mut u64) as u64) >> 8) as [u8; 7];
    v19 = *(v44 as *mut u64) as u8;
    v159 = *(&mut v44[0x10] as *mut i64);
    v160 = *(&mut v44[0x18] as *mut i64);
    v161 = *(&mut v44[0x20] as *mut i64);
    v162 = *(&mut v44[0x28] as *mut i64);
    v163 = *(&mut v44[0x30] as *mut i64);
    v164 = *(&mut v44[0x38] as *mut i64);
    v165._0_16_ = *(&mut v44[0x40] as *mut [u8; 16]);
    v166._0_16_ = *(&mut v44[0x50] as *mut [u8; 16]);
    v9._0_16_ = *(&mut v44[0x60] as *mut [u8; 16]);
    v167._0_16_ = *(&mut v44[0x70] as *mut [u8; 16]);
    v168 = *(&mut v44[0x80] as *mut *mut i64);
    if v90 == v22 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruEE8grow_oneCsd3o7nXBhynO_6thread(&mut v22);
    }
    v36 = (v89 as i64 + v43 * 0x88) as *mut [u8; 16];
    *(v36[6] as *mut u64) = v9._0_8_;
    *(&mut v36[6][8] as *mut u64) = v9._8_8_;
    *(v36[7] as *mut u64) = v167._0_8_;
    *(&mut v36[7][8] as *mut u64) = v167._8_8_;
    *(v36[8] as *mut *mut i64) = v168;
    *(v36[2] as *mut i64) = v161;
    *(&mut v36[2][8] as *mut i64) = v162;
    *(v36[3] as *mut i64) = v163;
    *(&mut v36[3][8] as *mut i64) = v164;
    *(v36[4] as *mut u64) = v165._0_8_;
    *(&mut v36[4][8] as *mut u64) = v165._8_8_;
    *(v36[5] as *mut u64) = v166._0_8_;
    *(&mut v36[5][8] as *mut u64) = v166._8_8_;
    v12._1_7_ = v157;
    v12[0] = v19;
    v12._8_8_ = v158 as u64;
    v14._8_8_ = v160;
    v14._0_8_ = v159;
    *v36 = v12._0_16_;
    v36[1] = v14._0_16_;
    v90 = v43 + 1;
  }
// label_105083940:
  if *((a0 + 0x17a8) as *mut i64) != 0 {
    v157 = 0;
    v19 = b'\0';
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v32[0x32],&mut v19);
    v43 = 0;
    v56 = *((v32 as i64 + 0x214) as *mut u8) as u64 ^ ((v157 >> 0x33) as u64 | CONCAT71(v157,v19) << 5);
    v49 = (*(&mut v32[0x42] as *mut u32) as u64 ^ (v56 * 0x517cc1b727220a95 >> 0x3b | v56 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v50 = *((a0 + 0x1798) as *mut u64);
    v59 = *((a0 + 0x1790) as *mut i64);
    v38 = (v49 >> 0x39) as u8;
    v49 &= v50;
    v55 = *((v59 + v49) as *mut u64);
    v56 = CONCAT17(-(((v55 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v55 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v55 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v55 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v55 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v55 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v55 as u64) >> 8) as u8 == v38),-(v55 as u8 == v38)))))))) & 0x8080808080808080;
// label_1050839b8:
    if v56 == 0 {
      /* kuna: unstructured goto to label_1050839f4 */ panic!("kuna: unstructured goto to label_1050839f4");
    }
    v4 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
    v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
    v42 = v59 + (v49 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v50) * -0xa8;
    if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(&mut v32[0x32],v42 + -0xa8) & 1 == 0 {
      v56 = v56 - 1 & v56;
      /* kuna: unstructured goto to label_1050839b8 */ panic!("kuna: unstructured goto to label_1050839b8");
    }
    v43 = *((v42 + -8) as *mut i64);
    if v43 == 0 {
      /* kuna: unstructured goto to label_105083adc */ panic!("kuna: unstructured goto to label_105083adc");
    }
    v54 = *((v42 + -0x20) as *mut *mut i64);
    v59 = *v54;
    v56 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8)))))))));
    v45 = v54;
    loop {
      v56 &= 0x8080808080808080;
      v45 = &mut v45[1];
      if v56 != 0 {
        break;
      }
      v59 = *v45;
      v56 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8)))))))));
      v54 = &mut v54[-0x88];
    }
    v49 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
    v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
    v1 = ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) as i32;
    v158 = v54[-v1 as i64 * 0x11 + -0x10] as *mut i64;
    v157 = ((v54[-v1 as i64 * 0x11 + -0x11] as u64) >> 8) as [u8; 7];
    v19 = v54[-v1 as i64 * 0x11 + -0x11] as u8;
    v159 = v54[-v1 as i64 * 0x11 + -0xf];
    v160 = v54[-v1 as i64 * 0x11 + -0xe];
    v161 = v54[-v1 as i64 * 0x11 + -0xd];
    v162 = v54[-v1 as i64 * 0x11 + -0xc];
    v163 = v54[-v1 as i64 * 0x11 + -0xb];
    v164 = v54[-v1 as i64 * 0x11 + -10];
    v165._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -9] as *mut [u8; 16]);
    v166._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -7] as *mut [u8; 16]);
    v9._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -5] as *mut [u8; 16]);
    v167._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -3] as *mut [u8; 16]);
    v168 = CONCAT44(v168._4_4_,*(&mut v54[-v1 as i64 * 0x11 + -1] as *mut u32)) as *mut i64;
    v64 = *((v54 as i64 + -v1 as i64 * 0x88 + -4) as *mut u8);
    v11[2] = *((v54 as i64 + -v1 as i64 * 0x88 + -1) as *mut u8);
    v11._0_2_ = *((v54 as i64 + -v1 as i64 * 0x88 + -3) as *mut u16);
    if v64 == 0x2 {
      /* kuna: unstructured goto to label_105083adc */ panic!("kuna: unstructured goto to label_105083adc");
    }
    v56 = v56 - 1 & v56;
    v59 = v90;
    loop {
      if v59 == v22 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v22,v59,v43,8,0x88);
      }
      v36 = (v89 as i64 + v59 * 0x88) as *mut [u8; 16];
      *(v36[6] as *mut u64) = v9._0_8_;
      *(&mut v36[6][8] as *mut u64) = v9._8_8_;
      *(v36[7] as *mut u64) = v167._0_8_;
      *(&mut v36[7][8] as *mut u64) = v167._8_8_;
      *(v36[8] as *mut u32) = v168._0_4_;
      *(v36[2] as *mut i64) = v161;
      *(&mut v36[2][8] as *mut i64) = v162;
      *(v36[3] as *mut i64) = v163;
      *(&mut v36[3][8] as *mut i64) = v164;
      *(v36[4] as *mut u64) = v165._0_8_;
      *(&mut v36[4][8] as *mut u64) = v165._8_8_;
      *(v36[5] as *mut u64) = v166._0_8_;
      *(&mut v36[5][8] as *mut u64) = v166._8_8_;
      v13._1_7_ = v157;
      v13[0] = v19;
      v13._8_8_ = v158 as u64;
      v15._8_8_ = v160;
      v15._0_8_ = v159;
      *v36 = v13._0_16_;
      v36[1] = v15._0_16_;
      v36[8][4] = v64;
      *(&mut v36[8][5] as *mut u16) = v11._0_2_;
      v36[8][7] = v11[2];
      v59 += 1;
      v43 -= 1;
      v90 = v59;
      if v43 == 0 {
        break;
      }
      while v56 == 0 {
        v46 = &mut v45[1];
        v42 = *v45;
        v54 = &mut v54[-0x88];
        v56 = CONCAT17(-(0 <= v42),CONCAT16(-(b'\0' <= (((v42 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v42 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v42 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v42 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v42 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v42 as u64) >> 8) as u8)),-(b'\0' <= (v42 as u8))))))))) & 0x8080808080808080;
        v45 = v46;
      }
      v49 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
      v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
      v1 = ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) as i32;
      v56 = v56 - 1 & v56;
      v158 = v54[-v1 as i64 * 0x11 + -0x10] as *mut i64;
      v157 = ((v54[-v1 as i64 * 0x11 + -0x11] as u64) >> 8) as [u8; 7];
      v19 = v54[-v1 as i64 * 0x11 + -0x11] as u8;
      v159 = v54[-v1 as i64 * 0x11 + -0xf];
      v160 = v54[-v1 as i64 * 0x11 + -0xe];
      v161 = v54[-v1 as i64 * 0x11 + -0xd];
      v162 = v54[-v1 as i64 * 0x11 + -0xc];
      v163 = v54[-v1 as i64 * 0x11 + -0xb];
      v164 = v54[-v1 as i64 * 0x11 + -10];
      v165._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -9] as *mut [u8; 16]);
      v166._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -7] as *mut [u8; 16]);
      v9._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -5] as *mut [u8; 16]);
      v167._0_16_ = *(&mut v54[-v1 as i64 * 0x11 + -3] as *mut [u8; 16]);
      v168 = CONCAT44(v168._4_4_,*(&mut v54[-v1 as i64 * 0x11 + -1] as *mut u32)) as *mut i64;
      v64 = *((v54 as i64 + -v1 as i64 * 0x88 + -4) as *mut u8);
      v11[2] = *((v54 as i64 + -v1 as i64 * 0x88 + -1) as *mut u8);
      v11._0_2_ = *((v54 as i64 + -v1 as i64 * 0x88 + -3) as *mut u16);
      if !(v64 != 0x2) {
        break;
      }
    }
  }
// label_105083adc:
  v44 = *((a1 as i64 + 0x38) as *mut *mut u8);
  __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector6report(a0,a1,v32,v3);
  if v44 < *((a1 as i64 + 0x38) as *mut *mut u8) {
    v84 -= (v84 != 0) as u64;
    *a4 = v84;
  }
// label_105082fc0:
  v32 = &mut v32[0x57];
  v58 += 1;
  if v32 == v33 {
    /* kuna: unstructured goto to label_105083cb8 */ panic!("kuna: unstructured goto to label_105083cb8");
  }
  /* kuna: unstructured goto to label_105082fd4 */ panic!("kuna: unstructured goto to label_105082fd4");
// label_1050839f4:
  if NEON_umaxv(CONCAT17(-(((v55 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v55 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v55 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v55 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v55 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v55 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v55 as u64) >> 8) as u8 == 0xff),-(v55 as u8 == 0xff)))))))),1) & 1 == 0 {
    v43 += 8;
    v49 = v49 + v43 & v50;
    v55 = *((v59 + v49) as *mut u64);
    v56 = CONCAT17(-(((v55 as u64) >> 0x38) as u8 == v38),CONCAT16(-(((v55 as u64) >> 0x30) as u8 == v38),CONCAT15(-(((v55 as u64) >> 0x28) as u8 == v38),CONCAT14(-(((v55 as u64) >> 0x20) as u8 == v38),CONCAT13(-(((v55 as u64) >> 0x18) as u8 == v38),CONCAT12(-(((v55 as u64) >> 0x10) as u8 == v38),CONCAT11(-(((v55 as u64) >> 8) as u8 == v38),-(v55 as u8 == v38)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_1050839b8 */ panic!("kuna: unstructured goto to label_1050839b8");
  }
  /* kuna: unstructured goto to label_105083adc */ panic!("kuna: unstructured goto to label_105083adc");
  loop {
    v35 = &mut v35[0x2b8];
    v31 -= 0x2b8;
    if v31 == 0 {
      break;
    }
// label_105084080:
    if ((*v35 == v38 && (*(&mut v35[-4] as *mut u32) == v29)) && ((v35[-0x84] == v65 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v35[-0x7c],&mut v24) & 1 != 0)))) {
      /* kuna: unstructured goto to label_10508451c */ panic!("kuna: unstructured goto to label_10508451c");
    }
  }
  /* kuna: unstructured goto to label_1050841a4 */ panic!("kuna: unstructured goto to label_1050841a4");
// label_1050840ec:
  loop {
    if (((((*((v52 as i64 + v31 + 0x214) as *mut u8) == v38 && (*((v52 as i64 + v31 + 0x210) as *mut u32) == v29)) && (*((v52 as i64 + v31 + 400) as *mut u8) == 0x2)) && ((__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v52 as i64 + v31 + 0x198,&mut v24) != 0 && (*((v52 as i64 + v31 + 0x208) as *mut u8) == v64)))) && (*((v52 as i64 + v31 + 0x1e8) as *mut i64) == v51)) && (*((v52 as i64 + v31 + 0x1f0) as *mut u8) == v40)) {
      v41 = (v52 as i64 + v31 + 0x1f1) as *mut i64;
      if v40 & 1 != 0 { // branch-flip
        if *((v52 as i64 + v31 + 0x1f9) as *mut i64) == v10 && *v41 == v48 {
// label_10508417c:
          if (*((v52 as i64 + v31 + 0x1e0) as *mut i64) == v42 && (*((v52 as i64 + v31 + 0x191) as *mut u8) == v3)) {
            /* kuna: unstructured goto to label_10508451c */ panic!("kuna: unstructured goto to label_10508451c");
          }
        }
      }
      else if (*v41 == CONCAT17(v120,v119) && *((v52 as i64 + v31 + 0x1f9) as *mut i64) == CONCAT17(v122,v121)) && *((v52 as i64 + v31 + 0x201) as *mut i32) == v123 {
        /* kuna: unstructured goto to label_10508417c */ panic!("kuna: unstructured goto to label_10508417c");
      }
    }
    v31 += 0x2b8;
    if !(v59 - v31 != 0) {
      break;
    }
  }
// label_1050841a4:
  v9._1_7_ = v119;
  v9[0] = v118;
  v9[8] = v120;
  v9._9_7_ = v121;
  v167._1_4_ = v123;
  v167[0] = v122;
  v167._5_3_ = v124;
  v167._8_8_ = v125;
  v168 = CONCAT17(v129,CONCAT25(v128,CONCAT14(v127,v126))) as *mut i64;
  v161 = v110;
  v162 = v111;
  v163 = v112;
  v164 = v113;
  v166._8_8_ = v117;
  v166._0_8_ = v116;
  v165._8_8_ = v115;
  v165._0_8_ = v114;
  v157 = SUB167(v23._0_16_,1);
  v19 = SUB161(v23._0_16_,0);
  v158 = v24;
  v159 = v109._0_8_;
  v160 = v109._8_8_;
  v11._0_16_ = v77;
  v133._0_16_ = v16;
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v11,1,&mut v25,1);
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v11,&mut v19);
  v26._0_16_ = v11._0_16_;
  v130._0_16_ = v133._0_16_;
  v131 = 1;
  if __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector8evaluate(a0,a1,v23,v26,a4) & 1 == 0 {
    v141 = CONCAT71(v119,v118);
    v142 = CONCAT71(v121,v120);
    v143 = CONCAT35(v124,CONCAT41(v123,v122));
    v144 = v125;
    v145 = CONCAT17(v129,CONCAT25(v128,CONCAT14(v127,v126)));
    v25 = v110;
    v134 = v111;
    v135 = v112;
    v136 = v113;
    v137 = v114;
    v138 = v115;
    v139 = v116;
    v140 = v117;
    v11._0_16_ = v23._0_16_;
    v133._0_16_ = v109._0_16_;
    v149 = v100;
    v150 = v101;
    v151 = v102;
    v152 = v103;
    v153 = v104;
    v154 = v105;
    v155 = v106;
    v156 = v107;
    v27 = v93;
    v146 = v94;
    v147 = v95._0_8_;
    v148 = v95._8_8_;
    v7._8_8_ = v97;
    v7._0_8_ = v96;
    v8._8_8_ = v99;
    v8._0_8_ = v98;
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread14item_projector10DirtyGroupINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB1W_(&mut v19,a0 + 0x1690,&mut v27);
    if v19 != 0xff { // branch-flip
      v2 = *((((&mut v19 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32);
      v184 = ((v2 as u32) >> 8) as [u8; 3];
      v183._0_3_ = *((&mut v19 as u64 | 1) as *mut u32) as [u8; 3];
      v183._3_1_ = v2 as u8;
      v178 = v166._8_8_;
      v179 = v9._0_8_;
      v180 = v9._8_8_;
      v181 = v167._0_8_;
      v182 = v167._8_8_;
      v170 = v160;
      v171 = v161;
      v172 = v162;
      v173 = v163;
      v174 = v164;
      v175 = v165._0_8_;
      v176 = v165._8_8_;
      v177 = v166._0_8_;
      v41 = *v168 as *mut i64;
      v57 = v168[1];
      v56 = v57 & v169;
      v42 = *((v41 as i64 + v56) as *mut i64);
      v49 = CONCAT17(-(v42 < 0),CONCAT16(-((((v42 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v42 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v42 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v42 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v42 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v42 as u64) >> 8) as u8) < b'\0'),-((v42 as u8) < b'\0'))))))));
      if v49 == 0 {
        v42 = 8;
        loop {
          v56 = v56 + v42 & v57;
          v51 = *((v41 as i64 + v56) as *mut i64);
          v49 = CONCAT17(-(v51 < 0),CONCAT16(-((((v51 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v51 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v51 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v51 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v51 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v51 as u64) >> 8) as u8) < b'\0'),-((v51 as u8) < b'\0'))))))));
          v42 += 8;
          if !(v49 == 0) {
            break;
          }
        }
      }
      v49 = (v49 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v49 & 0x5555555555555555) << 1;
      v49 = (v49 & 0xcccccccccccccccc) >> 2 | (v49 & 0x3333333333333333) << 2;
      v49 = (v49 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v49 & 0xf0f0f0f0f0f0f0f) << 4;
      v49 = (v49 & 0xff00ff00ff00ff00) >> 8 | (v49 & 0xff00ff00ff00ff) << 8;
      v49 = (v49 & 0xffff0000ffff0000) >> 0x10 | (v49 & 0xffff0000ffff) << 0x10;
      v49 = v56 + ((LZCOUNT(v49 >> 0x20 | v49 << 0x20) as u64) >> 3) & v57;
      v56 = *((v41 as i64 + v49) as *mut u8) as u64;
      if b'\0' <= *((v41 as i64 + v49) as *mut u8) {
        v42 = *v41;
        v56 = CONCAT17(-(v42 < 0),CONCAT16(-((((v42 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v42 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v42 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v42 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v42 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v42 as u64) >> 8) as u8) < b'\0'),-((v42 as u8) < b'\0'))))))));
        v56 = (v56 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v56 & 0x5555555555555555) << 1;
        v56 = (v56 & 0xcccccccccccccccc) >> 2 | (v56 & 0x3333333333333333) << 2;
        v56 = (v56 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v56 & 0xf0f0f0f0f0f0f0f) << 4;
        v56 = (v56 & 0xff00ff00ff00ff00) >> 8 | (v56 & 0xff00ff00ff00ff) << 8;
        v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
        v49 = (LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3;
        v56 = *((v41 as i64 + v49) as *mut u8) as u64;
      }
      v38 = (v169 >> 0x38) as u8;
      *((v41 as i64 + v49) as *mut u8) = v38 >> 1;
      *((v41 as i64 + (v49 - 8 & v57) + 8) as *mut u8) = v38 >> 1;
      v41 = &mut v41[v49 * -0x15];
      v41[-0xc] = v165._8_8_;
      v41[-0xb] = v166._0_8_;
      v41[-10] = v166._8_8_;
      v41[-9] = v9._0_8_;
      v41[-8] = v9._8_8_;
      v41[-7] = v167._0_8_;
      v41[-0x14] = v158 as i64;
      v41[-0x13] = v159;
      v41[-0x12] = v160;
      v41[-0x11] = v161;
      *(&mut v41[-0x15] as *mut u8) = v19;
      *((v41 as i64 + -0xa7) as *mut u32) = v183;
      *((v41 as i64 + -0xa4) as *mut u32) = v2;
      v41[-6] = v167._8_8_;
      v41[-0x10] = v162;
      v41[-0xf] = v163;
      v41[-0xe] = v164;
      v41[-0xd] = v165._0_8_;
      v79 = SUB168(v16,0);
      v80 = SUB168(v16,8);
      v81 = SUB168(v77,0);
      v82 = SUB168(v77,8);
      v41[-5] = v81;
      v41[-4] = v82;
      v41[-3] = v79;
      v41[-2] = v80;
      *(&mut v41[-1] as *mut u8) = 0;
      v60._0_8_ = v168[2] - (v56 & 1);
      v60._8_8_ = v168[3] + 1;
      *(&mut v168[2] as *mut [u8; 16]) = v60._0_16_;
    }
    else {
      v41 = v158;
    }
    *(&mut v41[-1] as *mut u8) = 1;
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v41[-5],v11);
  }
  if (v26._8_8_ != 0 && (v42 = v26._8_8_ * 0x89 + 0x91, v42 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26._0_8_ + v26._8_8_ * -0x88 + -0x88,v42,8);
  }
// label_10508451c:
  v53 = &mut v53[8][8] as *mut [u8; 16];
  if v53 == v37 {
    /* kuna: unstructured goto to label_10508452c */ panic!("kuna: unstructured goto to label_10508452c");
  }
  /* kuna: unstructured goto to label_105084434 */ panic!("kuna: unstructured goto to label_105084434");
// label_105084598:
  if v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v22 * 0x88,8);
  }
  if (v21._8_8_ != 0 && (v58 = v21._8_8_ * 9 + 0x11, v58 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21._0_8_ + v21._8_8_ * -8 + -8,v58,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread14item_projector9CandidateENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v20);
  v55 = 0;
  if v20 == 0 {
    return 0;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v20 * 0x2b8,8);
  return v55;
}