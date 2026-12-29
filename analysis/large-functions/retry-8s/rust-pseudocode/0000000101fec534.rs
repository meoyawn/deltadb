// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101fec534; symbol: __RINvMs1_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_21FragmentIndexSnapshotNtNtB8_5delta7DeltaIdE17to_fragment_indexNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECskBvt0J3yUNa_11acp_harness

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs1_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_21FragmentIndexSnapshotNtNtB8_5delta7DeltaIdE17to_fragment_indexNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECskBvt0J3yUNa_11acp_harness(mut a0: *mut u8, mut a1: *mut ())
{
  let mut v1: u8; // stack - 0x270 | stack - 0x6b8 | w23 | w8 | w9
  let mut v2: u16; // w9
  let mut v3: [u8; 16]; // q0 | stack - 0x261 | stack - 0x267 | stack - 0x268 | stack - 0x269 | stack - 0x26f | stack - 0x270 | stack - 0x308 | stack - 0x310 | stack - 0x567 | stack - 0x568 | stack - 0x569 | stack - 0x56a | stack - 0x56b | stack - 0x56c | stack - 0x56d | stack - 0x56e | stack - 0x56f | stack - 0x570 | stack - 0x5d8 | x8 | x9
  let mut v4: [u8; 16]; // q1 | stack - 0x259 | stack - 0x554 | stack - 0x558 | stack - 0x55f | stack - 0x560
  let mut v5: [u8; 16]; // q1 | stack - 0x259 | stack - 0x554 | stack - 0x558 | stack - 0x55f | stack - 0x560
  let mut v6: [u8; 16]; // q1 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x259 | stack - 0x25f | stack - 0x260 | stack - 0x554 | stack - 0x558 | stack - 0x55f | stack - 0x560 | stack - 0x5c8
  let mut v7: [u8; 16]; // q1 | stack - 0x240 | stack - 0x260 | stack - 0x420
  let mut v8: [u8; 16]; // q0 | stack - 0x230 | stack - 0x250 | stack - 0x410 | stack - 0x547
  let mut v9: [u8; 16]; // q0 | stack - 0x368 | stack - 0x370
  let mut v10: [u8; 16]; // d1 | q1 | stack - 0x358 | stack - 0x360
  let mut v11: [u8; 16]; // q1 | stack - 0x2b3 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x560
  let mut v12: [u8; 16]; // q1 | stack - 0x2b3 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x560 | w13
  let mut v13: [u8; 16]; // q0 | stack - 0x261 | stack - 0x267 | stack - 0x268 | stack - 0x269 | stack - 0x26f | stack - 0x270 | stack - 0x570 | stack - 0x628 | x8 | x9
  let mut v14: [u8; 7]; // tmp
  let mut v15: [u8; 16]; // q1 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x259 | stack - 0x25f | stack - 0x260 | stack - 0x560 | stack - 0x618
  let mut v16: [u8; 16]; // q0 | stack - 0x251 | stack - 0x253 | stack - 0x254 | stack - 0x258 | stack - 0x259 | stack - 0x25f | stack - 0x260 | stack - 0x560
  let mut v17: [u8; 16]; // q0 | q1 | ram 0x106fe71f0 | stack - 0x217 | stack - 0x218 | stack - 0x270 | stack - 0x2c7 | stack - 0x2d0 | stack - 0x330 | stack - 0x450 | stack - 0x570 | stack - 0x6e0 | x1:x0
  let mut v18: [u8; 16]; // q2 | stack - 0x1f4 | stack - 0x1f8 | stack - 0x2b0
  let mut v19: [u8; 9]; // tmp
  let mut v20: [u8; 15]; // tmp
  let mut v21: [u8; 9]; // tmp
  let mut v22: [u8; 9]; // tmp
  let mut v23: u8; // stack - 0x259 | stack - 0x439 | stack - 0x560
  let mut v24: u8; // stack - 0x241 | stack - 0x259
  let mut v25: [u8; 40]; // stack - 0x6a0
  let mut v26: u64; // stack - 0x229 | stack - 0x230 | stack - 0x409 | stack - 0x410 | stack - 0x547
  let mut v27: u8; // stack - 0x259 | stack - 0x270 | stack - 0x439 | stack - 0x570 | stack - 0x6b8 | w23 | w8 | w9
  let mut v28: *mut [u8; 16]; // stack - 0x650 | x0
  let mut v29: *mut [u8; 16]; // stack - 0x600 | x0
  let mut v30: [u8; 8]; // stack - 0x270 | stack - 0x56f | stack - 0x570 | stack - 0x6b8 | w23 | w8 | w9
  let mut v31: *mut u64; // stack - 0x5b0 | x0
  let mut v32: i64; // d0 | d2 | stack - 0x310 | stack - 0x370
  let mut v33: i64; // stack - 0x588 | stack - 0x6b0 | x8 | x9
  let mut v34: i64; // d0 | stack - 0x2d0 | stack - 0x570 | x10 | x24 | x25
  let mut v35: *mut [u8; 16]; // stack - 0x3b8 | x8
  let mut v36: *mut u8; // stack - 0x3a0 | x19 | x25 | x8
  let mut v37: [u8; 7]; // stack - 0x250 | stack - 0x2c7 | stack - 0x430 | stack - 0x567
  let mut v38: i64; // d0 | stack - 0x270 | stack - 0x450 | stack - 0x567
  let mut v39: *mut u8; // stack - 0x388 | x21 | x8
  let mut v40: [u64; 19]; // stack - 0xf8
  let mut v41: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x308 | stack - 0x310 | stack - 0x368 | stack - 0x370 | stack - 0x570 | stack - 0x5d8
  let mut v42: [i64; 3]; // stack - 0x5f8 | x9
  let mut v43: [u64; 11]; // stack - 0x1f0
  let mut v44: bool; // tmpzr | zr
  let mut v45: u8; // w0 | w8
  let mut v46: u32; // w0
  let mut v47: i32; // stack - 0x557 | w0 | w11 | w12 | w8
  let mut v48: *mut [u8; 16]; // stack - 0x270 | stack - 0x380 | stack - 0x3a8 | stack - 0x580 | stack - 0x628 | stack - 0x6b8 | stack - 0x708 | x0 | x1 | x20 | x21 | x25 | x26 | x8
  let mut v49: *mut u64; // stack - 0x5b0 | stack - 0x5d8 | stack - 0x628 | x0 | x27 | x8 | x9
  let mut v50: *mut (); // stack - 0x230 | x0 | x23
  let mut v51: u64; // q0 | stack - 0x210 | stack - 0x268 | x0 | x10 | x20 | x8
  let mut v52: *mut i64; // x0
  let mut v53: u64; // d0 | d1 | d2 | q0 | stack - 0x250 | stack - 0x260 | stack - 0x268 | stack - 0x270 | stack - 0x287 | stack - 0x308 | stack - 0x410 | stack - 0x420 | stack - 0x430 | stack - 0x448 | stack - 0x550 | stack - 0x55f | stack - 0x5d0 | x0 | x28 | x8 | x9
  let mut v54: *mut [u8; 16]; // stack - 0x268 | stack - 0x3a8 | stack - 0x5e0 | x1 | x2 | x20 | x26 | x8
  let mut v55: i64; // d0 | d1 | q0 | q1 | stack - 0x201 | stack - 0x221 | stack - 0x249 | stack - 0x261 | stack - 0x297 | stack - 0x2b8 | stack - 0x420 | stack - 0x518 | stack - 0x538 | stack - 0x560 | stack - 0x567 | x10 | x23 | x24 | x8
  let mut v56: *mut u8; // stack - 0x268 | stack - 0x2f0 | stack - 0x5b8 | stack - 0x608 | x8
  let mut v57: *mut i64; // stack - 0x108 | stack - 0x6f0 | x10 | x8
  let mut v58: *mut i64; // stack - 0x6c8 | x8 | x9
  let mut v59: *mut u8; // stack - 0x260 | stack - 0x268 | stack - 0x378 | stack - 0x3a0 | stack - 0x6b0 | stack - 0x6d0 | stack - 0x700 | x19 | x25 | x28 | x8
  let mut v60: u64; // stack - 0x238 | stack - 0x250 | x20 | x22 | x8
  let mut v61: *mut u64; // x9
  let mut v62: *mut u64; // x25 | x26 | x9
  let mut v63: u64; // q0 | q2 | stack - 0x251 | stack - 0x55f | stack - 0x568 | x10 | x9
  let mut v64: i64; // d0 | d2 | q1 | stack - 0x259 | stack - 0x28f | stack - 0x2d0 | stack - 0x418 | stack - 0x570 | x10 | x24 | x8
  let mut v65: i64; // d0 | stack - 0x239 | stack - 0x550 | x10 | x11
  let mut v66: *mut u8; // stack - 0x260 | stack - 0x268 | stack - 0x378 | stack - 0x3a0 | stack - 0x6b0 | stack - 0x6d0 | stack - 0x700 | x19 | x25 | x8
  let mut v67: u64; // x1 | x20 | x22 | x26
  let mut v68: u64; // stack - 0x250 | x20
  let mut v69: *mut [u8; 16]; // stack - 0x3a8 | stack - 0x6c0 | stack - 0x6e8 | x10 | x20 | x22 | x26 | x8
  let mut v70: *mut [u8; 16]; // stack - 0x270 | stack - 0x380 | stack - 0x5d8 | stack - 0x6b8 | x0 | x20 | x21 | x8
  let mut v71: *mut [u8; 16]; // stack - 0x3a8 | stack - 0x6c0 | stack - 0x6e8 | x10 | x20 | x22 | x27
  let mut v72: u8; // stack - 0x270 | stack - 0x2c8 | stack - 0x568 | stack - 0x570 | stack - 0x6b8 | w19 | w23 | w26 | w27 | w8 | w9
  let mut v73: *mut u8; // x23 | x28
  let mut v74: i64; // d0 | q0 | stack - 0x258 | stack - 0x270 | stack - 0x2d0 | stack - 0x398 | stack - 0x3b0 | stack - 0x570 | stack - 0x588 | stack - 0x6b0 | stack - 0x718 | x0 | x19 | x20 | x21 | x24 | x25 | x27 | x8 | x9
  let mut v75: *mut u8; // x24
  let mut v76: *mut u8; // stack - 0x248 | stack - 0x260 | stack - 0x388 | stack - 0x3a0 | stack - 0x6c0 | x19 | x21 | x25 | x8 | x9
  let mut v77: *mut u64; // x27
  let mut v78: [u8; 16]; // d0 | q0 | q3 | stack - 0x240 | stack - 0x260 | stack - 0x400
  let mut v79: u64; // d1 | d3 | q0 | q1 | q2 | stack - 0x248 | stack - 0x258 | stack - 0x428 | stack - 0x440 | stack - 0x548
  let mut v80: u64; // q0 | stack - 0x241 | stack - 0x558
  let mut v81: u64; // d2 | q0 | stack - 0x231 | stack - 0x411 | stack - 0x548
  let mut v82: u64; // d1 | q0 | stack - 0x1f9 | stack - 0x510
  let mut v83: u64; // q0 | q1 | q2 | stack - 0x228 | stack - 0x438 | stack - 0x528
  let mut v84: u64; // q0 | q3 | stack - 0x238 | stack - 0x538
  let mut v85: [u8; 16]; // d1 | q1
  let mut v86: [u8; 16]; // d1 | q1
  let mut v87: [u8; 16]; // d1 | q1
  let mut v88: [u8; 16]; // d1 | q1
  let mut v89: i64; // stack - 0x718 | x24 | x8
  let mut v90: i64; // stack - 0x578 | stack - 0x710 | x9
  let mut v91: *mut [u8; 16]; // stack - 0x580 | stack - 0x708 | x25 | x26
  let mut v92: *mut u8; // stack - 0x700 | x19 | x8
  let mut v93: *mut *mut [u8; 16]; // stack - 0x200 | stack - 0x6f8 | x10 | x8
  let mut v94: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe71f0 | stack - 0x6d8 | stack - 0x6e0
  let mut v95: i64; // stack - 0x398 | stack - 0x6b0 | x19 | x8 | x9
  let mut v96: *mut [u8; 16]; // stack - 0x678 | x0
  let mut v97: u64; // stack - 0x670
  let mut v98: u64; // stack - 0x658
  let mut v99: u64; // stack - 0x648
  let mut v100: u64; // stack - 0x630
  let mut v101: *mut u8; // stack - 0x550 | stack - 0x608 | x8
  let mut v102: *mut [u8; 16]; // stack - 0x5e0 | x8
  let mut v103: *mut u8; // stack - 0x2f0 | stack - 0x550 | stack - 0x5b8 | x8
  let mut v104: u64; // stack - 0x5a8
  let mut v105: u64; // stack - 0x590
  let mut v106: *mut [u8; 16]; // stack - 0x580 | x25
  let mut v107: i64; // stack - 0x578 | x9
  let mut v108: u8; // stack - 0x251 | stack - 0x2c8 | stack - 0x431 | stack - 0x568 | w19 | w27 | w8
  let mut v109: u8; // stack - 0x249 | stack - 0x2c0 | stack - 0x429 | stack - 0x560
  let mut v110: [u8; 7]; // stack - 0x248 | stack - 0x2bf | stack - 0x428 | stack - 0x448 | stack - 0x55f
  let mut v111: u32; // stack - 0x557 | stack - 0x558
  let mut v112: u32; // stack - 0x554
  let mut v113: u8; // stack - 0x239 | stack - 0x439 | stack - 0x550
  let mut v114: [u8; 7]; // stack - 0x418 | stack - 0x438 | stack - 0x54f
  let mut v115: u8; // stack - 0x231 | stack - 0x411 | stack - 0x431 | stack - 0x548
  let mut v116: [u8; 7]; // stack - 0x230 | stack - 0x410 | stack - 0x430 | stack - 0x547
  let mut v117: i64; // d0 | d1 | d3 | q2 | stack - 0x229 | stack - 0x240 | stack - 0x409 | stack - 0x540 | x8
  let mut v118: u8; // stack - 0x221 | stack - 0x238 | stack - 0x421 | stack - 0x538
  let mut v119: [u8; 7]; // stack - 0x220 | stack - 0x420 | stack - 0x537
  let mut v120: i64; // d0 | d1 | d2 | q0 | stack - 0x219 | stack - 0x230 | stack - 0x530
  let mut v121: u8; // stack - 0x211 | stack - 0x2c0 | stack - 0x411 | stack - 0x528
  let mut v122: [u8; 7]; // stack - 0x210 | stack - 0x2bf | stack - 0x410 | stack - 0x527
  let mut v123: i64; // d0 | q0 | q1 | stack - 0x209 | stack - 0x220 | stack - 0x2b8 | stack - 0x520 | x9
  let mut v124: u8; // stack - 0x201 | stack - 0x401 | stack - 0x518
  let mut v125: [u8; 7]; // stack - 0x200 | stack - 0x400 | stack - 0x517
  let mut v126: u8; // stack - 0x1f9 | stack - 0x3f9 | stack - 0x510
  let mut v127: [u8; 7]; // stack - 0x50f
  let mut v128: u8; // stack - 0x2a0 | stack - 0x508
  let mut v129: [u8; 7]; // stack - 0x29f | stack - 0x507
  let mut v130: u8; // stack - 0x500
  let mut v131: u64; // q0 | stack - 0x3e8 | stack - 0x4ff
  let mut v132: u64; // d2 | stack - 0x3e0 | stack - 0x4f7
  let mut v133: [u8; 7]; // stack - 0x3d8 | stack - 0x4ef
  let mut v134: u8; // stack - 0x3d1 | stack - 0x4e8
  let mut v135: [u8; 7]; // stack - 0x3d0 | stack - 0x4e7
  let mut v136: u64; // q0 | stack - 0x3c9 | stack - 0x4e0
  let mut v137: [u8; 7]; // stack - 0x2bf | stack - 0x448 | stack - 0x55f
  let mut v138: u8; // stack - 0x261 | stack - 0x2b8 | stack - 0x441 | stack - 0x558
  let mut v139: [u8; 7]; // stack - 0x440
  let mut v140: u8; // stack - 0x259 | stack - 0x439
  let mut v141: [u8; 7]; // stack - 0x438
  let mut v142: u8; // stack - 0x251 | stack - 0x431 | stack - 0x568
  let mut v143: [u8; 7]; // stack - 0x250 | stack - 0x2a7 | stack - 0x430 | stack - 0x567
  let mut v144: u8; // stack - 0x249 | stack - 0x2a0 | stack - 0x429 | stack - 0x560
  let mut v145: [u8; 7]; // stack - 0x248 | stack - 0x29f | stack - 0x428 | stack - 0x55f
  let mut v146: u8; // stack - 0x241 | stack - 0x298 | stack - 0x421
  let mut v147: [u8; 7]; // stack - 0x240 | stack - 0x420
  let mut v148: u8; // stack - 0x239 | stack - 0x419 | stack - 0x550
  let mut v149: [u8; 7]; // stack - 0x418 | stack - 0x54f
  let mut v150: u8; // stack - 0x231 | stack - 0x411 | stack - 0x548
  let mut v151: [u8; 7]; // stack - 0x230 | stack - 0x410 | stack - 0x547
  let mut v152: u8; // stack - 0x229 | stack - 0x409
  let mut v153: [u8; 7]; // stack - 0x228 | stack - 0x27f | stack - 0x408
  let mut v154: u8; // stack - 0x401
  let mut v155: [u8; 7]; // stack - 0x400
  let mut v156: u8; // stack - 0x3f9
  let mut v157: u64; // q0 | stack - 0x3f8 | stack - 0x50f
  let mut v158: u64; // d0 | stack - 0x3f0 | stack - 0x507
  let mut v159: u64; // q0 | stack - 0x3e8
  let mut v160: u64; // d1 | d2 | stack - 0x3e0
  let mut v161: [u8; 7]; // stack - 0x3d8
  let mut v162: u8; // stack - 0x3d1
  let mut v163: [u8; 7]; // stack - 0x3d0
  let mut v164: u64; // q0 | stack - 0x3c9
  let mut v165: i64; // stack - 0x3b0 | x0 | x8
  let mut v166: *mut [u8; 16]; // stack - 0x3a8 | x1 | x2 | x26 | x27 | x8
  let mut v167: i64; // stack - 0x398 | x19 | x8 | x9
  let mut v168: u64; // stack - 0x390
  let mut v169: *mut [u8; 16]; // stack - 0x380 | x20 | x8
  let mut v170: *mut u8; // stack - 0x378 | x19 | x8
  let mut v171: i64; // q0 | q2 | stack - 0x308 | stack - 0x368
  let mut v172: u64; // d1 | stack - 0x360
  let mut v173: u64; // q1 | stack - 0x358
  let mut v174: [u8; 16]; // d2 | q0 | q2 | stack - 0x350
  let mut v175: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x330 | stack - 0x568 | stack - 0x570 | w9 | x9
  let mut v176: i64; // d0 | d1 | stack - 0x320 | stack - 0x560
  let mut v177: i64; // q0 | q1 | stack - 0x318 | stack - 0x558
  let mut v178: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x300 | stack - 0x358 | stack - 0x360 | stack - 0x560 | stack - 0x5c8
  let mut v179: [u8; 16]; // d0 | q0 | stack - 0x2f0 | stack - 0x350
  let mut v180: u8; // stack - 0x2c8 | stack - 0x568 | w10 | w19 | w27
  let mut v181: [u8; 7]; // stack - 0x2c7
  let mut v182: u8; // stack - 0x211 | stack - 0x2c0 | stack - 0x528 | stack - 0x560
  let mut v183: [u8; 7]; // stack - 0x210 | stack - 0x2bf | stack - 0x448 | stack - 0x527 | stack - 0x55f
  let mut v184: u8; // stack - 0x209 | stack - 0x2b8 | stack - 0x441
  let mut v185: i32; // stack - 0x2b7 | w13
  let mut v186: u32; // stack - 0x2b3 | w10
  let mut v187: u8; // stack - 0x2af | w10
  let mut v188: [u8; 6]; // stack - 0x2ae
  let mut v189: u8; // stack - 0x2a8 | stack - 0x431
  let mut v190: [u8; 7]; // stack - 0x2a7 | stack - 0x430
  let mut v191: u8; // stack - 0x2a0 | stack - 0x429 | stack - 0x508
  let mut v192: [u8; 7]; // stack - 0x29f | stack - 0x428 | stack - 0x507
  let mut v193: u8; // stack - 0x298 | stack - 0x421 | w10
  let mut v194: i64; // d1 | stack - 0x297 | stack - 0x420 | x10 | x11
  let mut v195: i64; // q1 | stack - 0x28f | stack - 0x418 | x12
  let mut v196: u64; // d0 | d2 | stack - 0x287 | stack - 0x410 | w10 | w14
  let mut v197: [u8; 7]; // stack - 0x27f | stack - 0x408
  let mut v198: i32; // stack - 0x278 | w10
  let mut v199: u32; // stack - 0x274
  let mut v200: [u8; 6]; // stack - 0x26f
  let mut v201: u8; // stack - 0x269 | stack - 0x570
  let mut v202: u8; // stack - 0x251 | stack - 0x268 | stack - 0x431 | stack - 0x568 | w8
  let mut v203: [u8; 6]; // stack - 0x267
  let mut v204: u8; // stack - 0x261 | stack - 0x441 | stack - 0x568
  let mut v205: u8; // stack - 0x260 | stack - 0x560
  let mut v206: [u8; 6]; // stack - 0x25f
  let mut v207: u8; // stack - 0x241 | stack - 0x259 | stack - 0x439 | stack - 0x560
  let mut v208: u32; // stack - 0x258 | stack - 0x558
  let mut v209: u8; // stack - 0x254
  let mut v210: u16; // stack - 0x253
  let mut v211: u8; // stack - 0x251 | stack - 0x431 | stack - 0x568
  let mut v212: [u8; 7]; // stack - 0x250 | stack - 0x430 | stack - 0x567
  let mut v213: u8; // stack - 0x249 | stack - 0x429 | stack - 0x560
  let mut v214: [u8; 7]; // stack - 0x248 | stack - 0x428 | stack - 0x55f
  let mut v215: u8; // stack - 0x241 | stack - 0x259 | stack - 0x421
  let mut v216: [u8; 7]; // stack - 0x240 | stack - 0x420
  let mut v217: u8; // stack - 0x239 | stack - 0x550
  let mut v218: u8; // stack - 0x238 | stack - 0x538
  let mut v219: [u8; 6]; // stack - 0x237
  let mut v220: u8; // stack - 0x231 | stack - 0x411 | stack - 0x548
  let mut v221: [u8; 7]; // stack - 0x228 | stack - 0x408
  let mut v222: u8; // stack - 0x221 | stack - 0x538
  let mut v223: [u8; 7]; // stack - 0x220 | stack - 0x537
  let mut v224: u8; // stack - 0x219
  let mut v225: u8; // stack - 0x218
  let mut v226: [u8; 6]; // stack - 0x217
  let mut v227: u8; // stack - 0x211 | stack - 0x2c0 | stack - 0x528
  let mut v228: [u8; 7]; // stack - 0x210 | stack - 0x2bf | stack - 0x527
  let mut v229: u8; // stack - 0x209 | stack - 0x2b8
  let mut v230: [u8; 7]; // stack - 0x208
  let mut v231: u8; // stack - 0x201 | stack - 0x518
  let mut v232: [u8; 7]; // stack - 0x200 | stack - 0x517
  let mut v233: u8; // stack - 0x1f9 | stack - 0x510
  let mut v234: u32; // stack - 0x1f8 | w8
  let mut v235: [u8; 3]; // stack - 0x1f4
  let mut v236: u8; // stack - 0x198
  let mut v237: *mut i64; // stack - 0x108 | x10
  let mut v238: u32; // stack - 0x100 | w8
  let mut v239: i64; // q1 | stack - 0x1f1 | stack - 0x2a0 | stack - 0x508 | x10 | x8
  
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE25with_parent_tracking_kindCskBvt0J3yUNa_11acp_harness(v25,1);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8) as *mut [u8; 16];
  v17._0_16_ = dat_106fe71f0;
  v66 = a0;
  if v48 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101feda50 */ panic!("kuna: unstructured goto to label_101feda50");
  }
  v78._8_8_ = 1;
  v78._0_8_ = 1;
  *v48 = v78._0_16_;
  v48[1] = dat_106fe71f0;
  v94._0_16_ = dat_106fe71f0;
  *(v48[2] as *mut u32) = 0;
  *(&mut v48[0x62][8] as *mut u32) = 0;
  v96 = v48;
  v97 = 0;
  v98 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8) as *mut [u8; 16];
  if v48 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101feda5c */ panic!("kuna: unstructured goto to label_101feda5c");
  }
  v85._8_8_ = 1;
  v85._0_8_ = 1;
  *v48 = v85._0_16_;
  v48[1] = v17._0_16_;
  *(v48[2] as *mut u32) = 0;
  *(&mut v48[0x122][8] as *mut u32) = 0;
  v28 = v48;
  v99 = 0;
  v100 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
  if v48 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101fed9e0 */ panic!("kuna: unstructured goto to label_101fed9e0");
  }
  v86._8_8_ = 1;
  v86._0_8_ = 1;
  *v48 = v86._0_16_;
  v48[1] = v17._0_16_;
  *(v48[2] as *mut u32) = 0;
  *(&mut v48[0x132][8] as *mut u32) = 0;
  v13._8_8_ = 0;
  v13._0_8_ = v48 as u64;
  v101 = core::ptr::null_mut__;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut [u8; 16];
  if v70 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101fed9e0 */ panic!("kuna: unstructured goto to label_101fed9e0");
  }
  v87._8_8_ = 1;
  v87._0_8_ = 1;
  *v70 = v87._0_16_;
  v70[1] = v17._0_16_;
  *((&mut v70[2] as i64 + 0) as *mut u8) = 0;
  *((&mut v70[2] as i64 + 1) as *mut u8) = 0;
  *((&mut v70[2] as i64 + 2) as *mut u8) = 0;
  *((&mut v70[2] as i64 + 3) as *mut u8) = 0;
  *((&mut v70[0x132] as i64 + 8) as *mut u8) = 0;
  *((&mut v70[0x132] as i64 + 9) as *mut u8) = 0;
  *((&mut v70[0x132] as i64 + 10) as *mut u8) = 0;
  *((&mut v70[0x132] as i64 + 0xb) as *mut u8) = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8) as *mut [u8; 16];
  if v48 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101feda68 */ panic!("kuna: unstructured goto to label_101feda68");
  }
  v88._8_8_ = 1;
  v88._0_8_ = 1;
  *v48 = v88._0_16_;
  v48[1] = v17._0_16_;
  *(v48[2] as *mut u32) = 0;
  *(&mut v48[0x42][8] as *mut u32) = 0;
  v29 = v48;
  v42[0] = 0;
  v102 = core::ptr::null_mut__;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8) as *mut u64;
  if v49 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101feda74 */ panic!("kuna: unstructured goto to label_101feda74");
  }
  *v49 = 1;
  v49[1] = 1;
  *(&mut v49[2] as *mut [u8; 16]) = v17._0_16_;
  *(&mut v49[4] as *mut u32) = 0;
  *(&mut v49[0xa5] as *mut u32) = 0;
  v31 = v49;
  v104 = 0;
  v105 = 0;
  v3._8_8_ = 0;
  v3._0_8_ = v70 as u64;
  v103 = core::ptr::null_mut__;
  v92 = a0;
  if *((a1 as i64 + 0x10) as *mut i64) != 0 {
    v74 = *((a1 as i64 + 0x10) as *mut i64) * 0x68;
    v77 = (*((a1 as i64 + 8) as *mut i64) + 0x40) as *mut u64;
    loop {
      v53 = v77[-6];
      v79 = v77[-5];
      v207 = ((v53 as u64) >> 0x38) as u8;
      v206 = ((v53 as u64) >> 8) as [u8; 6];
      v205 = v53 as u8;
      v211 = ((v79 as u64) >> 0x38) as u8;
      v210 = ((v79 as u64) >> 0x28) as u16;
      v209 = ((v79 as u64) >> 0x20) as u8;
      v208 = v79 as u32;
      v213 = ((v77[-4] as u64) >> 0x38) as u8;
      v212 = SUB87(v77[-4],0);
      v215 = ((v77[-3] as u64) >> 0x38) as u8;
      v214 = SUB87(v77[-3],0);
      v78._0_16_ = *(&mut v77[-2] as *mut [u8; 16]);
      v220 = SUB161(v78._0_16_,0xf);
      v219 = SUB166(v78._0_16_,9);
      v218 = SUB161(v78._0_16_,8);
      v217 = SUB161(v78._0_16_,7);
      v216 = SUB167(v78._0_16_,0);
      v53 = v77[-8];
      v66 = v77[-7] as *mut u8;
      v51 = v77[1];
      v49 = *v77 as *mut u64;
      if (v77[4] as u64) <= 1 {
        v51 = v77[4];
        v49 = v77;
      }
      v70 = (v51 << 5) as *mut [u8; 16];
      if 2 <= v51 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v70,8) as *mut ();
        if v50 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101fedaf8 */ panic!("kuna: unstructured goto to label_101fedaf8");
        }
        memcpy(v50,v49,v70 as u64);
        v229 = (v51 >> 0x38) as u8;
        v228 = SUB87(v51,0);
        v26._7_1_ = ((v50 as u64) >> 0x38) as u8;
        v26._0_7_ = SUB87(v50,0);
        v55 = 8;
      }
      else {
        memcpy(&mut v26,v49,v70 as u64);
        v55 = 0x20;
      }
      *((&mut v26 as i64 + v55) as *mut u64) = v51;
      v77 = &mut v77[0xd];
      v201 = ((v53 as u64) >> 0x38) as u8;
      v200 = ((v53 as u64) >> 8) as [u8; 6];
      v27 = v53 as u8;
      v204 = ((v66 as u64) >> 0x38) as u8;
      v203 = ((v66 as u64) >> 8) as [u8; 6];
      v202 = v66 as u8;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE9push_withCskBvt0J3yUNa_11acp_harness(v25,&mut v27,1);
      v74 -= 0x68;
      if !(v74 != 0) {
        break;
      }
    }
  }
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB38_5slice4iter4IterBX_EEECskBvt0J3yUNa_11acp_harness(&mut v28,*((a1 as i64 + 0x38) as *mut i64),*((a1 as i64 + 0x38) as *mut i64) + *((a1 as i64 + 0x40) as *mut i64) * 0x78,1);
  v74 = *((a1 as i64 + 0x50) as *mut i64);
  v55 = *((a1 as i64 + 0x58) as *mut i64);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
  if v49 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101fed9e0 */ panic!("kuna: unstructured goto to label_101fed9e0");
  }
  v66 = v13;
  v93 = &mut v29;
  v94._0_8_ = SUB168(v17._0_16_,0);
  v94._8_8_ = SUB168(v17._0_16_,8);
  *v49 = 1;
  v49[1] = 1;
  v49[2] = v94._0_8_;
  v49[3] = v94._8_8_;
  *(&mut v49[4] as *mut u32) = 0;
  *(&mut v49[0x265] as *mut u32) = 0;
  v37 = SUB167(v13._0_16_,9);
  v108 = SUB161(v13._0_16_,8);
  v30._1_7_ = SUB167(v13._0_16_,1);
  v30[0] = SUB161(v13._0_16_,0);
  v112 = SUB164(v15._0_16_,0xc);
  v111 = SUB164(v15._0_16_,8);
  v110 = SUB167(v15._0_16_,1);
  v109 = SUB161(v15._0_16_,0);
  v114 = ((v101 as u64) >> 8) as [u8; 7];
  v113 = v101 as u8;
  v13._8_8_ = 0;
  v13._0_8_ = v49 as u64;
  v101 = core::ptr::null_mut__;
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB35_5slice4iter4IterBX_EEECskBvt0J3yUNa_11acp_harness(v30,v74,v74 + v55 * 0x98,v25,0x1096034e0);
  v204 = SUB71(v37,6);
  v203 = v37 as [u8; 6];
  v202 = v108;
  v201 = SUB71(v30._1_7_,6);
  v200 = v30._1_7_ as [u8; 6];
  v27 = v30[0];
  v211 = ((v112 as u32) >> 0x18) as u8;
  v210 = ((v112 as u32) >> 8) as u16;
  v209 = v112 as u8;
  v208 = v111;
  v207 = SUB71(v110,6);
  v206 = v110 as [u8; 6];
  v205 = v109;
  v213 = ((v114 as [u8; 7]) >> 0x30) as u8;
  v212 = SUB87(CONCAT71(v114,v113),0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECskBvt0J3yUNa_11acp_harness(v13);
  v13._1_6_ = v200;
  v13[0] = v27;
  v13[7] = v201;
  v13[8] = v202;
  v13._9_6_ = v203;
  v13[0xf] = v204;
  v15._1_6_ = v206;
  v15[0] = v205;
  v15[7] = v207;
  v15._8_4_ = v208;
  v15[0xc] = v209;
  v15._13_2_ = v210;
  v15[0xf] = v211;
  v101 = CONCAT17(v213,v212) as *mut u8;
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtB2A_5slice4iter4IterBX_EEECskBvt0J3yUNa_11acp_harness(&mut v29,*((a1 as i64 + 0x68) as *mut i64),*((a1 as i64 + 0x68) as *mut i64) + *((a1 as i64 + 0x70) as *mut i64) * 0x20,1);
  v70 = *((a1 as i64 + 0x80) as *mut *mut [u8; 16]);
  v74 = *((a1 as i64 + 0x88) as *mut i64);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
  if v49 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_101fed9e0 */ panic!("kuna: unstructured goto to label_101fed9e0");
  }
  *v49 = 1;
  v49[1] = 1;
  v49[2] = v94._0_8_;
  v49[3] = v94._8_8_;
  *(&mut v49[4] as *mut u32) = 0;
  *(&mut v49[0x265] as *mut u32) = 0;
  v37 = SUB167(v3._0_16_,9);
  v108 = SUB161(v3._0_16_,8);
  v30._1_7_ = SUB167(v3._0_16_,1);
  v30[0] = SUB161(v3._0_16_,0);
  v112 = SUB164(v6._0_16_,0xc);
  v111 = SUB164(v6._0_16_,8);
  v110 = SUB167(v6._0_16_,1);
  v109 = SUB161(v6._0_16_,0);
  v114 = ((v103 as u64) >> 8) as [u8; 7];
  v113 = v103 as u8;
  v3._8_8_ = 0;
  v3._0_8_ = v49 as u64;
  v103 = core::ptr::null_mut__;
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB35_5slice4iter4IterBX_EEECskBvt0J3yUNa_11acp_harness(v30,v70,(v70 as i64 + v74 * 0x98) as *mut u8,v25,0x1096034e0);
  v204 = SUB71(v37,6);
  v203 = v37 as [u8; 6];
  v202 = v108;
  v201 = SUB71(v30._1_7_,6);
  v200 = v30._1_7_ as [u8; 6];
  v27 = v30[0];
  v211 = ((v112 as u32) >> 0x18) as u8;
  v210 = ((v112 as u32) >> 8) as u16;
  v209 = v112 as u8;
  v208 = v111;
  v207 = SUB71(v110,6);
  v206 = v110 as [u8; 6];
  v205 = v109;
  v213 = ((v114 as [u8; 7]) >> 0x30) as u8;
  v212 = SUB87(CONCAT71(v114,v113),0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECskBvt0J3yUNa_11acp_harness(v3);
  v3._1_6_ = v200;
  v3[0] = v27;
  v3[7] = v201;
  v3[8] = v202;
  v3._9_6_ = v203;
  v3[0xf] = v204;
  v6._1_6_ = v206;
  v6[0] = v205;
  v6[7] = v207;
  v6._8_4_ = v208;
  v6[0xc] = v209;
  v6._13_2_ = v210;
  v6[0xf] = v211;
  v103 = CONCAT17(v213,v212) as *mut u8;
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtB2V_5slice4iter4IterBX_EEECskBvt0J3yUNa_11acp_harness(&mut v31,*((a1 as i64 + 0x98) as *mut i64),*((a1 as i64 + 0x98) as *mut i64) + *((a1 as i64 + 0xa0) as *mut i64) * 0x28,1);
  if (*((v3._0_8_ + 0x1328) as *mut i32) != 0 || (*((v13._0_8_ + 0x1328) as *mut i32) == 0)) {
    memcpy(v92,v25,0x118); // return-dupe
    return;
  }
  v94._0_16_ = v17._0_16_; // branch-flip
  if v13._8_8_ != 0 {
    if v101 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101fedae0 */ panic!("kuna: unstructured goto to label_101fedae0");
    }
    v27 = 0;
    v56 = &mut v13[8];
  }
  else {
    v27 = 1;
    if v101 == core::ptr::null_mut__ {
      v27 = 2;
    }
    v56 = v101;
  }
  v208 = 0;
  v70 = &mut v32 as *mut [u8; 16];
  v207 = ((v66 as u64) >> 0x38) as u8;
  v206 = ((v66 as u64) >> 8) as [u8; 6];
  v205 = v66 as u8;
  v201 = 0;
  v200 = 0;
  v204 = ((v56 as u64) >> 0x38) as u8;
  v203 = ((v56 as u64) >> 8) as [u8; 6];
  v202 = v56 as u8;
  v66 = &mut v27;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCskBvt0J3yUNa_11acp_harness(&mut v27);
  memcpy(v30,&mut v27,0x120);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2E_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB47_5BTreeBU_NtNtB49_9allocator12ArcAllocatorE4iter0EEE9from_iterCskBvt0J3yUNa_11acp_harness(&mut v33,v30);
  v89 = v107 * 0x98;
  v35 = core::ptr::null_mut__;
  v165 = 8;
  v166 = core::ptr::null_mut__;
  v90 = v107;
  v91 = v106;
  if v107 != 0 {
    v74 = v89;
    v48 = v106;
    loop {
      v64 = *(v48[2] as *mut i64);
      v63 = *(&mut v48[2][8] as *mut i64);
      v37 = SUB87(v63 >> 8,0);
      v108 = v63 as u8;
      v55 = *(v48[3] as *mut i64);
      v80 = *(&mut v48[3][8] as *mut i64);
      v22 = *(v48[3] as *mut [u8; 9]);
      v110 = SUB87((v55 as u64) >> 8,0);
      v109 = v55 as u8;
      v112 = (v80 >> 0x20) as u32;
      v111 = v80 as u32;
      v65 = *(v48[4] as *mut i64);
      v81 = *(&mut v48[4][8] as *mut i64);
      v114 = ((v65 as u64) >> 8) as [u8; 7];
      v113 = v65 as u8;
      v116 = SUB87(v81 >> 8,0);
      v115 = v81 as u8;
      v117 = *(v48[5] as *mut i64);
      v55 = *(v48[6] as *mut i64);
      v120 = *(&mut v48[6][8] as *mut i64);
      v19 = *(v48[6] as *mut [u8; 9]);
      v119 = ((v55 as u64) >> 8) as [u8; 7];
      v118 = v55 as u8;
      v123 = *(&mut v48[7][8] as *mut i64);
      v122 = SUB87((*(v48[7] as *mut i64) as u64) >> 8,0);
      v121 = *(v48[7] as *mut i64) as u8;
      v55 = *(v48[8] as *mut i64);
      v82 = *(&mut v48[8][8] as *mut i64);
      v21 = *(v48[8] as *mut [u8; 9]);
      v125 = ((v55 as u64) >> 8) as [u8; 7];
      v124 = v55 as u8;
      v127 = (v82 >> 8) as [u8; 7];
      v126 = v82 as u8;
      v239 = *(v48[9] as *mut i64);
      v129 = SUB87((v239 as u64) >> 8,0);
      v128 = v239 as u8;
      v55 = *(&mut v48[1][8] as *mut i64);
      v206 = ((v55 as u64) >> 0x10) as [u8; 6];
      v205 = ((v55 as u64) >> 8) as u8;
      v38 = *(&mut (*v48)[9] as *mut i64);
      v53 = *(&mut v48[1][1] as *mut u64);
      v204 = ((v53 as u64) >> 0x38) as u8;
      v138 = v204;
      v203 = ((v53 as u64) >> 8) as [u8; 6];
      v202 = v53 as u8;
      v219 = ((v65 as u64) >> 0x10) as [u8; 6];
      v218 = ((v65 as u64) >> 8) as u8;
      v216 = (v80 >> 8) as [u8; 7];
      v215 = v80 as u8;
      v210 = ((v64 as u64) >> 0x30) as u16;
      v209 = ((v64 as u64) >> 0x28) as u8;
      v208 = ((v64 as u64) >> 8) as u32;
      v207 = v64 as u8;
      v221 = ((v117 as u64) >> 8) as [u8; 7];
      v26._7_1_ = v117 as u8;
      v235 = (v82 >> 0x28) as [u8; 3];
      v234 = (v82 >> 8) as u32;
      v230 = ((v123 as u64) >> 8) as [u8; 7];
      v229 = v123 as u8;
      v226 = ((v120 as u64) >> 0x10) as [u8; 6];
      v225 = ((v120 as u64) >> 8) as u8;
      v224 = v120 as u8;
      v139 = ((v55 as u64) >> 8) as [u8; 7];
      v141 = ((v64 as u64) >> 8) as [u8; 7];
      v144 = v109;
      v143 = v37;
      v146 = v215;
      v145 = v110;
      v150 = v115;
      v148 = v113;
      v147 = v216;
      v137 = SUB87(v53,0);
      v140 = v207;
      v142 = v108;
      v17[9] = v225;
      v17._0_9_ = v19;
      v17._10_6_ = v226;
      v18._9_4_ = v234;
      v18._0_9_ = v21;
      v18._13_3_ = v235;
      v190 = SUB167(v18._0_16_,9);
      v189 = ((v21 as [u8; 9]) >> 0x40) as u8;
      v188 = ((v21 as [u8; 9]) >> 0x10) as [u8; 6];
      v187 = ((v21 as [u8; 9]) >> 8) as u8;
      v186._0_3_ = ((v123 as u64) >> 0x28) as [u8; 3];
      v186 = CONCAT13(v21 as u8,v186 as [u8; 3]);
      v185 = ((v123 as u64) >> 8) as i32;
      v181 = SUB167(v17._0_16_,9);
      v180 = ((v19 as [u8; 9]) >> 0x40) as u8;
      v34 = v19 as i64;
      v149 = v114;
      v151 = v116;
      v152 = v26._7_1_;
      v153 = v221;
      v182 = v121;
      v183 = v122;
      v184 = v229;
      v191 = v128;
      v192 = v129;
      v211 = v108;
      v212 = v37;
      v213 = v109;
      v214 = v110;
      v217 = v113;
      v220 = v115;
      v26._0_7_ = v116;
      v222 = v118;
      v223 = v119;
      v227 = v121;
      v228 = v122;
      v231 = v124;
      v232 = v125;
      v233 = v126;
      if (*v48)[8] == 2 {
        break;
      }
      v30._1_7_ = SUB87((*(*v48 as *mut i64) as u64) >> 8,0);
      v30[0] = *(*v48 as *mut i64) as u8;
      v109 = ((v38 as u64) >> 0x38) as u8;
      v37 = SUB87(v38,0);
      v112 = ((v55 as u64) >> 0x20) as u32;
      v111 = CONCAT71(v139,v204) as u32;
      v7._9_7_ = v216;
      v7._0_9_ = v22;
      v201 = ((v64 as u64) >> 0x38) as u8;
      v200 = ((v64 as u64) >> 8) as [u8; 6];
      v27 = v207;
      v204 = (v63 >> 0x38) as u8;
      v203 = (v63 >> 8) as [u8; 6];
      v202 = v108;
      v211 = (v80 >> 0x38) as u8;
      v210 = (v80 >> 0x28) as u16;
      v209 = (v80 >> 0x20) as u8;
      v208 = SUB164(v7._0_16_,8);
      v207 = ((v22 as [u8; 9]) >> 0x38) as u8;
      v206 = ((v22 as [u8; 9]) >> 8) as [u8; 6];
      v205 = v22 as u8;
      v8._9_7_ = v116;
      v8._0_9_ = *(v48[4] as *mut [u8; 9]);
      v215 = (v81 >> 0x38) as u8;
      v214 = SUB167(v8._0_16_,8);
      v213 = ((v65 as u64) >> 0x38) as u8;
      v212 = SUB87(v65,0);
      v217 = ((v117 as u64) >> 0x38) as u8;
      v216 = v117 as [u8; 7];
      v108 = (*v48)[8];
      v110 = v137;
      v45 = __RNvXs5_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEINtNtB7_4seal19SealedBoundaryOrderB14_E23compare_seal_boundariesCskBvt0J3yUNa_11acp_harness(v25,&mut v27,&mut v34);
      if b'\0' < v45 {
        /* kuna: unstructured goto to label_101fed9ec */ panic!("kuna: unstructured goto to label_101fed9ec");
      }
      v69 = v166;
      if v45 != b'\0' {
        v4._1_7_ = v110;
        v4[0] = v109;
        v4._8_4_ = v111;
        v4._12_4_ = v112;
        v206 = SUB76(v37,1);
        v205 = v37 as u8;
        v204 = v108;
        v203 = SUB76(v30._1_7_,1);
        v202 = v30._1_7_ as u8;
        v201 = v30[0];
        v212 = SUB167(v4._0_16_,9);
        v211 = v111 as u8;
        v210 = SUB72(v110,5);
        v209 = SUB71(v110,4);
        v208 = v110 as u32;
        v207 = v109;
        if v166 == v35 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v35);
        }
        v49 = (v165 + v69 as i64 * 0x60) as *mut u64;
        *v49 = CONCAT71(v141,v140);
        v49[1] = CONCAT71(v143,v142);
        v49[2] = CONCAT71(v145,v144);
        v49[3] = CONCAT71(v147,v146);
        v49[4] = CONCAT71(v149,v148);
        v49[5] = CONCAT71(v151,v150);
        v49[6] = CONCAT71(v153,v152);
        *(&mut v49[7] as *mut u8) = 1;
        *((v49 as i64 + 0x39) as *mut u64) = CONCAT17(v201,CONCAT61(v200,v27));
        *((v49 as i64 + 0x41) as *mut u64) = CONCAT17(v204,CONCAT61(v203,v202));
        v49[0xb] = CONCAT71(v212,v211);
        *((v49 as i64 + 0x49) as *mut u64) = CONCAT17(v207,CONCAT61(v206,v205));
        *((v49 as i64 + 0x51) as *mut u64) = CONCAT17(v211,CONCAT25(v210,CONCAT14(v209,v208)));
        v5._1_7_ = v110;
        v5[0] = v109;
        v5._8_4_ = v111;
        v5._12_4_ = v112;
        v206 = SUB76(v37,1);
        v205 = v37 as u8;
        v204 = v108;
        v203 = SUB76(v30._1_7_,1);
        v202 = v30._1_7_ as u8;
        v201 = v30[0];
        v71 = &mut (*v69)[1] as *mut [u8; 16];
        v212 = SUB167(v5._0_16_,9);
        v211 = v111 as u8;
        v210 = SUB72(v110,5);
        v209 = SUB71(v110,4);
        v208 = v110 as i32;
        v207 = v109;
        if v71 == v35 {
          v166 = v71;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v35);
        }
        v57 = (v165 + v71 as i64 * 0x60) as *mut i64;
        *v57 = v34;
        v57[1] = CONCAT71(v181,v180);
        v57[2] = CONCAT71(v183,v182);
        v57[3] = CONCAT35(v186 as [u8; 3],CONCAT41(v185,v184));
        v57[4] = CONCAT62(v188,CONCAT11(v187,v186._3_1_));
        v57[5] = CONCAT71(v190,v189);
        v57[6] = CONCAT71(v192,v191);
        *(&mut v57[7] as *mut u8) = 0;
        *((v57 as i64 + 0x39) as *mut u64) = CONCAT17(v201,CONCAT61(v200,v27));
        *((v57 as i64 + 0x41) as *mut u64) = CONCAT17(v204,CONCAT61(v203,v202));
        v16._1_6_ = v206;
        v16[0] = v205;
        v16[7] = v207;
        v16._8_4_ = v208;
        v16[0xc] = v209;
        v16._13_2_ = v210;
        v16[0xf] = v211;
        *((v57 as i64 + 0x49) as *mut [u8; 16]) = v16._0_16_;
        v57[0xb] = CONCAT71(v212,v211);
        v166 = &mut (*v69)[2] as *mut [u8; 16];
      }
      v48 = &mut v48[9][8] as *mut [u8; 16];
      v74 -= 0x98;
      if !(v74 != 0) {
        break;
      }
    }
    v30._1_7_ = SUB87((v25 as u64) >> 8,0);
    v30[0] = v25 as u8;
    v201 = ((v30 as u64) >> 0x38) as u8;
    v200 = ((v30 as u64) >> 8) as [u8; 6];
    v27 = v30 as u8;
    v70 = &mut v32 as *mut [u8; 16];
    v74 = v165;
    v48 = v166;
    if (0x2 as *mut [u8; 16]) <= v166 {
      /* kuna: unstructured goto to label_101feda80 */ panic!("kuna: unstructured goto to label_101feda80");
    }
  }
