// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c67d04
// Symbol: __RNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtB6_11DeltaWindow19create_agent_thread
// Demangled: <delta_app::DeltaWindow>::create_agent_thread

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtB6_11DeltaWindow19create_agent_thread(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut u64, mut a3: *mut (), mut a4: *mut u64, mut a5: *mut i64) // return-dupe x3
{
  let mut v1: u32; // stack - 0x15278 | stack - 0x153f8 | w8 | w9
  let mut v2: u32; // stack - 0x15274 | stack - 0x153f0 | w8
  let mut v3: [u8; 16]; // q1 | stack - 0x125c0 | stack - 0x13d28
  let mut v4: [u8; 16]; // q0
  let mut v5: [u8; 16]; // q1 | stack - 0x12618 | stack - 0x1790
  let mut v6: [u8; 16]; // q0 | stack - 0x12608 | stack - 0x1780
  let mut v7: [u8; 16]; // d0 | d1 | q1 | stack - 0x125c0 | stack - 0x12630 | stack - 0x152d0 | stack - 0x7f | stack - 0x80 | x27 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x125d0 | stack - 0x12628 | x1:x0
  let mut v9: [u8; 8]; // stack - 0x125d0 | x28
  let mut v10: u64; // q0 | stack - 0x125c0 | stack - 0x153e8
  let mut v11: u64; // stack - 0x125b8 | x23
  let mut v12: [u8; 16]; // q0 | stack - 0x110 | stack - 0x15230
  let mut v13: [u8; 16]; // d0 | q0 | stack - 0x12588 | stack - 0x12620 | stack - 0x15228 | stack - 0x15230 | w8 | x23 | x24 | x26 | x8
  let mut v14: *mut u128; // d0 | stack - 0x13d40 | x8
  let mut v15: *mut *const (); // d0 | stack - 0x126e0 | stack - 0x13d38 | x23
  let mut v16: [u8; 8]; // d1 | q0 | stack - 0x110 | stack - 0x125d0 | stack - 0x12620 | stack - 0x12640 | w8 | x23 | x24 | x26 | x28 | x8
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x125d0 | stack - 0x12640 | x1 | x24 | x28
  let mut v18: [u8; 8]; // q0 | stack - 0x12640 | stack - 0xd0 | w8
  let mut v19: [u8; 24]; // stack - 0x152a8
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x153c0 | x8
  let mut v21: *mut i64; // q0 | stack - 0x12620 | stack - 0x152c8 | x8
  let mut v22: *mut *const (); // d0 | q0 | q1 | stack - 0x125b0 | stack - 0x125c8 | stack - 0x12638 | stack - 0x13d38 | stack - 0x15230 | stack - 0x153f0 | stack - 0x153f8 | w8 | x10 | x28 | x8 | x9
  let mut v23: u64; // d0 | stack - 0x15290
  let mut v24: u64; // d0 | stack - 0x13e10
  let mut v25: [u8; 312]; // stack - 0x12920
  let mut v26: [u8; 5688]; // stack - 0x1748
  let mut v27: *mut *const (); // stack - 0xc8 | x28 | x8
  let mut v28: [u8; 312]; // stack - 0x111b0
  let mut v29: u64; // d0 | stack - 0x13dc0
  let mut v30: [u8; 16]; // q1 | stack - 0x126a8
  let mut v31: *mut *const (); // stack - 0x125c8 | stack - 0x153f8 | stack - 0x98 | x1 | x8 | x9
  let mut v32: *mut i64; // q1 | stack - 0x12610 | stack - 0x152b8 | x8
  let mut v33: [u8; 17]; // stack - 0x71
  let mut v34: i64; // stack - 0x15270 | tmp_ldxn | x1 | x26 | x8
  let mut v35: u32; // stack - 0x153f0 | w0 | w8
  let mut v36: *mut (); // stack - 0x15400 | x0 | x21 | x28
  let mut v37: *mut u64; // x0 | x21
  let mut v38: *mut i64; // x0 | x3 | x8
  let mut v39: u64; // x1
  let mut v40: u64; // x1
  let mut v41: i64; // tmp_ldxn | x8
  let mut v42: u64; // x8
  let mut v43: u64; // x8
  let mut v44: i64; // stack - 0x153d0 | x22 | x23 | x8
  let mut v45: [u8; 8]; // d1 | stack - 0x125d0 | stack - 0x12640 | stack - 0x13d40 | x24
  let mut v46: *mut u64; // stack - 0x88 | stack - 0xc0 | x0 | x27
  let mut v47: *mut u64; // stack - 0x12590 | stack - 0x125c0 | stack - 0x13d30 | stack - 0x153c8 | stack - 0x88 | stack - 0xc0 | x20 | x27 | x3 | x9
  let mut v48: *mut *const (); // d0 | stack - 0x125c8 | stack - 0x13d38 | stack - 0x15230 | stack - 0x153f0 | stack - 0x153f8 | x10 | x23 | x28 | x8 | x9
  let mut v49: *mut *const (); // q1 | stack - 0x125c8 | stack - 0x12638 | stack - 0x13d38 | stack - 0xc8 | x0 | x26 | x28 | x8
  let mut v50: *mut *const (); // x0 | x26 | x28
  let mut v51: *mut *const (); // stack - 0x125c8 | stack - 0x15410 | x28 | x8
  let mut v52: u64; // stack - 0x125d0 | stack - 0x15408 | x26 | x9
  let mut v53: u64; // stack - 0x125c0 | stack - 0x15220 | stack - 0x15400 | x8
  let mut v54: *mut *const (); // stack - 0x125c8 | stack - 0x153f8 | x8 | x9
  let mut v55: [u8; 16]; // d1 | q1 | stack - 0x13d28 | stack - 0x153b0
  let mut v56: *mut *const (); // d0 | stack - 0x13d20 | stack - 0x153a0
  let mut v57: *mut u64; // q0 | stack - 0x13d18 | stack - 0x15398
  let mut v58: u64; // d1 | stack - 0x13d10 | stack - 0x15390
  let mut v59: *mut *const (); // q1 | stack - 0x13d08 | stack - 0x15388
  let mut v60: u64; // d0 | stack - 0x13d00 | stack - 0x15380
  let mut v61: u64; // q0 | stack - 0x13cf8 | stack - 0x15378
  let mut v62: u64; // d1 | stack - 0x13cf0 | stack - 0x15370
  let mut v63: u64; // q1 | stack - 0x13ce8 | stack - 0x15368
  let mut v64: u64; // d0 | stack - 0x13ce0 | stack - 0x15360
  let mut v65: u64; // q0 | stack - 0x13cd8 | stack - 0x15358
  let mut v66: u64; // d1 | stack - 0x13cd0 | stack - 0x15350
  let mut v67: u64; // q1 | stack - 0x13cc8 | stack - 0x15348
  let mut v68: u64; // d0 | stack - 0x13cc0 | stack - 0x15340
  let mut v69: u64; // q0 | stack - 0x13cb8 | stack - 0x15338
  let mut v70: u64; // d1 | stack - 0x13cb0 | stack - 0x15330
  let mut v71: u64; // q1 | stack - 0x13ca8 | stack - 0x15328
  let mut v72: u64; // d0 | stack - 0x13ca0 | stack - 0x15320
  let mut v73: u64; // q0 | stack - 0x13c98 | stack - 0x15318
  let mut v74: u64; // d1 | stack - 0x13c90 | stack - 0x15310
  let mut v75: u64; // q1 | stack - 0x13c88 | stack - 0x15308
  let mut v76: u64; // d0 | stack - 0x13c80 | stack - 0x15300
  let mut v77: u64; // q0 | stack - 0x13c78 | stack - 0x152f8
  let mut v78: u64; // stack - 0x13c70 | stack - 0x152f0 | x8
  let mut v79: [u8; 16]; // d0 | q0 | stack - 0x12608 | stack - 0x152e0
  let mut v80: [u8; 16]; // d0 | q0 | stack - 0x125b8 | stack - 0x125d0 | stack - 0x12628 | stack - 0x13d28 | stack - 0x152d0
  let mut v81: u64; // q0 | stack - 0x15288
  let mut v82: u64; // d1 | stack - 0x15280
  let mut v83: u32; // stack - 0x15278 | stack - 0x153f8 | w8 | w9
  let mut v84: u32; // stack - 0x15274 | stack - 0x153f0 | w8
  let mut v85: i64; // d0 | stack - 0x15270 | x26
  let mut v86: i64; // d0 | q0 | stack - 0x15268
  let mut v87: i64; // d1 | q0 | stack - 0x15260
  let mut v88: u64; // d0 | q1 | stack - 0x15258
  let mut v89: u64; // d0 | q0 | stack - 0x15250
  let mut v90: [u8; 16]; // d1 | q0 | stack - 0x15248
  let mut v91: u64; // q1 | stack - 0x15238 | x8
  let mut v92: [u8; 16]; // d1 | q0 | q1 | stack - 0x12578 | stack - 0x12588 | stack - 0x125a0 | stack - 0x12610 | stack - 0x13d10 | stack - 0x13d28 | stack - 0x15218 | stack - 0x15220 | x28 | x8 | x9
  let mut v93: [u8; 16]; // q0 | stack - 0x12570 | stack - 0x15210 | x9
  let mut v94: [u8; 16]; // q1 | stack - 0x12560 | stack - 0x15200
  let mut v95: u64; // d0 | stack - 0x12550 | stack - 0x151f0
  let mut v96: u64; // q0 | stack - 0x12548 | stack - 0x151e8
  let mut v97: u64; // d1 | stack - 0x12540 | stack - 0x151e0
  let mut v98: u64; // q1 | stack - 0x12538 | stack - 0x151d8
  let mut v99: u64; // d0 | stack - 0x12530 | stack - 0x151d0
  let mut v100: u64; // q0 | stack - 0x12528 | stack - 0x151c8
  let mut v101: u64; // d1 | stack - 0x12520 | stack - 0x151c0
  let mut v102: u64; // q1 | stack - 0x12518 | stack - 0x151b8
  let mut v103: u64; // d0 | stack - 0x12510 | stack - 0x151b0
  let mut v104: u64; // q0 | stack - 0x12508 | stack - 0x151a8
  let mut v105: u64; // d1 | stack - 0x12500 | stack - 0x151a0
  let mut v106: u64; // q1 | stack - 0x124f8 | stack - 0x15198
  let mut v107: u64; // d0 | stack - 0x124f0 | stack - 0x15190
  let mut v108: u64; // q0 | stack - 0x124e8 | stack - 0x15188
  let mut v109: u64; // d1 | stack - 0x124e0 | stack - 0x15180
  let mut v110: u64; // q1 | stack - 0x124d8 | stack - 0x15178
  let mut v111: u64; // d0 | stack - 0x124d0 | stack - 0x15170
  let mut v112: u64; // q0 | stack - 0x124c8 | stack - 0x15168
  let mut v113: u64; // d1 | stack - 0x124c0 | stack - 0x15160
  let mut v114: u64; // q1 | stack - 0x124b8 | stack - 0x15158
  let mut v115: u64; // d0 | stack - 0x124b0 | stack - 0x15150
  let mut v116: u64; // q0 | stack - 0x124a8 | stack - 0x15148
  let mut v117: u64; // stack - 0x124a0 | stack - 0x15140 | x8
  let mut v118: u64; // stack - 0x15060
  let mut v119: u64; // q0 | stack - 0x13e08
  let mut v120: u64; // d0 | d1 | stack - 0x13e00
  let mut v121: u64; // q0 | q1 | stack - 0x13df8
  let mut v122: [u8; 16]; // q0 | q2 | stack - 0x13df0
  let mut v123: [u8; 16]; // q2 | q3 | stack - 0x13de0
  let mut v124: u64; // stack - 0x13dd0 | x8 | x9
  let mut v125: u64; // q0 | stack - 0x13db8
  let mut v126: u64; // d1 | stack - 0x13db0
  let mut v127: u64; // q1 | stack - 0x13da8
  let mut v128: u64; // d0 | stack - 0x13da0
  let mut v129: u64; // q0 | stack - 0x13d98
  let mut v130: u64; // d1 | stack - 0x13d90
  let mut v131: u64; // q1 | stack - 0x13d88
  let mut v132: u64; // d0 | stack - 0x13d80
  let mut v133: u64; // q0 | stack - 0x13d78
  let mut v134: u64; // d1 | stack - 0x13d70
  let mut v135: u64; // q1 | stack - 0x13d68
  let mut v136: u64; // d0 | stack - 0x13d60
  let mut v137: u64; // q0 | stack - 0x13d58
  let mut v138: u64; // d1 | stack - 0x13d50
  let mut v139: u64; // q1 | stack - 0x13d48
  let mut v140: *mut *const (); // d0 | q0 | stack - 0x125b0 | stack - 0x125c8 | stack - 0x13d38 | stack - 0x153f0 | stack - 0xc8 | x0 | x23 | x26 | x28 | x8
  let mut v141: *mut u64; // d1 | stack - 0x125a8 | stack - 0x13d30 | stack - 0x153c8 | stack - 0x88 | stack - 0xc0 | x27 | x3 | x9
  let mut v142: u64; // q1 | stack - 0x125a0 | stack - 0x125b8 | stack - 0x13d28 | x23
  let mut v143: *mut *const (); // d0 | stack - 0x12598 | stack - 0x13d20 | stack - 0x15230 | stack - 0xf0 | x8
  let mut v144: *mut u64; // d0 | q0 | stack - 0x12590 | stack - 0x13d18 | stack - 0x15228 | stack - 0xe8
  let mut v145: u64; // d1 | q0 | stack - 0x12588 | stack - 0x13d10 | stack - 0x15220 | stack - 0xe0 | x8
  let mut v146: *mut *const (); // q1 | stack - 0x12580 | stack - 0x13d08 | stack - 0x15218 | stack - 0xd8 | x9
  let mut v147: u64; // d0 | stack - 0x13d00 | stack - 0x15230
  let mut v148: u64; // q0 | stack - 0x13cf8 | stack - 0x15228
  let mut v149: u64; // d1 | stack - 0x13cf0 | stack - 0x15220
  let mut v150: u64; // q1 | stack - 0x13ce8 | stack - 0x15218
  let mut v151: [u8; 16]; // d0 | q0 | stack - 0x13ce0 | stack - 0x15210
  let mut v152: [u8; 16]; // d1 | q1 | stack - 0x13cd0 | stack - 0x15200
  let mut v153: u64; // d0 | stack - 0x13cc0 | stack - 0x151f0
  let mut v154: u64; // q0 | stack - 0x13cb8 | stack - 0x151e8
  let mut v155: u64; // d1 | stack - 0x13cb0 | stack - 0x151e0
  let mut v156: u64; // q1 | stack - 0x13ca8 | stack - 0x151d8
  let mut v157: u64; // d0 | stack - 0x13ca0 | stack - 0x151d0
  let mut v158: u64; // q0 | stack - 0x13c98 | stack - 0x151c8
  let mut v159: u64; // d1 | stack - 0x13c90 | stack - 0x151c0
  let mut v160: u64; // q1 | stack - 0x13c88 | stack - 0x151b8
  let mut v161: u64; // d0 | stack - 0x13c80 | stack - 0x151b0
  let mut v162: u64; // q0 | stack - 0x13c78 | stack - 0x151a8
  let mut v163: u64; // d1 | stack - 0x13c70 | stack - 0x151a0 | x8
  let mut v164: u64; // q1 | stack - 0x13c68 | stack - 0x15198
  let mut v165: u64; // d0 | stack - 0x13c60 | stack - 0x15190
  let mut v166: u64; // q0 | stack - 0x13c58 | stack - 0x15188
  let mut v167: u64; // d1 | stack - 0x13c50 | stack - 0x15180
  let mut v168: u64; // q1 | stack - 0x13c48 | stack - 0x15178
  let mut v169: u64; // d0 | stack - 0x13c40 | stack - 0x15170
  let mut v170: u64; // q0 | stack - 0x13c38 | stack - 0x15168
  let mut v171: u64; // d1 | stack - 0x13c30 | stack - 0x15160
  let mut v172: u64; // q1 | stack - 0x13c28 | stack - 0x15158
  let mut v173: u64; // d0 | stack - 0x13c20 | stack - 0x15150
  let mut v174: u64; // q0 | stack - 0x13c18 | stack - 0x15148
  let mut v175: u64; // stack - 0x13c10 | stack - 0x15140 | x8
  let mut v176: i64; // d0 | stack - 0x127e8 | stack - 0x153c0 | x8
  let mut v177: u64; // q0 | stack - 0x127e0 | stack - 0x153b8
  let mut v178: u64; // d1 | stack - 0x127d8 | stack - 0x153b0
  let mut v179: u64; // q1 | stack - 0x127d0 | stack - 0x153a8
  let mut v180: *mut *const (); // d0 | stack - 0x127c8 | stack - 0x153a0
  let mut v181: *mut u64; // q0 | stack - 0x127c0 | stack - 0x15398
  let mut v182: u64; // d1 | stack - 0x127b8 | stack - 0x15390
  let mut v183: *mut *const (); // q1 | stack - 0x127b0 | stack - 0x15388
  let mut v184: u64; // d0 | stack - 0x127a8 | stack - 0x15380
  let mut v185: u64; // q0 | stack - 0x127a0 | stack - 0x15378
  let mut v186: u64; // d1 | stack - 0x12798 | stack - 0x15370
  let mut v187: u64; // q1 | stack - 0x12790 | stack - 0x15368
  let mut v188: u64; // d0 | stack - 0x12788 | stack - 0x15360
  let mut v189: u64; // q0 | stack - 0x12780 | stack - 0x15358
  let mut v190: u64; // d1 | stack - 0x12778 | stack - 0x15350
  let mut v191: u64; // q1 | stack - 0x12770 | stack - 0x15348
  let mut v192: u64; // d0 | stack - 0x12768 | stack - 0x15340
  let mut v193: u64; // q0 | stack - 0x12760 | stack - 0x15338
  let mut v194: u64; // d1 | stack - 0x12758 | stack - 0x15330
  let mut v195: u64; // q1 | stack - 0x12750 | stack - 0x15328
  let mut v196: u64; // d0 | stack - 0x12748 | stack - 0x15320
  let mut v197: u64; // q0 | stack - 0x12740 | stack - 0x15318
  let mut v198: u64; // d1 | stack - 0x12738 | stack - 0x15310
  let mut v199: u64; // q1 | stack - 0x12730 | stack - 0x15308
  let mut v200: u64; // d0 | stack - 0x12728 | stack - 0x15300
  let mut v201: u64; // q0 | stack - 0x12720 | stack - 0x152f8
  let mut v202: u64; // stack - 0x12718 | stack - 0x152f0 | x8
  let mut v203: *mut *const (); // d0 | stack - 0x12710
  let mut v204: *mut u64; // q0 | stack - 0x12708
  let mut v205: u64; // d0 | stack - 0x125b8 | stack - 0x12700 | stack - 0x152d0
  let mut v206: *mut *const (); // q0 | stack - 0x126f8
  let mut v207: [u8; 16]; // q1 | stack - 0x125a8 | stack - 0x126f0 | stack - 0x152c0
  let mut v208: u64; // q0 | stack - 0x126d8
  let mut v209: [u8; 16]; // q1 | stack - 0x126d0
  let mut v210: [u8; 16]; // q0 | stack - 0x126c0
  let mut v211: [u8; 16]; // q2 | stack - 0x12698
  let mut v212: [u8; 16]; // q4 | stack - 0x12688
  let mut v213: [u8; 16]; // q3 | stack - 0x12678
  let mut v214: u64; // d1 | stack - 0x12668
  let mut v215: u64; // q1 | stack - 0x12660
  let mut v216: u64; // d2 | stack - 0x12658
  let mut v217: u64; // q2 | stack - 0x12650
  let mut v218: u64; // stack - 0x12648 | x8
  let mut v219: u64; // d1 | stack - 0x12618 | stack - 0x152c0
  let mut v220: u64; // d0 | stack - 0x12608 | stack - 0x152e0
  let mut v221: *mut u64; // d0 | q0 | stack - 0x12590 | stack - 0x12600 | stack - 0x152d8 | x20
  let mut v222: u64; // q0 | stack - 0x125f8
  let mut v223: u64; // d1 | stack - 0x125f0
  let mut v224: u64; // q1 | stack - 0x125e8
  let mut v225: u64; // stack - 0x125e0 | x9
  let mut v226: [u8; 16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x125a0 | stack - 0x125b8 | stack - 0x125c0 | stack - 0x12610 | stack - 0x12628 | stack - 0x12630 | stack - 0x12700 | stack - 0x13d28 | stack - 0x13d40 | stack - 0x152d0 | stack - 0x153e8 | stack - 0x153f0 | x23 | x27 | x8 | x9
  let mut v227: *mut *const (); // d0 | q0 | stack - 0x125b0 | stack - 0x126f8 | stack - 0x13d38
  let mut v228: *mut u64; // d1 | q0 | stack - 0x125a8 | stack - 0x13d30
  let mut v229: u64; // d1 | q1 | stack - 0x125a0 | stack - 0x13d28
  let mut v230: *mut *const (); // d0 | q1 | stack - 0x12598 | stack - 0x12710 | stack - 0x13d20 | stack - 0x15230 | x8
  let mut v231: *mut u64; // d0 | q0 | stack - 0x12590 | stack - 0x12708 | stack - 0x13d18 | stack - 0x15228 | stack - 0x15230 | x20
  let mut v232: u64; // d1 | q0 | stack - 0x12588 | stack - 0x13d10 | stack - 0x15220 | stack - 0x15228
  let mut v233: *mut *const (); // d1 | q1 | stack - 0x12580 | stack - 0x13d08 | stack - 0x15218 | stack - 0x15220 | x9
  let mut v234: u64; // q1 | stack - 0x12578 | stack - 0x15218
  let mut v235: [u8; 16]; // q0 | stack - 0x12570
  let mut v236: [u8; 16]; // q1 | stack - 0x12560
  let mut v237: u64; // d0 | stack - 0x12550
  let mut v238: u64; // q0 | stack - 0x12548
  let mut v239: u64; // d1 | stack - 0x12540
  let mut v240: u64; // q1 | stack - 0x12538
  let mut v241: u64; // d0 | stack - 0x12530
  let mut v242: u64; // q0 | stack - 0x12528
  let mut v243: u64; // d1 | stack - 0x12520
  let mut v244: u64; // q1 | stack - 0x12518
  let mut v245: u64; // d0 | stack - 0x12510
  let mut v246: u64; // q0 | stack - 0x12508
  let mut v247: u64; // d1 | stack - 0x12500
  let mut v248: u64; // q1 | stack - 0x124f8
  let mut v249: u64; // d0 | stack - 0x124f0
  let mut v250: u64; // q0 | stack - 0x124e8
  let mut v251: u64; // d1 | stack - 0x124e0
  let mut v252: u64; // q1 | stack - 0x124d8
  let mut v253: u64; // d0 | stack - 0x124d0
  let mut v254: u64; // q0 | stack - 0x124c8
  let mut v255: u64; // d1 | stack - 0x124c0
  let mut v256: u64; // q1 | stack - 0x124b8
  let mut v257: u64; // d0 | stack - 0x124b0
  let mut v258: u64; // q0 | stack - 0x124a8
  let mut v259: u64; // stack - 0x124a0 | x8
  let mut v260: u64; // stack - 0x11078
  let mut v261: *mut *const (); // stack - 0x11070 | stack - 0x125c8 | stack - 0x15410 | x28 | x8
  let mut v262: u64; // stack - 0x11068 | stack - 0x125c0 | stack - 0x15220 | stack - 0x15400 | x8
  let mut v263: u64; // d0 | stack - 0x11050 | stack - 0x13e00
  let mut v264: u64; // q0 | stack - 0x11048 | stack - 0x13df8
  let mut v265: [u8; 16]; // q0 | stack - 0x11040 | stack - 0x13df0
  let mut v266: [u8; 16]; // q2 | stack - 0x11030 | stack - 0x13de0
  let mut v267: u64; // stack - 0x11020 | stack - 0x13dd0 | x8
  let mut v268: u8; // stack - 0x11018
  let mut v269: u64; // d0 | stack - 0x12640 | stack - 0x17b0
  let mut v270: u64; // q0 | stack - 0x12638 | stack - 0x17a8
  let mut v271: u64; // d1 | stack - 0x12630 | stack - 0x17a0
  let mut v272: u64; // q1 | stack - 0x12628 | stack - 0x1798
  let mut v273: *mut u64; // d0 | stack - 0x12600 | stack - 0x1770
  let mut v274: u64; // q0 | stack - 0x125f8 | stack - 0x1768
  let mut v275: u64; // d1 | stack - 0x125f0 | stack - 0x1760
  let mut v276: u64; // q1 | stack - 0x125e8 | stack - 0x1758
  let mut v277: u64; // stack - 0x125e0 | stack - 0x1750 | x9
  let mut v278: [u8; 16]; // q1 | stack - 0x100 | stack - 0x15220
  let mut v279: *mut *const (); // d0 | stack - 0x125b0 | stack - 0xf0
  let mut v280: *mut u64; // q0 | stack - 0x125a8 | stack - 0xe8
  let mut v281: u64; // d1 | stack - 0x125a0 | stack - 0xe0
  let mut v282: *mut *const (); // q1 | stack - 0x12598 | stack - 0xd8
  let mut v283: *mut u64; // stack - 0xc0 | x27
  let mut v284: *mut (); // stack - 0x90
  let mut v285: *mut u64; // stack - 0x88 | x27
  let mut v286: u8; // stack - 0x80
  let mut v287: [u8; 7]; // stack - 0x7f
  let mut v288: [u8; 24]; // d1 | q1 | stack - 0x125c0 | stack - 0x12618 | stack - 0x13d18 | stack - 0x152c0
  
  v118 = 0;
  v45 = v12 as *mut u128;
  if *((a3 as i64 + 0x120) as *mut u8) & 1 != 0 {
    v44 = *a5;
    __RNvCse8sEpx4w0MC_14delta_settings14agent_profiles(v13,v44);
    v34 = 0;
    if *((a3 as i64 + 0x110) as *mut i64) != 0 {
      v34 = a3 as i64 + 0x110;
    }
    __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models23requested_agent_profile(&mut v14,v13,v34);
    v48 = v140;
    if v14 != 0xffffffffffffffff as *mut u128 {
      v72 = v157;
      v73 = v158;
      v74 = v159;
      v75 = v160;
      v76 = v161;
      v77 = v162;
      v78 = v163;
      v64 = v151._0_8_;
      v65 = v151._8_8_;
      v66 = v152._0_8_;
      v67 = v152._8_8_;
      v68 = v153;
      v69 = v154;
      v70 = v155;
      v71 = v156;
      v56 = v143;
      v57 = v144;
      v58 = v145;
      v59 = v146;
      v60 = v147;
      v61 = v148;
      v62 = v149;
      v63 = v150;
      v20._8_8_ = v140 as u64;
      v20._0_8_ = v14 as u64;
      v55._8_8_ = v142;
      v55._0_8_ = v141 as u64;
      if v93._0_8_ != 0 {
        v41 = v93._0_8_ * 8 + 8;
        v34 = v93._0_8_ + v41 + 9;
        if v34 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92._8_8_ - v41,v34,8);
        }
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v13);
      if v13._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,v13._0_8_ * 0xf0,8);
      }
      v48 = ((v20._0_8_ == -1) as u64) as *mut *const ();
      /* kuna: unstructured goto to label_100c67e64 */ panic!("kuna: unstructured goto to label_100c67e64");
    }
    v15 = v140;
    v17._0_16_ = ZEXT816(1) << 0x40;
    v8._8_8_ = 0;
    v8._0_8_ = v7._8_8_;
    v7._0_16_ = v8._0_16_ << 0x40;
    v226._0_8_ = 0x60000020;
    v22 = 0x1095538a8 as *mut *const ();
    v16._0_8_ = v17 as [u8; 8];
    if __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v15,v16) == 0 {
      v18._0_16_ = v17._0_16_;
      v283 = v7._0_8_ as *mut u64;
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v16,v18,0x109551978);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a1,v16,0,a5);
      *a0 = dat_107805ea0;
      *(a0[1] as *mut *mut *const ()) = v48;
      if v93._0_8_ != 0 {
        v44 = v93._0_8_ * 8 + 8;
        v34 = v93._0_8_ + v44 + 9;
        if v34 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92._8_8_ - v44,v34,8);
        }
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v13);
      if v13._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,v13._0_8_ * 0xf0,8);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread19CreateThreadRequestECs8hsSsqM5tuH_9delta_app(a3); // return-dupe
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,v33,0x1095517e8,0x1095538d8);
    /* kuna: unstructured goto to label_100c68edc */ panic!("kuna: unstructured goto to label_100c68edc");
  }
  v20._0_8_ = 0xffffffffffffffff;
  v44 = *a5;
  v48 = 0x1 as *mut *const ();
