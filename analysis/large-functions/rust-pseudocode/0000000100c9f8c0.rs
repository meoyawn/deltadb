// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c9f8c0
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow40join_shared_thread_from_with_disposition
// Demangled: <delta_app::DeltaWindow>::join_shared_thread_from_with_disposition

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow40join_shared_thread_from_with_disposition(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: *mut u64, mut a5: *mut u64, mut a6: u8, mut a7: u8, mut a8: u8, mut a9: i64, mut a10: *mut i64)
{
  let mut v1: *mut i64; // x24
  let mut v2: u8; // w19 | w8
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0x5377 | stack - 0x68d7 | stack - 0x6950 | stack - 0x6968 | stack - 0x696f | stack - 0x6970 | stack - 0x6977
  let mut v4: [u8; 16]; // q0 | stack - 0x6957 | stack - 0x6958 | stack - 0x695f | stack - 0x6960
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x3af0 | stack - 0x3b00 | stack - 0x6898 | stack - 0x68a0 | stack - 0x68a7 | x1:x0
  let mut v6: [u8; 16]; // q1 | stack - 0x6897 | stack - 0x6898 | stack - 0x68a0 | stack - 0x6910
  let mut v7: [u8; 16]; // q0 | stack - 0x5371 | stack - 0x5377 | stack - 0x5378 | stack - 0x5379 | stack - 0x537f | stack - 0x5380 | stack - 0xf0
  let mut v8: [u8; 16]; // q2 | stack - 0x5361 | stack - 0x5367 | stack - 0x5368 | stack - 0x5369 | stack - 0x5370 | stack - 0xe0
  let mut v9: [u8; 16]; // q1 | stack - 0x5357 | stack - 0x5358 | stack - 0x5360 | stack - 0xd0
  let mut v10: [u8; 16]; // q1 | stack - 0x3890 | stack - 0x5357 | stack - 0x5358 | stack - 0x5360
  let mut v11: [u8; 16]; // d1 | q1 | q2 | stack - 0x3c68 | stack - 0x3c70 | stack - 0x68a0
  let mut v12: [u8; 16]; // d2 | q2 | q3 | stack - 0x3c58 | stack - 0x3c60
  let mut v13: [u8; 16]; // q0 | stack - 0x3ae1 | stack - 0x3ae7 | stack - 0x3ae8 | stack - 0x3aef | stack - 0x3af0 | stack - 0x3b00 | stack - 0x68a8 | stack - 0x68b0 | stack - 0x68e0 | w8 | x1:x0
  let mut v14: u8; // stack + 0x0 | stack - 0x6b0c | w4 | w8
  let mut v15: u8; // stack - 0x6ac1 | stack - 0x6b4c | w8
  let mut v16: u8; // stack - 0x3b00 | stack - 0x5380 | stack - 0x68e0
  let mut v17: u8; // stack - 0x5380 | stack - 0x68e0
  let mut v18: u8; // stack - 0x3af8 | stack - 0x5378
  let mut v19: u8; // stack - 0x3b00 | stack - 0x5380 | stack - 0x68b0 | stack - 0x68e0 | w19 | w26 | w7 | w8
  let mut v20: u8; // stack - 0x6ac1 | stack - 0x6af0 | stack - 0x6b4c | w6 | w8
  let mut v21: u64; // stack - 0x6ac0 | stack - 0x6b40 | x0 | x19 | x8
  let mut v22: u8; // stack - 0x3b00 | stack - 0x5380 | stack - 0x68b0 | stack - 0x68e0 | w1
  let mut v23: u64; // stack - 0x6ab0
  let mut v24: u64; // d0 | stack - 0x3b00 | stack - 0x68b0 | stack - 0x6980 | x10
  let mut v25: u64; // stack - 0x5340 | stack - 0x5370 | stack - 0x6aa0 | stack - 0x6ae0 | x10 | x2 | x20 | x26
  let mut v26: i64; // stack - 0x68f0 | x26
  let mut v27: *mut i64; // stack - 0x3ab0 | stack - 0x5348 | stack - 0x68e8 | stack - 0x6af0 | x27 | x28 | x8
  let mut v28: u8; // stack - 0x3b00 | stack - 0x5380 | stack - 0x68e0
  let mut v29: [u8; 17]; // stack - 0x81 | w8
  let mut v30: u8; // stack - 0x3af0 | stack - 0x68b0 | stack - 0x68e0 | w8
  let mut v31: u8; // stack - 0x3af0 | stack - 0x3af8 | stack - 0x5371 | stack - 0x6970
  let mut v32: [u8; 16]; // q0 | stack - 0x3b68
  let mut v33: u64; // d0 | stack - 0x5350
  let mut v34: bool; // tmpzr | zr
  let mut v35: i64; // tmp_ldxn | x27 | x8
  let mut v36: i64; // stack + 0x8 | stack - 0x6ae8 | tmp_ldxn | x0 | x1 | x23 | x25 | x26 | x8 | x9
  let mut v37: u32; // w0 | w19
  let mut v38: *mut u64; // x0 | x24 | x26
  let mut v39: *mut u64; // x0
  let mut v40: *mut u64; // x0 | x1 | x22 | x23 | x4
  let mut v41: *mut i64; // stack + 0x10 | x0 | x23
  let mut v42: u8; // stack - 0x5380 | w1
  let mut v43: u32; // stack - 0x6ab8 | stack - 0x6b30 | w1 | w28 | w8
  let mut v44: u64; // stack - 0x6ac0 | stack - 0x6b30 | stack - 0x6b40 | x0 | x1 | x8 | x9
  let mut v45: i64; // x1
  let mut v46: i64; // x1
  let mut v47: u64; // x1
  let mut v48: *mut u64; // stack - 0x6b00 | x0 | x24 | x26 | x28 | x8
  let mut v49: u64; // d8 | x27 | x8
  let mut v50: u64; // x8
  let mut v51: *mut i64; // stack - 0x5348 | stack - 0x5378 | stack - 0x68e8 | stack - 0x6af0 | x27 | x28 | x8 | x9
  let mut v52: i64; // d8 | stack + 0x8 | stack - 0x6ae8 | x1 | x11 | x26 | x8 | x9
  let mut v53: i64; // stack - 0x68f0 | tmp_ldxn | x0 | x10 | x12 | x22 | x26 | x28 | x8 | x9
  let mut v54: u64; // q0 | stack - 0x6ad8 | stack - 0x6b38 | x19 | x28
  let mut v55: u64; // d0 | q0 | stack - 0x5369 | stack - 0x6ae0 | stack - 0x6b40 | x25 | x26
  let mut v56: u8; // stack - 0x3b00 | stack - 0x5378 | stack - 0x68a8 | stack - 0x68d8 | stack - 0x6978 | stack - 0x6af4 | w19 | w26 | w8 | w9
  let mut v57: u64; // stack - 0x6ac0 | x1 | x19 | x26 | x9
  let mut v58: u64; // d0 | stack - 0x5380 | x19 | x26
  let mut v59: u64; // d8
  let mut v60: [u8; 12]; // w1:x0
  let mut v61: u64; // stack - 0x6b28 | x8 | x9
  let mut v62: u64; // stack - 0x6b20 | x8 | x9
  let mut v63: u64; // stack - 0x6b18 | x8
  let mut v64: u64; // stack - 0x3b00 | stack - 0x5380 | stack - 0x68e0 | stack - 0x6980 | stack - 0x6b08 | x10 | x8 | x9
  let mut v65: u64; // stack - 0x5338 | stack - 0x5368 | stack - 0x6a98 | stack - 0x6ad8 | x21 | x28 | x3 | x8
  let mut v66: u32; // stack - 0x6ab8 | stack - 0x6b30 | w1 | w28 | w8
  let mut v67: u64; // stack - 0x6aa8
  let mut v68: u64; // stack - 0x5340 | stack - 0x5370 | stack - 0x6aa0 | stack - 0x6ae0 | x2 | x20
  let mut v69: u64; // stack - 0x5338 | stack - 0x5368 | stack - 0x6a98 | stack - 0x6ad8 | x21 | x3
  let mut v70: u8; // stack - 0x5378 | stack - 0x68d8 | stack - 0x6978 | stack - 0x6af4 | w8 | w9
  let mut v71: [u8; 7]; // stack - 0x6977
  let mut v72: u8; // stack - 0x6970
  let mut v73: [u8; 7]; // stack - 0x696f
  let mut v74: u8; // stack - 0x6968
  let mut v75: [u8; 7]; // stack - 0x6967
  let mut v76: u8; // stack - 0x6960
  let mut v77: [u8; 7]; // stack - 0x695f
  let mut v78: u8; // stack - 0x6958
  let mut v79: [u8; 7]; // stack - 0x6957
  let mut v80: u64; // d1 | stack - 0x6940
  let mut v81: [u8; 7]; // stack - 0x6938 | stack - 0x695f
  let mut v82: u8; // stack - 0x6931 | stack - 0x6958
  let mut v83: [u8; 7]; // stack - 0x6930 | stack - 0x6957
  let mut v84: u32; // stack - 0x6924
  let mut v85: u32; // stack - 0x6920
  let mut v86: u32; // stack - 0x691c
  let mut v87: u32; // stack - 0x6918
  let mut v88: u32; // stack - 0x6914
  let mut v89: u32; // stack - 0x6910
  let mut v90: u64; // q0 | stack - 0x690c
  let mut v91: u32; // stack - 0x6904
  let mut v92: u32; // stack - 0x6900
  let mut v93: u32; // stack - 0x68fc
  let mut v94: u32; // stack - 0x68f8
  let mut v95: u32; // stack - 0x68f4 | w8
  let mut v96: [u8; 7]; // stack - 0x3aff | stack - 0x68df
  let mut v97: u8; // stack - 0x3af8 | stack - 0x5378 | stack - 0x68d8 | stack - 0x6978 | stack - 0x6af4 | w8 | w9
  let mut v98: [u8; 7]; // stack - 0x3af7 | stack - 0x68d7
  let mut v99: [u8; 9]; // stack - 0x68d0
  let mut v100: [u8; 7]; // stack - 0x68c7
  let mut v101: u8; // stack - 0x68b8 | stack - 0x6931
  let mut v102: [u8; 7]; // stack - 0x68b7 | stack - 0x6930
  let mut v103: [u8; 7]; // stack - 0x3aef | stack - 0x68af | stack - 0x68df
  let mut v104: u8; // stack - 0x3ae8 | stack - 0x68a8 | stack - 0x68d8 | stack - 0x6978 | w26 | w8
  let mut v105: [u8; 7]; // stack - 0x68a7 | stack - 0x68d7 | stack - 0x6977
  let mut v106: u64; // d2 | stack - 0x68a0
  let mut v107: u8; // stack - 0x3ad8 | stack - 0x6898 | stack - 0x6968
  let mut v108: [u8; 7]; // stack - 0x3ad7 | stack - 0x6897 | stack - 0x68c7 | stack - 0x6967
  let mut v109: u8; // stack - 0x6890 | stack - 0x6960
  let mut v110: [u8; 7]; // stack - 0x688f | stack - 0x695f
  let mut v111: u8; // stack - 0x6888 | stack - 0x68b8 | stack - 0x6958
  let mut v112: [u8; 7]; // stack - 0x6887 | stack - 0x68b7 | stack - 0x6957
  let mut v113: u64; // d1 | stack - 0x3ac0 | stack - 0x6880
  let mut v114: u64; // q1 | stack - 0x3ab8 | stack - 0x6878
  let mut v115: *mut i64; // d0 | stack - 0x3ab0 | stack - 0x6870
  let mut v116: u64; // q0 | stack - 0x3aa8 | stack - 0x6868
  let mut v117: u64; // d1 | stack - 0x3aa0 | stack - 0x6860
  let mut v118: u64; // q1 | stack - 0x3a98 | stack - 0x6858
  let mut v119: u64; // stack - 0x6070
  let mut v120: [u8; 6]; // stack - 0x537f
  let mut v121: u8; // stack - 0x3b00 | stack - 0x5379
  let mut v122: u8; // stack - 0x3af8 | stack - 0x5378 | stack - 0x68a8
  let mut v123: [u8; 6]; // stack - 0x5377
  let mut v124: u8; // stack - 0x3af8 | stack - 0x5371
  let mut v125: [u8; 7]; // stack - 0x3af7 | stack - 0x5370
  let mut v126: u8; // stack - 0x3af0 | stack - 0x5369
  let mut v127: u8; // stack - 0x5368 | stack - 0x6898
  let mut v128: [u8; 6]; // stack - 0x5367
  let mut v129: u8; // stack - 0x5361
  let mut v130: u64; // stack - 0x5360
  let mut v131: u8; // stack - 0x5358 | stack - 0x6888 | stack - 0x6931
  let mut v132: [u8; 7]; // stack - 0x5357 | stack - 0x6887 | stack - 0x6930
  let mut v133: *mut i64; // q0 | stack - 0x5348 | stack - 0x68e8 | stack - 0x6af0 | x27 | x28 | x8
  let mut v134: u64; // d0 | stack - 0x5340 | stack - 0x5370 | stack - 0x6aa0 | stack - 0x6ae0 | x2 | x20
  let mut v135: u64; // q0 | stack - 0x5338 | stack - 0x5368 | stack - 0x6a98 | stack - 0x6ad8 | x21 | x3
  let mut v136: u64; // d1 | d2 | stack - 0x5330 | x0
  let mut v137: u64; // q1 | q2 | stack - 0x5328
  let mut v138: u64; // stack - 0x5320 | x8
  let mut v139: u64; // d0 | stack - 0x3e50
  let mut v140: u64; // q0 | stack - 0x3e48
  let mut v141: u64; // d1 | stack - 0x3e40
  let mut v142: u64; // q1 | stack - 0x3e38
  let mut v143: u64; // d0 | d2 | stack - 0x3e30
  let mut v144: u64; // q0 | q2 | stack - 0x3e28
  let mut v145: u64; // d1 | d3 | stack - 0x3e20
  let mut v146: u64; // q1 | q3 | stack - 0x3e18
  let mut v147: u64; // d0 | stack - 0x3e10
  let mut v148: u64; // q0 | stack - 0x3e08
  let mut v149: u64; // d1 | stack - 0x3e00
  let mut v150: u64; // q1 | stack - 0x3df8
  let mut v151: u64; // d0 | d2 | stack - 0x3df0
  let mut v152: u64; // q0 | q2 | stack - 0x3de8
  let mut v153: u64; // d1 | d3 | stack - 0x3de0
  let mut v154: u64; // q1 | q3 | stack - 0x3dd8
  let mut v155: u64; // d0 | stack - 0x3dd0
  let mut v156: u64; // q0 | stack - 0x3dc8
  let mut v157: u64; // d1 | stack - 0x3dc0
  let mut v158: u64; // q1 | stack - 0x3db8
  let mut v159: u64; // d0 | d2 | stack - 0x3db0
  let mut v160: u64; // q0 | q2 | stack - 0x3da8
  let mut v161: u64; // d1 | d3 | stack - 0x3da0
  let mut v162: u64; // q1 | q3 | stack - 0x3d98
  let mut v163: u64; // d0 | stack - 0x3d90
  let mut v164: u64; // q0 | stack - 0x3d88
  let mut v165: u64; // d1 | stack - 0x3d80
  let mut v166: u64; // q1 | stack - 0x3d78
  let mut v167: u64; // d0 | d2 | stack - 0x3d70
  let mut v168: u64; // q0 | q2 | stack - 0x3d68
  let mut v169: u64; // d1 | d3 | stack - 0x3d60
  let mut v170: u64; // q1 | q3 | stack - 0x3d58
  let mut v171: [u8; 7]; // stack - 0x3d50
  let mut v172: u8; // stack - 0x3b00 | stack - 0x3d49
  let mut v173: [u8; 7]; // stack - 0x3aff | stack - 0x3d48
  let mut v174: u8; // stack - 0x3af8 | stack - 0x3d41
  let mut v175: [u8; 7]; // stack - 0x3af7 | stack - 0x3d40
  let mut v176: u64; // q0 | stack - 0x3d39 | x8
  let mut v177: u64; // d1 | stack - 0x3d30
  let mut v178: u64; // q1 | stack - 0x3d28
  let mut v179: u64; // d0 | d4 | stack - 0x3d20
  let mut v180: u64; // q0 | q4 | stack - 0x3d18
  let mut v181: u64; // d0 | d3 | stack - 0x3d10
  let mut v182: u64; // q0 | q3 | stack - 0x3d08
  let mut v183: u64; // d0 | d1 | stack - 0x3d00
  let mut v184: u64; // q0 | q1 | stack - 0x3cf8
  let mut v185: u64; // d2 | stack - 0x3cf0
  let mut v186: u64; // q2 | stack - 0x3ce8
  let mut v187: u64; // d0 | d3 | stack - 0x3ce0
  let mut v188: u64; // q0 | q3 | stack - 0x3cd8
  let mut v189: u64; // d0 | d3 | stack - 0x3cd0
  let mut v190: u64; // q0 | q3 | stack - 0x3cc8
  let mut v191: u64; // d0 | d1 | stack - 0x3cc0
  let mut v192: u64; // q0 | q1 | stack - 0x3cb8
  let mut v193: u64; // d1 | d2 | stack - 0x3cb0
  let mut v194: u64; // q1 | q2 | stack - 0x3ca8
  let mut v195: u64; // d2 | d3 | stack - 0x3ca0
  let mut v196: u64; // q2 | q3 | stack - 0x3c98
  let mut v197: u64; // d0 | d4 | stack - 0x3c90
  let mut v198: u64; // q0 | q4 | stack - 0x3c88
  let mut v199: u64; // d0 | d1 | stack - 0x3c80
  let mut v200: u64; // q0 | q1 | stack - 0x3c78
  let mut v201: u64; // d1 | stack - 0x3c70
  let mut v202: u64; // q1 | stack - 0x3c68
  let mut v203: u64; // d2 | stack - 0x3c60
  let mut v204: u64; // q2 | stack - 0x3c58
  let mut v205: u64; // d1 | stack - 0x3ae0 | stack - 0x3c50
  let mut v206: u64; // q1 | stack - 0x3ad8 | stack - 0x3c48
  let mut v207: u64; // d3 | d4 | stack - 0x3c40
  let mut v208: u64; // q3 | q4 | stack - 0x3c38
  let mut v209: u64; // d0 | d3 | stack - 0x3c30
  let mut v210: u64; // q0 | q3 | stack - 0x3c28
  let mut v211: *mut i64; // d0 | d2 | stack - 0x3c20
  let mut v212: u64; // q0 | q2 | stack - 0x3c18
  let mut v213: u64; // d2 | d3 | stack - 0x3c10
  let mut v214: u64; // q2 | q3 | stack - 0x3c08
  let mut v215: u64; // d0 | d4 | stack - 0x3c00
  let mut v216: u64; // q0 | q4 | stack - 0x3bf8
  let mut v217: u64; // d1 | d3 | stack - 0x3bf0
  let mut v218: u64; // q1 | q3 | stack - 0x3be8
  let mut v219: u64; // d0 | d2 | stack - 0x3be0
  let mut v220: u64; // q0 | q2 | stack - 0x3bd8
  let mut v221: u64; // d1 | d3 | stack - 0x3bd0
  let mut v222: u64; // q1 | q3 | stack - 0x3bc8
  let mut v223: u64; // d2 | d4 | stack - 0x3bc0
  let mut v224: u64; // q2 | q4 | stack - 0x3bb8
  let mut v225: u64; // d0 | d4 | stack - 0x3bb0
  let mut v226: u64; // q0 | q4 | stack - 0x3ba8
  let mut v227: u64; // d0 | d1 | stack - 0x3ba0
  let mut v228: u64; // q0 | q1 | stack - 0x3b98
  let mut v229: u64; // d1 | d2 | stack - 0x3b90
  let mut v230: u64; // q1 | q2 | stack - 0x3b88
  let mut v231: u64; // d2 | d3 | stack - 0x3b80
  let mut v232: u64; // q2 | q3 | stack - 0x3b78
  let mut v233: [u8; 16]; // q2 | stack - 0x3b58
  let mut v234: [u8; 16]; // q1 | stack - 0x3b48
  let mut v235: u64; // d0 | stack - 0x3b38
  let mut v236: u64; // q0 | stack - 0x3b30
  let mut v237: u64; // d0 | stack - 0x3b28
  let mut v238: u64; // q0 | stack - 0x3b20
  let mut v239: u64; // d2 | stack - 0x3b18
  let mut v240: u64; // q2 | stack - 0x3b10
  let mut v241: u64; // stack - 0x3b08 | x8
  let mut v242: [u8; 7]; // stack - 0x3aff | stack - 0x68df
  let mut v243: u8; // stack - 0x3af8 | stack - 0x3b00 | stack - 0x5378 | stack - 0x5379 | stack - 0x68a8 | stack - 0x68d8 | stack - 0x6978 | stack - 0x6af4 | w26 | w8 | w9
  let mut v244: [u8; 7]; // stack - 0x3af7 | stack - 0x68a7 | stack - 0x68d7 | stack - 0x6977
  let mut v245: [u8; 7]; // stack - 0x3aef | stack - 0x3af7 | stack - 0x5370 | stack - 0x696f
  let mut v246: u8; // stack - 0x3ae8 | stack - 0x3af0 | stack - 0x5369 | stack - 0x6898 | stack - 0x68a8 | stack - 0x6968 | w8
  let mut v247: [u8; 6]; // stack - 0x3ae7
  let mut v248: u8; // stack - 0x3ae1 | stack - 0x6888
  let mut v249: [u8; 7]; // stack - 0x3ae0 | stack - 0x6887
  let mut v250: u8; // stack - 0x3ad9
  let mut v251: u8; // stack - 0x3ad8 | stack - 0x6888 | stack - 0x68b8 | stack - 0x6958
  let mut v252: [u8; 7]; // stack - 0x3ad7 | stack - 0x6887 | stack - 0x68b7 | stack - 0x6957
  let mut v253: u64; // d0 | d3 | d4 | stack - 0x3ad0 | stack - 0x3c40 | stack - 0x6890
  let mut v254: u64; // q0 | q3 | q4 | stack - 0x3ac8 | stack - 0x3c38 | stack - 0x6888
  let mut v255: u64; // d0 | d1 | d3 | stack - 0x3ac0 | stack - 0x3c30
  let mut v256: u64; // q0 | q1 | q3 | stack - 0x3ab8 | stack - 0x3c28
  let mut v257: *mut i64; // d0 | d2 | stack - 0x3ab0 | stack - 0x3c20 | x8
  let mut v258: u64; // q0 | q2 | stack - 0x3aa8 | stack - 0x3c18
  let mut v259: u64; // d1 | d2 | d3 | stack - 0x3aa0 | stack - 0x3c10
  let mut v260: u64; // q1 | q2 | q3 | stack - 0x3a98 | stack - 0x3c08
  let mut v261: u64; // d0 | d4 | stack - 0x3a90 | stack - 0x3c00
  let mut v262: u64; // q0 | q4 | stack - 0x3a88 | stack - 0x3bf8
  let mut v263: u64; // d1 | d3 | stack - 0x3a80 | stack - 0x3bf0
  let mut v264: u64; // q1 | q3 | stack - 0x3a78 | stack - 0x3be8
  let mut v265: u64; // d0 | d2 | stack - 0x3a70 | stack - 0x3be0
  let mut v266: u64; // q0 | q2 | stack - 0x3a68 | stack - 0x3bd8
  let mut v267: u64; // d1 | d3 | stack - 0x3a60 | stack - 0x3bd0
  let mut v268: u64; // q1 | q3 | stack - 0x3a58 | stack - 0x3bc8
  let mut v269: u64; // d2 | d4 | stack - 0x3a50 | stack - 0x3bc0
  let mut v270: u64; // q2 | q4 | stack - 0x3a48 | stack - 0x3bb8
  let mut v271: u64; // d0 | d4 | stack - 0x3a40 | stack - 0x3bb0
  let mut v272: u64; // q0 | q4 | stack - 0x3a38 | stack - 0x3ba8
  let mut v273: u64; // d0 | d1 | stack - 0x3a30 | stack - 0x3ba0
  let mut v274: u64; // q0 | q1 | stack - 0x3a28 | stack - 0x3b98
  let mut v275: u64; // d1 | d2 | stack - 0x3a20 | stack - 0x3b90
  let mut v276: u64; // q1 | q2 | stack - 0x3a18 | stack - 0x3b88
  let mut v277: u64; // d2 | d3 | stack - 0x3a10 | stack - 0x3b80
  let mut v278: u64; // q2 | q3 | stack - 0x3a08 | stack - 0x3b78
  let mut v279: u64; // d0 | stack - 0x38b0
  let mut v280: u64; // q0 | stack - 0x38a8
  let mut v281: u64; // d1 | stack - 0x38a0
  let mut v282: u64; // q1 | stack - 0x3898
  let mut v283: u64; // d0 | stack - 0x3870 | stack - 0x5340
  let mut v284: u64; // q0 | stack - 0x3868 | stack - 0x5338
  let mut v285: u64; // d1 | stack - 0x3860 | stack - 0x5330
  let mut v286: u64; // q1 | stack - 0x3858 | stack - 0x5328
  let mut v287: u64; // stack - 0x3850 | stack - 0x5320 | x8
  let mut v288: u64; // d0 | stack - 0x5350 | stack - 0xc0
  let mut v289: *mut i64; // q0 | stack - 0x5348 | stack - 0xb8
  let mut v290: u64; // d0 | stack - 0x5340 | stack - 0xb0
  let mut v291: u64; // q0 | stack - 0x5338 | stack - 0xa8
  let mut v292: u64; // d2 | stack - 0x5330 | stack - 0xa0
  let mut v293: u64; // q2 | stack - 0x5328 | stack - 0x98
  let mut v294: u64; // stack - 0x5320 | stack - 0x90 | x8
  let mut v295: u64; // stack - 0x68c0
  
  v41 = a10;
  v119 = 0;
  v25 = a2; // branch-flip
  v65 = a3;
  v20 = a6;
  if *((a1 as i64 + 0xd49) as *mut u8) & 1 != 0 {
    *(&mut a0[1] as *mut u8) = 2;
    v44 = *a5;
    if v44 != 0xffffffffffffffff && v44 != 0 {
// label_100c9f930:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5[1],v44,1);
    }
  }
  else {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(&mut a1[0x10c]);
    *(&mut a1[0x10c] as *mut u8) = 0xff;
    v60 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    v43 = SUB124(v60,8);
    v44 = SUB128(v60,0);
    v21 = v44;
    v66 = v43;
    if a7 == 0xff {
      v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*v41 + 0x28,*(&mut a1[0x126] as *mut u32),*((a1 as i64 + 0x934) as *mut u32));
      v36 = SUB168(v13._0_16_,0);
      if (v36 != 0 && ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v244,v243) == 0xc9d60661509f9b0 && CONCAT71(v242._0_7_,v19) == -0x7d03343d044ebdfb)) {
        v34 = *((v36 + 0x90) as *mut u8) != 0x2;
        if v34 {
          v61 = *((v36 + 0x50) as *mut u64);
          v62 = *((v36 + 0x58) as *mut u64);
        }
        v63 = v34 as u64;
        v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*v41 + 0x28,*(&mut a1[0x126] as *mut u32),*((a1 as i64 + 0x934) as *mut u32));
        if (SUB168(v13._0_16_,0) == 0 || ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v244,v243) != 0xc9d60661509f9b0 || CONCAT71(v242._0_7_,v19) != -0x7d03343d044ebdfb)) {
          /* kuna: unstructured goto to label_100ca0cf4 */ panic!("kuna: unstructured goto to label_100ca0cf4");
        }
        v36 = a9;
        v14 = a8;
        __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace21thread_id_for_join_id(&mut v24,SUB168(v13._0_16_,0),&mut v25);
        v56 = v70;
        if v70 == 2 {
          v44 = *(a1[0x120] as *mut u64);
          *(a1[0x120] as *mut u64) = v44 + 1;
          if 0xffffffffffffffff <= v44 {
            (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
// label_100c9fb54:
          v44 = a1[0x120];
          v53 = a1[0x4d];
          v51 = (v53 + -8) as *mut i64;
          v52 = a1[0x4e] * 0x70;
          loop {
            if v52 == 0 {
              /* kuna: unstructured goto to label_100c9fe8c */ panic!("kuna: unstructured goto to label_100c9fe8c");
            }
            v48 = (v53 + 0x40) as *mut u64;
            v40 = (v53 + 0x48) as *mut u64;
            v53 += 0x70;
            v52 -= 0x70;
            v51 = &mut v51[0xe];
            if !(*v40 != v65 || *v48 != v25) {
              break;
            }
          }
          v53 = *v51;
          v26 = v53;
          __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs8hsSsqM5tuH_9delta_app13JoinAttemptIdNtBQ_11JoinAttemptE12shift_removeBO_EBQ_(&mut v19,&mut a1[0x4c],&mut v26);
          if v243 != 0xff {
            v27 = v257;
            v105 = (v254 >> 8) as [u8; 7];
            v104 = v254 as u8;
            v103 = (v253 >> 8) as [u8; 7];
            v30 = v253 as u8;
            __RNvMs6_NtCsbUEgOCc5a7I_12futures_util9abortableNtB5_11AbortHandle5abort(&mut v27);
            v51 = &mut a1[0x137];
            v96 = ((&mut v26 as u64) >> 8) as [u8; 7];
            v28 = &mut v26 as u8;
            v29[0] = 0;
            v121 = ((&mut v28 as u64) >> 0x38) as u8;
            v120 = ((&mut v28 as u64) >> 8) as [u8; 6];
            v22 = &mut v28 as u8;
            v124 = ((v51 as u64) >> 0x38) as u8;
            v123 = ((v51 as u64) >> 8) as [u8; 6];
            v122 = v51 as u8;
            v126 = ((v29 as u64) >> 0x38) as u8;
            v125 = SUB87(v29,0);
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*v41,&mut a1[0x137],0x107806e27,0x24,&mut v22,0x10954a9c0);
            v52 = v45;
            if v29[0] & 1 != 0 {
              if (*a1 == 1 && (a1[1] == v53)) {
                *a1 = 0;
              }
              if 2 <= v30 { // branch-flip
                if v30 != 2 { // branch-flip
                  __RNvXs2_NtCshe69um9x0vu_9scheduler8executorINtB5_18RendezvousReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v30 as u64 | 8);
                  v53 = *(CONCAT71(v105,v104) as *mut i64);
                  *(CONCAT71(v105,v104) as *mut i64) = v53 + -1;
                  LORelease();
                  if v53 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCshe69um9x0vu_9scheduler8executor15RendezvousStateuEEE9drop_slowCsknDSj2gI8Pz_4gpui(&mut v30 as u64 | 8);
                  }
                }
                else {
                  v58 = CONCAT71(v105,v104);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor9TaskStateINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_3any3AnyNtNtB4_6marker4SyncNtB2e_4SendEL_EEECs8hsSsqM5tuH_9delta_app(v58);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x18,8);
                }
              }
              else if v30 != 0 {
                __RNvXs4_NtCsjoeLmEi3xZd_10async_task4taskINtB5_4TaskuNtCshe69um9x0vu_9scheduler12RunnableMetaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v30 as u64 | 8);
              }
              v53 = *v27;
              *v27 = v53 + -1;
              LORelease();
              if v53 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbUEgOCc5a7I_12futures_util9abortable10AbortInnerE9drop_slowCs6GMvA002GQE_4pane(&mut v27);
              }
              /* kuna: unstructured goto to label_100c9fe8c */ panic!("kuna: unstructured goto to label_100c9fe8c");
            }
