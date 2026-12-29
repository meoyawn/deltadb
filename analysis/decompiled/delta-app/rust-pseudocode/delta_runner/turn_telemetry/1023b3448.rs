// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::turn_telemetry::TurnTelemetryAccumulator>::new
// Address: 0x1023b3448; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs9gzNNEMJy83_12delta_runner14turn_telemetryNtB2_24TurnTelemetryAccumulator3new(mut a0: *mut u64, mut a1: u64, mut a2: *mut u8, mut a3: *mut [u8; 16]) // return-dupe
{
  let mut v1: u64; // stack - 0x2e0 | stack - 0x7f8 | x24
  let mut v2: *mut u64; // d0 | stack - 0x2b8 | stack - 0x7d0 | x21
  let mut v3: u8; // stack - 0x258 | stack - 0x2b8 | w23 | w8
  let mut v4: [u8; 7]; // stack - 0x257
  let mut v5: u8; // stack - 0x250
  let mut v6: [u8; 7]; // stack - 0x24f
  let mut v7: u8; // stack - 0x248
  let mut v8: i32; // stack - 0x247 | w12
  let mut v9: [u8; 3]; // stack - 0x243
  let mut v10: u64; // stack - 0x208 | stack - 0x210
  let mut v11: u64; // stack - 0x200 | stack - 0x208
  let mut v12: u64; // stack - 0x1f8 | stack - 0x200
  let mut v13: u64; // stack - 0x1f0 | stack - 0x1f8
  let mut v14: u64; // stack - 0x1e8 | stack - 0x1f0
  let mut v15: u64; // stack - 0x198
  let mut v16: u64; // stack - 0x190 | stack - 0x1e8
  let mut v17: u64; // stack - 0x188 | stack - 0x190
  let mut v18: u64; // stack - 0x180 | stack - 0x188
  let mut v19: u64; // stack - 0x178 | stack - 0x180
  let mut v20: u64; // stack - 0x170 | stack - 0x178
  let mut v21: u64; // stack - 0x160 | stack - 0x170
  let mut v22: u64; // stack - 0x158 | stack - 0x160
  let mut v23: u64; // stack - 0x150 | stack - 0x158
  let mut v24: u64; // stack - 0x148 | stack - 0x150
  let mut v25: u64; // stack - 0x140 | stack - 0x148
  let mut v26: u64; // stack - 0x138 | stack - 0x140
  let mut v27: u64; // stack - 0x130 | stack - 0x138
  let mut v28: u64; // stack - 0x128 | stack - 0x130
  let mut v29: u64; // stack - 0x120 | stack - 0x128
  let mut v30: u64; // stack - 0x118 | stack - 0x120
  let mut v31: u64; // stack - 0x110 | stack - 0x118
  let mut v32: u64; // stack - 0x108 | stack - 0x110
  let mut v33: u64; // stack - 0x100 | stack - 0x108
  let mut v34: u64; // stack - 0x100 | stack - 0xf8
  let mut v35: u64; // stack - 0xf0 | stack - 0xf8
  let mut v36: u64; // stack - 0xe8 | stack - 0xf0
  let mut v37: u64; // stack - 0xe0 | stack - 0xe8
  let mut v38: u64; // stack - 0xd8 | stack - 0xe0
  let mut v39: u64; // stack - 0xd0 | stack - 0xd8
  let mut v40: u64; // stack - 0xc8 | stack - 0xd0
  let mut v41: u64; // stack - 0xc0 | stack - 0xc8
  let mut v42: u64; // stack - 0xb8 | stack - 0xc0
  let mut v43: u64; // stack - 0xb0 | stack - 0xb8
  let mut v44: u64; // stack - 0xa8 | stack - 0xb0
  let mut v45: u64; // stack - 0xa0 | stack - 0xa8
  let mut v46: u64; // stack - 0x98 | stack - 0xa0
  let mut v47: [u8; 16]; // stack - 0x80
  let mut v48: u64; // stack - 0x98
  let mut v49: u64; // stack - 0x508
  let mut v50: u64; // stack - 0x2e0
  let mut v51: u64; // stack - 0x2d8
  let mut v52: u64; // stack - 0x2d0
  let mut v53: u64; // stack - 0x2c8
  let mut v54: u64; // stack - 0x2c0
  let mut v55: u64; // stack - 0x2b8
  let mut v56: u64; // stack - 0x2b0
  let mut v57: u64; // stack - 0x2a8
  let mut v58: u64; // stack - 0x2a0
  let mut v59: u64; // stack - 0x298
  let mut v60: u64; // stack - 0x290
  let mut v61: u64; // stack - 0x288
  let mut v62: u64; // stack - 0x280
  let mut v63: u64; // stack - 0x278
  let mut v64: u64; // stack - 0x270
  let mut v65: u64; // stack - 0x268
  let mut v66: u64; // stack - 0x260
  let mut v67: u8; // stack - 0x258
  let mut v68: [u8; 7]; // stack - 0x257
  let mut v69: u8; // stack - 0x250
  let mut v70: [u8; 7]; // stack - 0x24f
  let mut v71: u8; // stack - 0x248
  let mut v72: u32; // stack - 0x247
  let mut v73: [u8; 3]; // stack - 0x243
  let mut v74: u64; // stack - 0x240
  let mut v75: u64; // stack - 0x238
  let mut v76: u64; // stack - 0x230
  let mut v77: u64; // stack - 0x228
  let mut v78: u64; // stack - 0x220
  let mut v79: u64; // stack - 0x218
  let mut v80: u64; // stack - 0x210
  let mut v81: u64; // stack - 0x208
  let mut v82: u64; // stack - 0x200
  let mut v83: u64; // stack - 0x1f8
  let mut v84: u64; // stack - 0x1f0
  let mut v85: u64; // stack - 0x1e8
  let mut v86: u64; // stack - 0x1b0
  let mut v87: u64; // stack - 0x1a8
  let mut v88: u64; // stack - 0x1a0
  let mut v89: u64; // stack - 0x198
  let mut v90: u64; // stack - 0x190
  let mut v91: u64; // stack - 0x188
  let mut v92: u64; // stack - 0x180
  let mut v93: u64; // stack - 0x178
  let mut v94: u64; // stack - 0x170
  let mut v95: u64; // stack - 0x168
  let mut v96: u64; // stack - 0x160
  let mut v97: u64; // stack - 0x158
  let mut v98: u64; // stack - 0x150
  let mut v99: u64; // stack - 0x148
  let mut v100: u64; // stack - 0x140
  let mut v101: u64; // stack - 0x138
  let mut v102: u64; // stack - 0x130
  let mut v103: u64; // stack - 0x128
  let mut v104: u64; // stack - 0x120
  let mut v105: u64; // stack - 0x118
  let mut v106: u64; // stack - 0x110
  let mut v107: u64; // stack - 0x108
  let mut v108: u64; // stack - 0x100
  let mut v109: u64; // stack - 0xf8
  let mut v110: u64; // stack - 0xf0
  let mut v111: u64; // stack - 0xe8
  let mut v112: u64; // stack - 0xe0
  let mut v113: u64; // stack - 0xd8
  let mut v114: u64; // stack - 0xd0
  let mut v115: u64; // stack - 0xc8
  let mut v116: u64; // stack - 0xc0
  let mut v117: u64; // stack - 0xb8
  let mut v118: u64; // stack - 0xb0
  let mut v119: u64; // stack - 0xa8
  let mut v120: u64; // stack - 0xa0
  let mut v121: u64; // stack - 0x98
  let mut v122: u128; // stack - 0x90
  let mut v123: u128; // stack - 0x80
  let mut v124: u64; // stack - 0x2e0
  let mut v125: u64; // stack - 0x2d8
  let mut v126: u64; // stack - 0x2d0
  let mut v127: u64; // stack - 0x2c8
  let mut v128: u64; // stack - 0x2c0
  let mut v129: u64; // stack - 0x2b8
  let mut v130: u64; // stack - 0x2b0
  let mut v131: u64; // stack - 0x2a8
  let mut v132: u64; // stack - 0x2a0
  let mut v133: u64; // stack - 0x298
  let mut v134: u64; // stack - 0x290
  let mut v135: u64; // stack - 0x288
  let mut v136: u64; // stack - 0x280
  let mut v137: u64; // stack - 0x278
  let mut v138: u64; // stack - 0x270
  let mut v139: u64; // stack - 0x268
  let mut v140: u64; // stack - 0x260
  let mut v141: u8; // stack - 0x258
  let mut v142: [u8; 7]; // stack - 0x257
  let mut v143: u8; // stack - 0x250
  let mut v144: [u8; 7]; // stack - 0x24f
  let mut v145: u8; // stack - 0x248
  let mut v146: u32; // stack - 0x247
  let mut v147: [u8; 3]; // stack - 0x243
  let mut v148: u64; // stack - 0x240
  let mut v149: u64; // stack - 0x238
  let mut v150: u64; // stack - 0x230
  let mut v151: u64; // stack - 0x228
  let mut v152: u64; // stack - 0x220
  let mut v153: u64; // stack - 0x218
  let mut v154: u64; // stack - 0x210
  let mut v155: u64; // stack - 0x208
  let mut v156: u64; // stack - 0x200
  let mut v157: u64; // stack - 0x1f8
  let mut v158: u64; // stack - 0x1f0
  let mut v159: u64; // stack - 0x1e8
  let mut v160: u64; // stack - 0x1b0
  let mut v161: u64; // stack - 0x1a8
  let mut v162: u64; // stack - 0x1a0
  let mut v163: u64; // stack - 0x198
  let mut v164: u64; // stack - 0x190
  let mut v165: u64; // stack - 0x188
  let mut v166: u64; // stack - 0x180
  let mut v167: u64; // stack - 0x178
  let mut v168: u64; // stack - 0x170
  let mut v169: u64; // stack - 0x168
  let mut v170: u64; // stack - 0x160
  let mut v171: u64; // stack - 0x158
  let mut v172: u64; // stack - 0x150
  let mut v173: u64; // stack - 0x148
  let mut v174: u64; // stack - 0x140
  let mut v175: u64; // stack - 0x138
  let mut v176: u64; // stack - 0x130
  let mut v177: u64; // stack - 0x128
  let mut v178: u64; // stack - 0x120
  let mut v179: u64; // stack - 0x118
  let mut v180: u64; // stack - 0x110
  let mut v181: u64; // stack - 0x108
  let mut v182: u64; // stack - 0x100
  let mut v183: u64; // stack - 0xf8
  let mut v184: u64; // stack - 0xf0
  let mut v185: u64; // stack - 0xe8
  let mut v186: u64; // stack - 0xe0
  let mut v187: u64; // stack - 0xd8
  let mut v188: u64; // stack - 0xd0
  let mut v189: u64; // stack - 0xc8
  let mut v190: u64; // stack - 0xc0
  let mut v191: u64; // stack - 0xb8
  let mut v192: u64; // stack - 0xb0
  let mut v193: u64; // stack - 0xa8
  let mut v194: u64; // stack - 0xa0
  let mut v195: u64; // stack - 0x98
  let mut v196: u128; // stack - 0x90
  let mut v197: u128; // stack - 0x80
  let mut v198: u64; // stack - 0x2e0
  let mut v199: u64; // stack - 0x2d8
  let mut v200: u64; // stack - 0x2d0
  let mut v201: u64; // stack - 0x2c8
  let mut v202: u64; // stack - 0x2c0
  let mut v203: u64; // stack - 0x2b8
  let mut v204: u64; // stack - 0x2b0
  let mut v205: u64; // stack - 0x2a8
  let mut v206: u64; // stack - 0x2a0
  let mut v207: u64; // stack - 0x298
  let mut v208: u64; // stack - 0x290
  let mut v209: u64; // stack - 0x288
  let mut v210: u64; // stack - 0x280
  let mut v211: u64; // stack - 0x278
  let mut v212: u64; // stack - 0x270
  let mut v213: u64; // stack - 0x268
  let mut v214: u64; // stack - 0x260
  let mut v215: u8; // stack - 0x258
  let mut v216: [u8; 7]; // stack - 0x257
  let mut v217: u8; // stack - 0x250
  let mut v218: [u8; 7]; // stack - 0x24f
  let mut v219: u8; // stack - 0x248
  let mut v220: u32; // stack - 0x247
  let mut v221: [u8; 3]; // stack - 0x243
  let mut v222: u64; // stack - 0x240
  let mut v223: u64; // stack - 0x238
  let mut v224: u64; // stack - 0x230
  let mut v225: u64; // stack - 0x228
  let mut v226: u64; // stack - 0x220
  let mut v227: u64; // stack - 0x218
  let mut v228: u64; // stack - 0x210
  let mut v229: u64; // stack - 0x208
  let mut v230: u64; // stack - 0x200
  let mut v231: u64; // stack - 0x1f8
  let mut v232: u64; // stack - 0x1f0
  let mut v233: u64; // stack - 0x1e8
  let mut v234: u64; // stack - 0x1b0
  let mut v235: u64; // stack - 0x1a8
  let mut v236: u64; // stack - 0x1a0
  let mut v237: u64; // stack - 0x198
  let mut v238: u64; // stack - 0x190
  let mut v239: u64; // stack - 0x188
  let mut v240: u64; // stack - 0x180
  let mut v241: u64; // stack - 0x178
  let mut v242: u64; // stack - 0x170
  let mut v243: u64; // stack - 0x168
  let mut v244: u64; // stack - 0x160
  let mut v245: u64; // stack - 0x158
  let mut v246: u64; // stack - 0x150
  let mut v247: u64; // stack - 0x148
  let mut v248: u64; // stack - 0x140
  let mut v249: u64; // stack - 0x138
  let mut v250: u64; // stack - 0x130
  let mut v251: u64; // stack - 0x128
  let mut v252: u64; // stack - 0x120
  let mut v253: u64; // stack - 0x118
  let mut v254: u64; // stack - 0x110
  let mut v255: u64; // stack - 0x108
  let mut v256: u64; // stack - 0x100
  let mut v257: u64; // stack - 0xf8
  let mut v258: u64; // stack - 0xf0
  let mut v259: u64; // stack - 0xe8
  let mut v260: u64; // stack - 0xe0
  let mut v261: u64; // stack - 0xd8
  let mut v262: u64; // stack - 0xd0
  let mut v263: u64; // stack - 0xc8
  let mut v264: u64; // stack - 0xc0
  let mut v265: u64; // stack - 0xb8
  let mut v266: u64; // stack - 0xb0
  let mut v267: u64; // stack - 0xa8
  let mut v268: u64; // stack - 0xa0
  let mut v269: u64; // stack - 0x98
  let mut v270: u128; // stack - 0x90
  let mut v271: u128; // stack - 0x80
  let mut v272: *mut u8; // stack - 0x6c88 | x21
  let mut v273: [u8; 72]; // stack - 0x730
  let mut v274: i64; // stack - 0x6c80 | x8
  let mut v275: *mut u8; // stack - 0x6c88 | x1 | x21 | x8
  let mut v276: [u64; 16]; // stack - 0x7c0
  let mut v277: u64; // d1 | stack - 0x2e0 | stack - 0x7f8 | x24 | x8
  let mut v278: u64; // d0 | q1 | stack - 0x2d8 | stack - 0x7f0 | x8
  let mut v279: u64; // d0 | stack - 0x1b0 | stack - 0x90
  let mut v280: u64; // q0 | stack - 0x2b0 | stack - 0x7c8 | x8
  let mut v281: [u8; 128]; // stack - 0x3a30
  let mut v282: *mut i64; // stack - 0x598 | x8
  let mut v283: *mut i64; // stack - 0x570 | x8
  let mut v284: [u8; 336]; // stack - 0x6e8
  let mut v285: *mut i64; // stack - 0x548 | x8
  let mut v286: *mut i64; // stack - 0x540 | x8
  let mut v287: *mut i64; // stack - 0x538 | x8
  let mut v288: *mut i64; // stack - 0x530 | x8
  let mut v289: *mut i64; // stack - 0x528 | x8
  let mut v290: *mut i64; // stack - 0x520 | x8
  let mut v291: *mut i64; // stack - 0x590 | x8
  let mut v292: [*mut i64; 2]; // stack - 0x588 | x8
  let mut v293: *mut i64; // stack - 0x518 | x8
  let mut v294: *mut i64; // stack - 0x568 | x8
  let mut v295: [*mut i64; 2]; // stack - 0x560 | x8
  let mut v296: [u8; 128]; // stack - 0x6c50
  let mut v297: [i64; 77]; // stack - 0x6bd0
  let mut v298: [u64; 289]; // stack - 0x6968
  let mut v299: [i64; 77]; // stack - 0x39b0
  let mut v300: [u64; 1505]; // stack - 0x3748
  let mut v301: u64; // tmp_ldxn | x8
  let mut v302: u64; // tmp_ldxn | x8
  let mut v303: u64; // tmp_ldxn | x8
  let mut v304: i64; // tmp_ldxn | x8
  let mut v305: u32; // stack - 0x3a48 | stack - 0x6c68 | w0 | w8
  let mut v306: u64; // q0 | stack - 0x1b0 | x0 | x24
  let mut v307: i64; // stack - 0x4e8 | stack - 0x510 | stack - 0x550 | stack - 0x578 | tmp_ldxn | x20 | x22 | x8 | x9
  let mut v308: *mut u64; // x22
  let mut v309: u8; // w25
  let mut v310: u64; // d0 | d2 | stack - 0x240 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x7f0 | stack - 0x7f8 | stack - 0xf0 | x24 | x8
  let mut v311: u64; // d0 | q0 | stack - 0x190 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x7e8 | stack - 0x7f0
  let mut v312: u64; // d0 | d1 | q0 | stack - 0x150 | stack - 0x2a0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x7e0 | stack - 0x7e8
  let mut v313: u64; // d1 | q0 | q1 | stack - 0x108 | stack - 0x258 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x7d8 | stack - 0x7e0
  let mut v314: u64; // q0 | q1 | q2 | stack - 0x238 | stack - 0x2b0 | stack - 0x2c0 | stack - 0x7c8 | stack - 0x7d8 | stack - 0xe8
  let mut v315: u64; // q0 | stack - 0x188 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2d8 | stack - 0x7c8
  let mut v316: u64; // q0 | stack - 0x148 | stack - 0x298 | stack - 0x2a0 | stack - 0x2a8
  let mut v317: u64; // d1 | stack - 0x100 | stack - 0x250 | stack - 0x298 | stack - 0x2a0
  let mut v318: u64; // d1 | d3 | stack - 0x230 | stack - 0x290 | stack - 0x298 | stack - 0xe0
  let mut v319: u64; // d1 | stack - 0x180 | stack - 0x288 | stack - 0x290 | stack - 0x2d0
  let mut v320: u64; // d1 | stack - 0x140 | stack - 0x280 | stack - 0x288 | stack - 0x290
  let mut v321: u64; // d1 | stack - 0x1a8
  let mut v322: [u8; 16]; // q1 | stack - 0x90
  let mut v323: u64; // q1 | stack - 0x248 | stack - 0x278 | stack - 0x280 | stack - 0xf8
  let mut v324: u64; // q1 | q3 | stack - 0x228 | stack - 0x270 | stack - 0x278 | stack - 0xd8
  let mut v325: u64; // q1 | stack - 0x178 | stack - 0x268 | stack - 0x270 | stack - 0x2c8 | x8
  let mut v326: u64; // q1 | stack - 0x138 | stack - 0x260 | stack - 0x268 | stack - 0x288 | x8
  let mut v327: u64; // q1 | stack - 0x1a0
  let mut v328: u64; // d2 | stack - 0x170 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | x8
  let mut v329: u64; // d2 | stack - 0x130 | stack - 0x238 | stack - 0x240 | stack - 0x280
  let mut v330: *mut u64; // d0 | q1 | q2 | stack - 0x168 | stack - 0x2b8 | stack - 0x7d0 | x27 | x8 | x9
  let mut v331: u64; // q2 | stack - 0x128 | stack - 0x230 | stack - 0x238 | stack - 0x278
  let mut v332: u64; // d3 | stack - 0x160 | stack - 0x228 | stack - 0x230 | stack - 0x2b0
  let mut v333: u64; // d3 | stack - 0x120 | stack - 0x220 | stack - 0x228 | stack - 0x270
  let mut v334: u64; // q3 | stack - 0x158 | stack - 0x218 | stack - 0x220 | stack - 0x2a8
  let mut v335: u64; // q3 | stack - 0x118 | stack - 0x210 | stack - 0x218 | stack - 0x268
  let mut v336: [u8; 12]; // w1:x0
  let mut v337: u64; // stack - 0x6c78
  let mut v338: i64; // stack - 0x6c70 | x9
  let mut v339: u32; // stack - 0x6c68 | w8
  let mut v340: u64; // stack - 0x6060
  let mut v341: u32; // stack - 0x3a48 | w8
  let mut v342: u64; // stack - 0x840 | x8
  let mut v343: i64; // stack - 0x838 | x8
  let mut v344: u64; // stack - 0x830
  let mut v345: u64; // stack - 0x828
  let mut v346: u64; // stack - 0x820
  let mut v347: u64; // d1 | stack - 0x2e0 | stack - 0x7f8 | x24 | x8
  let mut v348: u64; // d0 | q1 | stack - 0x2d8 | stack - 0x7f0 | x8
  let mut v349: u64; // d0 | q0 | stack - 0x2d0 | stack - 0x7e8
  let mut v350: u64; // d1 | q0 | stack - 0x2c8 | stack - 0x7e0
  let mut v351: u64; // d1 | q1 | stack - 0x2c0 | stack - 0x7d8
  let mut v352: *mut u64; // d0 | q1 | stack - 0x2b8 | stack - 0x7d0 | x9
  let mut v353: u64; // q0 | stack - 0x2b0 | stack - 0x7c8 | x8
  let mut v354: *mut *mut u8; // stack - 0x740 | x8
  let mut v355: u8; // stack - 0x738
  let mut v356: i64; // stack - 0x578 | x22
  let mut v357: i64; // stack - 0x550 | x22
  let mut v358: i64; // stack - 0x510 | x8
  let mut v359: u64; // stack - 0x508
  let mut v360: i64; // stack - 0x4f8 | x8
  let mut v361: i64; // stack - 0x4f0 | x8
  let mut v362: i64; // stack - 0x4e8 | x20
  let mut v363: u64; // d0 | q0 | stack - 0x2d0 | stack - 0x7e8
  let mut v364: u64; // d1 | q0 | stack - 0x2c8 | stack - 0x7e0
  let mut v365: u64; // d1 | q1 | stack - 0x2c0 | stack - 0x7d8
  let mut v366: *mut u64; // d0 | q1 | stack - 0x2b8 | stack - 0x7d0 | w23 | w8 | x21
  let mut v367: u64; // stack - 0x2a8
  let mut v368: u64; // stack - 0x2a0
  let mut v369: u64; // stack - 0x298
  let mut v370: u64; // stack - 0x290
  let mut v371: u64; // stack - 0x288
  let mut v372: u64; // stack - 0x280
  let mut v373: u64; // stack - 0x278
  let mut v374: u64; // stack - 0x270
  let mut v375: u64; // stack - 0x268 | x8
  let mut v376: u64; // d0 | stack - 0x110 | stack - 0x260 | x8
  let mut v377: u8; // stack - 0x258 | w8
  let mut v378: [u8; 7]; // stack - 0x257
  let mut v379: u8; // stack - 0x250
  let mut v380: [u8; 7]; // stack - 0x24f
  let mut v381: u8; // stack - 0x248
  let mut v382: i32; // stack - 0x247 | w12
  let mut v383: [u8; 3]; // stack - 0x243
  let mut v384: u64; // stack - 0x240 | w8
  let mut v385: u64; // stack - 0x238
  let mut v386: u64; // stack - 0x230
  let mut v387: u64; // stack - 0x228
  let mut v388: u64; // d0 | stack - 0x220 | stack - 0xd0
  let mut v389: u64; // q0 | stack - 0x218 | stack - 0xc8
  let mut v390: u64; // d1 | stack - 0x210 | stack - 0xc0
  let mut v391: u64; // q1 | stack - 0x208 | stack - 0xb8
  let mut v392: u64; // d0 | d2 | stack - 0x200 | stack - 0xb0
  let mut v393: u64; // q0 | q2 | stack - 0x1f8 | stack - 0xa8
  let mut v394: u64; // d1 | d3 | stack - 0x1f0 | stack - 0xa0
  let mut v395: u64; // q1 | q3 | stack - 0x1e8 | stack - 0x98
  let mut v396: u64; // q0 | stack - 0x1a8 | stack - 0x88
  let mut v397: u64; // d1 | stack - 0x1a0 | stack - 0x80
  let mut v398: u64; // q1 | stack - 0x198 | stack - 0x78
  let mut v399: u64; // stack - 0x190
  let mut v400: u64; // stack - 0x188
  let mut v401: u64; // stack - 0x180
  let mut v402: u64; // stack - 0x178
  let mut v403: u64; // stack - 0x170
  let mut v404: *mut u64; // stack - 0x168
  let mut v405: u64; // stack - 0x160
  let mut v406: u64; // stack - 0x158
  let mut v407: u64; // stack - 0x150
  let mut v408: u64; // stack - 0x148
  let mut v409: u64; // stack - 0x140
  let mut v410: u64; // stack - 0x138
  let mut v411: u64; // stack - 0x130
  let mut v412: u64; // stack - 0x128
  let mut v413: u64; // stack - 0x120
  let mut v414: u64; // stack - 0x118
  let mut v415: u64; // stack - 0x110
  let mut v416: u64; // stack - 0x108
  let mut v417: u64; // stack - 0x100
  let mut v418: u64; // stack - 0xf8
  let mut v419: u64; // stack - 0xf0
  let mut v420: u64; // stack - 0xe8
  let mut v421: u64; // stack - 0xe0
  let mut v422: u64; // stack - 0xd8
  let mut v423: u64; // stack - 0xd0
  let mut v424: u64; // stack - 0xc8
  let mut v425: u64; // stack - 0xc0
  let mut v426: u64; // stack - 0xb8
  let mut v427: u64; // stack - 0xb0
  let mut v428: u64; // stack - 0xa8
  let mut v429: u64; // stack - 0xa0
  let mut v430: u64; // stack - 0x98
  let mut v431: [u8; 16]; // d0 | q0 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x7e8 | stack - 0x7f0 | stack - 0x90
  let mut v432: [u8; 16]; // d1 | q1 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x7d8 | stack - 0x7e0 | stack - 0x80
  
  v340 = 0;
  v275 = a2;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v273);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24transcript_anchor_ranges(&mut v274,v273);
  v355 = 0;
  v354 = &mut v275;
  loop {
    v1 = v347;
    v347 = 0xfffffffffffffffe;
    if v1 != 0xfffffffffffffffe { // branch-flip
      v277 = v1;
      v278 = v348;
      v363 = v349;
      v364 = v350;
      v365 = v351;
      v366 = v352;
      v280 = v353;
    }
    else {
      __RNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB8_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB8_10SeekPrefixE0Cs9gzNNEMJy83_12delta_runner(&mut v277,&mut v274);
    }
    v347 = v277;
    if v1 == 0xffffffffffffffff {
      break;
    }
    v431._8_8_ = v312;
    v431._0_8_ = v311;
    v432._8_8_ = v314;
    v432._0_8_ = v313;
    if v277 == 0xfffffffffffffffe {
      __RNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB8_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB8_10SeekPrefixE0Cs9gzNNEMJy83_12delta_runner(&mut v277,&mut v274);
      v353 = v280;
      v349 = v363;
      v350 = v364;
      v351 = v365;
      v352 = v366;
      v348 = v278;
    }
    v330 = v276;
    if v277 != 0xffffffffffffffff {
      v330 = v352;
    }
    v388 = v330[8];
    v389 = v330[9];
    v390 = v330[10];
    v391 = v330[0xb];
    v392 = v330[0xc];
    v393 = v330[0xd];
    v394 = v330[0xe];
    v395 = v330[0xf];
    v376 = *v330;
    v313 = v330[1];
    v317 = v330[2];
    v323 = v330[3];
    v378 = (v313 >> 8) as [u8; 7];
    v377 = v313 as u8;
    v380 = (v317 >> 8) as [u8; 7];
    v379 = v317 as u8;
    v383 = (v323 >> 0x28) as [u8; 3];
    v382 = (v323 >> 8) as i32;
    v381 = v323 as u8;
    v310 = v330[4];
    v314 = v330[5];
    v318 = v330[6];
    v324 = v330[7];
    v311 = *v2;
    v315 = v2[1];
    v319 = v2[2];
    v325 = v2[3];
    v328 = v2[4];
    v330 = v2[5] as *mut u64;
    v332 = v2[6];
    v334 = v2[7];
    v312 = v2[8];
    v316 = v2[9];
    v320 = v2[10];
    v326 = v2[0xb];
    v329 = v2[0xc];
    v331 = v2[0xd];
    v333 = v2[0xe];
    v335 = v2[0xf];
    v279 = v431._0_8_;
    v396 = v431._8_8_;
    v397 = v432._0_8_;
    v398 = v432._8_8_;
    v347 = v277;
    memcpy(&mut v278,&mut v279,0x120);
    v272 = v275;
    v277 = v1;
    v3 = v366 as u8;
    if v366 as u8 == *v275 {
      v305 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v280,&mut v275[8]);
      if (v3 != 0x2 || (v305 == 0)) {
        v305 ^= 1;
        if v3 == 0x2 {
          v305 = 1;
        }
        if v305 & 1 == 0 {
// label_1023b3734:
          v309 = 1;
          v355 = 1;
          if (v1 <= 2 && (v1 == 2)) {
            (**((v278 + 0x20) as *mut *mut *const ()))(v365,v363,v364);
          }
          /* kuna: unstructured goto to label_1023b3780 */ panic!("kuna: unstructured goto to label_1023b3780");
        }
      }
      else if (v384 as u8 == v272[0x78] && ((v376 == *(&mut v272[0x58] as *mut u64) && (v377 == v272[0x60])))) {
        if v377 != b'\0' { // branch-flip
          if CONCAT17(v381,v380) == *(&mut v272[0x69] as *mut i64) && CONCAT17(v379,v378) == *(&mut v272[0x61] as *mut i64) {
// label_1023b3714:
            if (v375 == *(&mut v272[0x50] as *mut u64) && (v366._1_1_ == v272[1])) {
              /* kuna: unstructured goto to label_1023b3734 */ panic!("kuna: unstructured goto to label_1023b3734");
            }
          }
        }
        else if (CONCAT17(v379,v378) == *(&mut v272[0x61] as *mut i64) && CONCAT17(v381,v380) == *(&mut v272[0x69] as *mut i64)) && v382 == *(&mut v272[0x71] as *mut i32) {
          /* kuna: unstructured goto to label_1023b3714 */ panic!("kuna: unstructured goto to label_1023b3714");
        }
      }
    }
    if v1 != 2 { // branch-flip
      if v1 == 1 {
        v309 = 0;
// label_1023b3780:
        v305 = v339;
        if v339 != 0 {
          v307 = 0;
          v339 = 0;
          loop {
            if v296[v307] != 0xff {
              (**((*((v297 as i64 + v307) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v297 as i64 + v307 + 0x18) as *mut u64),*((v297 as i64 + v307 + 8) as *mut u64),*((v297 as i64 + v307 + 0x10) as *mut u64));
            }
            if *((v298 as i64 + v307) as *mut u64) != 0xffffffffffffffff && 2 <= *((v298 as i64 + v307) as *mut u64) {
              (**((*((v298 as i64 + v307 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v298 as i64 + v307 + 0x20) as *mut u64),*((v298 as i64 + v307 + 0x10) as *mut u64),*((v298 as i64 + v307 + 0x18) as *mut u64));
            }
            v307 += 800;
            if !(v305 as u64 * 800 - v307 != 0) {
              break;
            }
          }
        }
        if v342 != 0xffffffffffffffff && 1 < v342 {
          (**((v343 + 0x20) as *mut *mut *const ()))(v346,v344,v345);
        }
        v341 = v305;
        if v305 != 0 {
          v307 = 0;
          v341 = 0;
          loop {
            if v281[v307] != 0xff {
              (**((*((v299 as i64 + v307) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v299 as i64 + v307 + 0x18) as *mut u64),*((v299 as i64 + v307 + 8) as *mut u64),*((v299 as i64 + v307 + 0x10) as *mut u64));
            }
            if *((v300 as i64 + v307) as *mut u64) != 0xffffffffffffffff && 2 <= *((v300 as i64 + v307) as *mut u64) {
              (**((*((v300 as i64 + v307 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v300 as i64 + v307 + 0x20) as *mut u64),*((v300 as i64 + v307 + 0x10) as *mut u64),*((v300 as i64 + v307 + 0x18) as *mut u64));
            }
            v307 += 800;
            if !(v305 as u64 * 800 - v307 != 0) {
              break;
            }
          }
        }
        if v347 == 2 {
          (**((v348 + 0x20) as *mut *mut *const ()))(v351,v349,v350);
        }
        v307 = *v282;
        *v282 = v307 + -1;
        if v307 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1C_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB35_16transcript_index17TranscriptSummaryENtNtBI_9allocator11RcAllocatorEE9drop_slowB35_(&mut v282);
        }
        if v291 != core::ptr::null_mut__ {
          v307 = *v291;
          *v291 = v307 + -1;
          if v307 + -1 != 0 { // branch-flip
            v307 = *v292[0] + -1;
            *v292[0] = v307;
          }
          else {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBI_5btree11BTreeNodeIdB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsiugNVz9J4Up_9redaction(&mut v291);
            v307 = *v292[0] + -1;
            *v292[0] = v307;
          }
          if v307 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBI_5btree11BTreeNodeIdNtNtBI_9allocator11RcAllocatorEE9drop_slowCs15iMtICOo7S_15inline_terminal(v292);
          }
        }
        if v307 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_EECs9gzNNEMJy83_12delta_runner(v307);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBG_5btree11BTreeNodeIdEECs9gzNNEMJy83_12delta_runner(v307 + 0x28);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v307,0x58,8);
        }
        if (v293 != core::ptr::null_mut__ && (v307 = *v293, *v293 = v307 + -1, v307 + -1 == 0)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtB7_3vec3VecB1J_ENtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v293);
          v307 = *v283 + -1;
          *v283 = v307;
        }
        else {
          v307 = *v283 + -1;
          *v283 = v307;
        }
        if v307 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1C_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillENtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v283);
        }
        if v294 != core::ptr::null_mut__ {
          v307 = *v294;
          *v294 = v307 + -1;
          if v307 + -1 != 0 { // branch-flip
            v307 = *v295[0] + -1;
            *v295[0] = v307;
          }
          else {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBI_5btree11BTreeNodeIdB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsiugNVz9J4Up_9redaction(&mut v294);
            v307 = *v295[0] + -1;
            *v295[0] = v307;
          }
          if v307 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBI_5btree11BTreeNodeIdNtNtBI_9allocator11RcAllocatorEE9drop_slowCs15iMtICOo7S_15inline_terminal(v295);
          }
        }
        if v307 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_EECs9gzNNEMJy83_12delta_runner(v307);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBG_5btree11BTreeNodeIdEECs9gzNNEMJy83_12delta_runner(v307 + 0x28);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v307,0x58,8);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4text4TextNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs9gzNNEMJy83_12delta_runner(v284);
        v307 = *v285;
        *v285 = v307 + -1;
        LORelease();
        if v307 != 1 { // branch-flip
          v307 = *v286;
          *v286 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdNtNtCsd3o7nXBhynO_6thread15message_segment18AgentActorMetadataNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2u_(&mut v285);
          v307 = *v286;
          *v286 = v307 + -1;
          LORelease();
        }
        if v302 != 1 { // branch-flip
          v307 = *v287;
          *v287 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2H_(&mut v286);
          v307 = *v287;
          *v287 = v307 + -1;
          LORelease();
        }
        if v301 != 1 { // branch-flip
          v307 = *v288;
          *v288 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtBJ_10CowHashMapNtNtB1Q_5delta7ActorIduNtNtBL_9allocator12ArcAllocatorEB3k_EE9drop_slowCsd3o7nXBhynO_6thread(&mut v287);
          v307 = *v288;
          *v288 = v307 + -1;
          LORelease();
        }
        if v303 != 1 { // branch-flip
          v307 = *v289;
          *v289 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v288);
          v307 = *v289;
          *v289 = v307 + -1;
          LORelease();
        }
        if v307 != 1 { // branch-flip
          v307 = *v290;
          *v290 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtBJ_10CowHashMapB1M_uNtNtBL_9allocator12ArcAllocatorEB32_EE9drop_slowCsd3o7nXBhynO_6thread(&mut v289);
          v307 = *v290;
          *v290 = v307 + -1;
          LORelease();
        }
        if v307 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v290);
        }
        if v307 != -1 {
          if v307 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v307 << 7,8);
          }
          if v362 != 0 {
            v308 = (v361 + 0x110) as *mut u64;
            v307 = v362;
            loop {
              v304 = *(*v308 as *mut i64);
              *(*v308 as *mut i64) = v304 + -1;
              LORelease();
              if v304 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v308);
              }
              v308 = &mut v308[0x27];
              v307 -= 1;
              if !(v307 != 0) {
                break;
              }
            }
          }
          if v360 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v361,v360 * 0x138,8);
          }
        }
        v306 = *(&mut v275[0x48] as *mut u64);
        v321 = *(&mut v275[0x50] as *mut u64);
        v327 = *(&mut v275[0x58] as *mut u64);
        a0[0xd] = *(&mut v275[0x40] as *mut u64);
        a0[0xe] = v306;
        a0[0xf] = v321;
        a0[0x10] = v327;
        v306 = *(&mut v275[0x68] as *mut u64);
        v321 = *(&mut v275[0x70] as *mut u64);
        v327 = *(&mut v275[0x78] as *mut u64);
        a0[0x11] = *(&mut v275[0x60] as *mut u64);
        a0[0x12] = v306;
        a0[0x13] = v321;
        a0[0x14] = v327;
        v306 = *(&mut v275[8] as *mut u64);
        v321 = *(&mut v275[0x10] as *mut u64);
        v327 = *(&mut v275[0x18] as *mut u64);
        a0[5] = *(v275 as *mut u64);
        a0[6] = v306;
        a0[7] = v321;
        a0[8] = v327;
        v322 = *(&mut v275[0x30] as *mut [u8; 16]);
        *(&mut a0[9] as *mut [u8; 16]) = *(&mut v275[0x20] as *mut [u8; 16]);
        *(&mut a0[0xb] as *mut [u8; 16]) = v322;
        v336 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
        v306 = __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread15tool_call_count(a1);
        __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(&mut v274,a1);
        *(&mut a0[2] as *mut [u8; 16]) = *a3;
        a0[4] = *(a3[1] as *mut u64);
        *a0 = SUB128(v336,0);
        *(&mut a0[1] as *mut i32) = SUB124(v336,8);
        *(&mut a0[0x17] as *mut u8) = v309;
        *((a0 as i64 + 0xb9) as *mut bool) = v338 != 0;
        a0[0x15] = v306;
        a0[0x16] = 0;
        if v274 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v337,v274 << 4,1);
        return;
      }
    }
    else {
      (**((v278 + 0x20) as *mut *mut *const ()))(v365,v363,v364);
    }
  }
  v309 = 1;
  /* kuna: unstructured goto to label_1023b3780 */ panic!("kuna: unstructured goto to label_1023b3780");
}