// label_101fecc5c:
  loop {
    v36 = core::ptr::null_mut__;
    v168 = 0;
    v48 = 0x8 as *mut [u8; 16];
    v39 = core::ptr::null_mut__;
    v169 = 0x8 as *mut [u8; 16];
    v170 = core::ptr::null_mut__;
    if v166 == core::ptr::null_mut__ {
      break;
    }
    v57 = (v30 as u64 | 1) as *mut i64;
    v58 = (&mut v27 as u64 | 1) as *mut i64;
    v69 = core::ptr::null_mut__;
    v72 = 0xff;
// label_101feccd0:
    v59 = (v165 + v69 as i64 * 0x60) as *mut u8;
    v1 = *v59;
    v32 = *(&mut v59[1] as *mut i64);
    v171 = *(&mut v59[9] as *mut i64);
    v172 = *(&mut v59[0x11] as *mut u64);
    v173 = *(&mut v59[0x19] as *mut u64);
    v174._0_16_ = *(&mut v59[0x21] as *mut [u8; 16]);
    *(&mut v70[2][0xf] as *mut u64) = *(&mut v59[0x30] as *mut u64);
    if v72 != 0xff {
      *v57 = v41._0_8_;
      v57[1] = v41._8_8_;
      *(&mut v57[2] as *mut [u8; 16]) = v178._0_16_;
      v57[4] = v179._0_8_;
      v57[5] = v179._8_8_;
      *((v57 as i64 + 0x2f) as *mut u64) = *(&mut v70[8][0xf] as *mut u64);
      v74 = *(&mut v59[9] as *mut i64);
      *v58 = *(&mut v59[1] as *mut i64);
      v58[1] = v74;
      v74 = *(&mut v59[0x19] as *mut i64);
      v58[2] = *(&mut v59[0x11] as *mut i64);
      v58[3] = v74;
      *(&mut v58[4] as *mut [u8; 16]) = *(&mut v59[0x21] as *mut [u8; 16]);
      *((v58 as i64 + 0x2f) as *mut u64) = *(&mut v59[0x30] as *mut u64);
      v30[0] = v72;
      v27 = v1;
      v46 = __RNvXs5_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEINtNtB7_4seal19SealedBoundaryOrderB14_E23compare_seal_boundariesCskBvt0J3yUNa_11acp_harness(v25,v30,&mut v27);
      v59 = v170;
      v48 = v169;
      if v46 >> 7 & 1 != 0 {
        v76 = v36;
        v74 = v167;
        if v36 != core::ptr::null_mut__ {
          while v74 != 0 {
            v74 -= 1;
            v76 = *(&mut v76[*(&mut v76[0x1c2] as *mut u16) as u64 * 8 + 0x1c8] as *mut *mut u8);
          }
          v2 = *(&mut v76[0x1c2] as *mut u16);
          if v2 != 0 {
            if &mut v76[v2 as u64 * 0x20 + -0x20] as *mut [u8; 16] != core::ptr::null_mut__ {
              v175._0_16_ = *(&mut v76[v2 as u64 * 0x20 + -0x20] as *mut [u8; 16]);
              v17._0_16_ = v175._0_16_;
              v176 = *(&mut v76[v2 as u64 * 0x20 + -0x10] as *mut i64);
              v177 = *(&mut v76[v2 as u64 * 0x20 + -8] as *mut i64);
              v66 = v170;
              v175._0_16_ = v17._0_16_;
              if v170 != core::ptr::null_mut__ {
                v74 = *((v169 as i64 + v170 as i64 * 0x98 + -0x98) as *mut i64);
                v51 = *((v169 as i64 + v170 as i64 * 0x98 + -0x90) as *mut u64);
                v201 = ((v74 as u64) >> 0x38) as u8;
                v200 = ((v74 as u64) >> 8) as [u8; 6];
                v27 = v74 as u8;
                v204 = (v51 >> 0x38) as u8;
                v203 = (v51 >> 8) as [u8; 6];
                v202 = v51 as u8;
                v78._0_16_ = *((v169 as i64 + v170 as i64 * 0x98 + -0x88) as *mut [u8; 16]);
                v211 = SUB161(v78._0_16_,0xf);
                v210 = SUB162(v78._0_16_,0xd);
                v209 = SUB161(v78._0_16_,0xc);
                v208 = SUB164(v78._0_16_,8);
                v207 = SUB161(v78._0_16_,7);
                v206 = SUB166(v78._0_16_,1);
                v205 = SUB161(v78._0_16_,0);
                v44 = v74 == v175._0_8_;
                if v44 {
                  v44 = v202 == v175[8];
                  if v44 {
                    v14 = (v51 >> 8) as [u8; 7]; // branch-flip
                    if v51 & 1 != 0 {
                      if SUB168(v78._0_16_,1) == *(&mut v70[5][1] as *mut i64) && CONCAT17(v205,v14) == *(&mut v70[4][9] as *mut i64) {
// label_101fed1a8:
                        v38 = *((v169 as i64 + v170 as i64 * 0x98 + -0x38) as *mut i64);
                        v53 = *((v169 as i64 + v170 as i64 * 0x98 + -0x30) as *mut u64);
                        v79 = *((v169 as i64 + v170 as i64 * 0x98 + -0x28) as *mut u64);
                        v83 = *((v169 as i64 + v170 as i64 * 0x98 + -0x20) as *mut u64);
                        v138 = ((v53 as u64) >> 0x38) as u8;
                        v137 = SUB87(v53,0);
                        v140 = ((v79 as u64) >> 0x38) as u8;
                        v139 = v79 as [u8; 7];
                        v142 = ((v83 as u64) >> 0x38) as u8;
                        v141 = v83 as [u8; 7];
                        v53 = *((v169 as i64 + v170 as i64 * 0x98 + -0x18) as *mut u64);
                        v79 = *((v169 as i64 + v170 as i64 * 0x98 + -0x10) as *mut u64);
                        v144 = ((v53 as u64) >> 0x38) as u8;
                        v143 = SUB87(v53,0);
                        v146 = ((v79 as u64) >> 0x38) as u8;
                        v145 = SUB87(v79,0);
                        v53 = *((v169 as i64 + v170 as i64 * 0x98 + -8) as *mut u64);
                        v148 = ((v53 as u64) >> 0x38) as u8;
                        v147 = v53 as [u8; 7];
                        v27 = v72;
                        *v58 = v41._0_8_;
                        v58[1] = v41._8_8_;
                        *(&mut v58[2] as *mut [u8; 16]) = v178._0_16_;
                        *(&mut v58[4] as *mut [u8; 16]) = v179._0_16_;
                        *((v58 as i64 + 0x2f) as *mut u64) = *(&mut v70[8][0xf] as *mut u64);
                        if __RNvXs5_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEINtNtB7_4seal19SealedBoundaryOrderB14_E23compare_seal_boundariesCskBvt0J3yUNa_11acp_harness(v25,&mut v38,&mut v27) & 0xff == 0 {
                          v53 = *((v48 as i64 + v59 as i64 * 0x98 + -0x78) as *mut u64);
                          v79 = *((v48 as i64 + v59 as i64 * 0x98 + -0x70) as *mut u64);
                          v213 = ((v53 as u64) >> 0x38) as u8;
                          v212 = SUB87(v53,0);
                          v215 = ((v79 as u64) >> 0x38) as u8;
                          v214 = SUB87(v79,0);
                          v120 = *((v48 as i64 + v59 as i64 * 0x98 + -0x58) as *mut i64);
                          v83 = *((v48 as i64 + v59 as i64 * 0x98 + -0x50) as *mut u64);
                          v26._7_1_ = ((v120 as u64) >> 0x38) as u8;
                          v26._0_7_ = SUB87(v120,0);
                          v222 = ((v83 as u64) >> 0x38) as u8;
                          v221 = v83 as [u8; 7];
                          v117 = *((v48 as i64 + v59 as i64 * 0x98 + -0x68) as *mut i64);
                          v84 = *((v48 as i64 + v59 as i64 * 0x98 + -0x60) as *mut u64);
                          v217 = ((v117 as u64) >> 0x38) as u8;
                          v216 = v117 as [u8; 7];
                          v220 = ((v84 as u64) >> 0x38) as u8;
                          v219 = ((v84 as u64) >> 8) as [u8; 6];
                          v218 = v84 as u8;
                          v123 = *((v48 as i64 + v59 as i64 * 0x98 + -0x48) as *mut i64);
                          v224 = ((v123 as u64) >> 0x38) as u8;
                          v223 = v123 as [u8; 7];
                          v114 = ((v53 as u64) >> 8) as [u8; 7];
                          v113 = v53 as u8;
                          v116 = SUB87((v79 as u64) >> 8,0);
                          v115 = v79 as u8;
                          v119 = ((v84 as u64) >> 8) as [u8; 7];
                          v122 = SUB87((v83 as u64) >> 8,0);
                          v121 = v83 as u8;
                          v30._1_7_ = SUB167(v175._0_16_,1);
                          v30[0] = SUB161(v175._0_16_,0);
                          v37 = SUB167(v175._0_16_,9);
                          v108 = SUB161(v175._0_16_,8);
                          v110 = SUB87((v176 as u64) >> 8,0);
                          v109 = v176 as u8;
                          v112 = ((v177 as u64) >> 0x20) as u32;
                          v111 = v177 as u32;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x78) as *mut u64) = v53;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x70) as *mut u64) = v79;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x68) as *mut i64) = v117;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x60) as *mut u64) = v84;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x58) as *mut i64) = v120;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x50) as *mut u64) = v83;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x48) as *mut i64) = v123;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x98) as *mut u64) = v175._0_8_;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x90) as *mut u64) = v175._8_8_;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x88) as *mut i64) = v176;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x80) as *mut i64) = v177;
                          v66 = (v48 as i64 + v59 as i64 * 0x98 + -0x40) as *mut u8;
                          v66[0] = 0;
                          v66[1] = 0;
                          v66[2] = 0;
                          v66[3] = 0;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x38) as *mut u8) = v1;
                          v9._8_8_ = v171;
                          v9._0_8_ = v32;
                          *((v48 as i64 + v59 as i64 * 0x98 + -8) as *mut u64) = *(&mut v70[2][0xf] as *mut u64);
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x17) as *mut u64) = v174._0_8_;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0xf) as *mut u64) = v174._8_8_;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x27) as *mut u64) = v172;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x1f) as *mut u64) = v173;
                          *((v48 as i64 + v59 as i64 * 0x98 + -0x37) as *mut [u8; 16]) = v9._0_16_;
                          v66 = v59;
                          v118 = v218;
                          /* kuna: unstructured goto to label_101fecd6c */ panic!("kuna: unstructured goto to label_101fecd6c");
                        }
                        v66 = v170;
                      }
                    }
                    else if (CONCAT17(v205,v14) == *(&mut v70[4][9] as *mut i64) && SUB168(v78._0_16_,1) == *(&mut v70[5][1] as *mut i64)) && SUB164(v78._0_16_,9) == *(&mut v70[5][9] as *mut i32) {
                      /* kuna: unstructured goto to label_101fed1a8 */ panic!("kuna: unstructured goto to label_101fed1a8");
                    }
                  }
                }
              }
              if v66 == v39 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v39);
              }
              v59 = (v169 as i64 + v66 as i64 * 0x98) as *mut u8;
              *(v59 as *mut u64) = v175._0_8_;
              *(&mut v59[8] as *mut u64) = v175._8_8_;
              *(&mut v59[0x10] as *mut i64) = v176;
              *(&mut v59[0x18] as *mut i64) = v177;
              v59[0x20] = v72;
              *(&mut v59[0x21] as *mut u64) = v41._0_8_;
              *(&mut v59[0x29] as *mut u64) = v41._8_8_;
              *(&mut v59[0x31] as *mut u64) = v178._0_8_;
              *(&mut v59[0x39] as *mut u64) = v178._8_8_;
              *(&mut v59[0x41] as *mut u64) = v179._0_8_;
              *(&mut v59[0x49] as *mut u64) = v179._8_8_;
              *(&mut v59[0x50] as *mut i64) = *(&mut v70[8][0xf] as *mut i64);
              v59[0x58] = 0;
              v59[0x59] = 0;
              v59[0x5a] = 0;
              v59[0x5b] = 0;
              v59[0x60] = v1;
              v74 = *(&mut v70[2][0xf] as *mut i64);
              *(&mut v59[0x61] as *mut i64) = v32;
              *(&mut v59[0x69] as *mut i64) = v171;
              *(&mut v59[0x90] as *mut i64) = v74;
              *(&mut v59[0x81] as *mut [u8; 16]) = v174._0_16_;
              *(&mut v59[0x71] as *mut u64) = v172;
              *(&mut v59[0x79] as *mut u64) = v173;
              v170 = &mut v66[1];
            }
          }
        }
      }
    }
