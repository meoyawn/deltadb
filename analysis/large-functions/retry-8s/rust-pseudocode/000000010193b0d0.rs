// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10193b0d0; symbol: __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread20commit_user_messagesNtNtCshxvaOLs88l5_5alloc6string6StringECsltTK35yF6pL_14delta_headless

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread20commit_user_messagesNtNtCshxvaOLs88l5_5alloc6string6StringECsltTK35yF6pL_14delta_headless(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: i64, mut a3: *mut u8, mut a4: *mut [u8; 16]) -> i64
{
  let mut v1: *mut i64; // x19 | x25
  let mut v2: *mut [u8; 16]; // x24
  let mut v3: i32; // stack - 0x167c | stack - 0x7af | w10 | w13 | w8
  let mut v4: u8; // stack - 0x1674 | w8 | w9
  let mut v5: bool; // tmp
  let mut v6: [u8; 16]; // q0 | q5 | ram 0x107d98dd0 | stack - 0x1058 | stack - 0x1630 | stack - 0x7c0
  let mut v7: u64; // stack - 0x10a8 | x27
  let mut v8: i64; // stack - 0x15c0 | x8
  let mut v9: i64; // stack - 0x15a8 | x12
  let mut v10: [u8; 16]; // d0 | d7 | q0 | q7 | stack - 0x1430 | stack - 0x1650 | stack - 0x16a0 | stack - 0x16b0 | x20 | x25 | x9
  let mut v11: u8; // stack - 0x1550 | w27
  let mut v12: u8; // stack - 0x1674 | stack - 0x7c0 | w8 | w9
  let mut v13: [u8; 16]; // q0 | stack - 0x15e0 | x1 | x8
  let mut v14: u64; // d0 | stack - 0xf70 | x8
  let mut v15: [u8; 16]; // d0 | q0 | q2 | stack - 0x10b0 | stack - 0x7b7 | stack - 0x7b8 | stack - 0x7bf | stack - 0x7c0 | x20 | x27
  let mut v16: *mut i64; // stack - 0xe68 | x8
  let mut v17: *mut i64; // d0 | stack - 0xe90 | x8
  let mut v18: [u8; 7]; // stack - 0xe80
  let mut v19: *mut i64; // stack - 0xe70 | x8
  let mut v20: [*mut i64; 29]; // stack - 0xe60 | x8
  let mut v21: [*mut i64; 2]; // stack - 0xa68 | x8
  let mut v22: [*mut i64; 63]; // stack - 0xa58 | x8
  let mut v23: [*mut i64; 10]; // stack - 0xb18 | x8
  let mut v24: *mut i64; // stack - 0xb48 | x8
  let mut v25: [*mut i64; 2]; // stack - 0xac8 | x8
  let mut v26: [*mut i64; 10]; // stack - 0xab8 | x8
  let mut v27: *mut i64; // d1 | stack - 0xf40 | x0 | x1 | x8
  let mut v28: [u8; 16]; // d0 | q0 | stack - 0xf48 | stack - 0xf50 | x0 | x1 | x8
  let mut v29: *mut i64; // d0 | stack - 0xf30 | x0 | x8
  let mut v30: [*mut i64; 2]; // stack - 0xca0 | x8
  let mut v31: [*mut i64; 38]; // stack - 0xc90 | x8
  let mut v32: *mut i64; // q1 | stack - 0xef8 | x0 | x20
  let mut v33: i64; // q1 | stack - 0xed8 | x1
  let mut v34: *mut i64; // q1 | stack - 0xf38 | x1 | x8
  let mut v35: [*mut i64; 2]; // d1 | q0 | stack - 0xf60 | stack - 0xf68 | x0 | x1 | x8
  let mut v36: u64; // stack - 0x1698 | x0 | x23 | x26 | x28
  let mut v37: *mut u64; // x0 | x20 | x23 | x9
  let mut v38: *mut *mut i64; // x0
  let mut v39: *mut i64; // stack - 0x10a0 | stack - 0xd70 | stack - 0xef8 | stack - 0xf00 | stack - 0xf08 | stack - 0xf20 | stack - 0xf30 | stack - 0xf40 | stack - 0xf60 | x0 | x19 | x22 | x23 | x27 | x8
  let mut v40: *mut i64; // stack - 0xd78 | stack - 0xef8 | stack - 0xf00 | stack - 0xf08 | stack - 0xf28 | stack - 0xf38 | stack - 0xf68 | x1 | x19 | x20 | x22 | x25 | x8
  let mut v41: u64; // stack - 0x1660 | stack - 0x7bf | x1 | x10 | x11 | x8 | x9
  let mut v42: *mut u8; // stack - 0x1690 | x19 | x26 | x27 | x3 | x8
  let mut v43: u64; // stack - 0x1658 | stack - 0x7b7 | x10 | x11 | x9
  let mut v44: i64; // tmp_ldxn | x8 | x9
  let mut v45: u64; // d0 | stack - 0x1698 | stack - 0x731 | stack - 0x7b0 | stack - 0xea0 | stack - 0xea8 | stack - 0xf58 | x0 | x1 | x20 | x23 | x26 | x28 | x8 | x9
  let mut v46: i64; // stack - 0x15b0 | stack - 0x1688 | x10 | x21 | x9
  let mut v47: u8; // stack - 0x618 | w14 | w25 | w26
  let mut v48: u8; // stack - 0x498 | w15 | w19
  let mut v49: u8; // stack - 0x518 | w16 | w26 | w28
  let mut v50: u64; // x20
  let mut v51: u64; // d1 | stack - 0x10b0 | stack - 0x778 | stack - 0x7b0 | x2 | x20
  let mut v52: i64; // stack - 0x15e8 | x23
  let mut v53: *mut i64; // stack - 0x1430 | stack - 0x1640 | stack - 0x7a8 | x25
  let mut v54: u8; // w27 | w8
  let mut v55: [u8; 16]; // q0 | stack - 0x1550
  let mut v56: *mut (); // stack - 0x16d8 | x10 | x12
  let mut v57: *mut i64; // stack - 0x16d0 | x27 | x9
  let mut v58: *mut (); // stack - 0x16c8 | x0 | x20
  let mut v59: *mut (); // stack - 0x16c0 | x12
  let mut v60: *mut i64; // stack - 0x16b8 | x27
  let mut v61: *mut (); // stack - 0x1428 | stack - 0x1650 | stack - 0x16b0 | x9
  let mut v62: *mut i64; // stack - 0x1420 | stack - 0x1640 | stack - 0x16a8 | x8 | x9
  let mut v63: *mut (); // stack - 0x1428 | stack - 0x1650 | stack - 0x16a0 | x8 | x9
  let mut v64: u8; // stack - 0x1670 | stack - 0x62e | w10 | w8
  let mut v65: u8; // stack - 0x166c | stack - 0x62f | w10 | w8
  let mut v66: u8; // stack - 0x1668 | stack - 0x630 | w10
  let mut v67: u8; // stack - 0x1664 | stack - 0x730 | w10 | w8
  let mut v68: *mut (); // stack - 0x1428 | stack - 0x1650 | stack - 0x16a0 | stack - 0x16b0 | x0 | x12 | x20 | x8 | x9
  let mut v69: *mut (); // stack - 0x1428 | stack - 0x1648 | stack - 0x1650 | stack - 0x16a0 | stack - 0x16b0 | stack - 0x16c0 | stack - 0x16d8 | stack - 0x7a0 | x0 | x10 | x12 | x20 | x8 | x9
  let mut v70: *mut i64; // stack - 0x1420 | stack - 0x15f0 | stack - 0x1640 | stack - 0x16a8 | x12 | x25 | x27 | x8 | x9
  let mut v71: *mut i64; // stack - 0x1420 | stack - 0x15f0 | stack - 0x1638 | stack - 0x1640 | stack - 0x16a8 | stack - 0x16b8 | stack - 0x16d0 | stack - 0x798 | x12 | x23 | x25 | x27 | x8 | x9
  let mut v72: *mut i64; // stack - 0x1420 | stack - 0x15f0 | stack - 0x1640 | x12
  let mut v73: u64; // stack - 0x15d0 | x8
  let mut v74: i64; // stack - 0x15b8 | x20
  let mut v75: i64; // stack - 0x15b0 | x21
  let mut v76: i64; // stack - 0x15a0 | x9
  let mut v77: i64; // stack - 0x1598 | x13
  let mut v78: i64; // stack - 0x1590 | x8
  let mut v79: i64; // stack - 0x1588 | x11
  let mut v80: i64; // d0 | ram 0x1095c9518 | stack - 0x1580 | x8
  let mut v81: i64; // q0 | ram 0x1095c9520 | stack - 0x1578 | x10
  let mut v82: u64; // d1 | ram 0x1095c9528 | stack - 0x1570
  let mut v83: u64; // q1 | ram 0x1095c9530 | stack - 0x1568
  let mut v84: u64; // stack - 0x1560 | x10
  let mut v85: u64; // stack - 0x1558
  let mut v86: [u8; 7]; // stack - 0x154f
  let mut v87: u8; // stack - 0x1548
  let mut v88: [u8; 7]; // stack - 0x1547
  let mut v89: i32; // stack - 0x153f | stack - 0x1540 | w8 | w9
  let mut v90: u8; // stack - 0x153c
  let mut v91: u64; // d0 | d7 | stack - 0x11d0 | stack - 0x1530 | stack - 0xf70
  let mut v92: *mut i64; // q0 | q7 | stack - 0x11c8 | stack - 0x1420 | stack - 0x1528 | stack - 0xf68
  let mut v93: *mut i64; // d0 | d1 | d16 | stack - 0x11c0 | stack - 0x1520 | stack - 0xf60
  let mut v94: u64; // q0 | q1 | q16 | stack - 0x11b8 | stack - 0x1518 | stack - 0xf58
  let mut v95: *mut i64; // d0 | d1 | d7 | stack - 0x11b0 | stack - 0x1510
  let mut v96: u64; // q0 | q1 | q7 | stack - 0x11a8 | stack - 0x1508 | stack - 0xf48
  let mut v97: *mut i64; // d0 | d1 | d16 | stack - 0x11a0 | stack - 0x1500 | stack - 0xf40
  let mut v98: *mut i64; // q0 | q1 | q16 | stack - 0x1198 | stack - 0x14f8 | stack - 0xf38
  let mut v99: *mut i64; // d0 | d7 | stack - 0x1190 | stack - 0x14f0 | stack - 0xf30
  let mut v100: *mut i64; // q0 | q7 | stack - 0x1188 | stack - 0x14e8 | stack - 0xf28
  let mut v101: *mut i64; // d1 | d16 | stack - 0x1180 | stack - 0x14e0 | stack - 0xf20
  let mut v102: i64; // q1 | q16 | stack - 0x1178 | stack - 0x14d8 | stack - 0xf18
  let mut v103: u64; // d0 | d7 | stack - 0x1170 | stack - 0x14d0 | stack - 0xf10
  let mut v104: *mut i64; // q0 | q7 | stack - 0x1168 | stack - 0x14c8 | stack - 0xf08
  let mut v105: *mut i64; // d1 | d16 | stack - 0x1160 | stack - 0x14c0 | stack - 0xf00
  let mut v106: *mut i64; // q1 | q16 | stack - 0x1158 | stack - 0x14b8 | stack - 0xef8
  let mut v107: i64; // d0 | d7 | stack - 0x1150 | stack - 0x14b0 | stack - 0xef0
  let mut v108: u64; // q0 | q7 | stack - 0x1148 | stack - 0x14a8 | stack - 0xee8
  let mut v109: u64; // d1 | d16 | stack - 0x1140 | stack - 0x14a0 | stack - 0xee0
  let mut v110: i64; // q1 | q16 | stack - 0x1138 | stack - 0x1498 | stack - 0xed8
  let mut v111: u64; // d0 | d7 | stack - 0x1130 | stack - 0x1490 | stack - 0xed0
  let mut v112: u64; // q0 | q7 | stack - 0x1128 | stack - 0x1488 | stack - 0xec8
  let mut v113: u64; // d1 | d16 | stack - 0x1120 | stack - 0x1480 | stack - 0xec0
  let mut v114: i64; // q1 | q16 | stack - 0x1118 | stack - 0x1478 | stack - 0xeb8
  let mut v115: u64; // d0 | d7 | stack - 0x1110 | stack - 0x1470 | stack - 0xeb0
  let mut v116: u64; // q0 | q7 | stack - 0x1108 | stack - 0x1468 | stack - 0xea8
  let mut v117: u64; // d1 | d16 | stack - 0x1100 | stack - 0x1460 | stack - 0xea0
  let mut v118: u64; // q1 | q16 | stack - 0x10f8 | stack - 0x1458 | stack - 0xe98
  let mut v119: *mut i64; // d0 | d7 | stack - 0x10f0 | stack - 0x1450 | stack - 0xe90
  let mut v120: [u8; 7]; // stack - 0x10e8 | stack - 0x1448 | stack - 0xe88
  let mut v121: u8; // stack - 0x10e1 | stack - 0x1441 | stack - 0xe81
  let mut v122: [u8; 7]; // stack - 0x10e0 | stack - 0x1440 | stack - 0xe80
  let mut v123: u64; // q0 | q7 | stack - 0x10d9 | stack - 0x1439
  let mut v124: *mut i64; // d1 | d16 | q0 | stack - 0x1240 | stack - 0x13a0 | stack - 0x1420 | stack - 0x16a8 | w8 | x12 | x8
  let mut v125: u64; // q1 | q16 | stack - 0x1238 | stack - 0x1398 | stack - 0x1418
  let mut v126: u64; // d0 | d7 | stack - 0x1230 | stack - 0x1390 | stack - 0x1410
  let mut v127: u64; // q0 | q7 | stack - 0x1228 | stack - 0x1388 | stack - 0x1408
  let mut v128: u64; // d1 | d16 | stack - 0x1220 | stack - 0x1380 | stack - 0x1400
  let mut v129: u64; // q1 | q16 | stack - 0x1218 | stack - 0x1378 | stack - 0x13f8
  let mut v130: u64; // d0 | d7 | stack - 0x1210 | stack - 0x1370 | stack - 0x13f0
  let mut v131: u64; // q0 | q7 | stack - 0x1208 | stack - 0x1368 | stack - 0x13e8
  let mut v132: u64; // d1 | d16 | stack - 0x1200 | stack - 0x1360 | stack - 0x13e0
  let mut v133: u64; // q1 | q16 | stack - 0x11f8 | stack - 0x1358 | stack - 0x13d8
  let mut v134: u64; // d0 | d7 | stack - 0x11f0 | stack - 0x1350 | stack - 0x13d0
  let mut v135: [u8; 7]; // stack - 0x11e8 | stack - 0x1348 | stack - 0x13c8
  let mut v136: u8; // stack - 0x11e1 | stack - 0x1341 | stack - 0x13c1
  let mut v137: [u8; 7]; // stack - 0x11e0 | stack - 0x1340 | stack - 0x13c0
  let mut v138: u64; // q0 | q7 | stack - 0x11d9 | stack - 0x13b9
  let mut v139: u64; // d0 | d16 | stack - 0x10b0 | stack - 0x13b0
  let mut v140: u64; // q0 | q16 | stack - 0x10a8 | stack - 0x13a8
  let mut v141: *mut i64; // d1 | d7 | stack - 0x10a0 | stack - 0x13a0
  let mut v142: u64; // q1 | q7 | stack - 0x1098 | stack - 0x1398
  let mut v143: [u8; 16]; // d0 | q0 | stack - 0x1088 | stack - 0x1090 | stack - 0x1388 | stack - 0x1390 | stack - 0x798 | stack - 0x7a0
  let mut v144: [u8; 16]; // d1 | q1 | stack - 0x1080 | stack - 0x1380 | stack - 0x790
  let mut v145: u64; // d0 | d16 | stack - 0x1070 | stack - 0x1370
  let mut v146: u64; // q0 | q16 | stack - 0x1068 | stack - 0x1368
  let mut v147: u64; // d1 | d7 | stack - 0x1060 | stack - 0x1360
  let mut v148: u64; // q1 | q7 | stack - 0x1058 | stack - 0x1358
  let mut v149: u64; // d0 | d16 | stack - 0x1050 | stack - 0x1350
  let mut v150: [u8; 7]; // stack - 0x1348
  let mut v151: u8; // stack - 0x1341
  let mut v152: [u8; 7]; // stack - 0x1340
  let mut v153: u8; // stack - 0x1339
  let mut v154: [u8; 7]; // stack - 0x1338
  let mut v155: u8; // stack - 0x1331
  let mut v156: u64; // d0 | d16 | stack - 0x1030 | stack - 0x1330
  let mut v157: u64; // q0 | q16 | stack - 0x1028 | stack - 0x1328
  let mut v158: u64; // d1 | d7 | stack - 0x1020 | stack - 0x1320
  let mut v159: u64; // q1 | q7 | stack - 0x1018 | stack - 0x1318
  let mut v160: u64; // d0 | d16 | stack - 0x1010 | stack - 0x1310
  let mut v161: u64; // q0 | q16 | stack - 0x1008 | stack - 0x1308
  let mut v162: u64; // d1 | d7 | stack - 0x1000 | stack - 0x1300
  let mut v163: u64; // q1 | q7 | stack - 0x12f8 | stack - 0xff8
  let mut v164: u64; // d0 | d16 | stack - 0x12f0 | stack - 0xff0
  let mut v165: u64; // q0 | q16 | stack - 0x12e8 | stack - 0xfe8
  let mut v166: u64; // d1 | d7 | stack - 0x12e0 | stack - 0xfe0
  let mut v167: u64; // q1 | q7 | stack - 0x12d8 | stack - 0xfd8
  let mut v168: u64; // d0 | d7 | stack - 0x12d0 | stack - 0xfd0
  let mut v169: [u8; 7]; // stack - 0x12c8 | stack - 0x6d8 | stack - 0xfc8
  let mut v170: u8; // stack - 0x12c1 | stack - 0x6d1 | stack - 0xfc1
  let mut v171: [u8; 7]; // stack - 0x12c0 | stack - 0x6d0 | stack - 0xfc0
  let mut v172: u64; // q0 | q7 | stack - 0x12b9 | stack - 0x6c9 | stack - 0xfb9
  let mut v173: u64; // d0 | d16 | stack - 0x12b0 | stack - 0x1530 | stack - 0xfb0
  let mut v174: *mut i64; // q0 | q16 | stack - 0x12a8 | stack - 0x1420 | stack - 0x1528 | stack - 0xfa8
  let mut v175: *mut i64; // d0 | d1 | d7 | stack - 0x12a0 | stack - 0x1520 | stack - 0xfa0 | w10
  let mut v176: u64; // q0 | q1 | q7 | stack - 0x1298 | stack - 0x1518 | stack - 0x758 | stack - 0xf98
  let mut v177: *mut i64; // d0 | d1 | d16 | stack - 0x1290 | stack - 0x1510 | stack - 0x750 | stack - 0xf90
  let mut v178: u64; // q0 | q1 | q16 | stack - 0x1288 | stack - 0x1508 | stack - 0x748 | stack - 0xf88
  let mut v179: *mut i64; // d0 | d1 | d7 | stack - 0x1280 | stack - 0x1500 | stack - 0x740 | stack - 0xf80
  let mut v180: *mut i64; // q0 | q1 | q7 | stack - 0x1278 | stack - 0x14f8 | stack - 0x738 | stack - 0xf78
  let mut v181: i64; // d0 | stack - 0x1270 | stack - 0x154f | stack - 0x90 | x8 | x9
  let mut v182: i64; // q0 | stack - 0x1268 | stack - 0x1547 | stack - 0x88 | x10 | x8
  let mut v183: i32; // stack - 0x1260 | stack - 0x1420 | stack - 0x153f | stack - 0x1540 | stack - 0x80 | w10 | w12 | w8 | w9
  let mut v184: u64; // d0 | stack - 0x1250 | stack - 0x13b0 | stack - 0x1430
  let mut v185: u64; // q0 | stack - 0x1248 | stack - 0x13a8 | stack - 0x1428
  let mut v186: *mut i64; // d1 | stack - 0x1240 | stack - 0x13a0
  let mut v187: u64; // q1 | stack - 0x1238 | stack - 0x1398
  let mut v188: u64; // d0 | stack - 0x1230 | stack - 0x1390
  let mut v189: u64; // q0 | stack - 0x1228 | stack - 0x1388
  let mut v190: u64; // d1 | stack - 0x1220 | stack - 0x1380
  let mut v191: u64; // q1 | stack - 0x1218 | stack - 0x1378
  let mut v192: u64; // d0 | stack - 0x1210 | stack - 0x1370
  let mut v193: u64; // q0 | stack - 0x1208 | stack - 0x1368
  let mut v194: u64; // d1 | stack - 0x1200 | stack - 0x1360
  let mut v195: u64; // q1 | stack - 0x11f8 | stack - 0x1358
  let mut v196: u64; // d0 | stack - 0x11f0 | stack - 0x1350
  let mut v197: [u8; 7]; // stack - 0x11e8 | stack - 0x1348
  let mut v198: u8; // stack - 0x11e1 | stack - 0x1341
  let mut v199: [u8; 7]; // stack - 0x11e0 | stack - 0x1340
  let mut v200: u64; // q0 | stack - 0x11d9
  let mut v201: u64; // d0 | stack - 0x11d0 | stack - 0xf70
  let mut v202: *mut i64; // q0 | stack - 0x11c8 | stack - 0xf68
  let mut v203: *mut i64; // d1 | stack - 0x11c0 | stack - 0xf60
  let mut v204: u64; // q1 | stack - 0x11b8 | stack - 0xf58
  let mut v205: *mut i64; // d0 | stack - 0x11b0
  let mut v206: u64; // q0 | stack - 0x11a8 | stack - 0xf48
  let mut v207: *mut i64; // d1 | stack - 0x11a0 | stack - 0xf40
  let mut v208: *mut i64; // q1 | stack - 0x1198 | stack - 0xf38
  let mut v209: *mut i64; // d0 | stack - 0x1190 | stack - 0xf30
  let mut v210: *mut i64; // q0 | stack - 0x1188 | stack - 0xf28
  let mut v211: *mut i64; // d1 | stack - 0x1180 | stack - 0xf20
  let mut v212: i64; // q1 | stack - 0x1178 | stack - 0xf18
  let mut v213: u64; // d0 | stack - 0x1170 | stack - 0xf10
  let mut v214: *mut i64; // q0 | stack - 0x1168 | stack - 0xf08
  let mut v215: *mut i64; // d1 | stack - 0x1160 | stack - 0xf00
  let mut v216: *mut i64; // q1 | stack - 0x1158 | stack - 0xef8
  let mut v217: i64; // d0 | stack - 0x1150 | stack - 0xef0
  let mut v218: u64; // q0 | stack - 0x1148 | stack - 0xee8
  let mut v219: u64; // d1 | stack - 0x1140 | stack - 0xee0
  let mut v220: i64; // q1 | stack - 0x1138 | stack - 0xed8
  let mut v221: u64; // d0 | stack - 0x1130 | stack - 0xed0
  let mut v222: u64; // q0 | stack - 0x1128 | stack - 0xec8
  let mut v223: u64; // d1 | stack - 0x1120 | stack - 0xec0
  let mut v224: i64; // q1 | stack - 0x1118 | stack - 0xeb8
  let mut v225: u64; // d0 | stack - 0x1110 | stack - 0xeb0
  let mut v226: u64; // q0 | stack - 0x1108 | stack - 0xea8
  let mut v227: u64; // d1 | stack - 0x1100 | stack - 0xea0
  let mut v228: u64; // q1 | stack - 0x10f8 | stack - 0xe98
  let mut v229: *mut i64; // d0 | stack - 0x10f0 | stack - 0xe90
  let mut v230: [u8; 7]; // stack - 0x10e8 | stack - 0xe88
  let mut v231: u8; // stack - 0x10e1 | stack - 0xe81
  let mut v232: [u8; 7]; // stack - 0x10e0 | stack - 0xe80
  let mut v233: u64; // q0 | stack - 0x10d9
  let mut v234: u64; // d0 | stack - 0x10d0 | stack - 0x12b0
  let mut v235: *mut i64; // q0 | stack - 0x10c8 | stack - 0x12a8
  let mut v236: u32; // stack - 0x10c0 | stack - 0x12a0 | w10 | w8
  let mut v237: *mut i64; // d0 | d1 | stack - 0x10a0 | x23
  let mut v238: u64; // q0 | q1 | stack - 0x1098
  let mut v239: u64; // d0 | d5 | stack - 0x1090 | stack - 0x1390 | stack - 0x7a0
  let mut v240: u64; // q0 | q5 | stack - 0x1088 | stack - 0x1388 | stack - 0x798
  let mut v241: [u8; 16]; // q1 | q6 | stack - 0x1080 | stack - 0x790
  let mut v242: [u8; 16]; // d0 | q0 | q4 | stack - 0x1070 | stack - 0x780
  let mut v243: [u8; 16]; // d1 | q1 | stack - 0x1060 | stack - 0x770
  let mut v244: [u8; 16]; // d0 | q3 | stack - 0x1050 | stack - 0x751 | stack - 0x758
  let mut v245: [u8; 16]; // q0 | stack - 0x1040 | stack - 0x741 | stack - 0x748 | stack - 0x749 | stack - 0x750
  let mut v246: u64; // d0 | stack - 0x1030
  let mut v247: u64; // q0 | stack - 0x1028
  let mut v248: u64; // d1 | stack - 0x1020
  let mut v249: u64; // q1 | stack - 0x1018
  let mut v250: u64; // d0 | stack - 0x1010
  let mut v251: u64; // q0 | stack - 0x1008
  let mut v252: u64; // d1 | stack - 0x1000
  let mut v253: u64; // q1 | stack - 0xff8
  let mut v254: u64; // d0 | stack - 0xff0
  let mut v255: u64; // q0 | stack - 0xfe8
  let mut v256: u64; // d1 | stack - 0xfe0
  let mut v257: u64; // q1 | stack - 0xfd8
  let mut v258: u64; // d0 | stack - 0xfd0
  let mut v259: [u8; 7]; // stack - 0x6d8 | stack - 0xfc8
  let mut v260: u8; // stack - 0x6d1 | stack - 0xfc1
  let mut v261: [u8; 7]; // stack - 0x6d0 | stack - 0xfc0
  let mut v262: u64; // q0 | stack - 0x6c9 | stack - 0xfb9
  let mut v263: u64; // d0 | stack - 0x1530 | stack - 0xfb0
  let mut v264: *mut i64; // q0 | stack - 0x1420 | stack - 0x1528 | stack - 0xfa8
  let mut v265: *mut i64; // d0 | d1 | stack - 0x1520 | stack - 0xfa0
  let mut v266: u64; // q0 | q1 | stack - 0x1518 | stack - 0xf98
  let mut v267: *mut i64; // d0 | d1 | stack - 0x1510 | stack - 0xf90
  let mut v268: u64; // q0 | q1 | stack - 0x1508 | stack - 0xf88
  let mut v269: *mut i64; // d0 | d1 | stack - 0x1500 | stack - 0xf80
  let mut v270: *mut i64; // q0 | q1 | stack - 0x14f8 | stack - 0xf78
  let mut v271: u64; // q1 | stack - 0xf58 | x1 | x20
  let mut v272: *mut i64; // q0 | stack - 0xf28 | x1 | x8
  let mut v273: *mut i64; // d1 | stack - 0xf20 | x0
  let mut v274: i64; // q1 | stack - 0xf18 | x1
  let mut v275: u64; // d0 | stack - 0xf10 | x8
  let mut v276: *mut i64; // q0 | stack - 0xf08 | x0 | x1 | x8
  let mut v277: *mut i64; // d1 | stack - 0xf00 | x0 | x1 | x27
  let mut v278: i64; // d0 | stack - 0xef0 | x1
  let mut v279: u64; // q0 | stack - 0xee8
  let mut v280: u64; // d1 | stack - 0xee0
  let mut v281: u64; // d0 | stack - 0xed0
  let mut v282: u64; // q0 | stack - 0xec8
  let mut v283: u64; // d1 | stack - 0xec0 | x1 | x8
  let mut v284: i64; // q1 | stack - 0xeb8 | x8
  let mut v285: u64; // d0 | stack - 0xeb0
  let mut v286: u64; // q0 | stack - 0xea8 | x1
  let mut v287: u64; // d1 | stack - 0xea0 | x1
  let mut v288: u64; // q1 | stack - 0xe98
  let mut v289: [u8; 7]; // stack - 0xe88
  let mut v290: u8; // stack - 0xe81
  let mut v291: u8; // stack - 0xe79
  let mut v292: [u8; 7]; // stack - 0xe78
  let mut v293: *mut i64; // stack - 0xd78 | x1
  let mut v294: *mut i64; // stack - 0xd70 | x0
  let mut v295: u8; // stack - 0xb60 | w8
  let mut v296: i64; // stack - 0xb58 | x8
  let mut v297: u64; // stack - 0xb50
  let mut v298: u64; // stack - 0xb40
  let mut v299: i64; // stack - 0x860 | x1
  let mut v300: u64; // stack - 0x858
  let mut v301: u64; // d0 | d1 | stack - 0x7c0 | stack - 0x840
  let mut v302: u64; // q0 | q1 | stack - 0x7b8 | stack - 0x838
  let mut v303: u64; // d1 | d3 | stack - 0x7b0 | stack - 0x830
  let mut v304: u64; // q1 | q3 | stack - 0x828
  let mut v305: u64; // d2 | stack - 0x820
  let mut v306: u64; // q2 | stack - 0x818
  let mut v307: u64; // d3 | stack - 0x810
  let mut v308: u64; // q3 | stack - 0x808
  let mut v309: u64; // d0 | d7 | stack - 0x780 | stack - 0x800
  let mut v310: u64; // q0 | q7 | stack - 0x778 | stack - 0x7f8
  let mut v311: u64; // d1 | d16 | stack - 0x7f0
  let mut v312: u64; // q1 | q16 | stack - 0x7e8
  let mut v313: u64; // d0 | d4 | stack - 0x7e0
  let mut v314: u64; // q0 | q4 | stack - 0x758 | stack - 0x7d8
  let mut v315: u64; // d1 | d6 | stack - 0x750 | stack - 0x7d0
  let mut v316: u64; // q1 | q6 | stack - 0x748 | stack - 0x7c8
  let mut v317: [u8; 7]; // stack - 0x7bf
  let mut v318: u8; // stack - 0x7b8
  let mut v319: [u8; 7]; // stack - 0x7b7
  let mut v320: u8; // stack - 0x7b0
  let mut v321: i32; // stack - 0x167c | stack - 0x7af | w10 | w13 | w8
  let mut v322: [u8; 3]; // stack - 0x7ab
  let mut v323: *mut i64; // q1 | stack - 0x1430 | stack - 0x1640 | stack - 0x7a8 | x25
  let mut v324: [u8; 16]; // d0 | q0 | stack - 0x7a0 | stack - 0x818 | stack - 0x820
  let mut v325: [u8; 16]; // q1 | stack - 0x790 | stack - 0x808 | stack - 0x810
  let mut v326: [u8; 16]; // d0 | q0 | stack - 0x778 | stack - 0x780 | stack - 0x7f8 | stack - 0x800 | x20
  let mut v327: u64; // d0 | d1 | d16 | stack - 0x1060 | stack - 0x12b0 | stack - 0x1530 | stack - 0x770 | stack - 0x7f0 | stack - 0xfb0
  let mut v328: *mut i64; // q0 | q1 | q16 | stack - 0x1058 | stack - 0x12a8 | stack - 0x1420 | stack - 0x1528 | stack - 0x768 | stack - 0xfa8
  let mut v329: *mut i64; // d0 | d1 | d3 | d7 | stack - 0x1050 | stack - 0x12a0 | stack - 0x1520 | stack - 0x760 | stack - 0xfa0
  let mut v330: [u8; 7]; // stack - 0x758
  let mut v331: u8; // stack - 0x751
  let mut v332: [u8; 7]; // stack - 0x750
  let mut v333: u8; // stack - 0x749
  let mut v334: [u8; 7]; // stack - 0x748
  let mut v335: u8; // stack - 0x741
  let mut v336: [u8; 7]; // stack - 0x740
  let mut v337: u8; // stack - 0x739
  let mut v338: [u8; 7]; // stack - 0x738
  let mut v339: u8; // stack - 0x731
  let mut v340: u8; // stack - 0x1664 | stack - 0x730 | w10 | w8
  let mut v341: [u8; 6]; // stack - 0x72f
  let mut v342: u8; // stack - 0x729
  let mut v343: [u8; 7]; // stack - 0x728
  let mut v344: u8; // stack - 0x721
  let mut v345: [u8; 7]; // stack - 0x720
  let mut v346: u8; // stack - 0x719
  let mut v347: [u8; 7]; // stack - 0x718
  let mut v348: u8; // stack - 0x711
  let mut v349: [u8; 7]; // stack - 0x710
  let mut v350: u8; // stack - 0x709
  let mut v351: [u8; 7]; // stack - 0x708
  let mut v352: u8; // stack - 0x701
  let mut v353: [u8; 7]; // stack - 0x700
  let mut v354: u8; // stack - 0x6f9
  let mut v355: [u8; 7]; // stack - 0x6f8
  let mut v356: u8; // stack - 0x6f1
  let mut v357: [u8; 7]; // stack - 0x6f0
  let mut v358: u8; // stack - 0x6e9
  let mut v359: [u8; 7]; // stack - 0x6e8
  let mut v360: u8; // stack - 0x6e1
  let mut v361: [u8; 7]; // stack - 0x6e0
  let mut v362: u8; // stack - 0x6d9
  let mut v363: [u8; 7]; // stack - 0x6d8
  let mut v364: u8; // stack - 0x6d1
  let mut v365: [u8; 7]; // stack - 0x6d0
  let mut v366: u64; // q0 | stack - 0x6c9
  let mut v367: u64; // d7 | stack - 0x6bf
  let mut v368: u64; // q7 | stack - 0x6b7
  let mut v369: u64; // d0 | d16 | stack - 0x1030 | stack - 0x1330 | stack - 0x6af
  let mut v370: u64; // q0 | q16 | stack - 0x1028 | stack - 0x1328 | stack - 0x6a7
  let mut v371: u64; // d1 | d7 | stack - 0x1020 | stack - 0x1320 | stack - 0x69f
  let mut v372: u64; // q1 | q7 | stack - 0x1018 | stack - 0x1318 | stack - 0x697
  let mut v373: u64; // d0 | d16 | stack - 0x1010 | stack - 0x1310 | stack - 0x68f
  let mut v374: u64; // q0 | q16 | stack - 0x1008 | stack - 0x1308 | stack - 0x687
  let mut v375: u64; // d1 | d7 | stack - 0x1000 | stack - 0x1300 | stack - 0x67f
  let mut v376: u64; // q1 | q7 | stack - 0x12f8 | stack - 0x677 | stack - 0xff8
  let mut v377: u64; // d0 | d16 | stack - 0x12f0 | stack - 0x66f | stack - 0xff0
  let mut v378: u64; // q0 | q16 | stack - 0x12e8 | stack - 0x667 | stack - 0xfe8
  let mut v379: u64; // d1 | d7 | stack - 0x12e0 | stack - 0x65f | stack - 0xfe0
  let mut v380: u64; // q1 | q7 | stack - 0x12d8 | stack - 0x657 | stack - 0xfd8
  let mut v381: u64; // d0 | d7 | stack - 0x12d0 | stack - 0x64f | stack - 0xfd0
  let mut v382: [u8; 7]; // stack - 0x12c8 | stack - 0x647 | stack - 0x6d8 | stack - 0xfc8
  let mut v383: u8; // stack - 0x12c1 | stack - 0x640 | stack - 0x6d1 | stack - 0xfc1
  let mut v384: [u8; 7]; // stack - 0x12c0 | stack - 0x63f | stack - 0x6d0 | stack - 0xfc0
  let mut v385: u64; // q0 | q7 | stack - 0x12b9 | stack - 0x638 | stack - 0x6c9 | stack - 0xfb9
  let mut v386: u8; // stack - 0x1668 | stack - 0x630 | w10
  let mut v387: u8; // stack - 0x166c | stack - 0x62f | w10 | w8
  let mut v388: u8; // stack - 0x1670 | stack - 0x62e | w10 | w8
  let mut v389: [u8; 16]; // q0 | q7 | stack - 0x62d | stack - 0x90
  let mut v390: u32; // stack - 0x10c0 | stack - 0x12a0 | stack - 0x61d | stack - 0x80 | w10 | w8
  let mut v391: u8; // stack - 0x618 | w14 | w25 | w26
  let mut v392: u64; // d0 | d7 | stack - 0x11d0 | stack - 0x1530 | stack - 0x617 | stack - 0xf70
  let mut v393: *mut i64; // q0 | q7 | stack - 0x11c8 | stack - 0x1528 | stack - 0x60f | stack - 0xf68
  let mut v394: *mut i64; // d1 | d16 | stack - 0x11c0 | stack - 0x1520 | stack - 0x607 | stack - 0xf60
  let mut v395: u64; // q1 | q16 | stack - 0x11b8 | stack - 0x1518 | stack - 0x5ff | stack - 0xf58
  let mut v396: *mut i64; // d0 | d7 | stack - 0x11b0 | stack - 0x1510 | stack - 0x5f7
  let mut v397: u64; // q0 | q7 | stack - 0x11a8 | stack - 0x1508 | stack - 0x5ef | stack - 0xf48
  let mut v398: *mut i64; // d1 | d16 | stack - 0x11a0 | stack - 0x1500 | stack - 0x5e7 | stack - 0xf40
  let mut v399: *mut i64; // q1 | q16 | stack - 0x1198 | stack - 0x14f8 | stack - 0x5df | stack - 0xf38
  let mut v400: *mut i64; // d0 | d7 | stack - 0x1190 | stack - 0x14f0 | stack - 0x5d7 | stack - 0xf30
  let mut v401: *mut i64; // q0 | q7 | stack - 0x1188 | stack - 0x14e8 | stack - 0x5cf | stack - 0xf28
  let mut v402: *mut i64; // d1 | d16 | stack - 0x1180 | stack - 0x14e0 | stack - 0x5c7 | stack - 0xf20
  let mut v403: i64; // q1 | q16 | stack - 0x1178 | stack - 0x14d8 | stack - 0x5bf | stack - 0xf18
  let mut v404: u64; // d0 | d7 | stack - 0x1170 | stack - 0x14d0 | stack - 0x5b7 | stack - 0xf10
  let mut v405: *mut i64; // q0 | q7 | stack - 0x1168 | stack - 0x14c8 | stack - 0x5af | stack - 0xf08
  let mut v406: *mut i64; // d1 | d16 | stack - 0x1160 | stack - 0x14c0 | stack - 0x5a7 | stack - 0xf00
  let mut v407: *mut i64; // q1 | q16 | stack - 0x1158 | stack - 0x14b8 | stack - 0x59f | stack - 0xef8
  let mut v408: i64; // d0 | d7 | stack - 0x1150 | stack - 0x14b0 | stack - 0x597 | stack - 0xef0
  let mut v409: u64; // q0 | q7 | stack - 0x1148 | stack - 0x14a8 | stack - 0x58f | stack - 0xee8
  let mut v410: u64; // d1 | d16 | stack - 0x1140 | stack - 0x14a0 | stack - 0x587 | stack - 0xee0
  let mut v411: i64; // q1 | q16 | stack - 0x1138 | stack - 0x1498 | stack - 0x57f | stack - 0xed8
  let mut v412: u64; // d0 | d7 | stack - 0x1130 | stack - 0x1490 | stack - 0x577 | stack - 0xed0
  let mut v413: u64; // q0 | q7 | stack - 0x1128 | stack - 0x1488 | stack - 0x56f | stack - 0xec8
  let mut v414: u64; // d1 | d16 | stack - 0x1120 | stack - 0x1480 | stack - 0x567 | stack - 0xec0
  let mut v415: i64; // q1 | q16 | stack - 0x1118 | stack - 0x1478 | stack - 0x55f | stack - 0xeb8
  let mut v416: u64; // d0 | d7 | stack - 0x1110 | stack - 0x1470 | stack - 0x557 | stack - 0xeb0
  let mut v417: u64; // q0 | q7 | stack - 0x1108 | stack - 0x1468 | stack - 0x54f | stack - 0xea8
  let mut v418: u64; // d1 | d16 | stack - 0x1100 | stack - 0x1460 | stack - 0x547 | stack - 0xea0
  let mut v419: u64; // q1 | q16 | stack - 0x10f8 | stack - 0x1458 | stack - 0x53f | stack - 0xe98
  let mut v420: *mut i64; // d0 | d7 | stack - 0x10f0 | stack - 0x1450 | stack - 0x537 | stack - 0xe90
  let mut v421: [u8; 7]; // stack - 0x10e8 | stack - 0x1448 | stack - 0x52f | stack - 0xe88
  let mut v422: u8; // stack - 0x10e1 | stack - 0x1441 | stack - 0x528 | stack - 0xe81
  let mut v423: [u8; 7]; // stack - 0x10e0 | stack - 0x1440 | stack - 0x527 | stack - 0xe80
  let mut v424: u64; // q0 | q7 | stack - 0x10d9 | stack - 0x1439 | stack - 0x520
  let mut v425: u8; // stack - 0x518 | w16 | w26 | w28
  let mut v426: u64; // stack - 0x517
  let mut v427: u64; // stack - 0x50f
  let mut v428: *mut i64; // d1 | d16 | stack - 0x1240 | stack - 0x13a0 | stack - 0x1420 | stack - 0x507
  let mut v429: u64; // q1 | q16 | stack - 0x1238 | stack - 0x1398 | stack - 0x1418 | stack - 0x4ff
  let mut v430: u64; // d0 | d7 | stack - 0x1230 | stack - 0x1390 | stack - 0x1410 | stack - 0x4f7
  let mut v431: u64; // q0 | q7 | stack - 0x1228 | stack - 0x1388 | stack - 0x1408 | stack - 0x4ef
  let mut v432: u64; // d1 | d16 | stack - 0x1220 | stack - 0x1380 | stack - 0x1400 | stack - 0x4e7
  let mut v433: u64; // q1 | q16 | stack - 0x1218 | stack - 0x1378 | stack - 0x13f8 | stack - 0x4df
  let mut v434: u64; // d0 | d7 | stack - 0x1210 | stack - 0x1370 | stack - 0x13f0 | stack - 0x4d7
  let mut v435: u64; // q0 | q7 | stack - 0x1208 | stack - 0x1368 | stack - 0x13e8 | stack - 0x4cf
  let mut v436: u64; // d1 | d16 | stack - 0x1200 | stack - 0x1360 | stack - 0x13e0 | stack - 0x4c7
  let mut v437: u64; // q1 | q16 | stack - 0x11f8 | stack - 0x1358 | stack - 0x13d8 | stack - 0x4bf
  let mut v438: u64; // d0 | d7 | stack - 0x11f0 | stack - 0x1350 | stack - 0x13d0 | stack - 0x4b7
  let mut v439: [u8; 7]; // stack - 0x11e8 | stack - 0x1348 | stack - 0x13c8 | stack - 0x4af
  let mut v440: u8; // stack - 0x11e1 | stack - 0x1341 | stack - 0x13c1 | stack - 0x4a8
  let mut v441: [u8; 7]; // stack - 0x11e0 | stack - 0x1340 | stack - 0x13c0 | stack - 0x4a7
  let mut v442: u64; // q0 | q7 | stack - 0x11d9 | stack - 0x13b9 | stack - 0x4a0
  let mut v443: u8; // stack - 0x498 | w15 | w19
  let mut v444: u64; // d7 | stack - 0x497
  let mut v445: [u8; 5]; // stack - 0x48f
  let mut v446: [u8; 3]; // stack - 0x48a
  let mut v447: [u8; 5]; // stack - 0x487
  let mut v448: [u8; 16]; // d0 | q0 | q7 | stack - 0x10d0 | stack - 0x12b0 | stack - 0x90
  let mut v449: i32; // stack - 0x10c0 | stack - 0x12a0 | stack - 0x80 | w10 | w8
  
  v6._8_8_ = 0;
  v6._0_8_ = v243._8_8_;
  v243._0_16_ = v6._0_16_ << 0x40;
  if a2 != 0 { // branch-flip
    v13._0_16_ = *a4;
    v73 = *(a4[1] as *mut u64);
    __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread25current_worktree_versions(&mut v8);
    v36 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread12current_time(a0);
    v6._0_16_ = dat_107d98dd0;
    v46 = *((a0 as i64 + 0x990) as *mut i64);
    if *((v46 + 0x10) as *mut i64) != 0 {
// label_10193ca5c:
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095c95e0);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v53); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v52 = 0;
    *((v46 + 0x10) as *mut u64) = 0xffffffffffffffff;
    v80 = dat_1095c9518;
    v81 = dat_1095c9520;
    v78 = a0 as i64 + 0x990;
    v76 = v46 + 0x18;
    v84 = *((v46 + 0x58) as *mut u64);
    v79 = a0 as i64 + 0x998;
    v9 = *((a0 as i64 + 0x998) as *mut i64) + 0x10;
    v77 = a0 as i64 + 0x988;
    v2 = &mut a1[a2 * 8];
    v82 = dat_1095c9528;
    v83 = dat_1095c9530;
    v85 = 0;
    v4 = *a3;
    v43 = *(&mut a3[9] as *mut i64);
    v41 = *(&mut a3[1] as *mut i64);
    v3 = *(&mut a3[0x11] as *mut i32);
    loop {
      while  {
        v37 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE3getCsltTK35yF6pL_14delta_headless(a0 as i64 + 0x60,a1,&mut v9) as *mut u64;
        v37 == core::ptr::null_mut__
      } {
// label_10193b1f8:
        a1 = &mut a1[8];
        if a1 == v2 {
          /* kuna: unstructured goto to label_10193c93c */ panic!("kuna: unstructured goto to label_10193c93c");
        }
      }
      v44 = 0xf;
      if 0xf <= *v37 {
        v44 = *v37 - 0xf;
      }
      v45 = v36; // branch-flip
      if 0xb <= v44 {
        if v44 != 0xb { // branch-flip
          if v44 != 0xd {
            /* kuna: unstructured goto to label_10193b1f8 */ panic!("kuna: unstructured goto to label_10193b1f8");
          }
          v54 = *(&mut v37[0x23] as *mut u8);
          v10._0_16_ = *((v37 as i64 + 0x119) as *mut [u8; 16]);
          v124 = CONCAT44(v124._4_4_,*((v37 as i64 + 0x129) as *mut u32)) as *mut i64;
          v50 = v37[0x21];
          if v50 != 0 { // branch-flip
            v53 = v37[0x22] as *mut i64;
            if (v53 as i64) < 0 {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v58);
              /* kuna: unstructured goto to label_10193ca5c */ panic!("kuna: unstructured goto to label_10193ca5c");
            }
            if v53 != core::ptr::null_mut__ { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v53,1) as *mut ();
              if v58 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v53);
              }
              memcpy(v58,(v50 + 0x10) as *mut (),v53 as u64);
              v68 = v58;
            }
            else {
              v58 = 0x1 as *mut ();
              v68 = 0x1 as *mut ();
            }
          }
          else {
            v53 = 0xffffffffffffffff as *mut i64;
          }
          v47 = *(&mut v37[1] as *mut u8);
          v225 = *((v37 as i64 + 0xc9) as *mut u64);
          v226 = *((v37 as i64 + 0xd1) as *mut u64);
          v227 = *((v37 as i64 + 0xd9) as *mut u64);
          v228 = *((v37 as i64 + 0xe1) as *mut u64);
          v229 = *((v37 as i64 + 0xe9) as *mut *mut i64);
          v230 = *((v37 as i64 + 0xf1) as *mut u64) as [u8; 7];
          v232 = (v37[0x1f] >> 8) as [u8; 7];
          v231 = v37[0x1f] as u8;
          v233 = v37[0x20];
          v217 = *((v37 as i64 + 0x89) as *mut i64);
          v218 = *((v37 as i64 + 0x91) as *mut u64);
          v219 = *((v37 as i64 + 0x99) as *mut u64);
          v220 = *((v37 as i64 + 0xa1) as *mut i64);
          v221 = *((v37 as i64 + 0xa9) as *mut u64);
          v222 = *((v37 as i64 + 0xb1) as *mut u64);
          v223 = *((v37 as i64 + 0xb9) as *mut u64);
          v224 = *((v37 as i64 + 0xc1) as *mut i64);
          v209 = *((v37 as i64 + 0x49) as *mut *mut i64);
          v210 = *((v37 as i64 + 0x51) as *mut *mut i64);
          v211 = *((v37 as i64 + 0x59) as *mut *mut i64);
          v212 = *((v37 as i64 + 0x61) as *mut i64);
          v213 = *((v37 as i64 + 0x69) as *mut u64);
          v214 = *((v37 as i64 + 0x71) as *mut *mut i64);
          v215 = *((v37 as i64 + 0x79) as *mut *mut i64);
          v216 = *((v37 as i64 + 0x81) as *mut *mut i64);
          v201 = *((v37 as i64 + 9) as *mut u64);
          v202 = *((v37 as i64 + 0x11) as *mut *mut i64);
          v203 = *((v37 as i64 + 0x19) as *mut *mut i64);
          v204 = *((v37 as i64 + 0x21) as *mut u64);
          v205 = *((v37 as i64 + 0x29) as *mut *mut i64);
          v206 = *((v37 as i64 + 0x31) as *mut u64);
          v207 = *((v37 as i64 + 0x39) as *mut *mut i64);
          v208 = *((v37 as i64 + 0x41) as *mut *mut i64);
          v183 = v124 as i32;
          v48 = 1;
          v181 = v10._0_8_ as i64;
          v182 = v10._8_8_ as i64;
          v70 = v53;
