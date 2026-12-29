// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1053c6a9c; symbol: __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker3new(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut i64, mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: u64, mut a6: *mut i64) -> *mut [u8; 16]
{
  let mut v1: *mut [u8; 12]; // tmp
  let mut v2: *mut [u8; 16]; // d0 | d1 | stack - 0x13b0 | stack - 0x17e0 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xa0 | stack - 0xd10 | stack - 0xee0 | x10 | x13
  let mut v3: bool; // tmp
  let mut v4: u16; // stack - 0x28cc | w10 | w8
  let mut v5: [u8; 16]; // q1 | ram 0x1098b65e0 | stack - 0x1d17 | stack - 0x1ec4 | stack - 0x28b0
  let mut v6: [u8; 16]; // d2 | q2 | stack - 0x18d0 | stack - 0x1e91
  let mut v7: [u8; 16]; // d3 | q3 | stack - 0x18c0 | stack - 0x1e81
  let mut v8: [u8; 16]; // q0 | stack - 0x1be0 | stack - 0x1d27 | stack - 0x1d28 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0x1bff
  let mut v10: [u8; 16]; // d1 | q1 | stack - 0x1c30 | stack - 0xc78 | stack - 0xc80
  let mut v11: [u8; 16]; // d0 | q0 | q2 | stack - 0x1c20 | stack - 0xc68 | stack - 0xc70
  let mut v12: [u8; 16]; // d1 | q1 | q3 | stack - 0x1c10 | stack - 0xc58 | stack - 0xc60
  let mut v13: [u8; 12]; // tmp
  let mut v14: [u8; 15]; // tmp
  let mut v15: [u8; 15]; // tmp
  let mut v16: [u8; 16]; // stack - 0x1db0
  let mut v17: [u8; 16]; // stack - 0xcb0
  let mut v18: [u8; 16]; // stack - 0xca0
  let mut v19: [u8; 16]; // stack - 0x1db0
  let mut v20: *mut u8; // tmp
  let mut v21: u32; // stack - 0x1d18 | stack - 0x1ec8
  let mut v22: u32; // stack - 0x1d14 | stack - 0x1ec4
  let mut v23: [u8; 16]; // q0 | stack - 0x1d27 | stack - 0x1ee0
  let mut v24: [u8; 16]; // q0 | stack - 0x1db0
  let mut v25: *mut [u8; 16]; // d0 | d1 | stack - 0x17a0 | stack - 0x1900 | stack - 0x1d20 | stack - 0x1ed0 | stack - 0xcc0 | stack - 0xea0
  let mut v26: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0xeb0
  let mut v27: u64; // q0 | q1 | stack - 0x1748 | stack - 0x1798 | stack - 0x1d18 | stack - 0x7b8 | stack - 0xcb8 | stack - 0xe48 | stack - 0xe98
  let mut v28: *mut [u8; 16]; // d0 | d1 | stack - 0x17b0 | stack - 0x1d30 | stack - 0xcd0 | stack - 0xeb0
  let mut v29: *mut [u8; 16]; // d0 | d1 | stack - 0x17a0 | stack - 0x1d20 | stack - 0xcc0 | stack - 0xea0
  let mut v30: u64; // q0 | q1 | stack - 0x1798 | stack - 0x1d18 | stack - 0xcb8 | stack - 0xe98
  let mut v31: u64; // d0 | stack - 0x13e0 | stack - 0x1620 | stack - 0x1f0 | stack - 0x430 | stack - 0x450 | stack - 0x690
  let mut v32: u64; // q0 | stack - 0x13d8 | stack - 0x1618 | stack - 0x1e8 | stack - 0x428 | stack - 0x448 | stack - 0x688
  let mut v33: u64; // d1 | stack - 0x13d0 | stack - 0x1610 | stack - 0x1e0 | stack - 0x420 | stack - 0x440 | stack - 0x680
  let mut v34: u64; // q1 | stack - 0x13c8 | stack - 0x1608 | stack - 0x1d8 | stack - 0x418 | stack - 0x438 | stack - 0x678
  let mut v35: u64; // d0 | d1 | stack - 0x1400 | stack - 0x1600 | stack - 0x210 | stack - 0x410 | stack - 0x470 | stack - 0x670
  let mut v36: u64; // q0 | q1 | stack - 0x13f8 | stack - 0x15f8 | stack - 0x208 | stack - 0x408 | stack - 0x468 | stack - 0x668
  let mut v37: u64; // d0 | d1 | stack - 0x13f0 | stack - 0x15f0 | stack - 0x200 | stack - 0x400 | stack - 0x460 | stack - 0x660
  let mut v38: u64; // q0 | q1 | stack - 0x13e8 | stack - 0x15e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x458 | stack - 0x658
  let mut v39: u64; // d0 | d1 | stack - 0x1420 | stack - 0x15e0 | stack - 0x230 | stack - 0x3f0 | stack - 0x490 | stack - 0x650
  let mut v40: u64; // q0 | q1 | stack - 0x1418 | stack - 0x15d8 | stack - 0x228 | stack - 0x3e8 | stack - 0x488 | stack - 0x648
  let mut v41: u64; // d0 | d1 | stack - 0x1410 | stack - 0x15d0 | stack - 0x220 | stack - 0x3e0 | stack - 0x480 | stack - 0x640
  let mut v42: u64; // q0 | q1 | stack - 0x1408 | stack - 0x15c8 | stack - 0x218 | stack - 0x3d8 | stack - 0x478 | stack - 0x638
  let mut v43: u64; // d0 | d1 | stack - 0x1440 | stack - 0x15c0 | stack - 0x250 | stack - 0x3d0 | stack - 0x4b0 | stack - 0x630
  let mut v44: u64; // q0 | q1 | stack - 0x1438 | stack - 0x15b8 | stack - 0x248 | stack - 0x3c8 | stack - 0x4a8 | stack - 0x628
  let mut v45: u64; // d0 | d1 | stack - 0x1430 | stack - 0x15b0 | stack - 0x240 | stack - 0x3c0 | stack - 0x4a0 | stack - 0x620
  let mut v46: u64; // q0 | q1 | stack - 0x1428 | stack - 0x15a8 | stack - 0x238 | stack - 0x3b8 | stack - 0x498 | stack - 0x618
  let mut v47: u64; // d0 | d1 | stack - 0x1460 | stack - 0x15a0 | stack - 0x270 | stack - 0x3b0 | stack - 0x4d0 | stack - 0x610
  let mut v48: u64; // q0 | q1 | stack - 0x1458 | stack - 0x1598 | stack - 0x268 | stack - 0x3a8 | stack - 0x4c8 | stack - 0x608
  let mut v49: u64; // d0 | d1 | stack - 0x1450 | stack - 0x1590 | stack - 0x260 | stack - 0x3a0 | stack - 0x4c0 | stack - 0x600
  let mut v50: u64; // q0 | q1 | stack - 0x1448 | stack - 0x1588 | stack - 0x258 | stack - 0x398 | stack - 0x4b8 | stack - 0x5f8
  let mut v51: u64; // d0 | d1 | stack - 0x1480 | stack - 0x1580 | stack - 0x290 | stack - 0x390 | stack - 0x4f0 | stack - 0x5f0
  let mut v52: u64; // q0 | q1 | stack - 0x1478 | stack - 0x1578 | stack - 0x288 | stack - 0x388 | stack - 0x4e8 | stack - 0x5e8
  let mut v53: u64; // d0 | d1 | stack - 0x1470 | stack - 0x1570 | stack - 0x280 | stack - 0x380 | stack - 0x4e0 | stack - 0x5e0
  let mut v54: u64; // q0 | q1 | stack - 0x1468 | stack - 0x1568 | stack - 0x278 | stack - 0x378 | stack - 0x4d8 | stack - 0x5d8
  let mut v55: u64; // d0 | stack - 0x14a0 | stack - 0x1560 | stack - 0x2b0 | stack - 0x370 | stack - 0x510 | stack - 0x5d0
  let mut v56: u64; // q0 | stack - 0x1498 | stack - 0x1558 | stack - 0x2a8 | stack - 0x368 | stack - 0x508 | stack - 0x5c8
  let mut v57: u64; // d1 | stack - 0x1490 | stack - 0x1550 | stack - 0x2a0 | stack - 0x360 | stack - 0x500 | stack - 0x5c0
  let mut v58: u64; // q1 | stack - 0x1488 | stack - 0x1548 | stack - 0x298 | stack - 0x358 | stack - 0x4f8 | stack - 0x5b8
  let mut v59: u64; // d0 | stack - 0x14c0 | stack - 0x1540 | stack - 0x2d0 | stack - 0x350 | stack - 0x530 | stack - 0x5b0
  let mut v60: u64; // q0 | stack - 0x14b8 | stack - 0x1538 | stack - 0x2c8 | stack - 0x348 | stack - 0x528 | stack - 0x5a8
  let mut v61: u64; // d1 | stack - 0x14b0 | stack - 0x1530 | stack - 0x2c0 | stack - 0x340 | stack - 0x520 | stack - 0x5a0
  let mut v62: u64; // q1 | stack - 0x14a8 | stack - 0x1528 | stack - 0x2b8 | stack - 0x338 | stack - 0x518 | stack - 0x598
  let mut v63: u64; // d0 | stack - 0x14e0 | stack - 0x1520 | stack - 0x2f0 | stack - 0x330 | stack - 0x550 | stack - 0x590
  let mut v64: u64; // q0 | stack - 0x14d8 | stack - 0x1518 | stack - 0x2e8 | stack - 0x328 | stack - 0x548 | stack - 0x588
  let mut v65: u64; // d1 | stack - 0x14d0 | stack - 0x1510 | stack - 0x2e0 | stack - 0x320 | stack - 0x540 | stack - 0x580
  let mut v66: u64; // q1 | stack - 0x14c8 | stack - 0x1508 | stack - 0x2d8 | stack - 0x318 | stack - 0x538 | stack - 0x578
  let mut v67: u64; // d0 | stack - 0x14e0 | stack - 0x1520 | stack - 0x2f0 | stack - 0x330 | stack - 0x550 | stack - 0x590
  let mut v68: u64; // q0 | stack - 0x14d8 | stack - 0x1518 | stack - 0x2e8 | stack - 0x328 | stack - 0x548 | stack - 0x588
  let mut v69: u64; // d1 | stack - 0x14d0 | stack - 0x1510 | stack - 0x2e0 | stack - 0x320 | stack - 0x540 | stack - 0x580
  let mut v70: u64; // q1 | stack - 0x14c8 | stack - 0x1508 | stack - 0x2d8 | stack - 0x318 | stack - 0x538 | stack - 0x578
  let mut v71: u64; // d0 | stack - 0x14c0 | stack - 0x1540 | stack - 0x2d0 | stack - 0x350 | stack - 0x530 | stack - 0x5b0
  let mut v72: u64; // q0 | stack - 0x14b8 | stack - 0x1538 | stack - 0x2c8 | stack - 0x348 | stack - 0x528 | stack - 0x5a8
  let mut v73: u64; // d1 | stack - 0x14b0 | stack - 0x1530 | stack - 0x2c0 | stack - 0x340 | stack - 0x520 | stack - 0x5a0
  let mut v74: u64; // q1 | stack - 0x14a8 | stack - 0x1528 | stack - 0x2b8 | stack - 0x338 | stack - 0x518 | stack - 0x598
  let mut v75: u64; // d0 | stack - 0x14a0 | stack - 0x1560 | stack - 0x2b0 | stack - 0x370 | stack - 0x510 | stack - 0x5d0
  let mut v76: u64; // q0 | stack - 0x1498 | stack - 0x1558 | stack - 0x2a8 | stack - 0x368 | stack - 0x508 | stack - 0x5c8
  let mut v77: u64; // d1 | stack - 0x1490 | stack - 0x1550 | stack - 0x2a0 | stack - 0x360 | stack - 0x500 | stack - 0x5c0
  let mut v78: u64; // q1 | stack - 0x1488 | stack - 0x1548 | stack - 0x298 | stack - 0x358 | stack - 0x4f8 | stack - 0x5b8
  let mut v79: u64; // d0 | d1 | stack - 0x1480 | stack - 0x1580 | stack - 0x290 | stack - 0x390 | stack - 0x4f0 | stack - 0x5f0
  let mut v80: u64; // q0 | q1 | stack - 0x1478 | stack - 0x1578 | stack - 0x288 | stack - 0x388 | stack - 0x4e8 | stack - 0x5e8
  let mut v81: u64; // d0 | d1 | stack - 0x1470 | stack - 0x1570 | stack - 0x280 | stack - 0x380 | stack - 0x4e0 | stack - 0x5e0
  let mut v82: u64; // q0 | q1 | stack - 0x1468 | stack - 0x1568 | stack - 0x278 | stack - 0x378 | stack - 0x4d8 | stack - 0x5d8
  let mut v83: u64; // d0 | d1 | stack - 0x1460 | stack - 0x15a0 | stack - 0x270 | stack - 0x3b0 | stack - 0x4d0 | stack - 0x610
  let mut v84: u64; // q0 | q1 | stack - 0x1458 | stack - 0x1598 | stack - 0x268 | stack - 0x3a8 | stack - 0x4c8 | stack - 0x608
  let mut v85: u64; // d0 | d1 | stack - 0x1450 | stack - 0x1590 | stack - 0x260 | stack - 0x3a0 | stack - 0x4c0 | stack - 0x600
  let mut v86: u64; // q0 | q1 | stack - 0x1448 | stack - 0x1588 | stack - 0x258 | stack - 0x398 | stack - 0x4b8 | stack - 0x5f8
  let mut v87: u64; // d0 | d1 | stack - 0x1440 | stack - 0x15c0 | stack - 0x250 | stack - 0x3d0 | stack - 0x4b0 | stack - 0x630
  let mut v88: u64; // q0 | q1 | stack - 0x1438 | stack - 0x15b8 | stack - 0x248 | stack - 0x3c8 | stack - 0x4a8 | stack - 0x628
  let mut v89: u64; // d0 | d1 | stack - 0x1430 | stack - 0x15b0 | stack - 0x240 | stack - 0x3c0 | stack - 0x4a0 | stack - 0x620
  let mut v90: u64; // q0 | q1 | stack - 0x1428 | stack - 0x15a8 | stack - 0x238 | stack - 0x3b8 | stack - 0x498 | stack - 0x618
  let mut v91: u64; // d0 | d1 | stack - 0x1420 | stack - 0x15e0 | stack - 0x230 | stack - 0x3f0 | stack - 0x490 | stack - 0x650
  let mut v92: u64; // q0 | q1 | stack - 0x1418 | stack - 0x15d8 | stack - 0x228 | stack - 0x3e8 | stack - 0x488 | stack - 0x648
  let mut v93: u64; // d0 | d1 | stack - 0x1410 | stack - 0x15d0 | stack - 0x220 | stack - 0x3e0 | stack - 0x480 | stack - 0x640
  let mut v94: u64; // q0 | q1 | stack - 0x1408 | stack - 0x15c8 | stack - 0x218 | stack - 0x3d8 | stack - 0x478 | stack - 0x638
  let mut v95: u64; // d0 | d1 | stack - 0x1400 | stack - 0x1600 | stack - 0x210 | stack - 0x410 | stack - 0x470 | stack - 0x670
  let mut v96: u64; // q0 | q1 | stack - 0x13f8 | stack - 0x15f8 | stack - 0x208 | stack - 0x408 | stack - 0x468 | stack - 0x668
  let mut v97: u64; // d0 | d1 | stack - 0x13f0 | stack - 0x15f0 | stack - 0x200 | stack - 0x400 | stack - 0x460 | stack - 0x660
  let mut v98: u64; // q0 | q1 | stack - 0x13e8 | stack - 0x15e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x458 | stack - 0x658
  let mut v99: u64; // d0 | stack - 0x13e0 | stack - 0x1620 | stack - 0x1f0 | stack - 0x430 | stack - 0x450 | stack - 0x690
  let mut v100: u64; // q0 | stack - 0x13d8 | stack - 0x1618 | stack - 0x1e8 | stack - 0x428 | stack - 0x448 | stack - 0x688
  let mut v101: u64; // d1 | stack - 0x13d0 | stack - 0x1610 | stack - 0x1e0 | stack - 0x420 | stack - 0x440 | stack - 0x680
  let mut v102: u64; // q1 | stack - 0x13c8 | stack - 0x1608 | stack - 0x1d8 | stack - 0x418 | stack - 0x438 | stack - 0x678
  let mut v103: [u8; 16]; // stack - 0x1d0
  let mut v104: [u8; 16]; // stack - 0x1c0
  let mut v105: [u8; 960]; // stack - 0x2420
  let mut v106: [u8; 408]; // stack - 0x2870
  let mut v107: [i64; 3]; // stack - 0x26d0 | x9
  let mut v108: [u8; 8]; // stack - 0x26d8
  let mut v109: *mut [u8; 16]; // d0 | d1 | stack - 0x11d0 | stack - 0x17b0 | stack - 0x1910 | stack - 0x1d30 | stack - 0x1ee0 | stack - 0x28b8 | stack - 0x28f0 | stack - 0x2910 | stack - 0xab0 | stack - 0xcd0 | stack - 0xeb0 | x0 | x1 | x10 | x20 | x26 | x4 | x9
  let mut v110: [u8; 16]; // q0 | stack - 0x1d27 | stack - 0x1ee0
  let mut v111: *mut [u8; 16]; // d0 | d1 | stack - 0x13b0 | stack - 0x1900 | stack - 0x1d20 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xd10
  let mut v112: u8; // stack - 0x1cf0
  let mut v113: [*mut [u8; 16]; 2]; // d0 | d1 | q0 | stack - 0x13c0 | stack - 0x17d0 | stack - 0x1db0 | stack - 0x1ee0 | stack - 0x90 | stack - 0xd18 | stack - 0xd20 | stack - 0xed0 | x0 | x22
  let mut v114: [u8; 16]; // d0 | q0 | stack - 0x1d30 | stack - 0x1da8 | stack - 0x1db0 | stack - 0xa8 | stack - 0xb0 | stack - 0xee8 | stack - 0xef0
  let mut v115: *mut [u8; 16]; // d0 | d1 | stack - 0x11f0 | stack - 0x17b0 | stack - 0x1d10 | stack - 0x1d30 | stack - 0x28c8 | stack - 0xad0 | stack - 0xcd0 | stack - 0xeb0 | x0 | x23 | x8
  let mut v116: [u8; 16]; // d0 | q0 | ram 0x1098b65d0 | stack - 0x1fd0 | stack - 0x28a0
  let mut v117: [u8; 16]; // q0 | ram 0x1098b65d0 | stack - 0x1f20 | stack - 0x28a0 | x9
  let mut v118: [u8; 16]; // q0 | ram 0x1098b65d0 | stack - 0x1f00 | stack - 0x28a0 | x21 | x25
  let mut v119: u32; // stack - 0x1d18 | stack - 0x1ec8 | w8
  let mut v120: i64; // tmp_ldxn | x11 | x8
  let mut v121: *mut [u8; 16]; // d0 | d1 | stack - 0x13c0 | stack - 0x1db0 | stack - 0x1ee0 | stack - 0xd20 | tmp_ldxn | x9
  let mut v122: i32; // w0
  let mut v123: *mut u64; // stack - 0x2880 | x0 | x25 | x8
  let mut v124: *mut u64; // stack - 0x1f30 | x0 | x19 | x27
  let mut v125: *mut [u8; 16]; // d0 | d1 | stack - 0x13b0 | stack - 0x1900 | stack - 0x1d20 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xd10 | x0 | x10 | x13 | x23 | x28 | x8
  let mut v126: *mut u64; // x0 | x8
  let mut v127: *mut [u8; 16]; // d0 | d1 | stack - 0x13b0 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xd10 | x0 | x20
  let mut v128: i64; // d0 | q0 | q1 | stack - 0x17a8 | stack - 0x1d18 | stack - 0x1d28 | stack - 0x1ee8 | stack - 0x28b8 | stack - 0x28e8 | stack - 0xcc8 | stack - 0xea8 | tmp_ldxn | x0 | x1 | x10 | x13 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v129: u64; // stack - 0x1380 | stack - 0x1d70 | stack - 0x1ea0 | stack - 0xce0 | x8
  let mut v130: *mut [u8; 16]; // stack - 0x1d20 | stack - 0x1d30 | stack - 0x28b8 | x26 | x8 | x9
  let mut v131: u64; // x8 | x9
  let mut v132: u64; // x9
  let mut v133: u64; // stack - 0x1770 | stack - 0x1cf0 | stack - 0xc90 | stack - 0xe70 | x8 | x9
  let mut v134: u64; // stack - 0x28c8 | x8 | x9
  let mut v135: *mut i64; // x19
  let mut v136: i64; // d0 | q0 | q1 | stack - 0x17a8 | stack - 0x1d08 | stack - 0x1d28 | stack - 0x28b8 | stack - 0xcc8 | stack - 0xea8 | tmp_ldxn | x10 | x13 | x21 | x24 | x26 | x9
  let mut v137: *mut u64; // x21
  let mut v138: *mut i64; // x22 | x25
  let mut v139: u64; // q0 | q1 | q3 | stack - 0x1388 | stack - 0x18d8 | stack - 0x1cef | stack - 0x1cf8 | stack - 0x1d78 | stack - 0x1ea8 | stack - 0xce8 | x22
  let mut v140: u64; // x23
  let mut v141: *mut i64; // stack - 0x1d10 | stack - 0x1d28 | x25 | x27 | x8
  let mut v142: u64; // x26
  let mut v143: *mut i64; // x27
  let mut v144: *mut [u8; 16]; // x0 | x28
  let mut v145: [u8; 16]; // d0 | q0 | q2 | ram 0x1098b65d0 | stack - 0x1e91 | stack - 0x28a0
  let mut v146: u64; // d0 | d1 | d3 | stack - 0x1390 | stack - 0x18e0 | stack - 0x1cf7 | stack - 0x1d00 | stack - 0x1d80 | stack - 0x1eb0 | stack - 0x1ef8 | stack - 0xcf0 | x21
  let mut v147: u64; // d0 | d2 | stack - 0x13a0 | stack - 0x1d90 | stack - 0x1ec0 | stack - 0xd00
  let mut v148: u64; // d0 | stack - 0x1640 | stack - 0x1d0 | stack - 0x6b0 | stack - 0xd40
  let mut v149: u64; // d0 | stack - 0x1660 | stack - 0x1b0 | stack - 0x6d0 | stack - 0xd60
  let mut v150: u64; // d0 | stack - 0x1680 | stack - 0x190 | stack - 0x6f0 | stack - 0xd80
  let mut v151: u64; // d0 | stack - 0x16a0 | stack - 0x170 | stack - 0x710 | stack - 0xda0
  let mut v152: u64; // d0 | stack - 0x150 | stack - 0x16c0 | stack - 0x730 | stack - 0xdc0
  let mut v153: u64; // d0 | stack - 0x130 | stack - 0x16e0 | stack - 0x750 | stack - 0xde0
  let mut v154: u64; // d0 | stack - 0x110 | stack - 0x1700 | stack - 0x770 | stack - 0xe00
  let mut v155: u64; // d0 | stack - 0x1720 | stack - 0x790 | stack - 0xe20 | stack - 0xf0
  let mut v156: u64; // d0 | stack - 0x1740 | stack - 0x7b0 | stack - 0xd0 | stack - 0xe40
  let mut v157: u64; // d0 | d2 | stack - 0x1790 | stack - 0x1d10 | stack - 0xcb0 | stack - 0xe90
  let mut v158: *mut [u8; 16]; // d0 | d1 | stack - 0x17a0 | stack - 0x1d20 | stack - 0xcc0 | stack - 0xea0
  let mut v159: *mut [u8; 16]; // d0 | stack - 0x17d0 | stack - 0x90 | stack - 0xd20 | stack - 0xed0
  let mut v160: u64; // d0 | stack - 0x18f0 | stack - 0x1d10 | stack - 0x1ec0
  let mut v161: *mut [u8; 16]; // d0 | d1 | stack - 0x17b0 | stack - 0x1910 | stack - 0x1d30 | stack - 0x1ee0 | stack - 0xcd0 | stack - 0xeb0
  let mut v162: u64; // d0 | stack - 0x1110 | stack - 0x1a70 | stack - 0x9f0
  let mut v163: u64; // d0 | stack - 0x1130 | stack - 0x1a90 | stack - 0xa10
  let mut v164: u64; // d0 | stack - 0x1150 | stack - 0x1ab0 | stack - 0xa30
  let mut v165: u64; // d0 | stack - 0x1170 | stack - 0x1ad0 | stack - 0xa50
  let mut v166: u64; // d0 | stack - 0x1190 | stack - 0x1af0 | stack - 0xa70
  let mut v167: u64; // d0 | stack - 0x11b0 | stack - 0x1b10 | stack - 0xa90
  let mut v168: [u8; 16]; // q0 | q3 | stack - 0x1d00 | stack - 0x1ec0
  let mut v169: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0xeb0
  let mut v170: [u8; 16]; // q0 | stack - 0x28e0
  let mut v171: u64; // q0 | q2 | stack - 0x1398 | stack - 0x1d88 | stack - 0x1eb8 | stack - 0xcf8
  let mut v172: u64; // q0 | q1 | stack - 0x13a8 | stack - 0x1d98 | stack - 0x1ec8 | stack - 0xd08
  let mut v173: u64; // q0 | stack - 0x1638 | stack - 0x1c8 | stack - 0x6a8 | stack - 0xd38
  let mut v174: u64; // q0 | stack - 0x1658 | stack - 0x1a8 | stack - 0x6c8 | stack - 0xd58
  let mut v175: u64; // q0 | stack - 0x1678 | stack - 0x188 | stack - 0x6e8 | stack - 0xd78
  let mut v176: u64; // q0 | stack - 0x168 | stack - 0x1698 | stack - 0x708 | stack - 0xd98
  let mut v177: u64; // q0 | stack - 0x148 | stack - 0x16b8 | stack - 0x728 | stack - 0xdb8
  let mut v178: u64; // q0 | stack - 0x128 | stack - 0x16d8 | stack - 0x748 | stack - 0xdd8
  let mut v179: u64; // q0 | stack - 0x108 | stack - 0x16f8 | stack - 0x768 | stack - 0xdf8
  let mut v180: u64; // q0 | stack - 0x1718 | stack - 0x788 | stack - 0xe18 | stack - 0xe8
  let mut v181: u64; // q0 | stack - 0x1738 | stack - 0x7a8 | stack - 0xc8 | stack - 0xe38
  let mut v182: u64; // q0 | q2 | stack - 0x1788 | stack - 0x1d08 | stack - 0xca8 | stack - 0xe88
  let mut v183: u64; // q0 | stack - 0x17c8 | stack - 0x88 | stack - 0xd18 | stack - 0xec8
  let mut v184: u64; // q0 | stack - 0x18e8 | stack - 0x1d08 | stack - 0x1eb8
  let mut v185: u64; // q0 | q2 | stack - 0x1ce8 | stack - 0x1e98
  let mut v186: u64; // q0 | stack - 0x1908 | stack - 0x1d28 | stack - 0x1ed8
  let mut v187: u64; // q0 | stack - 0x1108 | stack - 0x1a68 | stack - 0x9e8
  let mut v188: u64; // q0 | stack - 0x1128 | stack - 0x1a88 | stack - 0xa08
  let mut v189: u64; // q0 | stack - 0x1148 | stack - 0x1aa8 | stack - 0xa28
  let mut v190: u64; // q0 | stack - 0x1168 | stack - 0x1ac8 | stack - 0xa48
  let mut v191: u64; // q0 | stack - 0x1188 | stack - 0x1ae8 | stack - 0xa68
  let mut v192: u64; // q0 | stack - 0x11a8 | stack - 0x1b08 | stack - 0xa88
  let mut v193: u64; // d0 | d1 | d2 | q0 | q1 | stack - 0x1380 | stack - 0x1cdf | stack - 0x1ce7 | stack - 0x1cf0 | stack - 0x1d70 | stack - 0x1e98 | stack - 0x1ea0 | stack - 0x1ec8 | stack - 0xce0 | x8
  let mut v194: u64; // d1 | d3 | stack - 0x1390 | stack - 0x1d80 | stack - 0x1eb0 | stack - 0xcf0
  let mut v195: u64; // d1 | stack - 0x1630 | stack - 0x1c0 | stack - 0x6a0 | stack - 0xd30
  let mut v196: u64; // d1 | stack - 0x1650 | stack - 0x1a0 | stack - 0x6c0 | stack - 0xd50
  let mut v197: u64; // d1 | stack - 0x1670 | stack - 0x180 | stack - 0x6e0 | stack - 0xd70
  let mut v198: u64; // d1 | stack - 0x160 | stack - 0x1690 | stack - 0x700 | stack - 0xd90
  let mut v199: u64; // d1 | stack - 0x140 | stack - 0x16b0 | stack - 0x720 | stack - 0xdb0
  let mut v200: u64; // d1 | stack - 0x120 | stack - 0x16d0 | stack - 0x740 | stack - 0xdd0
  let mut v201: u64; // d1 | stack - 0x100 | stack - 0x16f0 | stack - 0x760 | stack - 0xdf0
  let mut v202: u64; // d1 | stack - 0x1710 | stack - 0x780 | stack - 0xe0 | stack - 0xe10
  let mut v203: u64; // d1 | stack - 0x1730 | stack - 0x7a0 | stack - 0xc0 | stack - 0xe30
  let mut v204: *mut [u8; 16]; // d1 | stack - 0x1750 | stack - 0x7c0 | stack - 0xe50 | stack - 0xea0
  let mut v205: u64; // d1 | d3 | stack - 0x1780 | stack - 0x1d00 | stack - 0xca0 | stack - 0xe80
  let mut v206: *mut [u8; 16]; // d0 | d1 | stack - 0x17b0 | stack - 0x1d30 | stack - 0xcd0 | stack - 0xeb0
  let mut v207: *mut [u8; 16]; // d1 | stack - 0x17c0 | stack - 0x80 | stack - 0xd10 | stack - 0xec0
  let mut v208: *mut [u8; 16]; // d1 | stack - 0x17e0 | stack - 0x1da0 | stack - 0xa0 | stack - 0xee0
  let mut v209: u64; // d1 | d3 | stack - 0x1ce0 | stack - 0x1e90
  let mut v210: u64; // d1 | stack - 0x1120 | stack - 0x1a80 | stack - 0xa00
  let mut v211: u64; // d1 | stack - 0x1140 | stack - 0x1aa0 | stack - 0xa20
  let mut v212: u64; // d1 | stack - 0x1160 | stack - 0x1ac0 | stack - 0xa40
  let mut v213: u64; // d1 | stack - 0x1180 | stack - 0x1ae0 | stack - 0xa60
  let mut v214: u64; // d1 | stack - 0x11a0 | stack - 0x1b00 | stack - 0xa80
  let mut v215: u64; // d0 | q0 | q1 | stack - 0x13a8 | stack - 0x13e0 | stack - 0x17d8 | stack - 0x1d98 | stack - 0x1ec8 | stack - 0x1f0 | stack - 0x430 | stack - 0x450 | stack - 0x98 | stack - 0xd08 | stack - 0xed8
  let mut v216: u64; // q1 | q3 | stack - 0x1388 | stack - 0x1d78 | stack - 0x1ea8 | stack - 0xce8
  let mut v217: u64; // q0 | q1 | stack - 0x13b8 | stack - 0x1da8 | stack - 0x1ed8 | stack - 0xd18
  let mut v218: u64; // q1 | stack - 0x1628 | stack - 0x1b8 | stack - 0x698 | stack - 0xd28
  let mut v219: u64; // q1 | stack - 0x1648 | stack - 0x198 | stack - 0x6b8 | stack - 0xd48
  let mut v220: u64; // q1 | stack - 0x1668 | stack - 0x178 | stack - 0x6d8 | stack - 0xd68
  let mut v221: u64; // q1 | stack - 0x158 | stack - 0x1688 | stack - 0x6f8 | stack - 0xd88
  let mut v222: u64; // q1 | stack - 0x138 | stack - 0x16a8 | stack - 0x718 | stack - 0xda8
  let mut v223: u64; // q1 | stack - 0x118 | stack - 0x16c8 | stack - 0x738 | stack - 0xdc8
  let mut v224: u64; // q1 | stack - 0x16e8 | stack - 0x758 | stack - 0xde8 | stack - 0xf8
  let mut v225: u64; // q1 | stack - 0x1708 | stack - 0x778 | stack - 0xd8 | stack - 0xe08
  let mut v226: u64; // q1 | stack - 0x1728 | stack - 0x798 | stack - 0xb8 | stack - 0xe28
  let mut v227: u64; // q1 | stack - 0x1748 | stack - 0x7b8 | stack - 0xe48 | stack - 0xe98
  let mut v228: u64; // q1 | q3 | stack - 0x1778 | stack - 0x1cf8 | stack - 0xc98 | stack - 0xe78
  let mut v229: u64; // q1 | stack - 0x17b8 | stack - 0x78 | stack - 0xd08 | stack - 0xeb8
  let mut v230: u64; // q1 | stack - 0x17d8 | stack - 0x1d98 | stack - 0x98 | stack - 0xed8
  let mut v231: u64; // q1 | q3 | stack - 0x1cd8 | stack - 0x1e88
  let mut v232: u64; // q1 | stack - 0x18f8 | stack - 0x1d18 | stack - 0x1ec8
  let mut v233: u64; // q1 | stack - 0x1118 | stack - 0x1a78 | stack - 0x9f8
  let mut v234: u64; // q1 | stack - 0x1138 | stack - 0x1a98 | stack - 0xa18
  let mut v235: u64; // q1 | stack - 0x1158 | stack - 0x1ab8 | stack - 0xa38
  let mut v236: u64; // q1 | stack - 0x1178 | stack - 0x1ad8 | stack - 0xa58
  let mut v237: u64; // q1 | stack - 0x1198 | stack - 0x1af8 | stack - 0xa78
  let mut v238: [u8; 16]; // q0 | q1 | ram 0x1098acb00 | stack - 0x1d30 | x1:x0
  let mut v239: [u8; 16]; // x1:x0
  let mut v240: [u8; 16]; // x1:x0
  let mut v241: u64; // d0 | stack - 0x28e0
  let mut v242: u64; // q0 | stack - 0x28d8
  let mut v243: *mut [u8; 16]; // stack - 0x1d10 | stack - 0x28c8 | x0 | x23
  let mut v244: i64; // stack - 0x1d08 | stack - 0x28b8 | x24 | x26
  let mut v245: u64; // d1 | stack - 0x28b0
  let mut v246: u64; // q1 | stack - 0x28a8
  let mut v247: *mut i64; // stack - 0x1d28 | stack - 0x26b8 | x8
  let mut v248: u64; // stack - 0x2060
  let mut v249: [u8; 16]; // d1 | q1 | ram 0x1098b65e0 | stack - 0x1fc0 | stack - 0x28b0
  let mut v250: [u8; 16]; // d1 | q0 | q1 | ram 0x1098b65d0 | stack - 0x1fb0 | stack - 0x28a0
  let mut v251: [u8; 16]; // d0 | q0 | q1 | ram 0x1098b65e0 | stack - 0x1fa0 | stack - 0x28b0
  let mut v252: [u8; 16]; // d0 | q0 | ram 0x1098b65d0 | stack - 0x1f90 | stack - 0x28a0
  let mut v253: [u8; 16]; // d1 | q1 | ram 0x1098b65e0 | stack - 0x1f80 | stack - 0x28b0
  let mut v254: [u8; 16]; // d1 | q0 | q1 | ram 0x1098b65d0 | stack - 0x1f70 | stack - 0x28a0
  let mut v255: [u8; 16]; // d0 | q0 | q1 | ram 0x1098b65e0 | stack - 0x1f60 | stack - 0x28b0
  let mut v256: [u8; 16]; // d0 | q0 | ram 0x1098b65d0 | stack - 0x1f50 | stack - 0x28a0
  let mut v257: [u8; 16]; // d1 | q1 | ram 0x1098b65e0 | stack - 0x1f40 | stack - 0x28b0
  let mut v258: *mut u64; // d0 | stack - 0x1f30 | x0 | x19 | x8
  let mut v259: u64; // q0 | stack - 0x1f28
  let mut v260: [u8; 16]; // q1 | ram 0x1098b65e0 | stack - 0x1f10 | stack - 0x28b0
  let mut v261: [u8; 16]; // q1 | ram 0x1098b65e0 | stack - 0x1ef0 | stack - 0x28b0 | x26
  let mut v262: u32; // stack - 0x1d14 | stack - 0x1ec4
  let mut v263: [u8; 16]; // q3 | stack - 0x1ec0
  let mut v264: u64; // d0 | d1 | d3 | stack - 0x1390 | stack - 0x18e0 | stack - 0x1cf7 | stack - 0x1d00 | stack - 0x1d80 | stack - 0x1eb0 | stack - 0xcf0
  let mut v265: u64; // q0 | q1 | q3 | stack - 0x1388 | stack - 0x18d8 | stack - 0x1cef | stack - 0x1cf8 | stack - 0x1d78 | stack - 0x1ea8 | stack - 0xce8
  let mut v266: u64; // d0 | d1 | d2 | stack - 0x1380 | stack - 0x1ce7 | stack - 0x1cf0 | stack - 0x1d70 | stack - 0x1ea0 | stack - 0xce0 | x8
  let mut v267: [u8; 7]; // stack - 0x1cdf | stack - 0x1e98
  let mut v268: u8; // stack - 0x1e91
  let mut v269: [u8; 7]; // stack - 0x1e90
  let mut v270: u8; // stack - 0x1e89
  let mut v271: [u8; 7]; // stack - 0x1e88
  let mut v272: u8; // stack - 0x1e81
  let mut v273: *mut u8; // stack - 0x1dc0 | x19
  let mut v274: *mut [u8; 16]; // d0 | d1 | stack - 0x1200 | stack - 0x13b0 | stack - 0x17e0 | stack - 0x1cf0 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xa0 | stack - 0xae0 | stack - 0xd10 | stack - 0xee0 | x8
  let mut v275: u64; // q0 | q1 | stack - 0x11f8 | stack - 0x13a8 | stack - 0x17d8 | stack - 0x1ce8 | stack - 0x1d98 | stack - 0x1ec8 | stack - 0x98 | stack - 0xad8 | stack - 0xd08 | stack - 0xed8
  let mut v276: u64; // d0 | d2 | stack - 0x13a0 | stack - 0x1ce0 | stack - 0x1d90 | stack - 0x1ec0 | stack - 0xd00
  let mut v277: u64; // q0 | q2 | stack - 0x1398 | stack - 0x1cd8 | stack - 0x1d88 | stack - 0x1eb8 | stack - 0xcf8
  let mut v278: u64; // d1 | d3 | stack - 0x1390 | stack - 0x1d80 | stack - 0x1eb0 | stack - 0xcf0
  let mut v279: u64; // q1 | q3 | stack - 0x1388 | stack - 0x1d78 | stack - 0x1ea8 | stack - 0xce8
  let mut v280: u64; // d0 | stack - 0x1380 | stack - 0x1d70 | stack - 0x1ea0 | stack - 0xce0 | x8
  let mut v281: u64; // q0 | stack - 0x1d68
  let mut v282: u64; // d1 | stack - 0x1d60
  let mut v283: u64; // q1 | stack - 0x1d58
  let mut v284: u64; // d0 | stack - 0x1d50
  let mut v285: u64; // q0 | stack - 0x1d48
  let mut v286: u64; // d1 | stack - 0x1d40
  let mut v287: u64; // q1 | stack - 0x1d38
  let mut v288: u8; // stack - 0x1d28 | w8
  let mut v289: [u8; 7]; // stack - 0x1d27
  let mut v290: *mut [u8; 16]; // d0 | d1 | stack - 0x11c0 | stack - 0x17a0 | stack - 0x1900 | stack - 0x1d20 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xaa0 | stack - 0xcc0 | stack - 0xea0 | x10 | x8 | x9
  let mut v291: u32; // stack - 0x1d18 | stack - 0x1ec8
  let mut v292: u32; // stack - 0x1d14 | stack - 0x1ec4
  let mut v293: u8; // stack - 0x1d10
  let mut v294: [u8; 7]; // stack - 0x1d0f
  let mut v295: u8; // stack - 0x1d08
  let mut v296: [u8; 7]; // stack - 0x1d07
  let mut v297: u8; // stack - 0x1d00
  let mut v298: [u8; 7]; // stack - 0x1cff
  let mut v299: u8; // stack - 0x1cf8
  let mut v300: [u8; 7]; // stack - 0x1cf7
  let mut v301: [u8; 7]; // stack - 0x1cef
  let mut v302: u8; // stack - 0x1ce8
  let mut v303: [u8; 7]; // stack - 0x1ce7
  let mut v304: u8; // stack - 0x1ce0
  let mut v305: [u8; 7]; // stack - 0x1cdf | stack - 0x1e98
  let mut v306: u8; // stack - 0x1cd8 | stack - 0x1e91
  let mut v307: [u8; 7]; // stack - 0x1cd7 | stack - 0x1e90
  let mut v308: u64; // d1 | q0 | stack - 0x1cd0 | stack - 0x1d80 | x8
  let mut v309: u64; // q1 | stack - 0x1cc8 | stack - 0x1d78
  let mut v310: u64; // d0 | stack - 0x1cc0 | stack - 0x1d70
  let mut v311: u64; // q0 | stack - 0x1cb8 | stack - 0x1d68
  let mut v312: u64; // d1 | stack - 0x1cb0 | stack - 0x1d60
  let mut v313: u64; // q1 | stack - 0x1ca8 | stack - 0x1d58
  let mut v314: u64; // d0 | stack - 0x1ca0 | stack - 0x1d50
  let mut v315: u64; // q0 | stack - 0x1c98 | stack - 0x1d48
  let mut v316: u64; // d1 | stack - 0x1c90 | stack - 0x1d40
  let mut v317: u64; // q1 | stack - 0x1c88 | stack - 0x1d38
  let mut v318: *mut [u8; 16]; // d0 | stack - 0x1c80 | stack - 0xcd0
  let mut v319: i64; // q0 | stack - 0x1c78 | stack - 0xcc8
  let mut v320: *mut [u8; 16]; // d1 | stack - 0x1c70 | stack - 0xcc0
  let mut v321: u64; // q1 | stack - 0x1c68 | stack - 0xcb8
  let mut v322: u64; // d2 | stack - 0x1c60 | stack - 0xcb0
  let mut v323: u64; // q2 | stack - 0x1c58 | stack - 0xca8
  let mut v324: u64; // d3 | stack - 0x1c50 | stack - 0xca0
  let mut v325: u64; // q3 | stack - 0x1c48 | stack - 0xc98
  let mut v326: u64; // d0 | stack - 0x1c40 | stack - 0xc90
  let mut v327: u64; // q0 | stack - 0x1c38 | stack - 0xc88
  let mut v328: u8; // stack - 0x1c00 | stack - 0x28c0
  let mut v329: u64; // stack - 0x1bd0 | x8
  let mut v330: u64; // d0 | stack - 0x1bc0 | stack - 0x1fd0
  let mut v331: u64; // q0 | stack - 0x1bb8 | stack - 0x1fc8
  let mut v332: u64; // d1 | stack - 0x1bb0 | stack - 0x1fc0
  let mut v333: u64; // q1 | stack - 0x1ba8 | stack - 0x1fb8
  let mut v334: u64; // d1 | d2 | stack - 0x1ba0 | stack - 0x1fb0
  let mut v335: u64; // q1 | q2 | stack - 0x1b98 | stack - 0x1fa8
  let mut v336: u64; // d0 | d3 | stack - 0x1b90 | stack - 0x1fa0
  let mut v337: u64; // q0 | q3 | stack - 0x1b88 | stack - 0x1f98
  let mut v338: u64; // d0 | stack - 0x1b80 | stack - 0x1f90
  let mut v339: u64; // q0 | stack - 0x1b78 | stack - 0x1f88
  let mut v340: u64; // d1 | stack - 0x1b70 | stack - 0x1f80
  let mut v341: u64; // q1 | stack - 0x1b68 | stack - 0x1f78
  let mut v342: u64; // d1 | d2 | stack - 0x1b60 | stack - 0x1f70
  let mut v343: u64; // q1 | q2 | stack - 0x1b58 | stack - 0x1f68
  let mut v344: u64; // d0 | d4 | stack - 0x1b50 | stack - 0x1f60
  let mut v345: u64; // q0 | q4 | stack - 0x1b48 | stack - 0x1f58
  let mut v346: u64; // d0 | stack - 0x1b40 | stack - 0x1f50
  let mut v347: u64; // q0 | stack - 0x1b38 | stack - 0x1f48
  let mut v348: u64; // d1 | stack - 0x1b30 | stack - 0x1f40
  let mut v349: u64; // q1 | stack - 0x1b28 | stack - 0x1f38
  let mut v350: *mut u64; // d0 | d2 | stack - 0x1b20 | stack - 0x1f30
  let mut v351: u64; // q0 | q2 | stack - 0x1b18 | stack - 0x1f28
  let mut v352: u64; // d0 | stack - 0x11b0 | stack - 0x1b10 | stack - 0xa90
  let mut v353: u64; // q0 | stack - 0x11a8 | stack - 0x1b08 | stack - 0xa88
  let mut v354: u64; // d1 | stack - 0x11a0 | stack - 0x1b00 | stack - 0xa80
  let mut v355: u64; // q1 | stack - 0x1198 | stack - 0x1af8 | stack - 0xa78
  let mut v356: u64; // d0 | stack - 0x1190 | stack - 0x1af0 | stack - 0xa70
  let mut v357: u64; // q0 | stack - 0x1188 | stack - 0x1ae8 | stack - 0xa68
  let mut v358: u64; // d1 | stack - 0x1180 | stack - 0x1ae0 | stack - 0xa60
  let mut v359: u64; // q1 | stack - 0x1178 | stack - 0x1ad8 | stack - 0xa58
  let mut v360: u64; // d0 | stack - 0x1170 | stack - 0x1ad0 | stack - 0xa50
  let mut v361: u64; // q0 | stack - 0x1168 | stack - 0x1ac8 | stack - 0xa48
  let mut v362: u64; // d1 | stack - 0x1160 | stack - 0x1ac0 | stack - 0xa40
  let mut v363: u64; // q1 | stack - 0x1158 | stack - 0x1ab8 | stack - 0xa38
  let mut v364: u64; // d0 | stack - 0x1150 | stack - 0x1ab0 | stack - 0xa30
  let mut v365: u64; // q0 | stack - 0x1148 | stack - 0x1aa8 | stack - 0xa28
  let mut v366: u64; // d1 | stack - 0x1140 | stack - 0x1aa0 | stack - 0xa20
  let mut v367: u64; // q1 | stack - 0x1138 | stack - 0x1a98 | stack - 0xa18
  let mut v368: u64; // d0 | stack - 0x1130 | stack - 0x1a90 | stack - 0xa10
  let mut v369: u64; // q0 | stack - 0x1128 | stack - 0x1a88 | stack - 0xa08
  let mut v370: u64; // d1 | stack - 0x1120 | stack - 0x1a80 | stack - 0xa00
  let mut v371: u64; // q1 | stack - 0x1118 | stack - 0x1a78 | stack - 0x9f8
  let mut v372: u64; // d0 | stack - 0x1110 | stack - 0x1a70 | stack - 0x9f0
  let mut v373: u64; // q0 | stack - 0x1108 | stack - 0x1a68 | stack - 0x9e8
  let mut v374: u64; // d1 | stack - 0x1100 | stack - 0x1a60 | stack - 0x9e0
  let mut v375: u64; // q1 | stack - 0x10f8 | stack - 0x1a58 | stack - 0x9d8
  let mut v376: u64; // d0 | stack - 0x10f0 | stack - 0x1a50 | stack - 0x9d0
  let mut v377: u64; // q0 | stack - 0x10e8 | stack - 0x1a48 | stack - 0x9c8
  let mut v378: u64; // d1 | stack - 0x10e0 | stack - 0x1a40 | stack - 0x9c0
  let mut v379: u64; // q1 | stack - 0x10d8 | stack - 0x1a38 | stack - 0x9b8
  let mut v380: u64; // d0 | stack - 0x10d0 | stack - 0x1a30 | stack - 0x9b0
  let mut v381: u64; // q0 | stack - 0x10c8 | stack - 0x1a28 | stack - 0x9a8
  let mut v382: u64; // d1 | stack - 0x10c0 | stack - 0x1a20 | stack - 0x9a0
  let mut v383: u64; // q1 | stack - 0x10b8 | stack - 0x1a18 | stack - 0x998
  let mut v384: u64; // d0 | stack - 0x10b0 | stack - 0x1a10 | stack - 0x990
  let mut v385: u64; // q0 | stack - 0x10a8 | stack - 0x1a08 | stack - 0x988
  let mut v386: u64; // d1 | stack - 0x10a0 | stack - 0x1a00 | stack - 0x980
  let mut v387: u64; // q1 | stack - 0x1098 | stack - 0x19f8 | stack - 0x978
  let mut v388: u64; // d0 | stack - 0x1090 | stack - 0x19f0 | stack - 0x970
  let mut v389: u64; // q0 | stack - 0x1088 | stack - 0x19e8 | stack - 0x968
  let mut v390: u64; // d1 | stack - 0x1080 | stack - 0x19e0 | stack - 0x960
  let mut v391: u64; // q1 | stack - 0x1078 | stack - 0x19d8 | stack - 0x958
  let mut v392: u64; // d0 | stack - 0x1070 | stack - 0x19d0 | stack - 0x950
  let mut v393: u64; // q0 | stack - 0x1068 | stack - 0x19c8 | stack - 0x948
  let mut v394: u64; // d1 | stack - 0x1060 | stack - 0x19c0 | stack - 0x940
  let mut v395: u64; // q1 | stack - 0x1058 | stack - 0x19b8 | stack - 0x938
  let mut v396: u64; // d0 | stack - 0x1050 | stack - 0x19b0 | stack - 0x930
  let mut v397: u64; // q0 | stack - 0x1048 | stack - 0x19a8 | stack - 0x928
  let mut v398: u64; // d1 | stack - 0x1040 | stack - 0x19a0 | stack - 0x920
  let mut v399: u64; // q1 | stack - 0x1038 | stack - 0x1998 | stack - 0x918
  let mut v400: u64; // d0 | stack - 0x1030 | stack - 0x1990 | stack - 0x910
  let mut v401: u64; // q0 | stack - 0x1028 | stack - 0x1988 | stack - 0x908
  let mut v402: u64; // d1 | stack - 0x1020 | stack - 0x1980 | stack - 0x900
  let mut v403: u64; // q1 | stack - 0x1018 | stack - 0x1978 | stack - 0x8f8
  let mut v404: u64; // d0 | stack - 0x1010 | stack - 0x1970 | stack - 0x8f0
  let mut v405: u64; // q0 | stack - 0x1008 | stack - 0x1968 | stack - 0x8e8
  let mut v406: u64; // d1 | stack - 0x1000 | stack - 0x1960 | stack - 0x8e0
  let mut v407: u64; // q1 | stack - 0x1958 | stack - 0x8d8 | stack - 0xff8
  let mut v408: u64; // d0 | stack - 0x1950 | stack - 0x8d0 | stack - 0xff0
  let mut v409: u64; // q0 | stack - 0x1948 | stack - 0x8c8 | stack - 0xfe8
  let mut v410: u64; // d1 | stack - 0x1940 | stack - 0x8c0 | stack - 0xfe0
  let mut v411: u64; // q1 | stack - 0x1938 | stack - 0x8b8 | stack - 0xfd8
  let mut v412: u64; // d0 | stack - 0x1930 | stack - 0x8b0 | stack - 0xfd0
  let mut v413: u64; // q0 | stack - 0x1928 | stack - 0x8a8 | stack - 0xfc8
  let mut v414: u64; // d1 | stack - 0x1920 | stack - 0x8a0 | stack - 0xfc0
  let mut v415: u64; // q1 | stack - 0x1918 | stack - 0x898 | stack - 0xfb8
  let mut v416: *mut [u8; 16]; // d0 | stack - 0x1910 | stack - 0x1d30 | stack - 0x1ee0
  let mut v417: u64; // q0 | stack - 0x1908 | stack - 0x1d28 | stack - 0x1ed8
  let mut v418: *mut [u8; 16]; // d1 | stack - 0x1900 | stack - 0x1d20 | stack - 0x1ed0
  let mut v419: u64; // q1 | stack - 0x18f8 | stack - 0x1d18 | stack - 0x1ec8
  let mut v420: u64; // d0 | stack - 0x18f0 | stack - 0x1d10 | stack - 0x1ec0
  let mut v421: u64; // q0 | stack - 0x18e8 | stack - 0x1d08 | stack - 0x1eb8
  let mut v422: u64; // d1 | stack - 0x18e0 | stack - 0x1d00 | stack - 0x1eb0
  let mut v423: u64; // q1 | stack - 0x18d8 | stack - 0x1cf8 | stack - 0x1ea8
  let mut v424: u64; // d0 | stack - 0x18b0 | stack - 0x890 | stack - 0xfb0
  let mut v425: u64; // q0 | stack - 0x18a8 | stack - 0x888 | stack - 0xfa8
  let mut v426: u64; // d1 | stack - 0x18a0 | stack - 0x880 | stack - 0xfa0
  let mut v427: u64; // q1 | stack - 0x1898 | stack - 0x878 | stack - 0xf98
  let mut v428: u64; // d0 | stack - 0x1890 | stack - 0x870 | stack - 0xf90
  let mut v429: u64; // q0 | stack - 0x1888 | stack - 0x868 | stack - 0xf88
  let mut v430: u64; // d1 | stack - 0x1880 | stack - 0x860 | stack - 0xf80
  let mut v431: u64; // q1 | stack - 0x1878 | stack - 0x858 | stack - 0xf78
  let mut v432: u64; // d0 | stack - 0x1870 | stack - 0x850 | stack - 0xf70
  let mut v433: u64; // q0 | stack - 0x1868 | stack - 0x848 | stack - 0xf68
  let mut v434: u64; // d1 | stack - 0x1860 | stack - 0x840 | stack - 0xf60
  let mut v435: u64; // q1 | stack - 0x1858 | stack - 0x838 | stack - 0xf58
  let mut v436: u64; // d0 | d1 | stack - 0x1850 | stack - 0x830 | stack - 0xf50
  let mut v437: u64; // q0 | q1 | stack - 0x1848 | stack - 0x828 | stack - 0xf48
  let mut v438: u64; // d0 | d1 | stack - 0x1840 | stack - 0x820 | stack - 0xf40
  let mut v439: u64; // q0 | q1 | stack - 0x1838 | stack - 0x818 | stack - 0xf38
  let mut v440: u64; // d0 | d1 | stack - 0x1830 | stack - 0x810 | stack - 0xf30
  let mut v441: u64; // q0 | q1 | stack - 0x1828 | stack - 0x808 | stack - 0xf28
  let mut v442: u64; // d0 | d1 | stack - 0x1820 | stack - 0x800 | stack - 0xf20
  let mut v443: u64; // q0 | q1 | stack - 0x1818 | stack - 0x7f8 | stack - 0xf18
  let mut v444: u64; // d0 | d1 | stack - 0x1810 | stack - 0x7f0 | stack - 0xf10
  let mut v445: u64; // q0 | q1 | stack - 0x1808 | stack - 0x7e8 | stack - 0xf08
  let mut v446: u64; // d0 | d1 | stack - 0x1800 | stack - 0x7e0 | stack - 0xf00
  let mut v447: u64; // q0 | q1 | stack - 0x17f8 | stack - 0x7d8 | stack - 0xef8
  let mut v448: u64; // d0 | stack - 0x17f0 | stack - 0x1db0 | stack - 0xb0 | stack - 0xef0
  let mut v449: u64; // q0 | stack - 0x17e8 | stack - 0x1da8 | stack - 0xa8 | stack - 0xee8
  let mut v450: *mut [u8; 16]; // d1 | stack - 0x17e0 | stack - 0x1da0 | stack - 0xa0 | stack - 0xee0
  let mut v451: u64; // q1 | stack - 0x17d8 | stack - 0x1d98 | stack - 0x98 | stack - 0xed8
  let mut v452: *mut [u8; 16]; // d0 | stack - 0x17d0 | stack - 0x90 | stack - 0xd20 | stack - 0xed0
  let mut v453: u64; // q0 | stack - 0x17c8 | stack - 0x88 | stack - 0xd18 | stack - 0xec8
  let mut v454: *mut [u8; 16]; // d1 | stack - 0x17c0 | stack - 0x80 | stack - 0xd10 | stack - 0xec0
  let mut v455: u64; // q1 | stack - 0x17b8 | stack - 0x78 | stack - 0xd08 | stack - 0xeb8
  let mut v456: *mut [u8; 16]; // d0 | d1 | stack - 0x17b0 | stack - 0x1d30 | stack - 0xcd0 | stack - 0xeb0
  let mut v457: i64; // q0 | q1 | stack - 0x17a8 | stack - 0x1d28 | stack - 0xcc8 | stack - 0xea8
  let mut v458: *mut [u8; 16]; // d0 | d1 | stack - 0x17a0 | stack - 0x1d20 | stack - 0xcc0 | stack - 0xea0
  let mut v459: u64; // q0 | q1 | stack - 0x1798 | stack - 0x1d18 | stack - 0xcb8 | stack - 0xe98
  let mut v460: u64; // d0 | d2 | stack - 0x1790 | stack - 0x1d10 | stack - 0xcb0 | stack - 0xe90
  let mut v461: u64; // q0 | q2 | stack - 0x1788 | stack - 0x1d08 | stack - 0xca8 | stack - 0xe88
  let mut v462: u64; // d1 | d2 | d3 | stack - 0x1780 | stack - 0x1d00 | stack - 0xca0 | stack - 0xe80
  let mut v463: u64; // q1 | q2 | q3 | stack - 0x1778 | stack - 0x1cf8 | stack - 0xc98 | stack - 0xe78
  let mut v464: u64; // stack - 0x1770 | stack - 0x1cf0 | stack - 0xc90 | stack - 0xe70 | x8 | x9
  let mut v465: u64; // d0 | stack - 0x1760 | stack - 0x7d0 | stack - 0xe60
  let mut v466: u64; // q0 | stack - 0x1758 | stack - 0x7c8 | stack - 0xe58 | stack - 0xea8
  let mut v467: *mut [u8; 16]; // d1 | stack - 0x1750 | stack - 0x7c0 | stack - 0xe50 | stack - 0xea0
  let mut v468: u64; // q1 | stack - 0x1748 | stack - 0x7b8 | stack - 0xe48 | stack - 0xe98
  let mut v469: u64; // d0 | stack - 0x1740 | stack - 0x7b0 | stack - 0xd0 | stack - 0xe40
  let mut v470: u64; // q0 | stack - 0x1738 | stack - 0x7a8 | stack - 0xc8 | stack - 0xe38
  let mut v471: u64; // d1 | stack - 0x1730 | stack - 0x7a0 | stack - 0xc0 | stack - 0xe30
  let mut v472: u64; // q1 | stack - 0x1728 | stack - 0x798 | stack - 0xb8 | stack - 0xe28
  let mut v473: u64; // d0 | stack - 0x1720 | stack - 0x790 | stack - 0xe20 | stack - 0xf0
  let mut v474: u64; // q0 | stack - 0x1718 | stack - 0x788 | stack - 0xe18 | stack - 0xe8
  let mut v475: u64; // d1 | stack - 0x1710 | stack - 0x780 | stack - 0xe0 | stack - 0xe10
  let mut v476: u64; // q1 | stack - 0x1708 | stack - 0x778 | stack - 0xd8 | stack - 0xe08
  let mut v477: u64; // d0 | stack - 0x110 | stack - 0x1700 | stack - 0x770 | stack - 0xe00
  let mut v478: u64; // q0 | stack - 0x108 | stack - 0x16f8 | stack - 0x768 | stack - 0xdf8
  let mut v479: u64; // d1 | stack - 0x100 | stack - 0x16f0 | stack - 0x760 | stack - 0xdf0
  let mut v480: u64; // q1 | stack - 0x16e8 | stack - 0x758 | stack - 0xde8 | stack - 0xf8
  let mut v481: u64; // d0 | stack - 0x130 | stack - 0x16e0 | stack - 0x750 | stack - 0xde0
  let mut v482: u64; // q0 | stack - 0x128 | stack - 0x16d8 | stack - 0x748 | stack - 0xdd8
  let mut v483: u64; // d1 | stack - 0x120 | stack - 0x16d0 | stack - 0x740 | stack - 0xdd0
  let mut v484: u64; // q1 | stack - 0x118 | stack - 0x16c8 | stack - 0x738 | stack - 0xdc8
  let mut v485: u64; // d0 | stack - 0x150 | stack - 0x16c0 | stack - 0x730 | stack - 0xdc0
  let mut v486: u64; // q0 | stack - 0x148 | stack - 0x16b8 | stack - 0x728 | stack - 0xdb8
  let mut v487: u64; // d1 | stack - 0x140 | stack - 0x16b0 | stack - 0x720 | stack - 0xdb0
  let mut v488: u64; // q1 | stack - 0x138 | stack - 0x16a8 | stack - 0x718 | stack - 0xda8
  let mut v489: u64; // d0 | stack - 0x16a0 | stack - 0x170 | stack - 0x710 | stack - 0xda0
  let mut v490: u64; // q0 | stack - 0x168 | stack - 0x1698 | stack - 0x708 | stack - 0xd98
  let mut v491: u64; // d1 | stack - 0x160 | stack - 0x1690 | stack - 0x700 | stack - 0xd90
  let mut v492: u64; // q1 | stack - 0x158 | stack - 0x1688 | stack - 0x6f8 | stack - 0xd88
  let mut v493: u64; // d0 | stack - 0x1680 | stack - 0x190 | stack - 0x6f0 | stack - 0xd80
  let mut v494: u64; // q0 | stack - 0x1678 | stack - 0x188 | stack - 0x6e8 | stack - 0xd78
  let mut v495: u64; // d1 | stack - 0x1670 | stack - 0x180 | stack - 0x6e0 | stack - 0xd70
  let mut v496: u64; // q1 | stack - 0x1668 | stack - 0x178 | stack - 0x6d8 | stack - 0xd68
  let mut v497: u64; // d0 | stack - 0x1660 | stack - 0x1b0 | stack - 0x6d0 | stack - 0xd60
  let mut v498: u64; // q0 | stack - 0x1658 | stack - 0x1a8 | stack - 0x6c8 | stack - 0xd58
  let mut v499: u64; // d1 | stack - 0x1650 | stack - 0x1a0 | stack - 0x6c0 | stack - 0xd50
  let mut v500: u64; // q1 | stack - 0x1648 | stack - 0x198 | stack - 0x6b8 | stack - 0xd48
  let mut v501: u64; // d0 | stack - 0x1640 | stack - 0x1d0 | stack - 0x6b0 | stack - 0xd40
  let mut v502: u64; // q0 | stack - 0x1638 | stack - 0x1c8 | stack - 0x6a8 | stack - 0xd38
  let mut v503: u64; // d1 | stack - 0x1630 | stack - 0x1c0 | stack - 0x6a0 | stack - 0xd30
  let mut v504: u64; // q1 | stack - 0x1628 | stack - 0x1b8 | stack - 0x698 | stack - 0xd28
  let mut v505: u64; // d0 | stack - 0x1620 | stack - 0x1f0 | stack - 0x430 | stack - 0x690
  let mut v506: u64; // q0 | stack - 0x1618 | stack - 0x1e8 | stack - 0x428 | stack - 0x688
  let mut v507: u64; // d1 | stack - 0x1610 | stack - 0x1e0 | stack - 0x420 | stack - 0x680
  let mut v508: u64; // q1 | stack - 0x1608 | stack - 0x1d8 | stack - 0x418 | stack - 0x678
  let mut v509: u64; // d0 | stack - 0x1600 | stack - 0x210 | stack - 0x410 | stack - 0x670
  let mut v510: u64; // q0 | stack - 0x15f8 | stack - 0x208 | stack - 0x408 | stack - 0x668
  let mut v511: u64; // d1 | stack - 0x15f0 | stack - 0x200 | stack - 0x400 | stack - 0x660
  let mut v512: u64; // q1 | stack - 0x15e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x658
  let mut v513: u64; // d0 | stack - 0x15e0 | stack - 0x230 | stack - 0x3f0 | stack - 0x650
  let mut v514: u64; // q0 | stack - 0x15d8 | stack - 0x228 | stack - 0x3e8 | stack - 0x648
  let mut v515: u64; // d1 | stack - 0x15d0 | stack - 0x220 | stack - 0x3e0 | stack - 0x640
  let mut v516: u64; // q1 | stack - 0x15c8 | stack - 0x218 | stack - 0x3d8 | stack - 0x638
  let mut v517: u64; // d0 | stack - 0x15c0 | stack - 0x250 | stack - 0x3d0 | stack - 0x630
  let mut v518: u64; // q0 | stack - 0x15b8 | stack - 0x248 | stack - 0x3c8 | stack - 0x628
  let mut v519: u64; // d1 | stack - 0x15b0 | stack - 0x240 | stack - 0x3c0 | stack - 0x620
  let mut v520: u64; // q1 | stack - 0x15a8 | stack - 0x238 | stack - 0x3b8 | stack - 0x618
  let mut v521: u64; // d0 | stack - 0x15a0 | stack - 0x270 | stack - 0x3b0 | stack - 0x610
  let mut v522: u64; // q0 | stack - 0x1598 | stack - 0x268 | stack - 0x3a8 | stack - 0x608
  let mut v523: u64; // d1 | stack - 0x1590 | stack - 0x260 | stack - 0x3a0 | stack - 0x600
  let mut v524: u64; // q1 | stack - 0x1588 | stack - 0x258 | stack - 0x398 | stack - 0x5f8
  let mut v525: u64; // d0 | stack - 0x1580 | stack - 0x290 | stack - 0x390 | stack - 0x5f0
  let mut v526: u64; // q0 | stack - 0x1578 | stack - 0x288 | stack - 0x388 | stack - 0x5e8
  let mut v527: u64; // d1 | stack - 0x1570 | stack - 0x280 | stack - 0x380 | stack - 0x5e0
  let mut v528: u64; // q1 | stack - 0x1568 | stack - 0x278 | stack - 0x378 | stack - 0x5d8
  let mut v529: u64; // d0 | stack - 0x1560 | stack - 0x2b0 | stack - 0x370 | stack - 0x5d0
  let mut v530: u64; // q0 | stack - 0x1558 | stack - 0x2a8 | stack - 0x368 | stack - 0x5c8
  let mut v531: u64; // d1 | stack - 0x1550 | stack - 0x2a0 | stack - 0x360 | stack - 0x5c0
  let mut v532: u64; // q1 | stack - 0x1548 | stack - 0x298 | stack - 0x358 | stack - 0x5b8
  let mut v533: u64; // d0 | stack - 0x1540 | stack - 0x2d0 | stack - 0x350 | stack - 0x5b0
  let mut v534: u64; // q0 | stack - 0x1538 | stack - 0x2c8 | stack - 0x348 | stack - 0x5a8
  let mut v535: u64; // d1 | stack - 0x1530 | stack - 0x2c0 | stack - 0x340 | stack - 0x5a0
  let mut v536: u64; // q1 | stack - 0x1528 | stack - 0x2b8 | stack - 0x338 | stack - 0x598
  let mut v537: u64; // d0 | stack - 0x1520 | stack - 0x2f0 | stack - 0x330 | stack - 0x590
  let mut v538: u64; // q0 | stack - 0x1518 | stack - 0x2e8 | stack - 0x328 | stack - 0x588
  let mut v539: u64; // d1 | stack - 0x1510 | stack - 0x2e0 | stack - 0x320 | stack - 0x580
  let mut v540: u64; // q1 | stack - 0x1508 | stack - 0x2d8 | stack - 0x318 | stack - 0x578
  let mut v541: u64; // d0 | d1 | stack - 0x1500 | stack - 0x310 | stack - 0x570
  let mut v542: u64; // q0 | q1 | stack - 0x14f8 | stack - 0x308 | stack - 0x568
  let mut v543: u64; // d0 | d1 | stack - 0x14f0 | stack - 0x300 | stack - 0x560
  let mut v544: u64; // q0 | q1 | stack - 0x14e8 | stack - 0x2f8 | stack - 0x558
  let mut v545: u64; // d0 | d1 | stack - 0x14e0 | stack - 0x2f0 | stack - 0x330 | stack - 0x550
  let mut v546: u64; // q0 | q1 | stack - 0x14d8 | stack - 0x2e8 | stack - 0x328 | stack - 0x548
  let mut v547: u64; // d0 | d1 | stack - 0x14d0 | stack - 0x2e0 | stack - 0x320 | stack - 0x540
  let mut v548: u64; // q0 | q1 | stack - 0x14c8 | stack - 0x2d8 | stack - 0x318 | stack - 0x538
  let mut v549: u64; // d0 | d1 | stack - 0x14c0 | stack - 0x2d0 | stack - 0x350 | stack - 0x530
  let mut v550: u64; // q0 | q1 | stack - 0x14b8 | stack - 0x2c8 | stack - 0x348 | stack - 0x528
  let mut v551: u64; // d0 | d1 | stack - 0x14b0 | stack - 0x2c0 | stack - 0x340 | stack - 0x520
  let mut v552: u64; // q0 | q1 | stack - 0x14a8 | stack - 0x2b8 | stack - 0x338 | stack - 0x518
  let mut v553: u64; // d0 | d1 | stack - 0x14a0 | stack - 0x2b0 | stack - 0x370 | stack - 0x510
  let mut v554: u64; // q0 | q1 | stack - 0x1498 | stack - 0x2a8 | stack - 0x368 | stack - 0x508
  let mut v555: u64; // d0 | d1 | stack - 0x1490 | stack - 0x2a0 | stack - 0x360 | stack - 0x500
  let mut v556: u64; // q0 | q1 | stack - 0x1488 | stack - 0x298 | stack - 0x358 | stack - 0x4f8
  let mut v557: u64; // d0 | d1 | stack - 0x1480 | stack - 0x290 | stack - 0x390 | stack - 0x4f0
  let mut v558: u64; // q0 | q1 | stack - 0x1478 | stack - 0x288 | stack - 0x388 | stack - 0x4e8
  let mut v559: u64; // d0 | d1 | stack - 0x1470 | stack - 0x280 | stack - 0x380 | stack - 0x4e0
  let mut v560: u64; // q0 | q1 | stack - 0x1468 | stack - 0x278 | stack - 0x378 | stack - 0x4d8
  let mut v561: u64; // d0 | d1 | stack - 0x1460 | stack - 0x270 | stack - 0x3b0 | stack - 0x4d0
  let mut v562: u64; // q0 | q1 | stack - 0x1458 | stack - 0x268 | stack - 0x3a8 | stack - 0x4c8
  let mut v563: u64; // d0 | d1 | stack - 0x1450 | stack - 0x260 | stack - 0x3a0 | stack - 0x4c0
  let mut v564: u64; // q0 | q1 | stack - 0x1448 | stack - 0x258 | stack - 0x398 | stack - 0x4b8
  let mut v565: u64; // d0 | d1 | stack - 0x1440 | stack - 0x250 | stack - 0x3d0 | stack - 0x4b0
  let mut v566: u64; // q0 | q1 | stack - 0x1438 | stack - 0x248 | stack - 0x3c8 | stack - 0x4a8
  let mut v567: u64; // d0 | d1 | stack - 0x1430 | stack - 0x240 | stack - 0x3c0 | stack - 0x4a0
  let mut v568: u64; // q0 | q1 | stack - 0x1428 | stack - 0x238 | stack - 0x3b8 | stack - 0x498
  let mut v569: u64; // d0 | d1 | stack - 0x1420 | stack - 0x230 | stack - 0x3f0 | stack - 0x490
  let mut v570: u64; // q0 | q1 | stack - 0x1418 | stack - 0x228 | stack - 0x3e8 | stack - 0x488
  let mut v571: u64; // d0 | d1 | stack - 0x1410 | stack - 0x220 | stack - 0x3e0 | stack - 0x480
  let mut v572: u64; // q0 | q1 | stack - 0x1408 | stack - 0x218 | stack - 0x3d8 | stack - 0x478
  let mut v573: u64; // d0 | d1 | stack - 0x1400 | stack - 0x210 | stack - 0x410 | stack - 0x470
  let mut v574: u64; // q0 | q1 | stack - 0x13f8 | stack - 0x208 | stack - 0x408 | stack - 0x468
  let mut v575: u64; // d0 | d1 | stack - 0x13f0 | stack - 0x200 | stack - 0x400 | stack - 0x460
  let mut v576: u64; // q0 | q1 | stack - 0x13e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x458
  let mut v577: u64; // d0 | stack - 0x13e0 | stack - 0x1f0 | stack - 0x430 | stack - 0x450
  let mut v578: u64; // q0 | stack - 0x13d8 | stack - 0x1e8 | stack - 0x428 | stack - 0x448
  let mut v579: u64; // d1 | stack - 0x13d0 | stack - 0x1e0 | stack - 0x420 | stack - 0x440
  let mut v580: u64; // q1 | stack - 0x13c8 | stack - 0x1d8 | stack - 0x418 | stack - 0x438
  let mut v581: *mut [u8; 16]; // d0 | d1 | d4 | stack - 0x13c0 | stack - 0x1db0 | stack - 0x1ee0 | stack - 0xd20
  let mut v582: u64; // q0 | q1 | q4 | stack - 0x13b8 | stack - 0x1da8 | stack - 0x1ed8 | stack - 0xd18
  let mut v583: *mut [u8; 16]; // d0 | d1 | d3 | stack - 0x13b0 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0xd10
  let mut v584: u64; // q0 | q1 | q3 | stack - 0x13a8 | stack - 0x1d98 | stack - 0x1ec8 | stack - 0xd08
  let mut v585: u64; // d0 | d1 | d2 | stack - 0x13a0 | stack - 0x1d90 | stack - 0x1ec0 | stack - 0xd00
  let mut v586: u64; // q0 | q1 | q2 | stack - 0x1398 | stack - 0x1d88 | stack - 0x1eb8 | stack - 0xcf8
  let mut v587: u64; // d1 | d2 | d3 | stack - 0x1390 | stack - 0x1d80 | stack - 0x1eb0 | stack - 0xcf0
  let mut v588: u64; // q1 | q2 | q3 | stack - 0x1388 | stack - 0x1d78 | stack - 0x1ea8 | stack - 0xce8
  let mut v589: u64; // stack - 0x1380 | stack - 0x1d70 | stack - 0x1ea0 | stack - 0xce0 | x8
  let mut v590: [u8; 16]; // q0 | stack - 0x1370 | stack - 0x1d0
  let mut v591: u64; // d1 | stack - 0x1360 | stack - 0xc40
  let mut v592: u64; // q1 | stack - 0x1358 | stack - 0xc38
  let mut v593: u64; // d0 | stack - 0x1350 | stack - 0x1b0 | stack - 0xc30
  let mut v594: u64; // q0 | stack - 0x1348 | stack - 0x1a8 | stack - 0xc28
  let mut v595: u64; // d1 | stack - 0x1340 | stack - 0x1a0 | stack - 0xc20
  let mut v596: u64; // q1 | stack - 0x1338 | stack - 0x198 | stack - 0xc18
  let mut v597: u64; // d0 | stack - 0x1330 | stack - 0x190 | stack - 0xc10
  let mut v598: u64; // q0 | stack - 0x1328 | stack - 0x188 | stack - 0xc08
  let mut v599: u64; // d1 | stack - 0x1320 | stack - 0x180 | stack - 0xc00
  let mut v600: u64; // q1 | stack - 0x1318 | stack - 0x178 | stack - 0xbf8
  let mut v601: u64; // d0 | stack - 0x1310 | stack - 0x170 | stack - 0xbf0
  let mut v602: u64; // q0 | stack - 0x1308 | stack - 0x168 | stack - 0xbe8
  let mut v603: u64; // d1 | stack - 0x1300 | stack - 0x160 | stack - 0xbe0
  let mut v604: u64; // q1 | stack - 0x12f8 | stack - 0x158 | stack - 0xbd8
  let mut v605: u64; // d0 | stack - 0x12f0 | stack - 0x150 | stack - 0xbd0
  let mut v606: u64; // q0 | stack - 0x12e8 | stack - 0x148 | stack - 0xbc8
  let mut v607: u64; // d1 | stack - 0x12e0 | stack - 0x140 | stack - 0xbc0
  let mut v608: u64; // q1 | stack - 0x12d8 | stack - 0x138 | stack - 0xbb8
  let mut v609: u64; // d0 | stack - 0x12d0 | stack - 0x130 | stack - 0xbb0
  let mut v610: u64; // q0 | stack - 0x128 | stack - 0x12c8 | stack - 0xba8
  let mut v611: u64; // d1 | stack - 0x120 | stack - 0x12c0 | stack - 0xba0
  let mut v612: u64; // q1 | stack - 0x118 | stack - 0x12b8 | stack - 0xb98
  let mut v613: u64; // d0 | stack - 0x110 | stack - 0x12b0 | stack - 0xb90
  let mut v614: u64; // q0 | stack - 0x108 | stack - 0x12a8 | stack - 0xb88
  let mut v615: u64; // d1 | stack - 0x100 | stack - 0x12a0 | stack - 0xb80
  let mut v616: u64; // q1 | stack - 0x1298 | stack - 0xb78 | stack - 0xf8
  let mut v617: u64; // d0 | stack - 0x1290 | stack - 0xb70 | stack - 0xf0
  let mut v618: u64; // q0 | stack - 0x1288 | stack - 0xb68 | stack - 0xe8
  let mut v619: u64; // d1 | stack - 0x1280 | stack - 0xb60 | stack - 0xe0
  let mut v620: u64; // q1 | stack - 0x1278 | stack - 0xb58 | stack - 0xd8
  let mut v621: u64; // d0 | stack - 0x1270 | stack - 0xb50 | stack - 0xd0
  let mut v622: u64; // q0 | stack - 0x1268 | stack - 0xb48 | stack - 0xc8
  let mut v623: u64; // d1 | stack - 0x1260 | stack - 0xb40 | stack - 0xc0
  let mut v624: u64; // q1 | stack - 0x1258 | stack - 0xb38 | stack - 0xb8
  let mut v625: u64; // d0 | stack - 0x1250 | stack - 0xb0 | stack - 0xb30
  let mut v626: u64; // q0 | stack - 0x1248 | stack - 0xa8 | stack - 0xb28
  let mut v627: *mut [u8; 16]; // d1 | stack - 0x1240 | stack - 0xa0 | stack - 0xb20
  let mut v628: u64; // q1 | stack - 0x1238 | stack - 0x98 | stack - 0xb18
  let mut v629: *mut [u8; 16]; // d0 | stack - 0x1230 | stack - 0x90 | stack - 0xb10
  let mut v630: u64; // q0 | stack - 0x1228 | stack - 0x88 | stack - 0xb08
  let mut v631: *mut [u8; 16]; // d1 | stack - 0x1220 | stack - 0x80 | stack - 0xb00
  let mut v632: u64; // q1 | stack - 0x1218 | stack - 0x78 | stack - 0xaf8
  let mut v633: u64; // d0 | stack - 0x1210 | stack - 0x1db0 | stack - 0xaf0
  let mut v634: u64; // q0 | stack - 0x1208 | stack - 0x1da8 | stack - 0xae8
  let mut v635: *mut [u8; 16]; // d1 | stack - 0x1200 | stack - 0x1da0 | stack - 0xae0
  let mut v636: u64; // q1 | stack - 0x11f8 | stack - 0x1d98 | stack - 0xad8
  let mut v637: *mut [u8; 16]; // d0 | stack - 0x11f0 | stack - 0xad0 | stack - 0xcd0
  let mut v638: i64; // q0 | stack - 0x11e8 | stack - 0xac8 | stack - 0xcc8
  let mut v639: *mut [u8; 16]; // d1 | stack - 0x11e0 | stack - 0xac0 | stack - 0xcc0
  let mut v640: u64; // q1 | stack - 0x11d8 | stack - 0xab8 | stack - 0xcb8
  let mut v641: *mut [u8; 16]; // d0 | stack - 0x11d0 | stack - 0x1d30 | stack - 0xab0
  let mut v642: u64; // q0 | stack - 0x11c8 | stack - 0x1d28 | stack - 0xaa8
  let mut v643: *mut [u8; 16]; // d1 | stack - 0x11c0 | stack - 0x1d20 | stack - 0xaa0
  let mut v644: u64; // q1 | stack - 0x11b8 | stack - 0x1d18 | stack - 0xa98
  let mut v645: u64; // d0 | stack - 0x11b0 | stack - 0x1b10 | stack - 0xa90
  let mut v646: u64; // q0 | stack - 0x11a8 | stack - 0x1b08 | stack - 0xa88
  let mut v647: u64; // d1 | stack - 0x11a0 | stack - 0x1b00 | stack - 0xa80
  let mut v648: u64; // q1 | stack - 0x1198 | stack - 0x1af8 | stack - 0xa78
  let mut v649: u64; // d0 | stack - 0x1190 | stack - 0x1af0 | stack - 0xa70
  let mut v650: u64; // q0 | stack - 0x1188 | stack - 0x1ae8 | stack - 0xa68
  let mut v651: u64; // d1 | stack - 0x1180 | stack - 0x1ae0 | stack - 0xa60
  let mut v652: u64; // q1 | stack - 0x1178 | stack - 0x1ad8 | stack - 0xa58
  let mut v653: u64; // d0 | stack - 0x1170 | stack - 0x1ad0 | stack - 0xa50
  let mut v654: u64; // q0 | stack - 0x1168 | stack - 0x1ac8 | stack - 0xa48
  let mut v655: u64; // d1 | stack - 0x1160 | stack - 0x1ac0 | stack - 0xa40
  let mut v656: u64; // q1 | stack - 0x1158 | stack - 0x1ab8 | stack - 0xa38
  let mut v657: u64; // d0 | stack - 0x1150 | stack - 0x1ab0 | stack - 0xa30
  let mut v658: u64; // q0 | stack - 0x1148 | stack - 0x1aa8 | stack - 0xa28
  let mut v659: u64; // d1 | stack - 0x1140 | stack - 0x1aa0 | stack - 0xa20
  let mut v660: u64; // q1 | stack - 0x1138 | stack - 0x1a98 | stack - 0xa18
  let mut v661: u64; // d0 | stack - 0x1130 | stack - 0x1a90 | stack - 0xa10
  let mut v662: u64; // q0 | stack - 0x1128 | stack - 0x1a88 | stack - 0xa08
  let mut v663: u64; // d1 | stack - 0x1120 | stack - 0x1a80 | stack - 0xa00
  let mut v664: u64; // q1 | stack - 0x1118 | stack - 0x1a78 | stack - 0x9f8
  let mut v665: u64; // d0 | stack - 0x1110 | stack - 0x1a70 | stack - 0x9f0
  let mut v666: u64; // q0 | stack - 0x1108 | stack - 0x1a68 | stack - 0x9e8
  let mut v667: u64; // d1 | stack - 0x1100 | stack - 0x1a60 | stack - 0x9e0
  let mut v668: u64; // q1 | stack - 0x10f8 | stack - 0x1a58 | stack - 0x9d8
  let mut v669: u64; // d0 | stack - 0x10f0 | stack - 0x1a50 | stack - 0x9d0
  let mut v670: u64; // q0 | stack - 0x10e8 | stack - 0x1a48 | stack - 0x9c8
  let mut v671: u64; // d1 | stack - 0x10e0 | stack - 0x1a40 | stack - 0x9c0
  let mut v672: u64; // q1 | stack - 0x10d8 | stack - 0x1a38 | stack - 0x9b8
  let mut v673: u64; // d0 | stack - 0x10d0 | stack - 0x1a30 | stack - 0x9b0
  let mut v674: u64; // q0 | stack - 0x10c8 | stack - 0x1a28 | stack - 0x9a8
  let mut v675: u64; // d1 | stack - 0x10c0 | stack - 0x1a20 | stack - 0x9a0
  let mut v676: u64; // q1 | stack - 0x10b8 | stack - 0x1a18 | stack - 0x998
  let mut v677: u64; // d0 | stack - 0x10b0 | stack - 0x1a10 | stack - 0x990
  let mut v678: u64; // q0 | stack - 0x10a8 | stack - 0x1a08 | stack - 0x988
  let mut v679: u64; // d1 | stack - 0x10a0 | stack - 0x1a00 | stack - 0x980
  let mut v680: u64; // q1 | stack - 0x1098 | stack - 0x19f8 | stack - 0x978
  let mut v681: u64; // d0 | stack - 0x1090 | stack - 0x19f0 | stack - 0x970
  let mut v682: u64; // q0 | stack - 0x1088 | stack - 0x19e8 | stack - 0x968
  let mut v683: u64; // d1 | stack - 0x1080 | stack - 0x19e0 | stack - 0x960
  let mut v684: u64; // q1 | stack - 0x1078 | stack - 0x19d8 | stack - 0x958
  let mut v685: u64; // d0 | stack - 0x1070 | stack - 0x19d0 | stack - 0x950
  let mut v686: u64; // q0 | stack - 0x1068 | stack - 0x19c8 | stack - 0x948
  let mut v687: u64; // d1 | stack - 0x1060 | stack - 0x19c0 | stack - 0x940
  let mut v688: u64; // q1 | stack - 0x1058 | stack - 0x19b8 | stack - 0x938
  let mut v689: u64; // d0 | stack - 0x1050 | stack - 0x19b0 | stack - 0x930
  let mut v690: u64; // q0 | stack - 0x1048 | stack - 0x19a8 | stack - 0x928
  let mut v691: u64; // d1 | stack - 0x1040 | stack - 0x19a0 | stack - 0x920
  let mut v692: u64; // q1 | stack - 0x1038 | stack - 0x1998 | stack - 0x918
  let mut v693: u64; // d0 | stack - 0x1030 | stack - 0x1990 | stack - 0x910
  let mut v694: u64; // q0 | stack - 0x1028 | stack - 0x1988 | stack - 0x908
  let mut v695: u64; // d1 | stack - 0x1020 | stack - 0x1980 | stack - 0x900
  let mut v696: u64; // q1 | stack - 0x1018 | stack - 0x1978 | stack - 0x8f8
  let mut v697: u64; // d0 | stack - 0x1010 | stack - 0x1970 | stack - 0x8f0
  let mut v698: u64; // q0 | stack - 0x1008 | stack - 0x1968 | stack - 0x8e8
  let mut v699: u64; // d1 | stack - 0x1000 | stack - 0x1960 | stack - 0x8e0
  let mut v700: u64; // q1 | stack - 0x1958 | stack - 0x8d8 | stack - 0xff8
  let mut v701: u64; // d0 | stack - 0x1950 | stack - 0x8d0 | stack - 0xff0
  let mut v702: u64; // q0 | stack - 0x1948 | stack - 0x8c8 | stack - 0xfe8
  let mut v703: u64; // d1 | stack - 0x1940 | stack - 0x8c0 | stack - 0xfe0
  let mut v704: u64; // q1 | stack - 0x1938 | stack - 0x8b8 | stack - 0xfd8
  let mut v705: u64; // d0 | stack - 0x1930 | stack - 0x8b0 | stack - 0xfd0
  let mut v706: u64; // q0 | stack - 0x1928 | stack - 0x8a8 | stack - 0xfc8
  let mut v707: u64; // d1 | stack - 0x1920 | stack - 0x8a0 | stack - 0xfc0
  let mut v708: u64; // q1 | stack - 0x1918 | stack - 0x898 | stack - 0xfb8
  let mut v709: u64; // d0 | stack - 0x18b0 | stack - 0x890 | stack - 0xfb0
  let mut v710: u64; // q0 | stack - 0x18a8 | stack - 0x888 | stack - 0xfa8
  let mut v711: u64; // d1 | stack - 0x18a0 | stack - 0x880 | stack - 0xfa0
  let mut v712: u64; // q1 | stack - 0x1898 | stack - 0x878 | stack - 0xf98
  let mut v713: u64; // d0 | stack - 0x1890 | stack - 0x870 | stack - 0xf90
  let mut v714: u64; // q0 | stack - 0x1888 | stack - 0x868 | stack - 0xf88
  let mut v715: u64; // d1 | stack - 0x1880 | stack - 0x860 | stack - 0xf80
  let mut v716: u64; // q1 | stack - 0x1878 | stack - 0x858 | stack - 0xf78
  let mut v717: u64; // d0 | stack - 0x1870 | stack - 0x850 | stack - 0xf70
  let mut v718: u64; // q0 | stack - 0x1868 | stack - 0x848 | stack - 0xf68
  let mut v719: u64; // d1 | stack - 0x1860 | stack - 0x840 | stack - 0xf60
  let mut v720: u64; // q1 | stack - 0x1858 | stack - 0x838 | stack - 0xf58
  let mut v721: u64; // d0 | d1 | stack - 0x1850 | stack - 0x830 | stack - 0xf50
  let mut v722: u64; // q0 | q1 | stack - 0x1848 | stack - 0x828 | stack - 0xf48
  let mut v723: u64; // d0 | d1 | stack - 0x1840 | stack - 0x820 | stack - 0xf40
  let mut v724: u64; // q0 | q1 | stack - 0x1838 | stack - 0x818 | stack - 0xf38
  let mut v725: u64; // d0 | d1 | stack - 0x1830 | stack - 0x810 | stack - 0xf30
  let mut v726: u64; // q0 | q1 | stack - 0x1828 | stack - 0x808 | stack - 0xf28
  let mut v727: u64; // d0 | d1 | stack - 0x1820 | stack - 0x800 | stack - 0xf20
  let mut v728: u64; // q0 | q1 | stack - 0x1818 | stack - 0x7f8 | stack - 0xf18
  let mut v729: u64; // d0 | d1 | stack - 0x1810 | stack - 0x7f0 | stack - 0xf10
  let mut v730: u64; // q0 | q1 | stack - 0x1808 | stack - 0x7e8 | stack - 0xf08
  let mut v731: u64; // d0 | d1 | stack - 0x1800 | stack - 0x7e0 | stack - 0xf00
  let mut v732: u64; // q0 | q1 | stack - 0x17f8 | stack - 0x7d8 | stack - 0xef8
  let mut v733: u64; // d0 | stack - 0x1db0 | stack - 0xb0 | stack - 0xef0
  let mut v734: u64; // q0 | stack - 0x1da8 | stack - 0xa8 | stack - 0xee8
  let mut v735: *mut [u8; 16]; // d1 | stack - 0x17e0 | stack - 0x1da0 | stack - 0xa0 | stack - 0xee0
  let mut v736: u64; // q1 | stack - 0x17d8 | stack - 0x1d98 | stack - 0x98 | stack - 0xed8
  let mut v737: *mut [u8; 16]; // d0 | stack - 0x17d0 | stack - 0x90 | stack - 0xd20 | stack - 0xed0
  let mut v738: u64; // q0 | stack - 0x17c8 | stack - 0x88 | stack - 0xd18 | stack - 0xec8
  let mut v739: *mut [u8; 16]; // d1 | stack - 0x17c0 | stack - 0x80 | stack - 0xd10 | stack - 0xec0
  let mut v740: u64; // q1 | stack - 0x17b8 | stack - 0x78 | stack - 0xd08 | stack - 0xeb8
  let mut v741: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0xeb0
  let mut v742: *mut [u8; 16]; // d0 | d1 | stack - 0x1750 | stack - 0x17a0 | stack - 0x1d20 | stack - 0x7c0 | stack - 0xcc0 | stack - 0xe50 | stack - 0xea0
  let mut v743: u64; // q0 | q1 | stack - 0x1748 | stack - 0x1798 | stack - 0x1d18 | stack - 0x7b8 | stack - 0xcb8 | stack - 0xe48 | stack - 0xe98
  let mut v744: u64; // d0 | d2 | stack - 0x1790 | stack - 0x1d10 | stack - 0xcb0 | stack - 0xe90
  let mut v745: u64; // q0 | q2 | stack - 0x1788 | stack - 0x1d08 | stack - 0xca8 | stack - 0xe88
  let mut v746: u64; // d1 | d3 | stack - 0x1780 | stack - 0x1d00 | stack - 0xca0 | stack - 0xe80
  let mut v747: u64; // q1 | q3 | stack - 0x1778 | stack - 0x1cf8 | stack - 0xc98 | stack - 0xe78
  let mut v748: u64; // stack - 0x1770 | stack - 0x1cf0 | stack - 0xc90 | stack - 0xe70 | x8 | x9
  let mut v749: u64; // d0 | stack - 0x7d0 | stack - 0xe60
  let mut v750: u64; // q0 | stack - 0x7c8 | stack - 0xe58 | stack - 0xea8
  let mut v751: *mut [u8; 16]; // d1 | stack - 0x1750 | stack - 0x7c0 | stack - 0xe50 | stack - 0xea0
  let mut v752: u64; // q1 | stack - 0x1748 | stack - 0x7b8 | stack - 0xe48 | stack - 0xe98
  let mut v753: u64; // d0 | stack - 0x1740 | stack - 0x7b0 | stack - 0xd0 | stack - 0xe40
  let mut v754: u64; // q0 | stack - 0x1738 | stack - 0x7a8 | stack - 0xc8 | stack - 0xe38
  let mut v755: u64; // d1 | stack - 0x1730 | stack - 0x7a0 | stack - 0xc0 | stack - 0xe30
  let mut v756: u64; // q1 | stack - 0x1728 | stack - 0x798 | stack - 0xb8 | stack - 0xe28
  let mut v757: u64; // d0 | stack - 0x1720 | stack - 0x790 | stack - 0xe20 | stack - 0xf0
  let mut v758: u64; // q0 | stack - 0x1718 | stack - 0x788 | stack - 0xe18 | stack - 0xe8
  let mut v759: u64; // d1 | stack - 0x1710 | stack - 0x780 | stack - 0xe0 | stack - 0xe10
  let mut v760: u64; // q1 | stack - 0x1708 | stack - 0x778 | stack - 0xd8 | stack - 0xe08
  let mut v761: u64; // d0 | stack - 0x110 | stack - 0x1700 | stack - 0x770 | stack - 0xe00
  let mut v762: u64; // q0 | stack - 0x108 | stack - 0x16f8 | stack - 0x768 | stack - 0xdf8
  let mut v763: u64; // d1 | stack - 0x100 | stack - 0x16f0 | stack - 0x760 | stack - 0xdf0
  let mut v764: u64; // q1 | stack - 0x16e8 | stack - 0x758 | stack - 0xde8 | stack - 0xf8
  let mut v765: u64; // d0 | stack - 0x130 | stack - 0x16e0 | stack - 0x750 | stack - 0xde0
  let mut v766: u64; // q0 | stack - 0x128 | stack - 0x16d8 | stack - 0x748 | stack - 0xdd8
  let mut v767: u64; // d1 | stack - 0x120 | stack - 0x16d0 | stack - 0x740 | stack - 0xdd0
  let mut v768: u64; // q1 | stack - 0x118 | stack - 0x16c8 | stack - 0x738 | stack - 0xdc8
  let mut v769: u64; // d0 | stack - 0x150 | stack - 0x16c0 | stack - 0x730 | stack - 0xdc0
  let mut v770: u64; // q0 | stack - 0x148 | stack - 0x16b8 | stack - 0x728 | stack - 0xdb8
  let mut v771: u64; // d1 | stack - 0x140 | stack - 0x16b0 | stack - 0x720 | stack - 0xdb0
  let mut v772: u64; // q1 | stack - 0x138 | stack - 0x16a8 | stack - 0x718 | stack - 0xda8
  let mut v773: u64; // d0 | stack - 0x16a0 | stack - 0x170 | stack - 0x710 | stack - 0xda0
  let mut v774: u64; // q0 | stack - 0x168 | stack - 0x1698 | stack - 0x708 | stack - 0xd98
  let mut v775: u64; // d1 | stack - 0x160 | stack - 0x1690 | stack - 0x700 | stack - 0xd90
  let mut v776: u64; // q1 | stack - 0x158 | stack - 0x1688 | stack - 0x6f8 | stack - 0xd88
  let mut v777: u64; // d0 | stack - 0x1680 | stack - 0x190 | stack - 0x6f0 | stack - 0xd80
  let mut v778: u64; // q0 | stack - 0x1678 | stack - 0x188 | stack - 0x6e8 | stack - 0xd78
  let mut v779: u64; // d1 | stack - 0x1670 | stack - 0x180 | stack - 0x6e0 | stack - 0xd70
  let mut v780: u64; // q1 | stack - 0x1668 | stack - 0x178 | stack - 0x6d8 | stack - 0xd68
  let mut v781: u64; // d0 | stack - 0x1660 | stack - 0x1b0 | stack - 0x6d0 | stack - 0xd60
  let mut v782: u64; // q0 | stack - 0x1658 | stack - 0x1a8 | stack - 0x6c8 | stack - 0xd58
  let mut v783: u64; // d1 | stack - 0x1650 | stack - 0x1a0 | stack - 0x6c0 | stack - 0xd50
  let mut v784: u64; // q1 | stack - 0x1648 | stack - 0x198 | stack - 0x6b8 | stack - 0xd48
  let mut v785: u64; // d0 | stack - 0x1640 | stack - 0x1d0 | stack - 0x6b0 | stack - 0xd40
  let mut v786: u64; // q0 | stack - 0x1638 | stack - 0x1c8 | stack - 0x6a8 | stack - 0xd38
  let mut v787: u64; // d1 | stack - 0x1630 | stack - 0x1c0 | stack - 0x6a0 | stack - 0xd30
  let mut v788: u64; // q1 | stack - 0x1628 | stack - 0x1b8 | stack - 0x698 | stack - 0xd28
  let mut v789: *mut [u8; 16]; // d0 | d1 | stack - 0x13b0 | stack - 0x17c0 | stack - 0x1da0 | stack - 0x1ed0 | stack - 0x80 | stack - 0xd10 | stack - 0xec0
  let mut v790: u64; // q0 | q1 | stack - 0x13a8 | stack - 0x17b8 | stack - 0x1d98 | stack - 0x1ec8 | stack - 0x78 | stack - 0xd08 | stack - 0xeb8
  let mut v791: u64; // d0 | d2 | stack - 0x13a0 | stack - 0x1d90 | stack - 0x1ec0 | stack - 0xd00
  let mut v792: u64; // q0 | q2 | stack - 0x1398 | stack - 0x1d88 | stack - 0x1eb8 | stack - 0xcf8
  let mut v793: u64; // d1 | d3 | stack - 0x1390 | stack - 0x1d80 | stack - 0x1eb0 | stack - 0xcf0
  let mut v794: u64; // q1 | q3 | stack - 0x1388 | stack - 0x1d78 | stack - 0x1ea8 | stack - 0xce8
  let mut v795: u64; // stack - 0x1380 | stack - 0x1d70 | stack - 0x1ea0 | stack - 0xce0 | x8
  let mut v796: i64; // q0 | q1 | stack - 0x11e8 | stack - 0x17a8 | stack - 0x1d28 | stack - 0xac8 | stack - 0xcc8 | stack - 0xea8 | x9
  let mut v797: *mut [u8; 16]; // d0 | d1 | stack - 0x11e0 | stack - 0x17a0 | stack - 0x1d20 | stack - 0xac0 | stack - 0xcc0 | stack - 0xea0 | x8
  let mut v798: u64; // q0 | q1 | stack - 0x11d8 | stack - 0x1798 | stack - 0x1d18 | stack - 0xab8 | stack - 0xcb8 | stack - 0xe98
  let mut v799: [u8; 16]; // d2 | q0 | q2 | stack - 0xcb0
  let mut v800: [u8; 16]; // d3 | q1 | q3 | stack - 0xca0
  let mut v801: u64; // d0 | stack - 0x1770 | stack - 0x1cf0 | stack - 0xc90 | stack - 0xe70 | x8 | x9
  let mut v802: u64; // q0 | stack - 0xc88
  let mut v803: u64; // d1 | stack - 0xc80
  let mut v804: u64; // q1 | stack - 0xc78
  let mut v805: u64; // d0 | stack - 0xc70
  let mut v806: u64; // q0 | stack - 0xc68
  let mut v807: u64; // d1 | stack - 0xc60
  let mut v808: u64; // q1 | stack - 0xc58
  let mut v809: u64; // d0 | stack - 0xc50
  let mut v810: u64; // q0 | stack - 0xc48
  let mut v811: u64; // d1 | stack - 0x1360 | stack - 0xc40
  let mut v812: u64; // q1 | stack - 0x1358 | stack - 0xc38
  let mut v813: u64; // d0 | stack - 0x1350 | stack - 0x1b0 | stack - 0xc30
  let mut v814: u64; // q0 | stack - 0x1348 | stack - 0x1a8 | stack - 0xc28
  let mut v815: u64; // d1 | stack - 0x1340 | stack - 0x1a0 | stack - 0xc20
  let mut v816: u64; // q1 | stack - 0x1338 | stack - 0x198 | stack - 0xc18
  let mut v817: u64; // d0 | stack - 0x1330 | stack - 0x190 | stack - 0xc10
  let mut v818: u64; // q0 | stack - 0x1328 | stack - 0x188 | stack - 0xc08
  let mut v819: u64; // d1 | stack - 0x1320 | stack - 0x180 | stack - 0xc00
  let mut v820: u64; // q1 | stack - 0x1318 | stack - 0x178 | stack - 0xbf8
  let mut v821: u64; // d0 | stack - 0x1310 | stack - 0x170 | stack - 0xbf0
  let mut v822: u64; // q0 | stack - 0x1308 | stack - 0x168 | stack - 0xbe8
  let mut v823: u64; // d1 | stack - 0x1300 | stack - 0x160 | stack - 0xbe0
  let mut v824: u64; // q1 | stack - 0x12f8 | stack - 0x158 | stack - 0xbd8
  let mut v825: u64; // d0 | stack - 0x12f0 | stack - 0x150 | stack - 0xbd0
  let mut v826: u64; // q0 | stack - 0x12e8 | stack - 0x148 | stack - 0xbc8
  let mut v827: u64; // d1 | stack - 0x12e0 | stack - 0x140 | stack - 0xbc0
  let mut v828: u64; // q1 | stack - 0x12d8 | stack - 0x138 | stack - 0xbb8
  let mut v829: u64; // d0 | stack - 0x12d0 | stack - 0x130 | stack - 0xbb0
  let mut v830: u64; // q0 | stack - 0x128 | stack - 0x12c8 | stack - 0xba8
  let mut v831: u64; // d1 | stack - 0x120 | stack - 0x12c0 | stack - 0xba0
  let mut v832: u64; // q1 | stack - 0x118 | stack - 0x12b8 | stack - 0xb98
  let mut v833: u64; // d0 | stack - 0x110 | stack - 0x12b0 | stack - 0xb90
  let mut v834: u64; // q0 | stack - 0x108 | stack - 0x12a8 | stack - 0xb88
  let mut v835: u64; // d1 | stack - 0x100 | stack - 0x12a0 | stack - 0xb80
  let mut v836: u64; // q1 | stack - 0x1298 | stack - 0xb78 | stack - 0xf8
  let mut v837: u64; // d0 | stack - 0x1290 | stack - 0xb70 | stack - 0xf0
  let mut v838: u64; // q0 | stack - 0x1288 | stack - 0xb68 | stack - 0xe8
  let mut v839: u64; // d1 | stack - 0x1280 | stack - 0xb60 | stack - 0xe0
  let mut v840: u64; // q1 | stack - 0x1278 | stack - 0xb58 | stack - 0xd8
  let mut v841: u64; // d0 | stack - 0x1270 | stack - 0xb50 | stack - 0xd0
  let mut v842: u64; // q0 | stack - 0x1268 | stack - 0xb48 | stack - 0xc8
  let mut v843: u64; // d1 | stack - 0x1260 | stack - 0xb40 | stack - 0xc0
  let mut v844: u64; // q1 | stack - 0x1258 | stack - 0xb38 | stack - 0xb8
  let mut v845: u64; // d0 | stack - 0x1250 | stack - 0xb0 | stack - 0xb30
  let mut v846: u64; // q0 | stack - 0x1248 | stack - 0xa8 | stack - 0xb28
  let mut v847: *mut [u8; 16]; // d1 | stack - 0x1240 | stack - 0xa0 | stack - 0xb20
  let mut v848: u64; // q1 | stack - 0x1238 | stack - 0x98 | stack - 0xb18
  let mut v849: *mut [u8; 16]; // d0 | stack - 0x1230 | stack - 0x90 | stack - 0xb10
  let mut v850: u64; // q0 | stack - 0x1228 | stack - 0x88 | stack - 0xb08
  let mut v851: *mut [u8; 16]; // d1 | stack - 0x1220 | stack - 0x80 | stack - 0xb00
  let mut v852: u64; // q1 | stack - 0x1218 | stack - 0x78 | stack - 0xaf8
  let mut v853: u64; // d0 | stack - 0x1210 | stack - 0x1db0 | stack - 0xaf0
  let mut v854: u64; // q0 | stack - 0x1208 | stack - 0x1da8 | stack - 0xae8
  let mut v855: *mut [u8; 16]; // d1 | stack - 0x1200 | stack - 0x1da0 | stack - 0xae0
  let mut v856: u64; // q1 | stack - 0x11f8 | stack - 0x1d98 | stack - 0xad8
  let mut v857: *mut [u8; 16]; // d0 | stack - 0x11f0 | stack - 0xad0 | stack - 0xcd0
  let mut v858: i64; // q0 | stack - 0x11e8 | stack - 0xac8 | stack - 0xcc8
  let mut v859: *mut [u8; 16]; // d1 | stack - 0x11e0 | stack - 0xac0 | stack - 0xcc0
  let mut v860: u64; // q1 | stack - 0x11d8 | stack - 0xab8 | stack - 0xcb8
  let mut v861: *mut [u8; 16]; // d0 | stack - 0x11d0 | stack - 0x1d30 | stack - 0xab0
  let mut v862: u64; // q0 | stack - 0x11c8 | stack - 0x1d28 | stack - 0xaa8
  let mut v863: *mut [u8; 16]; // d1 | stack - 0x11c0 | stack - 0x1d20 | stack - 0xaa0
  let mut v864: u64; // q1 | stack - 0x11b8 | stack - 0x1d18 | stack - 0xa98
  let mut v865: u64; // d0 | stack - 0x11b0 | stack - 0x1b10 | stack - 0xa90
  let mut v866: u64; // q0 | stack - 0x11a8 | stack - 0x1b08 | stack - 0xa88
  let mut v867: u64; // d1 | stack - 0x11a0 | stack - 0x1b00 | stack - 0xa80
  let mut v868: u64; // q1 | stack - 0x1198 | stack - 0x1af8 | stack - 0xa78
  let mut v869: u64; // d0 | stack - 0x1190 | stack - 0x1af0 | stack - 0xa70
  let mut v870: u64; // q0 | stack - 0x1188 | stack - 0x1ae8 | stack - 0xa68
  let mut v871: u64; // d1 | stack - 0x1180 | stack - 0x1ae0 | stack - 0xa60
  let mut v872: u64; // q1 | stack - 0x1178 | stack - 0x1ad8 | stack - 0xa58
  let mut v873: u64; // d0 | stack - 0x1170 | stack - 0x1ad0 | stack - 0xa50
  let mut v874: u64; // q0 | stack - 0x1168 | stack - 0x1ac8 | stack - 0xa48
  let mut v875: u64; // d1 | stack - 0x1160 | stack - 0x1ac0 | stack - 0xa40
  let mut v876: u64; // q1 | stack - 0x1158 | stack - 0x1ab8 | stack - 0xa38
  let mut v877: u64; // d0 | stack - 0x1150 | stack - 0x1ab0 | stack - 0xa30
  let mut v878: u64; // q0 | stack - 0x1148 | stack - 0x1aa8 | stack - 0xa28
  let mut v879: u64; // d1 | stack - 0x1140 | stack - 0x1aa0 | stack - 0xa20
  let mut v880: u64; // q1 | stack - 0x1138 | stack - 0x1a98 | stack - 0xa18
  let mut v881: u64; // d0 | stack - 0x1130 | stack - 0x1a90 | stack - 0xa10
  let mut v882: u64; // q0 | stack - 0x1128 | stack - 0x1a88 | stack - 0xa08
  let mut v883: u64; // d1 | stack - 0x1120 | stack - 0x1a80 | stack - 0xa00
  let mut v884: u64; // q1 | stack - 0x1118 | stack - 0x1a78 | stack - 0x9f8
  let mut v885: u64; // d0 | stack - 0x1110 | stack - 0x1a70 | stack - 0x9f0
  let mut v886: u64; // q0 | stack - 0x1108 | stack - 0x1a68 | stack - 0x9e8
  let mut v887: u64; // d1 | stack - 0x1100 | stack - 0x1a60 | stack - 0x9e0
  let mut v888: u64; // q1 | stack - 0x10f8 | stack - 0x1a58 | stack - 0x9d8
  let mut v889: u64; // d0 | stack - 0x10f0 | stack - 0x1a50 | stack - 0x9d0
  let mut v890: u64; // q0 | stack - 0x10e8 | stack - 0x1a48 | stack - 0x9c8
  let mut v891: u64; // d1 | stack - 0x10e0 | stack - 0x1a40 | stack - 0x9c0
  let mut v892: u64; // q1 | stack - 0x10d8 | stack - 0x1a38 | stack - 0x9b8
  let mut v893: u64; // d0 | stack - 0x10d0 | stack - 0x1a30 | stack - 0x9b0
  let mut v894: u64; // q0 | stack - 0x10c8 | stack - 0x1a28 | stack - 0x9a8
  let mut v895: u64; // d1 | stack - 0x10c0 | stack - 0x1a20 | stack - 0x9a0
  let mut v896: u64; // q1 | stack - 0x10b8 | stack - 0x1a18 | stack - 0x998
  let mut v897: u64; // d0 | stack - 0x10b0 | stack - 0x1a10 | stack - 0x990
  let mut v898: u64; // q0 | stack - 0x10a8 | stack - 0x1a08 | stack - 0x988
  let mut v899: u64; // d1 | stack - 0x10a0 | stack - 0x1a00 | stack - 0x980
  let mut v900: u64; // q1 | stack - 0x1098 | stack - 0x19f8 | stack - 0x978
  let mut v901: u64; // d0 | stack - 0x1090 | stack - 0x19f0 | stack - 0x970
  let mut v902: u64; // q0 | stack - 0x1088 | stack - 0x19e8 | stack - 0x968
  let mut v903: u64; // d1 | stack - 0x1080 | stack - 0x19e0 | stack - 0x960
  let mut v904: u64; // q1 | stack - 0x1078 | stack - 0x19d8 | stack - 0x958
  let mut v905: u64; // d0 | stack - 0x1070 | stack - 0x19d0 | stack - 0x950
  let mut v906: u64; // q0 | stack - 0x1068 | stack - 0x19c8 | stack - 0x948
  let mut v907: u64; // d1 | stack - 0x1060 | stack - 0x19c0 | stack - 0x940
  let mut v908: u64; // q1 | stack - 0x1058 | stack - 0x19b8 | stack - 0x938
  let mut v909: u64; // d0 | stack - 0x1050 | stack - 0x19b0 | stack - 0x930
  let mut v910: u64; // q0 | stack - 0x1048 | stack - 0x19a8 | stack - 0x928
  let mut v911: u64; // d1 | stack - 0x1040 | stack - 0x19a0 | stack - 0x920
  let mut v912: u64; // q1 | stack - 0x1038 | stack - 0x1998 | stack - 0x918
  let mut v913: u64; // d0 | stack - 0x1030 | stack - 0x1990 | stack - 0x910
  let mut v914: u64; // q0 | stack - 0x1028 | stack - 0x1988 | stack - 0x908
  let mut v915: u64; // d1 | stack - 0x1020 | stack - 0x1980 | stack - 0x900
  let mut v916: u64; // q1 | stack - 0x1018 | stack - 0x1978 | stack - 0x8f8
  let mut v917: u64; // d0 | stack - 0x1010 | stack - 0x1970 | stack - 0x8f0
  let mut v918: u64; // q0 | stack - 0x1008 | stack - 0x1968 | stack - 0x8e8
  let mut v919: u64; // d1 | stack - 0x1000 | stack - 0x1960 | stack - 0x8e0
  let mut v920: u64; // q1 | stack - 0x1958 | stack - 0x8d8 | stack - 0xff8
  let mut v921: u64; // d0 | stack - 0x1950 | stack - 0x8d0 | stack - 0xff0
  let mut v922: u64; // q0 | stack - 0x1948 | stack - 0x8c8 | stack - 0xfe8
  let mut v923: u64; // d1 | stack - 0x1940 | stack - 0x8c0 | stack - 0xfe0
  let mut v924: u64; // q1 | stack - 0x1938 | stack - 0x8b8 | stack - 0xfd8
  let mut v925: u64; // d0 | stack - 0x1930 | stack - 0x8b0 | stack - 0xfd0
  let mut v926: u64; // q0 | stack - 0x1928 | stack - 0x8a8 | stack - 0xfc8
  let mut v927: u64; // d1 | stack - 0x1920 | stack - 0x8a0 | stack - 0xfc0
  let mut v928: u64; // q1 | stack - 0x1918 | stack - 0x898 | stack - 0xfb8
  let mut v929: u64; // d0 | stack - 0x18b0 | stack - 0x890 | stack - 0xfb0
  let mut v930: u64; // q0 | stack - 0x18a8 | stack - 0x888 | stack - 0xfa8
  let mut v931: u64; // d1 | stack - 0x18a0 | stack - 0x880 | stack - 0xfa0
  let mut v932: u64; // q1 | stack - 0x1898 | stack - 0x878 | stack - 0xf98
  let mut v933: u64; // d0 | stack - 0x1890 | stack - 0x870 | stack - 0xf90
  let mut v934: u64; // q0 | stack - 0x1888 | stack - 0x868 | stack - 0xf88
  let mut v935: u64; // d1 | stack - 0x1880 | stack - 0x860 | stack - 0xf80
  let mut v936: u64; // q1 | stack - 0x1878 | stack - 0x858 | stack - 0xf78
  let mut v937: u64; // d0 | stack - 0x1870 | stack - 0x850 | stack - 0xf70
  let mut v938: u64; // q0 | stack - 0x1868 | stack - 0x848 | stack - 0xf68
  let mut v939: u64; // d1 | stack - 0x1860 | stack - 0x840 | stack - 0xf60
  let mut v940: u64; // q1 | stack - 0x1858 | stack - 0x838 | stack - 0xf58
  let mut v941: u64; // d0 | d1 | stack - 0x1850 | stack - 0x830 | stack - 0xf50
  let mut v942: u64; // q0 | q1 | stack - 0x1848 | stack - 0x828 | stack - 0xf48
  let mut v943: u64; // d0 | d1 | stack - 0x1840 | stack - 0x820 | stack - 0xf40
  let mut v944: u64; // q0 | q1 | stack - 0x1838 | stack - 0x818 | stack - 0xf38
  let mut v945: u64; // d0 | d1 | stack - 0x1830 | stack - 0x810 | stack - 0xf30
  let mut v946: u64; // q0 | q1 | stack - 0x1828 | stack - 0x808 | stack - 0xf28
  let mut v947: u64; // d0 | d1 | stack - 0x1820 | stack - 0x800 | stack - 0xf20
  let mut v948: u64; // q0 | q1 | stack - 0x1818 | stack - 0x7f8 | stack - 0xf18
  let mut v949: u64; // d0 | d1 | stack - 0x1810 | stack - 0x7f0 | stack - 0xf10
  let mut v950: u64; // q0 | q1 | stack - 0x1808 | stack - 0x7e8 | stack - 0xf08
  let mut v951: u64; // d0 | d1 | stack - 0x1800 | stack - 0x7e0 | stack - 0xf00
  let mut v952: u64; // q0 | q1 | stack - 0x17f8 | stack - 0x7d8 | stack - 0xef8
  let mut v953: [u8; 16]; // d0 | q0 | stack - 0x7d0 | stack - 0xe58 | stack - 0xe60 | stack - 0xea8 | stack - 0xeb0
  let mut v954: *mut [u8; 16]; // d1 | stack - 0x1750 | stack - 0x7c0 | stack - 0xe50 | stack - 0xea0
  let mut v955: u64; // q1 | stack - 0x1748 | stack - 0x7b8 | stack - 0xe48 | stack - 0xe98
  let mut v956: u64; // d0 | stack - 0x1740 | stack - 0x7b0 | stack - 0xd0 | stack - 0xe40
  let mut v957: u64; // q0 | stack - 0x1738 | stack - 0x7a8 | stack - 0xc8 | stack - 0xe38
  let mut v958: u64; // d1 | stack - 0x1730 | stack - 0x7a0 | stack - 0xc0 | stack - 0xe30
  let mut v959: u64; // q1 | stack - 0x1728 | stack - 0x798 | stack - 0xb8 | stack - 0xe28
  let mut v960: u64; // d0 | stack - 0x1720 | stack - 0x790 | stack - 0xe20 | stack - 0xf0
  let mut v961: u64; // q0 | stack - 0x1718 | stack - 0x788 | stack - 0xe18 | stack - 0xe8
  let mut v962: u64; // d1 | stack - 0x1710 | stack - 0x780 | stack - 0xe0 | stack - 0xe10
  let mut v963: u64; // q1 | stack - 0x1708 | stack - 0x778 | stack - 0xd8 | stack - 0xe08
  let mut v964: u64; // d0 | stack - 0x110 | stack - 0x1700 | stack - 0x770 | stack - 0xe00
  let mut v965: u64; // q0 | stack - 0x108 | stack - 0x16f8 | stack - 0x768 | stack - 0xdf8
  let mut v966: u64; // d1 | stack - 0x100 | stack - 0x16f0 | stack - 0x760 | stack - 0xdf0
  let mut v967: u64; // q1 | stack - 0x16e8 | stack - 0x758 | stack - 0xde8 | stack - 0xf8
  let mut v968: u64; // d0 | stack - 0x130 | stack - 0x16e0 | stack - 0x750 | stack - 0xde0
  let mut v969: u64; // q0 | stack - 0x128 | stack - 0x16d8 | stack - 0x748 | stack - 0xdd8
  let mut v970: u64; // d1 | stack - 0x120 | stack - 0x16d0 | stack - 0x740 | stack - 0xdd0
  let mut v971: u64; // q1 | stack - 0x118 | stack - 0x16c8 | stack - 0x738 | stack - 0xdc8
  let mut v972: u64; // d0 | stack - 0x150 | stack - 0x16c0 | stack - 0x730 | stack - 0xdc0
  let mut v973: u64; // q0 | stack - 0x148 | stack - 0x16b8 | stack - 0x728 | stack - 0xdb8
  let mut v974: u64; // d1 | stack - 0x140 | stack - 0x16b0 | stack - 0x720 | stack - 0xdb0
  let mut v975: u64; // q1 | stack - 0x138 | stack - 0x16a8 | stack - 0x718 | stack - 0xda8
  let mut v976: u64; // d0 | stack - 0x16a0 | stack - 0x170 | stack - 0x710 | stack - 0xda0
  let mut v977: u64; // q0 | stack - 0x168 | stack - 0x1698 | stack - 0x708 | stack - 0xd98
  let mut v978: u64; // d1 | stack - 0x160 | stack - 0x1690 | stack - 0x700 | stack - 0xd90
  let mut v979: u64; // q1 | stack - 0x158 | stack - 0x1688 | stack - 0x6f8 | stack - 0xd88
  let mut v980: u64; // d0 | stack - 0x1680 | stack - 0x190 | stack - 0x6f0 | stack - 0xd80
  let mut v981: u64; // q0 | stack - 0x1678 | stack - 0x188 | stack - 0x6e8 | stack - 0xd78
  let mut v982: u64; // d1 | stack - 0x1670 | stack - 0x180 | stack - 0x6e0 | stack - 0xd70
  let mut v983: u64; // q1 | stack - 0x1668 | stack - 0x178 | stack - 0x6d8 | stack - 0xd68
  let mut v984: u64; // d0 | stack - 0x1660 | stack - 0x1b0 | stack - 0x6d0 | stack - 0xd60
  let mut v985: u64; // q0 | stack - 0x1658 | stack - 0x1a8 | stack - 0x6c8 | stack - 0xd58
  let mut v986: u64; // d1 | stack - 0x1650 | stack - 0x1a0 | stack - 0x6c0 | stack - 0xd50
  let mut v987: u64; // q1 | stack - 0x1648 | stack - 0x198 | stack - 0x6b8 | stack - 0xd48
  let mut v988: u64; // d0 | stack - 0x1640 | stack - 0x1d0 | stack - 0x6b0 | stack - 0xd40
  let mut v989: u64; // q0 | stack - 0x1638 | stack - 0x1c8 | stack - 0x6a8 | stack - 0xd38
  let mut v990: u64; // d1 | stack - 0x1630 | stack - 0x1c0 | stack - 0x6a0 | stack - 0xd30
  let mut v991: u64; // q1 | stack - 0x1628 | stack - 0x1b8 | stack - 0x698 | stack - 0xd28
  let mut v992: u64; // d0 | stack - 0x1620 | stack - 0x1f0 | stack - 0x430 | stack - 0x690
  let mut v993: u64; // q0 | stack - 0x1618 | stack - 0x1e8 | stack - 0x428 | stack - 0x688
  let mut v994: u64; // d1 | stack - 0x1610 | stack - 0x1e0 | stack - 0x420 | stack - 0x680
  let mut v995: u64; // q1 | stack - 0x1608 | stack - 0x1d8 | stack - 0x418 | stack - 0x678
  let mut v996: u64; // d0 | stack - 0x1600 | stack - 0x210 | stack - 0x410 | stack - 0x670
  let mut v997: u64; // q0 | stack - 0x15f8 | stack - 0x208 | stack - 0x408 | stack - 0x668
  let mut v998: u64; // d1 | stack - 0x15f0 | stack - 0x200 | stack - 0x400 | stack - 0x660
  let mut v999: u64; // q1 | stack - 0x15e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x658
  let mut v1000: u64; // d0 | stack - 0x15e0 | stack - 0x230 | stack - 0x3f0 | stack - 0x650
  let mut v1001: u64; // q0 | stack - 0x15d8 | stack - 0x228 | stack - 0x3e8 | stack - 0x648
  let mut v1002: u64; // d1 | stack - 0x15d0 | stack - 0x220 | stack - 0x3e0 | stack - 0x640
  let mut v1003: u64; // q1 | stack - 0x15c8 | stack - 0x218 | stack - 0x3d8 | stack - 0x638
  let mut v1004: u64; // d0 | stack - 0x15c0 | stack - 0x250 | stack - 0x3d0 | stack - 0x630
  let mut v1005: u64; // q0 | stack - 0x15b8 | stack - 0x248 | stack - 0x3c8 | stack - 0x628
  let mut v1006: u64; // d1 | stack - 0x15b0 | stack - 0x240 | stack - 0x3c0 | stack - 0x620
  let mut v1007: u64; // q1 | stack - 0x15a8 | stack - 0x238 | stack - 0x3b8 | stack - 0x618
  let mut v1008: u64; // d0 | stack - 0x15a0 | stack - 0x270 | stack - 0x3b0 | stack - 0x610
  let mut v1009: u64; // q0 | stack - 0x1598 | stack - 0x268 | stack - 0x3a8 | stack - 0x608
  let mut v1010: u64; // d1 | stack - 0x1590 | stack - 0x260 | stack - 0x3a0 | stack - 0x600
  let mut v1011: u64; // q1 | stack - 0x1588 | stack - 0x258 | stack - 0x398 | stack - 0x5f8
  let mut v1012: u64; // d0 | stack - 0x1580 | stack - 0x290 | stack - 0x390 | stack - 0x5f0
  let mut v1013: u64; // q0 | stack - 0x1578 | stack - 0x288 | stack - 0x388 | stack - 0x5e8
  let mut v1014: u64; // d1 | stack - 0x1570 | stack - 0x280 | stack - 0x380 | stack - 0x5e0
  let mut v1015: u64; // q1 | stack - 0x1568 | stack - 0x278 | stack - 0x378 | stack - 0x5d8
  let mut v1016: u64; // d0 | stack - 0x1560 | stack - 0x2b0 | stack - 0x370 | stack - 0x5d0
  let mut v1017: u64; // q0 | stack - 0x1558 | stack - 0x2a8 | stack - 0x368 | stack - 0x5c8
  let mut v1018: u64; // d1 | stack - 0x1550 | stack - 0x2a0 | stack - 0x360 | stack - 0x5c0
  let mut v1019: u64; // q1 | stack - 0x1548 | stack - 0x298 | stack - 0x358 | stack - 0x5b8
  let mut v1020: u64; // d0 | stack - 0x1540 | stack - 0x2d0 | stack - 0x350 | stack - 0x5b0
  let mut v1021: u64; // q0 | stack - 0x1538 | stack - 0x2c8 | stack - 0x348 | stack - 0x5a8
  let mut v1022: u64; // d1 | stack - 0x1530 | stack - 0x2c0 | stack - 0x340 | stack - 0x5a0
  let mut v1023: u64; // q1 | stack - 0x1528 | stack - 0x2b8 | stack - 0x338 | stack - 0x598
  let mut v1024: u64; // d0 | stack - 0x1520 | stack - 0x2f0 | stack - 0x330 | stack - 0x590
  let mut v1025: u64; // q0 | stack - 0x1518 | stack - 0x2e8 | stack - 0x328 | stack - 0x588
  let mut v1026: u64; // d1 | stack - 0x1510 | stack - 0x2e0 | stack - 0x320 | stack - 0x580
  let mut v1027: u64; // q1 | stack - 0x1508 | stack - 0x2d8 | stack - 0x318 | stack - 0x578
  let mut v1028: u64; // d0 | stack - 0x1500 | stack - 0x310 | stack - 0x570
  let mut v1029: u64; // q0 | stack - 0x14f8 | stack - 0x308 | stack - 0x568
  let mut v1030: u64; // d1 | stack - 0x14f0 | stack - 0x300 | stack - 0x560
  let mut v1031: u64; // q1 | stack - 0x14e8 | stack - 0x2f8 | stack - 0x558
  let mut v1032: u64; // d0 | stack - 0x14e0 | stack - 0x2f0 | stack - 0x330 | stack - 0x550
  let mut v1033: u64; // q0 | stack - 0x14d8 | stack - 0x2e8 | stack - 0x328 | stack - 0x548
  let mut v1034: u64; // d1 | stack - 0x14d0 | stack - 0x2e0 | stack - 0x320 | stack - 0x540
  let mut v1035: u64; // q1 | stack - 0x14c8 | stack - 0x2d8 | stack - 0x318 | stack - 0x538
  let mut v1036: u64; // d0 | stack - 0x14c0 | stack - 0x2d0 | stack - 0x350 | stack - 0x530
  let mut v1037: u64; // q0 | stack - 0x14b8 | stack - 0x2c8 | stack - 0x348 | stack - 0x528
  let mut v1038: u64; // d1 | stack - 0x14b0 | stack - 0x2c0 | stack - 0x340 | stack - 0x520
  let mut v1039: u64; // q1 | stack - 0x14a8 | stack - 0x2b8 | stack - 0x338 | stack - 0x518
  let mut v1040: u64; // d0 | stack - 0x14a0 | stack - 0x2b0 | stack - 0x370 | stack - 0x510
  let mut v1041: u64; // q0 | stack - 0x1498 | stack - 0x2a8 | stack - 0x368 | stack - 0x508
  let mut v1042: u64; // d1 | stack - 0x1490 | stack - 0x2a0 | stack - 0x360 | stack - 0x500
  let mut v1043: u64; // q1 | stack - 0x1488 | stack - 0x298 | stack - 0x358 | stack - 0x4f8
  let mut v1044: u64; // d0 | d1 | stack - 0x1480 | stack - 0x290 | stack - 0x390 | stack - 0x4f0
  let mut v1045: u64; // q0 | q1 | stack - 0x1478 | stack - 0x288 | stack - 0x388 | stack - 0x4e8
  let mut v1046: u64; // d0 | d1 | stack - 0x1470 | stack - 0x280 | stack - 0x380 | stack - 0x4e0
  let mut v1047: u64; // q0 | q1 | stack - 0x1468 | stack - 0x278 | stack - 0x378 | stack - 0x4d8
  let mut v1048: u64; // d0 | d1 | stack - 0x1460 | stack - 0x270 | stack - 0x3b0 | stack - 0x4d0
  let mut v1049: u64; // q0 | q1 | stack - 0x1458 | stack - 0x268 | stack - 0x3a8 | stack - 0x4c8
  let mut v1050: u64; // d0 | d1 | stack - 0x1450 | stack - 0x260 | stack - 0x3a0 | stack - 0x4c0
  let mut v1051: u64; // q0 | q1 | stack - 0x1448 | stack - 0x258 | stack - 0x398 | stack - 0x4b8
  let mut v1052: u64; // d0 | d1 | stack - 0x1440 | stack - 0x250 | stack - 0x3d0 | stack - 0x4b0
  let mut v1053: u64; // q0 | q1 | stack - 0x1438 | stack - 0x248 | stack - 0x3c8 | stack - 0x4a8
  let mut v1054: u64; // d0 | d1 | stack - 0x1430 | stack - 0x240 | stack - 0x3c0 | stack - 0x4a0
  let mut v1055: u64; // q0 | q1 | stack - 0x1428 | stack - 0x238 | stack - 0x3b8 | stack - 0x498
  let mut v1056: u64; // d0 | d1 | stack - 0x1420 | stack - 0x230 | stack - 0x3f0 | stack - 0x490
  let mut v1057: u64; // q0 | q1 | stack - 0x1418 | stack - 0x228 | stack - 0x3e8 | stack - 0x488
  let mut v1058: u64; // d0 | d1 | stack - 0x1410 | stack - 0x220 | stack - 0x3e0 | stack - 0x480
  let mut v1059: u64; // q0 | q1 | stack - 0x1408 | stack - 0x218 | stack - 0x3d8 | stack - 0x478
  let mut v1060: u64; // d0 | d1 | stack - 0x1400 | stack - 0x210 | stack - 0x410 | stack - 0x470
  let mut v1061: u64; // q0 | q1 | stack - 0x13f8 | stack - 0x208 | stack - 0x408 | stack - 0x468
  let mut v1062: u64; // d0 | d1 | stack - 0x13f0 | stack - 0x200 | stack - 0x400 | stack - 0x460
  let mut v1063: u64; // q0 | q1 | stack - 0x13e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x458
  let mut v1064: u64; // d0 | stack - 0x13e0 | stack - 0x1f0 | stack - 0x430 | stack - 0x450
  let mut v1065: u64; // q0 | stack - 0x13d8 | stack - 0x1e8 | stack - 0x428 | stack - 0x448
  let mut v1066: u64; // d1 | stack - 0x13d0 | stack - 0x1e0 | stack - 0x420 | stack - 0x440
  let mut v1067: u64; // q1 | stack - 0x13c8 | stack - 0x1d8 | stack - 0x418 | stack - 0x438
  let mut v1068: u64; // d0 | stack - 0x13e0 | stack - 0x1620 | stack - 0x1f0 | stack - 0x430 | stack - 0x450 | stack - 0x690
  let mut v1069: u64; // q0 | stack - 0x13d8 | stack - 0x1618 | stack - 0x1e8 | stack - 0x428 | stack - 0x448 | stack - 0x688
  let mut v1070: u64; // d1 | stack - 0x13d0 | stack - 0x1610 | stack - 0x1e0 | stack - 0x420 | stack - 0x440 | stack - 0x680
  let mut v1071: u64; // q1 | stack - 0x13c8 | stack - 0x1608 | stack - 0x1d8 | stack - 0x418 | stack - 0x438 | stack - 0x678
  let mut v1072: u64; // d0 | d1 | stack - 0x1400 | stack - 0x1600 | stack - 0x210 | stack - 0x410 | stack - 0x470 | stack - 0x670
  let mut v1073: u64; // q0 | q1 | stack - 0x13f8 | stack - 0x15f8 | stack - 0x208 | stack - 0x408 | stack - 0x468 | stack - 0x668
  let mut v1074: u64; // d0 | d1 | stack - 0x13f0 | stack - 0x15f0 | stack - 0x200 | stack - 0x400 | stack - 0x460 | stack - 0x660
  let mut v1075: u64; // q0 | q1 | stack - 0x13e8 | stack - 0x15e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x458 | stack - 0x658
  let mut v1076: u64; // d0 | d1 | stack - 0x1420 | stack - 0x15e0 | stack - 0x230 | stack - 0x3f0 | stack - 0x490 | stack - 0x650
  let mut v1077: u64; // q0 | q1 | stack - 0x1418 | stack - 0x15d8 | stack - 0x228 | stack - 0x3e8 | stack - 0x488 | stack - 0x648
  let mut v1078: u64; // d0 | d1 | stack - 0x1410 | stack - 0x15d0 | stack - 0x220 | stack - 0x3e0 | stack - 0x480 | stack - 0x640
  let mut v1079: u64; // q0 | q1 | stack - 0x1408 | stack - 0x15c8 | stack - 0x218 | stack - 0x3d8 | stack - 0x478 | stack - 0x638
  let mut v1080: u64; // d0 | d1 | stack - 0x1440 | stack - 0x15c0 | stack - 0x250 | stack - 0x3d0 | stack - 0x4b0 | stack - 0x630
  let mut v1081: u64; // q0 | q1 | stack - 0x1438 | stack - 0x15b8 | stack - 0x248 | stack - 0x3c8 | stack - 0x4a8 | stack - 0x628
  let mut v1082: u64; // d0 | d1 | stack - 0x1430 | stack - 0x15b0 | stack - 0x240 | stack - 0x3c0 | stack - 0x4a0 | stack - 0x620
  let mut v1083: u64; // q0 | q1 | stack - 0x1428 | stack - 0x15a8 | stack - 0x238 | stack - 0x3b8 | stack - 0x498 | stack - 0x618
  let mut v1084: u64; // d0 | d1 | stack - 0x1460 | stack - 0x15a0 | stack - 0x270 | stack - 0x3b0 | stack - 0x4d0 | stack - 0x610
  let mut v1085: u64; // q0 | q1 | stack - 0x1458 | stack - 0x1598 | stack - 0x268 | stack - 0x3a8 | stack - 0x4c8 | stack - 0x608
  let mut v1086: u64; // d0 | d1 | stack - 0x1450 | stack - 0x1590 | stack - 0x260 | stack - 0x3a0 | stack - 0x4c0 | stack - 0x600
  let mut v1087: u64; // q0 | q1 | stack - 0x1448 | stack - 0x1588 | stack - 0x258 | stack - 0x398 | stack - 0x4b8 | stack - 0x5f8
  let mut v1088: u64; // d0 | d1 | stack - 0x1480 | stack - 0x1580 | stack - 0x290 | stack - 0x390 | stack - 0x4f0 | stack - 0x5f0
  let mut v1089: u64; // q0 | q1 | stack - 0x1478 | stack - 0x1578 | stack - 0x288 | stack - 0x388 | stack - 0x4e8 | stack - 0x5e8
  let mut v1090: u64; // d0 | d1 | stack - 0x1470 | stack - 0x1570 | stack - 0x280 | stack - 0x380 | stack - 0x4e0 | stack - 0x5e0
  let mut v1091: u64; // q0 | q1 | stack - 0x1468 | stack - 0x1568 | stack - 0x278 | stack - 0x378 | stack - 0x4d8 | stack - 0x5d8
  let mut v1092: u64; // d0 | stack - 0x14a0 | stack - 0x1560 | stack - 0x2b0 | stack - 0x370 | stack - 0x510 | stack - 0x5d0
  let mut v1093: u64; // q0 | stack - 0x1498 | stack - 0x1558 | stack - 0x2a8 | stack - 0x368 | stack - 0x508 | stack - 0x5c8
  let mut v1094: u64; // d1 | stack - 0x1490 | stack - 0x1550 | stack - 0x2a0 | stack - 0x360 | stack - 0x500 | stack - 0x5c0
  let mut v1095: u64; // q1 | stack - 0x1488 | stack - 0x1548 | stack - 0x298 | stack - 0x358 | stack - 0x4f8 | stack - 0x5b8
  let mut v1096: u64; // d0 | stack - 0x14c0 | stack - 0x1540 | stack - 0x2d0 | stack - 0x350 | stack - 0x530 | stack - 0x5b0
  let mut v1097: u64; // q0 | stack - 0x14b8 | stack - 0x1538 | stack - 0x2c8 | stack - 0x348 | stack - 0x528 | stack - 0x5a8
  let mut v1098: u64; // d1 | stack - 0x14b0 | stack - 0x1530 | stack - 0x2c0 | stack - 0x340 | stack - 0x520 | stack - 0x5a0
  let mut v1099: u64; // q1 | stack - 0x14a8 | stack - 0x1528 | stack - 0x2b8 | stack - 0x338 | stack - 0x518 | stack - 0x598
  let mut v1100: u64; // d0 | stack - 0x14e0 | stack - 0x1520 | stack - 0x2f0 | stack - 0x330 | stack - 0x550 | stack - 0x590
  let mut v1101: u64; // q0 | stack - 0x14d8 | stack - 0x1518 | stack - 0x2e8 | stack - 0x328 | stack - 0x548 | stack - 0x588
  let mut v1102: u64; // d1 | stack - 0x14d0 | stack - 0x1510 | stack - 0x2e0 | stack - 0x320 | stack - 0x540 | stack - 0x580
  let mut v1103: u64; // q1 | stack - 0x14c8 | stack - 0x1508 | stack - 0x2d8 | stack - 0x318 | stack - 0x538 | stack - 0x578
  let mut v1104: u64; // d0 | stack - 0x1500 | stack - 0x310 | stack - 0x570
  let mut v1105: u64; // q0 | stack - 0x14f8 | stack - 0x308 | stack - 0x568
  let mut v1106: u64; // d1 | stack - 0x14f0 | stack - 0x300 | stack - 0x560
  let mut v1107: u64; // q1 | stack - 0x14e8 | stack - 0x2f8 | stack - 0x558
  let mut v1108: u64; // d0 | stack - 0x14e0 | stack - 0x1520 | stack - 0x2f0 | stack - 0x330 | stack - 0x550 | stack - 0x590
  let mut v1109: u64; // q0 | stack - 0x14d8 | stack - 0x1518 | stack - 0x2e8 | stack - 0x328 | stack - 0x548 | stack - 0x588
  let mut v1110: u64; // d1 | stack - 0x14d0 | stack - 0x1510 | stack - 0x2e0 | stack - 0x320 | stack - 0x540 | stack - 0x580
  let mut v1111: u64; // q1 | stack - 0x14c8 | stack - 0x1508 | stack - 0x2d8 | stack - 0x318 | stack - 0x538 | stack - 0x578
  let mut v1112: u64; // d0 | stack - 0x14c0 | stack - 0x1540 | stack - 0x2d0 | stack - 0x350 | stack - 0x530 | stack - 0x5b0
  let mut v1113: u64; // q0 | stack - 0x14b8 | stack - 0x1538 | stack - 0x2c8 | stack - 0x348 | stack - 0x528 | stack - 0x5a8
  let mut v1114: u64; // d1 | stack - 0x14b0 | stack - 0x1530 | stack - 0x2c0 | stack - 0x340 | stack - 0x520 | stack - 0x5a0
  let mut v1115: u64; // q1 | stack - 0x14a8 | stack - 0x1528 | stack - 0x2b8 | stack - 0x338 | stack - 0x518 | stack - 0x598
  let mut v1116: u64; // d0 | stack - 0x14a0 | stack - 0x1560 | stack - 0x2b0 | stack - 0x370 | stack - 0x510 | stack - 0x5d0
  let mut v1117: u64; // q0 | stack - 0x1498 | stack - 0x1558 | stack - 0x2a8 | stack - 0x368 | stack - 0x508 | stack - 0x5c8
  let mut v1118: u64; // d1 | stack - 0x1490 | stack - 0x1550 | stack - 0x2a0 | stack - 0x360 | stack - 0x500 | stack - 0x5c0
  let mut v1119: u64; // q1 | stack - 0x1488 | stack - 0x1548 | stack - 0x298 | stack - 0x358 | stack - 0x4f8 | stack - 0x5b8
  let mut v1120: u64; // d0 | d1 | stack - 0x1480 | stack - 0x1580 | stack - 0x290 | stack - 0x390 | stack - 0x4f0 | stack - 0x5f0
  let mut v1121: u64; // q0 | q1 | stack - 0x1478 | stack - 0x1578 | stack - 0x288 | stack - 0x388 | stack - 0x4e8 | stack - 0x5e8
  let mut v1122: u64; // d0 | d1 | stack - 0x1470 | stack - 0x1570 | stack - 0x280 | stack - 0x380 | stack - 0x4e0 | stack - 0x5e0
  let mut v1123: u64; // q0 | q1 | stack - 0x1468 | stack - 0x1568 | stack - 0x278 | stack - 0x378 | stack - 0x4d8 | stack - 0x5d8
  let mut v1124: u64; // d0 | d1 | stack - 0x1460 | stack - 0x15a0 | stack - 0x270 | stack - 0x3b0 | stack - 0x4d0 | stack - 0x610
  let mut v1125: u64; // q0 | q1 | stack - 0x1458 | stack - 0x1598 | stack - 0x268 | stack - 0x3a8 | stack - 0x4c8 | stack - 0x608
  let mut v1126: u64; // d0 | d1 | stack - 0x1450 | stack - 0x1590 | stack - 0x260 | stack - 0x3a0 | stack - 0x4c0 | stack - 0x600
  let mut v1127: u64; // q0 | q1 | stack - 0x1448 | stack - 0x1588 | stack - 0x258 | stack - 0x398 | stack - 0x4b8 | stack - 0x5f8
  let mut v1128: u64; // d0 | d1 | stack - 0x1440 | stack - 0x15c0 | stack - 0x250 | stack - 0x3d0 | stack - 0x4b0 | stack - 0x630
  let mut v1129: u64; // q0 | q1 | stack - 0x1438 | stack - 0x15b8 | stack - 0x248 | stack - 0x3c8 | stack - 0x4a8 | stack - 0x628
  let mut v1130: u64; // d0 | d1 | stack - 0x1430 | stack - 0x15b0 | stack - 0x240 | stack - 0x3c0 | stack - 0x4a0 | stack - 0x620
  let mut v1131: u64; // q0 | q1 | stack - 0x1428 | stack - 0x15a8 | stack - 0x238 | stack - 0x3b8 | stack - 0x498 | stack - 0x618
  let mut v1132: u64; // d0 | d1 | stack - 0x1420 | stack - 0x15e0 | stack - 0x230 | stack - 0x3f0 | stack - 0x490 | stack - 0x650
  let mut v1133: u64; // q0 | q1 | stack - 0x1418 | stack - 0x15d8 | stack - 0x228 | stack - 0x3e8 | stack - 0x488 | stack - 0x648
  let mut v1134: u64; // d0 | d1 | stack - 0x1410 | stack - 0x15d0 | stack - 0x220 | stack - 0x3e0 | stack - 0x480 | stack - 0x640
  let mut v1135: u64; // q0 | q1 | stack - 0x1408 | stack - 0x15c8 | stack - 0x218 | stack - 0x3d8 | stack - 0x478 | stack - 0x638
  let mut v1136: u64; // d0 | d1 | stack - 0x1400 | stack - 0x1600 | stack - 0x210 | stack - 0x410 | stack - 0x470 | stack - 0x670
  let mut v1137: u64; // q0 | q1 | stack - 0x13f8 | stack - 0x15f8 | stack - 0x208 | stack - 0x408 | stack - 0x468 | stack - 0x668
  let mut v1138: u64; // d0 | d1 | stack - 0x13f0 | stack - 0x15f0 | stack - 0x200 | stack - 0x400 | stack - 0x460 | stack - 0x660
  let mut v1139: u64; // q0 | q1 | stack - 0x13e8 | stack - 0x15e8 | stack - 0x1f8 | stack - 0x3f8 | stack - 0x458 | stack - 0x658
  let mut v1140: u64; // d0 | stack - 0x13e0 | stack - 0x1620 | stack - 0x1f0 | stack - 0x430 | stack - 0x450 | stack - 0x690
  let mut v1141: u64; // q0 | stack - 0x13d8 | stack - 0x1618 | stack - 0x1e8 | stack - 0x428 | stack - 0x448 | stack - 0x688
  let mut v1142: u64; // d1 | stack - 0x13d0 | stack - 0x1610 | stack - 0x1e0 | stack - 0x420 | stack - 0x440 | stack - 0x680
  let mut v1143: u64; // q1 | stack - 0x13c8 | stack - 0x1608 | stack - 0x1d8 | stack - 0x418 | stack - 0x438 | stack - 0x678
  let mut v1144: [u8; 16]; // d0 | q0 | stack - 0x1370 | stack - 0x1d0
  let mut v1145: [u8; 16]; // d1 | q1 | stack - 0x1c0
  let mut v1146: u64; // d0 | stack - 0x1350 | stack - 0x1660 | stack - 0x1b0 | stack - 0x6d0 | stack - 0xc30 | stack - 0xd60
  let mut v1147: u64; // q0 | stack - 0x1348 | stack - 0x1658 | stack - 0x1a8 | stack - 0x6c8 | stack - 0xc28 | stack - 0xd58
  let mut v1148: u64; // d1 | stack - 0x1340 | stack - 0x1650 | stack - 0x1a0 | stack - 0x6c0 | stack - 0xc20 | stack - 0xd50
  let mut v1149: u64; // q1 | stack - 0x1338 | stack - 0x1648 | stack - 0x198 | stack - 0x6b8 | stack - 0xc18 | stack - 0xd48
  let mut v1150: u64; // d0 | stack - 0x1330 | stack - 0x1680 | stack - 0x190 | stack - 0x6f0 | stack - 0xc10 | stack - 0xd80
  let mut v1151: u64; // q0 | stack - 0x1328 | stack - 0x1678 | stack - 0x188 | stack - 0x6e8 | stack - 0xc08 | stack - 0xd78
  let mut v1152: u64; // d1 | stack - 0x1320 | stack - 0x1670 | stack - 0x180 | stack - 0x6e0 | stack - 0xc00 | stack - 0xd70
  let mut v1153: u64; // q1 | stack - 0x1318 | stack - 0x1668 | stack - 0x178 | stack - 0x6d8 | stack - 0xbf8 | stack - 0xd68
  let mut v1154: u64; // d0 | stack - 0x1310 | stack - 0x16a0 | stack - 0x170 | stack - 0x710 | stack - 0xbf0 | stack - 0xda0
  let mut v1155: u64; // q0 | stack - 0x1308 | stack - 0x168 | stack - 0x1698 | stack - 0x708 | stack - 0xbe8 | stack - 0xd98
  let mut v1156: u64; // d1 | stack - 0x1300 | stack - 0x160 | stack - 0x1690 | stack - 0x700 | stack - 0xbe0 | stack - 0xd90
  let mut v1157: u64; // q1 | stack - 0x12f8 | stack - 0x158 | stack - 0x1688 | stack - 0x6f8 | stack - 0xbd8 | stack - 0xd88
  let mut v1158: u64; // d0 | stack - 0x12f0 | stack - 0x150 | stack - 0x16c0 | stack - 0x730 | stack - 0xbd0 | stack - 0xdc0
  let mut v1159: u64; // q0 | stack - 0x12e8 | stack - 0x148 | stack - 0x16b8 | stack - 0x728 | stack - 0xbc8 | stack - 0xdb8
  let mut v1160: u64; // d1 | stack - 0x12e0 | stack - 0x140 | stack - 0x16b0 | stack - 0x720 | stack - 0xbc0 | stack - 0xdb0
  let mut v1161: u64; // q1 | stack - 0x12d8 | stack - 0x138 | stack - 0x16a8 | stack - 0x718 | stack - 0xbb8 | stack - 0xda8
  let mut v1162: u64; // d0 | stack - 0x12d0 | stack - 0x130 | stack - 0x16e0 | stack - 0x750 | stack - 0xbb0 | stack - 0xde0
  let mut v1163: u64; // q0 | stack - 0x128 | stack - 0x12c8 | stack - 0x16d8 | stack - 0x748 | stack - 0xba8 | stack - 0xdd8
  let mut v1164: u64; // d1 | stack - 0x120 | stack - 0x12c0 | stack - 0x16d0 | stack - 0x740 | stack - 0xba0 | stack - 0xdd0
  let mut v1165: u64; // q1 | stack - 0x118 | stack - 0x12b8 | stack - 0x16c8 | stack - 0x738 | stack - 0xb98 | stack - 0xdc8
  let mut v1166: u64; // d0 | stack - 0x110 | stack - 0x12b0 | stack - 0x1700 | stack - 0x770 | stack - 0xb90 | stack - 0xe00
  let mut v1167: u64; // q0 | stack - 0x108 | stack - 0x12a8 | stack - 0x16f8 | stack - 0x768 | stack - 0xb88 | stack - 0xdf8
  let mut v1168: u64; // d1 | stack - 0x100 | stack - 0x12a0 | stack - 0x16f0 | stack - 0x760 | stack - 0xb80 | stack - 0xdf0
  let mut v1169: u64; // q1 | stack - 0x1298 | stack - 0x16e8 | stack - 0x758 | stack - 0xb78 | stack - 0xde8 | stack - 0xf8
  let mut v1170: u64; // d0 | stack - 0x1290 | stack - 0x1720 | stack - 0x790 | stack - 0xb70 | stack - 0xe20 | stack - 0xf0
  let mut v1171: u64; // q0 | stack - 0x1288 | stack - 0x1718 | stack - 0x788 | stack - 0xb68 | stack - 0xe18 | stack - 0xe8
  let mut v1172: u64; // d1 | stack - 0x1280 | stack - 0x1710 | stack - 0x780 | stack - 0xb60 | stack - 0xe0 | stack - 0xe10
  let mut v1173: u64; // q1 | stack - 0x1278 | stack - 0x1708 | stack - 0x778 | stack - 0xb58 | stack - 0xd8 | stack - 0xe08
  let mut v1174: u64; // d0 | stack - 0x1270 | stack - 0x1740 | stack - 0x7b0 | stack - 0xb50 | stack - 0xd0 | stack - 0xe40
  let mut v1175: u64; // q0 | stack - 0x1268 | stack - 0x1738 | stack - 0x7a8 | stack - 0xb48 | stack - 0xc8 | stack - 0xe38
  let mut v1176: u64; // d1 | stack - 0x1260 | stack - 0x1730 | stack - 0x7a0 | stack - 0xb40 | stack - 0xc0 | stack - 0xe30
  let mut v1177: u64; // q1 | stack - 0x1258 | stack - 0x1728 | stack - 0x798 | stack - 0xb38 | stack - 0xb8 | stack - 0xe28
  let mut v1178: u64; // d0 | stack - 0x1250 | stack - 0x1db0 | stack - 0xb0 | stack - 0xb30 | stack - 0xef0
  let mut v1179: u64; // q0 | stack - 0x1248 | stack - 0x1da8 | stack - 0xa8 | stack - 0xb28 | stack - 0xee8
  let mut v1180: *mut [u8; 16]; // d1 | stack - 0x1240 | stack - 0x17e0 | stack - 0x1da0 | stack - 0xa0 | stack - 0xb20 | stack - 0xee0
  let mut v1181: u64; // q1 | stack - 0x1238 | stack - 0x17d8 | stack - 0x1d98 | stack - 0x98 | stack - 0xb18 | stack - 0xed8
  let mut v1182: *mut [u8; 16]; // d0 | stack - 0x1230 | stack - 0x17d0 | stack - 0x90 | stack - 0xb10 | stack - 0xd20 | stack - 0xed0
  let mut v1183: u64; // q0 | stack - 0x1228 | stack - 0x17c8 | stack - 0x88 | stack - 0xb08 | stack - 0xd18 | stack - 0xec8
  let mut v1184: *mut [u8; 16]; // d1 | stack - 0x1220 | stack - 0x17c0 | stack - 0x80 | stack - 0xb00 | stack - 0xd10 | stack - 0xec0
  let mut v1185: u64; // q1 | stack - 0x1218 | stack - 0x17b8 | stack - 0x78 | stack - 0xaf8 | stack - 0xd08 | stack - 0xeb8
  
  v687 = 0;
  v248 = 0;
  if *((a1 as i64 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6cc8);
// label_1053c8b58:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
// label_1053c8b64:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_1053c8b70:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4e0);
  }
  else {
    *((a1 as i64 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v123 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
    if v123 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1053c8b58 */ panic!("kuna: unstructured goto to label_1053c8b58");
    }
    *v123 = 1;
    v123[2] = 0;
    v238 = dat_1098acb00;
    *(&mut v123[3] as *mut [u8; 16]) = dat_1098acaf0;
    *(&mut v123[5] as *mut [u8; 16]) = v238;
    v238 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundeduECsd3o7nXBhynO_6thread();
    v128 = *((a1 as i64 + 0x30) as *mut i64);
    v123[1] = 2;
    v136 = *((a1 as i64 + 0x40) as *mut i64);
    if v136 == v128 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArceEE8grow_oneCsd3o7nXBhynO_6thread((a1 as i64 + 0x30) as *mut i64);
    }
    v126 = (*((a1 as i64 + 0x38) as *mut i64) + v136 * 0x10) as *mut u64;
    *v126 = v123 as u64;
    v126[1] = SUB168(v238,0);
    *((a1 as i64 + 0x40) as *mut i64) = v136 + 1;
    v239 = __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateTINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEINtNtB6_3map11MapSnapshotNtNtB8_8worktree13WorktreeLabelNtNtBR_9worktrees18WorktreeAttachmentEENCNvMs3_NtBR_10subthreadsNtB42_21SubthreadMergeTracker3new0EBR_(a0);
    __RNvMs_NtCsd3o7nXBhynO_6thread16transcript_indexNtB4_15TranscriptIndex4sync(v105,a1 as i64 + 0x18);
    *((a1 as i64 + 0x10) as *mut i64) = *((a1 as i64 + 0x10) as *mut i64) + 1;
    memcpy(v106,v105,0x450);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v124 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
    if v124 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1053c8b64 */ panic!("kuna: unstructured goto to label_1053c8b64");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v125 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4e0,8) as *mut [u8; 16];
    if v125 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1053c8b70 */ panic!("kuna: unstructured goto to label_1053c8b70");
    }
    v145._8_8_ = 1;
    v145._0_8_ = 1;
    *v125 = v145._0_16_;
    *(v125[1] as *mut u64) = 1;
    *(&mut v125[0x4d][8] as *mut u64) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v126 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x440,8) as *mut u64;
    v5._0_16_ = dat_1098b65e0;
    v145._0_16_ = dat_1098b65d0;
    v144 = v125;
    if v126 != core::ptr::null_mut__ {
      *v126 = 1;
      v126[1] = 1;
      v126[2] = 1;
      v126[0x87] = 0;
      *v124 = 1;
      v124[1] = 1;
      v124[2] = v125 as u64;
      v124[3] = v126 as u64;
      v116._0_16_ = dat_1098b65d0;
      v249._0_16_ = dat_1098b65e0;
      v250._0_16_ = dat_1098b65d0;
      v251._0_16_ = dat_1098b65e0;
      v252._0_16_ = dat_1098b65d0;
      v253._0_16_ = dat_1098b65e0;
      v255._0_16_ = dat_1098b65e0;
      v254._0_16_ = dat_1098b65d0;
      v257._0_16_ = dat_1098b65e0;
      v256._0_16_ = dat_1098b65d0;
      v259 = 0;
      v258 = v124;
      v117._0_16_ = dat_1098b65d0;
      v260._0_16_ = dat_1098b65e0;
      v118._0_16_ = dat_1098b65d0;
      v261._0_16_ = dat_1098b65e0;
      if v107[0] == 0 {
        v109 = 0x1 as *mut [u8; 16];
        if v247 == core::ptr::null_mut__ {
          v109 = 0x2 as *mut [u8; 16];
        }
// label_1053c6ca0:
        v291 = 0;
        v290 = v108 as *mut [u8; 16];
        v289 = ((v247 as u64) >> 8) as [u8; 7];
        v288 = v247 as u8;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2D_(&mut v109);
        memcpy(v110,&mut v109,0x120);
        v273 = v106;
// label_1053c6cec:
        loop {
          loop {
            if ((v119 == 0 || (v125 = (&mut v111)[v119 as u64 * 2], *(*v125 as *mut i64) != 1)) || (v131 = *(&mut (&mut v119)[v119 as u64 * 4] as *mut u64), *(v125[1] as *mut u32) <= v131)) {
              /* kuna: unstructured goto to label_1053c6ff4 */ panic!("kuna: unstructured goto to label_1053c6ff4");
            }
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE4nextB2D_(v110);
            v122 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17anchor_is_visible(v273,&mut v125[v131 * 0x7f + 0x75]);
            if !(v122 == 0) {
              break;
            }
          }
          v280 = *(v125[v131 * 0x7f + 0x79] as *mut u64);
          v281 = *(&mut v125[v131 * 0x7f + 0x79][8] as *mut u64);
          v282 = *(v125[v131 * 0x7f + 0x7a] as *mut u64);
          v283 = *(&mut v125[v131 * 0x7f + 0x7a][8] as *mut u64);
          v284 = *(v125[v131 * 0x7f + 0x7b] as *mut u64);
          v285 = *(&mut v125[v131 * 0x7f + 0x7b][8] as *mut u64);
          v286 = *(v125[v131 * 0x7f + 0x7c] as *mut u64);
          v287 = *(&mut v125[v131 * 0x7f + 0x7c][8] as *mut u64);
          v114._0_16_ = v125[v131 * 0x7f + 0x75];
          v274 = *(v125[v131 * 0x7f + 0x76] as *mut *mut [u8; 16]);
          v275 = *(&mut v125[v131 * 0x7f + 0x76][8] as *mut u64);
          v276 = *(v125[v131 * 0x7f + 0x77] as *mut u64);
          v277 = *(&mut v125[v131 * 0x7f + 0x77][8] as *mut u64);
          v278 = *(v125[v131 * 0x7f + 0x78] as *mut u64);
          v279 = *(&mut v125[v131 * 0x7f + 0x78][8] as *mut u64);
          v132 = *(v125[v131 * 0x7f + 2] as *mut u64);
          if !(0xf <= v132) {
            break;
          }
        }
        v128 = v132 - 3;
        if v132 <= 2 {
          v128 = 10;
        }
        if v128 != 8 { // branch-flip
          if v128 != 7 {
            /* kuna: unstructured goto to label_1053c6cec */ panic!("kuna: unstructured goto to label_1053c6cec");
          }
          v3 = v125[v131 * 0x7f + 0xe][8] & 1 == 0;
          if !v3 {
            v113[0] = *(&mut v125[v131 * 0x7f + 0xe][9] as *mut *mut [u8; 16]);
            v113[1] = *(&mut v125[v131 * 0x7f + 0xf][1] as *mut *mut [u8; 16]);
          }
          v801 = *(&mut v125[v131 * 0x7f + 9][8] as *mut u64);
          v802 = *(v125[v131 * 0x7f + 10] as *mut u64);
          v803 = *(&mut v125[v131 * 0x7f + 10][8] as *mut u64);
          v804 = *(v125[v131 * 0x7f + 0xb] as *mut u64);
          v805 = *(&mut v125[v131 * 0x7f + 0xb][8] as *mut u64);
          v806 = *(v125[v131 * 0x7f + 0xc] as *mut u64);
          v807 = *(&mut v125[v131 * 0x7f + 0xc][8] as *mut u64);
          v808 = *(v125[v131 * 0x7f + 0xd] as *mut u64);
          v115 = *(&mut v125[v131 * 0x7f + 5][8] as *mut *mut [u8; 16]);
          v796 = *(v125[v131 * 0x7f + 6] as *mut i64);
          v797 = *(&mut v125[v131 * 0x7f + 6][8] as *mut *mut [u8; 16]);
          v798 = *(v125[v131 * 0x7f + 7] as *mut u64);
          v799._0_16_ = *(&mut v125[v131 * 0x7f + 7][8] as *mut [u8; 16]);
          v800._0_16_ = *(&mut v125[v131 * 0x7f + 8][8] as *mut [u8; 16]);
          v128 = -1;
        }
        else {
          v3 = v125[v131 * 0x7f + 0x10][0] & 1 == 0;
          if !v3 {
            v113[0] = *(&mut v125[v131 * 0x7f + 0x10][1] as *mut *mut [u8; 16]);
            v113[1] = *(&mut v125[v131 * 0x7f + 0x10][9] as *mut *mut [u8; 16]);
          }
          v801 = *(v125[v131 * 0x7f + 0xb] as *mut u64);
          v802 = *(&mut v125[v131 * 0x7f + 0xb][8] as *mut u64);
          v803 = *(v125[v131 * 0x7f + 0xc] as *mut u64);
          v804 = *(&mut v125[v131 * 0x7f + 0xc][8] as *mut u64);
          v805 = *(v125[v131 * 0x7f + 0xd] as *mut u64);
          v806 = *(&mut v125[v131 * 0x7f + 0xd][8] as *mut u64);
          v807 = *(v125[v131 * 0x7f + 0xe] as *mut u64);
          v808 = *(&mut v125[v131 * 0x7f + 0xe][8] as *mut u64);
          v115 = *(v125[v131 * 0x7f + 7] as *mut *mut [u8; 16]);
          v796 = *(&mut v125[v131 * 0x7f + 7][8] as *mut i64);
          v797 = *(v125[v131 * 0x7f + 8] as *mut *mut [u8; 16]);
          v798 = *(&mut v125[v131 * 0x7f + 8][8] as *mut u64);
          v799._0_16_ = v125[v131 * 0x7f + 9];
          v800._0_16_ = v125[v131 * 0x7f + 10];
          v244 = *(&mut v125[v131 * 0x7f + 6][8] as *mut i64);
          if v244 != 0 { // branch-flip
            v128 = *(v125[v131 * 0x7f + 6] as *mut i64);
            v144 = (v244 * 0x68) as *mut [u8; 16];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v125 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v144,8) as *mut [u8; 16];
            if v125 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v144); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v128 += 0x40;
            v243 = v125;
            v136 = v244;
            loop {
              v294 = ((*((v128 + -0x20) as *mut u64) as u64) >> 8) as [u8; 7];
              v293 = *((v128 + -0x20) as *mut u64) as u8;
              v296 = ((*((v128 + -0x18) as *mut u64) as u64) >> 8) as [u8; 7];
              v295 = *((v128 + -0x18) as *mut u64) as u8;
              v168 = *((v128 + -0x10) as *mut [u8; 16]);
              v300 = SUB167(v168,9);
              v299 = SUB161(v168,8);
              v298 = SUB167(v168,1);
              v297 = SUB161(v168,0);
              __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v112,v128);
              v193 = *((v128 + -0x40) as *mut u64);
              v215 = *((v128 + -0x38) as *mut u64);
              v146 = *((v128 + -0x30) as *mut u64);
              v139 = *((v128 + -0x28) as *mut u64);
              *(v125[4] as *mut u64) = CONCAT71(v301,v112);
              *(&mut v125[4][8] as *mut u64) = CONCAT71(v303,v302);
              *(v125[5] as *mut u64) = CONCAT71(v305,v304);
              *(&mut v125[5][8] as *mut u64) = CONCAT71(v307,v306);
              *(v125[6] as *mut u64) = v308;
              *(*v125 as *mut u64) = v193;
              *(&mut (*v125)[8] as *mut u64) = v215;
              *(v125[1] as *mut u64) = v146;
              *(&mut v125[1][8] as *mut u64) = v139;
              *(v125[2] as *mut u64) = CONCAT71(v294,v293);
              *(&mut v125[2][8] as *mut u64) = CONCAT71(v296,v295);
              *(v125[3] as *mut u64) = CONCAT71(v298,v297);
              *(&mut v125[3][8] as *mut u64) = CONCAT71(v300,v299);
              v125 = &mut v125[6][8] as *mut [u8; 16];
              v128 += 0x68;
              v136 -= 1;
              if !(v136 != 0) {
                break;
              }
            }
            v128 = v244;
          }
          else {
            v128 = 0;
            v243 = 0x8 as *mut [u8; 16];
          }
        }
        v310 = v280;
        v311 = v281;
        v312 = v282;
        v313 = v283;
        v314 = v284;
        v315 = v285;
        v316 = v286;
        v317 = v287;
        v298 = SUB167(v114._0_16_,1);
        v297 = SUB161(v114._0_16_,0);
        v300 = SUB167(v114._0_16_,9);
        v299 = SUB161(v114._0_16_,8);
        v301 = ((v274 as u64) >> 8) as [u8; 7];
        v112 = SUB81(v274,0);
        v303 = ((v275 as u64) >> 8) as [u8; 7];
        v302 = v275 as u8;
        v305 = ((v276 as u64) >> 8) as [u8; 7];
        v304 = v276 as u8;
        v307 = ((v277 as u64) >> 8) as [u8; 7];
        v306 = v277 as u8;
        v308 = v278;
        v309 = v279;
        v322 = v799._0_8_;
        v323 = v799._8_8_;
        v324 = v800._0_8_;
        v325 = v800._8_8_;
        v318 = v115;
        v319 = v796;
        v320 = v797;
        v321 = v798;
        v10._8_8_ = v804;
        v10._0_8_ = v803;
        v11._8_8_ = v806;
        v11._0_8_ = v805;
        v12._8_8_ = v808;
        v12._0_8_ = v807;
        v326 = v801;
        v327 = v802;
        v9._8_8_ = v113[1] as u64;
        v9._0_8_ = v113[0] as u64;
        v115 = 0x8 as *mut [u8; 16];
        if v128 != -1 {
          v115 = v243;
        }
        v136 = 0;
        if v128 != -1 {
          v136 = v244;
        }
        v796 = v115 as i64 + v136 * 0x68;
        v797 = v113 as *mut [u8; 16];
        v113[0] = a0;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCsd3o7nXBhynO_6thread10subthreads25SubthreadMergeFrontierKeyEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2p_6filter6FilterINtNtNtB2t_5slice4iter4IterBU_ENCINvMs1_BW_NtBW_21TrackedSubthreadMerge26require_attached_frontiersNCNCNvMs3_BW_NtBW_21SubthreadMergeTracker3news_00E0EEE9from_iterBY_(v114,&mut v115);
        v289 = SUB167(v114._0_16_,9);
        v288 = SUB161(v114._0_16_,8);
        v109 = SUB168(v114._0_16_,0);
        v290 = v274;
        v292 = ((v128 as u64) >> 0x20) as u32;
        v291 = v128 as u32;
        v294 = ((v243 as u64) >> 8) as [u8; 7];
        v293 = SUB81(v243,0);
        v296 = ((v244 as u64) >> 8) as [u8; 7];
        v295 = v244 as u8;
        v328 = !v3;
        __RNvMs2_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_26SubthreadMergeTrackerState6insert(v116,&mut v109,v106,v117,v118);
        /* kuna: unstructured goto to label_1053c6cec */ panic!("kuna: unstructured goto to label_1053c6cec");
      }
      if v247 == core::ptr::null_mut__ {
        v109 = core::ptr::null_mut__;
        v247 = v107;
        /* kuna: unstructured goto to label_1053c6ca0 */ panic!("kuna: unstructured goto to label_1053c6ca0");
      }
      /* kuna: unstructured goto to label_1053c8bd0 */ panic!("kuna: unstructured goto to label_1053c8bd0");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x440);
  v169 = v741._0_16_;
  v227 = v743;
  v215 = v1068;
  v32 = v1069;
  v33 = v1070;
  v34 = v1071;
  v35 = v1072;
  v36 = v1073;
  v37 = v1074;
  v38 = v1075;
  v39 = v1076;
  v40 = v1077;
  v41 = v1078;
  v42 = v1079;
  v43 = v1080;
  v44 = v1081;
  v45 = v1082;
  v46 = v1083;
  v47 = v1084;
  v48 = v1085;
  v49 = v1086;
  v50 = v1087;
  v51 = v1088;
  v52 = v1089;
  v53 = v1090;
  v54 = v1091;
  v55 = v1092;
  v56 = v1093;
  v57 = v1094;
  v58 = v1095;
  v59 = v1096;
  v60 = v1097;
  v61 = v1098;
  v62 = v1099;
  v63 = v1100;
  v64 = v1101;
  v65 = v1102;
  v66 = v1103;
  v67 = v1108;
  v68 = v1109;
  v69 = v1110;
  v70 = v1111;
  v71 = v1112;
  v72 = v1113;
  v73 = v1114;
  v74 = v1115;
  v75 = v1116;
  v76 = v1117;
  v77 = v1118;
  v78 = v1119;
  v79 = v1120;
  v80 = v1121;
  v81 = v1122;
  v82 = v1123;
  v83 = v1124;
  v84 = v1125;
  v85 = v1126;
  v86 = v1127;
  v87 = v1128;
  v88 = v1129;
  v89 = v1130;
  v90 = v1131;
  v91 = v1132;
  v92 = v1133;
  v93 = v1134;
  v94 = v1135;
  v95 = v1136;
  v96 = v1137;
  v97 = v1138;
  v98 = v1139;
  v99 = v1140;
  v100 = v1141;
  v101 = v1142;
  v102 = v1143;