// label_100c67e64:
  v45 = 0x8000000000000004;
  v15 = *a2 as *mut *const ();
  v208 = a2[1];
  v209._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
  v210._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
  v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a1 as i64 + 0x1f8,&mut v15);
  v40 = SUB168(v8._0_16_,8);
  v47 = a4;
  v49 = v48;
  if SUB168(v8._0_16_,0) != 1 {
    /* kuna: unstructured goto to label_100c68054 */ panic!("kuna: unstructured goto to label_100c68054");
  }
  v42 = *((a1 as i64 + 0x208) as *mut u64);
  if v42 <= v40 {
// label_100c68f10:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v42,0x10957fe08);
// label_100c68f24:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v54,v226._0_8_);
// label_100c68f30:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v45,v92._0_8_);
    /* kuna: unstructured goto to label_100c68f3c */ panic!("kuna: unstructured goto to label_100c68f3c");
  }
  v46 = (*((a1 as i64 + 0x200) as *mut i64) + v40 * 0x1570) as *mut u64;
  v47 = v46;
  if *v46 <= 1 {
    v16._0_8_ = 0x8000000000000004;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadErrorECs8hsSsqM5tuH_9delta_app(v16);
    __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread21attached_subagent_ref(v16,v46);
    if v22 as u8 != 0x2 { // branch-flip
      v45 = 0x8000000000000006;
    }
    else {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v14,v46);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25model_settings_for_thread(v16,a1,&mut v14,v44);
      v3._0_16_ = v226._0_16_;
      v8._0_16_ = v16._0_16_;
      v14 = 0x8000000000000004 as *mut u128;
      v47 = v141;
      v49 = v140;
      if v16._0_8_ != 0xfffffffffffffffd {
        v47 = v231;
        v13._8_8_ = v228 as u64;
        v13._0_8_ = v227 as u64;
        v92._8_8_ = v230 as u64;
        v92._0_8_ = v229;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadErrorECs8hsSsqM5tuH_9delta_app(&mut v14);
        v219 = SUB168(v13._0_16_,8);
        v21 = SUB168(v13._0_16_,0);
        v220 = SUB168(v92._0_16_,8);
        v32 = SUB168(v92._0_16_,0);
        v7._0_16_ = v3._0_16_;
        v17._0_16_ = v8._0_16_;
        v221 = v47;
        if v21 != core::ptr::null_mut__ {
          v16._0_8_ = 0x8000000000000007;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadErrorECs8hsSsqM5tuH_9delta_app(v16);
          v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v44 + 0x28,*((a1 as i64 + 0xa80) as *mut u32),*((a1 as i64 + 0xa84) as *mut u32));
          v50 = SUB168(v8._0_16_,0);
          if v50 != core::ptr::null_mut__ {
            (**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(v16);
            if v22 == 0xb408a4d9042af35f as *mut *const () && v16._0_8_ == 0x7e7e69e1564a67fc {
              if v48 as i32 == 0 {
                v38 = core::ptr::null_mut__;
                if *((a3 as i64 + 0xb0) as *mut i64) != -2 {
                  v38 = (a3 as i64 + 0xb0) as *mut i64;
                }
                v46 = v17 as *mut u64;
                __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models28subagent_spawn_configuration(v16,v50,&mut v21,v20,v38,v44);
                v52 = v16._0_8_;
                if v16._0_8_ == 0xffffffffffffffff {
                  v45 = (0x800000000000000b as *mut u128) as [u8; 8];
                  v49 = v22;
                  /* kuna: unstructured goto to label_100c68eb0 */ panic!("kuna: unstructured goto to label_100c68eb0");
                }
                v51 = v22;
                v53 = v226._0_8_;
                v14 = v226._8_8_ as *mut u128;
                v140 = v227;
                v141 = v228;
                v142 = v229;
                v144 = v231;
                v145 = v232;
                v143 = v230;
                v146 = v233;
                v13._8_8_ = v231 as u64;
                v13._0_8_ = v230 as u64;
                v92._8_8_ = v233 as u64;
                v92._0_8_ = v232;
                v22 = v227;
                v16._0_8_ = v226._8_8_ as [u8; 8];
                v226._8_8_ = v229;
                v226._0_8_ = v228 as u64;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsd3o7nXBhynO_6thread16LanguageModelKeyEECs8hsSsqM5tuH_9delta_app(&mut v21);
                v219 = SUB168(v13._0_16_,8);
                v21 = SUB168(v13._0_16_,0);
                v220 = SUB168(v92._0_16_,8);
                v32 = SUB168(v92._0_16_,0);
                if 1 <= (v17._0_8_ as i64) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._8_8_,v17._0_8_,1);
                }
                v7._0_16_ = v226._0_16_;
                v17._0_16_ = v16._0_16_;
                v80._8_8_ = v21 as u64;
                v80._0_8_ = v226._8_8_;
                v288._8_8_ = v32 as u64;
                v288._0_8_ = v219;
                v79._8_8_ = v221 as u64;
                v79._0_8_ = v220;
                v45 = v16._0_8_;
                v47 = v226._0_8_ as *mut u64;
                v49 = v22;
// label_100c6844c:
                v205 = v80._0_8_;
                v206 = v80._8_8_ as *mut *const ();
                v207._0_16_ = v288._0_16_;
                v203 = v79._0_8_ as *mut *const ();
                v204 = v79._8_8_ as *mut u64;
                v1 = *(&mut a5[1] as *mut u32);
                v2 = *((a5 as i64 + 0xc) as *mut u32);
                v54 = CONCAT44(v54._4_4_,v1) as *mut *const ();
                v34 = a5[2];
                if (v34 != -1 && (v41 = *((v34 + 8) as *mut i64), *((v34 + 8) as *mut i64) = v41 + 1, v41 < 0)) {
                  (*(SoftwareBreakpoint(1,0x100c68f64) as *mut *const ()))(); // jump-as-call, return-dupe
                  return;
                }
                v86 = a5[3];
                v87 = a5[4];
                v88 = a4[0x344];
                v89 = a4[0x345];
                v90._0_16_ = *(&mut a4[0x346] as *mut [u8; 16]);
                v91 = a4[0x348];
                __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25new_thread_repository_ids(&mut v23,a1,a2,v44);
                v83 = v1;
                v84 = v2;
                v85 = v34;
                v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a1 as i64 + 0x1f8,a2);
                v40 = SUB168(v8._0_16_,8);
                if SUB168(v8._0_16_,0) != 1 {
                  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_no_entry_found_for_key_,0x16,0x109551900); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v42 = *((a1 as i64 + 0x208) as *mut u64);
                if v42 <= v40 {
                  /* kuna: unstructured goto to label_100c68f10 */ panic!("kuna: unstructured goto to label_100c68f10");
                }
                v46 = (*((a1 as i64 + 0x200) as *mut i64) + v40 * 0x1570) as *mut u64;
                if 2 <= *v46 { // branch-flip
// label_100c68ee8:
                  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109551918);
// label_100c68ef4:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x125f0);
                }
                else {
                  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v13,v46);
                  __RNvMNtCsd3o7nXBhynO_6thread10attachmentNtB4_6Thread23payload_source_for_text(&mut v24,v13,*((a3 as i64 + 0x88) as *mut u64),*((a3 as i64 + 0x90) as *mut u64));
                  if v20._0_8_ != -1 {
                    v196 = v72;
                    v197 = v73;
                    v198 = v74;
                    v199 = v75;
                    v200 = v76;
                    v201 = v77;
                    v188 = v64;
                    v189 = v65;
                    v190 = v66;
                    v191 = v67;
                    v192 = v68;
                    v193 = v69;
                    v194 = v70;
                    v195 = v71;
                    v180 = v56;
                    v181 = v57;
                    v182 = v58;
                    v183 = v59;
                    v184 = v60;
                    v185 = v61;
                    v186 = v62;
                    v187 = v63;
                    v176 = v20._0_8_;
                    v177 = v20._8_8_;
                    v178 = v55._0_8_;
                    v179 = v55._8_8_;
                    v202 = v78;
                    memcpy(&mut v14,v13,0x1420);
                    memcpy(v25,a3,0x138);
                    if (v34 != -1 && (v41 = *((v34 + 8) as *mut i64), *((v34 + 8) as *mut i64) = v41 + 1, v41 < 0)) {
                      (*(SoftwareBreakpoint(1,0x100c68f64) as *mut *const ()))();
                      return;
                    }
                    memcpy(v26,&mut v14,0x1630);
                    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v17,v44,0x109551930);
                    v273 = v221;
                    v274 = v222;
                    v275 = v223;
                    v276 = v224;
                    v277 = v225;
                    v269 = v17._0_8_;
                    v270 = v17._8_8_;
                    v271 = v7._0_8_;
                    v272 = v7._8_8_;
                    v6._8_8_ = v220;
                    v6._0_8_ = v32 as u64;
                    v5._8_8_ = v219;
                    v5._0_8_ = v21 as u64;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x125f0,0x10) as *mut ();
                    if v36 != core::ptr::null_mut__ {
                      memcpy(v36,v16,0x124b8);
                      *((v36 as i64 + 0x124b8) as *mut [u8; 8]) = v52;
                      *((v36 as i64 + 0x124c0) as *mut *mut *const ()) = v51;
                      *((v36 as i64 + 0x124c8) as *mut u64) = v53;
                      *((v36 as i64 + 0x124f0) as *mut i64) = v85;
                      *((v36 as i64 + 75000) as *mut i64) = v86;
                      *((v36 as i64 + 0x12500) as *mut i64) = v87;
                      *((v36 as i64 + 0x12508) as *mut u64) = v88;
                      *((v36 as i64 + 0x12510) as *mut u64) = v89;
                      *((v36 as i64 + 0x12518) as *mut u64) = v90._0_8_;
                      *((v36 as i64 + 0x12520) as *mut u64) = v90._8_8_;
                      *((v36 as i64 + 0x12528) as *mut u64) = v91;
                      *((v36 as i64 + 0x124d0) as *mut u64) = v23;
                      *((v36 as i64 + 0x124d8) as *mut u64) = v81;
                      *((v36 as i64 + 0x124e0) as *mut u64) = v82;
                      *((v36 as i64 + 0x124e8) as *mut u64) = CONCAT44(v84,v83);
                      *((v36 as i64 + 0x12570) as *mut u64) = v124;
                      *((v36 as i64 + 0x12550) as *mut [u8; 16]) = v122._0_16_;
                      *((v36 as i64 + 0x12560) as *mut [u8; 16]) = v123._0_16_;
                      *((v36 as i64 + 0x12530) as *mut u64) = v24;
                      *((v36 as i64 + 0x12538) as *mut u64) = v119;
                      *((v36 as i64 + 0x12540) as *mut u64) = v120;
                      *((v36 as i64 + 0x12548) as *mut u64) = v121;
                      *((v36 as i64 + 0x12578) as *mut [u8; 8]) = v45;
                      *((v36 as i64 + 0x12580) as *mut *mut *const ()) = v49;
                      *((v36 as i64 + 0x12588) as *mut *mut u64) = v47;
                      *((v36 as i64 + 0x12590) as *mut u64) = v205;
                      *((v36 as i64 + 0x12598) as *mut *mut *const ()) = v206;
                      *((v36 as i64 + 0x125a0) as *mut [u8; 16]) = v207._0_16_;
                      *((v36 as i64 + 0x125b0) as *mut *mut *const ()) = v203;
                      *((v36 as i64 + 0x125b8) as *mut *mut u64) = v204;
                      *((v36 as i64 + 0x125c0) as *mut u32) = v1;
                      *((v36 as i64 + 0x125c4) as *mut u32) = v2;
                      *((v36 as i64 + 0x125c8) as *mut i64) = v34;
                      *((v36 as i64 + 0x125d0) as *mut [u8; 16]) = *(&mut a5[3] as *mut [u8; 16]);
                      *((v36 as i64 + 0x125e0) as *mut u8) = 0;
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                      if v37 != core::ptr::null_mut__ {
                        *v37 = v36 as u64;
                        v37[1] = 0x1095470e0;
                        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtCsjRfj4QlNGuc_5tools13create_thread13CreatedThreadNtB3a_17CreateThreadErrorEEL_EEECs8hsSsqM5tuH_9delta_app(a0,v44 + 0x298,v37,0x1095470c0,0x109551930);
                        return;
                      }
                      /* kuna: unstructured goto to label_100c68edc */ panic!("kuna: unstructured goto to label_100c68edc");
                    }
                    /* kuna: unstructured goto to label_100c68ef4 */ panic!("kuna: unstructured goto to label_100c68ef4");
                  }
                  v22 = v49;
                  v16._0_8_ = v45;
                  v226._8_8_ = v205;
                  v226._0_8_ = v47 as u64;
                  v227 = v206;
                  v229 = SUB168(v207._0_16_,8);
                  v228 = SUB168(v207._0_16_,0);
                  v231 = v204;
                  v230 = v203;
                  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow10new_thread(&mut v14,a1,v16,v44);
                  memcpy(v16,&mut v14,0x1420);
                  memcpy(v28,a3,0x138);
                  v263 = v120;
                  v264 = v121;
                  v265._0_16_ = v122._0_16_;
                  v266._0_16_ = v123._0_16_;
                  v260 = v52 as u64;
                  v261 = v51;
                  v262 = v53;
                  v267 = v124;
                  v268 = 0xff;
                  __RNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtB6_11DeltaWindow18begin_agent_thread(&mut v29,a1,&mut v23,v16,a5);
                  if (v34 != -1 && (v41 = *((v34 + 8) as *mut i64), *((v34 + 8) as *mut i64) = v41 + 1, v41 < 0)) {
                    (*(SoftwareBreakpoint(1,0x100c68f64) as *mut *const ()))();
                    return;
                  }
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v30,v44,0x109551948);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8) as *mut u64;
                  if v37 != core::ptr::null_mut__ {
                    v37[8] = v132;
                    v37[9] = v133;
                    v37[10] = v134;
                    v37[0xb] = v135;
                    v37[0xc] = v136;
                    v37[0xd] = v137;
                    v37[0xe] = v138;
                    v37[0xf] = v139;
                    *v37 = v29;
                    v37[1] = v125;
                    v37[2] = v126;
                    v37[3] = v127;
                    v37[4] = v128;
                    v37[5] = v129;
                    v37[6] = v130;
                    v37[7] = v131;
                    v8._0_16_ = *(&mut a5[3] as *mut [u8; 16]);
                    *(&mut v37[0x1a] as *mut [u8; 16]) = v213._0_16_;
                    v37[0x1c] = v214;
                    v37[0x1d] = v215;
                    v37[0x1e] = v216;
                    v37[0x1f] = v217;
                    *(&mut v37[0x12] as *mut [u8; 16]) = v8._0_16_;
                    *(&mut v37[0x14] as *mut [u8; 16]) = v30._0_16_;
                    *(&mut v37[0x10] as *mut u32) = v1;
                    *((v37 as i64 + 0x84) as *mut u32) = v2;
                    v37[0x11] = v34;
                    v37[0x20] = v218;
                    *(&mut v37[0x16] as *mut [u8; 16]) = v211._0_16_;
                    *(&mut v37[0x18] as *mut [u8; 16]) = v212._0_16_;
                    *(&mut v37[0x61] as *mut u8) = 0;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                    if v38 != core::ptr::null_mut__ {
                      *v38 = v37 as i64;
                      v38[1] = 0x1095470a0;
                      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtCsjRfj4QlNGuc_5tools13create_thread13CreatedThreadNtB3a_17CreateThreadErrorEEL_EEECs8hsSsqM5tuH_9delta_app(a0,v44 + 0x298,v38,0x1095470c0,0x109551948);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v13);
                      if v20._0_8_ == -1 {
                        return;
                      }
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles12AgentProfileECs8hsSsqM5tuH_9delta_app(v20);
                      return;
                    }