// label_101fecd6c:
    v54 = v166;
    v71 = v69;
    if v69 < v166 {
      v66 = (v69 as i64 * 0x60) as *mut u8;
      loop {
        v59 = &mut v66[v165];
        v30._1_7_ = SUB87((*(v59 as *mut u64) as u64) >> 8,0);
        v30[0] = *(v59 as *mut u64) as u8;
        v37 = SUB87((*(&mut v59[8] as *mut u64) as u64) >> 8,0);
        v108 = *(&mut v59[8] as *mut u64) as u8;
        v110 = SUB87((*(&mut v59[0x10] as *mut u64) as u64) >> 8,0);
        v109 = *(&mut v59[0x10] as *mut u64) as u8;
        v112 = ((*(&mut v59[0x18] as *mut u64) as u64) >> 0x20) as u32;
        v111 = *(&mut v59[0x18] as *mut u64) as u32;
        v114 = ((*(&mut v59[0x20] as *mut u64) as u64) >> 8) as [u8; 7];
        v113 = *(&mut v59[0x20] as *mut u64) as u8;
        v116 = SUB87((*(&mut v59[0x28] as *mut u64) as u64) >> 8,0);
        v115 = *(&mut v59[0x28] as *mut u64) as u8;
        v117 = *(&mut v59[0x30] as *mut i64);
        v27 = v1;
        v10._8_8_ = v173;
        v10._0_8_ = v172;
        *v58 = v32;
        v58[1] = v171;
        *(&mut v58[2] as *mut [u8; 16]) = v10._0_16_;
        *(&mut v58[4] as *mut [u8; 16]) = v174._0_16_;
        *((v58 as i64 + 0x2f) as *mut u64) = *(&mut v70[2][0xf] as *mut u64);
        v51 = __RNvXs5_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEINtNtB7_4seal19SealedBoundaryOrderB14_E23compare_seal_boundariesCskBvt0J3yUNa_11acp_harness(v25,v30,&mut v27);
        v54 = v166;
        if v51 & 0xff != 0 {
          break;
        }
        v71 = &mut (*v71)[1] as *mut [u8; 16];
        v66 = &mut v66[0x60];
        if !(v71 < v166) {
          break;
        }
      }
    }
    if v71 < v69 {
      /* kuna: unstructured goto to label_101fed9cc */ panic!("kuna: unstructured goto to label_101fed9cc");
    }
    if v54 < v71 {
      /* kuna: unstructured goto to label_101fed9cc */ panic!("kuna: unstructured goto to label_101fed9cc");
    }
    if v69 == v71 {
      /* kuna: unstructured goto to label_101fecca4 */ panic!("kuna: unstructured goto to label_101fecca4");
    }
    v66 = (v165 + v71 as i64 * 0x60) as *mut u8;
    v76 = (v165 + v69 as i64 * 0x60) as *mut u8;
    loop {
      if v76[0x38] != 1 {
        v59 = v36;
        if v36 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101fedabc */ panic!("kuna: unstructured goto to label_101fedabc");
        }
        v95 = v167;
        v70 = *(&mut v76[0x40] as *mut *mut [u8; 16]);
        v72 = v76[0x48];
        v51 = 0x10;
        if v72 == 0 {
          v51 = 0x14;
        }
        loop {
          v2 = *(&mut v59[0x1c2] as *mut u16);
          v73 = &mut v59[0x160];
          v75 = &mut v59[9];
          v74 = (v2 as u64) << 5;
          v67 = 0xffffffffffffffff;
          loop {
            if v74 == 0 {
              v67 = v2 as u64;
              /* kuna: unstructured goto to label_101fecf18 */ panic!("kuna: unstructured goto to label_101fecf18");
            }
            v48 = *(&mut v75[-9] as *mut *mut [u8; 16]);
            v45 = v48 < v70;
            if v70 < v48 {
              v45 = 0xff;
            }
            if (v70 == v48 && (v45 = v72 - v75[-1], v45 == b'\0')) {
              v47 = memcmp(&mut v76[0x49],v75,v51);
              v45 = 0 < v47;
              if v47 <= -1 {
                v45 = 0xff;
              }
            }
            v75 = &mut v75[0x20];
            v73 = &mut v73[8];
            v67 += 1;
            v74 -= 0x20;
            if !(v45 == 0x1) {
              break;
            }
          }
          if v45 == b'\0' {
            break;
          }
// label_101fecf18:
          if v95 == 0 {
            /* kuna: unstructured goto to label_101fedabc */ panic!("kuna: unstructured goto to label_101fedabc");
          }
          v95 -= 1;
          v59 = *(&mut v59[v67 * 8 + 0x1c8] as *mut *mut u8);
        }
        v74 = *(v73 as *mut i64);
        *(v73 as *mut i64) = v74 + -1;
        if v74 + -1 == 0 {
          __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjE6removeB18_ECskBvt0J3yUNa_11acp_harness(&mut v36,&mut v76[0x40]);
        }
      }
      v76 = &mut v76[0x60];
      if !(v76 != v66) {
        break;
      }
    }
    if v71 <= v166 {
      v66 = (v165 + v71 as i64 * 0x60) as *mut u8;
      v59 = (v165 + v69 as i64 * 0x60) as *mut u8;
// label_101fecfb4:
      if v59[0x38] & 1 != 0 {
        v17._0_16_ = *(&mut v59[0x40] as *mut [u8; 16]);
        v37 = SUB167(v17._0_16_,9);
        v108 = SUB161(v17._0_16_,8);
        v72 = v108;
        v30._1_7_ = SUB167(v17._0_16_,1);
        v30[0] = SUB161(v17._0_16_,0);
        v110 = SUB87((*(&mut v59[0x50] as *mut u64) as u64) >> 8,0);
        v109 = *(&mut v59[0x50] as *mut u64) as u8;
        v112 = ((*(&mut v59[0x58] as *mut u64) as u64) >> 0x20) as u32;
        v111 = *(&mut v59[0x58] as *mut u64) as u32;
        if v36 != core::ptr::null_mut__ {
          v67 = SUB168(v17._0_16_,0);
          v51 = 0x10;
          v74 = v167;
          v76 = v36;
          if v108 == 0 {
            v51 = 0x14;
          }
          loop {
            v2 = *(&mut v76[0x1c2] as *mut u16);
            v73 = &mut v76[9];
            v55 = (v2 as u64) << 5;
            v68 = 0xffffffffffffffff;
            loop {
              v23 = v207;
              v207 = ((v76 as u64) >> 0x38) as u8;
              v24 = v207;
              v60 = v2 as u64;
              v207 = v23;
              if v55 == 0 {
                /* kuna: unstructured goto to label_101fed074 */ panic!("kuna: unstructured goto to label_101fed074");
              }
              v60 = *(&mut v73[-9] as *mut u64);
              v45 = v60 < v67;
              if v67 < v60 {
                v45 = 0xff;
              }
              if (v67 == v60 && (v45 = v72 - v73[-1], v45 == b'\0')) {
                v47 = memcmp(&mut v37,v73,v51);
                v45 = 0 < v47;
                if v47 <= -1 {
                  v45 = 0xff;
                }
              }
              v73 = &mut v73[0x20];
              v68 += 1;
              v55 -= 0x20;
              if !(v45 == 0x1) {
                break;
              }
            }
            v60 = v68;
            if v45 == b'\0' {
              v206 = ((v76 as u64) >> 8) as [u8; 6];
              v205 = v76 as u8;
              v211 = ((v74 as u64) >> 0x38) as u8;
              v210 = ((v74 as u64) >> 0x28) as u16;
              v209 = ((v74 as u64) >> 0x20) as u8;
              v208 = v74 as u32;
              v213 = (v68 >> 0x38) as u8;
              v212 = SUB87(v68,0);
              v215 = ((&mut v36 as u64) >> 0x38) as u8;
              v214 = SUB87(&mut v36,0);
              v202 = 2;
              v207 = v24;
              /* kuna: unstructured goto to label_101fecf8c */ panic!("kuna: unstructured goto to label_101fecf8c");
            }
// label_101fed074:
            if v74 == 0 {
              /* kuna: unstructured goto to label_101fed0ac */ panic!("kuna: unstructured goto to label_101fed0ac");
            }
            v74 -= 1;
            v76 = *(&mut v76[v60 * 8 + 0x1c8] as *mut *mut u8);
          }
        }
        v17._0_16_ = *(&mut v59[0x40] as *mut [u8; 16]);
        v53 = *(&mut v59[0x50] as *mut u64);
        v79 = *(&mut v59[0x58] as *mut u64);
        v204 = SUB161(v17._0_16_,0xf);
        v203 = SUB166(v17._0_16_,9);
        v202 = SUB161(v17._0_16_,8);
        v201 = SUB161(v17._0_16_,7);
        v200 = SUB166(v17._0_16_,1);
        v27 = SUB161(v17._0_16_,0);
        v207 = ((v53 as u64) >> 0x38) as u8;
        v206 = ((v53 as u64) >> 8) as [u8; 6];
        v205 = v53 as u8;
        v211 = ((v79 as u64) >> 0x38) as u8;
        v210 = ((v79 as u64) >> 0x28) as u16;
        v209 = ((v79 as u64) >> 0x20) as u8;
        v208 = v79 as u32;
        v213 = ((&mut v36 as u64) >> 0x38) as u8;
        v212 = SUB87(&mut v36,0);
        v215 = 0;
        v214 = 0;
        /* kuna: unstructured goto to label_101fecf8c */ panic!("kuna: unstructured goto to label_101fecf8c");
      }
      /* kuna: unstructured goto to label_101fecfa8 */ panic!("kuna: unstructured goto to label_101fecfa8");
    }
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v69,v71,v166,0x109603518);
// label_101feda38:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x107de3d80,0x5b,0x1095fe660);
// label_101feda50:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc30);
// label_101feda5c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2130);
// label_101feda68:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x830);
// label_101feda74:
    v17._0_16_ = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30);
    v48 = SUB168(v17._0_16_,8);
    v74 = SUB168(v17._0_16_,0);
