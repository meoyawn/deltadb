// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100ab874c; symbol: __RNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5_15McpSettingsPage17render_mcp_server

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5_15McpSettingsPage17render_mcp_server(mut a0: u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: *mut *mut *mut *mut *mut *mut u64; // stack - 0x18c0 | stack - 0x26d8 | stack - 0x5a68 | stack - 0xe40 | x20 | x25 | x8
  let mut v2: i32; // stack - 0x1390 | stack - 0x2f40 | w8
  let mut v3: u64; // tmp
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x1380 | stack - 0x2f30 | stack - 0x2f34 | stack - 0x2f38 | stack - 0x929
  let mut v5: [u8; 16]; // q1
  let mut v6: [u8; 16]; // q0 | stack - 0x1dd8 | stack - 0x1de0
  let mut v7: [u8; 16]; // q0 | stack - 0x18a1 | stack - 0x18a8 | stack - 0x18ac | stack - 0x18b0 | stack - 0xb0
  let mut v8: [u8; 16]; // q1 | stack - 0x18a1 | stack - 0x18a8 | stack - 0x18ac | stack - 0x18b0
  let mut v9: [u8; 16]; // tmp
  let mut v10: *mut *mut *mut *mut *mut *mut u64; // q0 | ram 0x106fe71f8 | stack - 0x5a78
  let mut v11: i64; // stack - 0x5a00 | x24
  let mut v12: u64; // stack - 0x929 | stack - 0x930
  let mut v13: [u8; 16]; // d0 | stack - 0x58c7 | stack - 0x58cf | stack - 0x58d0 | stack - 0x928
  let mut v14: *mut *mut *mut *mut *mut u64; // d0 | stack - 0x5a48
  let mut v15: i64; // d0 | stack - 0x5a30 | x28
  let mut v16: i64; // d0 | stack - 0x5a18 | stack - 0xe48 | x26
  let mut v17: i64; // d0 | stack - 0x5a00 | x24
  let mut v18: [*mut *mut *mut *mut *mut *mut u64; 2]; // d0 | q0 | stack - 0x18c0 | stack - 0x26d0 | stack - 0x26d8 | stack - 0x5a68 | stack - 0xe40 | x1 | x19 | x20 | x25 | x8
  let mut v19: u64; // stack - 0x2f3c | stack - 0x2f40 | w8
  let mut v20: [u8; 24]; // stack - 0x58a8
  let mut v21: i64; // stack - 0x57b8 | x1
  let mut v22: *mut i64; // q0 | stack - 0x5888 | x8
  let mut v23: [u8; 1344]; // stack - 0x57a0
  let mut v24: [u8; 24]; // stack - 0x5200
  let mut v25: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x868 | x8
  let mut v26: [u64; 96]; // stack - 0x838 | x10 | x12
  let mut v27: [u64; 5]; // stack - 0x860 | x10
  let mut v28: u64; // stack - 0x1e0c | stack - 0x1e10 | w8
  let mut v29: i64; // d0 | stack - 0x1e09 | stack - 0x5a30 | stack - 0xe60 | x8
  let mut v30: [u8; 89]; // stack - 0x128
  let mut v31: i32; // stack - 0x1390 | w8
  let mut v32: *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x1dc8
  let mut v33: i32; // stack - 0x18c0 | stack - 0x1e10 | w8
  let mut v34: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2610 | x8
  let mut v35: [u64; 96]; // stack - 0x25e0 | x10
  let mut v36: [u64; 5]; // stack - 0x2608 | x10
  let mut v37: [u8; 368]; // stack - 0x51e0
  let mut v38: [u8; 48]; // stack - 0x49d8
  let mut v39: [[u8; 7]; 3]; // stack - 0x918
  let mut v40: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d48 | x8
  let mut v41: [u64; 122]; // stack - 0x1d18 | x10
  let mut v42: [u64; 5]; // stack - 0x1d40 | x10
  let mut v43: [u8; 280]; // stack - 0x59e8
  let mut v44: [u8; 1016]; // stack - 0x4448
  let mut v45: [u8; 104]; // stack - 0x3f80
  let mut v46: [u8; 1224]; // stack - 0x4978
  let mut v47: u64; // stack - 0x3f00
  let mut v48: [u64; 14]; // q0 | stack - 0x390
  let mut v49: [u8; 104]; // stack - 0x2210
  let mut v50: [u8; 16]; // q0 | stack - 0x3ee8
  let mut v51: [u8; 1016]; // stack - 0x39a0
  let mut v52: [u8; 1016]; // stack - 0x3470
  let mut v53: i64; // d0 | stack - 0x1e70
  let mut v54: *mut i64; // q0 | stack - 0x1e0 | stack - 0x1e68 | x8
  let mut v55: *mut i64; // d1 | stack - 0x1d8 | stack - 0x1e60 | x8
  let mut v56: [u8; 104]; // stack - 0x1948
  let mut v57: [u8; 104]; // stack - 0x34d8
  let mut v58: [i32; 332]; // stack - 0x3ed0
  let mut v59: i32; // stack - 0x18c0 | stack - 0xc0 | w8
  let mut v60: [u8; 104]; // stack - 0x468
  let mut v61: i64; // d0 | stack - 0x18b9 | stack - 0xa0
  let mut v62: [u8; 24]; // q0 | stack - 0x18b0 | stack - 0x18c0 | stack - 0x18c8 | stack - 0x18d8 | x8
  let mut v63: [u8; 104]; // stack - 0x998
  let mut v64: [u8; 7]; // stack - 0x18a8 | stack - 0x1df8
  let mut v65: [u8; 104]; // stack - 0xec8
  let mut v66: [u8; 24]; // stack - 0x3f18
  let mut v67: [u8; 104]; // stack - 0x44b0
  let mut v68: bool; // tmpzr | zr
  let mut v69: i64; // d0 | stack - 0x1388 | stack - 0x3078 | stack - 0x5a30 | stack - 0xa0 | stack - 0xe58 | tmp_ldxn | x0 | x10 | x19 | x24 | x28 | x8
  let mut v70: *mut *mut *mut *mut *mut u64; // tmp_ldxn | x8
  let mut v71: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2610 | stack - 0x868 | x0 | x21 | x24 | x25 | x8
  let mut v72: *mut u32; // x0
  let mut v73: *mut i64; // stack - 0x5a58 | stack - 0xe48 | x0 | x2 | x28
  let mut v74: u8; // w23 | w8
  let mut v75: u32; // w0 | w8 | w9
  let mut v76: i64; // d0 | stack - 0x1390 | stack - 0x5a28 | stack - 0xe60 | tmp_ldxn | x10 | x19 | x24 | x8
  let mut v77: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d48 | x8
  let mut v78: u64; // x9
  let mut v79: *mut u64; // stack - 0x2908 | stack - 0x2f8 | stack - 0x4ba8 | x19 | x9
  let mut v80: *mut u64; // stack - 0x2908 | stack - 0x2f8 | stack - 0x4ba8 | x19 | x9
  let mut v81: u64; // stack - 0x1d18 | stack - 0x25e0 | stack - 0x860 | x10 | x12
  let mut v82: u64; // stack - 0x1d40 | stack - 0x2608 | x10 | x11
  let mut v83: i64; // stack - 0x5a18 | tmp_ldxn | x13 | x26 | x8
  let mut v84: u64; // d2 | d8 | ram 0x106fee0c0 | x1 | x19 | x24 | x8 | x9
  let mut v85: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x300 | x20
  let mut v86: *mut [u8; 16]; // stack - 0x98 | x21
  let mut v87: *mut i32; // x23
  let mut v88: *mut i32; // x23 | x26
  let mut v89: u64; // d0 | d2 | stack - 0x138c | stack - 0x2f3c | stack - 0x4c48 | stack - 0x59f8 | x19 | x24 | x25
  let mut v90: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2910 | stack - 0x300 | stack - 0x4bb0 | x24
  let mut v91: *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x26d0 | x24
  let mut v92: *mut i32; // x0 | x23 | x26
  let mut v93: *mut [u8; 16]; // x27
  let mut v94: *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x26d8
  let mut v95: *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | ram 0x106fe71f0 | stack - 0x5a10 | stack - 0x5a80 | x27
  let mut v96: *mut *mut *mut *mut *mut *mut u64; // q0
  let mut v97: u64; // q0 | stack - 0x1384 | x25
  let mut v98: u8; // h2
  let mut v99: u8; // s2
  let mut v100: u8; // s2
  let mut v101: u8; // d2
  let mut v102: u8; // d2
  let mut v103: u8; // d2
  let mut v104: u8; // d2
  let mut v105: u64; // stack - 0x5a88 | x11
  let mut v106: *mut *mut *mut *mut *mut *mut u64; // d0 | ram 0x106fe71f0 | stack - 0x5a80
  let mut v107: i64; // q0 | stack - 0x5a40
  let mut v108: u64; // stack - 0x5a38 | stack - 0xe50 | x8
  let mut v109: i64; // q0 | stack - 0x5a28 | x19
  let mut v110: u64; // stack - 0x5a20 | stack - 0xe50 | x8
  let mut v111: *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x5a10 | x27
  let mut v112: *mut (); // stack - 0x5a08 | x9
  let mut v113: u64; // q0 | stack - 0x59f8 | x25
  let mut v114: *mut *mut *mut *mut *mut *mut u64; // stack - 0x59f0 | x8
  let mut v115: u8; // stack - 0x58c0 | stack - 0x921
  let mut v116: [u8; 7]; // stack - 0x58bf | stack - 0x920
  let mut v117: u64; // q0 | stack - 0x58b8
  let mut v118: u64; // d0 | stack - 0x5890 | w8
  let mut v119: u64; // stack - 0x5880 | x8
  let mut v120: u64; // stack - 0x5878
  let mut v121: u64; // stack - 0x5860
  let mut v122: [u8; 16]; // q0 | stack - 0x57e8 | stack - 0x57f8 | stack - 0x5808 | stack - 0x5838 | stack - 0x5848
  let mut v123: [u8; 16]; // q0 | stack - 0x57e8 | stack - 0x57f8 | stack - 0x5808 | stack - 0x5838 | stack - 0x5848
  let mut v124: u64; // stack - 0x5828
  let mut v125: [u8; 16]; // q0 | stack - 0x57e8 | stack - 0x57f8 | stack - 0x5808 | stack - 0x5838 | stack - 0x5848
  let mut v126: [u8; 16]; // q0 | stack - 0x57e8 | stack - 0x57f8 | stack - 0x5808 | stack - 0x5838 | stack - 0x5848
  let mut v127: [u8; 16]; // q0 | stack - 0x57e8 | stack - 0x57f8 | stack - 0x5808 | stack - 0x5838 | stack - 0x5848
  let mut v128: u64; // stack - 0x57d8
  let mut v129: u32; // stack - 0x57d0
  let mut v130: u8; // stack - 0x57bc
  let mut v131: u64; // stack - 0x57b0 | x19
  let mut v132: u64; // stack - 0x57a8
  let mut v133: u32; // stack - 0x5260
  let mut v134: u32; // stack - 0x5220 | w8 | w9
  let mut v135: u8; // stack - 0x51e8
  let mut v136: u64; // stack - 0x5070
  let mut v137: u64; // stack - 0x4cb0
  let mut v138: u64; // stack - 0x4ca0
  let mut v139: u64; // stack - 0x4c98
  let mut v140: u64; // stack - 0x4c90
  let mut v141: u32; // stack - 0x4c88
  let mut v142: u32; // stack - 0x4c80
  let mut v143: u8; // stack - 0x4c60
  let mut v144: u8; // stack - 0x4c58
  let mut v145: u64; // d0 | stack - 0x4c57
  let mut v146: [u8; 7]; // stack - 0x4c4f
  let mut v147: u8; // stack - 0x4c48
  let mut v148: [u8; 7]; // stack - 0x4c47
  let mut v149: u64; // q0 | stack - 0x4c40
  let mut v150: u8; // stack - 0x4c30
  let mut v151: u8; // stack - 0x4c18
  let mut v152: u8; // stack - 0x4c00
  let mut v153: u8; // stack - 0x4be8
  let mut v154: u64; // stack - 0x4bd0
  let mut v155: u64; // stack - 0x4bc0
  let mut v156: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4bb0 | x0 | x24 | x25
  let mut v157: *mut u64; // stack - 0x4ba8 | x19
  let mut v158: u64; // stack - 0x4ba0
  let mut v159: u64; // stack - 0x4b60
  let mut v160: u32; // stack - 0x4b58
  let mut v161: u32; // stack - 0x4b44
  let mut v162: u32; // stack - 0x4b30
  let mut v163: u8; // stack - 0x4b2c
  let mut v164: u8; // stack - 0x4b18
  let mut v165: u64; // d8 | ram 0x106fee0c0 | stack - 0x4b04
  let mut v166: u64; // stack - 0x4af8
  let mut v167: u64; // stack - 0x4a98
  let mut v168: u32; // stack - 0x4a38
  let mut v169: u32; // stack - 0x4a30
  let mut v170: u32; // stack - 0x49e0
  let mut v171: u32; // stack - 0x49a8
  let mut v172: u32; // stack - 0x4994
  let mut v173: u16; // stack - 0x497f
  let mut v174: i64; // stack - 0x4050 | x8
  let mut v175: *mut u32; // stack - 0x3ef8 | x0
  let mut v176: u64; // stack - 0x3ef0
  let mut v177: u64; // stack - 0x3ed8 | stack - 0x920 | x8
  let mut v178: i64; // stack - 0x35a8 | x8
  let mut v179: i64; // stack - 0x3078 | x19
  let mut v180: u32; // stack - 0x2f38
  let mut v181: u32; // stack - 0x2f34
  let mut v182: u32; // stack - 0x2f30
  let mut v183: u32; // stack - 0x2f2c
  let mut v184: u64; // stack - 0x2f28
  let mut v185: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2910 | x0 | x24 | x25
  let mut v186: *mut u64; // stack - 0x2908 | x19
  let mut v187: [u8; 16]; // q1 | stack - 0x26c8 | x10 | x8
  let mut v188: i64; // stack - 0x22e0 | x8
  let mut v189: *mut *mut *mut *mut *mut *mut u64; // d0 | ram 0x106fe71f0 | stack - 0x21a8 | stack - 0x5a80
  let mut v190: *mut *mut *mut *mut *mut *mut u64; // q0 | ram 0x106fe71f8 | stack - 0x21a0 | stack - 0x5a78
  let mut v191: u8; // stack - 0x2024
  let mut v192: u8; // stack - 0x1ffc
  let mut v193: u32; // stack - 0x1ea0
  let mut v194: *mut i64; // q0 | stack - 0x1e68
  let mut v195: *mut i64; // d1 | stack - 0x1e60
  let mut v196: u64; // q1 | stack - 0x1e58
  let mut v197: u32; // stack - 0x1e50
  let mut v198: u32; // stack - 0x1e4c
  let mut v199: u64; // q0 | stack - 0x1e48
  let mut v200: u64; // d1 | stack - 0x1e40
  let mut v201: u64; // q1 | stack - 0x1e38
  let mut v202: u64; // d0 | stack - 0x1e30
  let mut v203: u32; // stack - 0x1e28
  let mut v204: u32; // stack - 0x1e24
  let mut v205: u64; // d1 | stack - 0x1e20
  let mut v206: u64; // q1 | stack - 0x1e18
  let mut v207: u32; // stack - 0x1e08
  let mut v208: u32; // stack - 0x1e01 | stack - 0x1e04 | stack - 0x398
  let mut v209: u32; // stack - 0x18b0 | stack - 0x1e00
  let mut v210: u32; // stack - 0x18ac | stack - 0x1df9 | stack - 0x1dfc
  let mut v211: [u8; 7]; // stack - 0x1df8
  let mut v212: u8; // stack - 0x1df1
  let mut v213: *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x1df0 | stack - 0xe40
  let mut v214: *mut (); // q0 | stack - 0x1de8 | stack - 0xe38
  let mut v215: i64; // d1 | stack - 0x1de0 | stack - 0xe30
  let mut v216: u64; // q1 | stack - 0x1dd8 | stack - 0xe28
  let mut v217: *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x1dd0 | stack - 0xe20 | x8
  let mut v218: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x1dc0
  let mut v219: *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x1db8
  let mut v220: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1db0 | x8
  let mut v221: *mut i64; // stack - 0x18e0 | x1 | x22
  let mut v222: u32; // stack - 0x18bc | stack - 0x1e0c
  let mut v223: u32; // stack - 0x18b8 | stack - 0x1e08
  let mut v224: u32; // stack - 0x18b1 | stack - 0x18b4 | stack - 0x1e04 | stack - 0x398
  let mut v225: u32; // stack - 0x18b0 | stack - 0x1e00 | stack - 0xb0
  let mut v226: u32; // stack - 0x18a9 | stack - 0x18ac | stack - 0x1dfc
  let mut v227: u8; // stack - 0x18a1 | stack - 0x1df1
  let mut v228: [u8; 16]; // q0 | stack - 0x18a0
  let mut v229: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1890 | x8
  let mut v230: u32; // stack - 0x138c
  let mut v231: u32; // stack - 0x1388
  let mut v232: u32; // stack - 0x1384
  let mut v233: u32; // stack - 0x1380
  let mut v234: u32; // stack - 0x137c
  let mut v235: u64; // stack - 0x1378
  let mut v236: i64; // d0 | q0 | stack - 0x1e01 | stack - 0x398 | stack - 0x5a28 | stack - 0xe58 | x24 | x9
  let mut v237: [u8; 16]; // d0 | q0 | q1 | stack - 0x1e00 | stack - 0x5a18 | stack - 0x5a20 | stack - 0x5a38 | stack - 0xe48 | stack - 0xe50 | x8
  let mut v238: *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x18c0 | stack - 0x26d8 | stack - 0x5a10 | stack - 0x5a68 | stack - 0xe40 | x20 | x25 | x8
  let mut v239: *mut (); // q0 | stack - 0x5a08 | stack - 0x5a50 | stack - 0xe38 | x0 | x8 | x9
  let mut v240: i64; // d0 | d1 | stack - 0x5a00 | stack - 0xe30
  let mut v241: u64; // q0 | q1 | stack - 0x59f8 | stack - 0xe28
  let mut v242: *mut *mut *mut *mut *mut *mut u64; // stack - 0x59f0 | stack - 0xe20 | x8
  let mut v243: i64; // stack - 0xa68 | x8
  let mut v244: [u8; 7]; // stack - 0x928
  let mut v245: u8; // stack - 0x921
  let mut v246: [u8; 7]; // stack - 0x920
  let mut v247: u8; // stack - 0x919
  let mut v248: *mut *mut *mut *mut *mut *mut u64; // stack - 0x900 | x8
  let mut v249: i64; // stack - 0x538 | x8
  let mut v250: u64; // stack - 0x400
  let mut v251: u64; // stack - 0x3f0
  let mut v252: u64; // stack - 0x3e8
  let mut v253: u64; // stack - 0x3e0
  let mut v254: u64; // d0 | stack - 0x3a7
  let mut v255: [u8; 7]; // stack - 0x39f
  let mut v256: u8; // stack - 0x18b1 | stack - 0x1e01 | stack - 0x398
  let mut v257: [u8; 7]; // stack - 0x397
  let mut v258: u64; // stack - 0x320
  let mut v259: u64; // stack - 0x310
  let mut v260: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x300 | x0 | x20 | x21 | x24 | x25
  let mut v261: *mut u64; // stack - 0x2f8 | x19
  let mut v262: u64; // stack - 0x2f0
  let mut v263: u64; // stack - 0x2b0
  let mut v264: u64; // d0 | d8 | ram 0x106fee0c0 | stack - 0x254
  let mut v265: u64; // stack - 0x248
  let mut v266: i64; // d0 | stack - 0x1e70 | stack - 0x1e8 | x8
  let mut v267: u64; // q1 | stack - 0x1d0 | stack - 0x1e58
  let mut v268: u64; // d0 | stack - 0x1c8
  let mut v269: u64; // q0 | stack - 0x1c0 | stack - 0x1e48
  let mut v270: u64; // d1 | stack - 0x1b8 | stack - 0x1e40
  let mut v271: u64; // q1 | stack - 0x1b0 | stack - 0x1e38
  let mut v272: u64; // d0 | stack - 0x1a8 | stack - 0x1e30
  let mut v273: u64; // q0 | stack - 0x1a0
  let mut v274: u64; // d1 | stack - 0x198 | stack - 0x1e20
  let mut v275: u64; // q1 | stack - 0x190 | stack - 0x1e18
  let mut v276: u16; // stack - 0xcf
  let mut v277: u32; // stack - 0x18bc | stack - 0xbc
  let mut v278: u32; // stack - 0x18b8 | stack - 0xb8
  let mut v279: u32; // stack - 0x18b4 | stack - 0xb4
  let mut v280: u32; // stack - 0x18b0 | stack - 0xb0
  let mut v281: [u8; 12]; // stack - 0xac
  let mut v282: *mut [u8; 16]; // d0 | q0 | stack - 0x18b1 | stack - 0x398 | stack - 0x98 | x21
  let mut v283: [u8; 16]; // q1 | stack - 0x90
  
  v136 = 0;
  v86 = &mut v12 as *mut [u8; 16];
  v85 = v13 as *mut *mut *mut *mut *mut *mut *mut u64;
  v1 = &mut a2[8] as *mut *mut *mut *mut *mut *mut u64;
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut a2[8]);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,&mut a2[8]);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,&mut a2[0xb]);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,&mut a2[0xe]);
  v18[1] = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v18[0] = &mut v14;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x109361b87,v18);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v19,CONCAT17(v245,v244),CONCAT17(v247,v246));
  if CONCAT17(v12._7_1_,v12._0_7_) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v245,v244),CONCAT17(v12._7_1_,v12._0_7_),1);
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,&mut a2[0xe]);
  v95 = v18[1] as *mut *mut *mut *mut *mut *mut u64;
  v4._8_4_ = v180;
  v4._0_8_ = CONCAT44(v19._4_4_,v19 as i32);
  v4._12_4_ = v181;
  v246 = SUB167(v4._0_16_,9);
  v245 = v180 as u8;
  v244 = SUB87(CONCAT44(v19._4_4_,v19 as i32) >> 8,0);
  v12._7_1_ = (v19 as i32) as u8;
  v39[0] = (CONCAT44(v183,v182) >> 8) as [u8; 7];
  v247 = v182 as u8;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v20,v18[1],v187._0_8_);
  if v18[0] != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v18[0],1);
  }
  v13[0] = 2;
  v13._1_8_ = CONCAT17(v12._7_1_,v12._0_7_);
  v13._9_7_ = v244;
  v117 = CONCAT71(v39[0],v247);
  v116 = v246;
  v115 = v245;
  v120 = 0;
  v121 = 0;
  v118 = CONCAT71(v118._1_7_,0xff);
  v129 = 0xe;
  v122._0_16_ = ZEXT816(0);
  v124 = 0;
  v128 = 0;
  v130 = 1;
  v92 = (*(&mut a2[0x11] as *mut u8) as u64) as *mut i32;
  v123._0_16_ = v122._0_16_;
  v125._0_16_ = v122._0_16_;
  v126._0_16_ = v122._0_16_;
  v127._0_16_ = v122._0_16_;
  if *(&mut a2[0x11] as *mut u8) != 1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut a2[0xb]);
  }
  else {
    v12._7_1_ = ((&mut a2[0xb] as u64) >> 0x38) as u8;
    v12._0_7_ = SUB87(&mut a2[0xb],0);
    v245 = 0;
    v244 = 0x100b19bc0;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v21,0x109361b95,&mut v12);
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,v131,v132);
  if v21 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,v21,1);
  }
  if (v118 as u8 != 0xff && (0x19 <= (v118 as u8))) {
    v69 = *v22;
    *v22 = v69 + -1;
    LORelease();
    if v69 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v22);
    }
  }
  v118 = CONCAT17(v12._7_1_,v12._0_7_);
  v22 = CONCAT17(v245,v244) as *mut i64;
  v119 = CONCAT17(v247,v246);
  memcpy(&mut v12,v13,0x118);
  v74 = *((a2 as i64 + 0x89) as *mut u8);
  v87 = (v74 as u64) as *mut i32;
  v84 = *((v87 as i64 * 8 + 0x107805c58) as *mut u64);
  v89 = *((v87 as i64 * 8 + 0x109545b30) as *mut u64);
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v23);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v24,v89,v84);
  v135 = 0;
  v133 = 2;
  v134 = 0x12;
  if v74 != 1 {
    v134 = 0x18;
  }
  v90 = &mut v25 as *mut *mut *mut *mut *mut *mut *mut u64;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v18,v23,0x109542e78);
  v71 = v25;
  if v26[0] <= 2 {
    v71 = v90;
  }
  v69 = 0xd0;
  v80 = v27;
  if v26[0] <= 2 {
    v69 = 0xf8;
    v26[0] = 2;
    v80 = v26;
  }
  v81 = *((&mut v12 as i64 + v69) as *mut u64);
  v79 = v27;
  v88 = v87;
  v73 = a3;
  if *((&mut v12 as i64 + v69) as *mut u64) == v26[0] {
    /* kuna: unstructured goto to label_100aba314 */ panic!("kuna: unstructured goto to label_100aba314");
  }
  loop {
    v105 = 0xc71ac4e68ddd59f2;
    v71 = &mut v71[v81 * 3];
    *v71 = v18[0];
    v71[1] = v18[1] as *mut *mut *mut *mut *mut *mut u64;
    v71[2] = v187._0_8_ as *mut *mut *mut *mut *mut *mut u64;
    *v80 = *v80 + 1;
    memcpy(&mut v19,&mut v12,0x118);
    v89 = v113;
    v11 = v17;
    v95 = v111;
    v83 = v16;
    v76 = v109;
    v69 = v15;
    v68 = v88 as i32 != 0;
    v84 = 0x107804670;
    if v68 {
      v84 = 0x107804677;
    }
    v97 = 7;
    if v68 {
      v97 = 0xb;
    }
    a3 = v73;
    if v92 as i32 != 1 {
      memcpy(&mut v28,&mut v19,0x118);
      if v69 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v69,1);
      }
      if v83 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v83,1);
      }
      v93 = &mut v29 as *mut [u8; 16];
      if v11 == 0 {
        /* kuna: unstructured goto to label_100ab9080 */ panic!("kuna: unstructured goto to label_100ab9080");
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v11,1);
      /* kuna: unstructured goto to label_100ab9080 */ panic!("kuna: unstructured goto to label_100ab9080");
    }
    v106 = (v88 as u64 & 0xffffffff) as *mut *mut *mut *mut *mut *mut u64;
    v88 = &mut v28 as *mut i32;
    memcpy(v18,&mut v19,0x118);
    v28._4_4_ = ((&mut v14 as u64) >> 0x20) as u32;
    v28._0_4_ = &mut v14 as i32;
    v208 = 1;
    v207 = 0xb19bc0;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x109361789,&mut v28);
    v89 = CONCAT17(v245,v244);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v29,v89,CONCAT17(v247,v246));
    if CONCAT17(v12._7_1_,v12._0_7_) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,CONCAT17(v12._7_1_,v12._0_7_),1);
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v12,0x109536c60);
    v208._0_3_ = ((v29 as u64) >> 0x28) as [u8; 3];
    v207 = ((v29 as u64) >> 8) as u32;
    v28._7_1_ = v29 as u8;
    v210._0_3_ = ((v236 as u64) >> 0x28) as [u8; 3];
    v209 = ((v236 as u64) >> 8) as u32;
    v208._3_1_ = v236 as u8;
    v211 = SUB167(v237._0_16_,1);
    v210._3_1_ = SUB161(v237._0_16_,0);
    *((v86[0x58] as i64 + 8) as *mut u8) = 2;
    v255 = CONCAT44(v208,v207) as [u8; 7];
    v257 = ((v236 as u64) >> 8) as [u8; 7];
    *((v86[0x6b] as i64 + 4) as *mut u8) = 5;
    *((v86[0x6c] as i64 + 8) as *mut u8) = 0xff;
    *((v86[0x68] as i64 + 8) as *mut u32) = 0;
    *((v86[0x69] as i64 + 0xc) as *mut u32) = 0;
    *((v86[0x55] as i64 + 8) as *mut u32) = 0xffffffff;
    *(v86[0x56] as *mut u32) = 0xffffffff;
    v250 = 0;
    *(v86[0x6b] as *mut u32) = 0x1010101;
    v86[0x5b][0] = 0xff;
    *((v86[0x5c] as i64 + 8) as *mut u8) = 0xff;
    v86[0x5e][0] = 0xff;
    *((v86[0x5f] as i64 + 8) as *mut u8) = 0xff;
    v258 = 0;
    v259 = 0;
    v264 = dat_106fee0c0;
    v260 = core::ptr::null_mut__;
    v262 = 0;
    v251 = 0;
    v252 = 8;
    v253 = 0;
    v263 = 0;
    v4._0_16_ = ZEXT816(0);
    v86[0x67] = v4._0_16_;
    v86[0x66] = v4._0_16_;
    v86[0x65] = v4._0_16_;
    v86[0x58][0] = 2;
    v254 = CONCAT44(v28._4_4_,v28 as i32);
    v256 = v208._3_1_;
    v48[0] = SUB168(v237._0_16_,0);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v30,v84,v97);
    *((v86[0x83] as i64 + 8) as *mut u32) = 0xffffffff;
    *(v86[0x80] as *mut u32) = 0xffffffff;
    v86[0x82][0] = 0xff;
    *((v86[0x84] as i64 + 0xc) as *mut u32) = 0xffffffff;
    v265 = 0xffffffffffffffff;
    v266 = -1;
    *(v86[0x7b] as *mut u32) = 0xffffffff;
    v86[0x86][0] = 1;
    *((v86[0x7a] as i64 + 8) as *mut u32) = 0;
    v276 = 0;
    *((v86[0x6b] as i64 + 4) as *mut u8) = 2;
    v86[0x6e][0] = 1;
    *(v86[0x53] as *mut *mut *mut *mut *mut *mut *mut u64) = dat_106fe71f0;
    *((v86[0x53] as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut u64) = dat_106fe71f8;
    v69 = *v73;
    v93 = &mut v29 as *mut [u8; 16];
    if *((v69 + 0x408) as *mut i64) != 0 {
      v76 = 0;
      v78 = *((v69 + 0x3f8) as *mut u64);
      v69 = *((v69 + 0x3f0) as *mut i64);
      v4._0_16_ = ZEXT816(0x6363636363636363);
      v90 = 0xc71ac4e68ddd59f2 as *mut *mut *mut *mut *mut *mut *mut u64;
      v82 = v78 & 0xc71ac4e68ddd59f2;
      v84 = *((v69 + v82) as *mut u64);
      v81 = CONCAT17(-(((v84 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v84 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v84 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
// label_100ab8d08:
      if v81 == 0 {
        if NEON_umaxv(CONCAT17(-(((v84 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v84 as u64) >> 8) as u8 == 0xff),-(v84 as u8 == 0xff)))))))),1) & 1 == 0 {
          v76 += 8;
          v82 = v82 + v76 & v78;
          v84 = *((v69 + v82) as *mut u64);
          v81 = CONCAT17(-(((v84 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v84 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v84 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v84 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v84 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v84 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v84 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v84 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_100ab8d08 */ panic!("kuna: unstructured goto to label_100ab8d08");
        }
        /* kuna: unstructured goto to label_100ab8e18 */ panic!("kuna: unstructured goto to label_100ab8e18");
      }
      v3 = (v81 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v81 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v83 = v69 + (v82 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v78) * -0x20;
      if *((v83 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v83 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
        v81 = v81 - 1 & v81;
        /* kuna: unstructured goto to label_100ab8d08 */ panic!("kuna: unstructured goto to label_100ab8d08");
      }
      v80 = *((v83 + -0x10) as *mut *mut u64);
      (**((*((v83 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v28,v80);
      if CONCAT44(v208,v207) != -0x38e53b197222a60e || CONCAT44(v28._4_4_,v28 as i32) != -0x2d620ed814110a65 {
        /* kuna: unstructured goto to label_100aba344 */ panic!("kuna: unstructured goto to label_100aba344");
      }
      if *((v80 as i64 + 0x1cd) as *mut u8) != 0x1 {
        v74 = 1;
        /* kuna: unstructured goto to label_100ab8e20 */ panic!("kuna: unstructured goto to label_100ab8e20");
      }
    }
// label_100ab8e18:
    v74 = *((a1 as i64 + 0xb0) as *mut u8);
// label_100ab8e20:
    *((v86[0x6d] as i64 + 0xc) as *mut u8) = v74 & 1;
    v29 = v15;
    v236 = v109;
    v238 = v111;
    v237._8_8_ = v16;
    v237._0_8_ = v110;
    v239 = v112;
    v240 = v17;
    v241 = v113;
    v242 = v114;
    v76 = v73[1];
    v69 = v73[2];
    if (v69 != -1 && (v83 = *((v69 + 8) as *mut i64), *((v69 + 8) as *mut i64) = v83 + 1, v83 < 0)) {
      (*(SoftwareBreakpoint(1,0x100aba390) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v4._0_16_ = *(&mut v73[3] as *mut [u8; 16]);
    v235 = SUB168(v4._0_16_,8);
    v234 = SUB164(v4._0_16_,4);
    v233 = SUB164(v4._0_16_,0);
    v230 = ((v76 as u64) >> 0x20) as u32;
    v31 = v76 as i32;
    v232 = ((v69 as u64) >> 0x20) as u32;
    v231 = v69 as u32;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v28,&mut v31);
    if v28 as i32 == 0 {
// label_100aba374:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0);
      (*(SoftwareBreakpoint(1,0x100aba390) as *mut *const ()))();
      return;
    }
    v223 = v207;
    v222 = v28._4_4_;
    v224 = v208;
    v227 = v212;
    v64 = v211;
    v226 = v210;
    v225 = v209;
    v33 = v28 as i32;
    if v69 != -1 {
      v76 = *((v69 + 8) as *mut i64);
      *((v69 + 8) as *mut i64) = v76 + -1;
      LORelease();
      if v76 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v32,&mut v33);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v33);
    v69 = CONCAT44(v224,v223);
    if v69 != -1 {
      v76 = *((v69 + 8) as *mut i64);
      *((v69 + 8) as *mut i64) = v76 + -1;
      LORelease();
      if v76 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      }
    }
    v80 = v261;
    v90 = v260;
    v213 = v238;
    v214 = v239;
    v215 = v240;
    v216 = v241;
    v217 = v242;
    v208 = ((v236 as u64) >> 0x20) as u32;
    v207 = v236 as u32;
    v28._4_4_ = ((v29 as u64) >> 0x20) as u32;
    v28._0_4_ = v29 as i32;
    v212 = SUB161(v237._0_16_,0xf);
    v211 = SUB167(v237._0_16_,8);
    v210 = SUB164(v237._0_16_,4);
    v209 = SUB164(v237._0_16_,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v71 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100aba350 */ panic!("kuna: unstructured goto to label_100aba350");
    }
    v71[8] = v217;
    v71[9] = v32;
    v71[10] = v218;
    v71[0xb] = v219;
    v71[0xc] = v220;
    *v71 = CONCAT44(v28._4_4_,v28 as i32) as *mut *mut *mut *mut *mut *mut u64;
    v71[1] = CONCAT44(v208,v207) as *mut *mut *mut *mut *mut *mut u64;
    v71[2] = CONCAT44(v210,v209) as *mut *mut *mut *mut *mut *mut u64;
    v71[3] = CONCAT17(v212,v211) as *mut *mut *mut *mut *mut *mut u64;
    v5._8_8_ = v214 as u64;
    v5._0_8_ = v213 as u64;
    v6._8_8_ = v216;
    v6._0_8_ = v215;
    *(&mut v71[4] as *mut [u8; 16]) = v5._0_16_;
    *(&mut v71[6] as *mut [u8; 16]) = v6._0_16_;
    if v90 != core::ptr::null_mut__ {
      if *v80 as *mut *const () != core::ptr::null_mut__ {
        (*(*v80 as *mut *const ()))(v90);
      }
      if v80[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v80[1],v80[2]);
      }
    }
    v260 = v71;
    v261 = 0x109542e48 as *mut u64;
    v90 = &mut v34 as *mut *mut *mut *mut *mut *mut *mut u64;
    __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v28,&mut v12,0x109542e78);
    v71 = v34;
    if v35[0] <= 2 {
      v71 = v90;
    }
    v69 = 0xd0;
    v81 = v35[0];
    v79 = v36;
    if v35[0] <= 2 {
      v69 = 0xf8;
      v81 = 2;
      v79 = v35;
    }
    v82 = *((v18 as i64 + v69) as *mut u64);
    v80 = v36;
    v92 = v88;
    if *((v18 as i64 + v69) as *mut u64) == v81 {
      /* kuna: unstructured goto to label_100aba35c */ panic!("kuna: unstructured goto to label_100aba35c");
    }
// label_100ab9040:
    v88 = (v106 as u64 & 0xffffffff) as *mut i32;
    v71 = &mut v71[v82 * 3];
    v95 = *(&mut v92[2] as *mut *mut *mut *mut *mut *mut *mut u64);
    *v71 = *(v92 as *mut *mut *mut *mut *mut *mut *mut u64);
    v71[1] = v95;
    v71[2] = CONCAT44(v210,v209) as *mut *mut *mut *mut *mut *mut u64;
    *v79 = *v79 + 1;
    memcpy(&mut v28,v18,0x118);
// label_100ab9080:
    v18[0] = &mut v14;
    v18[1] = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x109361bd2,v18);
    v69 = CONCAT17(v12._7_1_,v12._0_7_);
    v84 = CONCAT17(v245,v244);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,v84,CONCAT17(v247,v246));
    if v69 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v69,1);
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v37,0x109536c60);
    v84 = dat_106fee0c0;
    *((*v86 as i64 + 7) as *mut *mut *mut *mut *mut *mut *mut u64) = v18[0];
    *((*v86 as i64 + 0xf) as *mut *mut *const ()) = v18[1];
    *((v86[1] as i64 + 7) as *mut u64) = v187._0_8_;
    v144 = 2;
    v145 = *(*v86 as *mut u64);
    v146 = *((*v86 as i64 + 8) as *mut u64) as [u8; 7];
    v89 = *((*v86 as i64 + 0xf) as *mut u64);
    v149 = *((v86[1] as i64 + 7) as *mut u64);
    v148 = ((v89 as u64) >> 8) as [u8; 7];
    v147 = v89 as u8;
    v163 = 5;
    v87 = 0xff as *mut i32;
    v164 = 0xff;
    v160 = 0;
    v161 = 0;
    v141 = 0xffffffff;
    v142 = 0xffffffff;
    v137 = 0;
    v162 = 0x1010101;
    v150 = 0xff;
    v151 = 0xff;
    v152 = 0xff;
    v153 = 0xff;
    v154 = 0;
    v155 = 0;
    v165 = dat_106fee0c0;
    v156 = core::ptr::null_mut__;
    v158 = 0;
    v138 = 0;
    v139 = 8;
    v140 = 0;
    v159 = 0;
    v4._0_16_ = ZEXT816(0);
    *(&mut v85[0x1ac] as *mut [u8; 16]) = v4._0_16_;
    *(&mut v85[0x1aa] as *mut [u8; 16]) = v4._0_16_;
    *(&mut v85[0x1a8] as *mut [u8; 16]) = v4._0_16_;
    v143 = 2;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v38,_RemoveImport_,6);
    v10 = dat_106fe71f8;
    v95 = dat_106fe71f0;
    v171 = 0xffffffff;
    v170 = 0xffffffff;
    *(&mut v85[0x1e2] as *mut u8) = 0xff;
    v172 = 0xffffffff;
    v166 = 0xffffffffffffffff;
    v167 = 0xffffffffffffffff;
    v169 = 0xffffffff;
    *(&mut v85[0x1ea] as *mut u8) = 1;
    v168 = 0;
    v173 = 0;
    v163 = 2;
    v165._0_5_ = CONCAT14(1,v165 as u32);
    v106 = dat_106fe71f0;
    v85[0x184] = dat_106fe71f0;
    v85[0x185] = dat_106fe71f8;
    v69 = *a3;
    if *((v69 + 0x408) as *mut i64) != 0 {
      v76 = 0;
      v78 = *((v69 + 0x3f8) as *mut u64);
      v69 = *((v69 + 0x3f0) as *mut i64);
      v4._0_16_ = ZEXT816(0x6363636363636363);
      v85 = 0xc71ac4e68ddd59f2 as *mut *mut *mut *mut *mut *mut *mut u64;
      v90 = 0xd29df127ebeef59b as *mut *mut *mut *mut *mut *mut *mut u64;
      v82 = v78 & 0xc71ac4e68ddd59f2;
      v89 = *((v69 + v82) as *mut u64);
      v81 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v89 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v89 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
// label_100ab9278:
      if v81 != 0 {
        v3 = (v81 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v81 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        v83 = v69 + (v82 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v78) * -0x20;
        if *((v83 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v83 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
          v80 = *((v83 + -0x10) as *mut *mut u64);
          (**((*((v83 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v12,v80);
          if CONCAT17(v245,v244) != -0x38e53b197222a60e || CONCAT17(v12._7_1_,v12._0_7_) != -0x2d620ed814110a65 {
            /* kuna: unstructured goto to label_100aba344 */ panic!("kuna: unstructured goto to label_100aba344");
          }
          v74 = *((v80 as i64 + 0x1cd) as *mut u8) ^ 1 | *((a1 as i64 + 0xb0) as *mut u8);
          /* kuna: unstructured goto to label_100ab932c */ panic!("kuna: unstructured goto to label_100ab932c");
        }
        v81 = v81 - 1 & v81;
        /* kuna: unstructured goto to label_100ab9278 */ panic!("kuna: unstructured goto to label_100ab9278");
      }
      if NEON_umaxv(CONCAT17(-(((v89 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v89 as u64) >> 8) as u8 == 0xff),-(v89 as u8 == 0xff)))))))),1) & 1 == 0 {
        v76 += 8;
        v82 = v82 + v76 & v78;
        v89 = *((v69 + v82) as *mut u64);
        v81 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v89 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v89 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_100ab9278 */ panic!("kuna: unstructured goto to label_100ab9278");
      }
    }
    v74 = *((a1 as i64 + 0xb0) as *mut u8);
// label_100ab932c:
    v165 = CONCAT71(v165._1_7_,v74) & 0xffffffffffffff01;
    *(*v93 as *mut *mut *mut *mut *mut *mut u64) = v14;
    *((*v93 as i64 + 8) as *mut i64) = v107;
    v237._0_8_ = v108;
    v94 = a3[1] as *mut *mut *mut *mut *mut *mut u64;
    v91 = a3[2] as *mut *mut *mut *mut *mut *mut u64;
    if (v91 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64 && (v70 = v91[1], v91[1] = (v70 as i64 + 1) as *mut *mut *mut *mut *mut u64, (v70 as i64) < 0)) {
      (*(SoftwareBreakpoint(1,0x100aba390) as *mut *const ()))();
      return;
    }
    v187._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
    v18[0] = v94;
    v18[1] = v91 as *mut *const ();
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v12,v18);
    v2 = *(*v86 as *mut i32);
    if v2 == 0 {
      /* kuna: unstructured goto to label_100aba374 */ panic!("kuna: unstructured goto to label_100aba374");
    }
    v85 = &mut v19 as *mut *mut *mut *mut *mut *mut *mut u64;
    v89 = *((*v86 as i64 + 4) as *mut u64);
    v180 = ((v89 as u64) >> 0x20) as u32;
    v19._4_4_ = v89 as u32;
    v181 = *((*v86 as i64 + 0xc) as *mut u64) as u32;
    v4._0_16_ = v86[1];
    v184 = SUB168(v4._0_16_,8);
    v183 = SUB164(v4._0_16_,4);
    v182 = SUB164(v4._0_16_,0);
    v19._0_4_ = v2;
    if v91 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64 {
      v70 = v91[1];
      v91[1] = (v70 as i64 + -1) as *mut *mut *mut *mut *mut u64;
      LORelease();
      if v70 == 0x1 as *mut *mut *mut *mut *mut u64 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v39,&mut v19);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v19);
    v69 = CONCAT44(v181,v180);
    if v69 != -1 {
      v76 = *((v69 + 8) as *mut i64);
      *((v69 + 8) as *mut i64) = v76 + -1;
      LORelease();
      if v76 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      }
    }
    v79 = v157;
    v90 = v156;
    *v86 = *v93;
    v247 = SUB161(v237._0_16_,7);
    v246 = SUB167(v237._0_16_,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v71 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100aba308 */ panic!("kuna: unstructured goto to label_100aba308");
    }
    v91 = *((*v86 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut u64);
    v4._0_16_ = v86[1];
    *v71 = *(*v86 as *mut *mut *mut *mut *mut *mut *mut u64);
    v71[1] = v91;
    *(&mut v71[2] as *mut [u8; 16]) = v4._0_16_;
    *(&mut v71[4] as *mut [u8; 16]) = v86[2];
    v71[6] = v248;
    if v90 != core::ptr::null_mut__ {
      if *v79 as *mut *const () != core::ptr::null_mut__ {
        (*(*v79 as *mut *const ()))(v90);
      }
      if v79[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v79[1],v79[2]);
      }
    }
    v156 = v71;
    v157 = 0x109543800 as *mut u64;
    __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v12,v37,0x109542e78);
    v77 = v40;
    if v41[0] <= 2 {
      v77 = &mut v40 as *mut *mut *mut *mut *mut *mut *mut u64;
    }
    v69 = 0xd0;
    v81 = v41[0];
    v80 = v42;
    if v41[0] <= 2 {
      v69 = 0xf8;
      v81 = 2;
      v80 = v41;
    }
    v82 = *((&mut v28 as i64 + v69) as *mut u64);
    if *((&mut v28 as i64 + v69) as *mut u64) == v81 {
      __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_E21reserve_one_uncheckedCs8hsSsqM5tuH_9delta_app(&mut v40);
      v77 = v40;
      v80 = v42;
      v82 = v42[0];
    }
    v77 = &mut v77[v82 * 3];
    v96 = *((*v86 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut u64);
    *v77 = *(*v86 as *mut *mut *mut *mut *mut *mut *mut u64);
    v77[1] = v96;
    v77[2] = CONCAT17(v247,v246) as *mut *mut *mut *mut *mut *mut u64;
    *v80 = *v80 + 1;
    memcpy(v43,&mut v28,0x118);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v44,0x109543830);
    *((v174 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    __RNvXsl_NtCs4qR0SnkIB5l_17delta_settings_ui10componentsNtB5_11SettingsRowNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v12,v43,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v45,&mut v12);
    memcpy(v46,v44,0x530);
    if v88 as i32 != 1 {
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v18,0x109543980);
      *((v188 + 0x1a8) as *mut u64) = 0x3f80000000000001;
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v12);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v48,0x1078046ca,0x27);
      *((v86[0x5b] as i64 + 8) as *mut u8) = 0;
      *(v86[0x54] as *mut u32) = 2;
      *(v86[0x58] as *mut u32) = 0xe;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v19,&mut v12,0x1095112a8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v49,&mut v19);
      memcpy(&mut v19,v18,0x530);
      v92 = &mut v19 as *mut i32;
      /* kuna: unstructured goto to label_100aba29c */ panic!("kuna: unstructured goto to label_100aba29c");
    }
    if *a2 != -1 { // branch-flip
      v88 = (*(&mut a2[7] as *mut u8) as u64) as *mut i32;
      if *a2 != 1 {
        /* kuna: unstructured goto to label_100ab96e0 */ panic!("kuna: unstructured goto to label_100ab96e0");
      }
      v18[0] = a2[3] as *mut *mut *mut *mut *mut *mut u64;
      v12._7_1_ = ((v18 as u64) >> 0x38) as u8;
      v12._0_7_ = SUB87(v18,0);
      v245 = 0;
      v244 = 0x106d3c274;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v47,0x109361be7,&mut v12);
    }
    else {
      v88 = core::ptr::null_mut__;
      a2 = core::ptr::null_mut__;
// label_100ab96e0:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
      if v72 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(&mut v72[1] as *mut u8) = 0x73;
      *v72 = 0x6c6f6f54;
      v47 = 5;
      v175 = v72;
      v176 = 5;
    }
    v87 = 0x3f00000000000001 as *mut i32;
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v50,v1);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v51,0x109543920);
    *((v178 + 0x1a8) as *mut u64) = 0x3f80000000000001;
    *((v178 + 0x1b8) as *mut u64) = 0x3f00000000000001;
    *((v178 + 0x1c0) as *mut u64) = 0x3f00000000000001;
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v52,0x109543938);
    v69 = v179;
    *((v179 + 0x27a) as *mut u8) = 0;
    v76 = *a3;
    *((v69 + 0x230) as *mut u64) = ((__RNvMNtNtCsEUXNfmgVVH_2ui6styles7spacingNtB2_14DynamicSpacing4rems(0x1078046c9,v76) ^ 0x80000000) as u64) << 0x20 | 1;
    memcpy(&mut v28,v52,0x530);
    v18[1] = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v18[0] = v1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x109361bf3,v18);
    v69 = CONCAT17(v12._7_1_,v12._0_7_);
    v89 = CONCAT17(v245,v244);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,v89,CONCAT17(v247,v246));
    if v69 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v69,1);
    }
    __RINvMNtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB3_6Button3newNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v18,&mut v12,&mut v47);
    v191 = 5;
    v93 = 0xe as *mut [u8; 16];
    v193 = 0xe;
    v189 = v95;
    v190 = v10;
    v74 = 0;
    if *((v76 + 0x408) as *mut i64) != 0 {
      v69 = 0;
      v78 = *((v76 + 0x3f8) as *mut u64);
      v76 = *((v76 + 0x3f0) as *mut i64);
      v4._0_16_ = ZEXT816(0x6363636363636363);
      v90 = 0xc71ac4e68ddd59f2 as *mut *mut *mut *mut *mut *mut *mut u64;
      v82 = v78 & 0xc71ac4e68ddd59f2;
      v89 = *((v76 + v82) as *mut u64);
      v81 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v89 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v89 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
      loop {
        if v81 == 0 {
          if NEON_umaxv(CONCAT17(-(((v89 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v89 as u64) >> 8) as u8 == 0xff),-(v89 as u8 == 0xff)))))))),1) & 1 == 0 {
            v69 += 8;
            v82 = v82 + v69 & v78;
            v89 = *((v76 + v82) as *mut u64);
            v81 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v89 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v89 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
            continue;
          }
          v74 = 0;