// label_100c68edc:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
                    /* kuna: unstructured goto to label_100c68ee8 */ panic!("kuna: unstructured goto to label_100c68ee8");
                  }
                }
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x310);
                v40 = v39;
                v42 = v43;
                /* kuna: unstructured goto to label_100c68f10 */ panic!("kuna: unstructured goto to label_100c68f10");
              }
              if *((a3 as i64 + 0xb0) as *mut i64) != -2 { // branch-flip
                __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(v18,&mut v21);
                __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models22resolve_model_selector(&mut v14,v50,a3 as i64 + 200,v18,v44);
                v16._0_8_ = 0x8000000000000008;
                if v14 != core::ptr::null_mut__ {
                  v13._8_8_ = v140 as u64;
                  v13._0_8_ = v14 as u64;
                  v92._8_8_ = v142;
                  v92._0_8_ = v141 as u64;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadErrorECs8hsSsqM5tuH_9delta_app(v16);
                  v12._0_16_ = v13._0_16_;
                  v278._0_16_ = v92._0_16_;
                  if 0x19 <= v18[0] {
                    v34 = *(v27 as *mut i64);
                    *(v27 as *mut i64) = v34 + -1;
                    LORelease();
                    if v34 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v27);
                    }
                  }
                  __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry5model(v16,v50,v12,v44);
                  v49 = v27;
                  v18._0_8_ = 0x8000000000000008;
                  v9 = v16._0_8_;
                  if v16._0_8_ == 2 {
                    v46 = v283;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread16LanguageModelKeyECs8hsSsqM5tuH_9delta_app(v12);
                    v45 = (0x8000000000000008 as *mut u128) as [u8; 8];
                    /* kuna: unstructured goto to label_100c68eb0 */ panic!("kuna: unstructured goto to label_100c68eb0");
                  }
                  v48 = v22;
                  v10 = v226._0_8_;
                  v11 = v226._8_8_;
                  v279 = v227;
                  v280 = v228;
                  v281 = v229;
                  v282 = v230;
                  v111 = v253;
                  v112 = v254;
                  v113 = v255;
                  v114 = v256;
                  v115 = v257;
                  v116 = v258;
                  v117 = v259;
                  v103 = v245;
                  v104 = v246;
                  v105 = v247;
                  v106 = v248;
                  v107 = v249;
                  v108 = v250;
                  v109 = v251;
                  v110 = v252;
                  v95 = v237;
                  v96 = v238;
                  v97 = v239;
                  v98 = v240;
                  v99 = v241;
                  v100 = v242;
                  v101 = v243;
                  v102 = v244;
                  v13._8_8_ = v232;
                  v13._0_8_ = v231 as u64;
                  v92._8_8_ = v234;
                  v92._0_8_ = v233 as u64;
                  v93._0_16_ = v235._0_16_;
                  v94._0_16_ = v236._0_16_;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadErrorECs8hsSsqM5tuH_9delta_app(v18);
                  v140 = v48;
                  v141 = v10 as *mut u64;
                  v143 = v279;
                  v144 = v280;
                  v145 = v281;
                  v146 = v282;
                  v142 = v11;
                  v14 = v9 as *mut u128;
                  v169 = v111;
                  v170 = v112;
                  v171 = v113;
                  v172 = v114;
                  v173 = v115;
                  v174 = v116;
                  v175 = v117;
                  v161 = v103;
                  v162 = v104;
                  v163 = v105;
                  v164 = v106;
                  v165 = v107;
                  v166 = v108;
                  v167 = v109;
                  v168 = v110;
                  v153 = v95;
                  v154 = v96;
                  v155 = v97;
                  v156 = v98;
                  v157 = v99;
                  v158 = v100;
                  v159 = v101;
                  v160 = v102;
                  v147 = v13._0_8_;
                  v148 = v13._8_8_;
                  v149 = v92._0_8_;
                  v150 = v92._8_8_;
                  v151._0_16_ = v93._0_16_;
                  v152._0_16_ = v94._0_16_;
                  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel20upstream_provider_id(v16,&mut v14);
                  __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector23model_thinking_settings(&mut v31,v46,v12,v16);
                  if 0x19 <= v16[0] {
                    v34 = *(v22 as *mut i64);
                    *(v22 as *mut i64) = v34 + -1;
                    LORelease();
                    if v34 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v22);
                    }
                  }
                  if *((a3 as i64 + 0xb0) as *mut i64) == -1 {
// label_100c68d40:
                    v48 = v12 as *mut *const ();
                    v16._0_16_ = v12._0_16_;
                    v226._0_16_ = v278._0_16_;
                    v46 = v17 as *mut u64;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsd3o7nXBhynO_6thread16LanguageModelKeyEECs8hsSsqM5tuH_9delta_app(&mut v21);
                    v219 = SUB168(v16._0_16_,8);
                    v21 = SUB168(v16._0_16_,0);
                    v220 = SUB168(v226._0_16_,8);
                    v32 = SUB168(v226._0_16_,0);
                    if 1 <= (v17._0_8_ as i64) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._8_8_,v17._0_8_,1);
                    }
                    v17._8_8_ = v284 as u64;
                    v17._0_8_ = v31 as u64;
                    v7[8] = v286;
                    v7._0_8_ = v285 as u64;
                    v7._9_7_ = v287;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECs8hsSsqM5tuH_9delta_app(&mut v14);
                    /* kuna: unstructured goto to label_100c6821c */ panic!("kuna: unstructured goto to label_100c6821c");
                  }
                  v36 = *((a3 as i64 + 0xb8) as *mut *mut ());
                  v46 = *((a3 as i64 + 0xc0) as *mut *mut u64);
                  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel23supported_effort_levels(v16,&mut v14);
                  v48 = v22;
                  v13._8_8_ = &mut v22[v226._0_8_ * 0x38] as u64;
                  v13._0_8_ = v22 as u64;
                  v35 = __RINvXs2J_NtNtCs8Mbv00yxnRz_4core5slice4iterINtB7_4IterNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelENtNtNtNtBb_4iter6traits8iterator8Iterator3anyNCNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtB2K_11DeltaWindow27agent_thread_model_settingss_0EB2K_(v13,v36,v46);
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v16);
                  if v16._0_8_ != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v16._0_8_ as i64 * 0x38,8);
                  }
                  if v35 & 1 != 0 {
                    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(v16,v46,0,1,1);
                    v48 = v22;
                    v54 = v22;
                    if v16._0_4_ & 1 == 0 {
                      if v46 != core::ptr::null_mut__ {
                        memcpy(v226._0_8_ as *mut (),v36,v46 as u64);
                      }
                      if 1 <= (v31 as i64) {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v284,v31,1);
                      }
                      v31 = v48;
                      v284 = v226._0_8_ as *mut ();
                      v286 = 1;
                      v285 = v46;
                      /* kuna: unstructured goto to label_100c68d40 */ panic!("kuna: unstructured goto to label_100c68d40");
                    }
                    /* kuna: unstructured goto to label_100c68f24 */ panic!("kuna: unstructured goto to label_100c68f24");
                  }
                  v16._0_16_ = v12._0_16_;
                  v226._0_16_ = v278._0_16_;
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(v13,v46,0,1,1);
                  v45 = v13._8_8_ as [u8; 8];
                  if v13._0_4_ & 1 == 0 {
                    if v46 != core::ptr::null_mut__ {
                      memcpy(v92._0_8_ as *mut (),v36,v46 as u64);
                    }
                    v80._0_16_ = v16._0_16_;
                    v288._0_16_ = v226._0_16_;
                    if 1 <= (v31 as i64) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v284,v31,1);
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECs8hsSsqM5tuH_9delta_app(&mut v14);
                    v49 = v92._0_8_ as *mut *const ();
                    /* kuna: unstructured goto to label_100c68eb0 */ panic!("kuna: unstructured goto to label_100c68eb0");
                  }
                  /* kuna: unstructured goto to label_100c68f30 */ panic!("kuna: unstructured goto to label_100c68f30");
                }
                if 0x19 <= v18[0] {
                  v34 = *(v27 as *mut i64);
                  *(v27 as *mut i64) = v34 + -1;
                  LORelease();
                  if v34 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v27);
                  }
                }
              }
              else {
// label_100c6821c:
                if v21 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_100c68da4 */ panic!("kuna: unstructured goto to label_100c68da4");
                }
                v46 = v16 as *mut u64;
                v16._0_8_ = 0x8000000000000007;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread17CreateThreadErrorECs8hsSsqM5tuH_9delta_app(v16);
                __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13resolve_model(v16,v50,&mut v21,v44);
                v50 = v48;
                if (v16._0_8_ as u64) <= 1 {
                  memcpy(&mut v14,v16,0x178);
                  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel4name(v16,&mut v14);
                  __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(v13,v16);
                  if 0x19 <= v16[0] {
                    v34 = *(v22 as *mut i64);
                    *(v22 as *mut i64) = v34 + -1;
                    LORelease();
                    if v34 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v22);
                    }
                  }
                  v45 = v17._0_8_ as [u8; 8];
                  v49 = v17._8_8_ as *mut *const ();
                  v47 = v7._0_8_ as *mut u64;
                  v288._8_8_ = v32 as u64;
                  v288._0_8_ = v219;
                  v80._8_8_ = v21 as u64;
                  v80._0_8_ = v7._8_8_;
                  v79._8_8_ = v221 as u64;
                  v79._0_8_ = v220;
                  v52 = v13._0_8_ as [u8; 8];
                  v51 = v13._8_8_ as *mut *const ();
                  v53 = v92._0_8_;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common14model_registry21ResolvedLanguageModelECs8hsSsqM5tuH_9delta_app(&mut v14);
                  if v52 == 0xffffffffffffffff {
                    /* kuna: unstructured goto to label_100c68054 */ panic!("kuna: unstructured goto to label_100c68054");
                  }
                  /* kuna: unstructured goto to label_100c6844c */ panic!("kuna: unstructured goto to label_100c6844c");
                }
              }
              v45 = (0x8000000000000008 as *mut u128) as [u8; 8];
              v49 = v50;
              /* kuna: unstructured goto to label_100c68eb0 */ panic!("kuna: unstructured goto to label_100c68eb0");
            }
          }