// label_101feda80:
    if (0x15 as *mut [u8; 16]) <= v48 {
      /* kuna: unstructured goto to label_101fedb04 */ panic!("kuna: unstructured goto to label_101fedb04");
    }
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTINtNtCs3D23YHuNlAj_7deltadb4seal14SealedBoundaryNtNtB1s_5delta7DeltaIdEbB29_ENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_7sort_byNCINvMs6_NtB1s_14fragment_indexINtB3w_13FragmentIndexB29_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27rebuild_effective_seal_runsINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterINtB1q_21IndexedSealedIntervalB29_EENCNvB3s_26ensure_effective_seal_runs0EE0E0ECskBvt0J3yUNa_11acp_harness(v74,v48,v30);
  }
  v59 = core::ptr::null_mut__;
  v76 = core::ptr::null_mut__;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCskBvt0J3yUNa_11acp_harness(&mut v36);
  /* kuna: unstructured goto to label_101fed360 */ panic!("kuna: unstructured goto to label_101fed360");
// label_101fed0ac:
  v217 = 0;
  v216 = 0;
  v220 = (v60 >> 0x38) as u8;
  v219 = (v60 >> 8) as [u8; 6];
  v218 = v60 as u8;
  v17._0_16_ = *(&mut v59[0x40] as *mut [u8; 16]);
  v53 = *(&mut v59[0x50] as *mut u64);
  v79 = *(&mut v59[0x58] as *mut u64);
  v204 = SUB161(v17._0_16_,0xf);
  v203 = SUB166(v17._0_16_,9);
  v202 = SUB161(v17._0_16_,8);
  v201 = SUB161(v17._0_16_,7);
  v200 = SUB166(v17._0_16_,1);
  v27 = SUB161(v17._0_16_,0);
  v207 = ((v53 as u64) >> 0x38) as u8;
  v206 = ((v53 as u64) >> 8) as [u8; 6];
  v205 = v53 as u8;
  v211 = ((v79 as u64) >> 0x38) as u8;
  v210 = ((v79 as u64) >> 0x28) as u16;
  v209 = ((v79 as u64) >> 0x20) as u8;
  v208 = v79 as u32;
  v214 = SUB87(v76,0);
  v213 = ((&mut v36 as u64) >> 0x38) as u8;
  v212 = SUB87(&mut v36,0);
  v215 = v24;