// label_100ab9954:
          a3 = v73;
          break;
        }
        v3 = (v81 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v81 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        v83 = v76 + (v82 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v78) * -0x20;
        if *((v83 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v83 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
          v80 = *((v83 + -0x10) as *mut *mut u64);
          (**((*((v83 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v12,v80);
          a3 = 0xd29df127ebeef59b as *mut i64;
          if CONCAT17(v245,v244) != -0x38e53b197222a60e || CONCAT17(v12._7_1_,v12._0_7_) != -0x2d620ed814110a65 {
            /* kuna: unstructured goto to label_100aba344 */ panic!("kuna: unstructured goto to label_100aba344");
          }
          v74 = *((v80 as i64 + 0x1cd) as *mut u8) ^ 1;
          /* kuna: unstructured goto to label_100ab9954 */ panic!("kuna: unstructured goto to label_100ab9954");
        }
        v81 = v81 - 1 & v81;
      }
    }
    v192 = v74 & 1;
    memcpy(&mut v12,v18,0x868);
    v75 = 0x36;
    if v88 as i32 == 0 {
      v75 = 0x39;
    }
    __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v53,v75);
    v203 = 0x3f600000;
    v197 = 0xe;
    if v266 != -1 {
      if (v266 != 0 && (v266 == 1)) {
        v69 = *v54;
        *v54 = v69 + -1;
        LORelease();
        if v69 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs82bWklYMk3w_3std4path4PathE9drop_slowCs4Xl2xw3ZkfK_11zeta_prompt(&mut v54);
        }
      }
      else if 0x19 <= (v86[0x75][0] as u8) {
        v69 = *v55;
        *v55 = v69 + -1;
        LORelease();
        if v69 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v55);
        }
      }
    }
    v268 = CONCAT44(v198,v197);
    v269 = v199;
    v270 = v200;
    v271 = v201;
    v273 = CONCAT44(v204,v203);
    v272 = v202;
    v274 = v205;
    v275 = v206;
    v266 = v53;
    v54 = v194;
    v55 = v195;
    v267 = v196;
    memcpy(&mut v19,&mut v12,0x868);
    v76 = a3[1];
    v69 = a3[2];
    if (v69 != -1 && (v83 = *((v69 + 8) as *mut i64), *((v69 + 8) as *mut i64) = v83 + 1, v83 < 0)) {
      (*(SoftwareBreakpoint(1,0x100aba390) as *mut *const ()))();
      return;
    }
    v237._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
    v29 = v76;
    v236 = v69;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v12,&mut v29);
    v2 = *(*v86 as *mut i32);
    if v2 == 0 {
      /* kuna: unstructured goto to label_100aba374 */ panic!("kuna: unstructured goto to label_100aba374");
    }
    v89 = *((*v86 as i64 + 4) as *mut u64);
    v97 = *((*v86 as i64 + 0xc) as *mut u64);
    v231 = ((v89 as u64) >> 0x20) as u32;
    v230 = v89 as u32;
    v233 = ((v97 as u64) >> 0x20) as u32;
    v232 = v97 as u32;
    v4._0_16_ = v86[1];
    v235 = SUB168(v4._0_16_,8);
    v234 = SUB164(v4._0_16_,4);
    v233 = SUB164(v4._0_16_,0);
    v88 = &mut v31;
    v31 = v2;
    if v69 != -1 {
      v76 = *((v69 + 8) as *mut i64);
      *((v69 + 8) as *mut i64) = v76 + -1;
      LORelease();
      if v76 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v39,&mut v31);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v31);
    v69 = CONCAT44(v232,v231);
    if v69 != -1 {
      v76 = *((v69 + 8) as *mut i64);
      *((v69 + 8) as *mut i64) = v76 + -1;
      LORelease();
      if v76 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      }
    }
    v79 = v186;
    v90 = v185;
    *v86 = v50._0_16_;
    v247 = ((v177 as u64) >> 0x38) as u8;
    v246 = v177 as [u8; 7];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v71 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100aba308 */ panic!("kuna: unstructured goto to label_100aba308");
    }
    v91 = *((*v86 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut u64);
    v4._0_16_ = v86[1];
    *v71 = *(*v86 as *mut *mut *mut *mut *mut *mut *mut u64);
    v71[1] = v91;
    *(&mut v71[2] as *mut [u8; 16]) = v4._0_16_;
    *(&mut v71[4] as *mut [u8; 16]) = v86[2];
    v71[6] = v248;
    if v90 != core::ptr::null_mut__ {
      if *v79 as *mut *const () != core::ptr::null_mut__ {
        (*(*v79 as *mut *const ()))(v90);
      }
      if v79[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v79[1],v79[2]);
      }
    }
    v185 = v71;
    v186 = 0x109543950 as *mut u64;
    __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v12,&mut v19,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v56,&mut v12);
    memcpy(&mut v12,&mut v28,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(&mut v28,&mut v12);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v57,&mut v28);
    memcpy(v58,v51,0x530);
    if (a2 == core::ptr::null_mut__ || (*(&mut a2[7] as *mut u8) & 1 == 0)) {
      /* kuna: unstructured goto to label_100aba28c */ panic!("kuna: unstructured goto to label_100aba28c");
    }
    v90 = &mut v59 as *mut *mut *mut *mut *mut *mut *mut u64;
    memcpy(&mut v28,v51,0x530);
    v221 = a2;
    if *a2 != 2 {
      if *a2 != 1 { // branch-flip
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,0x107801990,0x10);
        v84 = 0x109542e90;
      }
      else {
        v69 = a2[3];
        if v69 != 0 {
          __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(&mut v12,0x109542ec0);
          *((v249 + 0x1b8) as *mut u64) = 0x3e80000000000001;
          *((v249 + 0x1c0) as *mut u64) = 0x3e80000000000001;
          v29 = a2[2];
          v236 = v29 + v69 * 0x78;
          v9._8_8_ = 0;
          v9._0_8_ = a3 as u64;
          v237._0_16_ = v9._0_16_ << 0x40;
          v238 = v1;
          v239 = a1;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_IB3b_INtNtB3f_9enumerate9EnumerateINtNtNtB2f_5slice4iter4IterNtNtCs9gzNNEMJy83_12delta_runner3mcp17McpToolDefinitionEENCNCNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5L_15McpSettingsPage23render_mcp_server_toolss2_00ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB7n_B3H_E0ENvMBM_BJ_3newEEB5N_(v60,&mut v29);
          memcpy(&mut v29,&mut v12,0x530);
          v73 = &mut v29;
          /* kuna: unstructured goto to label_100aba248 */ panic!("kuna: unstructured goto to label_100aba248");
        }
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,0x107803b84,0x1e);
        v84 = 0x109542ea8;
      }
      __RNvXso_NtCs4qR0SnkIB5l_17delta_settings_ui10componentsNtB5_19SettingsPlaceholderNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v61,&mut v12,v84);
      /* kuna: unstructured goto to label_100aba24c */ panic!("kuna: unstructured goto to label_100aba24c");
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v62,v1);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(&mut v29,0x109542ed8);
    *((v243 + 0x1b8) as *mut u64) = 0x3f00000000000001;
    *((v243 + 0x1c0) as *mut u64) = 0x3f00000000000001;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut a2[1]);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorENtNtB7_7element11IntoElement16into_any_elementB16_(&mut v31,&mut v12);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v63,&mut v31);
    memcpy(&mut v31,&mut v29,0x530);
    v222 = ((v1 as u64) >> 0x20) as u32;
    v33 = v1 as i32;
    v224 = 1;
    v223 = 0xb19bc0;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x1093617a1,&mut v33);
    v89 = CONCAT17(v245,v244);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v61,v89,CONCAT17(v247,v246));
    if CONCAT17(v12._7_1_,v12._0_7_) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,CONCAT17(v12._7_1_,v12._0_7_),1);
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v12,0x109536c60);
    v224._0_3_ = ((v61 as u64) >> 0x28) as [u8; 3];
    v223 = ((v61 as u64) >> 8) as u32;
    v222._3_1_ = v61 as u8;
    v226._0_3_ = ((v282 as u64) >> 0x28) as [u8; 3];
    v225 = ((v282 as u64) >> 8) as u32;
    v224._3_1_ = SUB81(v282,0);
    v64 = SUB167(v283._0_16_,1);
    v226._3_1_ = SUB161(v283._0_16_,0);
    *((v86[0x58] as i64 + 8) as *mut u8) = 2;
    v255 = CONCAT44(v224,v223) as [u8; 7];
    v257 = ((v282 as u64) >> 8) as [u8; 7];
    *((v86[0x6b] as i64 + 4) as *mut u8) = 5;
    a2 = 0xff as *mut i64;
    *((v86[0x6c] as i64 + 8) as *mut u8) = 0xff;
    *((v86[0x68] as i64 + 8) as *mut u32) = 0;
    *((v86[0x69] as i64 + 0xc) as *mut u32) = 0;
    v87 = 0xffffffff as *mut i32;
    *((v86[0x55] as i64 + 8) as *mut u32) = 0xffffffff;
    *(v86[0x56] as *mut u32) = 0xffffffff;
    v250 = 0;
    *(v86[0x6b] as *mut u32) = 0x1010101;
    v86[0x5b][0] = 0xff;
    *((v86[0x5c] as i64 + 8) as *mut u8) = 0xff;
    v86[0x5e][0] = 0xff;
    *((v86[0x5f] as i64 + 8) as *mut u8) = 0xff;
    v258 = 0;
    v259 = 0;
    v264 = v84;
    v260 = core::ptr::null_mut__;
    v262 = 0;
    v251 = 0;
    v252 = 8;
    v253 = 0;
    v263 = 0;
    v4._0_16_ = ZEXT816(0);
    v86[0x67] = v4._0_16_;
    v86[0x66] = v4._0_16_;
    v86[0x65] = v4._0_16_;
    v86[0x58][0] = 2;
    v254 = CONCAT44(v222,v33);
    v256 = v224._3_1_;
    v48[0] = SUB168(v283._0_16_,0);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v30,0x107803ba2,9);
    *((v86[0x83] as i64 + 8) as *mut u32) = 0xffffffff;
    *(v86[0x80] as *mut u32) = 0xffffffff;
    v86[0x82][0] = 0xff;
    *((v86[0x84] as i64 + 0xc) as *mut u32) = 0xffffffff;
    v265 = 0xffffffffffffffff;
    v266 = -1;
    *(v86[0x7b] as *mut u32) = 0xffffffff;
    v86[0x86][0] = 1;
    *((v86[0x7a] as i64 + 8) as *mut u32) = 0;
    v276 = 0;
    *((v86[0x6b] as i64 + 4) as *mut u8) = 2;
    *(v86[0x53] as *mut *mut *mut *mut *mut *mut *mut u64) = v95;
    *((v86[0x53] as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut u64) = v10;
    v69 = *a3;
    v74 = 0;
    if *((v69 + 0x408) as *mut i64) != 0 {
      v76 = 0;
      v4._0_16_ = ZEXT816(0x6363636363636363);
      v85 = 0xc71ac4e68ddd59f2 as *mut *mut *mut *mut *mut *mut *mut u64;
      a2 = 0xd29df127ebeef59b as *mut i64;
      loop {
        v82 = v105 & *((v69 + 0x3f8) as *mut u64);
        v84 = *((*((v69 + 0x3f0) as *mut i64) + v82) as *mut u64);
        v98 = ((v84 as u64) >> 8) as u8;
        v99 = ((v84 as u64) >> 0x10) as u8;
        v100 = ((v84 as u64) >> 0x18) as u8;
        v101 = ((v84 as u64) >> 0x20) as u8;
        v102 = ((v84 as u64) >> 0x28) as u8;
        v103 = ((v84 as u64) >> 0x30) as u8;
        v104 = ((v84 as u64) >> 0x38) as u8;
        v81 = CONCAT17(-(v104 == SUB161(v4._0_16_,7)),CONCAT16(-(v103 == SUB161(v4._0_16_,6)),CONCAT15(-(v102 == SUB161(v4._0_16_,5)),CONCAT14(-(v101 == SUB161(v4._0_16_,4)),CONCAT13(-(v100 == SUB161(v4._0_16_,3)),CONCAT12(-(v99 == SUB161(v4._0_16_,2)),CONCAT11(-(v98 == SUB161(v4._0_16_,1)),-(v84 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
        while v81 != 0 {
          v78 = (v81 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v81 >> 7 & 0xff00ff00ff00ff) << 8;
          v78 = (v78 & 0xffff0000ffff0000) >> 0x10 | (v78 & 0xffff0000ffff) << 0x10;
          v83 = *((v69 + 0x3f0) as *mut i64) + (v82 + ((LZCOUNT(v78 >> 0x20 | v78 << 0x20) as u64) >> 3) & *((v69 + 0x3f8) as *mut u64)) * -0x20;
          if *((v83 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v83 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
            v80 = *((v83 + -0x10) as *mut *mut u64);
            (**((*((v83 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v33,v80);
            if CONCAT44(v224,v223) != -0x38e53b197222a60e || CONCAT44(v222,v33) != -0x2d620ed814110a65 {
              /* kuna: unstructured goto to label_100aba344 */ panic!("kuna: unstructured goto to label_100aba344");
            }
            v74 = *((v80 as i64 + 0x1cd) as *mut u8) ^ 1;
            /* kuna: unstructured goto to label_100aba088 */ panic!("kuna: unstructured goto to label_100aba088");
          }
          v81 = v81 - 1 & v81;
        }
        if NEON_umaxv(CONCAT17(-(v104 == 0xff),CONCAT16(-(v103 == 0xff),CONCAT15(-(v102 == 0xff),CONCAT14(-(v101 == 0xff),CONCAT13(-(v100 == 0xff),CONCAT12(-(v99 == 0xff),CONCAT11(-(v98 == 0xff),-(v84 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v76 += 8;
        v105 = v82 + v76;
      }
      v74 = 0;
    }
// label_100aba088:
    *((v86[0x6d] as i64 + 0xc) as *mut u8) = v74 & 1;
    v69 = a3[1];
    v86 = a3[2] as *mut [u8; 16];
    if (v86 != 0xffffffffffffffff as *mut [u8; 16] && (v76 = *((*v86 as i64 + 8) as *mut i64), *((*v86 as i64 + 8) as *mut i64) = v76 + 1, v76 < 0)) {
      (*(SoftwareBreakpoint(1,0x100aba390) as *mut *const ()))();
      return;
    }
    v283._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
    v61 = v69;
    v282 = v86;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v33,&mut v61);
    if v33 == 0 {
      /* kuna: unstructured goto to label_100aba374 */ panic!("kuna: unstructured goto to label_100aba374");
    }
    v278 = v223;
    v277 = v222;
    v279 = v224;
    v7._4_4_ = v226;
    v7._0_4_ = v225;
    v7._8_7_ = v64;
    v7[0xf] = v227;
    v281._0_12_ = SUB1612(v7._0_16_,4);
    v280 = v225;
    v59 = v33;
    if v86 != 0xffffffffffffffff as *mut [u8; 16] {
      v69 = *((*v86 as i64 + 8) as *mut i64);
      *((*v86 as i64 + 8) as *mut i64) = v69 + -1;
      LORelease();
      if v69 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v64,&mut v59);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v59);
    v69 = CONCAT44(v279,v278);
    if v69 != -1 {
      v76 = *((v69 + 8) as *mut i64);
      *((v69 + 8) as *mut i64) = v76 + -1;
      LORelease();
      if v76 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      }
    }
    v79 = v261;
    v85 = v260;
    v224 = SUB164(v62._0_16_,0xc);
    v223 = SUB164(v62._0_16_,8);
    v222 = SUB164(v62._0_16_,4);
    v33 = v62._0_16_ as i32;
    v226 = SUB84(v62._16_8_,4);
    v225 = v62._16_8_ as u32;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v71 != core::ptr::null_mut__ {
      v8._4_4_ = v226;
      v8._0_4_ = v225;
      v8._8_7_ = v64;
      v8[0xf] = v227;
      *v71 = CONCAT44(v222,v33) as *mut *mut *mut *mut *mut *mut u64;
      v71[1] = CONCAT44(v224,v223) as *mut *mut *mut *mut *mut *mut u64;
      *(&mut v71[2] as *mut [u8; 16]) = v8._0_16_;
      *(&mut v71[4] as *mut [u8; 16]) = v228._0_16_;
      v71[6] = v229;
      if v85 != core::ptr::null_mut__ {
        if *v79 as *mut *const () != core::ptr::null_mut__ {
          (*(*v79 as *mut *const ()))(v85);
        }
        if v79[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v79[1],v79[2]);
        }
      }
      v260 = v71;
      v261 = 0x109542ef0 as *mut u64;
      __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v33,&mut v12,0x1095112a8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v65,&mut v33);
      memcpy(&mut v33,&mut v31,0x530);
      v73 = &mut v33 as *mut i64;
// label_100aba248:
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(&mut v61,v73);
// label_100aba24c:
      v232 = ((v282 as u64) >> 0x20) as u32;
      v231 = SUB84(v282,0);
      v230 = ((v61 as u64) >> 0x20) as u32;
      v31 = v61 as i32;
      v234 = SUB164(v283._0_16_,4);
      v233 = SUB164(v283._0_16_,0);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v56,&mut v31);
      memcpy(v58,&mut v28,0x530);
// label_100aba28c:
      v92 = v58;
// label_100aba29c:
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v66,v92);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v67,v66);
      memcpy(&mut v12,v46,0x530);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,&mut v12);
      return;
    }
// label_100aba308:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
    v92 = v88;
// label_100aba314:
    v80 = v79;
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_E21reserve_one_uncheckedCs8hsSsqM5tuH_9delta_app(v90);
    v71 = v25;
    v81 = v27[0];
    v88 = v87;
    v73 = a3;
  }
// label_100aba344:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
// label_100aba350:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68);
// label_100aba35c:
  v79 = v80;
  __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_E21reserve_one_uncheckedCs8hsSsqM5tuH_9delta_app(v90);
  v71 = v34;
  v82 = v36[0];
  v92 = v88;
  /* kuna: unstructured goto to label_100ab9040 */ panic!("kuna: unstructured goto to label_100ab9040");
}