// label_10193b81c:
          v49 = 0xff;
          v51 = 0xffffffffffffffff;
        }
        else {
          v54 = *(&mut v37[4] as *mut u8);
          v55 = *((v37 as i64 + 0x21) as *mut [u8; 16]);
          v88 = SUB167(v55,9);
          v87 = SUB161(v55,8);
          v86 = SUB167(v55,1);
          v11 = SUB161(v55,0);
          v89 = *((v37 as i64 + 0x31) as *mut i32);
          if v37[1] != 0xffffffffffffffff { // branch-flip
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,&mut v37[1]);
            v72 = v124;
          }
          else {
            v10._0_8_ = 0xffffffffffffffff as *mut i64;
            v10._8_8_ = v61;
          }
          v181 = CONCAT71(v86,v11);
          v182 = CONCAT71(v88,v87);
          v51 = 0xffffffffffffffff;
          v49 = 0xff;
          v48 = 1;
          v183 = v89;
          v47 = 0xff;
          v53 = v10._0_8_;
          v61 = v10._8_8_;
          v68 = v10._8_8_;
          v70 = v72;
        }
      }
      else {
        if v44 != 0 {
          if v44 == 10 {
            v48 = 0;
            v54 = 2;
            v47 = 0xff;
            v53 = 0xffffffffffffffff as *mut i64;
            /* kuna: unstructured goto to label_10193b81c */ panic!("kuna: unstructured goto to label_10193b81c");
          }
          /* kuna: unstructured goto to label_10193b1f8 */ panic!("kuna: unstructured goto to label_10193b1f8");
        }
        v54 = *((v37 as i64 + 0x329) as *mut u8);
        v448._0_16_ = *((v37 as i64 + 0x32a) as *mut [u8; 16]);
        v449 = *((v37 as i64 + 0x33a) as *mut i32);
        if v37[3] != 0xffffffffffffffff { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,&mut v37[3]);
          v48 = *(&mut v37[0x65] as *mut u8);
          v47 = *(&mut v37[0x35] as *mut u8);
          v53 = v10._0_8_;
          v62 = v124;
          v63 = v10._8_8_;
        }
        else {
          v53 = 0xffffffffffffffff as *mut i64;
          v48 = *(&mut v37[0x65] as *mut u8);
          v47 = *(&mut v37[0x35] as *mut u8);
        }
        if v47 != 0xff {
          v285 = *((v37 as i64 + 0x269) as *mut u64);
          v286 = *((v37 as i64 + 0x271) as *mut u64);
          v287 = *((v37 as i64 + 0x279) as *mut u64);
          v288 = *((v37 as i64 + 0x281) as *mut u64);
          v17 = *((v37 as i64 + 0x289) as *mut *mut i64);
          v289 = *((v37 as i64 + 0x291) as *mut u64) as [u8; 7];
          v18 = (v37[0x53] >> 8) as [u8; 7];
          v290 = v37[0x53] as u8;
          v292 = (v37[0x54] >> 8) as [u8; 7];
          v291 = v37[0x54] as u8;
          v278 = *((v37 as i64 + 0x229) as *mut i64);
          v279 = *((v37 as i64 + 0x231) as *mut u64);
          v280 = *((v37 as i64 + 0x239) as *mut u64);
          v33 = *((v37 as i64 + 0x241) as *mut i64);
          v281 = *((v37 as i64 + 0x249) as *mut u64);
          v282 = *((v37 as i64 + 0x251) as *mut u64);
          v283 = *((v37 as i64 + 0x259) as *mut u64);
          v284 = *((v37 as i64 + 0x261) as *mut i64);
          v29 = *((v37 as i64 + 0x1e9) as *mut *mut i64);
          v272 = *((v37 as i64 + 0x1f1) as *mut *mut i64);
          v273 = *((v37 as i64 + 0x1f9) as *mut *mut i64);
          v274 = *((v37 as i64 + 0x201) as *mut i64);
          v275 = *((v37 as i64 + 0x209) as *mut u64);
          v276 = *((v37 as i64 + 0x211) as *mut *mut i64);
          v277 = *((v37 as i64 + 0x219) as *mut *mut i64);
          v32 = *((v37 as i64 + 0x221) as *mut *mut i64);
          v14 = *((v37 as i64 + 0x1a9) as *mut u64);
          v35[0] = *((v37 as i64 + 0x1b1) as *mut *mut i64);
          v35[1] = *((v37 as i64 + 0x1b9) as *mut *mut i64);
          v271 = *((v37 as i64 + 0x1c1) as *mut u64);
          v28._0_16_ = *((v37 as i64 + 0x1c9) as *mut [u8; 16]);
          v27 = *((v37 as i64 + 0x1d9) as *mut *mut i64);
          v34 = *((v37 as i64 + 0x1e1) as *mut *mut i64);
        }
        v49 = *(&mut v37[0x55] as *mut u8);
        if v49 != 0xff {
          v145 = *((v37 as i64 + 0x2e9) as *mut u64);
          v146 = *((v37 as i64 + 0x2f1) as *mut u64);
          v147 = *((v37 as i64 + 0x2f9) as *mut u64);
          v148 = *((v37 as i64 + 0x301) as *mut u64);
          v149 = *((v37 as i64 + 0x309) as *mut u64);
          v150 = *((v37 as i64 + 0x311) as *mut u64) as [u8; 7];
          v152 = (v37[99] >> 8) as [u8; 7];
          v151 = v37[99] as u8;
          v154 = (v37[100] >> 8) as [u8; 7];
          v153 = v37[100] as u8;
          v139 = *((v37 as i64 + 0x2a9) as *mut u64);
          v140 = *((v37 as i64 + 0x2b1) as *mut u64);
          v141 = *((v37 as i64 + 0x2b9) as *mut *mut i64);
          v142 = *((v37 as i64 + 0x2c1) as *mut u64);
          v143._0_16_ = *((v37 as i64 + 0x2c9) as *mut [u8; 16]);
          v144._0_16_ = *((v37 as i64 + 0x2d9) as *mut [u8; 16]);
        }
        if v37[9] != 0xffffffffffffffff { // branch-flip
          v67 = *(&mut v37[0x12] as *mut u8);
          if v67 != 0xff {
            v353 = (v37[0x2a] >> 8) as [u8; 7];
            v352 = v37[0x2a] as u8;
            v355 = (v37[0x2b] >> 8) as [u8; 7];
            v354 = v37[0x2b] as u8;
            v357 = (v37[0x2c] >> 8) as [u8; 7];
            v356 = v37[0x2c] as u8;
            v359 = (v37[0x2d] >> 8) as [u8; 7];
            v358 = v37[0x2d] as u8;
            v361 = (v37[0x2e] >> 8) as [u8; 7];
            v360 = v37[0x2e] as u8;
            v363 = (v37[0x2f] >> 8) as [u8; 7];
            v362 = v37[0x2f] as u8;
            v366 = v37[0x31];
            v365 = (v37[0x30] >> 8) as [u8; 7];
            v364 = v37[0x30] as u8;
            v336 = (v37[0x22] >> 8) as [u8; 7];
            v335 = v37[0x22] as u8;
            v338 = (v37[0x23] >> 8) as [u8; 7];
            v337 = v37[0x23] as u8;
            v45 = v37[0x24];
            v341 = (v45 >> 0x10) as [u8; 6];
            v340 = (v45 >> 8) as u8;
            v339 = v45 as u8;
            v343 = (v37[0x25] >> 8) as [u8; 7];
            v342 = v37[0x25] as u8;
            v345 = (v37[0x26] >> 8) as [u8; 7];
            v344 = v37[0x26] as u8;
            v347 = (v37[0x27] >> 8) as [u8; 7];
            v346 = v37[0x27] as u8;
            v349 = (v37[0x28] >> 8) as [u8; 7];
            v348 = v37[0x28] as u8;
            v351 = (v37[0x29] >> 8) as [u8; 7];
            v350 = v37[0x29] as u8;
            v51 = *((v37 as i64 + 0xa1) as *mut u64);
            v323 = *((v37 as i64 + 0xa9) as *mut *mut i64);
            v324._0_16_ = *((v37 as i64 + 0xb1) as *mut [u8; 16]);
            v325._0_16_ = *((v37 as i64 + 0xc1) as *mut [u8; 16]);
            v322 = ((v51 as u64) >> 0x28) as [u8; 3];
            v321 = ((v51 as u64) >> 8) as i32;
            v320 = v51 as u8;
            v317 = ((*((v37 as i64 + 0x91) as *mut u64) as u64) >> 8) as [u8; 7];
            v12 = *((v37 as i64 + 0x91) as *mut u64) as u8;
            v319 = ((*((v37 as i64 + 0x99) as *mut u64) as u64) >> 8) as [u8; 7];
            v318 = *((v37 as i64 + 0x99) as *mut u64) as u8;
            v326._0_16_ = *((v37 as i64 + 0xd1) as *mut [u8; 16]);
            v327 = *((v37 as i64 + 0xe1) as *mut u64);
            v328 = *((v37 as i64 + 0xe9) as *mut *mut i64);
            v329 = *((v37 as i64 + 0xf1) as *mut *mut i64);
            v332 = (v37[0x20] >> 8) as [u8; 7];
            v334 = (v37[0x21] >> 8) as [u8; 7];
            v333 = v37[0x21] as u8;
            v331 = ((*((v37 as i64 + 0xf9) as *mut u64) as u64) >> 0x38) as u8;
            v330 = *((v37 as i64 + 0xf9) as *mut u64) as [u8; 7];
          }
          v66 = *(&mut v37[0x32] as *mut u8);
          v65 = *((v37 as i64 + 0x191) as *mut u8);
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,&mut v37[9]);
          v64 = *((v37 as i64 + 0x192) as *mut u8);
          if v64 != 0x2 {
            v173 = *((v37 as i64 + 0x193) as *mut u64);
            v174 = *((v37 as i64 + 0x19b) as *mut *mut i64);
            v175 = (*((v37 as i64 + 0x1a3) as *mut u32) as u64) as *mut i64;
          }
          v93 = v37[0xc] as *mut i64;
          v94 = v37[0xd];
          v95 = v37[0xe] as *mut i64;
          v96 = v37[0xf];
          v97 = v37[0x10] as *mut i64;
          v98 = v37[0x11] as *mut i64;
          v91 = v10._8_8_ as u64;
          v92 = v124;
        }
        else {
          v10._0_8_ = 0xffffffffffffffff as *mut i64;
        }
        v263 = v91;
        v264 = v92;
        v265 = v93;
        v266 = v94;
        v267 = v95;
        v268 = v96;
        v269 = v97;
        v270 = v98;
        v254 = CONCAT17(v354,v353);
        v255 = CONCAT17(v356,v355);
        v256 = CONCAT17(v358,v357);
        v257 = CONCAT17(v360,v359);
        v258 = CONCAT17(v362,v361);
        v259 = v363;
        v261 = v365;
        v260 = v364;
        v262 = v366;
        v246 = CONCAT17(v337,v336);
        v247 = CONCAT17(v339,v338);
        v248 = CONCAT17(v342,CONCAT61(v341,v340));
        v249 = CONCAT17(v344,v343);
        v250 = CONCAT17(v346,v345);
        v251 = CONCAT17(v348,v347);
        v252 = CONCAT17(v350,v349);
        v253 = CONCAT17(v352,v351);
        v242._0_16_ = v326._0_16_;
        v243._8_8_ = v328 as u64;
        v243._0_8_ = v327;
        v244[0xf] = v331;
        v244._8_7_ = v330;
        v245[7] = v333;
        v245._0_7_ = v332;
        v245[0xf] = v335;
        v245._8_7_ = v334;
        v244._0_8_ = v329 as u64;
        v15._1_7_ = v317;
        v15[0] = v12;
        v15._9_7_ = v319;
        v15[8] = v318;
        v237 = CONCAT35(v322,CONCAT41(v321,v320)) as *mut i64;
        v238 = v323 as u64;
        v239 = v324._0_8_;
        v240 = v324._8_8_;
        v241._0_16_ = v325._0_16_;
        v234 = v173;
        v235 = v174;
        v236 = v175._0_4_;
        v225 = v285;
        v226 = v286;
        v227 = v287;
        v228 = v288;
        v229 = v17;
        v230 = v289;
        v232 = v18;
        v231 = v290;
        v233 = CONCAT71(v292,v291);
        v217 = v278;
        v218 = v279;
        v219 = v280;
        v220 = v33;
        v221 = v281;
        v222 = v282;
        v223 = v283;
        v224 = v284;
        v209 = v29;
        v210 = v272;
        v211 = v273;
        v212 = v274;
        v213 = v275;
        v214 = v276;
        v215 = v277;
        v216 = v32;
        v201 = v14;
        v202 = v35[0];
        v203 = v35[1];
        v204 = v271;
        v205 = v28._0_8_ as *mut i64;
        v206 = v28._8_8_;
        v207 = v27;
        v208 = v34;
        v192 = v145;
        v193 = v146;
        v194 = v147;
        v195 = v148;
        v196 = v149;
        v197 = v150;
        v199 = v152;
        v198 = v151;
        v200 = CONCAT71(v154,v153);
        v184 = v139;
        v185 = v140;
        v186 = v141;
        v187 = v142;
        v188 = v143._0_8_;
        v189 = v143._8_8_;
        v190 = v144._0_8_;
        v191 = v144._8_8_;
        v183 = v449;
        v45 = v37[2];
        if *(&mut v37[1] as *mut i32) == 0 {
          v45 = v36;
        }
        v181 = v448._0_8_;
        v182 = v448._8_8_;
        v51 = v10._0_8_ as u64;
        v68 = v63;
        v70 = v62;
      }
      v11 = v54;
      v87 = ((v181 as u64) >> 0x38) as u8;
      v86 = v181 as [u8; 7];
      v89._0_1_ = ((v182 as u64) >> 0x38) as u8;
      v88 = v182 as [u8; 7];
      v90 = ((v183 as u32) >> 0x18) as u8;
      v89._1_3_ = v183 as [u8; 3];
      v115 = v225;
      v116 = v226;
      v117 = v227;
      v118 = v228;
      v119 = v229;
      v120 = v230;
      v122 = v232;
      v121 = v231;
      v123 = v233;
      v107 = v217;
      v108 = v218;
      v109 = v219;
      v110 = v220;
      v111 = v221;
      v112 = v222;
      v113 = v223;
      v114 = v224;
      v99 = v209;
      v100 = v210;
      v101 = v211;
      v102 = v212;
      v103 = v213;
      v104 = v214;
      v105 = v215;
      v106 = v216;
      v91 = v201;
      v92 = v202;
      v93 = v203;
      v94 = v204;
      v95 = v205;
      v96 = v206;
      v97 = v207;
      v98 = v208;
      v130 = v192;
      v131 = v193;
      v132 = v194;
      v133 = v195;
      v134 = v196;
      v135 = v197;
      v137 = v199;
      v136 = v198;
      v138 = v200;
      v10._8_8_ = v185 as *mut ();
      v10._0_8_ = v184 as *mut i64;
      v124 = v186;
      v125 = v187;
      v126 = v188;
      v127 = v189;
      v128 = v190;
      v129 = v191;
      v173 = v263;
      v174 = v264;
      v175 = v265;
      v176 = v266;
      v177 = v267;
      v178 = v268;
      v179 = v269;
      v180 = v270;
      v164 = v254;
      v165 = v255;
      v166 = v256;
      v167 = v257;
      v168 = v258;
      v169 = v259;
      v171 = v261;
      v170 = v260;
      v172 = v262;
      v156 = v246;
      v157 = v247;
      v158 = v248;
      v159 = v249;
      v160 = v250;
      v161 = v251;
      v162 = v252;
      v163 = v253;
      v145 = v242._0_8_;
      v146 = v242._8_8_;
      v147 = v243._0_8_;
      v148 = v243._8_8_;
      v149 = v244._0_8_;
      v151 = SUB161(v244._0_16_,0xf);
      v150 = SUB167(v244._0_16_,8);
      v153 = SUB161(v245._0_16_,7);
      v152 = SUB167(v245._0_16_,0);
      v155 = SUB161(v245._0_16_,0xf);
      v154 = SUB167(v245._0_16_,8);
      v139 = v15._0_8_;
      v140 = v15._8_8_;
      v141 = v237;
      v142 = v238;
      v143._8_8_ = v240;
      v143._0_8_ = v239;
      v144._0_16_ = v241._0_16_;
      v448._8_8_ = v235 as u64;
      v448._0_8_ = v234;
      v449 = v236;
      if v54 != 2 { // branch-flip
        v12 = v4;
        v318 = (v41 >> 0x38) as u8;
        v317 = v41 as [u8; 7];
        v320 = (v43 >> 0x38) as u8;
        v319 = v43 as [u8; 7];
        v321 = v3;
        if v54 != v4 & 1 { // branch-flip
          if v53 != 0xffffffffffffffff as *mut i64 {
// label_10193baa8:
            v42 = &mut v11;
            /* kuna: unstructured goto to label_10193baac */ panic!("kuna: unstructured goto to label_10193baac");
          }
          v42 = &mut v11;
        }
        else {
          if v4 & 1 != 0 { // branch-flip
            v5 = v181 == v41 && v182 == v43;
          }
          else {
            v5 = (v181 == v41 && v182 == v43) && v183 == v3;
          }
          if v53 != 0xffffffffffffffff as *mut i64 {
            /* kuna: unstructured goto to label_10193baa8 */ panic!("kuna: unstructured goto to label_10193baa8");
          }
          if v5 {
            if v13._0_8_ != -1 { // branch-flip
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v13);
              v53 = CONCAT71(v317,v12) as *mut i64;
              v69 = CONCAT71(v319,v318) as *mut ();
              v71 = CONCAT35(v322,CONCAT41(v321,v320)) as *mut i64;
              v42 = &mut v11;
              v56 = v69;
              v57 = v71;
            }
            else {
              v53 = 0xffffffffffffffff as *mut i64;
              v42 = &mut v11;
              v69 = v56;
              v71 = v57;
            }
          }
          else {
            v53 = 0xffffffffffffffff as *mut i64;
            v42 = &mut v11;
          }
        }
      }
      else {
        v42 = a3;
        if v53 == 0xffffffffffffffff as *mut i64 {
          if v13._0_8_ != -1 { // branch-flip
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v13);
            v53 = CONCAT71(v317,v12) as *mut i64;
            v69 = CONCAT71(v319,v318) as *mut ();
            v71 = CONCAT35(v322,CONCAT41(v321,v320)) as *mut i64;
            v59 = v69;
            v60 = v71;
          }
          else {
            v53 = 0xffffffffffffffff as *mut i64;
            v69 = v59;
            v71 = v60;
          }
          /* kuna: unstructured goto to label_10193bab4 */ panic!("kuna: unstructured goto to label_10193bab4");
        }