// label_1053c8b88:
  v1143 = v102;
  v1142 = v101;
  v1141 = v100;
  v1140 = v99;
  v1139 = v98;
  v1138 = v97;
  v1137 = v96;
  v1136 = v95;
  v1135 = v94;
  v1134 = v93;
  v1133 = v92;
  v1132 = v91;
  v1131 = v90;
  v1130 = v89;
  v1129 = v88;
  v1128 = v87;
  v1127 = v86;
  v1126 = v85;
  v1125 = v84;
  v1124 = v83;
  v1123 = v82;
  v1122 = v81;
  v1121 = v80;
  v1120 = v79;
  v1119 = v78;
  v1118 = v77;
  v1117 = v76;
  v1116 = v75;
  v1115 = v74;
  v1114 = v73;
  v1113 = v72;
  v1112 = v71;
  v1111 = v70;
  v1110 = v69;
  v1109 = v68;
  v1108 = v67;
  v1103 = v66;
  v1102 = v65;
  v1101 = v64;
  v1100 = v63;
  v1099 = v62;
  v1098 = v61;
  v1097 = v60;
  v1096 = v59;
  v1095 = v58;
  v1094 = v57;
  v1093 = v56;
  v1092 = v55;
  v1091 = v54;
  v1090 = v53;
  v1089 = v52;
  v1088 = v51;
  v1087 = v50;
  v1086 = v49;
  v1085 = v48;
  v1084 = v47;
  v1083 = v46;
  v1082 = v45;
  v1081 = v44;
  v1080 = v43;
  v1079 = v42;
  v1078 = v41;
  v1077 = v40;
  v1076 = v39;
  v1075 = v38;
  v1074 = v37;
  v1073 = v36;
  v1072 = v35;
  v1071 = v34;
  v1070 = v33;
  v1069 = v32;
  v1068 = v215;
  v743 = v227;
  v741._0_16_ = v169;
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098b72a0);
  /* kuna: unstructured goto to label_1053c8b94 */ panic!("kuna: unstructured goto to label_1053c8b94");