// label_100ca0cac:
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10,v52);
// label_100ca0cb8:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x270);
// label_100ca0cc4:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x3cb0);
// label_100ca0cd0:
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10780ac38,0x43,0x109552b20);
            /* kuna: unstructured goto to label_100ca0ce8 */ panic!("kuna: unstructured goto to label_100ca0ce8");
          }
// label_100c9fe8c:
          v51 = a1[0x16c] as *mut i64;
          a1[0x16c] = v51 as i64 + 1;
          v27 = v51;
          v53 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs8hsSsqM5tuH_9delta_app13JoinAttemptIdNtBQ_11JoinAttemptE12get_index_ofBO_EBQ_(&mut a1[0x4c],&mut v27);
          v16 = v28;
          if v53 == 1 {
            /* kuna: unstructured goto to label_100ca0cd0 */ panic!("kuna: unstructured goto to label_100ca0cd0");
          }
          v28 = v64 as u8;
          v17 = v28;
          if v56 != 2 { // branch-flip
            v99 = SUB169(v3._0_16_,7);
            v98 = SUB167(v3._0_16_,0);
            v96 = (v64 >> 8) as [u8; 7];
            v295 = CONCAT71(v81,((v80 as u64) >> 0x38) as u8);
            v100 = v80 as [u8; 7];
            v102 = v83;
            v101 = v82;
            v121 = ((&mut v28 as u64) >> 0x38) as u8;
            v120 = ((&mut v28 as u64) >> 8) as [u8; 6];
            v22 = &mut v28 as u8;
            v124 = ((&mut v25 as u64) >> 0x38) as u8;
            v123 = ((&mut v25 as u64) >> 8) as [u8; 6];
            v122 = &mut v25 as u8;
            v30 = 0;
            v242._0_7_ = SUB87((&mut v22 as u64) >> 8,0);
            v19 = &mut v22 as u8;
            v244 = ((&mut a1[0x126] as u64) >> 8) as [u8; 7];
            v243 = &mut a1[0x126] as u8;
            v245 = ((&mut v30 as u64) >> 8) as [u8; 7];
            v31 = &mut v30 as u8;
            v97 = v56;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*v41,&mut a1[0x126],_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,&mut v19,0x10954ba00);
            v52 = v46;
            if v30 & 1 == 0 {
              /* kuna: unstructured goto to label_100ca0cac */ panic!("kuna: unstructured goto to label_100ca0cac");
            }
            v129 = (a3 >> 0x38) as u8;
            v128 = (a3 >> 8) as [u8; 6];
            v127 = a3 as u8;
            v130 = 0xffffffffffffffff;
            v126 = (a2 >> 0x38) as u8;
            v125 = a2 as [u8; 7];
            v121 = 0;
            v120 = 0;
            v22 = 2;
            v103 = v96;
            v30 = v28;
            v105 = v98;
            v104 = v97;
            v108 = v100;
            v107 = ((v99 as [u8; 9]) >> 0x40) as u8;
            v106 = v99 as u64;
            v112 = v102;
            v111 = v101;
            v110 = ((v295 as u64) >> 8) as [u8; 7];
            v109 = v295 as u8;
            v133 = v51;
            __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE11insert_fullB1l_(&mut v19,&mut a1[0x3f],&mut v30,&mut v22);
            memcpy(&mut v30,&mut v31,0x1530);
            if CONCAT71(v103,v30) != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs8hsSsqM5tuH_9delta_app11ThreadStateEBD_(&mut v30);
            }
            v242._0_7_ = v96;
            v19 = v28;
            v244 = v98;
            v243 = v97;
            v248 = ((v100 as [u8; 7]) >> 0x30) as u8;
            v247 = v100 as [u8; 6];
            v246 = ((v99 as [u8; 9]) >> 0x40) as u8;
            v245 = ((v99 as [u8; 9]) >> 8) as [u8; 7];
            v31 = v99 as u8;
            v252 = v102;
            v251 = v101;
            v250 = ((v295 as u64) >> 0x38) as u8;
            v249 = v295 as [u8; 7];
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a1,&mut v19,v36,v41);
          }
          else {
            *a1 = 1;
            a1[1] = v51 as i64;
            v28 = v16;
          }
          __RNvMs0_NtCs3D23YHuNlAj_7deltadb21history_load_progressNtB5_27HistoryLoadProgressReporter7channel(&mut v19);
          v55 = CONCAT71(v242._0_7_,v19);
          v54 = CONCAT71(v244,v243);
          v58 = CONCAT71(v245,v31);
          v52 = v41[1];
          v13._0_16_ = *(&mut v41[3] as *mut [u8; 16]);
          v244 = SUB167(v13._0_16_,9);
          v243 = SUB161(v13._0_16_,8);
          v18 = v243;
          v242._0_7_ = SUB167(v13._0_16_,1);
          v19 = SUB161(v13._0_16_,0);
          v16 = v19;
          v53 = v41[2];
          if (v53 != -1 && (v35 = *((v53 + 8) as *mut i64), *((v53 + 8) as *mut i64) = v35 + 1, v35 < 0)) {
            (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
            return;
          }
          v121 = SUB161(v13._0_16_,7);
          v120 = SUB166(v13._0_16_,1);
          v124 = SUB161(v13._0_16_,0xf);
          v123 = SUB166(v13._0_16_,9);
          v35 = *v41;
          v13._0_16_ = *((v36 + 0x1a20) as *mut [u8; 16]);
          v5._0_16_ = *((v36 + 0x1a30) as *mut [u8; 16]);
          v244 = SUB167(v13._0_16_,9);
          v243 = SUB161(v13._0_16_,8);
          v242._0_7_ = SUB167(v13._0_16_,1);
          v19 = SUB161(v13._0_16_,0);
          v248 = SUB161(v5._0_16_,0xf);
          v247 = SUB166(v5._0_16_,9);
          v246 = SUB161(v5._0_16_,8);
          v245 = SUB167(v5._0_16_,1);
          v31 = SUB161(v5._0_16_,0);
          v250 = ((*((v36 + 0x1a40) as *mut u64) as u64) >> 0x38) as u8;
          v249 = *((v36 + 0x1a40) as *mut u64) as [u8; 7];
          v22 = v16;
          v122 = v18;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v32,v35,0x109552b38);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x270,8) as *mut u64;
          if v38 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_100ca0cb8 */ panic!("kuna: unstructured goto to label_100ca0cb8");
          }
          *v38 = CONCAT71(v242._0_7_,v19);
          v38[1] = CONCAT71(v244,v243);
          v38[2] = CONCAT71(v245,v31);
          v38[3] = CONCAT17(v248,CONCAT61(v247,v246));
          v38[5] = v52;
          v38[7] = CONCAT17(v121,CONCAT61(v120,v22));
          v38[8] = CONCAT17(v124,CONCAT61(v123,v122));
          v38[0x11] = v235;
          v38[0x12] = v236;
          v38[0x13] = v237;
          v38[0x14] = v238;
          v38[0x15] = v239;
          v38[0x16] = v240;
          *(&mut v38[0xb] as *mut [u8; 16]) = v32._0_16_;
          v38[4] = CONCAT17(v250,v249);
          v38[6] = v53;
          v38[9] = v58;
          v38[10] = v51 as u64;
          v38[0x17] = v241;
          *(&mut v38[0xd] as *mut [u8; 16]) = v233._0_16_;
          *(&mut v38[0xf] as *mut [u8; 16]) = v234._0_16_;
          *(&mut v38[0x4d] as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v39 == core::ptr::null_mut__ {
// label_100ca0c9c:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
            return;
          }
          *v39 = v38 as u64;
          v39[1] = 0x109547c20;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v33,v35 + 0x298,v39,0x109547000,0x109552b38);
          v5._0_16_ = __RNvMs0_NtCsbUEgOCc5a7I_12futures_util9abortableNtB5_11AbortHandle8new_pair();
          v136 = SUB168(v5._0_16_,0);
          v127 = SUB161(v3._0_16_,0xf);
          v126 = SUB161(v3._0_16_,0xe);
          v125 = SUB167(v3._0_16_,7);
          v124 = SUB161(v3._0_16_,6);
          v123 = SUB166(v3._0_16_,0);
          v130 = CONCAT71(v81,((v80 as u64) >> 0x38) as u8);
          v129 = ((v80 as u64) >> 0x30) as u8;
          v128 = v80 as [u8; 6];
          v121 = (v64 >> 0x38) as u8;
          v120 = (v64 >> 8) as [u8; 6];
          v132 = v83;
          v131 = v82;
          v22 = v17;
          v134 = a2;
          v135 = a3;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs8hsSsqM5tuH_9delta_app13JoinAttemptIdNtBP_11JoinAttemptE11insert_fullBP_(&mut v19,&mut a1[0x4c],v51,&mut v22);
          v110 = (v253 >> 8) as [u8; 7];
          v109 = v253 as u8;
          v112 = (v254 >> 8) as [u8; 7];
          v111 = v254 as u8;
          v113 = v255;
          v114 = v256;
          v115 = v257;
          v116 = v258;
          v117 = v259;
          v118 = v260;
          v13._1_7_ = v245;
          v13[0] = v31;
          v13[8] = v246;
          v13._9_6_ = v247;
          v13[0xf] = v248;
          v106 = CONCAT17(v250,v249);
          v105 = SUB167(v13._0_16_,9);
          v104 = v246;
          v103 = v245;
          v30 = v31;
          v108 = v252;
          v107 = v251;
          if v246 != 0xff {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs8hsSsqM5tuH_9delta_app11JoinAttemptEBD_(&mut v30);
          }
          v121 = ((&mut v27 as u64) >> 0x38) as u8;
          v120 = ((&mut v27 as u64) >> 8) as [u8; 6];
          v22 = &mut v27 as u8;
          v124 = ((&mut v25 as u64) >> 0x38) as u8;
          v123 = ((&mut v25 as u64) >> 8) as [u8; 6];
          v122 = &mut v25 as u8;
          v30 = 0;
          v242._0_7_ = SUB87((&mut v22 as u64) >> 8,0);
          v19 = &mut v22 as u8;
          v244 = ((&mut a1[0x137] as u64) >> 8) as [u8; 7];
          v243 = &mut a1[0x137] as u8;
          v245 = ((&mut v30 as u64) >> 8) as [u8; 7];
          v31 = &mut v30 as u8;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*v41,&mut a1[0x137],0x107806e27,0x24,&mut v19,0x10954a9e8);
          v52 = v36;
          if v30 & 1 == 0 {
            /* kuna: unstructured goto to label_100ca0cac */ panic!("kuna: unstructured goto to label_100ca0cac");
          }
          __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut a1[0x71],v36,*v41);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*v41,*(&mut v41[1] as *mut u32),*((v41 as i64 + 0xc) as *mut u32));
          v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*v41 + 0x28,*(&mut a1[0x154] as *mut u32),*((a1 as i64 + 0xaa4) as *mut u32));
          v38 = SUB168(v13._0_16_,0);
          if (v38 != core::ptr::null_mut__ && ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v244,v243) == -0x5163a711ec642c27 && CONCAT71(v242._0_7_,v19) == -0x58713a7d42ee8aab)) {
            v43 = v66;
            v57 = v21;
            v15 = v20;
            v48 = *v38 as *mut u64;
            v1 = v38[1] as *mut i64;
            v49 = *v48;
            *v48 = v49 + 1;
            if (0xffffffffffffffff <= v49 || ((v1 != core::ptr::null_mut__ && (v53 = *v1, *v1 = v53 + 1, v53 < 0)))) {
              (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
              return;
            }
            v163 = a4[0x18];
            v164 = a4[0x19];
            v165 = a4[0x1a];
            v166 = a4[0x1b];
            v167 = a4[0x1c];
            v168 = a4[0x1d];
            v169 = a4[0x1e];
            v170 = a4[0x1f];
            v155 = a4[0x10];
            v156 = a4[0x11];
            v157 = a4[0x12];
            v158 = a4[0x13];
            v159 = a4[0x14];
            v160 = a4[0x15];
            v161 = a4[0x16];
            v162 = a4[0x17];
            v147 = a4[8];
            v148 = a4[9];
            v149 = a4[10];
            v150 = a4[0xb];
            v151 = a4[0xc];
            v152 = a4[0xd];
            v153 = a4[0xe];
            v154 = a4[0xf];
            v139 = *a4;
            v140 = a4[1];
            v141 = a4[2];
            v142 = a4[3];
            v143 = a4[4];
            v144 = a4[5];
            v145 = a4[6];
            v146 = a4[7];
            v59 = v41[1];
            v13._0_16_ = *(&mut v41[3] as *mut [u8; 16]);
            v244 = SUB167(v13._0_16_,9);
            v243 = SUB161(v13._0_16_,8);
            v242._0_7_ = SUB167(v13._0_16_,1);
            v19 = SUB161(v13._0_16_,0);
            v49 = v41[2];
            if (v49 != 0xffffffffffffffff && (v53 = *((v49 + 8) as *mut i64), *((v49 + 8) as *mut i64) = v53 + 1, v53 < 0)) {
              (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
              return;
            }
            v53 = *v41;
            v13._0_16_ = *((v36 + 0x1a20) as *mut [u8; 16]);
            v11._0_16_ = *((v36 + 0x1a30) as *mut [u8; 16]);
            v105 = SUB167(v13._0_16_,9);
            v104 = SUB161(v13._0_16_,8);
            v103 = SUB167(v13._0_16_,1);
            v30 = SUB161(v13._0_16_,0);
            v108 = SUB167(v11._0_16_,9);
            v107 = SUB161(v11._0_16_,8);
            v106 = SUB168(v11._0_16_,0);
            v110 = ((*((v36 + 0x1a40) as *mut u64) as u64) >> 8) as [u8; 7];
            v109 = *((v36 + 0x1a40) as *mut u64) as u8;
            v28 = v19;
            v96 = v242._0_7_;
            v97 = v243;
            v98 = v244;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v53,0x109552b50);
            v9[8] = v131;
            v9._0_8_ = v130;
            v9._9_7_ = v132;
            v288 = v33;
            v289 = v133;
            v290 = v134;
            v291 = v135;
            v292 = v136;
            v293 = v137;
            v294 = v138;
            v7._1_6_ = v120;
            v7[0] = v22;
            v7[7] = v121;
            v7[8] = v122;
            v7._9_6_ = v123;
            v7[0xf] = v124;
            v8[7] = v126;
            v8._0_7_ = v125;
            v8[8] = v127;
            v8._9_6_ = v128;
            v8[0xf] = v129;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3cb0,0x10) as *mut u64;
            if v40 != core::ptr::null_mut__ {
              *v40 = v63;
              v40[1] = 0;
              v40[2] = v61;
              v40[3] = v62;
              v40[4] = v57;
              *(&mut v40[5] as *mut u32) = v43;
              v40[6] = v64;
              *(&mut v40[7] as *mut u8) = v56;
              *((v40 as i64 + 0x39) as *mut u64) = v3._0_8_;
              *((v40 as i64 + 0x41) as *mut u64) = v3._8_8_;
              *((v40 as i64 + 0x49) as *mut u64) = v80;
              *((v40 as i64 + 0x51) as *mut u64) = CONCAT17(v82,v81);
              v40[0xb] = CONCAT71(v83,v82);
              v40[0x10] = v143;
              v40[0x11] = v144;
              v40[0x12] = v145;
              v40[0x13] = v146;
              v40[0xc] = v139;
              v40[0xd] = v140;
              v40[0xe] = v141;
              v40[0xf] = v142;
              v40[0x18] = v151;
              v40[0x19] = v152;
              v40[0x1a] = v153;
              v40[0x1b] = v154;
              v40[0x14] = v147;
              v40[0x15] = v148;
              v40[0x16] = v149;
              v40[0x17] = v150;
              v40[0x20] = v159;
              v40[0x21] = v160;
              v40[0x22] = v161;
              v40[0x23] = v162;
              v40[0x1c] = v155;
              v40[0x1d] = v156;
              v40[0x1e] = v157;
              v40[0x1f] = v158;
              v40[0x28] = v167;
              v40[0x29] = v168;
              v40[0x2a] = v169;
              v40[0x2b] = v170;
              v40[0x24] = v163;
              v40[0x25] = v164;
              v40[0x26] = v165;
              v40[0x27] = v166;
              v40[0x2c] = v55;
              v40[0x2d] = v54;
              v40[0x2e] = v48 as u64;
              v40[0x2f] = v1 as u64;
              v40[0x30] = a2;
              v40[0x31] = a3;
              v40[0x32] = a2;
              v40[0x33] = a3;
              v55 = a5[1];
              v40[0x34] = *a5;
              v40[0x35] = v55;
              v40[0x36] = a5[2];
              v40[0x37] = v44;
              v40[0x38] = SUB168(v5._0_16_,8);
              v40[0x39] = v51 as u64;
              *(&mut v40[0x3a] as *mut u8) = v15;
              *((v40 as i64 + 0x1d1) as *mut u8) = v14;
              v40[0x3c] = v59;
              v40[0x3d] = v49;
              v40[0x44] = CONCAT71(v110,v109);
              v40[0x40] = CONCAT71(v103,v30);
              v40[0x41] = CONCAT71(v105,v104);
              v40[0x42] = v106;
              v40[0x43] = CONCAT71(v108,v107);
              v40[0x3e] = CONCAT71(v96,v28);
              v40[0x3f] = CONCAT71(v98,v97);
              memcpy(&mut v40[0x46],&mut v19,0x3a78);
              *(&mut v40[0x795] as *mut u8) = 0;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
              if v41 != core::ptr::null_mut__ {
                *v41 = v40 as i64;
                v41[1] = 0x109547c40;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6option6OptionNtCsd3o7nXBhynO_6thread8ThreadIdEEL_EEECs8hsSsqM5tuH_9delta_app(a0,v53 + 0x298,v41,0x109547920,0x109552b50);
                return;
              }
              /* kuna: unstructured goto to label_100ca0c9c */ panic!("kuna: unstructured goto to label_100ca0c9c");
            }
            /* kuna: unstructured goto to label_100ca0cc4 */ panic!("kuna: unstructured goto to label_100ca0cc4");
          }
          /* kuna: unstructured goto to label_100ca0d18 */ panic!("kuna: unstructured goto to label_100ca0d18");
        }
        v54 = v65;
        v55 = v25;
        v243 = v70;
        v31 = v72;
        v244 = v71;
        v246 = v74;
        v245 = v73;
        v250 = ((v77 as [u8; 7]) >> 0x30) as u8;
        v249 = CONCAT61(v77 as [u8; 6],v76);
        v248 = ((v75 as [u8; 7]) >> 0x30) as u8;
        v247 = v75 as [u8; 6];
        v64 = v24;
        v242._0_7_ = SUB87(v24 >> 8,0);
        v19 = v24 as u8;
        v252 = v79;
        v251 = v78;
        v13._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a1[0x3f],&mut v19);
        v57 = SUB168(v13._0_16_,8);
        if SUB168(v13._0_16_,0) == 1 {
          v49 = a1[0x41];
          if v49 <= v57 {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v57,v49,0x10957fe08); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v48 = (a1[0x40] + v57 * 0x1570) as *mut u64;
          v53 = *v48 - 2;
          if *v48 <= 1 {
            v53 = 5;
          }
          if v53 != 1 { // branch-flip
            if v53 != 0 {
              /* kuna: unstructured goto to label_100c9fd6c */ panic!("kuna: unstructured goto to label_100c9fd6c");
            }
            v57 = v48[2];
            v49 = v48[3];
          }
          else {
            v57 = v48[6];
            v49 = v48[7];
          }
          if v49 == v54 && v57 == v55 {
            v3[7] = v72;
            v3._0_7_ = v71;
            v3._8_7_ = v73;
            v3[0xf] = v74;
            v80 = CONCAT17(v76,v75);
            v81 = v77;
            v83 = v79;
            v82 = v78;
            v53 = *(a1[0x120] as *mut i64);
            *(a1[0x120] as *mut i64) = v53 + 1;
            if v53 == -1 {
              (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
              return;
            }
            /* kuna: unstructured goto to label_100c9fb54 */ panic!("kuna: unstructured goto to label_100c9fb54");
          }
        }
// label_100c9fd6c:
        v106 = CONCAT71(v73,v72);
        v103 = (v24 >> 8) as [u8; 7];
        v30 = v24 as u8;
        v105 = v71;
        v104 = v70;
        v108 = v75;
        v107 = v74;
        v112 = v79;
        v111 = v78;
        v110 = v77;
        v109 = v76;
        v2 = *(a4 as *mut u8);
        if v2 != 0xfe {
          v13._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a1[0x3f],&mut v30);
          v57 = SUB168(v13._0_16_,8);
          if SUB168(v13._0_16_,0) == 1 {
            v49 = a1[0x41];
            if v49 <= v57 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v57,v49,0x10957fe08);
            }
            v48 = (a1[0x40] + v57 * 0x1570) as *mut u64;
            if *v48 <= 1 {
              if v2 != 0xff { // branch-flip
                v37 = (*(&mut a4[0x10] as *mut u8) != 0xff) as u32;
// label_100ca0558:
                a6 = 1;
                if v37 & 1 != 0 {
                  a6 = 2;
                }
              }
              else {
                __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread14saved_location(&mut v19,v48,&mut a4[1]);
                if v19 != 0xff {
                  memcpy(&mut v22,&mut v19,0x220);
                  v37 = __RNvMsg_Csd3o7nXBhynO_6threadNtB5_13SavedLocation8is_range(&mut v22) & 0xff;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread13SavedLocationECs8hsSsqM5tuH_9delta_app(&mut v22);
                  if v37 != 2 {
                    /* kuna: unstructured goto to label_100ca0558 */ panic!("kuna: unstructured goto to label_100ca0558");
                  }
                }
              }
            }
          }
        }
        v242._0_7_ = v103 as [u8; 7];
        v19 = v30;
        v244 = v105;
        v243 = v104;
        v248 = ((v108 as [u8; 7]) >> 0x30) as u8;
        v247 = v108 as [u8; 6];
        v246 = v107;
        v245 = (v106 >> 8) as [u8; 7];
        v31 = v106 as u8;
        v252 = v112;
        v251 = v111;
        v250 = ((v110 as [u8; 7]) >> 0x30) as u8;
        v249 = CONCAT71(v110,v109) as [u8; 7];
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27change_thread_archive_state(a1,&mut v19,0,v36,v41);
        v242._0_7_ = v103 as [u8; 7];
        v19 = v30;
        v244 = v105;
        v243 = v104;
        v248 = ((v108 as [u8; 7]) >> 0x30) as u8;
        v247 = v108 as [u8; 6];
        v246 = v107;
        v245 = (v106 >> 8) as [u8; 7];
        v31 = v106 as u8;
        v252 = v112;
        v251 = v111;
        v250 = ((v110 as [u8; 7]) >> 0x30) as u8;
        v249 = CONCAT71(v110,v109) as [u8; 7];
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32unhide_thread_primary_repository(a1,&mut v19,*v41);
        if *a5 != 0xffffffffffffffff { // branch-flip
          v242._0_7_ = v103 as [u8; 7];
          v19 = v30;
          v244 = v105;
          v243 = v104;
          v248 = ((v108 as [u8; 7]) >> 0x30) as u8;
          v247 = v108 as [u8; 6];
          v246 = v107;
          v245 = (v106 >> 8) as [u8; 7];
          v31 = v106 as u8;
          v252 = v112;
          v251 = v111;
          v250 = ((v110 as [u8; 7]) >> 0x30) as u8;
          v249 = CONCAT71(v110,v109) as [u8; 7];
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a1,&mut v19,v36,v41);
          v56 = *(a4 as *mut u8);
          if v56 != 0xfe { // branch-flip
            if v56 != 0xff { // branch-flip
              v58 = *((a4 as i64 + 1) as *mut u64);
              v121 = ((v58 as u64) >> 0x38) as u8;
              v120 = ((v58 as u64) >> 8) as [u8; 6];
              v22 = v58 as u8;
              v123 = ((*((a4 as i64 + 9) as *mut u64) as u64) >> 8) as [u8; 6];
              v122 = *((a4 as i64 + 9) as *mut u64) as u8;
              v55 = a4[3];
              v205 = a4[4];
              v206 = a4[5];
              v125 = (a4[2] >> 8) as [u8; 7];
              v124 = a4[2] as u8;
              v128 = (v55 >> 0x10) as [u8; 6];
              v127 = (v55 >> 8) as u8;
              v126 = v55 as u8;
              v211 = a4[10] as *mut i64;
              v212 = a4[0xb];
              v213 = a4[0xc];
              v214 = a4[0xd];
              v207 = a4[6];
              v208 = a4[7];
              v209 = a4[8];
              v210 = a4[9];
              v215 = a4[0xe];
              v216 = a4[0xf];
              v217 = a4[0x10];
              v218 = a4[0x11];
              v219 = a4[0x12];
              v220 = a4[0x13];
              v221 = a4[0x14];
              v222 = a4[0x15];
              v223 = a4[0x16];
              v224 = a4[0x17];
              v225 = a4[0x18];
              v226 = a4[0x19];
              v227 = a4[0x1a];
              v228 = a4[0x1b];
              v229 = a4[0x1c];
              v230 = a4[0x1d];
              v231 = a4[0x1e];
              v232 = a4[0x1f];
            }
            else {
              __RNvXsA_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAhjc_ENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&mut v19,&mut a4[1]);
              v123 = SUB76(v242._0_7_,1);
              v122 = SUB71(v242._0_7_,0);
              v121 = v19;
              v125 = v244;
              v124 = v243;
              v128 = ((v245 as [u8; 7]) >> 8) as [u8; 6];
              v127 = v245 as u8;
              v126 = v31;
            }
            v242._0_7_ = CONCAT61(v120,v22) as [u8; 7];
            v244 = CONCAT61(v123,v122);
            v243 = v121;
            v273 = v227;
            v274 = v228;
            v275 = v229;
            v276 = v230;
            v277 = v231;
            v278 = v232;
            v265 = v219;
            v266 = v220;
            v267 = v221;
            v268 = v222;
            v271 = v225;
            v272 = v226;
            v269 = v223;
            v270 = v224;
            v257 = v211;
            v258 = v212;
            v259 = v213;
            v260 = v214;
            v263 = v217;
            v264 = v218;
            v261 = v215;
            v262 = v216;
            v245 = v125;
            v31 = v124;
            v248 = ((v128 as [u8; 6]) >> 0x28) as u8;
            v247 = (CONCAT62(v128,CONCAT11(v127,v126)) >> 8) as [u8; 6];
            v246 = v126;
            v250 = (v205 >> 0x38) as u8;
            v249 = v205 as [u8; 7];
            v252 = (v206 >> 8) as [u8; 7];
            v251 = v206 as u8;
            v255 = v209;
            v256 = v210;
            v253 = v207;
            v254 = v208;
            v19 = v56;
          }
          else {
            v19 = 0xfe;
          }
          v121 = ((v103 as [u8; 7]) >> 0x30) as u8;
          v120 = v103 as [u8; 6];
          v22 = v30;
          v124 = ((v105 as [u8; 7]) >> 0x30) as u8;
          v123 = v105 as [u8; 6];
          v122 = v104;
          v129 = ((v108 as [u8; 7]) >> 0x30) as u8;
          v128 = v108 as [u8; 6];
          v127 = v107;
          v126 = (v106 >> 0x38) as u8;
          v125 = v106 as [u8; 7];
          v130 = CONCAT71(v110,v109);
          v132 = v112;
          v131 = v111;
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow21open_linked_subthread(a1,&mut v22,a5,&mut v19,v14,v36,v41);
        }
        else {
          v2 = *(a4 as *mut u8);
          if v2 != 0xff { // branch-flip
            if v2 != 0xfe {
              v172 = ((*((a4 as i64 + 1) as *mut u64) as u64) >> 0x38) as u8;
              v171 = *((a4 as i64 + 1) as *mut u64) as [u8; 7];
              v173 = *((a4 as i64 + 9) as *mut u64) as [u8; 7];
              v176 = a4[3];
              v177 = a4[4];
              v178 = a4[5];
              v175 = (a4[2] >> 8) as [u8; 7];
              v174 = a4[2] as u8;
              v183 = a4[10];
              v184 = a4[0xb];
              v185 = a4[0xc];
              v186 = a4[0xd];
              v179 = a4[6];
              v180 = a4[7];
              v181 = a4[8];
              v182 = a4[9];
              v187 = a4[0xe];
              v188 = a4[0xf];
              v189 = a4[0x10];
              v190 = a4[0x11];
              v191 = a4[0x12];
              v192 = a4[0x13];
              v193 = a4[0x14];
              v194 = a4[0x15];
              v195 = a4[0x16];
              v196 = a4[0x17];
              v197 = a4[0x18];
              v198 = a4[0x19];
              v199 = a4[0x1a];
              v200 = a4[0x1b];
              v201 = a4[0x1c];
              v202 = a4[0x1d];
              v203 = a4[0x1e];
              v204 = a4[0x1f];
              /* kuna: unstructured goto to label_100ca0834 */ panic!("kuna: unstructured goto to label_100ca0834");
            }
            v48 = a0;
            v56 = 2;
          }
          else {
            __RNvXsA_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAhjc_ENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&mut v19,&mut a4[1]);
            v173 = v242._0_7_;
            v172 = v19;
            v175 = v244;
            v174 = v243;
            v176 = CONCAT71(v245,v31);
// label_100ca0834:
            v48 = CONCAT71(v103,v30) as *mut u64;
            v5._7_8_ = v106;
            v5._0_7_ = v105;
            v5[0xf] = v107;
            v244 = SUB167(v5._0_16_,9);
            v243 = (v106 >> 8) as u8;
            v242[6] = v106 as u8;
            v242._0_6_ = ((v105 as [u8; 7]) >> 8) as [u8; 6];
            v19 = v105 as u8;
            v245 = (CONCAT17(v109,v108) >> 8) as [u8; 7];
            v31 = v108 as u8;
            v247 = ((v110 as [u8; 7]) >> 8) as [u8; 6];
            v246 = v110 as u8;
            v249 = v112;
            v248 = v111;
            v56 = v104;
          }
          if ((*(&mut a1[0x97] as *mut u8) != 0x2 && (*(&mut a1[0x9c] as *mut u8) == 0xff)) && (0xd <= (a1[0x9f] as u64))) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x9d],a1[0x9f],1);
          }
          a1[0x96] = v48 as i64;
          *(&mut a1[0x97] as *mut u8) = v56;
          a1[0x9b] = CONCAT71(v249,v248);
          *((a1 as i64 + 0x4b9) as *mut u64) = CONCAT71(v242._0_7_,v19);
          *((a1 as i64 + 0x4c1) as *mut u64) = CONCAT71(v244,v243);
          *((a1 as i64 + 0x4c9) as *mut u64) = CONCAT71(v245,v31);
          *((a1 as i64 + 0x4d1) as *mut u64) = CONCAT17(v248,CONCAT61(v247,v246));
          *(&mut a1[0x9c] as *mut u8) = v2;
          a1[0x9e] = CONCAT71(v175,v174);
          a1[0x9f] = v176;
          *((a1 as i64 + 0x4e1) as *mut u64) = CONCAT17(v172,v171);
          *((a1 as i64 + 0x4e9) as *mut u64) = CONCAT17(v174,v173);
          a1[0xa2] = v179;
          a1[0xa3] = v180;
          a1[0xa0] = v177;
          a1[0xa1] = v178;
          a1[0xaa] = v187;
          a1[0xab] = v188;
          a1[0xa8] = v185;
          a1[0xa9] = v186;
          a1[0xa6] = v183;
          a1[0xa7] = v184;
          a1[0xa4] = v181;
          a1[0xa5] = v182;
          a1[0xb2] = v195;
          a1[0xb3] = v196;
          a1[0xb0] = v193;
          a1[0xb1] = v194;
          a1[0xae] = v191;
          a1[0xaf] = v192;
          a1[0xac] = v189;
          a1[0xad] = v190;
          v11._8_8_ = v202;
          v11._0_8_ = v201;
          v12._8_8_ = v204;
          v12._0_8_ = v203;
          *(&mut a1[0xba] as *mut [u8; 16]) = v12._0_16_;
          *(&mut a1[0xb8] as *mut [u8; 16]) = v11._0_16_;
          a1[0xb6] = v199;
          a1[0xb7] = v200;
          a1[0xb4] = v197;
          a1[0xb5] = v198;
          v242._0_7_ = v103 as [u8; 7];
          v19 = v30;
          v244 = v105;
          v243 = v104;
          v248 = ((v108 as [u8; 7]) >> 0x30) as u8;
          v247 = v108 as [u8; 6];
          v246 = v107;
          v245 = (v106 >> 8) as [u8; 7];
          v31 = v106 as u8;
          v252 = v112;
          v251 = v111;
          v250 = ((v110 as [u8; 7]) >> 0x30) as u8;
          v249 = CONCAT71(v110,v109) as [u8; 7];
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a1,&mut v19,v36,v41);
          v13._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a1[0x3f],&mut v30);
          v57 = SUB168(v13._0_16_,8);
          if SUB168(v13._0_16_,0) == 1 {
            v49 = a1[0x41];
            if v49 <= v57 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v57,v49,0x10957fe08);
            }
            v48 = (a1[0x40] + v57 * 0x1570) as *mut u64;
            if *v48 <= 1 {
              v40 = core::ptr::null_mut__;
              if *(a4 as *mut u8) != 0xfe {
                v40 = a4;
              }
              v37 = __RNvNtCs5yj3heXl1W2_12delta_common10share_link15link_dimensions(v48,v40);
              v28 = v37 as u8;
              v22 = v42;
              if (v37 ^ 0xffffffff) & 0xff != 0 {
                v242._0_7_ = SUB87((&mut v30 as u64) >> 8,0);
                v19 = &mut v30 as u8;
                v244 = ((&mut v28 as u64) >> 8) as [u8; 7];
                v243 = &mut v28 as u8;
                v245 = ((&mut v22 as u64) >> 8) as [u8; 7];
                v31 = &mut v22 as u8;
                __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events13collaboration23ThreadLinkFollowedEventNCNCNCNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1R_11DeltaWindow40join_shared_thread_from_with_dispositionsc_00s3_0s0_0EB1R_(&mut v19);
              }
            }
          }
        }
        v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*v41 + 0x28,*(&mut a1[0x14a] as *mut u32),*((a1 as i64 + 0xa54) as *mut u32));
        v36 = SUB168(v13._0_16_,0);
        if (v36 != 0 && ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT71(v244,v243) == 0x22a9e62a4aef519b && CONCAT71(v242._0_7_,v19) == 0x24dcddb6fbfbadb6)) {
          v51 = *((v36 + 0x468) as *mut *mut i64);
          if v51 == core::ptr::null_mut__ {
// label_100ca0c58:
            *a0 = v24;
            a0[1] = CONCAT71(v71,v70);
            a0[2] = CONCAT71(v73,v72);
            a0[3] = CONCAT71(v75,v74);
            v4._1_7_ = v77;
            v4[0] = v76;
            v4[8] = v78;
            v4._9_7_ = v79;
            *(&mut a0[4] as *mut [u8; 16]) = v4._0_16_;
            v2 = *(a4 as *mut u8);
            /* kuna: unstructured goto to label_100ca0c70 */ panic!("kuna: unstructured goto to label_100ca0c70");
          }
          v53 = *v51;
          *v51 = v53 + 1;
          if v53 < 0 {
            (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
            return;
          }
          v55 = *((v36 + 0x468) as *mut u64);
          v13._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(&mut a1[0x3f],&mut v30);
          v57 = SUB168(v13._0_16_,8);
          if SUB168(v13._0_16_,0) != 1 { // branch-flip
// label_100ca0ad8:
            v54 = 0;
          }
          else {
            v49 = a1[0x41];
            if v49 <= v57 {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v57,v49,0x10957fe08);
            }
            if 1 < *((a1[0x40] + v57 * 0x1570) as *mut u64) {
              /* kuna: unstructured goto to label_100ca0ad8 */ panic!("kuna: unstructured goto to label_100ca0ad8");
            }
            __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(&mut v19);
            v54 = CONCAT71(v245,v31);
            if CONCAT71(v242._0_7_,v19) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v244,v243),CONCAT71(v242._0_7_,v19) << 4,1);
            }
          }
          v6[8] = v107;
          v6._0_8_ = v106;
          v6._9_7_ = v108;
          v86 = ((v103 as [u8; 7]) >> 0x18) as u32;
          v85 = CONCAT71(v103,v30) as u32;
          v88 = ((v105 as [u8; 7]) >> 0x18) as u32;
          v87 = CONCAT71(v105,v104) as u32;
          v91 = ((v108 as [u8; 7]) >> 0x18) as u32;
          v90 = SUB168(v6._0_16_,4);
          v89 = v106 as u32;
          v93 = ((v110 as [u8; 7]) >> 0x18) as u32;
          v92 = CONCAT71(v110,v109) as u32;
          v95 = ((v112 as [u8; 7]) >> 0x18) as u32;
          v94 = CONCAT71(v112,v111) as u32;
          v49 = v41[1];
          v13._0_16_ = *(&mut v41[3] as *mut [u8; 16]);
          v244 = SUB167(v13._0_16_,9);
          v243 = SUB161(v13._0_16_,8);
          v242._0_7_ = SUB167(v13._0_16_,1);
          v19 = SUB161(v13._0_16_,0);
          v57 = v41[2];
          if (v57 != 0xffffffffffffffff && (v36 = *((v57 + 8) as *mut i64), *((v57 + 8) as *mut i64) = v36 + 1, v36 < 0)) {
            (*(SoftwareBreakpoint(1,0x100ca0cac) as *mut *const ()))();
            return;
          }
          v36 = *v41;
          v28 = v19;
          v96 = v242._0_7_;
          v97 = v243;
          v98 = v244;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v36,0x109552b08);
          v283 = v134;
          v284 = v135;
          v285 = v136;
          v286 = v137;
          v287 = v138;
          v279 = CONCAT17(v121,CONCAT61(v120,v22));
          v280 = CONCAT17(v124,CONCAT61(v123,v122));
          v281 = CONCAT17(v126,v125);
          v282 = CONCAT17(v129,CONCAT61(v128,v127));
          v10[8] = v131;
          v10._0_8_ = v130;
          v10._9_7_ = v132;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x370,0x10) as *mut u64;
          if v48 != core::ptr::null_mut__ {
            *v48 = v63;
            v48[1] = 0;
            v48[2] = v61;
            v48[3] = v62;
            v48[4] = v44;
            *(&mut v48[5] as *mut u32) = v43;
            *((v48 as i64 + 0x2c) as *mut u64) = CONCAT44(v85,v84);
            *((v48 as i64 + 0x34) as *mut u64) = CONCAT44(v87,v86);
            *((v48 as i64 + 0x3c) as *mut u64) = CONCAT44(v89,v88);
            *((v48 as i64 + 0x44) as *mut u64) = v90;
            *((v48 as i64 + 0x4c) as *mut u64) = CONCAT44(v92,v91);
            *((v48 as i64 + 0x54) as *mut u64) = CONCAT44(v94,v93);
            *((v48 as i64 + 0x5c) as *mut u32) = v95;
            v48[0xc] = a2;
            v48[0xd] = a3;
            v48[0xe] = v55;
            v48[0xf] = v54;
            *(&mut v48[0x10] as *mut u8) = a6;
            v48[0x12] = v49;
            v48[0x13] = v57;
            v48[0x14] = CONCAT71(v96,v28);
            v48[0x15] = CONCAT71(v98,v97);
            memcpy(&mut v48[0x16],&mut v19,0x2b8);
            *(&mut v48[0x6d] as *mut u8) = 0;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
            if v41 != core::ptr::null_mut__ {
              *v41 = v48 as i64;
              v41[1] = 0x1095477a0;
              __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v19,v36 + 0x298,v41,0x109547000,0x109552b08);
              __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&mut v19);
              /* kuna: unstructured goto to label_100ca0c58 */ panic!("kuna: unstructured goto to label_100ca0c58");
            }
            /* kuna: unstructured goto to label_100ca0c9c */ panic!("kuna: unstructured goto to label_100ca0c9c");
          }