// label_10193baac:
        v69 = v68;
        v71 = v70;
      }
// label_10193bab4:
      v237 = *(a1[1] as *mut *mut i64);
      v238 = *(&mut a1[1][8] as *mut u64);
      v307 = *(a1[3] as *mut u64);
      v308 = *(&mut a1[3][8] as *mut u64);
      v305 = *(a1[2] as *mut u64);
      v306 = *(&mut a1[2][8] as *mut u64);
      v15._0_16_ = *a1;
      v303 = *(a1[1] as *mut u64);
      v304 = *(&mut a1[1][8] as *mut u64);
      v301 = *(*a1 as *mut u64);
      v302 = *((*a1 as i64 + 8) as *mut u64);
      v243._0_16_ = a1[5];
      v244._0_16_ = a1[6];
      v315 = *(a1[7] as *mut u64);
      v316 = *(&mut a1[7][8] as *mut u64);
      v313 = *(a1[6] as *mut u64);
      v314 = *(&mut a1[6][8] as *mut u64);
      v242._0_16_ = a1[4];
      v311 = *(a1[5] as *mut u64);
      v312 = *(&mut a1[5][8] as *mut u64);
      v309 = *(a1[4] as *mut u64);
      v310 = *(&mut a1[4][8] as *mut u64);
      v444 = *(v42 as *mut u64);
      v445 = *(&mut v42[8] as *mut u64) as [u8; 5];
      v416 = v115;
      v417 = v116;
      v418 = v117;
      v419 = v118;
      v420 = v119;
      v421 = v120;
      v423 = v122;
      v422 = v121;
      v424 = v123;
      v408 = v107;
      v409 = v108;
      v410 = v109;
      v411 = v110;
      v412 = v111;
      v413 = v112;
      v414 = v113;
      v415 = v114;
      v400 = v99;
      v401 = v100;
      v402 = v101;
      v403 = v102;
      v404 = v103;
      v405 = v104;
      v406 = v105;
      v407 = v106;
      v392 = v91;
      v393 = v92;
      v394 = v93;
      v395 = v94;
      v396 = v95;
      v397 = v96;
      v398 = v97;
      v399 = v98;
      v434 = v130;
      v435 = v131;
      v436 = v132;
      v437 = v133;
      v438 = v134;
      v439 = v135;
      v441 = v137;
      v440 = v136;
      v442 = v138;
      v426 = v10._0_8_ as u64;
      v427 = v10._8_8_ as u64;
      v428 = v124;
      v429 = v125;
      v430 = v126;
      v431 = v127;
      v432 = v128;
      v433 = v129;
      v333 = ((v177 as u64) >> 0x38) as u8;
      v332 = SUB87(v177,0);
      v335 = (v178 >> 0x38) as u8;
      v334 = v178 as [u8; 7];
      v337 = ((v179 as u64) >> 0x38) as u8;
      v336 = SUB87(v179,0);
      v339 = ((v180 as u64) >> 0x38) as u8;
      v338 = SUB87(v180,0);
      v327 = v173;
      v328 = v174;
      v329 = v175;
      v331 = (v176 >> 0x38) as u8;
      v330 = v176 as [u8; 7];
      v367 = CONCAT17(v153,v152);
      v368 = CONCAT17(v155,v154);
      v373 = v160;
      v374 = v161;
      v375 = v162;
      v376 = v163;
      v369 = v156;
      v370 = v157;
      v371 = v158;
      v372 = v159;
      v384 = v171;
      v385 = v172;
      v381 = v168;
      v383 = v170;
      v382 = v169;
      v377 = v164;
      v378 = v165;
      v379 = v166;
      v380 = v167;
      v389._0_16_ = v448._0_16_;
      v241._0_16_ = a1[3];
      v239 = *(a1[2] as *mut u64);
      v240 = *(&mut a1[2][8] as *mut u64);
      v447 = ((*(&mut v42[0xd] as *mut u64) as u64) >> 0x18) as [u8; 5];
      v446 = *(&mut v42[0xd] as *mut u64) as [u8; 3];
      v324._8_8_ = v71 as u64;
      v324._0_8_ = v69 as u64;
      v325._0_8_ = 0xffffffffffffffff;
      v326._8_8_ = v51;
      v390 = v449;
      v322 = (v45 >> 0x28) as [u8; 3];
      v321 = (v45 >> 8) as i32;
      v320 = v45 as u8;
      v319 = SUB167(v6._0_16_,9);
      v318 = SUB161(v6._0_16_,8);
      v317 = SUB167(v6._0_16_,1);
      v12 = SUB161(v6._0_16_,0);
      v245._0_16_ = a1[7];
      v323 = v53;
      v340 = v67;
      v386 = v66;
      v387 = v65;
      v388 = v64;
      v391 = v47;
      v425 = v49;
      v443 = v48;
      __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertCsltTK35yF6pL_14delta_headless(&mut v14,a0 as i64 + 0x60,v15,&mut v12,&mut v9);
      if v14 != 0xffffffffffffffff {
        v44 = 0xf;
        if 0xf <= v14 {
          v44 = v14 - 0xf;
        }
        match v44 {
          0 => {
            if (v271 != 0xffffffffffffffff && (v271 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28._0_8_,v271,1);
            }
            if (v27 != 0xffffffffffffffff as *mut i64 && (v27 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v27,1);
            }
            if (v272 != 0xffffffffffffffff as *mut i64 && (v272 != core::ptr::null_mut__)) {
              v39 = v273;
              v40 = v272;
// label_10193c670:
              v51 = 1;
// label_10193c674:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v40,v51);
            }
          }
          1 => {
            if v29 != 0xffffffffffffffff as *mut i64 {
              if v29 != 0x2 as *mut i64 { // branch-flip
                if v276 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v277,v276,1);
                }
                if v278 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v279,v278,1);
                }
                v45 = v286 ^ 0x8000000000000000;
                if 0 <= (v286 as i64) {
                  v45 = 2;
                }
                if v45 != 0 {
                  if v45 != 1 { // branch-flip
                    v54 = 200;
                    v45 = v286;
                  }
                  else {
                    v54 = 0xd0;
                    v45 = v287;
                  }
                  if v45 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v35 as i64 + v54 as u64) as *mut u64),v45,1);
                  }
                }
                if v33 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v281,v33,1);
                }
                if (v29 != core::ptr::null_mut__ && (v272 != core::ptr::null_mut__)) {
                  (*(v272[4] as *mut *const ()))(v275,v273,v274);
                }
                if v283 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v284,v283,1);
                }
              }
              else {
                (*(v272[4] as *mut *const ()))(v275,v273,v274);
              }
            }
            if (v35[0] != core::ptr::null_mut__ && (v35[1] != core::ptr::null_mut__)) {
              (*(v35[1][4] as *mut *const ()))(v28._8_8_,v271,v28._0_8_);
            }
            if (v293 != 0xffffffffffffffff as *mut i64 && (v293 != core::ptr::null_mut__)) {
              v39 = v294;
              v40 = v293;
              /* kuna: unstructured goto to label_10193c670 */ panic!("kuna: unstructured goto to label_10193c670");
            }
          }
          2 | 10 | 0xe => {
            break;
          }
          3 => {
            v44 = *v21[0];
            *v21[0] = v44 + -1;
            LORelease();
            if v44 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v21);
            }
            if v27 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v27,1);
            }
            if (v272 != 0xffffffffffffffff as *mut i64 && (v272 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v273,v272,1);
            }
            v44 = *v22[0];
            *v22[0] = v44 + -1;
            if v44 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_E9drop_slowCsd3o7nXBhynO_6thread(v22);
            }
            if v275 != 0xffffffffffffffff {
              v45 = v275 ^ 0x8000000000000000;
              if 0 <= (v275 as i64) {
                v45 = 5;
              }
              if 3 <= v45 {
                if v45 != 3 { // branch-flip
                  if v45 != 4 { // branch-flip
                    __RINvMsa_NtCsftEwoegLXVZ_9hashbrown3rawNtB6_13RawTableInner16drop_inner_tablejNtNtNtNtCs1ndTrUC6f4R_14allocator_api26stable5alloc6global6GlobalECsltTK35yF6pL_14delta_headless(&mut v32,&mut v33,8,8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSINtCsdUSM20XaA0S_8indexmap6BucketNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECsltTK35yF6pL_14delta_headless(v276,v277);
                    if v275 != 0 {
                      v40 = (v275 * 0x68) as *mut i64;
                      v39 = v276;
// label_10193c854:
                      v51 = 8;
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v40,v51); // crossjump-dupe
                    }
                  }
                  else {
                    if v32 != core::ptr::null_mut__ {
                      v40 = v32;
                      v39 = v277;
                      loop {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsltTK35yF6pL_14delta_headless(v39);
                        v39 = &mut v39[9];
                        v40 = (v40 as i64 + -1) as *mut i64;
                        if !(v40 != core::ptr::null_mut__) {
                          break;
                        }
                      }
                    }
                    if v276 != core::ptr::null_mut__ {
                      v40 = (v276 as i64 * 0x48) as *mut i64;
                      v39 = v277;
                      /* kuna: unstructured goto to label_10193c854 */ panic!("kuna: unstructured goto to label_10193c854");
                    }
                  }
                }
                else if v276 != core::ptr::null_mut__ {
                  v51 = 1;
                  v39 = v277;
                  v40 = v276;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v40,v51);
                }
              }
            }
            if (0x2 as *mut i64) <= v35[0] {
// label_10193c868:
              (*(v35[1][4] as *mut *const ()))(v28._8_8_,v271,v28._0_8_);
            }
          }
          4 => {
            v44 = *v25[0];
            *v25[0] = v44 + -1;
            LORelease();
            if v44 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v25);
            }
            v44 = *v26[0];
            *v26[0] = v44 + -1;
            if v44 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_E9drop_slowCsd3o7nXBhynO_6thread(v26);
            }
          }
          5 => {
            if v271 != 0 {
              v39 = &mut v35[1][1];
              v45 = v271;
              loop {
                if v39[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v39,v39[-1],1);
                }
                v39 = &mut v39[3];
                v45 -= 1;
                if !(v45 != 0) {
                  break;
                }
              }
            }
            if v35[0] != core::ptr::null_mut__ {
              v40 = (v35[0] as i64 * 0x18) as *mut i64;
              v39 = v35[1];
// label_10193c260:
              v51 = 8;
              /* kuna: unstructured goto to label_10193c674 */ panic!("kuna: unstructured goto to label_10193c674");
            }
          }
          6 => {
            if v35[0] != 0xffffffffffffffff as *mut i64 {
              v45 = v35[0] as u64 ^ 0x8000000000000000;
              if 0 <= (v35[0] as i64) {
                v45 = 3;
              }
              if 2 <= (v45 as i64) { // branch-flip
                if v45 != 2 { // branch-flip
                  if v45 != 3 { // branch-flip
// label_10193c468:
                    (*(v35[1][4] as *mut *const ()))(v28._8_8_,v271,v28._0_8_);
                  }
                  else {
                    v44 = *(v28._0_8_ as *mut i64);
                    *(v28._0_8_ as *mut i64) = v44 + -1;
                    LORelease();
                    if v44 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v28);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtB7_4sync3ArceEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v14 as u64 | 8);
                    if v35[0] != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35[1],(v35[0] as i64) << 4,8);
                    }
                    if v29 != core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_10193c4ec */ panic!("kuna: unstructured goto to label_10193c4ec");
                    }
                  }
                }
                else {
                  v44 = *v35[1];
                  *v35[1] = v44 + -1;
                  LORelease();
                  if v44 != 1 { // branch-flip
                    v44 = *(v28._0_8_ as *mut i64);
                    *(v28._0_8_ as *mut i64) = v44 + -1;
                    LORelease();
                  }
                  else {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v35[1]);
                    v44 = *(v28._0_8_ as *mut i64);
                    *(v28._0_8_ as *mut i64) = v44 + -1;
                    LORelease();
                  }
                  if v44 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v28);
                  }
                  if v27 != core::ptr::null_mut__ {
                    v44 = *v27;
                    *v27 = v44 + -1;
                    LORelease();
                    if v44 == 1 {
                      DataMemoryBarrier(2,1);
                      v38 = &mut v27;
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v38); // crossjump-dupe
                    }
                  }
                }
              }
              else if v45 != 0 { // branch-flip
                if v45 != 1 {
                  /* kuna: unstructured goto to label_10193c468 */ panic!("kuna: unstructured goto to label_10193c468");
                }
                v44 = *v35[1];
                *v35[1] = v44 + -1;
                LORelease();
                if v44 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v35[1]);
                }
                if v27 != core::ptr::null_mut__ {
                  v44 = *v27;
                  *v27 = v44 + -1;
                  LORelease();
                  if v44 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v27);
                  }
                }
                v44 = *(v28._0_8_ as *mut i64);
                *(v28._0_8_ as *mut i64) = v44 + -1;
                LORelease();
                if v44 == 1 {
                  DataMemoryBarrier(2,1);
                  v38 = v28 as *mut *mut i64;
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v38);
                }
              }
              else {
                v44 = *v35[1];
                *v35[1] = v44 + -1;
                LORelease();
                if v44 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v35[1]);
                }
                if v28._0_8_ as *mut i64 != core::ptr::null_mut__ {
                  v44 = *(v28._0_8_ as *mut i64);
                  *(v28._0_8_ as *mut i64) = v44 + -1;
                  LORelease();
                  if v44 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v28);
                  }
                  v44 = *v27;
                  *v27 = v44 + -1;
                  LORelease();
                  if v44 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v27);
                  }