// label_101fecf8c:
  v52 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjE10or_defaultCskBvt0J3yUNa_11acp_harness(&mut v27) as *mut i64;
  *v52 = *v52 + 1;
// label_101fecfa8:
  v70 = &mut v32 as *mut [u8; 16];
  v59 = &mut v59[0x60];
  if v59 == v66 {
    /* kuna: unstructured goto to label_101fecca0 */ panic!("kuna: unstructured goto to label_101fecca0");
  }
  /* kuna: unstructured goto to label_101fecfb4 */ panic!("kuna: unstructured goto to label_101fecfb4");
// label_101fecca0:
  v54 = v166;
// label_101fecca4:
  v59 = v170;
  v48 = v169;
  v76 = v39;
  v178._8_8_ = v173;
  v178._0_8_ = v172;
  v41._8_8_ = v171;
  v41._0_8_ = v32;
  v179._0_16_ = v174._0_16_;
  *(&mut v70[8][0xf] as *mut u64) = *(&mut v70[2][0xf] as *mut u64);
  v69 = v71;
  v72 = v1;
  if v54 <= v71 {
    /* kuna: unstructured goto to label_101fed32c */ panic!("kuna: unstructured goto to label_101fed32c");
  }
  /* kuna: unstructured goto to label_101feccd0 */ panic!("kuna: unstructured goto to label_101feccd0");