// label_100ca0ce8:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x370);
          /* kuna: unstructured goto to label_100ca0cf4 */ panic!("kuna: unstructured goto to label_100ca0cf4");
        }
      }
      else {
// label_100ca0cf4:
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
// label_100ca0d18:
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_thread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x26,0x1095468c0);
      v57 = v47;
      v49 = v50;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v57,v49,0x10957fe08);
    }
    v243 = 0xd;
    v121 = ((&mut v19 as u64) >> 0x38) as u8;
    v120 = ((&mut v19 as u64) >> 8) as [u8; 6];
    v22 = 0;
    v124 = ((&mut v20 as u64) >> 0x38) as u8;
    v123 = ((&mut v20 as u64) >> 8) as [u8; 6];
    v122 = &mut v20 as u8;
    v126 = ((&mut v21 as u64) >> 0x38) as u8;
    v125 = SUB87(&mut v21,0);
    v19 = a7;
    __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events13collaboration21ThreadJoinFailedEventNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1J_11DeltaWindow40join_shared_thread_from_with_disposition0EB1J_(&mut v22);
    __RNvMs_Cs8hsSsqM5tuH_9delta_appNtB4_17JoinThreadFailure12error_report(&mut v23,&mut v19);
    v23 = 1;
    v67 = 0;
    v68 = a2;
    v69 = a3;
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a1,&mut v23,1,v41);
    *(&mut a0[1] as *mut u8) = 2;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs8hsSsqM5tuH_9delta_app17JoinThreadFailureEBD_(&mut v19);
    v44 = *a5;
    if v44 != 0xffffffffffffffff && v44 != 0 {
      /* kuna: unstructured goto to label_100c9f930 */ panic!("kuna: unstructured goto to label_100c9f930");
    }
  }
  v2 = *(a4 as *mut u8);
// label_100ca0c70:
  if (v2 == 0xff && (0xd <= a4[3])) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4[1],a4[3],1);
  }
  return;
}