// label_1053c87a0:
  while v128 != 0 {
    while v144 == core::ptr::null_mut__ {
      v143 = &mut v141[1];
      v136 = *v141;
      v138 = &mut v138[-0x68];
      v144 = (CONCAT17(-(0 <= v136),CONCAT16(-(b'\0' <= (((v136 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v136 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v136 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v136 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v136 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v136 as u64) >> 8) as u8)),-(b'\0' <= (v136 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
      v141 = v143;
    }
    v131 = ((v144 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v144 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
    v131 = (v131 & 0xffff0000ffff0000) >> 0x10 | (v131 & 0xffff0000ffff) << 0x10;
    v122 = ((LZCOUNT(v131 >> 0x20 | v131 << 0x20) as u64) >> 3) as i32;
    if 2 <= (v138[-v122 as i64 * 0xd + -1] as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v138[-v122 as i64 * 0xd + -5],v138[-v122 as i64 * 0xd + -1] << 5,8);
    }
    v144 = (&mut v144[-1][0xf] as u64 & v144 as u64) as *mut [u8; 16];
    v128 -= 1;
  }
// label_1053c8808:
  if (v146 != 0 && (v135 != core::ptr::null_mut__)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,v135,v139);
  }
  v141 = *(v127[0xac] as *mut *mut i64);
  if v141 != core::ptr::null_mut__ {
    v128 = v141[5];
    loop {
      if v128 == 0x3fffffffffffffff {
        /* kuna: unstructured goto to label_1053c8b30 */ panic!("kuna: unstructured goto to label_1053c8b30");
      }
      v120 = v128 + 1;
      v136 = v141[5];
      v3 = v136 != v128;
      v128 = v136;
      if !(v3) {
        break;
      }
    }
    v141[5] = v120;
    v136 = *v141;
    *v141 = v136 + 1;
    v23 = v110._0_16_;
    v125 = v111;
    v168 = v263._0_16_;
    v146 = v264;
    v139 = v265;
    v193 = v266;
    v24 = v114._0_16_;
    v2 = v274;
    v215 = v275;
    v161 = v109;
    v25 = v290;
    v26 = v741._0_16_;
    v27 = v743;
    v28 = v115;
    v128 = v796;
    v29 = v797;
    v30 = v798;
    v31 = v1068;
    v32 = v1069;
    v33 = v1070;
    v34 = v1071;
    v35 = v1072;
    v36 = v1073;
    v37 = v1074;
    v38 = v1075;
    v39 = v1076;
    v40 = v1077;
    v41 = v1078;
    v42 = v1079;
    v43 = v1080;
    v44 = v1081;
    v45 = v1082;
    v46 = v1083;
    v47 = v1084;
    v48 = v1085;
    v49 = v1086;
    v50 = v1087;
    v51 = v1088;
    v52 = v1089;
    v53 = v1090;
    v54 = v1091;
    v55 = v1092;
    v56 = v1093;
    v57 = v1094;
    v58 = v1095;
    v59 = v1096;
    v60 = v1097;
    v61 = v1098;
    v62 = v1099;
    v63 = v1100;
    v64 = v1101;
    v65 = v1102;
    v66 = v1103;
    v67 = v1108;
    v68 = v1109;
    v69 = v1110;
    v70 = v1111;
    v71 = v1112;
    v72 = v1113;
    v73 = v1114;
    v74 = v1115;
    v75 = v1116;
    v76 = v1117;
    v77 = v1118;
    v78 = v1119;
    v79 = v1120;
    v80 = v1121;
    v81 = v1122;
    v82 = v1123;
    v83 = v1124;
    v84 = v1125;
    v85 = v1126;
    v86 = v1127;
    v87 = v1128;
    v88 = v1129;
    v89 = v1130;
    v90 = v1131;
    v91 = v1132;
    v92 = v1133;
    v93 = v1134;
    v94 = v1135;
    v95 = v1136;
    v96 = v1137;
    v97 = v1138;
    v98 = v1139;
    v99 = v1140;
    v100 = v1141;
    v101 = v1142;
    v102 = v1143;
    v103 = v1144._0_16_;
    v104 = v1145._0_16_;
    if v136 < 0 {
      /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
    }
  }
  v289 = ((v141 as u64) >> 8) as [u8; 7];
  v288 = v141 as u8;
  v291 &= 0xffffff00;
  v109 = SUB168(v238,8);
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB1a_21SubthreadMergeTracker5start0EB1c_(v110,&mut v127[0x9a][8],&mut v109,0x1098b6ce0);
  if *(&mut v127[0xb1][8] as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1053c8ba0 */ panic!("kuna: unstructured goto to label_1053c8ba0");
  }
  *(&mut v127[0xb1][8] as *mut u64) = 0xffffffffffffffff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(&mut v127[0xb2]);
  v127[0xb2] = v110._0_16_;
  *(&mut v127[0xb1][8] as *mut i64) = *(&mut v127[0xb1][8] as *mut i64) + 1;
  v141 = *(v127[0xac] as *mut *mut i64);
  if v141 != core::ptr::null_mut__ {
    v128 = v141[5];
    loop {
      if v128 == 0x3fffffffffffffff {
        /* kuna: unstructured goto to label_1053c8b30 */ panic!("kuna: unstructured goto to label_1053c8b30");
      }
      v120 = v128 + 1;
      v136 = v141[5];
      v3 = v136 != v128;
      v128 = v136;
      if !(v3) {
        break;
      }
    }
    v141[5] = v120;
    v136 = *v141;
    *v141 = v136 + 1;
    v23 = v110._0_16_;
    v125 = v111;
    v168 = v263._0_16_;
    v146 = v264;
    v139 = v265;
    v193 = v266;
    v24 = v114._0_16_;
    v2 = v274;
    v215 = v275;
    v161 = v109;
    v25 = v290;
    v26 = v741._0_16_;
    v27 = v743;
    v28 = v115;
    v128 = v796;
    v29 = v797;
    v30 = v798;
    v31 = v1068;
    v32 = v1069;
    v33 = v1070;
    v34 = v1071;
    v35 = v1072;
    v36 = v1073;
    v37 = v1074;
    v38 = v1075;
    v39 = v1076;
    v40 = v1077;
    v41 = v1078;
    v42 = v1079;
    v43 = v1080;
    v44 = v1081;
    v45 = v1082;
    v46 = v1083;
    v47 = v1084;
    v48 = v1085;
    v49 = v1086;
    v50 = v1087;
    v51 = v1088;
    v52 = v1089;
    v53 = v1090;
    v54 = v1091;
    v55 = v1092;
    v56 = v1093;
    v57 = v1094;
    v58 = v1095;
    v59 = v1096;
    v60 = v1097;
    v61 = v1098;
    v62 = v1099;
    v63 = v1100;
    v64 = v1101;
    v65 = v1102;
    v66 = v1103;
    v67 = v1108;
    v68 = v1109;
    v69 = v1110;
    v70 = v1111;
    v71 = v1112;
    v72 = v1113;
    v73 = v1114;
    v74 = v1115;
    v75 = v1116;
    v76 = v1117;
    v77 = v1118;
    v78 = v1119;
    v79 = v1120;
    v80 = v1121;
    v81 = v1122;
    v82 = v1123;
    v83 = v1124;
    v84 = v1125;
    v85 = v1126;
    v86 = v1127;
    v87 = v1128;
    v88 = v1129;
    v89 = v1130;
    v90 = v1131;
    v91 = v1132;
    v92 = v1133;
    v93 = v1134;
    v94 = v1135;
    v95 = v1136;
    v96 = v1137;
    v97 = v1138;
    v98 = v1139;
    v99 = v1140;
    v100 = v1141;
    v101 = v1142;
    v102 = v1143;
    v103 = v1144._0_16_;
    v104 = v1145._0_16_;
    if v136 < 0 {
      /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
    }
  }
  v238 = *a3;
  v289 = SUB167(v238,9);
  v288 = SUB161(v238,8);
  v109 = SUB168(v238,0);
  v290 = *(a3[1] as *mut *mut [u8; 16]);
  v292 = SUB164(v239,4);
  v291 = SUB164(v239,0);
  v294 = ((v141 as u64) >> 8) as [u8; 7];
  v293 = SUB81(v141,0);
  v306 = 0;
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB1a_21SubthreadMergeTracker5starts_0EB1c_(v110,&mut v127[0x9a][8],&mut v109,0x1098b6cf8);
  if *(v127[0xb3] as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1053c8bac */ panic!("kuna: unstructured goto to label_1053c8bac");
  }
  *(v127[0xb3] as *mut u64) = 0xffffffffffffffff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(&mut v127[0xb3][8]);
  *(&mut v127[0xb3][8] as *mut [u8; 16]) = v110._0_16_;
  *(v127[0xb3] as *mut i64) = *(v127[0xb3] as *mut i64) + 1;
  v130 = *(v127[0xac] as *mut *mut [u8; 16]);
  if v130 != core::ptr::null_mut__ {
    v125 = *((v130[2] as i64 + 8) as *mut *mut [u8; 16]);
    loop {
      if v125 == 0x3fffffffffffffff as *mut [u8; 16] {
        /* kuna: unstructured goto to label_1053c8b30 */ panic!("kuna: unstructured goto to label_1053c8b30");
      }
      v20 = *v125;
      v2 = *((v130[2] as i64 + 8) as *mut *mut [u8; 16]);
      v3 = v2 != v125;
      v125 = v2;
      if !(v3) {
        break;
      }
    }
    *((v130[2] as i64 + 8) as *mut *mut [u8; 16]) = &mut v20[1] as *mut [u8; 16];
    v121 = *(*v130 as *mut *mut [u8; 16]);
    *(*v130 as *mut *mut [u8; 16]) = &mut (*v121)[1] as *mut [u8; 16];
    v23 = v110._0_16_;
    v125 = v111;
    v168 = v263._0_16_;
    v146 = v264;
    v139 = v265;
    v193 = v266;
    v24 = v114._0_16_;
    v2 = v274;
    v215 = v275;
    v161 = v109;
    v25 = v290;
    v26 = v741._0_16_;
    v27 = v743;
    v28 = v115;
    v128 = v796;
    v29 = v797;
    v30 = v798;
    v31 = v1068;
    v32 = v1069;
    v33 = v1070;
    v34 = v1071;
    v35 = v1072;
    v36 = v1073;
    v37 = v1074;
    v38 = v1075;
    v39 = v1076;
    v40 = v1077;
    v41 = v1078;
    v42 = v1079;
    v43 = v1080;
    v44 = v1081;
    v45 = v1082;
    v46 = v1083;
    v47 = v1084;
    v48 = v1085;
    v49 = v1086;
    v50 = v1087;
    v51 = v1088;
    v52 = v1089;
    v53 = v1090;
    v54 = v1091;
    v55 = v1092;
    v56 = v1093;
    v57 = v1094;
    v58 = v1095;
    v59 = v1096;
    v60 = v1097;
    v61 = v1098;
    v62 = v1099;
    v63 = v1100;
    v64 = v1101;
    v65 = v1102;
    v66 = v1103;
    v67 = v1108;
    v68 = v1109;
    v69 = v1110;
    v70 = v1111;
    v71 = v1112;
    v72 = v1113;
    v73 = v1114;
    v74 = v1115;
    v75 = v1116;
    v76 = v1117;
    v77 = v1118;
    v78 = v1119;
    v79 = v1120;
    v80 = v1121;
    v81 = v1122;
    v82 = v1123;
    v83 = v1124;
    v84 = v1125;
    v85 = v1126;
    v86 = v1127;
    v87 = v1128;
    v88 = v1129;
    v89 = v1130;
    v90 = v1131;
    v91 = v1132;
    v92 = v1133;
    v93 = v1134;
    v94 = v1135;
    v95 = v1136;
    v96 = v1137;
    v97 = v1138;
    v98 = v1139;
    v99 = v1140;
    v100 = v1141;
    v101 = v1142;
    v102 = v1143;
    v103 = v1144._0_16_;
    v104 = v1145._0_16_;
    if (v121 as i64) < 0 {
      /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
    }
  }
  v289 = ((a5 as u64) >> 8) as [u8; 7];
  v288 = a5 as u8;
  v293 = 0;
  v109 = a4;
  v290 = v130;
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB1a_21SubthreadMergeTracker5starts0_0EB1c_(v110,&mut v127[0x9a][8],&mut v109,0x1098b6d10);
  if *(&mut v127[0xb4][8] as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1053c8bb8 */ panic!("kuna: unstructured goto to label_1053c8bb8");
  }
  *(&mut v127[0xb4][8] as *mut u64) = 0xffffffffffffffff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(&mut v127[0xb5]);
  v127[0xb5] = v110._0_16_;
  *(&mut v127[0xb4][8] as *mut i64) = *(&mut v127[0xb4][8] as *mut i64) + 1;
  v131 = *(&mut (*v127)[8] as *mut u64);
  *(&mut (*v127)[8] as *mut u64) = v131 + 1;
  v23 = v110._0_16_;
  v125 = v111;
  v168 = v263._0_16_;
  v146 = v264;
  v139 = v265;
  v193 = v266;
  v24 = v114._0_16_;
  v2 = v274;
  v215 = v275;
  v161 = v109;
  v25 = v290;
  v26 = v741._0_16_;
  v27 = v743;
  v28 = v115;
  v128 = v796;
  v29 = v797;
  v30 = v798;
  v31 = v1068;
  v32 = v1069;
  v33 = v1070;
  v34 = v1071;
  v35 = v1072;
  v36 = v1073;
  v37 = v1074;
  v38 = v1075;
  v39 = v1076;
  v40 = v1077;
  v41 = v1078;
  v42 = v1079;
  v43 = v1080;
  v44 = v1081;
  v45 = v1082;
  v46 = v1083;
  v47 = v1084;
  v48 = v1085;
  v49 = v1086;
  v50 = v1087;
  v51 = v1088;
  v52 = v1089;
  v53 = v1090;
  v54 = v1091;
  v55 = v1092;
  v56 = v1093;
  v57 = v1094;
  v58 = v1095;
  v59 = v1096;
  v60 = v1097;
  v61 = v1098;
  v62 = v1099;
  v63 = v1100;
  v64 = v1101;
  v65 = v1102;
  v66 = v1103;
  v67 = v1108;
  v68 = v1109;
  v69 = v1110;
  v70 = v1111;
  v71 = v1112;
  v72 = v1113;
  v73 = v1114;
  v74 = v1115;
  v75 = v1116;
  v76 = v1117;
  v77 = v1118;
  v78 = v1119;
  v79 = v1120;
  v80 = v1121;
  v81 = v1122;
  v82 = v1123;
  v83 = v1124;
  v84 = v1125;
  v85 = v1126;
  v86 = v1127;
  v87 = v1128;
  v88 = v1129;
  v89 = v1130;
  v90 = v1131;
  v91 = v1132;
  v92 = v1133;
  v93 = v1134;
  v94 = v1135;
  v95 = v1136;
  v96 = v1137;
  v97 = v1138;
  v98 = v1139;
  v99 = v1140;
  v100 = v1141;
  v101 = v1142;
  v102 = v1143;
  v103 = v1144._0_16_;
  v104 = v1145._0_16_;
  if 0xffffffffffffffff <= v131 {
// label_1053c8b48:
    v1145._0_16_ = v104;
    v1144._0_16_ = v103;
    v1143 = v102;
    v1142 = v101;
    v1141 = v100;
    v1140 = v99;
    v1139 = v98;
    v1138 = v97;
    v1137 = v96;
    v1136 = v95;
    v1135 = v94;
    v1134 = v93;
    v1133 = v92;
    v1132 = v91;
    v1131 = v90;
    v1130 = v89;
    v1129 = v88;
    v1128 = v87;
    v1127 = v86;
    v1126 = v85;
    v1125 = v84;
    v1124 = v83;
    v1123 = v82;
    v1122 = v81;
    v1121 = v80;
    v1120 = v79;
    v1119 = v78;
    v1118 = v77;
    v1117 = v76;
    v1116 = v75;
    v1115 = v74;
    v1114 = v73;
    v1113 = v72;
    v1112 = v71;
    v1111 = v70;
    v1110 = v69;
    v1109 = v68;
    v1108 = v67;
    v1103 = v66;
    v1102 = v65;
    v1101 = v64;
    v1100 = v63;
    v1099 = v62;
    v1098 = v61;
    v1097 = v60;
    v1096 = v59;
    v1095 = v58;
    v1094 = v57;
    v1093 = v56;
    v1092 = v55;
    v1091 = v54;
    v1090 = v53;
    v1089 = v52;
    v1088 = v51;
    v1087 = v50;
    v1086 = v49;
    v1085 = v48;
    v1084 = v47;
    v1083 = v46;
    v1082 = v45;
    v1081 = v44;
    v1080 = v43;
    v1079 = v42;
    v1078 = v41;
    v1077 = v40;
    v1076 = v39;
    v1075 = v38;
    v1074 = v37;
    v1073 = v36;
    v1072 = v35;
    v1071 = v34;
    v1070 = v33;
    v1069 = v32;
    v1068 = v31;
    v798 = v30;
    v797 = v29;
    v796 = v128;
    v115 = v28;
    v743 = v27;
    v741._0_16_ = v26;
    v290 = v25;
    v109 = v161;
    v275 = v215;
    v274 = v2;
    v114._0_16_ = v24;
    v266 = v193;
    v265 = v139;
    v264 = v146;
    v263._0_16_ = v168;
    v111 = v125;
    v110._0_16_ = v23;
    v128 = (*(SoftwareBreakpoint(1,0x1053c8b4c) as *mut *const ()))(); // jump-as-call
    return v128 as *mut [u8; 16];
  }
  v109 = v127;
  v289 = SUB167(v240,9);
  v288 = SUB161(v240,8);
  v306 = 0;
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnNCNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB1a_21SubthreadMergeTracker5starts1_0EB1c_(v110,&mut v127[0x9a][8],&mut v109,0x1098b6d28);
  if *(v127[0xb6] as *mut i64) == 0 {
    *(v127[0xb6] as *mut u64) = 0xffffffffffffffff;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsd3o7nXBhynO_6thread(&mut v127[0xb6][8]);
    *(&mut v127[0xb6][8] as *mut [u8; 16]) = v110._0_16_;
    *(v127[0xb6] as *mut i64) = *(v127[0xb6] as *mut i64) + 1;
    __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiverINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCsd3o7nXBhynO_6thread10subthreads24SubthreadMergeProjectionEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1o_(v8);
    v128 = *(v8._0_8_ as *mut i64);
    *(v8._0_8_ as *mut i64) = v128 + -1;
    LORelease();
    if v128 != 1 { // branch-flip
      v128 = *(v8._8_8_ as *mut i64);
      *(v8._8_8_ as *mut i64) = v128 + -1;
      LORelease();
    }
    else {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateINtNtB7_2rc2RcNtNtCsd3o7nXBhynO_6thread10subthreads24SubthreadMergeProjectionEEE9drop_slowB1C_(v8);
      v128 = *(v8._8_8_ as *mut i64);
      *(v8._8_8_ as *mut i64) = v128 + -1;
      LORelease();
    }
    if v128 != 1 { // branch-flip
    }
    else {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCs3D23YHuNlAj_7deltadb(v8 as u64 | 8);
    }
    if v117._8_8_ != 0 {
      v128 = v117._8_8_ * 0x81 + 0x89;
      if v128 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117._0_8_ + v117._8_8_ * -0x80 + -0x80,v128,8);
      }
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v106);
    return v127;
  }
  /* kuna: unstructured goto to label_1053c8bc4 */ panic!("kuna: unstructured goto to label_1053c8bc4");
// label_1053c8b30:
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1090f6178,0x35,0x1098b13b8);
  v23 = v110._0_16_;
  v125 = v111;
  v168 = v263._0_16_;
  v146 = v264;
  v139 = v265;
  v193 = v266;
  v24 = v114._0_16_;
  v2 = v274;
  v215 = v275;
  v161 = v109;
  v25 = v290;
  v26 = v741._0_16_;
  v27 = v743;
  v28 = v115;
  v128 = v796;
  v29 = v797;
  v30 = v798;
  v31 = v1068;
  v32 = v1069;
  v33 = v1070;
  v34 = v1071;
  v35 = v1072;
  v36 = v1073;
  v37 = v1074;
  v38 = v1075;
  v39 = v1076;
  v40 = v1077;
  v41 = v1078;
  v42 = v1079;
  v43 = v1080;
  v44 = v1081;
  v45 = v1082;
  v46 = v1083;
  v47 = v1084;
  v48 = v1085;
  v49 = v1086;
  v50 = v1087;
  v51 = v1088;
  v52 = v1089;
  v53 = v1090;
  v54 = v1091;
  v55 = v1092;
  v56 = v1093;
  v57 = v1094;
  v58 = v1095;
  v59 = v1096;
  v60 = v1097;
  v61 = v1098;
  v62 = v1099;
  v63 = v1100;
  v64 = v1101;
  v65 = v1102;
  v66 = v1103;
  v67 = v1108;
  v68 = v1109;
  v69 = v1110;
  v70 = v1111;
  v71 = v1112;
  v72 = v1113;
  v73 = v1114;
  v74 = v1115;
  v75 = v1116;
  v76 = v1117;
  v77 = v1118;
  v78 = v1119;
  v79 = v1120;
  v80 = v1121;
  v81 = v1122;
  v82 = v1123;
  v83 = v1124;
  v84 = v1125;
  v85 = v1126;
  v86 = v1127;
  v87 = v1128;
  v88 = v1129;
  v89 = v1130;
  v90 = v1131;
  v91 = v1132;
  v92 = v1133;
  v93 = v1134;
  v94 = v1135;
  v95 = v1136;
  v96 = v1137;
  v97 = v1138;
  v98 = v1139;
  v99 = v1140;
  v100 = v1141;
  v101 = v1142;
  v102 = v1143;
  v103 = v1144._0_16_;
  v104 = v1145._0_16_;
  /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
// label_1053c6ff4:
  __RNvMs2_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_26SubthreadMergeTrackerState17update_projection(v116,v117);
  v131 = *v258;
  *v258 = v131 + 1;
  v23 = v110._0_16_;
  v125 = v111;
  v168 = v263._0_16_;
  v146 = v264;
  v139 = v265;
  v193 = v266;
  v24 = v114._0_16_;
  v2 = v274;
  v215 = v275;
  v161 = v109;
  v25 = v290;
  v26 = v741._0_16_;
  v27 = v743;
  v28 = v115;
  v128 = v796;
  v29 = v797;
  v30 = v798;
  v31 = v1068;
  v32 = v1069;
  v33 = v1070;
  v34 = v1071;
  v35 = v1072;
  v36 = v1073;
  v37 = v1074;
  v38 = v1075;
  v39 = v1076;
  v40 = v1077;
  v41 = v1078;
  v42 = v1079;
  v43 = v1080;
  v44 = v1081;
  v45 = v1082;
  v46 = v1083;
  v47 = v1084;
  v48 = v1085;
  v49 = v1086;
  v50 = v1087;
  v51 = v1088;
  v52 = v1089;
  v53 = v1090;
  v54 = v1091;
  v55 = v1092;
  v56 = v1093;
  v57 = v1094;
  v58 = v1095;
  v59 = v1096;
  v60 = v1097;
  v61 = v1098;
  v62 = v1099;
  v63 = v1100;
  v64 = v1101;
  v65 = v1102;
  v66 = v1103;
  v67 = v1108;
  v68 = v1109;
  v69 = v1110;
  v70 = v1111;
  v71 = v1112;
  v72 = v1113;
  v73 = v1114;
  v74 = v1115;
  v75 = v1116;
  v76 = v1117;
  v77 = v1118;
  v78 = v1119;
  v79 = v1120;
  v80 = v1121;
  v81 = v1122;
  v82 = v1123;
  v83 = v1124;
  v84 = v1125;
  v85 = v1126;
  v86 = v1127;
  v87 = v1128;
  v88 = v1129;
  v89 = v1130;
  v90 = v1131;
  v91 = v1132;
  v92 = v1133;
  v93 = v1134;
  v94 = v1135;
  v95 = v1136;
  v96 = v1137;
  v97 = v1138;
  v98 = v1139;
  v99 = v1140;
  v100 = v1141;
  v101 = v1142;
  v102 = v1143;
  v103 = v1144._0_16_;
  v104 = v1145._0_16_;
  if 0xffffffffffffffff <= v131 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCsd3o7nXBhynO_6thread10subthreads24SubthreadMergeProjectionEEB1e_(&mut v109,v258);
  v130 = v109;
  v8._1_7_ = v289;
  v8[0] = v288;
  v8._8_8_ = v290 as u64;
  v329 = CONCAT44(v292,v291);
  v240 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtNtCsd3o7nXBhynO_6thread10subthreads28SubthreadMergeTrackerMessageEBS_();
  v124 = *(&mut a0[4][8] as *mut *mut u64);
  v24 = v114._0_16_;
  v2 = v274;
  v215 = v275;
  v161 = v109;
  v25 = v290;
  v28 = v115;
  v128 = v796;
  v29 = v797;
  v30 = v798;
  if v124 != core::ptr::null_mut__ {
    v131 = *v124;
    *v124 = v131 + 1;
    v23 = v110._0_16_;
    v125 = v111;
    v168 = v263._0_16_;
    v146 = v264;
    v139 = v265;
    v193 = v266;
    v26 = v741._0_16_;
    v27 = v743;
    v31 = v1068;
    v32 = v1069;
    v33 = v1070;
    v34 = v1071;
    v35 = v1072;
    v36 = v1073;
    v37 = v1074;
    v38 = v1075;
    v39 = v1076;
    v40 = v1077;
    v41 = v1078;
    v42 = v1079;
    v43 = v1080;
    v44 = v1081;
    v45 = v1082;
    v46 = v1083;
    v47 = v1084;
    v48 = v1085;
    v49 = v1086;
    v50 = v1087;
    v51 = v1088;
    v52 = v1089;
    v53 = v1090;
    v54 = v1091;
    v55 = v1092;
    v56 = v1093;
    v57 = v1094;
    v58 = v1095;
    v59 = v1096;
    v60 = v1097;
    v61 = v1098;
    v62 = v1099;
    v63 = v1100;
    v64 = v1101;
    v65 = v1102;
    v66 = v1103;
    v67 = v1108;
    v68 = v1109;
    v69 = v1110;
    v70 = v1111;
    v71 = v1112;
    v72 = v1113;
    v73 = v1114;
    v74 = v1115;
    v75 = v1116;
    v76 = v1117;
    v77 = v1118;
    v78 = v1119;
    v79 = v1120;
    v80 = v1121;
    v81 = v1122;
    v82 = v1123;
    v83 = v1124;
    v84 = v1125;
    v85 = v1126;
    v86 = v1127;
    v87 = v1128;
    v88 = v1129;
    v89 = v1130;
    v90 = v1131;
    v91 = v1132;
    v92 = v1133;
    v93 = v1134;
    v94 = v1135;
    v95 = v1136;
    v96 = v1137;
    v97 = v1138;
    v98 = v1139;
    v99 = v1140;
    v100 = v1141;
    v101 = v1142;
    v102 = v1143;
    v103 = v1144._0_16_;
    v104 = v1145._0_16_;
    if 0xffffffffffffffff <= v131 {
      /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
    }
  }
  v147 = *(a0[2] as *mut u64);
  v171 = *(&mut a0[2][8] as *mut u64);
  v168 = a0[2];
  v194 = *(a0[3] as *mut u64);
  v216 = *(&mut a0[3][8] as *mut u64);
  v129 = *(a0[4] as *mut u64);
  v121 = *(*a0 as *mut *mut [u8; 16]);
  v217 = *(&mut (*a0)[8] as *mut u64);
  v19 = *a0;
  v23 = *a0;
  v127 = *(a0[1] as *mut *mut [u8; 16]);
  v172 = *(&mut a0[1][8] as *mut u64);
  v262 = ((v172 as u64) >> 0x20) as u32;
  v119 = v172 as u32;
  v1140 = *(a0[5] as *mut u64);
  v1141 = *(&mut a0[5][8] as *mut u64);
  v1142 = *(a0[6] as *mut u64);
  v1143 = *(&mut a0[6][8] as *mut u64);
  v1136 = *(a0[7] as *mut u64);
  v1137 = *(&mut a0[7][8] as *mut u64);
  v1138 = *(a0[8] as *mut u64);
  v1139 = *(&mut a0[8][8] as *mut u64);
  v1132 = *(a0[9] as *mut u64);
  v1133 = *(&mut a0[9][8] as *mut u64);
  v1134 = *(a0[10] as *mut u64);
  v1135 = *(&mut a0[10][8] as *mut u64);
  v1128 = *(a0[0xb] as *mut u64);
  v1129 = *(&mut a0[0xb][8] as *mut u64);
  v1130 = *(a0[0xc] as *mut u64);
  v1131 = *(&mut a0[0xc][8] as *mut u64);
  v1124 = *(a0[0xd] as *mut u64);
  v1125 = *(&mut a0[0xd][8] as *mut u64);
  v1126 = *(a0[0xe] as *mut u64);
  v1127 = *(&mut a0[0xe][8] as *mut u64);
  v1120 = *(a0[0xf] as *mut u64);
  v1121 = *(&mut a0[0xf][8] as *mut u64);
  v1122 = *(a0[0x10] as *mut u64);
  v1123 = *(&mut a0[0x10][8] as *mut u64);
  v1116 = *(a0[0x11] as *mut u64);
  v1117 = *(&mut a0[0x11][8] as *mut u64);
  v1118 = *(a0[0x12] as *mut u64);
  v1119 = *(&mut a0[0x12][8] as *mut u64);
  v1112 = *(a0[0x13] as *mut u64);
  v1113 = *(&mut a0[0x13][8] as *mut u64);
  v1114 = *(a0[0x14] as *mut u64);
  v1115 = *(&mut a0[0x14][8] as *mut u64);
  v1108 = *(a0[0x15] as *mut u64);
  v1109 = *(&mut a0[0x15][8] as *mut u64);
  v1110 = *(a0[0x16] as *mut u64);
  v1111 = *(&mut a0[0x16][8] as *mut u64);
  v1104 = *(a0[0x17] as *mut u64);
  v1105 = *(&mut a0[0x17][8] as *mut u64);
  v1106 = *(a0[0x18] as *mut u64);
  v1107 = *(&mut a0[0x18][8] as *mut u64);
  v1100 = *(a0[0x19] as *mut u64);
  v1101 = *(&mut a0[0x19][8] as *mut u64);
  v1102 = *(a0[0x1a] as *mut u64);
  v1103 = *(&mut a0[0x1a][8] as *mut u64);
  v1096 = *(a0[0x1b] as *mut u64);
  v1097 = *(&mut a0[0x1b][8] as *mut u64);
  v1098 = *(a0[0x1c] as *mut u64);
  v1099 = *(&mut a0[0x1c][8] as *mut u64);
  v1092 = *(a0[0x1d] as *mut u64);
  v1093 = *(&mut a0[0x1d][8] as *mut u64);
  v1094 = *(a0[0x1e] as *mut u64);
  v1095 = *(&mut a0[0x1e][8] as *mut u64);
  v1088 = *(a0[0x1f] as *mut u64);
  v1089 = *(&mut a0[0x1f][8] as *mut u64);
  v1090 = *(a0[0x20] as *mut u64);
  v1091 = *(&mut a0[0x20][8] as *mut u64);
  v1084 = *(a0[0x21] as *mut u64);
  v1085 = *(&mut a0[0x21][8] as *mut u64);
  v1086 = *(a0[0x22] as *mut u64);
  v1087 = *(&mut a0[0x22][8] as *mut u64);
  v1080 = *(a0[0x23] as *mut u64);
  v1081 = *(&mut a0[0x23][8] as *mut u64);
  v1082 = *(a0[0x24] as *mut u64);
  v1083 = *(&mut a0[0x24][8] as *mut u64);
  v1076 = *(a0[0x25] as *mut u64);
  v1077 = *(&mut a0[0x25][8] as *mut u64);
  v1078 = *(a0[0x26] as *mut u64);
  v1079 = *(&mut a0[0x26][8] as *mut u64);
  v1072 = *(a0[0x27] as *mut u64);
  v1073 = *(&mut a0[0x27][8] as *mut u64);
  v1074 = *(a0[0x28] as *mut u64);
  v1075 = *(&mut a0[0x28][8] as *mut u64);
  v1068 = *(a0[0x29] as *mut u64);
  v1069 = *(&mut a0[0x29][8] as *mut u64);
  v1070 = *(a0[0x2a] as *mut u64);
  v1071 = *(&mut a0[0x2a][8] as *mut u64);
  v148 = *(a0[0x2b] as *mut u64);
  v173 = *(&mut a0[0x2b][8] as *mut u64);
  v103 = a0[0x2b];
  v195 = *(a0[0x2c] as *mut u64);
  v218 = *(&mut a0[0x2c][8] as *mut u64);
  v104 = a0[0x2c];
  v149 = *(a0[0x2d] as *mut u64);
  v174 = *(&mut a0[0x2d][8] as *mut u64);
  v196 = *(a0[0x2e] as *mut u64);
  v219 = *(&mut a0[0x2e][8] as *mut u64);
  v150 = *(a0[0x2f] as *mut u64);
  v175 = *(&mut a0[0x2f][8] as *mut u64);
  v197 = *(a0[0x30] as *mut u64);
  v220 = *(&mut a0[0x30][8] as *mut u64);
  v151 = *(a0[0x31] as *mut u64);
  v176 = *(&mut a0[0x31][8] as *mut u64);
  v198 = *(a0[0x32] as *mut u64);
  v221 = *(&mut a0[0x32][8] as *mut u64);
  v152 = *(a0[0x33] as *mut u64);
  v177 = *(&mut a0[0x33][8] as *mut u64);
  v199 = *(a0[0x34] as *mut u64);
  v222 = *(&mut a0[0x34][8] as *mut u64);
  v153 = *(a0[0x35] as *mut u64);
  v178 = *(&mut a0[0x35][8] as *mut u64);
  v200 = *(a0[0x36] as *mut u64);
  v223 = *(&mut a0[0x36][8] as *mut u64);
  v154 = *(a0[0x37] as *mut u64);
  v179 = *(&mut a0[0x37][8] as *mut u64);
  v201 = *(a0[0x38] as *mut u64);
  v224 = *(&mut a0[0x38][8] as *mut u64);
  v155 = *(a0[0x39] as *mut u64);
  v180 = *(&mut a0[0x39][8] as *mut u64);
  v202 = *(a0[0x3a] as *mut u64);
  v225 = *(&mut a0[0x3a][8] as *mut u64);
  v156 = *(a0[0x3b] as *mut u64);
  v181 = *(&mut a0[0x3b][8] as *mut u64);
  v203 = *(a0[0x3c] as *mut u64);
  v226 = *(&mut a0[0x3c][8] as *mut u64);
  v169 = a0[0x3d];
  v204 = *(a0[0x3e] as *mut *mut [u8; 16]);
  v227 = *(&mut a0[0x3e][8] as *mut u64);
  v144 = *(&mut a0[0x43][8] as *mut *mut [u8; 16]);
  v125 = v127;
  v146 = v194;
  v139 = v216;
  v193 = v129;
  v26 = v169;
  v742 = v204;
  v27 = v227;
  v31 = v1140;
  v32 = v1141;
  v33 = v1142;
  v34 = v1143;
  v35 = v1136;
  v36 = v1137;
  v37 = v1138;
  v38 = v1139;
  v39 = v1132;
  v40 = v1133;
  v41 = v1134;
  v42 = v1135;
  v43 = v1128;
  v44 = v1129;
  v45 = v1130;
  v46 = v1131;
  v47 = v1124;
  v48 = v1125;
  v49 = v1126;
  v50 = v1127;
  v51 = v1120;
  v52 = v1121;
  v53 = v1122;
  v54 = v1123;
  v55 = v1116;
  v56 = v1117;
  v57 = v1118;
  v58 = v1119;
  v59 = v1112;
  v60 = v1113;
  v61 = v1114;
  v62 = v1115;
  v63 = v1108;
  v64 = v1109;
  v65 = v1110;
  v66 = v1111;
  v1146 = v149;
  v1147 = v174;
  v1148 = v196;
  v1149 = v219;
  v1150 = v150;
  v1151 = v175;
  v1152 = v197;
  v1153 = v220;
  v1154 = v151;
  v1155 = v176;
  v1156 = v198;
  v1157 = v221;
  v1158 = v152;
  v1159 = v177;
  v1160 = v199;
  v1161 = v222;
  v1162 = v153;
  v1163 = v178;
  v1164 = v200;
  v1165 = v223;
  v1166 = v154;
  v1167 = v179;
  v1168 = v201;
  v1169 = v224;
  v1170 = v155;
  v1171 = v180;
  v1172 = v202;
  v1173 = v225;
  v1174 = v156;
  v1175 = v181;
  v1176 = v203;
  v1177 = v226;
  if v144 != core::ptr::null_mut__ {
    v131 = *(*v144 as *mut u64);
    *(*v144 as *mut u64) = v131 + 1;
    v67 = v1100;
    v68 = v1101;
    v69 = v1102;
    v70 = v1103;
    v71 = v1096;
    v72 = v1097;
    v73 = v1098;
    v74 = v1099;
    v75 = v1092;
    v76 = v1093;
    v77 = v1094;
    v78 = v1095;
    v79 = v1088;
    v80 = v1089;
    v81 = v1090;
    v82 = v1091;
    v83 = v1084;
    v84 = v1085;
    v85 = v1086;
    v86 = v1087;
    v87 = v1080;
    v88 = v1081;
    v89 = v1082;
    v90 = v1083;
    v91 = v1076;
    v92 = v1077;
    v93 = v1078;
    v94 = v1079;
    v95 = v1072;
    v96 = v1073;
    v97 = v1074;
    v98 = v1075;
    v99 = v1068;
    v100 = v1069;
    v101 = v1070;
    v102 = v1071;
    if 0xffffffffffffffff <= v131 {
      /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
    }
  }
  v157 = *(a0[0x41] as *mut u64);
  v182 = *(&mut a0[0x41][8] as *mut u64);
  v17 = a0[0x41];
  v205 = *(a0[0x42] as *mut u64);
  v228 = *(&mut a0[0x42][8] as *mut u64);
  v18 = a0[0x42];
  v294 = ((v157 as u64) >> 8) as [u8; 7];
  v293 = v157 as u8;
  v296 = ((v182 as u64) >> 8) as [u8; 7];
  v295 = v182 as u8;
  v298 = ((v205 as u64) >> 8) as [u8; 7];
  v297 = v205 as u8;
  v300 = ((v228 as u64) >> 8) as [u8; 7];
  v299 = v228 as u8;
  v133 = *(a0[0x43] as *mut u64);
  v301 = ((v133 as u64) >> 8) as [u8; 7];
  v112 = v133 as u8;
  v206 = *(a0[0x3f] as *mut *mut [u8; 16]);
  v136 = *(&mut a0[0x3f][8] as *mut i64);
  v741._0_16_ = a0[0x3f];
  v158 = *(a0[0x40] as *mut *mut [u8; 16]);
  v743 = *(&mut a0[0x40][8] as *mut u64);
  v292 = ((v743 as u64) >> 0x20) as u32;
  v291 = v743 as u32;
  v289 = ((v136 as u64) >> 8) as [u8; 7];
  v288 = v136 as u8;
  v159 = *(a0[0x44] as *mut *mut [u8; 16]);
  v183 = *(&mut a0[0x44][8] as *mut u64);
  v207 = *(a0[0x45] as *mut *mut [u8; 16]);
  v229 = *(&mut a0[0x45][8] as *mut u64);
  v114._0_16_ = a0[0x46];
  v208 = *(a0[0x47] as *mut *mut [u8; 16]);
  v230 = *(&mut a0[0x47][8] as *mut u64);
  v110._0_16_ = v23;
  v111 = v127;
  v263._0_16_ = v168;
  v264 = v194;
  v265 = v216;
  v266 = v129;
  v274 = v208;
  v275 = v230;
  v109 = v206;
  v290 = v158;
  v113[0] = v159;
  v113[1] = v183 as *mut [u8; 16];
  v789 = v207;
  v790 = v229;
  v215 = v1140;
  v67 = v1100;
  v68 = v1101;
  v69 = v1102;
  v70 = v1103;
  v71 = v1096;
  v72 = v1097;
  v73 = v1098;
  v74 = v1099;
  v75 = v1092;
  v76 = v1093;
  v77 = v1094;
  v78 = v1095;
  v79 = v1088;
  v80 = v1089;
  v81 = v1090;
  v82 = v1091;
  v83 = v1084;
  v84 = v1085;
  v85 = v1086;
  v86 = v1087;
  v87 = v1080;
  v88 = v1081;
  v89 = v1082;
  v90 = v1083;
  v91 = v1076;
  v92 = v1077;
  v93 = v1078;
  v94 = v1079;
  v95 = v1072;
  v96 = v1073;
  v97 = v1074;
  v98 = v1075;
  v99 = v1068;
  v100 = v1069;
  v101 = v1070;
  v102 = v1071;
  v1144._0_16_ = v103;
  v1145._0_16_ = v104;
  if 0x7fffffffffffffff <= *(a0[0x48] as *mut u64) {
    /* kuna: unstructured goto to label_1053c8b88 */ panic!("kuna: unstructured goto to label_1053c8b88");
  }
  *(a0[0x48] as *mut u64) = *(a0[0x48] as *mut u64) + 1;
  v137 = *(&mut a0[0x48][8] as *mut *mut u64);
  v141 = *(a0[0x49] as *mut *mut i64);
  v24 = v114._0_16_;
  v2 = v208;
  v215 = v230;
  v161 = v206;
  v25 = v158;
  if v141 != core::ptr::null_mut__ {
    v120 = *v141;
    *v141 = v120 + 1;
    v67 = v1100;
    v68 = v1101;
    v69 = v1102;
    v70 = v1103;
    v71 = v1096;
    v72 = v1097;
    v73 = v1098;
    v74 = v1099;
    v75 = v1092;
    v76 = v1093;
    v77 = v1094;
    v78 = v1095;
    v79 = v1088;
    v80 = v1089;
    v81 = v1090;
    v82 = v1091;
    v83 = v1084;
    v84 = v1085;
    v85 = v1086;
    v86 = v1087;
    v87 = v1080;
    v88 = v1081;
    v89 = v1082;
    v90 = v1083;
    v91 = v1076;
    v92 = v1077;
    v93 = v1078;
    v94 = v1079;
    v95 = v1072;
    v96 = v1073;
    v97 = v1074;
    v98 = v1075;
    v99 = v1068;
    v100 = v1069;
    v101 = v1070;
    v102 = v1071;
    if v120 < 0 {
      /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
    }
  }
  v131 = *v137;
  *v137 = v131 + 1;
  v67 = v1100;
  v68 = v1101;
  v69 = v1102;
  v70 = v1103;
  v71 = v1096;
  v72 = v1097;
  v73 = v1098;
  v74 = v1099;
  v75 = v1092;
  v76 = v1093;
  v77 = v1094;
  v78 = v1095;
  v79 = v1088;
  v80 = v1089;
  v81 = v1090;
  v82 = v1091;
  v83 = v1084;
  v84 = v1085;
  v85 = v1086;
  v86 = v1087;
  v87 = v1080;
  v88 = v1081;
  v89 = v1082;
  v90 = v1083;
  v91 = v1076;
  v92 = v1077;
  v93 = v1078;
  v94 = v1079;
  v95 = v1072;
  v96 = v1073;
  v97 = v1074;
  v98 = v1075;
  v99 = v1068;
  v100 = v1069;
  v101 = v1070;
  v102 = v1071;
  if 0xffffffffffffffff <= v131 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  *(a0[0x48] as *mut i64) = *(a0[0x48] as *mut i64) + -1;
  v1178 = v114._0_8_;
  v1179 = v114._8_8_;
  v949 = *(&mut a0[0x49][8] as *mut u64);
  v950 = *(a0[0x4a] as *mut u64);
  v951 = *(&mut a0[0x4a][8] as *mut u64);
  v952 = *(a0[0x4b] as *mut u64);
  v945 = *(&mut a0[0x4b][8] as *mut u64);
  v946 = *(a0[0x4c] as *mut u64);
  v947 = *(&mut a0[0x4c][8] as *mut u64);
  v948 = *(a0[0x4d] as *mut u64);
  v941 = *(&mut a0[0x4d][8] as *mut u64);
  v942 = *(a0[0x4e] as *mut u64);
  v943 = *(&mut a0[0x4e][8] as *mut u64);
  v944 = *(a0[0x4f] as *mut u64);
  v937 = *(&mut a0[0x4f][8] as *mut u64);
  v938 = *(a0[0x50] as *mut u64);
  v939 = *(&mut a0[0x50][8] as *mut u64);
  v940 = *(a0[0x51] as *mut u64);
  v933 = *(&mut a0[0x51][8] as *mut u64);
  v934 = *(a0[0x52] as *mut u64);
  v935 = *(&mut a0[0x52][8] as *mut u64);
  v936 = *(a0[0x53] as *mut u64);
  v929 = *(&mut a0[0x53][8] as *mut u64);
  v930 = *(a0[0x54] as *mut u64);
  v931 = *(&mut a0[0x54][8] as *mut u64);
  v932 = *(a0[0x55] as *mut u64);
  v160 = *(*(&mut a0[0x57][8] as *mut [u8; 16]) as *mut u64);
  v184 = *(a0[0x58] as *mut u64);
  v263._0_16_ = *(&mut a0[0x57][8] as *mut [u8; 16]);
  v264 = *(&mut a0[0x58][8] as *mut u64);
  v265 = *(a0[0x59] as *mut u64);
  v298 = ((v264 as u64) >> 8) as [u8; 7];
  v297 = v264 as u8;
  v300 = ((v265 as u64) >> 8) as [u8; 7];
  v299 = v265 as u8;
  v294 = ((v160 as u64) >> 8) as [u8; 7];
  v293 = v160 as u8;
  v296 = ((v184 as u64) >> 8) as [u8; 7];
  v295 = v184 as u8;
  v266 = *(*(&mut a0[0x59][8] as *mut [u8; 15]) as *mut u64);
  v185 = *(a0[0x5a] as *mut u64);
  v14 = *(&mut a0[0x59][8] as *mut [u8; 15]);
  v209 = *(*(&mut a0[0x5a][8] as *mut [u8; 15]) as *mut u64);
  v231 = *(a0[0x5b] as *mut u64);
  v15 = *(&mut a0[0x5a][8] as *mut [u8; 15]);
  v305 = ((v209 as u64) >> 8) as [u8; 7];
  v304 = v209 as u8;
  v307 = ((v231 as u64) >> 8) as [u8; 7];
  v306 = v231 as u8;
  v301 = ((v266 as u64) >> 8) as [u8; 7];
  v112 = v266 as u8;
  v303 = ((v185 as u64) >> 8) as [u8; 7];
  v302 = v185 as u8;
  v161 = *(*(&mut a0[0x55][8] as *mut [u8; 16]) as *mut *mut [u8; 16]);
  v186 = *(a0[0x56] as *mut u64);
  v110._0_16_ = *(&mut a0[0x55][8] as *mut [u8; 16]);
  v111 = *(&mut a0[0x56][8] as *mut *mut [u8; 16]);
  v232 = *(a0[0x57] as *mut u64);
  v292 = ((v232 as u64) >> 0x20) as u32;
  v22 = v292;
  v291 = v232 as u32;
  v21 = v291;
  v289 = ((v186 as u64) >> 8) as [u8; 7];
  v288 = v186 as u8;
  v925 = *(&mut a0[0x5b][8] as *mut u64);
  v926 = *(a0[0x5c] as *mut u64);
  v927 = *(&mut a0[0x5c][8] as *mut u64);
  v928 = *(a0[0x5d] as *mut u64);
  v921 = *(&mut a0[0x5d][8] as *mut u64);
  v922 = *(a0[0x5e] as *mut u64);
  v923 = *(&mut a0[0x5e][8] as *mut u64);
  v924 = *(a0[0x5f] as *mut u64);
  v917 = *(&mut a0[0x5f][8] as *mut u64);
  v918 = *(a0[0x60] as *mut u64);
  v919 = *(&mut a0[0x60][8] as *mut u64);
  v920 = *(a0[0x61] as *mut u64);
  v913 = *(&mut a0[0x61][8] as *mut u64);
  v914 = *(a0[0x62] as *mut u64);
  v915 = *(&mut a0[0x62][8] as *mut u64);
  v916 = *(a0[99] as *mut u64);
  v909 = *(&mut a0[99][8] as *mut u64);
  v910 = *(a0[100] as *mut u64);
  v911 = *(&mut a0[100][8] as *mut u64);
  v912 = *(a0[0x65] as *mut u64);
  v905 = *(&mut a0[0x65][8] as *mut u64);
  v906 = *(a0[0x66] as *mut u64);
  v907 = *(&mut a0[0x66][8] as *mut u64);
  v908 = *(a0[0x67] as *mut u64);
  v901 = *(&mut a0[0x67][8] as *mut u64);
  v902 = *(a0[0x68] as *mut u64);
  v903 = *(&mut a0[0x68][8] as *mut u64);
  v904 = *(a0[0x69] as *mut u64);
  v897 = *(&mut a0[0x69][8] as *mut u64);
  v898 = *(a0[0x6a] as *mut u64);
  v899 = *(&mut a0[0x6a][8] as *mut u64);
  v900 = *(a0[0x6b] as *mut u64);
  v893 = *(&mut a0[0x6b][8] as *mut u64);
  v894 = *(a0[0x6c] as *mut u64);
  v895 = *(&mut a0[0x6c][8] as *mut u64);
  v896 = *(a0[0x6d] as *mut u64);
  v889 = *(&mut a0[0x6d][8] as *mut u64);
  v890 = *(a0[0x6e] as *mut u64);
  v891 = *(&mut a0[0x6e][8] as *mut u64);
  v892 = *(a0[0x6f] as *mut u64);
  v162 = *(&mut a0[0x6f][8] as *mut u64);
  v187 = *(a0[0x70] as *mut u64);
  v887 = *(&mut a0[0x70][8] as *mut u64);
  v888 = *(a0[0x71] as *mut u64);
  v163 = *(&mut a0[0x71][8] as *mut u64);
  v188 = *(a0[0x72] as *mut u64);
  v210 = *(&mut a0[0x72][8] as *mut u64);
  v233 = *(a0[0x73] as *mut u64);
  v164 = *(&mut a0[0x73][8] as *mut u64);
  v189 = *(a0[0x74] as *mut u64);
  v211 = *(&mut a0[0x74][8] as *mut u64);
  v234 = *(a0[0x75] as *mut u64);
  v165 = *(&mut a0[0x75][8] as *mut u64);
  v190 = *(a0[0x76] as *mut u64);
  v212 = *(&mut a0[0x76][8] as *mut u64);
  v235 = *(a0[0x77] as *mut u64);
  v166 = *(&mut a0[0x77][8] as *mut u64);
  v191 = *(a0[0x78] as *mut u64);
  v213 = *(&mut a0[0x78][8] as *mut u64);
  v236 = *(a0[0x79] as *mut u64);
  v167 = *(&mut a0[0x79][8] as *mut u64);
  v192 = *(a0[0x7a] as *mut u64);
  v214 = *(&mut a0[0x7a][8] as *mut u64);
  v237 = *(a0[0x7b] as *mut u64);
  v109 = *(&mut a0[0x7b][8] as *mut *mut [u8; 16]);
  v862 = *(a0[0x7c] as *mut u64);
  v290 = *(&mut a0[0x7c][8] as *mut *mut [u8; 16]);
  v864 = *(a0[0x7d] as *mut u64);
  v115 = *(&mut a0[0x7d][8] as *mut *mut [u8; 16]);
  v796 = *(a0[0x7e] as *mut i64);
  v797 = *(&mut a0[0x7e][8] as *mut *mut [u8; 16]);
  v798 = *(a0[0x7f] as *mut u64);
  v853 = *(*(&mut a0[0x7f][8] as *mut [u8; 16]) as *mut u64);
  v854 = *(a0[0x80] as *mut u64);
  v16 = *(&mut a0[0x7f][8] as *mut [u8; 16]);
  v274 = *(&mut a0[0x80][8] as *mut *mut [u8; 16]);
  v275 = *(a0[0x81] as *mut u64);
  v849 = *(&mut a0[0x81][8] as *mut *mut [u8; 16]);
  v850 = *(a0[0x82] as *mut u64);
  v851 = *(&mut a0[0x82][8] as *mut *mut [u8; 16]);
  v852 = *(a0[0x83] as *mut u64);
  v845 = *(&mut a0[0x83][8] as *mut u64);
  v846 = *(a0[0x84] as *mut u64);
  v847 = *(&mut a0[0x84][8] as *mut *mut [u8; 16]);
  v848 = *(a0[0x85] as *mut u64);
  v841 = *(&mut a0[0x85][8] as *mut u64);
  v842 = *(a0[0x86] as *mut u64);
  v843 = *(&mut a0[0x86][8] as *mut u64);
  v844 = *(a0[0x87] as *mut u64);
  v837 = *(&mut a0[0x87][8] as *mut u64);
  v838 = *(a0[0x88] as *mut u64);
  v839 = *(&mut a0[0x88][8] as *mut u64);
  v840 = *(a0[0x89] as *mut u64);
  v833 = *(&mut a0[0x89][8] as *mut u64);
  v834 = *(a0[0x8a] as *mut u64);
  v835 = *(&mut a0[0x8a][8] as *mut u64);
  v836 = *(a0[0x8b] as *mut u64);
  v829 = *(&mut a0[0x8b][8] as *mut u64);
  v830 = *(a0[0x8c] as *mut u64);
  v831 = *(&mut a0[0x8c][8] as *mut u64);
  v832 = *(a0[0x8d] as *mut u64);
  v825 = *(&mut a0[0x8d][8] as *mut u64);
  v826 = *(a0[0x8e] as *mut u64);
  v827 = *(&mut a0[0x8e][8] as *mut u64);
  v828 = *(a0[0x8f] as *mut u64);
  v821 = *(&mut a0[0x8f][8] as *mut u64);
  v822 = *(a0[0x90] as *mut u64);
  v823 = *(&mut a0[0x90][8] as *mut u64);
  v824 = *(a0[0x91] as *mut u64);
  v817 = *(&mut a0[0x91][8] as *mut u64);
  v818 = *(a0[0x92] as *mut u64);
  v819 = *(&mut a0[0x92][8] as *mut u64);
  v820 = *(a0[0x93] as *mut u64);
  v813 = *(&mut a0[0x93][8] as *mut u64);
  v814 = *(a0[0x94] as *mut u64);
  v815 = *(&mut a0[0x94][8] as *mut u64);
  v816 = *(a0[0x95] as *mut u64);
  v809 = *(*(&mut a0[0x95][8] as *mut [u8; 16]) as *mut u64);
  v810 = *(a0[0x96] as *mut u64);
  v1144._0_16_ = *(&mut a0[0x95][8] as *mut [u8; 16]);
  v811 = *(*(&mut a0[0x96][8] as *mut [u8; 16]) as *mut u64);
  v812 = *(a0[0x97] as *mut u64);
  v1145._0_16_ = *(&mut a0[0x96][8] as *mut [u8; 16]);
  v120 = **(&mut a0[0x97][8] as *mut *mut i64);
  **(&mut a0[0x97][8] as *mut *mut i64) = v120 + 1;
  v24 = v19;
  v2 = v127;
  v215 = v172;
  v276 = v147;
  v277 = v171;
  v278 = v194;
  v279 = v216;
  v280 = v129;
  v25 = v111;
  v28 = v206;
  v128 = v136;
  v29 = v158;
  v30 = v743;
  v799._0_16_ = v17;
  v800._0_16_ = v18;
  v801 = v133;
  v855 = v274;
  v856 = v275;
  v857 = v115;
  v858 = v796;
  v859 = v797;
  v860 = v798;
  v861 = v109;
  v863 = v290;
  v865 = v167;
  v866 = v192;
  v867 = v214;
  v868 = v237;
  v869 = v166;
  v870 = v191;
  v871 = v213;
  v872 = v236;
  v873 = v165;
  v874 = v190;
  v875 = v212;
  v876 = v235;
  v877 = v164;
  v878 = v189;
  v879 = v211;
  v880 = v234;
  v881 = v163;
  v882 = v188;
  v883 = v210;
  v884 = v233;
  v885 = v162;
  v886 = v187;
  v953._0_16_ = v169;
  v954 = v204;
  v955 = v227;
  v956 = v156;
  v957 = v181;
  v958 = v203;
  v959 = v226;
  v960 = v155;
  v961 = v180;
  v962 = v202;
  v963 = v225;
  v964 = v154;
  v965 = v179;
  v966 = v201;
  v967 = v224;
  v968 = v153;
  v969 = v178;
  v970 = v200;
  v971 = v223;
  v972 = v152;
  v973 = v177;
  v974 = v199;
  v975 = v222;
  v976 = v151;
  v977 = v176;
  v978 = v198;
  v979 = v221;
  v980 = v150;
  v981 = v175;
  v982 = v197;
  v983 = v220;
  v984 = v149;
  v985 = v174;
  v986 = v196;
  v987 = v219;
  v988 = v148;
  v989 = v173;
  v990 = v195;
  v991 = v218;
  v992 = v1068;
  v993 = v1069;
  v994 = v1070;
  v995 = v1071;
  v996 = v1072;
  v997 = v1073;
  v998 = v1074;
  v999 = v1075;
  v1000 = v1076;
  v1001 = v1077;
  v1002 = v1078;
  v1003 = v1079;
  v1004 = v1080;
  v1005 = v1081;
  v1006 = v1082;
  v1007 = v1083;
  v1008 = v1084;
  v1009 = v1085;
  v1010 = v1086;
  v1011 = v1087;
  v1012 = v1088;
  v1013 = v1089;
  v1014 = v1090;
  v1015 = v1091;
  v1016 = v1092;
  v1017 = v1093;
  v1018 = v1094;
  v1019 = v1095;
  v1020 = v1096;
  v1021 = v1097;
  v1022 = v1098;
  v1023 = v1099;
  v1024 = v1100;
  v1025 = v1101;
  v1026 = v1102;
  v1027 = v1103;
  v1028 = v1104;
  v1029 = v1105;
  v1030 = v1106;
  v1031 = v1107;
  v1032 = v1108;
  v1033 = v1109;
  v1034 = v1110;
  v1035 = v1111;
  v1036 = v1112;
  v1037 = v1113;
  v1038 = v1114;
  v1039 = v1115;
  v1040 = v1116;
  v1041 = v1117;
  v1042 = v1118;
  v1043 = v1119;
  v1044 = v1120;
  v1045 = v1121;
  v1046 = v1122;
  v1047 = v1123;
  v1048 = v1124;
  v1049 = v1125;
  v1050 = v1126;
  v1051 = v1127;
  v1052 = v1128;
  v1053 = v1129;
  v1054 = v1130;
  v1055 = v1131;
  v1056 = v1132;
  v1057 = v1133;
  v1058 = v1134;
  v1059 = v1135;
  v1060 = v1136;
  v1061 = v1137;
  v1062 = v1138;
  v1063 = v1139;
  v1064 = v1140;
  v1065 = v1141;
  v1066 = v1142;
  v1067 = v1143;
  v67 = v1100;
  v68 = v1101;
  v69 = v1102;
  v70 = v1103;
  v71 = v1096;
  v72 = v1097;
  v73 = v1098;
  v74 = v1099;
  v75 = v1092;
  v76 = v1093;
  v77 = v1094;
  v78 = v1095;
  v79 = v1088;
  v80 = v1089;
  v81 = v1090;
  v82 = v1091;
  v83 = v1084;
  v84 = v1085;
  v85 = v1086;
  v86 = v1087;
  v87 = v1080;
  v88 = v1081;
  v89 = v1082;
  v90 = v1083;
  v91 = v1076;
  v92 = v1077;
  v93 = v1078;
  v94 = v1079;
  v95 = v1072;
  v96 = v1073;
  v97 = v1074;
  v98 = v1075;
  v99 = v1068;
  v100 = v1069;
  v101 = v1070;
  v102 = v1071;
  v1180 = v208;
  v1181 = v230;
  v1182 = v159;
  v1183 = v183;
  v1184 = v207;
  v1185 = v229;
  if v120 < 0 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  v140 = *(&mut a0[0x97][8] as *mut u64);
  v131 = **(a0[0x98] as *mut *mut u64);
  **(a0[0x98] as *mut *mut u64) = v131 + 1;
  v25 = v111;
  v30 = v743;
  v67 = v1100;
  v68 = v1101;
  v69 = v1102;
  v70 = v1103;
  v71 = v1096;
  v72 = v1097;
  v73 = v1098;
  v74 = v1099;
  v75 = v1092;
  v76 = v1093;
  v77 = v1094;
  v78 = v1095;
  v79 = v1088;
  v80 = v1089;
  v81 = v1090;
  v82 = v1091;
  v83 = v1084;
  v84 = v1085;
  v85 = v1086;
  v86 = v1087;
  v87 = v1080;
  v88 = v1081;
  v89 = v1082;
  v90 = v1083;
  v91 = v1076;
  v92 = v1077;
  v93 = v1078;
  v94 = v1079;
  v95 = v1072;
  v96 = v1073;
  v97 = v1074;
  v98 = v1075;
  v99 = v1068;
  v100 = v1069;
  v101 = v1070;
  v102 = v1071;
  if 0xffffffffffffffff <= v131 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  v142 = *(a0[0x98] as *mut u64);
  v120 = **(&mut a0[0x98][8] as *mut *mut i64);
  **(&mut a0[0x98][8] as *mut *mut i64) = v120 + 1;
  v25 = v111;
  v30 = v743;
  v67 = v1100;
  v68 = v1101;
  v69 = v1102;
  v70 = v1103;
  v71 = v1096;
  v72 = v1097;
  v73 = v1098;
  v74 = v1099;
  v75 = v1092;
  v76 = v1093;
  v77 = v1094;
  v78 = v1095;
  v79 = v1088;
  v80 = v1089;
  v81 = v1090;
  v82 = v1091;
  v83 = v1084;
  v84 = v1085;
  v85 = v1086;
  v86 = v1087;
  v87 = v1080;
  v88 = v1081;
  v89 = v1082;
  v90 = v1083;
  v91 = v1076;
  v92 = v1077;
  v93 = v1078;
  v94 = v1079;
  v95 = v1072;
  v96 = v1073;
  v97 = v1074;
  v98 = v1075;
  v99 = v1068;
  v100 = v1069;
  v101 = v1070;
  v102 = v1071;
  if v120 < 0 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  v134 = *(&mut a0[0x98][8] as *mut u64);
  v953._0_8_ = SUB168(v169,0);
  v953._8_8_ = SUB168(v169,8);
  v749 = v953._0_8_;
  v750 = v953._8_8_;
  v733 = v114._0_8_;
  v734 = v114._8_8_;
  v270 = ((v209 as u64) >> 0x38) as u8;
  v269 = v209 as [u8; 7];
  v272 = ((v231 as u64) >> 0x38) as u8;
  v271 = v231 as [u8; 7];
  v268 = ((v185 as u64) >> 0x38) as u8;
  v267 = v185 as [u8; 7];
  v135 = *a6 as *mut i64;
  v120 = *v135;
  *v135 = v120 + 1;
  v23 = v110._0_16_;
  v125 = v111;
  v119 = v291;
  v262 = v292;
  v168 = v263._0_16_;
  v146 = v264;
  v139 = v265;
  v193 = v266;
  v25 = v111;
  v590._0_16_ = v1144._0_16_;
  v591 = v811;
  v592 = v812;
  v593 = v813;
  v594 = v814;
  v595 = v815;
  v596 = v816;
  v597 = v817;
  v598 = v818;
  v599 = v819;
  v600 = v820;
  v601 = v821;
  v602 = v822;
  v603 = v823;
  v604 = v824;
  v605 = v825;
  v606 = v826;
  v607 = v827;
  v608 = v828;
  v609 = v829;
  v610 = v830;
  v611 = v831;
  v612 = v832;
  v613 = v833;
  v614 = v834;
  v615 = v835;
  v616 = v836;
  v617 = v837;
  v618 = v838;
  v619 = v839;
  v620 = v840;
  v621 = v841;
  v622 = v842;
  v623 = v843;
  v624 = v844;
  v625 = v845;
  v626 = v846;
  v627 = v847;
  v628 = v848;
  v629 = v849;
  v630 = v850;
  v631 = v851;
  v632 = v852;
  v633 = v853;
  v634 = v854;
  v635 = v274;
  v636 = v275;
  v637 = v115;
  v638 = v796;
  v639 = v797;
  v640 = v798;
  v641 = v109;
  v642 = v862;
  v643 = v290;
  v644 = v864;
  v645 = v167;
  v646 = v192;
  v647 = v214;
  v648 = v237;
  v649 = v166;
  v650 = v191;
  v651 = v213;
  v652 = v236;
  v653 = v165;
  v654 = v190;
  v655 = v212;
  v656 = v235;
  v657 = v164;
  v658 = v189;
  v659 = v211;
  v660 = v234;
  v661 = v163;
  v662 = v188;
  v663 = v210;
  v664 = v233;
  v665 = v162;
  v666 = v187;
  v667 = v887;
  v668 = v888;
  v669 = v889;
  v670 = v890;
  v671 = v891;
  v672 = v892;
  v673 = v893;
  v674 = v894;
  v675 = v895;
  v676 = v896;
  v677 = v897;
  v678 = v898;
  v679 = v899;
  v680 = v900;
  v681 = v901;
  v682 = v902;
  v683 = v903;
  v684 = v904;
  v685 = v905;
  v686 = v906;
  v687 = v907;
  v688 = v908;
  v689 = v909;
  v690 = v910;
  v691 = v911;
  v692 = v912;
  v693 = v913;
  v694 = v914;
  v695 = v915;
  v696 = v916;
  v697 = v917;
  v698 = v918;
  v699 = v919;
  v700 = v920;
  v701 = v921;
  v702 = v922;
  v703 = v923;
  v704 = v924;
  v705 = v925;
  v706 = v926;
  v707 = v927;
  v708 = v928;
  v709 = v929;
  v710 = v930;
  v711 = v931;
  v712 = v932;
  v713 = v933;
  v714 = v934;
  v715 = v935;
  v716 = v936;
  v717 = v937;
  v718 = v938;
  v719 = v939;
  v720 = v940;
  v721 = v941;
  v722 = v942;
  v723 = v943;
  v724 = v944;
  v725 = v945;
  v726 = v946;
  v727 = v947;
  v728 = v948;
  v729 = v949;
  v730 = v950;
  v731 = v951;
  v732 = v952;
  v735 = v208;
  v736 = v230;
  v737 = v159;
  v738 = v183;
  v739 = v207;
  v740 = v229;
  v26 = v741._0_16_;
  v742 = v158;
  v27 = v743;
  v744 = v157;
  v745 = v182;
  v746 = v205;
  v747 = v228;
  v748 = v133;
  v751 = v204;
  v752 = v227;
  v753 = v156;
  v754 = v181;
  v755 = v203;
  v756 = v226;
  v757 = v155;
  v758 = v180;
  v759 = v202;
  v760 = v225;
  v761 = v154;
  v762 = v179;
  v763 = v201;
  v764 = v224;
  v765 = v153;
  v766 = v178;
  v767 = v200;
  v768 = v223;
  v769 = v152;
  v770 = v177;
  v771 = v199;
  v772 = v222;
  v773 = v151;
  v774 = v176;
  v775 = v198;
  v776 = v221;
  v777 = v150;
  v778 = v175;
  v779 = v197;
  v780 = v220;
  v781 = v149;
  v782 = v174;
  v783 = v196;
  v784 = v219;
  v785 = v148;
  v786 = v173;
  v787 = v195;
  v788 = v218;
  v113[0] = v121;
  v113[1] = v217 as *mut [u8; 16];
  v789 = v127;
  v790 = v172;
  v791 = v147;
  v792 = v171;
  v793 = v194;
  v794 = v216;
  v795 = v129;
  v30 = v743;
  v31 = v1068;
  v32 = v1069;
  v33 = v1070;
  v34 = v1071;
  v35 = v1072;
  v36 = v1073;
  v37 = v1074;
  v38 = v1075;
  v39 = v1076;
  v40 = v1077;
  v41 = v1078;
  v42 = v1079;
  v43 = v1080;
  v44 = v1081;
  v45 = v1082;
  v46 = v1083;
  v47 = v1084;
  v48 = v1085;
  v49 = v1086;
  v50 = v1087;
  v51 = v1088;
  v52 = v1089;
  v53 = v1090;
  v54 = v1091;
  v55 = v1092;
  v56 = v1093;
  v57 = v1094;
  v58 = v1095;
  v59 = v1096;
  v60 = v1097;
  v61 = v1098;
  v62 = v1099;
  v63 = v1100;
  v64 = v1101;
  v65 = v1102;
  v66 = v1103;
  v67 = v1108;
  v68 = v1109;
  v69 = v1110;
  v70 = v1111;
  v71 = v1112;
  v72 = v1113;
  v73 = v1114;
  v74 = v1115;
  v75 = v1116;
  v76 = v1117;
  v77 = v1118;
  v78 = v1119;
  v79 = v1120;
  v80 = v1121;
  v81 = v1122;
  v82 = v1123;
  v83 = v1124;
  v84 = v1125;
  v85 = v1126;
  v86 = v1127;
  v87 = v1128;
  v88 = v1129;
  v89 = v1130;
  v90 = v1131;
  v91 = v1132;
  v92 = v1133;
  v93 = v1134;
  v94 = v1135;
  v95 = v1136;
  v96 = v1137;
  v97 = v1138;
  v98 = v1139;
  v99 = v1140;
  v100 = v1141;
  v101 = v1142;
  v102 = v1143;
  if v120 < 0 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  v4 = *(&mut a6[5] as *mut u16);
  v138 = a6[1] as *mut i64;
  v120 = *v138;
  *v138 = v120 + 1;
  v25 = v111;
  v30 = v743;
  if v120 < 0 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  v170 = *(&mut a6[2] as *mut [u8; 16]);
  v120 = *(a6[3] as *mut i64);
  *(a6[3] as *mut i64) = v120 + 1;
  v25 = v111;
  v30 = v743;
  if v120 < 0 {
    /* kuna: unstructured goto to label_1053c8b48 */ panic!("kuna: unstructured goto to label_1053c8b48");
  }
  v128 = a6[4];
  v346 = v256._0_8_;
  v347 = v256._8_8_;
  v348 = v257._0_8_;
  v349 = v257._8_8_;
  v350 = v258;
  v351 = v259;
  v338 = v252._0_8_;
  v339 = v252._8_8_;
  v340 = v253._0_8_;
  v341 = v253._8_8_;
  v344 = v255._0_8_;
  v345 = v255._8_8_;
  v342 = v254._0_8_;
  v343 = v254._8_8_;
  v330 = v116._0_8_;
  v331 = v116._8_8_;
  v332 = v249._0_8_;
  v333 = v249._8_8_;
  v336 = v251._0_8_;
  v337 = v251._8_8_;
  v334 = v250._0_8_;
  v335 = v250._8_8_;
  v465 = v953._0_8_;
  v466 = v953._8_8_;
  v448 = v114._0_8_;
  v449 = v114._8_8_;
  v6[0xf] = v268;
  v6._0_15_ = v14;
  v7[0xf] = v272;
  v7._0_15_ = v15;
  v289 = ((v862 as u64) >> 8) as [u8; 7];
  v288 = v862 as u8;
  v292 = ((v864 as u64) >> 0x20) as u32;
  v291 = v864 as u32;
  v119 = v21;
  v262 = v22;
  v114._0_16_ = v16;
  v352 = v167;
  v353 = v192;
  v354 = v214;
  v355 = v237;
  v356 = v166;
  v357 = v191;
  v358 = v213;
  v359 = v236;
  v360 = v165;
  v361 = v190;
  v362 = v212;
  v363 = v235;
  v364 = v164;
  v365 = v189;
  v366 = v211;
  v367 = v234;
  v368 = v163;
  v369 = v188;
  v370 = v210;
  v371 = v233;
  v372 = v162;
  v373 = v187;
  v374 = v887;
  v375 = v888;
  v376 = v889;
  v377 = v890;
  v378 = v891;
  v379 = v892;
  v380 = v893;
  v381 = v894;
  v382 = v895;
  v383 = v896;
  v384 = v897;
  v385 = v898;
  v386 = v899;
  v387 = v900;
  v388 = v901;
  v389 = v902;
  v390 = v903;
  v391 = v904;
  v392 = v905;
  v393 = v906;
  v394 = v907;
  v395 = v908;
  v396 = v909;
  v397 = v910;
  v398 = v911;
  v399 = v912;
  v400 = v913;
  v401 = v914;
  v402 = v915;
  v403 = v916;
  v404 = v917;
  v405 = v918;
  v406 = v919;
  v407 = v920;
  v408 = v921;
  v409 = v922;
  v410 = v923;
  v411 = v924;
  v412 = v925;
  v413 = v926;
  v414 = v927;
  v415 = v928;
  v416 = v161;
  v417 = v186;
  v418 = v111;
  v419 = v232;
  v420 = v160;
  v421 = v184;
  v422 = v264;
  v423 = v265;
  v424 = v929;
  v425 = v930;
  v426 = v931;
  v427 = v932;
  v428 = v933;
  v429 = v934;
  v430 = v935;
  v431 = v936;
  v432 = v937;
  v433 = v938;
  v434 = v939;
  v435 = v940;
  v436 = v941;
  v437 = v942;
  v438 = v943;
  v439 = v944;
  v440 = v945;
  v441 = v946;
  v442 = v947;
  v443 = v948;
  v444 = v949;
  v445 = v950;
  v446 = v951;
  v447 = v952;
  v450 = v208;
  v451 = v230;
  v452 = v159;
  v453 = v183;
  v454 = v207;
  v455 = v229;
  v456 = v206;
  v457 = v136;
  v458 = v158;
  v459 = v743;
  v460 = v157;
  v461 = v182;
  v462 = v205;
  v463 = v228;
  v464 = v133;
  v467 = v204;
  v468 = v227;
  v469 = v156;
  v470 = v181;
  v471 = v203;
  v472 = v226;
  v473 = v155;
  v474 = v180;
  v475 = v202;
  v476 = v225;
  v477 = v154;
  v478 = v179;
  v479 = v201;
  v480 = v224;
  v481 = v153;
  v482 = v178;
  v483 = v200;
  v484 = v223;
  v485 = v152;
  v486 = v177;
  v487 = v199;
  v488 = v222;
  v489 = v151;
  v490 = v176;
  v491 = v198;
  v492 = v221;
  v493 = v150;
  v494 = v175;
  v495 = v197;
  v496 = v220;
  v497 = v149;
  v498 = v174;
  v499 = v196;
  v500 = v219;
  v501 = v148;
  v502 = v173;
  v503 = v195;
  v504 = v218;
  v505 = v1068;
  v506 = v1069;
  v507 = v1070;
  v508 = v1071;
  v509 = v1072;
  v510 = v1073;
  v511 = v1074;
  v512 = v1075;
  v513 = v1076;
  v514 = v1077;
  v515 = v1078;
  v516 = v1079;
  v517 = v1080;
  v518 = v1081;
  v519 = v1082;
  v520 = v1083;
  v521 = v1084;
  v522 = v1085;
  v523 = v1086;
  v524 = v1087;
  v525 = v1088;
  v526 = v1089;
  v527 = v1090;
  v528 = v1091;
  v529 = v1092;
  v530 = v1093;
  v531 = v1094;
  v532 = v1095;
  v533 = v1096;
  v534 = v1097;
  v535 = v1098;
  v536 = v1099;
  v537 = v1100;
  v538 = v1101;
  v539 = v1102;
  v540 = v1103;
  v541 = v1104;
  v542 = v1105;
  v543 = v1106;
  v544 = v1107;
  v545 = v1108;
  v546 = v1109;
  v547 = v1110;
  v548 = v1111;
  v549 = v1112;
  v550 = v1113;
  v551 = v1114;
  v552 = v1115;
  v553 = v1116;
  v554 = v1117;
  v555 = v1118;
  v556 = v1119;
  v557 = v1120;
  v558 = v1121;
  v559 = v1122;
  v560 = v1123;
  v561 = v1124;
  v562 = v1125;
  v563 = v1126;
  v564 = v1127;
  v565 = v1128;
  v566 = v1129;
  v567 = v1130;
  v568 = v1131;
  v569 = v1132;
  v570 = v1133;
  v571 = v1134;
  v572 = v1135;
  v573 = v1136;
  v574 = v1137;
  v575 = v1138;
  v576 = v1139;
  v577 = v1140;
  v578 = v1141;
  v579 = v1142;
  v580 = v1143;
  v581 = v121;
  v582 = v217;
  v583 = v127;
  v584 = v172;
  v585 = v147;
  v586 = v171;
  v587 = v194;
  v588 = v216;
  v589 = v129;
  v1146 = v813;
  v1147 = v814;
  v1148 = v815;
  v1149 = v816;
  v1150 = v817;
  v1151 = v818;
  v1152 = v819;
  v1153 = v820;
  v1154 = v821;
  v1155 = v822;
  v1156 = v823;
  v1157 = v824;
  v1158 = v825;
  v1159 = v826;
  v1160 = v827;
  v1161 = v828;
  v1162 = v829;
  v1163 = v830;
  v1164 = v831;
  v1165 = v832;
  v1166 = v833;
  v1167 = v834;
  v1168 = v835;
  v1169 = v836;
  v1170 = v837;
  v1171 = v838;
  v1172 = v839;
  v1173 = v840;
  v1174 = v841;
  v1175 = v842;
  v1176 = v843;
  v1177 = v844;
  v1178 = v845;
  v1179 = v846;
  v1180 = v847;
  v1181 = v848;
  v1182 = v849;
  v1183 = v850;
  v1184 = v851;
  v1185 = v852;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v127 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb78,8) as *mut [u8; 16];
  if v127 != core::ptr::null_mut__ {
    *(v127[2] as *mut *mut [u8; 16]) = v583;
    *(&mut v127[2][8] as *mut u64) = v584;
    *(v127[3] as *mut u64) = v585;
    *(&mut v127[3][8] as *mut u64) = v586;
    *(v127[4] as *mut u64) = v587;
    *(&mut v127[4][8] as *mut u64) = v588;
    *(*v127 as *mut u64) = 1;
    *(&mut (*v127)[8] as *mut u64) = 1;
    *(v127[1] as *mut *mut [u8; 16]) = v581;
    *(&mut v127[1][8] as *mut u64) = v582;
    *(v127[5] as *mut u64) = v589;
    *(&mut v127[5][8] as *mut *mut u64) = v124;
    *(v127[6] as *mut u64) = v577;
    *(&mut v127[6][8] as *mut u64) = v578;
    *(v127[7] as *mut u64) = v579;
    *(&mut v127[7][8] as *mut u64) = v580;
    *(v127[8] as *mut u64) = v573;
    *(&mut v127[8][8] as *mut u64) = v574;
    *(v127[9] as *mut u64) = v575;
    *(&mut v127[9][8] as *mut u64) = v576;
    *(v127[10] as *mut u64) = v569;
    *(&mut v127[10][8] as *mut u64) = v570;
    *(v127[0xb] as *mut u64) = v571;
    *(&mut v127[0xb][8] as *mut u64) = v572;
    *(v127[0xc] as *mut u64) = v565;
    *(&mut v127[0xc][8] as *mut u64) = v566;
    *(v127[0xd] as *mut u64) = v567;
    *(&mut v127[0xd][8] as *mut u64) = v568;
    *(v127[0xe] as *mut u64) = v561;
    *(&mut v127[0xe][8] as *mut u64) = v562;
    *(v127[0xf] as *mut u64) = v563;
    *(&mut v127[0xf][8] as *mut u64) = v564;
    *(v127[0x10] as *mut u64) = v557;
    *(&mut v127[0x10][8] as *mut u64) = v558;
    *(v127[0x11] as *mut u64) = v559;
    *(&mut v127[0x11][8] as *mut u64) = v560;
    *(v127[0x12] as *mut u64) = v553;
    *(&mut v127[0x12][8] as *mut u64) = v554;
    *(v127[0x13] as *mut u64) = v555;
    *(&mut v127[0x13][8] as *mut u64) = v556;
    *(v127[0x14] as *mut u64) = v549;
    *(&mut v127[0x14][8] as *mut u64) = v550;
    *(v127[0x15] as *mut u64) = v551;
    *(&mut v127[0x15][8] as *mut u64) = v552;
    *(v127[0x16] as *mut u64) = v545;
    *(&mut v127[0x16][8] as *mut u64) = v546;
    *(v127[0x17] as *mut u64) = v547;
    *(&mut v127[0x17][8] as *mut u64) = v548;
    *(v127[0x18] as *mut u64) = v541;
    *(&mut v127[0x18][8] as *mut u64) = v542;
    *(v127[0x19] as *mut u64) = v543;
    *(&mut v127[0x19][8] as *mut u64) = v544;
    *(v127[0x1a] as *mut u64) = v537;
    *(&mut v127[0x1a][8] as *mut u64) = v538;
    *(v127[0x1b] as *mut u64) = v539;
    *(&mut v127[0x1b][8] as *mut u64) = v540;
    *(v127[0x1c] as *mut u64) = v533;
    *(&mut v127[0x1c][8] as *mut u64) = v534;
    *(v127[0x1d] as *mut u64) = v535;
    *(&mut v127[0x1d][8] as *mut u64) = v536;
    *(v127[0x1e] as *mut u64) = v529;
    *(&mut v127[0x1e][8] as *mut u64) = v530;
    *(v127[0x1f] as *mut u64) = v531;
    *(&mut v127[0x1f][8] as *mut u64) = v532;
    *(v127[0x20] as *mut u64) = v525;
    *(&mut v127[0x20][8] as *mut u64) = v526;
    *(v127[0x21] as *mut u64) = v527;
    *(&mut v127[0x21][8] as *mut u64) = v528;
    *(v127[0x22] as *mut u64) = v521;
    *(&mut v127[0x22][8] as *mut u64) = v522;
    *(v127[0x23] as *mut u64) = v523;
    *(&mut v127[0x23][8] as *mut u64) = v524;
    *(v127[0x24] as *mut u64) = v517;
    *(&mut v127[0x24][8] as *mut u64) = v518;
    *(v127[0x25] as *mut u64) = v519;
    *(&mut v127[0x25][8] as *mut u64) = v520;
    *(v127[0x26] as *mut u64) = v513;
    *(&mut v127[0x26][8] as *mut u64) = v514;
    *(v127[0x27] as *mut u64) = v515;
    *(&mut v127[0x27][8] as *mut u64) = v516;
    *(v127[0x28] as *mut u64) = v509;
    *(&mut v127[0x28][8] as *mut u64) = v510;
    *(v127[0x29] as *mut u64) = v511;
    *(&mut v127[0x29][8] as *mut u64) = v512;
    *(v127[0x2a] as *mut u64) = v505;
    *(&mut v127[0x2a][8] as *mut u64) = v506;
    *(v127[0x2b] as *mut u64) = v507;
    *(&mut v127[0x2b][8] as *mut u64) = v508;
    *(v127[0x2c] as *mut u64) = v501;
    *(&mut v127[0x2c][8] as *mut u64) = v502;
    *(v127[0x2d] as *mut u64) = v503;
    *(&mut v127[0x2d][8] as *mut u64) = v504;
    *(v127[0x2e] as *mut u64) = v497;
    *(&mut v127[0x2e][8] as *mut u64) = v498;
    *(v127[0x2f] as *mut u64) = v499;
    *(&mut v127[0x2f][8] as *mut u64) = v500;
    *(v127[0x30] as *mut u64) = v493;
    *(&mut v127[0x30][8] as *mut u64) = v494;
    *(v127[0x31] as *mut u64) = v495;
    *(&mut v127[0x31][8] as *mut u64) = v496;
    *(v127[0x32] as *mut u64) = v489;
    *(&mut v127[0x32][8] as *mut u64) = v490;
    *(v127[0x33] as *mut u64) = v491;
    *(&mut v127[0x33][8] as *mut u64) = v492;
    *(v127[0x34] as *mut u64) = v485;
    *(&mut v127[0x34][8] as *mut u64) = v486;
    *(v127[0x35] as *mut u64) = v487;
    *(&mut v127[0x35][8] as *mut u64) = v488;
    *(v127[0x36] as *mut u64) = v481;
    *(&mut v127[0x36][8] as *mut u64) = v482;
    *(v127[0x37] as *mut u64) = v483;
    *(&mut v127[0x37][8] as *mut u64) = v484;
    *(v127[0x38] as *mut u64) = v477;
    *(&mut v127[0x38][8] as *mut u64) = v478;
    *(v127[0x39] as *mut u64) = v479;
    *(&mut v127[0x39][8] as *mut u64) = v480;
    *(v127[0x3a] as *mut u64) = v473;
    *(&mut v127[0x3a][8] as *mut u64) = v474;
    *(v127[0x3b] as *mut u64) = v475;
    *(&mut v127[0x3b][8] as *mut u64) = v476;
    *(v127[0x3c] as *mut u64) = v469;
    *(&mut v127[0x3c][8] as *mut u64) = v470;
    *(v127[0x3d] as *mut u64) = v471;
    *(&mut v127[0x3d][8] as *mut u64) = v472;
    *(v127[0x3e] as *mut u64) = v465;
    *(&mut v127[0x3e][8] as *mut u64) = v466;
    *(v127[0x3f] as *mut *mut [u8; 16]) = v467;
    *(&mut v127[0x3f][8] as *mut u64) = v468;
    *(v127[0x40] as *mut *mut [u8; 16]) = v456;
    *(&mut v127[0x40][8] as *mut i64) = v457;
    *(v127[0x44] as *mut u64) = v464;
    *(v127[0x43] as *mut u64) = v462;
    *(&mut v127[0x43][8] as *mut u64) = v463;
    *(v127[0x42] as *mut u64) = v460;
    *(&mut v127[0x42][8] as *mut u64) = v461;
    *(v127[0x41] as *mut *mut [u8; 16]) = v458;
    *(&mut v127[0x41][8] as *mut u64) = v459;
    *(&mut v127[0x44][8] as *mut *mut [u8; 16]) = v144;
    *(v127[0x46] as *mut *mut [u8; 16]) = v454;
    *(&mut v127[0x46][8] as *mut u64) = v455;
    *(v127[0x45] as *mut *mut [u8; 16]) = v452;
    *(&mut v127[0x45][8] as *mut u64) = v453;
    *(v127[0x48] as *mut *mut [u8; 16]) = v450;
    *(&mut v127[0x48][8] as *mut u64) = v451;
    *(v127[0x47] as *mut u64) = v448;
    *(&mut v127[0x47][8] as *mut u64) = v449;
    *(v127[0x49] as *mut u64) = 0;
    *(&mut v127[0x49][8] as *mut *mut u64) = v137;
    *(v127[0x4a] as *mut *mut i64) = v141;
    *(&mut v127[0x4a][8] as *mut u64) = v444;
    *(v127[0x4b] as *mut u64) = v445;
    *(&mut v127[0x4b][8] as *mut u64) = v446;
    *(v127[0x4c] as *mut u64) = v447;
    *(&mut v127[0x4c][8] as *mut u64) = v440;
    *(v127[0x4d] as *mut u64) = v441;
    *(&mut v127[0x4d][8] as *mut u64) = v442;
    *(v127[0x4e] as *mut u64) = v443;
    *(&mut v127[0x4e][8] as *mut u64) = v436;
    *(v127[0x4f] as *mut u64) = v437;
    *(&mut v127[0x4f][8] as *mut u64) = v438;
    *(v127[0x50] as *mut u64) = v439;
    *(&mut v127[0x50][8] as *mut u64) = v432;
    *(v127[0x51] as *mut u64) = v433;
    *(&mut v127[0x51][8] as *mut u64) = v434;
    *(v127[0x52] as *mut u64) = v435;
    *(&mut v127[0x52][8] as *mut u64) = v428;
    *(v127[0x53] as *mut u64) = v429;
    *(&mut v127[0x53][8] as *mut u64) = v430;
    *(v127[0x54] as *mut u64) = v431;
    *(&mut v127[0x54][8] as *mut u64) = v424;
    *(v127[0x55] as *mut u64) = v425;
    *(&mut v127[0x55][8] as *mut u64) = v426;
    *(v127[0x56] as *mut u64) = v427;
    *(&mut v127[0x56][8] as *mut *mut [u8; 16]) = v416;
    *(v127[0x57] as *mut u64) = v417;
    *(&mut v127[0x57][8] as *mut *mut [u8; 16]) = v418;
    *(v127[0x58] as *mut u64) = v419;
    *(&mut v127[0x5a][8] as *mut u64) = v6._0_8_;
    *(v127[0x5b] as *mut u64) = v6._8_8_;
    *(&mut v127[0x5b][8] as *mut u64) = v7._0_8_;
    *(v127[0x5c] as *mut u64) = v7._8_8_;
    *(&mut v127[0x58][8] as *mut u64) = v420;
    *(v127[0x59] as *mut u64) = v421;
    *(&mut v127[0x59][8] as *mut u64) = v422;
    *(v127[0x5a] as *mut u64) = v423;
    *(&mut v127[0x5c][8] as *mut u64) = v412;
    *(v127[0x5d] as *mut u64) = v413;
    *(&mut v127[0x5d][8] as *mut u64) = v414;
    *(v127[0x5e] as *mut u64) = v415;
    *(&mut v127[0x5e][8] as *mut u64) = v408;
    *(v127[0x5f] as *mut u64) = v409;
    *(&mut v127[0x5f][8] as *mut u64) = v410;
    *(v127[0x60] as *mut u64) = v411;
    *(&mut v127[0x60][8] as *mut u64) = v404;
    *(v127[0x61] as *mut u64) = v405;
    *(&mut v127[0x61][8] as *mut u64) = v406;
    *(v127[0x62] as *mut u64) = v407;
    *(&mut v127[0x62][8] as *mut u64) = v400;
    *(v127[99] as *mut u64) = v401;
    *(&mut v127[99][8] as *mut u64) = v402;
    *(v127[100] as *mut u64) = v403;
    *(&mut v127[100][8] as *mut u64) = v396;
    *(v127[0x65] as *mut u64) = v397;
    *(&mut v127[0x65][8] as *mut u64) = v398;
    *(v127[0x66] as *mut u64) = v399;
    *(&mut v127[0x66][8] as *mut u64) = v392;
    *(v127[0x67] as *mut u64) = v393;
    *(&mut v127[0x67][8] as *mut u64) = v394;
    *(v127[0x68] as *mut u64) = v395;
    *(&mut v127[0x68][8] as *mut u64) = v388;
    *(v127[0x69] as *mut u64) = v389;
    *(&mut v127[0x69][8] as *mut u64) = v390;
    *(v127[0x6a] as *mut u64) = v391;
    *(&mut v127[0x6a][8] as *mut u64) = v384;
    *(v127[0x6b] as *mut u64) = v385;
    *(&mut v127[0x6b][8] as *mut u64) = v386;
    *(v127[0x6c] as *mut u64) = v387;
    *(&mut v127[0x6c][8] as *mut u64) = v380;
    *(v127[0x6d] as *mut u64) = v381;
    *(&mut v127[0x6d][8] as *mut u64) = v382;
    *(v127[0x6e] as *mut u64) = v383;
    *(&mut v127[0x6e][8] as *mut u64) = v376;
    *(v127[0x6f] as *mut u64) = v377;
    *(&mut v127[0x6f][8] as *mut u64) = v378;
    *(v127[0x70] as *mut u64) = v379;
    *(&mut v127[0x70][8] as *mut u64) = v372;
    *(v127[0x71] as *mut u64) = v373;
    *(&mut v127[0x71][8] as *mut u64) = v374;
    *(v127[0x72] as *mut u64) = v375;
    *(&mut v127[0x72][8] as *mut u64) = v368;
    *(v127[0x73] as *mut u64) = v369;
    *(&mut v127[0x73][8] as *mut u64) = v370;
    *(v127[0x74] as *mut u64) = v371;
    *(&mut v127[0x74][8] as *mut u64) = v364;
    *(v127[0x75] as *mut u64) = v365;
    *(&mut v127[0x75][8] as *mut u64) = v366;
    *(v127[0x76] as *mut u64) = v367;
    *(&mut v127[0x76][8] as *mut u64) = v360;
    *(v127[0x77] as *mut u64) = v361;
    *(&mut v127[0x77][8] as *mut u64) = v362;
    *(v127[0x78] as *mut u64) = v363;
    *(&mut v127[0x78][8] as *mut u64) = v356;
    *(v127[0x79] as *mut u64) = v357;
    *(&mut v127[0x79][8] as *mut u64) = v358;
    *(v127[0x7a] as *mut u64) = v359;
    *(&mut v127[0x7a][8] as *mut u64) = v352;
    *(v127[0x7b] as *mut u64) = v353;
    *(&mut v127[0x7b][8] as *mut u64) = v354;
    *(v127[0x7c] as *mut u64) = v355;
    *(&mut v127[0x7c][8] as *mut *mut [u8; 16]) = v109;
    *(v127[0x7d] as *mut u64) = CONCAT71(v289,v288);
    *(&mut v127[0x7d][8] as *mut *mut [u8; 16]) = v290;
    *(v127[0x7e] as *mut u64) = CONCAT44(v292,v291);
    *(&mut v127[0x7e][8] as *mut *mut [u8; 16]) = v115;
    *(v127[0x7f] as *mut i64) = v796;
    *(&mut v127[0x7f][8] as *mut *mut [u8; 16]) = v797;
    *(v127[0x80] as *mut u64) = v798;
    *(&mut v127[0x80][8] as *mut u64) = v114._0_8_;
    *(v127[0x81] as *mut u64) = v114._8_8_;
    *(&mut v127[0x81][8] as *mut *mut [u8; 16]) = v274;
    *(v127[0x82] as *mut u64) = v275;
    *(&mut v127[0x82][8] as *mut *mut [u8; 16]) = v1182;
    *(v127[0x83] as *mut u64) = v1183;
    *(&mut v127[0x83][8] as *mut *mut [u8; 16]) = v1184;
    *(v127[0x84] as *mut u64) = v1185;
    *(&mut v127[0x84][8] as *mut u64) = v1178;
    *(v127[0x85] as *mut u64) = v1179;
    *(&mut v127[0x85][8] as *mut *mut [u8; 16]) = v1180;
    *(v127[0x86] as *mut u64) = v1181;
    *(&mut v127[0x86][8] as *mut u64) = v1174;
    *(v127[0x87] as *mut u64) = v1175;
    *(&mut v127[0x87][8] as *mut u64) = v1176;
    *(v127[0x88] as *mut u64) = v1177;
    *(&mut v127[0x88][8] as *mut u64) = v1170;
    *(v127[0x89] as *mut u64) = v1171;
    *(&mut v127[0x89][8] as *mut u64) = v1172;
    *(v127[0x8a] as *mut u64) = v1173;
    *(&mut v127[0x8a][8] as *mut u64) = v1166;
    *(v127[0x8b] as *mut u64) = v1167;
    *(&mut v127[0x8b][8] as *mut u64) = v1168;
    *(v127[0x8c] as *mut u64) = v1169;
    *(&mut v127[0x8c][8] as *mut u64) = v1162;
    *(v127[0x8d] as *mut u64) = v1163;
    *(&mut v127[0x8d][8] as *mut u64) = v1164;
    *(v127[0x8e] as *mut u64) = v1165;
    *(&mut v127[0x8e][8] as *mut u64) = v1158;
    *(v127[0x8f] as *mut u64) = v1159;
    *(&mut v127[0x8f][8] as *mut u64) = v1160;
    *(v127[0x90] as *mut u64) = v1161;
    *(&mut v127[0x90][8] as *mut u64) = v1154;
    *(v127[0x91] as *mut u64) = v1155;
    *(&mut v127[0x91][8] as *mut u64) = v1156;
    *(v127[0x92] as *mut u64) = v1157;
    *(&mut v127[0x92][8] as *mut u64) = v1150;
    *(v127[0x93] as *mut u64) = v1151;
    *(&mut v127[0x93][8] as *mut u64) = v1152;
    *(v127[0x94] as *mut u64) = v1153;
    *(&mut v127[0x94][8] as *mut u64) = v1146;
    *(v127[0x95] as *mut u64) = v1147;
    *(&mut v127[0x95][8] as *mut u64) = v1148;
    *(v127[0x96] as *mut u64) = v1149;
    *(&mut v127[0x96][8] as *mut u64) = v1144._0_8_;
    *(v127[0x97] as *mut u64) = v1144._8_8_;
    *(&mut v127[0x97][8] as *mut u64) = v1145._0_8_;
    *(v127[0x98] as *mut u64) = v1145._8_8_;
    *(&mut v127[0x98][8] as *mut u64) = v140;
    *(v127[0x99] as *mut u64) = v142;
    *(&mut v127[0x99][8] as *mut u64) = v134;
    *(v127[0x9a] as *mut *mut i64) = v135;
    *(&mut v127[0x9a][8] as *mut *mut i64) = v138;
    v241 = SUB168(v170,0);
    v242 = SUB168(v170,8);
    *(v127[0x9b] as *mut u64) = v241;
    *(&mut v127[0x9b][8] as *mut u64) = v242;
    *(v127[0x9c] as *mut i64) = v128;
    *(&mut v127[0x9c][8] as *mut u16) = v4;
    *(v127[0x9d] as *mut *mut i64) = a2;
    *(&mut v127[0x9d][8] as *mut *mut ()) = a1;
    *(v127[0x9e] as *mut *mut u64) = v123;
    *(&mut v127[0x9e][8] as *mut u64) = 0;
    *(v127[0x9f] as *mut i64) = SUB168(v239,8);
    *(&mut v127[0x9f][8] as *mut u64) = 0;
    *(v127[0xa2] as *mut u64) = v334;
    *(&mut v127[0xa2][8] as *mut u64) = v335;
    *(v127[0xa1] as *mut u64) = v332;
    *(&mut v127[0xa1][8] as *mut u64) = v333;
    *(v127[0xa0] as *mut u64) = v330;
    *(&mut v127[0xa0][8] as *mut u64) = v331;
    *(v127[0xa6] as *mut u64) = v342;
    *(&mut v127[0xa6][8] as *mut u64) = v343;
    *(v127[0xa5] as *mut u64) = v340;
    *(&mut v127[0xa5][8] as *mut u64) = v341;
    *(v127[0xa4] as *mut u64) = v338;
    *(&mut v127[0xa4][8] as *mut u64) = v339;
    *(v127[0xa3] as *mut u64) = v336;
    *(&mut v127[0xa3][8] as *mut u64) = v337;
    *(v127[0xaa] as *mut *mut u64) = v350;
    *(&mut v127[0xaa][8] as *mut u64) = v351;
    *(v127[0xa9] as *mut u64) = v348;
    *(&mut v127[0xa9][8] as *mut u64) = v349;
    *(v127[0xa8] as *mut u64) = v346;
    *(&mut v127[0xa8][8] as *mut u64) = v347;
    *(v127[0xa7] as *mut u64) = v344;
    *(&mut v127[0xa7][8] as *mut u64) = v345;
    *(v127[0xab] as *mut u64) = 0;
    *(&mut v127[0xab][8] as *mut *mut [u8; 16]) = v130;
    *(v127[0xac] as *mut i64) = SUB168(v240,0);
    *(&mut v127[0xac][8] as *mut u64) = 0;
    v245 = SUB168(v5._0_16_,0);
    v246 = SUB168(v5._0_16_,8);
    v127[0xad] = v145._0_16_;
    *(v127[0xae] as *mut u64) = v245;
    *(&mut v127[0xae][8] as *mut u64) = v246;
    *(v127[0xaf] as *mut u64) = 0;
    *(&mut v127[0xaf][8] as *mut [u8; 16]) = v145._0_16_;
    *(&mut v127[0xb0][8] as *mut u64) = v245;
    *(v127[0xb1] as *mut u64) = v246;
    *(&mut v127[0xb1][8] as *mut u64) = 0;
    v127[0xb2][0] = 0xff;
    *(v127[0xb3] as *mut u64) = 0;
    v127[0xb3][8] = 0xff;
    *(&mut v127[0xb4][8] as *mut u64) = 0;
    v127[0xb5][0] = 0xff;
    *(v127[0xb6] as *mut u64) = 0;
    v127[0xb6][8] = 0xff;
    v146 = v118._8_8_;
    if v118._8_8_ != 0 { // branch-flip
      v135 = (v118._8_8_ * 0x69 + 0x71) as *mut i64;
      a2 = (v118._0_8_ + (v118._8_8_ * -0xd + -0xd) * 8) as *mut i64;
      v139 = 8;
    }
    else {
      v139 = 0;
    }
    if v261._8_8_ != 0 {
      v128 = *(v118._0_8_ as *mut i64);
      v141 = (v118._0_8_ + 8) as *mut i64;
      v144 = (CONCAT17(-(0 <= v128),CONCAT16(-(b'\0' <= (((v128 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v128 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v128 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v128 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v128 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v128 as u64) >> 8) as u8)),-(b'\0' <= (v128 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
      v138 = v118._0_8_ as *mut i64;
      v128 = v261._8_8_;
      loop {
        while v144 == core::ptr::null_mut__ {
          v143 = &mut v141[1];
          v136 = *v141;
          v138 = &mut v138[-0x68];
          v144 = (CONCAT17(-(0 <= v136),CONCAT16(-(b'\0' <= (((v136 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v136 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v136 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v136 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v136 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v136 as u64) >> 8) as u8)),-(b'\0' <= (v136 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
          v141 = v143;
        }
        v131 = ((v144 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v144 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
        v131 = (v131 & 0xffff0000ffff0000) >> 0x10 | (v131 & 0xffff0000ffff) << 0x10;
        v144 = (&mut v144[-1][0xf] as u64 & v144 as u64) as *mut [u8; 16];
        v122 = ((LZCOUNT(v131 >> 0x20 | v131 << 0x20) as u64) >> 3) as i32;
        v128 -= 1;
        v264 = *((v138 as i64 + -v122 as i64 * 0x68 + -0x2f) as *mut u64);
        v265 = *((v138 as i64 + -v122 as i64 * 0x68 + -0x27) as *mut u64);
        v266 = *((v138 as i64 + -v122 as i64 * 0x68 + -0x1f) as *mut u64);
        v193 = *((v138 as i64 + -v122 as i64 * 0x68 + -0x17) as *mut u64);
        v145._0_16_ = *(&mut v138[-v122 as i64 * 0xd + -2] as *mut [u8; 16]);
        v263._0_16_ = *((v138 as i64 + -v122 as i64 * 0x68 + -0x3f) as *mut [u8; 16]);
        v271 = SUB167(v145._0_16_,9);
        v270 = SUB161(v145._0_16_,8);
        v269 = SUB167(v145._0_16_,1);
        v268 = ((v193 as u64) >> 0x38) as u8;
        v267 = v193 as [u8; 7];
        v110._0_16_ = *((v138 as i64 + -v122 as i64 * 0x68 + -0x5f) as *mut [u8; 16]);
        v1 = (v138 as i64 + -v122 as i64 * 0x68 + -0x4f) as *mut [u8; 12];
        v111 = *(*v1 as *mut *mut [u8; 16]);
        v193 = *((v138 as i64 + -v122 as i64 * 0x68 + -0x47) as *mut u64);
        v13 = *v1;
        v262 = ((v193 as u64) >> 0x20) as u32;
        v119 = v193 as u32;
        if *(&mut v138[-v122 as i64 * 0xd + -0xc] as *mut u8) == 0x2 {
          /* kuna: unstructured goto to label_1053c87a0 */ panic!("kuna: unstructured goto to label_1053c87a0");
        }
        v297 = SUB161(v263._0_16_,7);
        v296 = SUB167(v263._0_16_,0);
        v299 = SUB161(v263._0_16_,0xf);
        v298 = SUB167(v263._0_16_,8);
        v112 = ((v264 as u64) >> 0x38) as u8;
        v300 = v264 as [u8; 7];
        v302 = ((v265 as u64) >> 0x38) as u8;
        v301 = v265 as [u8; 7];
        v304 = ((v266 as u64) >> 0x38) as u8;
        v303 = v266 as [u8; 7];
        v308 = SUB168(v145._0_16_,8);
        v307 = v269;
        v306 = v268;
        v5._12_4_ = v262;
        v5._0_12_ = v13;
        v291._0_1_ = SUB161(v110._0_16_,0xf);
        v290 = SUB168(v110._0_16_,7);
        v289 = SUB167(v110._0_16_,0);
        v295 = ((v193 as u64) >> 0x38) as u8;
        v294 = SUB167(v5._0_16_,8);
        v293 = SUB121(v13,7);
        v292 = SUB124(v13,3);
        v291._1_3_ = SUB123(v13,0);
        v109 = v138[-v122 as i64 * 0xd + -0xd] as *mut [u8; 16];
        v288 = *(&mut v138[-v122 as i64 * 0xd + -0xc] as *mut u8);
        v305 = v267;
        __RNvMs3_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_21SubthreadMergeTracker20start_frontier_check(&mut v127[1],&mut v109);
        if !(v128 != 0) {
          break;
        }
      }
    }
    /* kuna: unstructured goto to label_1053c8808 */ panic!("kuna: unstructured goto to label_1053c8808");
  }
// label_1053c8b94:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xb78);
// label_1053c8ba0:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6d88);
// label_1053c8bac:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6d70);
// label_1053c8bb8:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6d58);
// label_1053c8bc4:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098b6d40);
// label_1053c8bd0:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v144);
}