// label_101fed32c:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCskBvt0J3yUNa_11acp_harness(&mut v36);
// label_101fed360:
  loop {
    if v35 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v165,v35 as i64 * 0x60,8);
    }
    if v76 == 0xffffffffffffffff as *mut u8 {
      break;
    }
    if v59 != core::ptr::null_mut__ {
      v69 = (v48 as i64 + v59 as i64 * 0x98) as *mut [u8; 16];
      v66 = 0x1330 as *mut u8;
      v71 = 0x1096034e0 as *mut [u8; 16];
      v70 = v48;
      loop {
        v74 = *(*v70 as *mut i64);
        v72 = (*v70)[8];
        v55 = *(&mut v70[3][9] as *mut i64);
        v64 = *(&mut v70[4][1] as *mut i64);
        v53 = *(&mut v70[4][9] as *mut u64);
        v79 = *(*(&mut v70[1][9] as *mut [u8; 15]) as *mut u64);
        v20 = *(&mut v70[1][9] as *mut [u8; 15]);
        v148 = ((v55 as u64) >> 0x38) as u8;
        v147 = v55 as [u8; 7];
        v150 = ((v64 as u64) >> 0x38) as u8;
        v149 = v64 as [u8; 7];
        v152 = ((v53 as u64) >> 0x38) as u8;
        v151 = SUB87(v53,0);
        v154 = ((*(&mut v70[5][1] as *mut u64) as u64) >> 0x38) as u8;
        v153 = *(&mut v70[5][1] as *mut u64) as [u8; 7];
        v140 = ((v79 as u64) >> 0x38) as u8;
        v139 = v79 as [u8; 7];
        v142 = ((*(&mut v70[2][1] as *mut u64) as u64) >> 0x38) as u8;
        v141 = *(&mut v70[2][1] as *mut u64) as [u8; 7];
        v144 = ((*(&mut v70[2][9] as *mut u64) as u64) >> 0x38) as u8;
        v143 = SUB87(*(&mut v70[2][9] as *mut u64),0);
        v146 = ((*(&mut v70[3][1] as *mut u64) as u64) >> 0x38) as u8;
        v145 = SUB87(*(&mut v70[3][1] as *mut u64),0);
        v158 = *(&mut v70[6][9] as *mut u64);
        v159 = *(&mut v70[7][1] as *mut u64);
        v160 = *(&mut v70[7][9] as *mut u64);
        v78._0_16_ = *(&mut v70[5][9] as *mut [u8; 16]);
        v164 = SUB168(*(&mut v70[8][8] as *mut [u8; 16]),8);
        v163 = SUB167(*(&mut v70[8][8] as *mut [u8; 16]),1);
        v162 = ((*(&mut v70[8][1] as *mut u64) as u64) >> 0x38) as u8;
        v161 = *(&mut v70[8][1] as *mut u64) as [u8; 7];
        v157 = SUB168(v78._0_16_,8);
        v156 = SUB161(v78._0_16_,7);
        v155 = SUB167(v78._0_16_,0);
        v17._0_16_ = *(&mut (*v70)[9] as *mut [u8; 16]);
        v138 = SUB161(v17._0_16_,0xf);
        v137 = SUB167(v17._0_16_,8);
        v38 = SUB168(v17._0_16_,0);
        if v72 == 2 {
          break;
        }
        v199 = SUB164(v78._0_16_,3);
        v198 = CONCAT71(v155,v154) as i32;
        v182 = SUB161(v17._0_16_,7);
        v181 = SUB167(v17._0_16_,0);
        v189 = v142;
        v188 = SUB156(v20,9);
        v187 = SUB151(v20,8);
        v186 = SUB154(v20,4);
        v185 = SUB154(v20,0);
        v34 = v74;
        v180 = v72;
        v183 = v137;
        v184 = v138;
        v190 = v143;
        v191 = v144;
        v192 = v145;
        v193 = v146;
        v194 = v55;
        v195 = v64;
        v196 = v53;
        v197 = v153;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8) as *mut u64;
        v17._0_16_ = v94._0_16_;
        if v49 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101fed9e0 */ panic!("kuna: unstructured goto to label_101fed9e0");
        }
        v56 = v103;
        *v49 = 1;
        v49[1] = 1;
        v49[2] = v94._0_8_;
        v49[3] = v94._8_8_;
        *(&mut v49[4] as *mut u32) = 0;
        *(&mut v49[0x265] as *mut u32) = 0;
        v41._0_16_ = v3._0_16_;
        v178._0_16_ = v6._0_16_;
        v179._0_8_ = v103 as u64;
        v53 = v3._8_8_;
        v3._8_8_ = 0;
        v3._0_8_ = v49 as u64;
        v103 = core::ptr::null_mut__;
        if v53 != 0 { // branch-flip
          if v56 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101feda38 */ panic!("kuna: unstructured goto to label_101feda38");
          }
          v27 = 0;
          v56 = &mut v41[8];
        }
        else {
          v27 = 1;
          if v56 == core::ptr::null_mut__ {
            v27 = 2;
          }
        }
        v237 = v41 as *mut i64;
        v238 = 0;
        v208 = CONCAT31(v208._1_3_,2);
        v234 = CONCAT31(v234._1_3_,2);
        v236 = 0xff;
        v201 = 0;
        v200 = 0;
        v204 = ((v56 as u64) >> 0x38) as u8;
        v203 = ((v56 as u64) >> 8) as [u8; 6];
        v202 = v56 as u8;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB8_9allocator12ArcAllocatorE9seek_withB2Z_DINtB1a_19SealedBoundaryOrderB20_EEL_ECskBvt0J3yUNa_11acp_harness(&mut v27,&mut v34,0,v25,0x1096034e0);
        if v238 == 0 {
          /* kuna: unstructured goto to label_101fed9b4 */ panic!("kuna: unstructured goto to label_101fed9b4");
        }
        v70 = &mut v70[9][8] as *mut [u8; 16];
        v55 = (v238 as u64) << 3;
        v62 = v40;
        v57 = v237;
        loop {
          v64 = *v57;
          v61 = &mut v62[1];
          v51 = *v62;
          v67 = *((v64 + 0x1328) as *mut u32) as u64;
          if *((v64 + 0x10) as *mut u32) & 1 != 0 {
            break;
          }
          if v67 <= v51 {
            /* kuna: unstructured goto to label_101fedad4 */ panic!("kuna: unstructured goto to label_101fedad4");
          }
          v57 = (v64 + v51 * 8 + 0x1330) as *mut i64;
          v55 -= 8;
          v62 = v61;
          if v55 == 0 {
            /* kuna: unstructured goto to label_101fed9b4 */ panic!("kuna: unstructured goto to label_101fed9b4");
          }
        }
        if v51 < v67 {
          v64 += v51 * 0x98;
          if *((v64 + 5000) as *mut i32) == v198 {
            if *((v64 + 0x1350) as *mut u8) == v186._3_1_ {
              if *((v64 + 0x1350) as *mut u8) != 0x1 { // branch-flip
// label_101fed6e4:
                if (*((v64 + 0x1330) as *mut i64) == v34 && (*((v64 + 0x1338) as *mut u8) == v180)) {
                  if *((v64 + 0x1338) as *mut u8) != 0 { // branch-flip
                    if *((v64 + 0x1341) as *mut i64) == CONCAT17(v184,v183) && *((v64 + 0x1339) as *mut i64) == CONCAT17(v182,v181) {
// label_101fed728:
                      v37 = SUB167(v41._0_16_,9);
                      v108 = SUB161(v41._0_16_,8);
                      v30._1_7_ = SUB167(v41._0_16_,1);
                      v30[0] = SUB161(v41._0_16_,0);
                      v112 = SUB164(v178._0_16_,0xc);
                      v111 = SUB164(v178._0_16_,8);
                      v110 = SUB167(v178._0_16_,1);
                      v109 = SUB161(v178._0_16_,0);
                      v114 = SUB167(v179._0_16_,1);
                      v113 = SUB161(v179._0_16_,0);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECskBvt0J3yUNa_11acp_harness(v3);
                      v3[1] = v30[1];
                      v3[2] = v30[2];
                      v3[3] = v30[3];
                      v3[4] = v30[4];
                      v3[5] = v30[5];
                      v3[6] = v30[6];
                      v3[7] = v30[7];
                      v3[0] = v30[0];
                      v3[8] = v108;
                      v3._9_7_ = v37;
                      v6._1_7_ = v110;
                      v6[0] = v109;
                      v6._8_4_ = v111;
                      v6._12_4_ = v112;
                      v103 = CONCAT71(v114,v113) as *mut u8;
                      v30._1_7_ = SUB87((&mut v34 as u64) >> 8,0);
                      v30[0] = &mut v34 as u8;
                      v37 = 0x102003b;
                      v108 = 0x84;
                      v53 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109360435,v30);
                      v201 = ((v53 as u64) >> 0x38) as u8;
                      v200 = ((v53 as u64) >> 8) as [u8; 6];
                      v27 = v53 as u8;
                      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_rebuilt_effective_seal_runs_must_be_uniquea_mapa_sequenceinsufficient_capacityFragmentIdinsertion_idoffsetHistoryVersionHistoryIddestination_and_source_slices_have_different_lengthsInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownLayoutalignstored_seal_boundaries_must_resolve_in_their_fragment_indexSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrorerrormsgsqlInvalidDatabaseIndexIntegeralias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexErrorCowBTreeMapSummarylenextended_codeInsertionIdis_baseStartfragment_idEnd_,0x2a,&mut v27,0x109603b50,0x109603ca8);
                      break;
                    }
                  }
                  else if (*((v64 + 0x1339) as *mut i64) == CONCAT17(v182,v181) && *((v64 + 0x1341) as *mut i64) == CONCAT17(v184,v183)) && *((v64 + 0x1349) as *mut i32) == v185 {
                    /* kuna: unstructured goto to label_101fed728 */ panic!("kuna: unstructured goto to label_101fed728");
                  }
                }
              }
              else if ((*((v64 + 0x1380) as *mut u8) == v196._7_1_ && (*((v64 + 0x1360) as *mut i64) == CONCAT71(v192,v191))) && (*((v64 + 0x1368) as *mut u8) == v193)) {
                if *((v64 + 0x1368) as *mut u8) != 0 { // branch-flip
                  if *((v64 + 0x1371) as *mut i64) == v195 && *((v64 + 0x1369) as *mut i64) == v194 {
// label_101fed6c4:
                    if (*((v64 + 0x1358) as *mut i64) == CONCAT71(v190,v189) && (*((v64 + 0x1351) as *mut u8) == v187)) {
                      /* kuna: unstructured goto to label_101fed6e4 */ panic!("kuna: unstructured goto to label_101fed6e4");
                    }
                  }
                }
                else if (*((v64 + 0x1369) as *mut i64) == v194 && *((v64 + 0x1371) as *mut i64) == v195) && *((v64 + 0x1379) as *mut i32) == v196 as i32 {
                  /* kuna: unstructured goto to label_101fed6c4 */ panic!("kuna: unstructured goto to label_101fed6c4");
                }
              }
            }
          }
        }
        v126 = v156;
        v125 = v155;
        v128 = ((v157 as u64) >> 0x38) as u8;
        v127 = v157 as [u8; 7];
        v130 = ((v158 as u64) >> 0x38) as u8;
        v129 = SUB87(v158,0);
        v131 = v159;
        v132 = v160;
        v133 = v161;
        v135 = v163;
        v134 = v162;
        v136 = v164;
        v113 = v140;
        v112 = ((v139 as [u8; 7]) >> 0x18) as u32;
        v111._1_3_ = v139 as [u8; 3];
        v115 = v142;
        v114 = v141;
        v118 = v146;
        v117 = CONCAT71(v145,v144);
        v116 = v143;
        v121 = v150;
        v120 = CONCAT71(v149,v148);
        v119 = v147;
        v124 = v154;
        v123 = CONCAT71(v153,v152);
        v122 = v151;
        v30._1_7_ = SUB87((v74 as u64) >> 8,0);
        v30[0] = v74 as u8;
        v111 = CONCAT31(v111._1_3_,v138);
        v110 = v137;
        v109 = ((v38 as u64) >> 0x38) as u8;
        v37 = SUB87(v38,0);
        v108 = v72;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECskBvt0J3yUNa_11acp_harness(&mut v27,v30,v25,0x1096034e0);
        v37 = SUB167(v41._0_16_,9);
        v108 = SUB161(v41._0_16_,8);
        v30._1_7_ = SUB167(v41._0_16_,1);
        v30[0] = SUB161(v41._0_16_,0);
        v112 = SUB164(v178._0_16_,0xc);
        v111 = SUB164(v178._0_16_,8);
        v110 = SUB167(v178._0_16_,1);
        v109 = SUB161(v178._0_16_,0);
        v114 = SUB167(v179._0_16_,1);
        v113 = SUB161(v179._0_16_,0);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECskBvt0J3yUNa_11acp_harness(v3);
        v3[1] = v30[1];
        v3[2] = v30[2];
        v3[3] = v30[3];
        v3[4] = v30[4];
        v3[5] = v30[5];
        v3[6] = v30[6];
        v3[7] = v30[7];
        v3[0] = v30[0];
        v3[8] = v108;
        v3._9_7_ = v37;
        v6._1_7_ = v110;
        v6[0] = v109;
        v6._12_4_ = v112;
        v6._8_4_ = v111;
        v103 = CONCAT71(v114,v113) as *mut u8;
        if !(v70 != v69) {
          break;
        }
      }
    }
    if v76 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v76 as i64 * 0x98,8);
    }
    v74 = v33;
    if v90 == 0 {
// label_101fed994:
      if v74 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v74 * 0x98,8);
      }
      memcpy(v92,v25,0x118);
      return;
    }
    v69 = v42 as *mut [u8; 16];
    v70 = v30 as *mut [u8; 16];
    v71 = &mut (*v91)[v89] as *mut [u8; 16];
    v48 = v91;
    loop {
      v72 = (*v48)[8];
      v66 = (v72 as u64) as *mut u8;
      if v72 == 2 {
        /* kuna: unstructured goto to label_101fed994 */ panic!("kuna: unstructured goto to label_101fed994");
      }
      v64 = *(*v48 as *mut i64);
      v17._0_16_ = *(&mut (*v48)[9] as *mut [u8; 16]);
      v183 = SUB167(v17._0_16_,8);
      v182 = SUB161(v17._0_16_,7);
      v181 = SUB167(v17._0_16_,0);
      v55 = *(&mut v48[1][8] as *mut i64);
      v186._0_3_ = ((v55 as u64) >> 0x28) as [u8; 3];
      v185 = ((v55 as u64) >> 8) as i32;
      v184 = v55 as u8;
      v34 = v64; // branch-flip
      v180 = v72;
      if v42[0] != 0 {
        if v102 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101feda38 */ panic!("kuna: unstructured goto to label_101feda38");
        }
        v27 = 0;
        v54 = v69;
      }
      else {
        v27 = 1;
        if v102 == core::ptr::null_mut__ {
          v27 = 2;
        }
        v54 = v102;
      }
      v234 = 0;
      v208 = CONCAT31(v208._1_3_,2);
      v218 = 2;
      v225 = 0xff;
      v233 = ((v93 as u64) >> 0x38) as u8;
      v232 = SUB87(v93,0);
      v201 = 0;
      v200 = 0;
      v204 = ((v54 as u64) >> 0x38) as u8;
      v203 = ((v54 as u64) >> 8) as [u8; 6];
      v202 = v54 as u8;
      v11[8] = v184;
      v11._0_8_ = SUB168(v17._0_16_,7);
      v11._9_4_ = v185;
      v11._13_3_ = v186 as [u8; 3];
      v37 = v181;
      v30._1_7_ = SUB87((v64 as u64) >> 8,0);
      v30[0] = v64 as u8;
      v112 = SUB164(v11._0_16_,0xc);
      v111 = v55 as u32;
      v108 = v72;
      v109 = v182;
      v110 = v183;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1b_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE4seekB1S_ECskBvt0J3yUNa_11acp_harness(&mut v27,v30,0);
      if v234 == 0 {
        break;
      }
      v48 = &mut v48[9][8] as *mut [u8; 16];
      v55 = (v234 as u64) << 3;
      v57 = CONCAT17(v233,v232) as *mut i64;
      v62 = v43;
      loop {
        v65 = *v57;
        v61 = &mut v62[1];
        v51 = *v62;
        v67 = *((v65 + 0x428) as *mut u32) as u64;
        if *((v65 + 0x10) as *mut u32) & 1 != 0 {
          break;
        }
        if v67 <= v51 {
          /* kuna: unstructured goto to label_101fedad4 */ panic!("kuna: unstructured goto to label_101fedad4");
        }
        v57 = (v65 + v51 * 8 + 0x430) as *mut i64;
        v55 -= 8;
        v62 = v61;
        if v55 == 0 {
          /* kuna: unstructured goto to label_101fed9b4 */ panic!("kuna: unstructured goto to label_101fed9b4");
        }
      }
      if v67 <= v51 { // branch-flip
// label_101fed91c:
        v12._1_7_ = v183;
        v12[0] = v182;
        v12[8] = v184;
        v12._9_4_ = v185;
        v12._13_3_ = v186 as [u8; 3];
        v37 = v181;
        v108 = v180;
        v30._1_7_ = SUB87((v34 as u64) >> 8,0);
        v30[0] = v34 as u8;
        v112 = SUB164(v12._0_16_,0xc);
        v111 = CONCAT31(v185 as [u8; 3],v184);
        v110 = v183;
        v109 = v182;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB1b_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECskBvt0J3yUNa_11acp_harness(&mut v27,v30,1);
      }
      else {
        v65 += v51 * 0x20;
        v55 = *((v65 + 0x439) as *mut i64);
        v63 = *((v65 + 0x441) as *mut i64);
        v47 = *((v65 + 0x449) as *mut i32);
        v112._1_3_ = ((*((v65 + 0x44c) as *mut u32) as u32) >> 8) as [u8; 3];
        v112._0_1_ = ((v47 as u32) >> 0x18) as u8;
        v111._0_1_ = (v63 >> 0x38) as u8;
        v111 = CONCAT31(v47 as [u8; 3],v111 as u8);
        v110 = SUB87(v63,0);
        v109 = ((v55 as u64) >> 0x38) as u8;
        v37 = SUB87(v55,0);
        if *((v65 + 0x430) as *mut i64) != v64 || *((v65 + 0x438) as *mut u8) & 1 != v72 {
          /* kuna: unstructured goto to label_101fed91c */ panic!("kuna: unstructured goto to label_101fed91c");
        }
        if *((v65 + 0x438) as *mut u8) & 1 != 0 { // branch-flip
          if v63 != CONCAT17(v184,v183) || v55 != CONCAT17(v182,v181) {
            /* kuna: unstructured goto to label_101fed91c */ panic!("kuna: unstructured goto to label_101fed91c");
          }
        }
        else if (v55 != CONCAT17(v182,v181) || v63 != CONCAT17(v184,v183)) || v47 != v185 {
          /* kuna: unstructured goto to label_101fed91c */ panic!("kuna: unstructured goto to label_101fed91c");
        }
      }
      if v48 == v71 {
        /* kuna: unstructured goto to label_101fed994 */ panic!("kuna: unstructured goto to label_101fed994");
      }
    }
