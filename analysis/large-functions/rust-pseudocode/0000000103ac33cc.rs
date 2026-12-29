// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103ac33cc
// Symbol: __RNvMNtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2_27NativeToolFormatterProvider25runner_activity_formatter
// Demangled: <delta_common::thread_formatter::NativeToolFormatterProvider>::runner_activity_formatter

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2_27NativeToolFormatterProvider25runner_activity_formatter(mut a0: *mut u32, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut (), mut a4: *mut ()) // return-dupe
{
  let mut v1: u8; // stack - 0x1aa0 | w11 | w22
  let mut v2: [u8; 16]; // q0 | q1 | q3 | stack - 0x110 | stack - 0x1b20 | stack - 0x1c60 | stack - 0xe84
  let mut v3: [u8; 16]; // q0 | stack - 0x1b30 | stack - 0x1c40 | stack - 0xe84 | stack - 0xe90
  let mut v4: [u8; 16]; // q0 | stack - 0x1c20 | stack - 0xe84
  let mut v5: [u8; 16]; // q0 | stack - 0x1c00 | stack - 0xe84
  let mut v6: [u8; 16]; // q0 | stack - 0x1be0 | stack - 0xe84
  let mut v7: [u8; 16]; // q0 | stack - 0x1bc0 | stack - 0xe84
  let mut v8: [u8; 16]; // d1 | q0 | q1 | stack - 0x1b60 | stack - 0xe7c | stack - 0xe80 | stack - 0xe84 | stack - 0xe88
  let mut v9: [u8; 16]; // q0 | stack - 0x14a0 | stack - 0x79 | stack - 0x80 | stack - 0x81
  let mut v10: *mut *mut u64; // stack - 0x1c68 | x19
  let mut v11: u32; // stack - 0xe84
  let mut v12: u32; // stack - 0xe90 | w8
  let mut v13: *mut *mut u64; // d0 | stack - 0x1c78 | x8
  let mut v14: *mut u64; // stack - 0x1c80 | x8
  let mut v15: *mut *mut u64; // d0 | stack - 0x1b10 | stack - 0x1c78 | x8
  let mut v16: u64; // d0 | stack - 0x1890 | stack - 0x370
  let mut v17: [u8; 17]; // stack - 0x71
  let mut v18: [u8; 16]; // q1 | stack - 0x1b50
  let mut v19: [u8; 32]; // stack - 0x18b0
  let mut v20: u64; // d1 | stack - 0xeb0
  let mut v21: [u8; 8]; // stack - 0xed0
  let mut v22: u64; // d0 | stack - 0x1ae0 | stack - 0x1b30
  let mut v23: *mut (); // stack - 0x1c88 | stack - 0xed8 | x20 | x3 | x8
  let mut v24: [u8; 16]; // q0 | stack - 0x1910 | stack - 0x390
  let mut v25: u64; // d0 | stack - 0x3b0
  let mut v26: *mut *mut u64; // d0 | stack - 0x1b10 | stack - 0x3d0
  let mut v27: u64; // d0 | stack - 0x1790 | stack - 0x1958 | stack - 0x270
  let mut v28: u64; // d0 | stack - 0x1890 | stack - 0x1990 | stack - 0x370
  let mut v29: u64; // d0 | stack - 0x1aa8 | stack - 0x4d0
  let mut v30: u64; // d0 | stack - 0x1a70 | stack - 0x490
  let mut v31: u64; // d0 | stack - 0x1a38 | stack - 0x450
  let mut v32: u64; // d0 | stack - 0x1a00 | stack - 0x410
  let mut v33: u64; // d0 | stack - 0x170 | stack - 0x19c8
  let mut v34: u64; // stack - 0x1af8 | x24
  let mut v35: bool; // stack - 0x1c68 | tmpzr | zr
  let mut v36: i64; // tmp_ldxn | x9
  let mut v37: i64; // tmp_ldxn | x10 | x26 | x8 | x9
  let mut v38: u64; // stack - 0x1af8 | stack - 0x1bb1 | stack - 0x1bd1 | stack - 0x1bf1 | stack - 0x1c11 | stack - 0x1c31 | stack - 0x1c51 | stack - 0xe81 | x0 | x24 | x8
  let mut v39: u64; // stack - 0x1cc0 | stack - 0x1dd0 | x0 | x26
  let mut v40: *mut u64; // x8
  let mut v41: *mut i64; // x9
  let mut v42: *mut u64; // x9
  let mut v43: u64; // x10
  let mut v44: u8; // stack - 0x1a30 | stack - 0x1c8c | w12 | w13
  let mut v45: u8; // stack - 0x1a68 | w13 | w25
  let mut v46: u8; // stack - 0x19f8 | stack - 0x1c90 | w14 | w8
  let mut v47: u8; // stack - 0x19c0 | stack - 0x1c94 | w15 | w8
  let mut v48: u8; // stack - 0x1988 | stack - 0x1c98 | w16 | w8
  let mut v49: u8; // stack - 0x1950 | stack - 0x1c9c | w17 | w8
  let mut v50: u64; // stack - 0x1ab8 | x19
  let mut v51: u64; // d1 | stack - 0x1ac0 | stack - 0xe80 | x26
  let mut v52: u64; // stack - 0x1ab0 | x27
  let mut v53: [u8; 16]; // q0 | stack - 0x1ba0 | stack - 0xe90 | x1:x0
  let mut v54: u64; // stack - 0x1da0 | x8
  let mut v55: u64; // stack - 0x1d98 | x8
  let mut v56: u64; // stack - 0x1d90 | x1 | x9
  let mut v57: u64; // stack - 0x1d88 | x0 | x8
  let mut v58: u64; // stack - 0x1d80 | x8
  let mut v59: u64; // stack - 0x1d78 | x8 | x9
  let mut v60: u64; // stack - 0x1d70 | x8
  let mut v61: u64; // stack - 0x1d68 | x8 | x9
  let mut v62: u64; // stack - 0x1d60 | x8
  let mut v63: u64; // stack - 0x1d58 | x8
  let mut v64: u64; // stack - 0x1d50 | x8
  let mut v65: u64; // stack - 0x1d48 | x8 | x9
  let mut v66: u64; // stack - 0x1d40 | x8
  let mut v67: u64; // stack - 0x1d38 | x8
  let mut v68: u64; // stack - 0x1d30 | x8
  let mut v69: u64; // stack - 0x1d28 | x8
  let mut v70: u64; // stack - 0x1d20 | x8
  let mut v71: u64; // stack - 0x1d18 | x8
  let mut v72: u64; // stack - 0x1d10 | x8
  let mut v73: u64; // stack - 0x1d08 | x8
  let mut v74: u64; // stack - 0x1d00 | x12 | x9
  let mut v75: u64; // stack - 0x1cf8 | x8
  let mut v76: u64; // stack - 0x1cf0 | x11 | x8
  let mut v77: u64; // stack - 0x1ce8 | x8
  let mut v78: u64; // stack - 0x1ce0 | x8 | x9
  let mut v79: u64; // stack - 0x1cd8 | x10 | x8
  let mut v80: u64; // stack - 0x1cd0 | x8 | x9
  let mut v81: u64; // stack - 0x1cc8 | x8
  let mut v82: u32; // stack - 0x1ca0 | stack - 0xe90 | w8
  let mut v83: *mut u64; // q0 | stack - 0x1c70 | x8
  let mut v84: *mut *mut u64; // stack - 0x1c68 | x19 | x8
  let mut v85: u64; // d0 | stack - 0x1a9f | stack - 0x1c60
  let mut v86: [u8; 7]; // stack - 0x1c58
  let mut v87: u8; // stack - 0x1c51 | stack - 0xe81
  let mut v88: [u8; 7]; // stack - 0x1c50
  let mut v89: u64; // d0 | stack - 0x1a67 | stack - 0x1c40
  let mut v90: [u8; 7]; // stack - 0x1c38
  let mut v91: u8; // stack - 0x1c31 | stack - 0xe81
  let mut v92: [u8; 7]; // stack - 0x1c30
  let mut v93: u64; // d0 | stack - 0x1a2f | stack - 0x1c20
  let mut v94: [u8; 7]; // stack - 0x1c18
  let mut v95: u8; // stack - 0x1c11 | stack - 0xe81
  let mut v96: [u8; 7]; // stack - 0x1c10
  let mut v97: u64; // d0 | stack - 0x19f7 | stack - 0x1c00
  let mut v98: [u8; 7]; // stack - 0x1bf8
  let mut v99: u8; // stack - 0x1bf1 | stack - 0xe81
  let mut v100: [u8; 7]; // stack - 0x1bf0
  let mut v101: u64; // d0 | stack - 0x19bf | stack - 0x1be0
  let mut v102: [u8; 7]; // stack - 0x1bd8
  let mut v103: u8; // stack - 0x1bd1 | stack - 0xe81
  let mut v104: [u8; 7]; // stack - 0x1bd0
  let mut v105: u64; // d0 | stack - 0x1987 | stack - 0x1bc0
  let mut v106: [u8; 7]; // stack - 0x1bb8
  let mut v107: u8; // stack - 0x1bb1 | stack - 0xe81
  let mut v108: [u8; 7]; // stack - 0x1bb0
  let mut v109: u64; // d0 | stack - 0x194f | stack - 0x1ba0
  let mut v110: [u8; 7]; // stack - 0x1b98
  let mut v111: u8; // stack - 0x1b91 | stack - 0xe81
  let mut v112: [u8; 7]; // stack - 0x1b90
  let mut v113: u64; // d0 | stack - 0x18e4 | stack - 0x1b80
  let mut v114: u32; // stack - 0x1b78 | stack - 0xe84
  let mut v115: u32; // stack - 0x1b74 | stack - 0xe80
  let mut v116: u32; // stack - 0x1b70 | stack - 0xe7c
  let mut v117: u64; // q0 | stack - 0x1b6c | stack - 0xe78
  let mut v118: [u8; 16]; // q0 | stack - 0x1b40
  let mut v119: [u8; 16]; // d0 | q0 | stack - 0x1b30 | stack - 0xe90
  let mut v120: [u8; 16]; // d1 | q1 | stack - 0x1b20
  let mut v121: *mut *const (); // q0 | stack - 0x1b08
  let mut v122: *mut *mut u64; // stack - 0x1b00 | stack - 0x1c68 | x10 | x8
  let mut v123: u64; // d1 | stack - 0x1af0 | stack - 0x1b60
  let mut v124: u64; // q1 | stack - 0x1ae8 | stack - 0x1b58
  let mut v125: u64; // q0 | stack - 0x1ad8 | stack - 0x1b28
  let mut v126: u64; // d1 | stack - 0x1ad0 | stack - 0x1b20
  let mut v127: u64; // q1 | stack - 0x1ac8 | stack - 0x1b18
  let mut v128: u64; // stack - 0x1ac0 | x26
  let mut v129: u64; // stack - 0x1ab8 | x19
  let mut v130: u64; // stack - 0x1ab0 | x27
  let mut v131: u64; // d0 | stack - 0x1aa8 | stack - 0x1cc8 | x8
  let mut v132: u8; // stack - 0x1aa0 | w11 | w22
  let mut v133: [u8; 7]; // stack - 0x1a9f
  let mut v134: u8; // stack - 0x1a98
  let mut v135: [u8; 7]; // stack - 0x1a97 | stack - 0x1c58
  let mut v136: u8; // stack - 0x1a90 | stack - 0x1c51
  let mut v137: [u8; 7]; // stack - 0x1a8f | stack - 0x1c50
  let mut v138: u64; // d0 | stack - 0x1a88 | stack - 0x1cd0 | x8 | x9
  let mut v139: u64; // q0 | stack - 0x1a80 | stack - 0x1ce0 | x8 | x9
  let mut v140: u64; // stack - 0x1a78 | stack - 0x1ce8 | x12 | x8
  let mut v141: u64; // d0 | stack - 0x1a70 | stack - 0x1d00 | x12 | x9
  let mut v142: u8; // stack - 0x1a68 | w13 | w25
  let mut v143: [u8; 7]; // stack - 0x1a67
  let mut v144: u8; // stack - 0x1a60
  let mut v145: [u8; 7]; // stack - 0x1a5f | stack - 0x1c38
  let mut v146: u8; // stack - 0x1a58 | stack - 0x1c31
  let mut v147: [u8; 7]; // stack - 0x1a57 | stack - 0x1c30
  let mut v148: u64; // d0 | stack - 0x1a50 | stack - 0x1cd8 | x10 | x8
  let mut v149: u64; // q0 | stack - 0x1a48 | stack - 0x1d08 | x8
  let mut v150: u64; // stack - 0x1a40 | stack - 0x1d10 | x12 | x8
  let mut v151: u64; // d0 | stack - 0x1a38 | stack - 0x1cf0 | x11 | x8
  let mut v152: u8; // stack - 0x1a30 | stack - 0x1c8c | w12 | w13
  let mut v153: [u8; 7]; // stack - 0x1a2f
  let mut v154: u8; // stack - 0x1a28
  let mut v155: [u8; 7]; // stack - 0x1a27 | stack - 0x1c18
  let mut v156: u8; // stack - 0x1a20 | stack - 0x1c11
  let mut v157: [u8; 7]; // stack - 0x1a1f | stack - 0x1c10
  let mut v158: u64; // d0 | stack - 0x1a18 | stack - 0x1cf8 | x8
  let mut v159: u64; // q0 | stack - 0x1a10 | stack - 0x1d28 | x8
  let mut v160: u64; // stack - 0x1a08 | stack - 0x1d30 | x12 | x8
  let mut v161: u64; // d0 | stack - 0x1a00 | stack - 0x1d18 | x8
  let mut v162: u8; // stack - 0x19f8 | stack - 0x1c90 | w14 | w8
  let mut v163: [u8; 7]; // stack - 0x19f7
  let mut v164: u8; // stack - 0x19f0
  let mut v165: [u8; 7]; // stack - 0x19ef | stack - 0x1bf8
  let mut v166: u8; // stack - 0x19e8 | stack - 0x1bf1
  let mut v167: [u8; 7]; // stack - 0x19e7 | stack - 0x1bf0
  let mut v168: u64; // d0 | stack - 0x19e0 | stack - 0x1d20 | x8
  let mut v169: u64; // q0 | stack - 0x19d8 | stack - 0x1d48 | x8 | x9
  let mut v170: u64; // stack - 0x19d0 | stack - 0x1d50 | x12 | x8
  let mut v171: u64; // d0 | stack - 0x19c8 | stack - 0x1d38 | x8
  let mut v172: u8; // stack - 0x19c0 | stack - 0x1c94 | w15 | w8
  let mut v173: [u8; 7]; // stack - 0x19bf
  let mut v174: u8; // stack - 0x19b8
  let mut v175: [u8; 7]; // stack - 0x19b7 | stack - 0x1bd8
  let mut v176: u8; // stack - 0x19b0 | stack - 0x1bd1
  let mut v177: [u8; 7]; // stack - 0x19af | stack - 0x1bd0
  let mut v178: u64; // d0 | stack - 0x19a8 | stack - 0x1d40 | x8
  let mut v179: u64; // q0 | stack - 0x19a0 | stack - 0x1d68 | x8 | x9
  let mut v180: u64; // stack - 0x1998 | stack - 0x1d70 | x11 | x8
  let mut v181: u64; // d0 | stack - 0x1990 | stack - 0x1d58 | x8
  let mut v182: u8; // stack - 0x1988 | stack - 0x1c98 | w16 | w8
  let mut v183: [u8; 7]; // stack - 0x1987
  let mut v184: u8; // stack - 0x1980
  let mut v185: [u8; 7]; // stack - 0x197f | stack - 0x1bb8
  let mut v186: u8; // stack - 0x1978 | stack - 0x1bb1
  let mut v187: [u8; 7]; // stack - 0x1977 | stack - 0x1bb0
  let mut v188: u64; // d0 | stack - 0x1970 | stack - 0x1d60 | x8
  let mut v189: u64; // q0 | stack - 0x1968 | stack - 0x1d78 | x8 | x9
  let mut v190: u64; // stack - 0x1960 | stack - 0x1d80 | x11 | x8
  let mut v191: u64; // d0 | stack - 0x1958 | stack - 0x1d88 | x0 | x8
  let mut v192: u8; // stack - 0x1950 | stack - 0x1c9c | w17 | w8
  let mut v193: [u8; 7]; // stack - 0x194f
  let mut v194: u8; // stack - 0x1948
  let mut v195: [u8; 7]; // stack - 0x1947 | stack - 0x1b98
  let mut v196: u8; // stack - 0x1940 | stack - 0x1b91
  let mut v197: [u8; 7]; // stack - 0x193f | stack - 0x1b90
  let mut v198: u64; // d0 | stack - 0x1938 | stack - 0x1d90 | x1 | x9
  let mut v199: u64; // q0 | stack - 0x1930 | stack - 0x1d98 | x8
  let mut v200: u64; // stack - 0x1928 | stack - 0x1da0 | x10 | x8
  let mut v201: *mut u64; // stack - 0x1920 | x1 | x21
  let mut v202: *mut u64; // stack - 0x1918 | x19
  let mut v203: [u8; 16]; // q0 | q1 | stack - 0x1910 | stack - 0x1b50
  let mut v204: [u8; 16]; // q0 | q1 | stack - 0x1900 | stack - 0x1b40
  let mut v205: u64; // stack - 0x18f0 | stack - 0x1cc0 | stack - 0x1dd0 | x0 | x26
  let mut v206: u32; // stack - 0x18e8 | stack - 0x1ca0 | stack - 0xe90 | w8
  let mut v207: u32; // stack - 0x18e4
  let mut v208: u32; // stack - 0x18e0
  let mut v209: u32; // stack - 0x18dc | stack - 0x1b78
  let mut v210: u32; // stack - 0x18d8 | stack - 0x1b74
  let mut v211: u32; // stack - 0x18d4 | stack - 0x1b70
  let mut v212: u64; // q0 | q1 | stack - 0x18d0 | stack - 0x1b6c
  let mut v213: u64; // stack - 0x18c8 | stack - 0x1ca8 | stack - 0x1dc0 | x0 | x24
  let mut v214: u64; // stack - 0x18c0 | stack - 0x1cb0 | stack - 0x1db8 | x1 | x25
  let mut v215: u64; // q0 | stack - 0x1888 | stack - 0x368
  let mut v216: u64; // d1 | stack - 0x1880 | stack - 0x360
  let mut v217: u64; // q1 | stack - 0x1878 | stack - 0x358
  let mut v218: u64; // d0 | d2 | stack - 0x1870 | stack - 0x350
  let mut v219: u64; // q0 | q2 | stack - 0x1868 | stack - 0x348
  let mut v220: u64; // d1 | d3 | stack - 0x1860 | stack - 0x340
  let mut v221: u64; // q1 | q3 | stack - 0x1858 | stack - 0x338
  let mut v222: u64; // d0 | stack - 0x1850 | stack - 0x330
  let mut v223: u64; // q0 | stack - 0x1848 | stack - 0x328
  let mut v224: u64; // d1 | stack - 0x1840 | stack - 0x320
  let mut v225: u64; // q1 | stack - 0x1838 | stack - 0x318
  let mut v226: u64; // d0 | d2 | stack - 0x1830 | stack - 0x310
  let mut v227: u64; // q0 | q2 | stack - 0x1828 | stack - 0x308
  let mut v228: u64; // d1 | d3 | stack - 0x1820 | stack - 0x300
  let mut v229: u64; // q1 | q3 | stack - 0x1818 | stack - 0x2f8
  let mut v230: u64; // d0 | stack - 0x1810 | stack - 0x2f0
  let mut v231: u64; // q0 | stack - 0x1808 | stack - 0x2e8
  let mut v232: u64; // d1 | stack - 0x1800 | stack - 0x2e0
  let mut v233: u64; // q1 | stack - 0x17f8 | stack - 0x2d8
  let mut v234: u64; // d0 | stack - 0x17f0 | stack - 0x2d0
  let mut v235: u64; // q0 | stack - 0x17e8 | stack - 0x2c8
  let mut v236: u64; // d1 | stack - 0x17e0 | stack - 0x2c0
  let mut v237: u64; // q1 | stack - 0x17d8 | stack - 0x2b8
  let mut v238: u64; // d0 | stack - 0x17d0 | stack - 0x2b0
  let mut v239: u64; // q0 | stack - 0x17c8 | stack - 0x2a8
  let mut v240: u64; // d1 | stack - 0x17c0 | stack - 0x2a0
  let mut v241: u64; // q1 | stack - 0x17b8 | stack - 0x298
  let mut v242: u64; // d0 | stack - 0x17b0 | stack - 0x290
  let mut v243: u64; // q0 | stack - 0x17a8 | stack - 0x288
  let mut v244: u64; // d1 | stack - 0x17a0 | stack - 0x280
  let mut v245: u64; // q1 | stack - 0x1798 | stack - 0x278
  let mut v246: u64; // d0 | stack - 0x1790 | stack - 0x270
  let mut v247: u64; // q0 | stack - 0x1788 | stack - 0x268
  let mut v248: u64; // d1 | stack - 0x1780 | stack - 0x260
  let mut v249: u64; // q1 | stack - 0x1778 | stack - 0x258
  let mut v250: u64; // d0 | d2 | stack - 0x1770 | stack - 0x250
  let mut v251: u64; // q0 | q2 | stack - 0x1768 | stack - 0x248
  let mut v252: u64; // d1 | d3 | stack - 0x1760 | stack - 0x240
  let mut v253: u64; // q1 | q3 | stack - 0x1758 | stack - 0x238
  let mut v254: u64; // d0 | stack - 0x1750 | stack - 0x230
  let mut v255: u64; // q0 | stack - 0x1748 | stack - 0x228
  let mut v256: u64; // d1 | stack - 0x1740 | stack - 0x220
  let mut v257: u64; // q1 | stack - 0x1738 | stack - 0x218
  let mut v258: u64; // d0 | d2 | stack - 0x1730 | stack - 0x210
  let mut v259: u64; // q0 | q2 | stack - 0x1728 | stack - 0x208
  let mut v260: u64; // d1 | d3 | stack - 0x1720 | stack - 0x200
  let mut v261: u64; // q1 | q3 | stack - 0x1718 | stack - 0x1f8
  let mut v262: u64; // d0 | stack - 0x1710 | stack - 0x1f0
  let mut v263: u64; // q0 | stack - 0x1708 | stack - 0x1e8
  let mut v264: u64; // d1 | stack - 0x1700 | stack - 0x1e0
  let mut v265: u64; // q1 | stack - 0x16f8 | stack - 0x1d8
  let mut v266: u64; // d0 | stack - 0x16f0 | stack - 0x1d0
  let mut v267: u64; // q0 | stack - 0x16e8 | stack - 0x1c8
  let mut v268: u64; // d1 | stack - 0x16e0 | stack - 0x1c0
  let mut v269: u64; // q1 | stack - 0x16d8 | stack - 0x1b8
  let mut v270: u64; // d0 | stack - 0x16d0 | stack - 0x1b0
  let mut v271: u64; // q0 | stack - 0x16c8 | stack - 0x1a8
  let mut v272: u64; // d1 | stack - 0x16c0 | stack - 0x1a0
  let mut v273: u64; // q1 | stack - 0x16b8 | stack - 0x198
  let mut v274: u64; // d0 | stack - 0x16b0 | stack - 0x190
  let mut v275: u64; // q0 | stack - 0x16a8 | stack - 0x188
  let mut v276: u64; // d1 | stack - 0x16a0 | stack - 0x180
  let mut v277: u64; // q1 | stack - 0x1698 | stack - 0x178
  let mut v278: u64; // d0 | stack - 0x1690 | stack - 0xe90
  let mut v279: u64; // q0 | stack - 0x1688 | stack - 0xe88
  let mut v280: u64; // d1 | stack - 0x1680 | stack - 0xe80
  let mut v281: u64; // q1 | stack - 0x1678 | stack - 0xe78
  let mut v282: u64; // d0 | d2 | stack - 0x1670 | stack - 0xe70
  let mut v283: u64; // q0 | q2 | stack - 0x1668 | stack - 0xe68
  let mut v284: u64; // d1 | d3 | stack - 0x1660 | stack - 0xe60
  let mut v285: u64; // q1 | q3 | stack - 0x1658 | stack - 0xe58
  let mut v286: u64; // d0 | stack - 0x1650 | stack - 0xe50
  let mut v287: u64; // q0 | stack - 0x1648 | stack - 0xe48
  let mut v288: u64; // d1 | stack - 0x1640 | stack - 0xe40
  let mut v289: u64; // q1 | stack - 0x1638 | stack - 0xe38
  let mut v290: u64; // d0 | stack - 0x1630 | stack - 0xe30
  let mut v291: u64; // q0 | stack - 0x1628 | stack - 0xe28
  let mut v292: u64; // d1 | stack - 0x1620 | stack - 0xe20
  let mut v293: u64; // q1 | stack - 0x1618 | stack - 0xe18
  let mut v294: u64; // d0 | stack - 0x1610 | stack - 0xe10
  let mut v295: u64; // q0 | stack - 0x1608 | stack - 0xe08
  let mut v296: u64; // d1 | stack - 0x1600 | stack - 0xe00
  let mut v297: u64; // q1 | stack - 0x15f8 | stack - 0xdf8
  let mut v298: u64; // d0 | stack - 0x15f0 | stack - 0xdf0
  let mut v299: u64; // q0 | stack - 0x15e8 | stack - 0xde8
  let mut v300: u64; // d1 | stack - 0x15e0 | stack - 0xde0
  let mut v301: u64; // q1 | stack - 0x15d8 | stack - 0xdd8
  let mut v302: u64; // d0 | stack - 0x15d0 | stack - 0xdd0
  let mut v303: u64; // q0 | stack - 0x15c8 | stack - 0xdc8
  let mut v304: u64; // d1 | stack - 0x15c0 | stack - 0xdc0
  let mut v305: u64; // q1 | stack - 0x15b8 | stack - 0xdb8
  let mut v306: u64; // d0 | stack - 0x15b0 | stack - 0xdb0
  let mut v307: u64; // q0 | stack - 0x15a8 | stack - 0xda8
  let mut v308: u64; // d1 | stack - 0x15a0 | stack - 0xda0
  let mut v309: u64; // q1 | stack - 0x1598 | stack - 0xd98
  let mut v310: u8; // stack - 0x1590 | w8
  let mut v311: u64; // d0 | stack - 0x158f | stack - 0x170
  let mut v312: u64; // q0 | stack - 0x1587 | stack - 0x168
  let mut v313: u64; // d1 | stack - 0x157f | stack - 0x160
  let mut v314: u64; // q1 | stack - 0x1577 | stack - 0x158
  let mut v315: u64; // d0 | d3 | stack - 0x150 | stack - 0x156f
  let mut v316: u64; // q0 | q3 | stack - 0x148 | stack - 0x1567
  let mut v317: u64; // d1 | d4 | stack - 0x140 | stack - 0x155f
  let mut v318: u64; // q1 | q4 | stack - 0x138 | stack - 0x1557
  let mut v319: u64; // d0 | stack - 0x130 | stack - 0x154f
  let mut v320: u64; // q0 | stack - 0x128 | stack - 0x1547
  let mut v321: u64; // d1 | stack - 0x120 | stack - 0x153f
  let mut v322: u64; // q1 | stack - 0x118 | stack - 0x1537
  let mut v323: u64; // d0 | stack - 0x110 | stack - 0x152f
  let mut v324: u64; // q0 | stack - 0x1527
  let mut v325: u64; // d1 | stack - 0x100 | stack - 0x151f
  let mut v326: u64; // q1 | stack - 0x1517
  let mut v327: u64; // d0 | stack - 0x150f
  let mut v328: u64; // q0 | stack - 0x1507
  let mut v329: u64; // d1 | stack - 0x14ff
  let mut v330: u64; // q1 | stack - 0x14f7
  let mut v331: u64; // d0 | stack - 0x14ef
  let mut v332: u64; // q0 | stack - 0x14e7
  let mut v333: u64; // d1 | stack - 0x14df
  let mut v334: u64; // q1 | stack - 0x14d7
  let mut v335: u64; // d0 | stack - 0x14cf
  let mut v336: u64; // q0 | stack - 0x14c7
  let mut v337: u64; // d1 | stack - 0x14bf
  let mut v338: u64; // q1 | stack - 0x14b7
  let mut v339: u64; // d0 | stack - 0x14af
  let mut v340: [u8; 7]; // stack - 0x14a7 | stack - 0x88
  let mut v341: u8; // stack - 0x14a0 | stack - 0x81
  let mut v342: [u8; 15]; // stack - 0x149f
  let mut v343: u64; // stack - 0x1060
  let mut v344: i64; // stack - 0xec8 | x0
  let mut v345: u64; // q1 | stack - 0xea8
  let mut v346: [u8; 16]; // q2 | stack - 0xea0
  let mut v347: u32; // stack - 0xe8c
  let mut v348: u32; // stack - 0xe88
  let mut v349: u32; // stack - 0x1bb1 | stack - 0x1bd1 | stack - 0x1bf1 | stack - 0x1c11 | stack - 0x1c31 | stack - 0x1c51 | stack - 0xe81 | stack - 0xe84
  let mut v350: u32; // stack - 0xe80
  let mut v351: u32; // stack - 0xe7c
  let mut v352: u64; // d0 | q0 | q1 | ram 0x1073976c8 | stack - 0x1678 | stack - 0xe78
  let mut v353: *mut u8; // stack - 0xe70
  let mut v354: u64; // d0 | q0 | q1 | q2 | ram 0x1073974e0 | stack - 0x1668 | stack - 0xe68 | stack - 0xea8
  let mut v355: [u8; 16]; // q0 | q2 | ram 0x1073974e8 | stack - 0xe60 | stack - 0xea0
  let mut v356: u64; // d0 | stack - 0x1650 | stack - 0xe50
  let mut v357: u64; // d0 | q0 | ram 0x10829c088 | stack - 0x1648 | stack - 0xe48
  let mut v358: u64; // d1 | stack - 0x1640 | stack - 0xe40
  let mut v359: *mut *mut *mut u64; // stack - 0xe38 | x9
  let mut v360: [u8; 16]; // d0 | q0 | q2 | stack - 0xe30
  let mut v361: [u8; 16]; // d1 | q1 | q3 | stack - 0xe20
  let mut v362: u64; // d0 | stack - 0x1610 | stack - 0xe10
  let mut v363: u64; // q0 | stack - 0x1608 | stack - 0xe08
  let mut v364: u64; // d1 | stack - 0x1600 | stack - 0xe00
  let mut v365: u64; // q1 | stack - 0x15f8 | stack - 0xdf8
  let mut v366: u64; // d0 | stack - 0x15f0 | stack - 0xdf0
  let mut v367: u64; // q0 | stack - 0x15e8 | stack - 0xde8
  let mut v368: u64; // d1 | stack - 0x15e0 | stack - 0xde0
  let mut v369: u64; // q1 | stack - 0x15d8 | stack - 0xdd8
  let mut v370: u64; // d0 | stack - 0x15d0 | stack - 0xdd0
  let mut v371: u64; // q0 | stack - 0x15c8 | stack - 0xdc8
  let mut v372: u64; // d1 | stack - 0x15c0 | stack - 0xdc0
  let mut v373: u64; // q1 | stack - 0x15b8 | stack - 0xdb8
  let mut v374: u64; // d0 | stack - 0x15b0 | stack - 0xdb0
  let mut v375: u64; // q0 | stack - 0x15a8 | stack - 0xda8
  let mut v376: u64; // d1 | stack - 0x15a0 | stack - 0xda0
  let mut v377: u64; // q1 | stack - 0x1598 | stack - 0xd98
  let mut v378: u64; // q0 | stack - 0x4c8
  let mut v379: u64; // d1 | stack - 0x4c0
  let mut v380: u64; // q1 | stack - 0x4b8
  let mut v381: u64; // d0 | stack - 0x1a88 | stack - 0x4b0
  let mut v382: u64; // q0 | stack - 0x1a80 | stack - 0x4a8
  let mut v383: u64; // stack - 0x1a78 | stack - 0x4a0 | x12
  let mut v384: u64; // q0 | stack - 0x488
  let mut v385: u64; // d1 | stack - 0x480
  let mut v386: u64; // q1 | stack - 0x478
  let mut v387: u64; // d0 | stack - 0x1a50 | stack - 0x470
  let mut v388: u64; // q0 | stack - 0x1a48 | stack - 0x468
  let mut v389: u64; // stack - 0x1a40 | stack - 0x460 | x12
  let mut v390: u64; // q0 | stack - 0x448
  let mut v391: u64; // d1 | stack - 0x440
  let mut v392: u64; // q1 | stack - 0x438
  let mut v393: u64; // d0 | stack - 0x1a18 | stack - 0x430
  let mut v394: u64; // q0 | stack - 0x1a10 | stack - 0x428
  let mut v395: u64; // stack - 0x1a08 | stack - 0x420 | x12
  let mut v396: u64; // q0 | stack - 0x408
  let mut v397: u64; // d1 | stack - 0x400
  let mut v398: u64; // q1 | stack - 0x3f8
  let mut v399: u64; // d0 | stack - 0x19e0 | stack - 0x3f0
  let mut v400: u64; // q0 | stack - 0x19d8 | stack - 0x3e8
  let mut v401: u64; // stack - 0x19d0 | stack - 0x3e0 | x12
  let mut v402: *mut u64; // stack - 0x3c8
  let mut v403: *mut *mut u64; // stack - 0x1b00 | stack - 0x3c0 | x10
  let mut v404: u64; // q0 | stack - 0x3a8
  let mut v405: u64; // d1 | stack - 0x3a0
  let mut v406: u64; // q1 | stack - 0x18d0 | stack - 0x398
  let mut v407: [u8; 16]; // q1 | stack - 0x1900 | stack - 0x380
  let mut v408: u64; // q0 | stack - 0x1888 | stack - 0x368
  let mut v409: u64; // d1 | stack - 0x1880 | stack - 0x360
  let mut v410: u64; // q1 | stack - 0x1878 | stack - 0x358
  let mut v411: u64; // d0 | d2 | stack - 0x1870 | stack - 0x1970 | stack - 0x350
  let mut v412: u64; // q0 | q2 | stack - 0x1868 | stack - 0x1968 | stack - 0x348
  let mut v413: u64; // d1 | d3 | stack - 0x1860 | stack - 0x1960 | stack - 0x340 | x11
  let mut v414: u64; // q1 | q3 | stack - 0x1858 | stack - 0x338
  let mut v415: u64; // d0 | stack - 0x1850 | stack - 0x330
  let mut v416: u64; // q0 | stack - 0x1848 | stack - 0x328
  let mut v417: u64; // d1 | stack - 0x1840 | stack - 0x320
  let mut v418: u64; // q1 | stack - 0x1838 | stack - 0x318
  let mut v419: u64; // d0 | d2 | stack - 0x1830 | stack - 0x310
  let mut v420: u64; // q0 | q2 | stack - 0x1828 | stack - 0x308
  let mut v421: u64; // d1 | d3 | stack - 0x1820 | stack - 0x300
  let mut v422: u64; // q1 | q3 | stack - 0x1818 | stack - 0x2f8
  let mut v423: u64; // d0 | stack - 0x1810 | stack - 0x2f0
  let mut v424: u64; // q0 | stack - 0x1808 | stack - 0x2e8
  let mut v425: u64; // d1 | stack - 0x1800 | stack - 0x2e0
  let mut v426: u64; // q1 | stack - 0x17f8 | stack - 0x2d8
  let mut v427: u64; // d0 | stack - 0x17f0 | stack - 0x2d0
  let mut v428: u64; // q0 | stack - 0x17e8 | stack - 0x2c8
  let mut v429: u64; // d1 | stack - 0x17e0 | stack - 0x2c0
  let mut v430: u64; // q1 | stack - 0x17d8 | stack - 0x2b8
  let mut v431: u64; // d0 | stack - 0x17d0 | stack - 0x2b0
  let mut v432: u64; // q0 | stack - 0x17c8 | stack - 0x2a8
  let mut v433: u64; // d1 | stack - 0x17c0 | stack - 0x2a0
  let mut v434: u64; // q1 | stack - 0x17b8 | stack - 0x298
  let mut v435: u64; // d0 | stack - 0x17b0 | stack - 0x290
  let mut v436: u64; // q0 | stack - 0x17a8 | stack - 0x288
  let mut v437: u64; // d1 | stack - 0x17a0 | stack - 0x280
  let mut v438: u64; // q1 | stack - 0x1798 | stack - 0x278
  let mut v439: u64; // q0 | stack - 0x1788 | stack - 0x268
  let mut v440: u64; // d1 | stack - 0x1780 | stack - 0x260
  let mut v441: u64; // q1 | stack - 0x1778 | stack - 0x258
  let mut v442: u64; // d0 | d2 | stack - 0x1770 | stack - 0x1938 | stack - 0x250
  let mut v443: u64; // q0 | q2 | stack - 0x1768 | stack - 0x1930 | stack - 0x248
  let mut v444: u64; // d1 | d3 | stack - 0x1760 | stack - 0x1928 | stack - 0x240 | x10
  let mut v445: u64; // q1 | q3 | stack - 0x1758 | stack - 0x238
  let mut v446: u64; // d0 | stack - 0x1750 | stack - 0x230
  let mut v447: u64; // q0 | stack - 0x1748 | stack - 0x228
  let mut v448: u64; // d1 | stack - 0x1740 | stack - 0x220
  let mut v449: u64; // q1 | stack - 0x1738 | stack - 0x218
  let mut v450: u64; // d0 | d2 | stack - 0x1730 | stack - 0x210
  let mut v451: u64; // q0 | q2 | stack - 0x1728 | stack - 0x208
  let mut v452: u64; // d1 | d3 | stack - 0x1720 | stack - 0x200
  let mut v453: u64; // q1 | q3 | stack - 0x1718 | stack - 0x1f8
  let mut v454: u64; // d0 | stack - 0x1710 | stack - 0x1f0
  let mut v455: u64; // q0 | stack - 0x1708 | stack - 0x1e8
  let mut v456: u64; // d1 | stack - 0x1700 | stack - 0x1e0
  let mut v457: u64; // q1 | stack - 0x16f8 | stack - 0x1d8
  let mut v458: u64; // d0 | stack - 0x16f0 | stack - 0x1d0
  let mut v459: u64; // q0 | stack - 0x16e8 | stack - 0x1c8
  let mut v460: u64; // d1 | stack - 0x16e0 | stack - 0x1c0
  let mut v461: u64; // q1 | stack - 0x16d8 | stack - 0x1b8
  let mut v462: u64; // d0 | stack - 0x16d0 | stack - 0x1b0
  let mut v463: u64; // q0 | stack - 0x16c8 | stack - 0x1a8
  let mut v464: u64; // d1 | stack - 0x16c0 | stack - 0x1a0
  let mut v465: u64; // q1 | stack - 0x16b8 | stack - 0x198
  let mut v466: u64; // d0 | stack - 0x16b0 | stack - 0x190
  let mut v467: u64; // q0 | stack - 0x16a8 | stack - 0x188
  let mut v468: u64; // d1 | stack - 0x16a0 | stack - 0x180
  let mut v469: u64; // q1 | stack - 0x1698 | stack - 0x178
  let mut v470: u64; // q0 | stack - 0x168
  let mut v471: u64; // d1 | stack - 0x160
  let mut v472: u64; // q1 | stack - 0x158
  let mut v473: u64; // d0 | d3 | stack - 0x150 | stack - 0x19a8
  let mut v474: u64; // q0 | q3 | stack - 0x148 | stack - 0x19a0
  let mut v475: u64; // d1 | d4 | stack - 0x140 | stack - 0x1998 | x11
  let mut v476: u64; // q1 | q4 | stack - 0x138
  let mut v477: u64; // d0 | stack - 0x130
  let mut v478: u64; // q0 | stack - 0x128
  let mut v479: u64; // d1 | stack - 0x120
  let mut v480: u64; // q1 | stack - 0x118
  let mut v481: u64; // d0 | stack - 0x110
  let mut v482: [u8; 7]; // stack - 0x108
  let mut v483: u8; // stack - 0x101
  let mut v484: u64; // d1 | stack - 0x100
  let mut v485: [u8; 7]; // stack - 0xf8
  let mut v486: u8; // stack - 0xf1
  let mut v487: [u8; 7]; // stack - 0xf0
  let mut v488: u8; // stack - 0xe9
  let mut v489: [u8; 7]; // stack - 0xe8
  let mut v490: u8; // stack - 0xe1
  let mut v491: [u8; 7]; // stack - 0xe0
  let mut v492: u8; // stack - 0xd9
  let mut v493: [u8; 7]; // stack - 0xd8
  let mut v494: u8; // stack - 0xd1
  let mut v495: [u8; 7]; // stack - 0xd0
  let mut v496: u8; // stack - 0xc9
  let mut v497: [u8; 7]; // stack - 0xc8
  let mut v498: u8; // stack - 0xc1
  let mut v499: [u8; 7]; // stack - 0xc0
  let mut v500: u8; // stack - 0xb9
  let mut v501: [u8; 7]; // stack - 0xb8
  let mut v502: u8; // stack - 0xb1
  let mut v503: [u8; 7]; // stack - 0xb0
  let mut v504: u8; // stack - 0xa9
  let mut v505: [u8; 7]; // stack - 0xa8
  let mut v506: u8; // stack - 0xa1
  let mut v507: [u8; 7]; // stack - 0xa0
  let mut v508: u8; // stack - 0x99
  let mut v509: [u8; 7]; // stack - 0x98
  let mut v510: u8; // stack - 0x91
  let mut v511: [u8; 7]; // stack - 0x90
  let mut v512: u8; // stack - 0x89
  let mut v513: [u8; 7]; // stack - 0x88
  let mut v514: u8; // stack - 0x81
  let mut v515: [u8; 7]; // stack - 0x80
  let mut v516: u64; // q0 | stack - 0x79
  
  v343 = 0;
  if *(&mut a2[0x81] as *mut u8) == 0xff {
// label_103ac3b34:
    *a0 = 0;
    return;
  }
  v14 = &mut a2[0x8a];
  v37 = a2[0x84] + (*((a2[0x85] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0);
  (**((a2[0x85] + 0x18) as *mut *mut *const ()))(&mut v12,v37 + 0x10);
  if CONCAT44(v349,v348) != -0x7babe41b2c9fd493 || CONCAT44(v347,v12) != 0xdb499d545873524 {
    if dat_109a3e0f8 != 0 {
      v15 = &mut v14;
      v121 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v16 = 0;
      v356 = 0x1e;
      v359 = &mut v15;
      v358 = 0x1093b9bd1;
      v347 = 0;
      v12 = 0;
      v349 = 1;
      v348 = 0x829c294;
      v351 = ((dat_1073976c0 as u64) >> 0x20) as u32;
      v350 = dat_1073976c0 as u32;
      v352 = dat_1073976c8;
      v353 = _crates_delta_common_src_thread_formatter_rs_;
      v354 = dat_1073974e0;
      v355._8_8_ = _delta_common::thread_formatterunexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_ as u64;
      v355._0_8_ = dat_1073974e8;
      v357 = dat_10829c088;
      v360._8_8_ = 0x109766d00;
      v360._0_8_ = &mut v16 as u64;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v17,&mut v12);
    }
    /* kuna: unstructured goto to label_103ac3b34 */ panic!("kuna: unstructured goto to label_103ac3b34");
  }
  v13 = core::ptr::null_mut__;
  v83 = 0x8 as *mut u64;
  v84 = core::ptr::null_mut__;
  v35 = *((v37 + 0x70) as *mut u8) != 0xff;
  if v35 {
    v38 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapmNtCs7898a2wKblg_16terminal_display16TerminalStyleRowE7changesCs5yj3heXl1W2_12delta_common(v37 + 0x68,a3);
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    *v83 = v38;
  }
  v84 = (v35 as u64) as *mut *mut u64;
  if *((v37 + 0x90) as *mut u8) != 0xff {
    v38 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapmNtCs7898a2wKblg_16terminal_display16TerminalStyleRowE7changesCs5yj3heXl1W2_12delta_common(v37 + 0x88,a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  if *((v37 + 0xb0) as *mut u8) != 0xff {
    v38 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v37 + 0xa8,a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  if *((v37 + 0x30) as *mut u8) != 0xff {
    v38 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v37 + 0x28,a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  if *((v37 + 0x50) as *mut u8) != 0xff {
    v38 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v37 + 0x48,a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  if *((v37 + 0xd0) as *mut u8) != 0xff {
    v38 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v37 + 200,a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  if *((v37 + 0x130) as *mut u8) != 0xff {
    v38 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v37 + 0x128,a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  if *(&mut a2[0x87] as *mut u8) != 0xff {
    v38 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x86],a3);
    v10 = v84;
    if v84 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v13);
    }
    v83[v10 as i64] = v38;
    v84 = (v10 as i64 + 1) as *mut *mut u64;
  }
  v1 = *((v37 + 0x70) as *mut u8);
  if v1 != 0xff { // branch-flip
    v81 = *((v37 + 0x68) as *mut u64);
    v53 = *((v37 + 0x71) as *mut [u8; 16]);
    v348 = SUB164(v53,8);
    v347 = SUB164(v53,4);
    v12 = SUB164(v53,0);
    v38 = *((v37 + 0x80) as *mut u64);
    v351._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
    v350 = ((v38 as u64) >> 8) as u32;
    v349._0_3_ = SUB163(v53,0xc);
    v349._3_1_ = v38 as u8;
    v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v80 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v42 = *v40 as *mut u64;
    v43 = *v42;
    *v42 = v43 + 1;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v78 = *v40;
    v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v77 = *v40;
    v2._12_4_ = v349;
    v2._0_12_ = SUB1612(v53,0);
    v86 = SUB167(v2._0_16_,8);
    v85 = SUB168(v53,0);
    v88 = ((v38 as u64) >> 8) as [u8; 7];
    v45 = *((v37 + 0x90) as *mut u8);
    v87 = v349._3_1_;
    if v45 == 0xff {
      /* kuna: unstructured goto to label_103ac3b48 */ panic!("kuna: unstructured goto to label_103ac3b48");
    }
// label_103ac3734:
    v74 = *((v37 + 0x88) as *mut u64);
    v53 = *((v37 + 0x91) as *mut [u8; 16]);
    v348 = SUB164(v53,8);
    v347 = SUB164(v53,4);
    v12 = SUB164(v53,0);
    v38 = *((v37 + 0xa0) as *mut u64);
    v351._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
    v350 = ((v38 as u64) >> 8) as u32;
    v349._0_3_ = SUB163(v53,0xc);
    v349._3_1_ = v38 as u8;
    v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v79 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v42 = *v40 as *mut u64;
    v43 = *v42;
    *v42 = v43 + 1;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v73 = *v40;
    v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v72 = *v40;
    v3._12_4_ = v349;
    v3._0_12_ = SUB1612(v53,0);
    v90 = SUB167(v3._0_16_,8);
    v89 = SUB168(v53,0);
    v92 = ((v38 as u64) >> 8) as [u8; 7];
    v44 = *((v37 + 0xb0) as *mut u8);
    v91 = v349._3_1_;
    if v44 == 0xff {
      /* kuna: unstructured goto to label_103ac3b54 */ panic!("kuna: unstructured goto to label_103ac3b54");
    }
// label_103ac37c0:
    v76 = *((v37 + 0xa8) as *mut u64);
    v53 = *((v37 + 0xb1) as *mut [u8; 16]);
    v348 = SUB164(v53,8);
    v347 = SUB164(v53,4);
    v12 = SUB164(v53,0);
    v38 = *((v37 + 0xc0) as *mut u64);
    v351._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
    v350 = ((v38 as u64) >> 8) as u32;
    v349._0_3_ = SUB163(v53,0xc);
    v349._3_1_ = v38 as u8;
    v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v75 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v42 = *v40 as *mut u64;
    v43 = *v42;
    *v42 = v43 + 1;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v69 = *v40;
    v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v68 = *v40;
    v4._12_4_ = v349;
    v4._0_12_ = SUB1612(v53,0);
    v94 = SUB167(v4._0_16_,8);
    v93 = SUB168(v53,0);
    v96 = ((v38 as u64) >> 8) as [u8; 7];
    v46 = *((v37 + 0x30) as *mut u8);
    v95 = v349._3_1_;
    if v46 == 0xff {
      /* kuna: unstructured goto to label_103ac3b64 */ panic!("kuna: unstructured goto to label_103ac3b64");
    }
// label_103ac3854:
    v71 = *((v37 + 0x28) as *mut u64);
    v53 = *((v37 + 0x31) as *mut [u8; 16]);
    v348 = SUB164(v53,8);
    v347 = SUB164(v53,4);
    v12 = SUB164(v53,0);
    v38 = *((v37 + 0x40) as *mut u64);
    v351._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
    v350 = ((v38 as u64) >> 8) as u32;
    v349._0_3_ = SUB163(v53,0xc);
    v349._3_1_ = v38 as u8;
    v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v70 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v42 = *v40 as *mut u64;
    v43 = *v42;
    *v42 = v43 + 1;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v65 = *v40;
    v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v64 = *v40;
    v5._12_4_ = v349;
    v5._0_12_ = SUB1612(v53,0);
    v98 = SUB167(v5._0_16_,8);
    v97 = SUB168(v53,0);
    v100 = ((v38 as u64) >> 8) as [u8; 7];
    v47 = *((v37 + 0x50) as *mut u8);
    v99 = v349._3_1_;
    if v47 != 0xff {
      /* kuna: unstructured goto to label_103ac38e0 */ panic!("kuna: unstructured goto to label_103ac38e0");
    }
// label_103ac3b70:
    v48 = *((v37 + 0xd0) as *mut u8);
    if v48 == 0xff {
      /* kuna: unstructured goto to label_103ac3b80 */ panic!("kuna: unstructured goto to label_103ac3b80");
    }
// label_103ac3970:
    v63 = *((v37 + 200) as *mut u64);
    v53 = *((v37 + 0xd1) as *mut [u8; 16]);
    v348 = SUB164(v53,8);
    v347 = SUB164(v53,4);
    v12 = SUB164(v53,0);
    v38 = *((v37 + 0xe0) as *mut u64);
    v351._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
    v350 = ((v38 as u64) >> 8) as u32;
    v349._0_3_ = SUB163(v53,0xc);
    v349._3_1_ = v38 as u8;
    v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v62 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v42 = *v40 as *mut u64;
    v43 = *v42;
    *v42 = v43 + 1;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v59 = *v40;
    v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v58 = *v40;
    v7._12_4_ = v349;
    v7._0_12_ = SUB1612(v53,0);
    v106 = SUB167(v7._0_16_,8);
    v105 = SUB168(v53,0);
    v108 = ((v38 as u64) >> 8) as [u8; 7];
    v49 = *((v37 + 0x130) as *mut u8);
    v107 = v349._3_1_;
    if v49 != 0xff {
// label_103ac3a04:
      v57 = *((v37 + 0x128) as *mut u64);
      v351._0_3_ = ((*((v37 + 0x140) as *mut u64) as u64) >> 0x28) as [u8; 3];
      v350 = ((*((v37 + 0x140) as *mut u64) as u64) >> 8) as u32;
      v53 = *((v37 + 0x131) as *mut [u8; 16]);
      v349 = SUB164(v53,0xc);
      v11 = v349;
      v348 = SUB164(v53,8);
      v347 = SUB164(v53,4);
      v12 = SUB164(v53,0);
      v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
      v41 = *v40 as *mut i64;
      v36 = *v41;
      *v41 = v36 + 1;
      if v36 < 0 {
        (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
        return;
      }
      v56 = *v40;
      v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
      v42 = *v40 as *mut u64;
      v43 = *v42;
      *v42 = v43 + 1;
      if 0xffffffffffffffff <= v43 {
        (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
        return;
      }
      v55 = *v40;
      v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
      v41 = *v40 as *mut i64;
      v36 = *v41;
      *v41 = v36 + 1;
      if v36 < 0 {
        (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
        return;
      }
      v54 = *v40;
      v110 = SUB167(v53,8);
      v109 = SUB168(v53,0);
      v349._3_1_ = SUB161(v53,0xf);
      v112 = (CONCAT35(v351 as [u8; 3],CONCAT41(v350,v349._3_1_)) >> 8) as [u8; 7];
      v111 = v349._3_1_;
      v349 = v11;
    }
  }
  else {
    v45 = *((v37 + 0x90) as *mut u8);
    if v45 != 0xff {
      /* kuna: unstructured goto to label_103ac3734 */ panic!("kuna: unstructured goto to label_103ac3734");
    }
// label_103ac3b48:
    v44 = *((v37 + 0xb0) as *mut u8);
    if v44 != 0xff {
      /* kuna: unstructured goto to label_103ac37c0 */ panic!("kuna: unstructured goto to label_103ac37c0");
    }
// label_103ac3b54:
    v46 = *((v37 + 0x30) as *mut u8);
    if v46 != 0xff {
      /* kuna: unstructured goto to label_103ac3854 */ panic!("kuna: unstructured goto to label_103ac3854");
    }
// label_103ac3b64:
    v47 = *((v37 + 0x50) as *mut u8);
    if v47 == 0xff {
      /* kuna: unstructured goto to label_103ac3b70 */ panic!("kuna: unstructured goto to label_103ac3b70");
    }
// label_103ac38e0:
    v67 = *((v37 + 0x48) as *mut u64);
    v53 = *((v37 + 0x51) as *mut [u8; 16]);
    v348 = SUB164(v53,8);
    v347 = SUB164(v53,4);
    v12 = SUB164(v53,0);
    v38 = *((v37 + 0x60) as *mut u64);
    v351._0_3_ = ((v38 as u64) >> 0x28) as [u8; 3];
    v350 = ((v38 as u64) >> 8) as u32;
    v349._0_3_ = SUB163(v53,0xc);
    v349._3_1_ = v38 as u8;
    v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v66 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v42 = *v40 as *mut u64;
    v43 = *v42;
    *v42 = v43 + 1;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v61 = *v40;
    v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v36 = *v41;
    *v41 = v36 + 1;
    if v36 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
      return;
    }
    v60 = *v40;
    v6._12_4_ = v349;
    v6._0_12_ = SUB1612(v53,0);
    v102 = SUB167(v6._0_16_,8);
    v101 = SUB168(v53,0);
    v104 = ((v38 as u64) >> 8) as [u8; 7];
    v48 = *((v37 + 0xd0) as *mut u8);
    v103 = v349._3_1_;
    if v48 != 0xff {
      /* kuna: unstructured goto to label_103ac3970 */ panic!("kuna: unstructured goto to label_103ac3970");
    }
// label_103ac3b80:
    v49 = *((v37 + 0x130) as *mut u8);
    if v49 != 0xff {
      /* kuna: unstructured goto to label_103ac3a04 */ panic!("kuna: unstructured goto to label_103ac3a04");
    }
  }
  if *((v37 + 0x150) as *mut i32) != 0 { // branch-flip
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v12,v37 + 0x150);
    v82 = v12;
    v113 = CONCAT44(v348,v347);
    v114 = v349;
    v117 = v352;
    v116 = v351;
    v115 = v350;
  }
  else {
    v82 = 0;
  }
  v53 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 as i64 + 0x28,*((a1 as i64 + 0x28) as *mut u32),*((a1 as i64 + 0x2c) as *mut u32));
  if (SUB168(v53,0) == 0 || ((**((SUB168(v53,8) + 0x18) as *mut *mut *const ()))(&mut v12), !(CONCAT44(v349,v348) == -0x7c2c26d3be020798 && CONCAT44(v347,v12) == -0x5a737e72ff623c4f))) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10829c38b,4,0x10829c400,0x36,0x109763a70); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v53 = __RNvMNtCs8Xwf1g8Uyxg_8tools_ui22thread_terminal_layoutNtB2_20ThreadTerminalLayout19terminal_controller(SUB168(v53,0),v37 + 0x10);
  if *((v37 + 0x10) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v37 + 0x10);
    v38 = CONCAT44(v347,v12);
    v8._4_4_ = v349;
    v8._0_4_ = v348;
    v8._8_4_ = v350;
    v8._12_4_ = v351;
  }
  else {
    v38 = 0xffffffffffffffff;
  }
  v39 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x80],a3);
  v3._0_16_ = *(&mut a2[0x80] as *mut [u8; 16]);
  v51 = *(*(&mut a2[0x82] as *mut [u8; 16]) as *mut u64);
  v352 = a2[0x83];
  v2._0_16_ = *(&mut a2[0x82] as *mut [u8; 16]);
  v349 = SUB164(v3._0_16_,0xc);
  v348 = SUB164(v3._0_16_,8);
  v347 = SUB164(v3._0_16_,4);
  v12 = SUB164(v3._0_16_,0);
  v351 = ((v51 as u64) >> 0x20) as u32;
  v350 = v51 as u32;
  v40 = *((a3 as i64 + 0x10) as *mut *mut u64);
  v41 = *v40 as *mut i64;
  v37 = *v41;
  *v41 = v37 + 1;
  if 0 <= v37 {
    v51 = *v40;
    v40 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v41 = *v40 as *mut i64;
    v37 = *v41;
    *v41 = v37 + 1;
    if v37 != -1 {
      v50 = *v40;
      v40 = *((a3 as i64 + 0x20) as *mut *mut u64);
      v41 = *v40 as *mut i64;
      v37 = *v41;
      *v41 = v37 + 1;
      if 0 <= v37 {
        v52 = *v40;
        v119._0_16_ = v3._0_16_;
        v120._0_16_ = v2._0_16_;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,(a1 as i64 + 0x28) as *mut u32);
        v131 = v81;
        v139 = v78;
        v140 = v77;
        v141 = v74;
        v149 = v73;
        v150 = v72;
        v134 = ((v85 as u64) >> 0x38) as u8;
        v133 = v85 as [u8; 7];
        v135 = v86;
        v137 = v88;
        v136 = v87;
        v144 = ((v89 as u64) >> 0x38) as u8;
        v143 = v89 as [u8; 7];
        v145 = v90;
        v147 = v92;
        v146 = v91;
        v154 = ((v93 as u64) >> 0x38) as u8;
        v153 = v93 as [u8; 7];
        v155 = v94;
        v164 = ((v97 as u64) >> 0x38) as u8;
        v163 = v97 as [u8; 7];
        v165 = v98;
        v174 = ((v101 as u64) >> 0x38) as u8;
        v173 = v101 as [u8; 7];
        v175 = v102;
        v184 = ((v105 as u64) >> 0x38) as u8;
        v183 = v105 as [u8; 7];
        v185 = v106;
        v194 = ((v109 as u64) >> 0x38) as u8;
        v193 = v109 as [u8; 7];
        v195 = v110;
        v211 = v116;
        v212 = v117;
        v208 = ((v113 as u64) >> 0x20) as u32;
        v207 = v113 as u32;
        v210 = v115;
        v209 = v114;
        v122 = v84;
        v138 = v80;
        v148 = v79;
        v151 = v76;
        v15 = v13;
        v121 = v83 as *mut *const ();
        v22 = v119._0_8_;
        v125 = v119._8_8_;
        v126 = v120._0_8_;
        v127 = v120._8_8_;
        v123 = v8._0_8_;
        v124 = v8._8_8_;
        v157 = v96;
        v156 = v95;
        v158 = v75;
        v159 = v69;
        v160 = v68;
        v161 = v71;
        v167 = v100;
        v166 = v99;
        v168 = v70;
        v169 = v65;
        v170 = v64;
        v171 = v67;
        v177 = v104;
        v176 = v103;
        v178 = v66;
        v179 = v61;
        v180 = v60;
        v181 = v63;
        v187 = v108;
        v186 = v107;
        v188 = v62;
        v189 = v59;
        v190 = v58;
        v191 = v57;
        v197 = v112;
        v196 = v111;
        v198 = v56;
        v199 = v55;
        v200 = v54;
        v204._0_16_ = v118._0_16_;
        v203._0_16_ = v18._0_16_;
        v205 = v39;
        v206 = v82;
        *((a4 as i64 + 0x568) as *mut i64) = *((a4 as i64 + 0x568) as *mut i64) + 1;
        v34 = v38;
        v128 = v51;
        v129 = v50;
        v130 = v52;
        v132 = v1;
        v142 = v45;
        v152 = v44;
        v162 = v46;
        v172 = v47;
        v182 = v48;
        v192 = v49;
        v201 = a2;
        v202 = &mut a2[0x8a];
        v213 = SUB168(v53,0);
        v214 = SUB168(v53,8);
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatter17TerminalFormatterECs5yj3heXl1W2_12delta_common(v19,a4 as i64 + 0x28);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v19);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v21,v19);
        v238 = a2[0x18];
        v239 = a2[0x19];
        v240 = a2[0x1a];
        v241 = a2[0x1b];
        v242 = a2[0x1c];
        v243 = a2[0x1d];
        v244 = a2[0x1e];
        v245 = a2[0x1f];
        v230 = a2[0x10];
        v231 = a2[0x11];
        v232 = a2[0x12];
        v233 = a2[0x13];
        v234 = a2[0x14];
        v235 = a2[0x15];
        v236 = a2[0x16];
        v237 = a2[0x17];
        v16 = *a2;
        v215 = a2[1];
        v216 = a2[2];
        v217 = a2[3];
        v218 = a2[4];
        v219 = a2[5];
        v220 = a2[6];
        v221 = a2[7];
        v222 = a2[8];
        v223 = a2[9];
        v224 = a2[10];
        v225 = a2[0xb];
        v226 = a2[0xc];
        v227 = a2[0xd];
        v228 = a2[0xe];
        v229 = a2[0xf];
        v270 = a2[0x38];
        v271 = a2[0x39];
        v272 = a2[0x3a];
        v273 = a2[0x3b];
        v274 = a2[0x3c];
        v275 = a2[0x3d];
        v276 = a2[0x3e];
        v277 = a2[0x3f];
        v262 = a2[0x30];
        v263 = a2[0x31];
        v264 = a2[0x32];
        v265 = a2[0x33];
        v266 = a2[0x34];
        v267 = a2[0x35];
        v268 = a2[0x36];
        v269 = a2[0x37];
        v246 = a2[0x20];
        v247 = a2[0x21];
        v248 = a2[0x22];
        v249 = a2[0x23];
        v250 = a2[0x24];
        v251 = a2[0x25];
        v252 = a2[0x26];
        v253 = a2[0x27];
        v254 = a2[0x28];
        v255 = a2[0x29];
        v256 = a2[0x2a];
        v257 = a2[0x2b];
        v258 = a2[0x2c];
        v259 = a2[0x2d];
        v260 = a2[0x2e];
        v261 = a2[0x2f];
        v302 = a2[0x58];
        v303 = a2[0x59];
        v304 = a2[0x5a];
        v305 = a2[0x5b];
        v306 = a2[0x5c];
        v307 = a2[0x5d];
        v308 = a2[0x5e];
        v309 = a2[0x5f];
        v294 = a2[0x50];
        v295 = a2[0x51];
        v296 = a2[0x52];
        v297 = a2[0x53];
        v298 = a2[0x54];
        v299 = a2[0x55];
        v300 = a2[0x56];
        v301 = a2[0x57];
        v278 = a2[0x40];
        v279 = a2[0x41];
        v280 = a2[0x42];
        v281 = a2[0x43];
        v282 = a2[0x44];
        v283 = a2[0x45];
        v284 = *(*(&mut a2[0x46] as *mut [u8; 16]) as *mut u64);
        v285 = a2[0x47];
        v355._0_16_ = *(&mut a2[0x46] as *mut [u8; 16]);
        v351 = ((v280 as u64) >> 0x20) as u32;
        v350 = v280 as u32;
        v347 = ((v278 as u64) >> 0x20) as u32;
        v12 = v278 as u32;
        v349 = ((v279 as u64) >> 0x20) as u32;
        v348 = v279 as u32;
        v286 = a2[0x48];
        v287 = a2[0x49];
        v288 = a2[0x4a];
        v289 = a2[0x4b];
        v360._0_16_ = *(&mut a2[0x4c] as *mut [u8; 16]);
        v361._0_16_ = *(&mut a2[0x4e] as *mut [u8; 16]);
        v310 = *(&mut a2[0x60] as *mut u8);
        if v310 != 0xff {
          v503 = ((a2[0x78] as u64) >> 8) as [u8; 7];
          v502 = a2[0x78] as u8;
          v505 = ((a2[0x79] as u64) >> 8) as [u8; 7];
          v504 = a2[0x79] as u8;
          v507 = ((a2[0x7a] as u64) >> 8) as [u8; 7];
          v506 = a2[0x7a] as u8;
          v509 = ((a2[0x7b] as u64) >> 8) as [u8; 7];
          v508 = a2[0x7b] as u8;
          v511 = ((a2[0x7c] as u64) >> 8) as [u8; 7];
          v510 = a2[0x7c] as u8;
          v513 = ((a2[0x7d] as u64) >> 8) as [u8; 7];
          v512 = a2[0x7d] as u8;
          v516 = a2[0x7f];
          v515 = ((a2[0x7e] as u64) >> 8) as [u8; 7];
          v514 = a2[0x7e] as u8;
          v487 = ((a2[0x70] as u64) >> 8) as [u8; 7];
          v486 = a2[0x70] as u8;
          v489 = ((a2[0x71] as u64) >> 8) as [u8; 7];
          v488 = a2[0x71] as u8;
          v491 = ((a2[0x72] as u64) >> 8) as [u8; 7];
          v490 = a2[0x72] as u8;
          v493 = ((a2[0x73] as u64) >> 8) as [u8; 7];
          v492 = a2[0x73] as u8;
          v495 = ((a2[0x74] as u64) >> 8) as [u8; 7];
          v494 = a2[0x74] as u8;
          v497 = ((a2[0x75] as u64) >> 8) as [u8; 7];
          v496 = a2[0x75] as u8;
          v499 = ((a2[0x76] as u64) >> 8) as [u8; 7];
          v498 = a2[0x76] as u8;
          v501 = ((a2[0x77] as u64) >> 8) as [u8; 7];
          v500 = a2[0x77] as u8;
          v33 = *((a2 as i64 + 0x301) as *mut u64);
          v470 = *((a2 as i64 + 0x309) as *mut u64);
          v471 = *((a2 as i64 + 0x311) as *mut u64);
          v472 = *((a2 as i64 + 0x319) as *mut u64);
          v473 = *((a2 as i64 + 0x321) as *mut u64);
          v474 = *((a2 as i64 + 0x329) as *mut u64);
          v475 = *((a2 as i64 + 0x331) as *mut u64);
          v476 = *((a2 as i64 + 0x339) as *mut u64);
          v477 = *((a2 as i64 + 0x341) as *mut u64);
          v478 = *((a2 as i64 + 0x349) as *mut u64);
          v479 = *((a2 as i64 + 0x351) as *mut u64);
          v480 = *((a2 as i64 + 0x359) as *mut u64);
          v2._0_16_ = *((a2 as i64 + 0x361) as *mut [u8; 16]);
          v485 = SUB167(*(&mut a2[0x6e] as *mut [u8; 16]),9);
          v484 = SUB168(*(&mut a2[0x6e] as *mut [u8; 16]),1);
          v483 = SUB161(v2._0_16_,0xf);
          v482 = SUB167(v2._0_16_,8);
          v481 = SUB168(v2._0_16_,0);
        }
        v290 = v360._0_8_;
        v291 = v360._8_8_;
        v292 = v361._0_8_;
        v293 = v361._8_8_;
        v335 = CONCAT17(v504,v503);
        v336 = CONCAT17(v506,v505);
        v337 = CONCAT17(v508,v507);
        v338 = CONCAT17(v510,v509);
        v339 = CONCAT17(v512,v511);
        v340 = v513;
        v327 = CONCAT17(v488,v487);
        v328 = CONCAT17(v490,v489);
        v329 = CONCAT17(v492,v491);
        v330 = CONCAT17(v494,v493);
        v331 = CONCAT17(v496,v495);
        v332 = CONCAT17(v498,v497);
        v333 = CONCAT17(v500,v499);
        v334 = CONCAT17(v502,v501);
        v319 = v477;
        v320 = v478;
        v321 = v479;
        v322 = v480;
        v324 = CONCAT17(v483,v482);
        v326 = CONCAT17(v486,v485);
        v323 = v481;
        v325 = v484;
        v311 = v33;
        v312 = v470;
        v313 = v471;
        v314 = v472;
        v315 = v473;
        v316 = v474;
        v317 = v475;
        v318 = v476;
        v9._1_7_ = v515;
        v9[0] = v514;
        v9._8_8_ = v516;
        v342._0_15_ = SUB1615(v9._0_16_,1);
        v341 = v514;
        v41 = a2[0x8a] as *mut i64;
        v37 = *v41;
        *v41 = v37 + 1;
        v23 = a4;
        v352 = v281;
        v353 = v282 as *mut u8;
        v354 = v283;
        v356 = v286;
        v357 = v287;
        v358 = v288;
        v359 = v289 as *mut *mut *mut u64;
        v362 = v294;
        v363 = v295;
        v364 = v296;
        v365 = v297;
        v366 = v298;
        v367 = v299;
        v368 = v300;
        v369 = v301;
        v370 = v302;
        v371 = v303;
        v372 = v304;
        v373 = v305;
        v374 = v306;
        v375 = v307;
        v376 = v308;
        v377 = v309;
        v28 = v16;
        v408 = v215;
        v409 = v216;
        v410 = v217;
        v411 = v218;
        v412 = v219;
        v413 = v220;
        v414 = v221;
        v415 = v222;
        v416 = v223;
        v417 = v224;
        v418 = v225;
        v419 = v226;
        v420 = v227;
        v421 = v228;
        v422 = v229;
        v423 = v230;
        v424 = v231;
        v425 = v232;
        v426 = v233;
        v427 = v234;
        v428 = v235;
        v429 = v236;
        v430 = v237;
        v431 = v238;
        v432 = v239;
        v433 = v240;
        v434 = v241;
        v435 = v242;
        v436 = v243;
        v437 = v244;
        v438 = v245;
        v27 = v246;
        v439 = v247;
        v440 = v248;
        v441 = v249;
        v442 = v250;
        v443 = v251;
        v444 = v252;
        v445 = v253;
        v446 = v254;
        v447 = v255;
        v448 = v256;
        v449 = v257;
        v450 = v258;
        v451 = v259;
        v452 = v260;
        v453 = v261;
        v454 = v262;
        v455 = v263;
        v456 = v264;
        v457 = v265;
        v458 = v266;
        v459 = v267;
        v460 = v268;
        v461 = v269;
        v462 = v270;
        v463 = v271;
        v464 = v272;
        v465 = v273;
        v466 = v274;
        v467 = v275;
        v468 = v276;
        v469 = v277;
        if 0 <= v37 {
          v378 = CONCAT71(v133,v132);
          v379 = CONCAT71(v135,v134);
          v380 = CONCAT71(v137,v136);
          v29 = v131;
          v381 = v138;
          v382 = v139;
          v383 = v140;
          v384 = CONCAT71(v143,v142);
          v385 = CONCAT71(v145,v144);
          v386 = CONCAT71(v147,v146);
          v30 = v141;
          v387 = v148;
          v388 = v149;
          v389 = v150;
          v390 = CONCAT71(v153,v152);
          v391 = CONCAT71(v155,v154);
          v392 = CONCAT71(v157,v156);
          v31 = v151;
          v393 = v158;
          v394 = v159;
          v395 = v160;
          v396 = CONCAT71(v163,v162);
          v397 = CONCAT71(v165,v164);
          v398 = CONCAT71(v167,v166);
          v32 = v161;
          v399 = v168;
          v400 = v169;
          v401 = v170;
          v470 = CONCAT71(v173,v172);
          v471 = CONCAT71(v175,v174);
          v472 = CONCAT71(v177,v176);
          v33 = v171;
          v473 = v178;
          v474 = v179;
          v475 = v180;
          v408 = CONCAT71(v183,v182);
          v409 = CONCAT71(v185,v184);
          v410 = CONCAT71(v187,v186);
          v28 = v181;
          v411 = v188;
          v412 = v189;
          v413 = v190;
          v439 = CONCAT71(v193,v192);
          v440 = CONCAT71(v195,v194);
          v441 = CONCAT71(v197,v196);
          v27 = v191;
          v442 = v198;
          v443 = v199;
          v444 = v200;
          v26 = v15;
          v402 = v121 as *mut u64;
          v403 = v122;
          v25 = CONCAT44(v207,v206);
          v404 = CONCAT44(v209,v208);
          v405 = CONCAT44(v211,v210);
          v406 = v212;
          v24._0_16_ = v203._0_16_;
          v407._0_16_ = v204._0_16_;
          __RNvMs2_NtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatterNtB5_17TerminalFormatter19new_runner_activity(&mut v12,&mut v16,a2[0x8a],a2[0x8b],&mut v29,&mut v30,&mut v31,&mut v32,&mut v33,&mut v28,&mut v27,&mut v26,&mut v22,v39,&mut v25,SUB168(v53,0),SUB168(v53,8),v24,&mut v23);
          __RNvMs2_NtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatterNtB5_17TerminalFormatter35with_reservation_fallback_repo_name(&mut v16,&mut v12,&mut v34);
          if v344 != -1 {
            v37 = *((v344 + 8) as *mut i64);
            *((v344 + 8) as *mut i64) = v37 + -1;
            LORelease();
            if v37 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v344,0x50,8);
            }
          }
          if *((a4 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
            v352 = *((*((a4 as i64 + 0x140) as *mut i64) + *((a4 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
          }
          else {
            v352 = 0;
          }
          v353 = v20 as *mut u8;
          v354 = v345;
          v355._0_16_ = v346._0_16_;
          v351 = SUB164(dat_10829c020,0xc);
          v350 = SUB164(dat_10829c020,8);
          v349 = SUB164(dat_10829c020,4);
          v348 = SUB164(dat_10829c020,0);
          v12 = 5;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a4,&mut v12);
          __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatter17TerminalFormatterECs5yj3heXl1W2_12delta_common(a0,a4 as i64 + 0x28,v19,&mut v16);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a4);
          return;
        }
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x103ac4548) as *mut *const ()))();
  return;
}