// label_100c68f3c:
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x33,0x1095468c0);
          (*(SoftwareBreakpoint(1,0x100c68f64) as *mut *const ()))();
          return;
        }
// label_100c68da4:
        v45 = 0x8000000000000007;
        v49 = v22;
// label_100c68eb0:
        if v21 != core::ptr::null_mut__ {
          v34 = *v21;
          *v21 = v34 + -1;
          LORelease();
          if v34 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v21);
          }
          v34 = *v32;
          *v32 = v34 + -1;
          LORelease();
          if v34 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v32);
          }
        }
        v47 = v46;
        if ((v17._0_8_ as u64) <= 0xfffffffffffffffd && (v17._0_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._8_8_,v17._0_8_,1);
        }
      }
    }
  }
// label_100c68054:
  v143 = SUB168(v80._0_16_,8);
  v142 = SUB168(v80._0_16_,0);
  v145 = SUB168(v288._0_16_,8);
  v144 = v288._0_16_ as *mut u64;
  v22 = __RNvXs5_NtCsjRfj4QlNGuc_5tools13create_threadNtB5_17CreateThreadErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v16._0_8_ = &mut v14 as [u8; 8];
  v14 = v45 as *mut u128;
  v140 = v49;
  v141 = v47;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v19,0x10780a08c,v16);
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v16,v19,0x109551960);
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a1,v16,0,a5);
  v3._8_8_ = v142;
  v3._0_8_ = v141 as u64;
  *(&mut (*a0)[8] as *mut *mut u128) = v14;
  *(a0[1] as *mut *mut *const ()) = v140;
  *(&mut a0[1][8] as *mut [u8; 16]) = v3._0_16_;
  v4._8_8_ = v144 as u64;
  v4._0_8_ = v143 as u64;
  *(&mut a0[2][8] as *mut [u8; 16]) = v4._0_16_;
  *(&mut a0[3][8] as *mut u64) = v145;
  *(*a0 as *mut u64) = 0xfffffffffffffffe;
  if v20._0_8_ != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles12AgentProfileECs8hsSsqM5tuH_9delta_app(v20);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsjRfj4QlNGuc_5tools13create_thread19CreateThreadRequestECs8hsSsqM5tuH_9delta_app(a3);
  return;
}