// label_101fed9b4:
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x107de3d58,0x28,0x109600090);
// label_101fed9cc:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v69,v71);
    v17._0_16_ = v94._0_16_;
// label_101fed9e0:
    v94._0_16_ = v17._0_16_;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2630);
// label_101fed9ec:
    v201 = ((v30 as u64) >> 0x38) as u8;
    v200 = ((v30 as u64) >> 8) as [u8; 6];
    v27 = v30 as u8;
    v204 = 0;
    v203 = 0x1062bf5;
    v202 = 0x14;
    v48 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v27) as *mut [u8; 16];
    v76 = 0xffffffffffffffff as *mut u8;
    v59 = v66;
  }
  v201 = ((v48 as u64) >> 0x38) as u8;
  v200 = ((v48 as u64) >> 8) as [u8; 6];
  v27 = v48 as u8;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_stored_seal_intervals_must_resolve_while_rebuilding_effective_seal_runsrebuilt_effective_seal_runs_must_be_uniquea_mapa_sequenceinsufficient_capacityFragmentIdinsertion_idoffsetHistoryVersionHistoryIddestination_and_source_slices_have_different_lengthsInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownLayoutalignstored_seal_boundaries_must_resolve_in_their_fragment_indexSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrorerrormsgsqlInvalidDatabaseIndexIntegeralias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexErrorCowBTreeMapSummarylenextended_codeInsertionIdis_baseStartfragment_idEnd_,0x47,&mut v27,0x109603b50,0x109603c90);
  v70 = 0xffffffffffffffff as *mut [u8; 16];
// label_101fedabc:
  v17._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_a_seal_interval_must_start_before_it_ends_,0x29,0x109603500);
  v67 = SUB168(v17._0_16_,8);
  v51 = SUB168(v17._0_16_,0);
  v66 = v59;
// label_101fedad4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v51,v67,0x109600078);
// label_101fedae0:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x107de3d80,0x5b,0x1095ffda8);
// label_101fedaf8:
  v17._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
  v48 = SUB168(v17._0_16_,8);
  v74 = SUB168(v17._0_16_,0);
// label_101fedb04:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTINtNtCs3D23YHuNlAj_7deltadb4seal14SealedBoundaryNtNtB15_5delta7DeltaIdEbB1M_ENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCINvMs6_NtB15_14fragment_indexINtB38_13FragmentIndexB1M_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27rebuild_effective_seal_runsINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterINtB13_21IndexedSealedIntervalB1M_EENCNvB34_26ensure_effective_seal_runs0EE0E0INtNtB2n_3vec3VecBZ_EEB15_(v74,v48,&mut v27);
  /* kuna: unstructured goto to label_101fecc5c */ panic!("kuna: unstructured goto to label_101fecc5c");
}