// label_10193c4ec:
                  v44 = *v29;
                  *v29 = v44 + -1;
                  LORelease();
                  if v44 == 1 {
                    DataMemoryBarrier(2,1);
                    v38 = &mut v29;
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v38);
                  }
                }
              }
            }
            if v30[0] != core::ptr::null_mut__ {
              v44 = *v30[0];
              *v30[0] = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v30);
              }
              v44 = *v31[0];
              *v31[0] = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v31);
              }
            }
          }
          7 => {
            if (v272 != 0xffffffffffffffff as *mut i64 && (v272 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v273,v272,1);
            }
            if v27 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v27,1);
            }
            if (0x2 as *mut i64) <= v35[0] {
              (*(v35[1][4] as *mut *const ()))(v28._8_8_,v271,v28._0_8_);
            }
            if v17 != core::ptr::null_mut__ {
              v44 = *v17;
              *v17 = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v17);
              }
              v44 = *(CONCAT17(v291,v18) as *mut i64);
              *(CONCAT17(v291,v18) as *mut i64) = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v18);
              }
            }
            if v19 != core::ptr::null_mut__ {
              v44 = *v19;
              *v19 = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v19);
              }
              v44 = *v20[0];
              *v20[0] = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v20);
              }
            }
          }
          8 => {
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment25ChangeGuideHighlightBlockENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v14 as u64 | 8);
            if v35[0] != core::ptr::null_mut__ {
              v44 = 0x98;
              v39 = v35[1];
              v40 = v35[0];
// label_10193c25c:
              v40 = (v40 as i64 * v44) as *mut i64;
              /* kuna: unstructured goto to label_10193c260 */ panic!("kuna: unstructured goto to label_10193c260");
            }
          }
          9 => {
            if (0x2 as *mut i64) <= v35[0] {
              (*(v35[1][4] as *mut *const ()))(v28._8_8_,v271,v28._0_8_);
            }
            v44 = v27 as i64 + -4;
            if v27 <= (0x3 as *mut i64) {
              v44 = 1;
            }
            if (v44 != 0 && ((v44 != 1 || (v27 == 0x3 as *mut i64)))) {
              (*(v34[4] as *mut *const ()))(v273,v29,v272);
            }
            if v274 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v275,v274,1);
            }
            if (v277 != 0xffffffffffffffff as *mut i64 && (v277 != core::ptr::null_mut__)) {
              v39 = v32;
              v40 = v277;
              /* kuna: unstructured goto to label_10193c670 */ panic!("kuna: unstructured goto to label_10193c670");
            }
          }
          0xb => {
            if (v35[0] != 0xffffffffffffffff as *mut i64 && (v35[0] != core::ptr::null_mut__)) {
              v39 = v35[1];
              v40 = v35[0];
              /* kuna: unstructured goto to label_10193c670 */ panic!("kuna: unstructured goto to label_10193c670");
            }
          }
          0xc => {
            v44 = *v23[0];
            *v23[0] = v44 + -1;
            LORelease();
            if v44 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v23);
            }
            if v295 != 0xff { // branch-flip
              v44 = *v24;
              *v24 = v44 + -1;
              if v44 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_E9drop_slowCsd3o7nXBhynO_6thread(&mut v24);
              }
            }
            else {
              (**((v296 + 0x20) as *mut *mut *const ()))(v298,v297,v24);
            }
          }
          0xd => {
            if v16 != core::ptr::null_mut__ {
              v44 = *v16;
              *v16 = v44 + -1;
              LORelease();
              if v44 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v16);
              }
            }
          }
          0xf => {
            if v299 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v300,v299,1);
            }
            v44 = v14 - 3;
            if v14 <= 2 {
              v44 = 10;
            }
            if 6 <= v44 { // branch-flip
              if 8 <= v44 { // branch-flip
                if v44 != 8 { // branch-flip
                  if v44 != 9 {
                    if v44 == 10 {
                      v37 = &mut v14;
                      /* kuna: unstructured goto to label_10193c0c4 */ panic!("kuna: unstructured goto to label_10193c0c4");
                    }
                    /* kuna: unstructured goto to label_10193c44c */ panic!("kuna: unstructured goto to label_10193c44c");
                  }
                }
                else {
                  if v35[0] != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35[1],v35[0],1);
                  }
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment22SubthreadMergeConflictENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(v28);
                  if v28._0_8_ as *mut i64 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28._8_8_,v28._0_8_ * 0x128,8);
                  }
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment22SubthreadMergeFrontierENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v34);
                  if v34 != core::ptr::null_mut__ {
                    v44 = 0x68;
                    v39 = v29;
                    v40 = v34;
                    /* kuna: unstructured goto to label_10193c25c */ panic!("kuna: unstructured goto to label_10193c25c");
                  }
                }
              }
              else if v44 != 6 { // branch-flip
                if v44 != 7 {
                  /* kuna: unstructured goto to label_10193c44c */ panic!("kuna: unstructured goto to label_10193c44c");
                }
                if v35[0] != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35[1],v35[0],1);
                }
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment22SubthreadMergeConflictENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(v28);
                if v28._0_8_ as *mut i64 != core::ptr::null_mut__ {
                  v44 = 0x128;
                  v39 = v28._8_8_ as *mut i64;
                  v40 = v28._0_8_ as *mut i64;
                  /* kuna: unstructured goto to label_10193c25c */ panic!("kuna: unstructured goto to label_10193c25c");
                }
              }
              else {
                if v35[0] == 0x3 as *mut i64 {
                  (*(v35[1][4] as *mut *const ()))(v28._8_8_,v271,v28._0_8_);
                }
                if v27 == 0x3 as *mut i64 {
                  (*(v34[4] as *mut *const ()))(v273,v29,v272);
                }
              }
            }
            else if 4 <= ((v44 - 2) as u64) {
              if v44 != 0 { // branch-flip
                if v44 != 1 {
                  /* kuna: unstructured goto to label_10193c44c */ panic!("kuna: unstructured goto to label_10193c44c");
                }
                if 2 <= v283 {
                  (**((v284 + 0x20) as *mut *mut *const ()))(v287,v285,v286);
                }
                if v35[1] != 0xffffffffffffffff as *mut i64 {
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread9subagents20PendingWorktreeMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v35[1]);
                  if v35[1] != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v271,v35[1] as i64 * 200,8);
                  }
                  if v28._8_8_ != 0 {
                    v40 = (v28._8_8_ << 4) as *mut i64;
                    v39 = v27;
                    /* kuna: unstructured goto to label_10193c670 */ panic!("kuna: unstructured goto to label_10193c670");
                  }
                }
              }
              else if v35[0] == 0x3 as *mut i64 {
                /* kuna: unstructured goto to label_10193c868 */ panic!("kuna: unstructured goto to label_10193c868");
              }
            }
          }
          0x10 => {
            if v35[0] != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35[1],v35[0],1);
            }
            if (v34 != 0xffffffffffffffff as *mut i64 && (v34 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v34,1);
            }
            if v28._0_8_ as *mut i64 != core::ptr::null_mut__ {
              v39 = v28._8_8_ as *mut i64;
              v40 = v28._0_8_ as *mut i64;
              /* kuna: unstructured goto to label_10193c670 */ panic!("kuna: unstructured goto to label_10193c670");
            }
          }
          0x11 => {
            v37 = (&mut v14 as u64 | 8) as *mut u64;
// label_10193c0c4:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread13landed_change10LandResultECsltTK35yF6pL_14delta_headless(v37);
          }
          _ => {
// label_10193c44c:
            (*(v35[0][4] as *mut *const ()))(v28._0_8_,v35[1],v271);
          }
          
        }
      }
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsltTK35yF6pL_14delta_headless(&mut v14,&mut v8);
      v326._8_8_ = v310;
      v326._0_8_ = v309;
      v327 = v311;
      v328 = v312 as *mut i64;
      v329 = v313 as *mut i64;
      v331 = ((v314 as u64) >> 0x38) as u8;
      v330 = v314 as [u8; 7];
      v333 = ((v315 as u64) >> 0x38) as u8;
      v332 = v315 as [u8; 7];
      v335 = ((v316 as u64) >> 0x38) as u8;
      v334 = v316 as [u8; 7];
      v317 = ((v301 as u64) >> 8) as [u8; 7];
      v12 = v301 as u8;
      v319 = ((v302 as u64) >> 8) as [u8; 7];
      v318 = v302 as u8;
      v322 = ((v303 as u64) >> 0x28) as [u8; 3];
      v321 = ((v303 as u64) >> 8) as i32;
      v320 = v303 as u8;
      v323 = v304 as *mut i64;
      v324._8_8_ = v306;
      v324._0_8_ = v305;
      v325._8_8_ = v308;
      v325._0_8_ = v307;
      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB9_8worktree13WorktreeLabelNtNtCsd3o7nXBhynO_6thread9worktrees11WorktreeRefEEE6insertCsltTK35yF6pL_14delta_headless(v15,a0 as i64 + 0x2e0,&mut v12,&mut v14,&mut v9);
      v51 = v15._0_8_;
      if v15._0_8_ != -1 {
        v7 = v15._8_8_;
        if v237 != core::ptr::null_mut__ {
          v39 = v237;
          v40 = (v15._8_8_ + 0x60) as *mut i64;
          loop {
            if 2 <= (v40[10] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40[6],v40[10] << 5,8);
            }
            v1 = &mut v40[0x18];
            (**((*v40 + 0x20) as *mut *mut *const ()))(v40[3],v40[1],v40[2]);
            v39 = (v39 as i64 - 1) as *mut i64;
            v40 = v1;
            if !(v39 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v51 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v51 * 0xc0,0x10);
        }
      }
      v326._8_8_ = v310;
      v326._0_8_ = v309;
      v327 = v311;
      v328 = v312 as *mut i64;
      v329 = v313 as *mut i64;
      v331 = ((v314 as u64) >> 0x38) as u8;
      v330 = v314 as [u8; 7];
      v333 = ((v315 as u64) >> 0x38) as u8;
      v332 = v315 as [u8; 7];
      v335 = ((v316 as u64) >> 0x38) as u8;
      v334 = v316 as [u8; 7];
      v317 = ((v301 as u64) >> 8) as [u8; 7];
      v12 = v301 as u8;
      v319 = ((v302 as u64) >> 8) as [u8; 7];
      v318 = v302 as u8;
      v322 = ((v303 as u64) >> 0x28) as [u8; 3];
      v321 = ((v303 as u64) >> 8) as i32;
      v320 = v303 as u8;
      v323 = v304 as *mut i64;
      v324._8_8_ = v306;
      v324._0_8_ = v305;
      v325._8_8_ = v308;
      v325._0_8_ = v307;
      __RNvMs0_NtCsd3o7nXBhynO_6thread21mention_notificationsNtB7_10ThreadData28submit_mention_notifications(a0 as i64 + 0x10,&mut v12,&mut v9);
      if (3 <= v12 && (v12 & 6 != 2)) {
        (**((CONCAT71(v319,v318) + 0x20) as *mut *mut *const ()))(v324._0_8_,CONCAT35(v322,CONCAT41(v321,v320)),v323);
      }
      a1 = &mut a1[8];
      v52 += 1;
      if !(a1 != v2) {
        break;
      }
    }
// label_10193c93c:
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v9);
    if ((v80 != 0 && (v81 != 0)) && (v41 = v81 * 0x21 + 0x29, v41 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80 + v81 * -0x20 + -0x20,v41,8);
    }
    *((v46 + 0x10) as *mut i64) = *((v46 + 0x10) as *mut i64) + 1;
    if v75 != 0 {
      v46 = v75;
      v39 = (v74 + 0x60) as *mut i64;
      loop {
        if 2 <= (v39[10] as u64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[6],v39[10] << 5,8);
        }
        v40 = &mut v39[0x18];
        (**((*v39 + 0x20) as *mut *mut *const ()))(v39[3],v39[1],v39[2]);
        v46 -= 1;
        v39 = v40;
        if !(v46 != 0) {
          break;
        }
      }
    }
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v8 * 0xc0,0x10);
    }
    if (v13._0_8_ != -1 && (v13._0_8_ != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,v13._0_8_,1);
    }
  }
  else {
    if *(*a4 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a4 as i64 + 8) as *mut u64),*(*a4 as *mut i64),1);
    }
    v52 = 0;
  }
  return v52;
}