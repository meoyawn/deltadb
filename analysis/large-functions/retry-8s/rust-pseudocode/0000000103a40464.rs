// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103a40464; symbol: __RNvMs7_NtCs5yj3heXl1W2_12delta_common10onboardingNtB5_21LlmProviderOnboarding26render_subscription_option

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_NtCs5yj3heXl1W2_12delta_common10onboardingNtB5_21LlmProviderOnboarding26render_subscription_option(mut a0: u64, mut a1: *mut u8, mut a2: *mut [u8; 16], mut a3: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x5180 | stack - 0x51b7 | stack - 0x51b8
  let mut v2: [u8; 16]; // q0 | stack - 0x5198 | stack - 0x519f | stack - 0x51a0
  let mut v3: [u8; 16]; // q0 | stack - 0x3111 | stack - 0x3118 | stack - 0x3119 | stack - 0x3120 | stack - 0x3140
  let mut v4: [u8; 16]; // q0 | stack - 0x1889 | stack - 0x1890 | stack - 0x1891 | stack - 0x1898
  let mut v5: [u8; 16]; // q0 | q1 | q2 | q3 | stack - 0x1024 | stack - 0x1028 | stack - 0x3120 | stack - 0x51c0 | stack - 0x778 | stack - 0x90
  let mut v6: [u8; 16]; // q0 | stack - 0x1011 | stack - 0x1018 | stack - 0x101c | stack - 0x1020 | stack - 0x28b0
  let mut v7: [u8; 16]; // q0 | stack - 0x77c | stack - 0x780 | stack - 0x784 | stack - 0x788
  let mut v8: [u8; 16]; // q0 | stack - 0x77c | stack - 0x780 | stack - 0x784 | stack - 0x788
  let mut v9: [u8; 16]; // q0 | stack - 0x770 | stack - 0x774 | stack - 0x778 | stack - 0x798
  let mut v10: [u8; 16]; // q1 | stack - 0x770 | stack - 0x774 | stack - 0x778
  let mut v11: [u8; 16]; // q1 | stack - 0x770 | stack - 0x774 | stack - 0x778
  let mut v12: [u8; 16]; // stack - 0x9e8
  let mut v13: u64; // stack - 0x1891 | stack - 0x1898
  let mut v14: u64; // stack - 0x3119 | stack - 0x3120
  let mut v15: [u8; 16]; // q0 | stack - 0x3ca0 | w8
  let mut v16: [u8; 16]; // q0 | stack - 0x52b0 | w8
  let mut v17: [u8; 1016]; // stack - 0x4c30
  let mut v18: [u8; 1016]; // stack - 0x4700
  let mut v19: [u8; 1016]; // stack - 0x41d0
  let mut v20: [u8; 24]; // stack - 0x3700
  let mut v21: i32; // stack - 0x1030 | w8
  let mut v22: [u8; 104]; // stack - 0x3d08
  let mut v23: [u8; 16]; // stack - 0x36e0
  let mut v24: [u8; 144]; // stack - 0x13d0
  let mut v25: [u8; 104]; // stack - 0x4238
  let mut v26: i64; // d0 | stack - 0x5300 | w8
  let mut v27: [i32; 2]; // stack - 0x784 | stack - 0x788 | w8
  let mut v28: [u8; 104]; // stack - 0xb68
  let mut v29: [u8; 104]; // stack - 0x4768
  let mut v30: i32; // stack - 0x1030 | stack - 0x28c0 | w8
  let mut v31: [u8; 24]; // stack - 0x2320
  let mut v32: [u8; 1224]; // stack - 0x5160
  let mut v33: i64; // d0 | stack - 0x1dd0
  let mut v34: [u8; 24]; // stack - 0x1090
  let mut v35: u64; // d0 | stack - 0x1029 | stack - 0xa0
  let mut v36: [i32; 4]; // stack - 0x77c | stack - 0x780 | stack - 0x784 | stack - 0x788 | stack - 0x79c | stack - 0x7a0 | stack - 0x7a4 | stack - 0x7a8 | w8
  let mut v37: [u8; 112]; // stack - 0x1908
  let mut v38: [u8; 1224]; // stack - 0x2300
  let mut v39: [u8; 24]; // stack - 0x828
  let mut v40: [u8; 104]; // stack - 0x1e38
  let mut v41: [u8; 104]; // stack - 0x4c98
  let mut v42: i64; // d0 | stack - 0x51d0 | w8
  let mut v43: *mut i64; // q1 | stack - 0x5278 | x8
  let mut v44: *mut i64; // d1 | stack - 0x5260 | x8
  let mut v45: *mut i64; // q0 | stack - 0x5248 | x8
  let mut v46: *mut i64; // d0 | stack - 0x5230 | x8
  let mut v47: *mut i64; // q0 | stack - 0x51e8 | x8
  let mut v48: *mut i64; // d1 | stack - 0x5200 | x8
  let mut v49: i64; // d0 | stack - 0x52e0 | w8
  let mut v50: [u8; 32]; // q0 | q1 | stack - 0x1020 | stack - 0x1030 | stack - 0x76a0
  let mut v51: [u8; 24]; // stack - 0x76b8
  let mut v52: *mut i64; // q1 | stack - 0x5218 | x8
  let mut v53: *mut i64; // stack - 0x52c0 | x24 | x8
  let mut v54: [u8; 1016]; // stack - 0x7640
  let mut v55: [u64; 20]; // stack - 0x7110
  let mut v56: [u8; 1328]; // stack - 0x6a28
  let mut v57: [u8; 24]; // stack - 0x6478
  let mut v58: [u8; 1016]; // stack - 0x6340
  let mut v59: [u8; 1433]; // stack - 0x5e10
  let mut v60: [u8; 104]; // stack - 0x5e78
  let mut v61: [u8; 1016]; // stack - 0x5850
  let mut v62: [u8; 104]; // stack - 0x5388
  let mut v63: [u8; 140]; // stack - 0x6ac0
  let mut v64: [u8; 16]; // q0 | stack - 0x1880 | stack - 0x1881 | stack - 0xa90
  let mut v65: *mut i64; // stack - 0x51b0 | x8
  let mut v66: i64; // d0 | stack - 0x5320
  let mut v67: u8; // stack - 0x51a0 | w8
  let mut v68: i64; // tmp_ldxn | x0 | x21 | x8
  let mut v69: i64; // tmp_ldxn | x8
  let mut v70: *mut [u8; 16]; // x0 | x22
  let mut v71: *mut i64; // x0 | x21
  let mut v72: *mut u64; // x0 | x20
  let mut v73: u8; // stack - 0x5220 | w21 | w8
  let mut v74: *mut u64; // stack - 0x1260 | stack - 0x9f8 | x19
  let mut v75: *mut i64; // stack - 0xa00 | x20 | x8
  let mut v76: *mut [u8; 16]; // stack - 0x1268 | stack - 0x98 | x21
  let mut v77: *mut i64; // stack - 0x52c0 | stack - 0x6ad8 | x24
  let mut v78: *mut [u8; 16]; // x27
  let mut v79: *mut u64; // x28
  let mut v80: u64; // d0 | d8 | q0 | ram 0x106fee0c0 | stack - 0x788 | stack - 0x954 | stack - 0xa0 | x24
  let mut v81: u64; // q0
  let mut v82: u64; // d1 | q1
  let mut v83: u64; // d2 | q1
  let mut v84: u64; // q2
  let mut v85: [u8; 16]; // d0 | q0 | q1 | stack - 0x52b8 | stack - 0x76d8 | stack - 0x76e0 | x8 | x9
  let mut v86: u32; // stack - 0x7680
  let mut v87: u32; // stack - 0x767c
  let mut v88: u64; // q0 | stack - 0x7678
  let mut v89: u64; // d1 | stack - 0x7670
  let mut v90: u64; // q1 | stack - 0x7668
  let mut v91: u64; // d0 | stack - 0x7660
  let mut v92: u32; // stack - 0x7658
  let mut v93: u32; // stack - 0x7654
  let mut v94: u64; // d1 | stack - 0x7650
  let mut v95: u64; // q1 | stack - 0x7648
  let mut v96: i64; // stack - 0x7248 | x8
  let mut v97: u64; // stack - 0x7070
  let mut v98: *mut [u8; 16]; // stack - 0x6ae0 | x22
  let mut v99: *mut i64; // stack - 0x6ad8 | x24
  let mut v100: u8; // stack - 0x6a34 | w8
  let mut v101: u64; // stack - 0x6a30 | x8
  let mut v102: u64; // stack - 0x64f8
  let mut v103: u64; // stack - 0x64e8
  let mut v104: u64; // stack - 0x64e0
  let mut v105: [u8; 16]; // q0 | ram 0x10776b620 | stack - 0x64d8
  let mut v106: u32; // stack - 0x64c8
  let mut v107: u8; // stack - 0x64a8
  let mut v108: u8; // stack - 0x64a0
  let mut v109: u64; // d0 | stack - 0x649f
  let mut v110: [u8; 7]; // stack - 0x6497
  let mut v111: u8; // stack - 0x1021 | stack - 0x6490
  let mut v112: [u8; 7]; // stack - 0x648f
  let mut v113: u64; // q0 | stack - 0x6488
  let mut v114: u8; // stack - 0x6460
  let mut v115: u8; // stack - 0x6448
  let mut v116: u8; // stack - 0x6430
  let mut v117: u64; // stack - 0x6418
  let mut v118: u64; // stack - 0x6408
  let mut v119: u64; // stack - 0x63f8
  let mut v120: u64; // stack - 0x63e8
  let mut v121: u64; // stack - 0x63d8
  let mut v122: u64; // stack - 0x63d0
  let mut v123: u64; // stack - 0x63c8
  let mut v124: u64; // stack - 0x63c0
  let mut v125: u64; // stack - 0x63b8
  let mut v126: u64; // stack - 0x63b0
  let mut v127: u64; // stack - 0x63a8
  let mut v128: u32; // stack - 0x63a0
  let mut v129: u32; // stack - 0x638c
  let mut v130: u32; // stack - 0x6378
  let mut v131: u8; // stack - 0x6374
  let mut v132: u8; // stack - 0x6360
  let mut v133: u64; // d0 | ram 0x107ebe3c0 | stack - 0x634c
  let mut v134: i64; // stack - 0x5f48 | x8
  let mut v135: u8; // stack - 0x5877
  let mut v136: u64; // stack - 0x5860 | x8
  let mut v137: u8; // stack - 0x5858
  let mut v138: i64; // stack - 0x5458 | x8
  let mut v139: i64; // q0 | stack - 0x5318
  let mut v140: i64; // stack - 0x5310 | x8
  let mut v141: *mut i64; // q0 | stack - 0x52f8 | x8
  let mut v142: i64; // stack - 0x52f0 | x8
  let mut v143: *mut i64; // q0 | stack - 0x52d8 | x8
  let mut v144: u64; // stack - 0x52d0 | x8
  let mut v145: i64; // stack - 0x52b8 | stack - 0x76e0 | x8 | x9
  let mut v146: [u8; 16]; // q1 | stack - 0x52a0
  let mut v147: u64; // d0 | stack - 0x5290
  let mut v148: u64; // q0 | stack - 0x5288
  let mut v149: u64; // d1 | stack - 0x5280 | w8
  let mut v150: u64; // d0 | stack - 0x5270
  let mut v151: u64; // q0 | stack - 0x5268 | w8
  let mut v152: u64; // q1 | stack - 0x5258
  let mut v153: u64; // d0 | stack - 0x5250 | w8
  let mut v154: u64; // d1 | stack - 0x5240
  let mut v155: u64; // q1 | stack - 0x5238 | w8
  let mut v156: u64; // q0 | stack - 0x5228
  let mut v157: u8; // stack - 0x5220 | w21 | w8
  let mut v158: [u8; 7]; // stack - 0x521f
  let mut v159: u8; // stack - 0x5210
  let mut v160: [u8; 7]; // stack - 0x520f
  let mut v161: u64; // q0 | stack - 0x5208 | w8
  let mut v162: u64; // q1 | stack - 0x51f8
  let mut v163: u64; // d0 | stack - 0x51f0 | w8
  let mut v164: u64; // d1 | stack - 0x51e0
  let mut v165: u64; // q1 | stack - 0x51d8
  let mut v166: *mut i64; // q0 | stack - 0x51c8 | x8
  let mut v167: u64; // stack - 0x51c0
  let mut v168: u8; // stack - 0x51b8 | w8
  let mut v169: [u8; 7]; // stack - 0x51b7
  let mut v170: u64; // stack - 0x51a8 | x8
  let mut v171: [u8; 7]; // stack - 0x519f
  let mut v172: u64; // q0 | stack - 0x1028 | stack - 0x5198
  let mut v173: u64; // stack - 0x1020 | stack - 0x5190 | x8
  let mut v174: u64; // stack - 0x5170 | stack - 0x51a8 | x8
  let mut v175: i64; // stack - 0x4838 | x8
  let mut v176: i64; // stack - 0x4308 | x8
  let mut v177: i64; // stack - 0x3dd8 | x8
  let mut v178: u64; // stack - 0x3c90 | x8
  let mut v179: u32; // stack - 0x3760
  let mut v180: u32; // stack - 0x3720
  let mut v181: u8; // stack - 0x36e8
  let mut v182: u64; // stack - 0x1dc0 | stack - 0x36d0 | x8
  let mut v183: u32; // stack - 0x31a0
  let mut v184: u64; // stack - 0x3130 | x8
  let mut v185: u8; // stack - 0x3128
  let mut v186: [u8; 7]; // stack - 0x3118
  let mut v187: u8; // stack - 0x3111
  let mut v188: [u8; 7]; // stack - 0x3110
  let mut v189: u8; // stack - 0x3109
  let mut v190: [u8; 7]; // stack - 0x3108
  let mut v191: u64; // stack - 0x3080 | stack - 0x6a30 | stack - 0x950 | x8
  let mut v192: u64; // stack - 0x2bf0
  let mut v193: u64; // stack - 0x2be0
  let mut v194: u64; // stack - 0x2bd8
  let mut v195: u64; // stack - 0x2bd0
  let mut v196: u32; // stack - 0x2bc8
  let mut v197: u32; // stack - 0x2bc0
  let mut v198: u8; // stack - 0x2ba0
  let mut v199: u8; // stack - 0x2b98
  let mut v200: u64; // d0 | stack - 0x2b97
  let mut v201: [u8; 7]; // stack - 0x1890 | stack - 0x2b8f
  let mut v202: u8; // stack - 0x1889 | stack - 0x2b88
  let mut v203: [u8; 7]; // stack - 0x1888 | stack - 0x2b87
  let mut v204: u64; // q0 | stack - 0x2b80
  let mut v205: u8; // stack - 0x2b70
  let mut v206: u8; // stack - 0x2b58
  let mut v207: u8; // stack - 0x2b40
  let mut v208: u8; // stack - 0x2b28
  let mut v209: *mut [u8; 16]; // stack - 0x2b10 | x0
  let mut v210: u64; // stack - 0x2b08
  let mut v211: u64; // stack - 0x2b00
  let mut v212: *mut [u8; 16]; // stack - 0x2af0 | x0
  let mut v213: u64; // stack - 0x2ae8
  let mut v214: u64; // stack - 0x2ae0
  let mut v215: [u8; 16]; // q0 | stack - 0x2ab0 | stack - 0x2ac0 | stack - 0x2ad0
  let mut v216: [u8; 16]; // q0 | stack - 0x2ab0 | stack - 0x2ac0 | stack - 0x2ad0
  let mut v217: [u8; 16]; // q0 | stack - 0x2ab0 | stack - 0x2ac0 | stack - 0x2ad0
  let mut v218: u64; // stack - 0x2aa0
  let mut v219: u32; // stack - 0x2a98
  let mut v220: u32; // stack - 0x2a84
  let mut v221: u32; // stack - 0x2a70
  let mut v222: u8; // stack - 0x2a6c
  let mut v223: u8; // stack - 0x2a58
  let mut v224: u64; // d8 | ram 0x106fee0c0 | stack - 0x2a44 | stack - 0x954
  let mut v225: u64; // stack - 0x2a38
  let mut v226: u32; // stack - 0x2940
  let mut v227: u32; // stack - 0x2938
  let mut v228: u32; // stack - 0x2930
  let mut v229: u32; // stack - 0x291c
  let mut v230: u32; // stack - 0x2908
  let mut v231: u32; // stack - 0x28f4
  let mut v232: u8; // stack - 0x28e0
  let mut v233: u16; // stack - 0x28cc
  let mut v234: u16; // stack - 0x28ca
  let mut v235: u8; // stack - 0x28c8
  let mut v236: u32; // stack - 0x102c | stack - 0x28bc
  let mut v237: u32; // stack - 0x1028 | stack - 0x28b8
  let mut v238: u32; // stack - 0x1024 | stack - 0x28b4
  let mut v239: u32; // stack - 0x1020 | stack - 0x28b0
  let mut v240: [u8; 12]; // stack - 0x28ac
  let mut v241: u32; // stack - 0x2380
  let mut v242: u32; // stack - 0x2340
  let mut v243: u8; // stack - 0x2308
  let mut v244: u64; // q0 | stack - 0x1dc8
  let mut v245: u64; // stack - 0x1dc0 | x8
  let mut v246: i64; // stack - 0x19d8 | x8
  let mut v247: [u8; 7]; // stack - 0x1890
  let mut v248: u8; // stack - 0x1889
  let mut v249: [u8; 7]; // stack - 0x1888
  let mut v250: u8; // stack - 0x1881
  let mut v251: [u8; 7]; // stack - 0x1880
  let mut v252: u64; // d0 | stack - 0x1878
  let mut v253: u16; // stack - 0x1870
  let mut v254: [u8; 6]; // stack - 0x186e
  let mut v255: u64; // d0 | ram 0x10778cce0 | stack - 0x1340
  let mut v256: *mut [u8; 16]; // stack - 0x1268 | x0 | x21 | x22
  let mut v257: *mut u64; // stack - 0x1260 | x19
  let mut v258: u16; // stack - 0x11e4
  let mut v259: u8; // stack - 0x11b8
  let mut v260: u64; // stack - 0x11b0
  let mut v261: u64; // stack - 0x1150
  let mut v262: u32; // stack - 0x10f0
  let mut v263: u32; // stack - 0x10e8
  let mut v264: u32; // stack - 0x1098
  let mut v265: u8; // stack - 0x1078
  let mut v266: u32; // stack - 0x1060
  let mut v267: u32; // stack - 0x104c
  let mut v268: u8; // stack - 0x1038
  let mut v269: u16; // stack - 0x1037
  let mut v270: u32; // stack - 0x102c
  let mut v271: u32; // stack - 0x1028
  let mut v272: u32; // stack - 0x1021 | stack - 0x1024 | stack - 0x1f0 | stack - 0x6490
  let mut v273: u32; // stack - 0x1020 | stack - 0x28b0
  let mut v274: u32; // stack - 0x1019 | stack - 0x101c
  let mut v275: [u8; 7]; // stack - 0x1018
  let mut v276: u8; // stack - 0x1011
  let mut v277: u64; // d0 | stack - 0x1010
  let mut v278: u64; // q0 | stack - 0x1008 | stack - 0x7678
  let mut v279: u64; // d1 | stack - 0x1000 | stack - 0x7670
  let mut v280: u64; // q1 | stack - 0x7668 | stack - 0xff8
  let mut v281: u64; // d0 | stack - 0x7660 | stack - 0xff0
  let mut v282: u64; // q0 | stack - 0xfe8
  let mut v283: u64; // d1 | stack - 0x7650 | stack - 0xfe0
  let mut v284: u64; // q1 | stack - 0x7648 | stack - 0xfd8
  let mut v285: u8; // stack - 0xfd0
  let mut v286: u64; // d0 | stack - 0xfcf
  let mut v287: [u8; 7]; // stack - 0x3118 | stack - 0xfc7
  let mut v288: u8; // stack - 0x3111 | stack - 0xfc0
  let mut v289: [u8; 7]; // stack - 0x3110 | stack - 0xfbf
  let mut v290: u64; // q0 | stack - 0xfb8
  let mut v291: u64; // stack - 0xfa8
  let mut v292: u64; // stack - 0xfa0
  let mut v293: u64; // d0 | stack - 0x1878 | stack - 0xf78
  let mut v294: u64; // q0 | stack - 0xf70
  let mut v295: u64; // stack - 0xf68
  let mut v296: u64; // stack - 0xb00
  let mut v297: u64; // stack - 0xaec | stack - 0xaf0
  let mut v298: u64; // stack - 0xae8
  let mut v299: u64; // stack - 0xae0
  let mut v300: u32; // stack - 0xad8
  let mut v301: u32; // stack - 0xad0
  let mut v302: u32; // stack - 0xab0
  let mut v303: u8; // stack - 0xaa8
  let mut v304: u64; // d0 | stack - 0xaa7
  let mut v305: [u8; 7]; // stack - 0x1890 | stack - 0xa9f
  let mut v306: u8; // stack - 0x1889 | stack - 0xa98
  let mut v307: [u8; 7]; // stack - 0x1888 | stack - 0xa97
  let mut v308: u64; // stack - 0xa80 | x8
  let mut v309: u8; // stack - 0xa78
  let mut v310: u8; // stack - 0xa68
  let mut v311: u8; // stack - 0xa50
  let mut v312: u8; // stack - 0xa38
  let mut v313: u64; // stack - 0xa20
  let mut v314: u64; // stack - 0xa10
  let mut v315: *mut i64; // stack - 0xa00 | x0 | x20 | x21
  let mut v316: *mut u64; // stack - 0x9f8 | x19
  let mut v317: [u8; 16]; // q0 | stack - 0x9f0
  let mut v318: [u8; 16]; // q0 | q1 | stack - 0x9c0 | stack - 0x9d0 | stack - 0x9e0
  let mut v319: [u8; 16]; // q0 | q2 | stack - 0x9c0 | stack - 0x9d0 | stack - 0x9e0
  let mut v320: [u8; 16]; // q0 | stack - 0x9c0 | stack - 0x9d0 | stack - 0x9e0
  let mut v321: u64; // d0 | stack - 0x9b0
  let mut v322: i64; // q0 | stack - 0x9a4 | stack - 0x9a8
  let mut v323: [u8; 16]; // q3 | stack - 0x9a0
  let mut v324: u64; // d1 | stack - 0x990
  let mut v325: u64; // q1 | stack - 0x988
  let mut v326: u64; // d0 | stack - 0x980
  let mut v327: u64; // q0 | stack - 0x978
  let mut v328: u64; // d0 | stack - 0x970
  let mut v329: u64; // q0 | stack - 0x968
  let mut v330: u64; // d2 | stack - 0x960
  let mut v331: u32; // stack - 0x958
  let mut v332: u32; // stack - 0x954
  let mut v333: u32; // stack - 0x950
  let mut v334: u32; // stack - 0x94c
  let mut v335: u64; // stack - 0x948
  let mut v336: u64; // stack - 0x8e8
  let mut v337: u32; // stack - 0x888
  let mut v338: u32; // stack - 0x880
  let mut v339: u32; // stack - 0x830
  let mut v340: u8; // stack - 0x810
  let mut v341: u32; // stack - 0x7f8
  let mut v342: u32; // stack - 0x7e4
  let mut v343: u8; // stack - 0x7d0
  let mut v344: u16; // stack - 0x7cf
  let mut v345: i64; // d0 | stack - 0x5300 | stack - 0x7c0
  let mut v346: *mut i64; // q0 | stack - 0x52f8 | stack - 0x7b8
  let mut v347: i64; // stack - 0x52f0 | stack - 0x7b0 | x8
  let mut v348: u32; // stack - 0x778 | stack - 0x798
  let mut v349: [u8; 12]; // stack - 0x794
  let mut v350: u32; // stack - 0x780
  let mut v351: u32; // stack - 0x77c
  let mut v352: u32; // stack - 0x778
  let mut v353: u32; // stack - 0x774
  let mut v354: u64; // stack - 0x770
  let mut v355: u64; // stack - 0x258
  let mut v356: u64; // stack - 0x248
  let mut v357: u64; // stack - 0x240
  let mut v358: u64; // stack - 0x238
  let mut v359: u32; // stack - 0x230
  let mut v360: u32; // stack - 0x228
  let mut v361: u32; // stack - 0x208
  let mut v362: u8; // stack - 0x200
  let mut v363: u64; // d0 | stack - 0x1ff
  let mut v364: [u8; 7]; // stack - 0x1f7
  let mut v365: u8; // stack - 0x1021 | stack - 0x1f0
  let mut v366: [u8; 7]; // stack - 0x1ef
  let mut v367: u8; // stack - 0x1019 | stack - 0x1e8 | stack - 0x5220 | w21
  let mut v368: [u8; 7]; // stack - 0x1018 | stack - 0x1e7
  let mut v369: u8; // stack - 0x1d8 | stack - 0x91
  let mut v370: [u8; 7]; // stack - 0x1d7 | stack - 0x90
  let mut v371: u8; // stack - 0x1d0
  let mut v372: u8; // stack - 0x1c0
  let mut v373: u8; // stack - 0x1a8
  let mut v374: u8; // stack - 0x190
  let mut v375: u64; // stack - 0x178
  let mut v376: u64; // stack - 0x168
  let mut v377: u64; // stack - 0x158
  let mut v378: u64; // stack - 0x148
  let mut v379: [u8; 16]; // q0 | stack - 0x118 | stack - 0x128 | stack - 0x138
  let mut v380: [u8; 16]; // q0 | stack - 0x118 | stack - 0x128 | stack - 0x138
  let mut v381: [u8; 16]; // q0 | stack - 0x118 | stack - 0x128 | stack - 0x138
  let mut v382: u64; // stack - 0x108
  let mut v383: u32; // stack - 0x100
  let mut v384: u32; // stack - 0xec
  let mut v385: u32; // stack - 0xd8
  let mut v386: u8; // stack - 0xd4
  let mut v387: u8; // stack - 0xc0
  let mut v388: u64; // d8 | ram 0x106fee0c0 | stack - 0x954 | stack - 0xac
  let mut v389: [u8; 7]; // stack - 0x98
  let mut v390: u8; // stack - 0x5210 | stack - 0x91
  let mut v391: [u8; 7]; // stack - 0x520f | stack - 0x90
  let mut v392: u8; // stack - 0x89
  let mut v393: u64; // stack - 0x88
  let mut v394: u64; // stack - 0x1e0
  
  v97 = 0;
  v79 = &mut v13;
  v78 = &mut v14 as *mut [u8; 16];
  v74 = v15 as *mut u64;
  v76 = &mut a2[4];
  if (*v76)[0] == 0xff {
    v85._0_16_ = *a2;
    v33 = *(a2[1] as *mut i64);
    v244 = *(&mut a2[1][8] as *mut u64);
    v245 = *(a2[2] as *mut u64);
    v75 = ((a2[0x11][9] as u8) as u64) as *mut i64;
    v15._0_16_ = *(&mut a2[2][8] as *mut [u8; 16]);
    v178 = *(&mut a2[3][8] as *mut u64);
    if a2[0x11][9] & 1 != 0 { // branch-flip
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v50,0xb4);
      v92 = 0x3f600000;
      v86 = 0xe;
      v188 = SUB167(dat_10975ffb0,9);
      v187 = SUB161(dat_10975ffb0,8);
      v186 = SUB167(dat_10975ffb0,1);
      v14._7_1_ = SUB161(dat_10975ffb0,0);
      v190 = ((dat_10975ffc0 as u64) >> 8) as [u8; 7];
      v189 = dat_10975ffc0 as u8;
      __RNvMNtNtCsknDSj2gI8Pz_4gpui8elements9animationNtB2_9Animation3new(&mut v13,2,0);
      v253 = 0x100;
      v294 = CONCAT62(v254,0x100);
      v293 = v252;
      v285 = 7;
      v286 = CONCAT17(v14._7_1_,v14._0_7_);
      v287 = v186;
      v290 = CONCAT71(v190,v189);
      v289 = v188;
      v288 = v187;
      v277 = CONCAT44(v87,v86);
      v278 = v88;
      v279 = v89;
      v280 = v90;
      v282 = CONCAT44(v93,v92);
      v281 = v91;
      v283 = v94;
      v284 = v95;
      v272 = SUB164(v50._0_16_,0xc);
      v271 = SUB164(v50._0_16_,8);
      v270 = SUB164(v50._0_16_,4);
      v21 = v50._0_16_ as i32;
      v276 = SUB161(v50._16_16_,0xf);
      v275 = SUB167(v50._16_16_,8);
      v274 = SUB164(v50._16_16_,4);
      v273 = v50._16_16_ as u32;
      v295 = 1;
      v291 = 1;
      v292 = 0x10975f0e0;
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements9animation16AnimationElementNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconEECs5yj3heXl1W2_12delta_common(v51,&mut v21);
    }
    else {
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v54,0x10975ff98);
      *((v96 + 0x1e8) as *mut u64) = 0x3f60000000000001;
      *((v96 + 0x1f0) as *mut u64) = 0x3f60000000000001;
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(v51,v54);
    }
    v79 = v55;
    v13._7_1_ = ((&mut v33 as u64) >> 0x38) as u8;
    v13._0_7_ = SUB87(&mut v33,0);
    v248 = 0;
    v247 = 0x105907f40;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v21,0x1093b9012,&mut v13);
    v80 = CONCAT44(v272,v271);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,v80,CONCAT44(v274,v273));
    if CONCAT44(v270,v21) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,CONCAT44(v270,v21),1);
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v56,0x109759b60);
    v272._0_3_ = (CONCAT17(v13._7_1_,v13._0_7_) >> 0x28) as [u8; 3];
    v271 = SUB74(v13._0_7_,1);
    v270._3_1_ = v13._0_7_ as u8;
    v274._0_3_ = (CONCAT17(v248,v247) >> 0x28) as [u8; 3];
    v273 = SUB74(v247,1);
    v272._3_1_ = v247 as u8;
    v275 = (CONCAT17(v250,v249) >> 8) as [u8; 7];
    v274._3_1_ = v249 as u8;
    v108 = 2;
    v109 = CONCAT44(v270,v21);
    v110 = CONCAT44(v272,v271) as [u8; 7];
    v113 = CONCAT71(v275,v274._3_1_);
    v112 = (CONCAT35(v274 as [u8; 3],v247 as [u8; 5]) >> 8) as [u8; 7];
    v132 = 0xff;
    v128 = 0;
    v129 = 0;
    v106 = 0xffffffff;
    v102 = 0;
    v130 = 0x1010101;
    v77 = v57 as *mut i64;
    v57[0] = 0xff;
    v114 = 0xff;
    v115 = 0xff;
    v116 = 0xff;
    v117 = 0;
    v118 = 0;
    v119 = 0;
    v120 = 0;
    v103 = 0;
    v104 = 8;
    v121 = 0;
    v122 = 0;
    v123 = 0;
    v124 = 0;
    v125 = 0;
    v126 = 0;
    v127 = 0;
    v107 = 2;
    v131 = 2;
    v133 = dat_107ebe3c0;
    v105._0_16_ = dat_10776b620;
    v111 = v272._3_1_;
    if v15[0] == 0x19 {
      /* kuna: unstructured goto to label_103a41f70 */ panic!("kuna: unstructured goto to label_103a41f70");
    }
    v66 = *(&mut a2[2][8] as *mut i64);
    v139 = *(a2[3] as *mut i64);
    v140 = *(&mut a2[3][8] as *mut i64);
    /* kuna: unstructured goto to label_103a41898 */ panic!("kuna: unstructured goto to label_103a41898");
  }
  v26 = *(a2[1] as *mut i64);
  v141 = *(&mut a2[1][8] as *mut *mut i64);
  v49 = *(&mut a2[2][8] as *mut i64);
  v143 = *(a2[3] as *mut *mut i64);
  v161 = *(&mut a2[0xe][8] as *mut u64);
  v48 = *(a2[0xf] as *mut *mut i64);
  v162 = *(&mut a2[0xf][8] as *mut u64);
  v160 = ((*(a2[0xe] as *mut u64) as u64) >> 8) as [u8; 7];
  v159 = *(a2[0xe] as *mut u64) as u8;
  v163 = *(a2[0x10] as *mut u64);
  v47 = *(&mut a2[0x10][8] as *mut *mut i64);
  v164 = *(a2[0x11] as *mut u64);
  v165 = *(&mut a2[0x11][8] as *mut u64);
  v153 = *(a2[10] as *mut u64);
  v45 = *(&mut a2[10][8] as *mut *mut i64);
  v154 = *(a2[0xb] as *mut u64);
  v155 = *(&mut a2[0xb][8] as *mut u64);
  v46 = *(a2[0xc] as *mut *mut i64);
  v156 = *(&mut a2[0xc][8] as *mut u64);
  v52 = *(&mut a2[0xd][8] as *mut *mut i64);
  v158 = ((*(a2[0xd] as *mut u64) as u64) >> 8) as [u8; 7];
  v157 = *(a2[0xd] as *mut u64) as u8;
  v147 = *(a2[6] as *mut u64);
  v148 = *(&mut a2[6][8] as *mut u64);
  v149 = *(a2[7] as *mut u64);
  v43 = *(&mut a2[7][8] as *mut *mut i64);
  v150 = *(a2[8] as *mut u64);
  v151 = *(&mut a2[8][8] as *mut u64);
  v44 = *(a2[9] as *mut *mut i64);
  v152 = *(&mut a2[9][8] as *mut u64);
  v16._0_16_ = *v76;
  v146._0_16_ = a2[5];
  v77 = *(*a2 as *mut *mut i64);
  v85._0_8_ = *((*a2 as i64 + 8) as *mut i64);
  v142 = *(a2[2] as *mut i64);
  v144 = *(&mut a2[3][8] as *mut u64);
  v53 = v77;
  v145 = v85._0_8_;
  if v16[0] != 0xff { // branch-flip
    a1 = v16;
    v42 = *(*v76 as *mut i64);
    v166 = *(&mut a2[4][8] as *mut *mut i64);
    v5._0_16_ = a2[5];
    v169 = SUB167(v5._0_16_,9);
    v168 = SUB161(v5._0_16_,8);
    v167 = SUB168(v5._0_16_,0);
    v170 = SUB168(a2[6],8);
    v65 = SUB168(a2[6],0);
    if v77 != core::ptr::null_mut__ {
      if v42 as u8 != 0x19 { // branch-flip
        v270 = ((*(*v76 as *mut u64) as u64) >> 0x20) as u32;
        v21 = *(*v76 as *mut u64) as i32;
        v272 = ((*(&mut a2[4][8] as *mut u64) as u64) >> 0x20) as u32;
        v271 = *(&mut a2[4][8] as *mut u64) as u32;
        v274 = ((*(a2[5] as *mut u64) as u64) >> 0x20) as u32;
        v273 = *(a2[5] as *mut u64) as u32;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v21,&mut v42);
      }
      v172 = CONCAT44(v272,v271);
      v171 = (CONCAT44(v270,v21) >> 8) as [u8; 7];
      v67 = v21 as u8;
      v173 = CONCAT44(v274,v273);
      v1._1_7_ = v169;
      v1[0] = v168;
      v1._8_8_ = v65 as u64;
      v174 = v170;
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v17,0x109760220);
      *((v175 + 0x1e8) as *mut u64) = 0x3f80000000000002;
      *((v175 + 0x1b8) as *mut u64) = 0x3e80000000000001;
      *((v175 + 0x1c0) as *mut u64) = 0x3e80000000000001;
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v18,0x109760238);
      *((v176 + 0x1e8) as *mut u64) = 0x3f80000000000002;
      *((v176 + 0x27c) as *mut u8) = 6;
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v19,0x109760250);
      *((v177 + 0x1b8) as *mut u64) = 0x3e80000000000001;
      *((v177 + 0x1c0) as *mut u64) = 0x3e80000000000001;
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v15);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v20,0x10829ad11,5);
      v181 = 0;
      v179 = 2;
      v180 = 0xe;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v21,v15,0x10975f0c8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v22,&mut v21);
      memcpy(&mut v13,v19,0x530);
      if v67 != 0x19 { // branch-flip
        v270 = ((v171 as [u8; 7]) >> 0x18) as u32;
        v21 = CONCAT71(v171,v67) as i32;
        v272 = ((v172 as u64) >> 0x20) as u32;
        v271 = v172 as u32;
        v274 = ((v173 as u64) >> 0x20) as u32;
        v273 = v173 as u32;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v21,&mut v67);
      }
      v5._8_4_ = v271;
      v5._0_8_ = CONCAT44(v270,v21);
      v5._12_4_ = v272;
      v187 = ((v272 as u32) >> 0x18) as u8;
      v186 = SUB167(v5._0_16_,8);
      v14._7_1_ = ((v270 as u32) >> 0x18) as u8;
      v14._0_7_ = SUB87(CONCAT44(v270,v21),0);
      v189 = ((v274 as u32) >> 0x18) as u8;
      v188 = CONCAT44(v274,v273) as [u8; 7];
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v23);
      v3[7] = v14._7_1_;
      v3._0_7_ = v14._0_7_;
      v3._8_7_ = v186;
      v3[0xf] = v187;
      v184 = CONCAT17(v189,v188);
      v185 = 0;
      v183 = 2;
      __RNvXs0_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtB7_10label_like11LabelCommon11buffer_font(&mut v21,v23,*a3);
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v14,&mut v21,0x10975f0c8);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v24,&mut v14);
      memcpy(&mut v14,&mut v13,0x530);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v21,&mut v14);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v25,&mut v21);
      memcpy(&mut v21,v18,0x530);
      v14._7_1_ = ((&mut v26 as u64) >> 0x38) as u8;
      v14._0_7_ = SUB87(&mut v26,0);
      v187 = 0;
      v186 = 0x105907f40;
      v74 = &mut v14;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v13,0x1093b90b6,&mut v14);
      v68 = CONCAT17(v13._7_1_,v13._0_7_);
      a2 = CONCAT17(v248,v247) as *mut [u8; 16];
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v27,a2,CONCAT17(v250,v249));
      if v68 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,v68,1);
      }
      v76 = 0x1010101 as *mut [u8; 16];
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v14,0x109759b60);
      v80 = dat_106fee0c0;
      v247 = SUB87(CONCAT44(v27[1],v27[0]) >> 8,0);
      v13._7_1_ = v27[0] as u8;
      v249 = (CONCAT44(v351,v350) >> 8) as [u8; 7];
      v248 = v350 as u8;
      v251 = (CONCAT44(v353,v352) >> 8) as [u8; 7];
      v250 = v352 as u8;
      v199 = 2;
      v200 = CONCAT17(v13._7_1_,v13._0_7_);
      v201 = v247;
      v204 = CONCAT71(v251,v250);
      v203 = v249;
      v202 = v248;
      v222 = 5;
      v223 = 0xff;
      v219 = 0;
      v220 = 0;
      v196 = 0xffffffff;
      v197 = 0xffffffff;
      v192 = 0;
      v221 = 0x1010101;
      v205 = 0xff;
      v206 = 0xff;
      v207 = 0xff;
      v208 = 0xff;
      v209 = core::ptr::null_mut__;
      v211 = 0;
      v224 = dat_106fee0c0;
      v212 = core::ptr::null_mut__;
      v214 = 0;
      v193 = 0;
      v194 = 8;
      v195 = 0;
      v218 = 0;
      v215._0_16_ = ZEXT816(0);
      v198 = 2;
      v235 = 1;
      v233 = 0x4a;
      v229 = 0;
      v230 = 0xffffffff;
      v234 = 0xffff;
      v231 = 0xffffffff;
      v232 = 0xff;
      v225 = 0xfffffffffffffffd;
      v228 = 0;
      v226 = 0;
      v227 = 2;
      v216._0_16_ = v215._0_16_;
      v217._0_16_ = v215._0_16_;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,0x10829ad16,9);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v70 != core::ptr::null_mut__ { // branch-flip
        v4[7] = v13._7_1_;
        v4._0_7_ = v13._0_7_;
        v4._8_7_ = v247;
        v4[0xf] = v248;
        *v70 = v4._0_16_;
        *(v70[1] as *mut u64) = CONCAT17(v250,v249);
        v209 = v70;
        v210 = 0x10975dbd0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v70 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103a41f58 */ panic!("kuna: unstructured goto to label_103a41f58");
        }
        v2._1_7_ = v171;
        v2[0] = v67;
        v2._8_8_ = v172;
        *v70 = v2._0_16_;
        *(v70[1] as *mut u64) = v173;
        v212 = v70;
        v213 = 0x109760268;
        __RNvXsi_NtNtNtCsEUXNfmgVVH_2ui10components6button11icon_buttonNtB5_10IconButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v13,&mut v14,0x10975f0c8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v28,&mut v13);
        memcpy(&mut v13,&mut v21,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v21,&mut v13);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v29,&mut v21);
        memcpy(&mut v21,v17,0x530);
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v30);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v31,0x10829ad1f,0x37);
        v243 = 0;
        v241 = 2;
        v242 = 0xe;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v13,&mut v30,0x10975f0c8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v28,&mut v13);
        memcpy(v32,&mut v21,0x530);
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v33,0x109760298);
        *((v246 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v246 + 0x1b8) as *mut u64) = 0x3e80000000000001;
        *((v246 + 0x1c0) as *mut u64) = 0x3e80000000000001;
        v13._7_1_ = ((&mut v26 as u64) >> 0x38) as u8;
        v13._0_7_ = SUB87(&mut v26,0);
        v248 = 0;
        v247 = 0x105907f40;
        v78 = &mut v13 as *mut [u8; 16];
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v21,0x1093b90d5,&mut v13);
        v68 = CONCAT44(v270,v21);
        a2 = CONCAT44(v272,v271) as *mut [u8; 16];
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v27,a2,CONCAT44(v274,v273));
        if v68 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,v68,1);
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v21,0x109759b60);
        v247 = SUB87(CONCAT44(v27[1],v27[0]) >> 8,0);
        v13._7_1_ = v27[0] as u8;
        v249 = (CONCAT44(v351,v350) >> 8) as [u8; 7];
        v248 = v350 as u8;
        v251 = (CONCAT44(v353,v352) >> 8) as [u8; 7];
        v250 = v352 as u8;
        v303 = 2;
        v304 = CONCAT17(v13._7_1_,v13._0_7_);
        v305 = v247;
        v64._1_7_ = v251;
        v64[0] = v250;
        v307 = v249;
        v306 = v248;
        v326 = CONCAT35(v326._5_3_,0x500000000);
        v329 = CONCAT71(v329._1_7_,0xff);
        v322 = (v322._4_4_ as u64) << 0x20;
        v323._12_4_ = 0;
        v300 = 0xffffffff;
        v301 = 0xffffffff;
        v296 = 0;
        v326 = CONCAT44(v326._4_4_,0x1010101);
        v308 = CONCAT71(v308._1_7_,0xff);
        v310 = 0xff;
        v311 = 0xff;
        v312 = 0xff;
        v313 = 0;
        v314 = 0;
        v333 = ((v80 as u64) >> 0x20) as u32;
        v332 = v80 as u32;
        v315 = core::ptr::null_mut__;
        v12._8_8_ = 0;
        v12._0_8_ = v317._8_8_;
        v317._0_16_ = v12._0_16_ << 0x40;
        v297 = 0;
        v298 = 8;
        v299 = 0;
        v321 = 0;
        v318._0_16_ = ZEXT816(0);
        v302 = CONCAT31(v302._1_3_,2);
        v319._0_16_ = v318._0_16_;
        v320._0_16_ = v318._0_16_;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v34,0x10829ad56,0xc);
        memcpy(&mut v13,&mut v21,0x6e8);
        v74 = v257;
        v76 = v256;
        v266 = 0xffffffff;
        v264 = 0xffffffff;
        v265 = 0xff;
        v267 = 0xffffffff;
        v260 = 0xffffffffffffffff;
        v261 = 0xffffffffffffffff;
        v263 = 0xffffffff;
        v268 = 1;
        v262 = 0;
        v269 = 0;
        v258 = 1;
        v259 = 1;
        v255 = dat_10778cce0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v70 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103a41f58 */ panic!("kuna: unstructured goto to label_103a41f58");
        }
        *v70 = v1._0_16_;
        *(v70[1] as *mut u64) = v174;
        if v76 != core::ptr::null_mut__ {
          if *v74 as *mut *const () != core::ptr::null_mut__ {
            (*(*v74 as *mut *const ()))(v76);
          }
          if v74[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v74[1],v74[2]);
          }
        }
        v79 = &mut v35;
        v78 = v36 as *mut [u8; 16];
        v256 = v70;
        v257 = 0x1097602b0 as *mut u64;
        __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v21,&mut v13,0x10975f0c8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v37,&mut v21);
        memcpy(v38,&mut v33,0x530);
        v27[1] = ((&mut v26 as u64) >> 0x20) as i32;
        v27[0] = &mut v26 as i32;
        v351 = 1;
        v350 = 0x5907f40;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v21,0x1093b90f4,v27);
        v68 = CONCAT44(v270,v21);
        a2 = CONCAT44(v272,v271) as *mut [u8; 16];
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v35,a2,CONCAT44(v274,v273));
        if v68 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,v68,1);
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v27,0x109759b60);
        v272._0_3_ = ((v35 as u64) >> 0x28) as [u8; 3];
        v271 = ((v35 as u64) >> 8) as u32;
        v270._3_1_ = v35 as u8;
        v274._0_3_ = (CONCAT17(v390,v389) >> 0x28) as [u8; 3];
        v273 = ((v389 as [u8; 7]) >> 8) as u32;
        v272._3_1_ = v389 as u8;
        v275 = (CONCAT17(v392,v391) >> 8) as [u8; 7];
        v274._3_1_ = v391 as u8;
        v362 = 2;
        v363 = CONCAT44(v270,v21);
        v364 = CONCAT44(v272,v271) as [u8; 7];
        v366 = (CONCAT35(v274 as [u8; 3],v389 as [u8; 5]) >> 8) as [u8; 7];
        v368 = v275;
        v367 = v274._3_1_;
        v386 = 5;
        v387 = 0xff;
        v383 = 0;
        v384 = 0;
        v359 = 0xffffffff;
        v360 = 0xffffffff;
        v355 = 0;
        v385 = 0x1010101;
        v369 = 0xff;
        v372 = 0xff;
        v373 = 0xff;
        v374 = 0xff;
        v375 = 0;
        v376 = 0;
        v388 = v80;
        v377 = 0;
        v378 = 0;
        v356 = 0;
        v357 = 8;
        v358 = 0;
        v382 = 0;
        v379._0_16_ = ZEXT816(0);
        v361 = CONCAT31(v361._1_3_,2);
        v365 = v272._3_1_;
        v380._0_16_ = v379._0_16_;
        v381._0_16_ = v379._0_16_;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v39,0x10829ad62,6);
        memcpy(&mut v21,v27,0x6e8);
        v341 = 0xffffffff;
        v339 = 0xffffffff;
        v340 = 0xff;
        v342 = 0xffffffff;
        v335 = 0xffffffffffffffff;
        v336 = 0xffffffffffffffff;
        v338 = 0xffffffff;
        v343 = 1;
        v337 = 0;
        v344 = 0;
        v333 = CONCAT31(v333._1_3_,1);
        v345 = v26;
        v346 = v141;
        v347 = v142;
        v80 = a3[1];
        v76 = a3[2] as *mut [u8; 16];
        if (v76 != 0xffffffffffffffff as *mut [u8; 16] && (v68 = *(&mut (*v76)[8] as *mut i64), *(&mut (*v76)[8] as *mut i64) = v68 + 1, v68 < 0)) {
          (*(SoftwareBreakpoint(1,0x103a41fd4) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v5._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
        v393 = SUB168(v5._0_16_,8);
        v392 = SUB161(v5._0_16_,7);
        v391 = SUB167(v5._0_16_,0);
        v390 = ((v76 as u64) >> 0x38) as u8;
        v389 = SUB87(v76,0);
        v35 = v80;
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v27,&mut v35);
        if v27[0] == 0 {
// label_103a41fb8:
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x108293769,0x34,0x109757d90);
          (*(SoftwareBreakpoint(1,0x103a41fd4) as *mut *const ()))();
          return;
        }
        v36[2] = v350;
        v36[1] = v27[1];
        v36[3] = v351;
        v9._4_4_ = v353;
        v9._0_4_ = v352;
        v9._8_8_ = v354;
        v349._0_12_ = SUB1612(v9._0_16_,4);
        v348 = v352;
        v36[0] = v27[0];
        if v76 != 0xffffffffffffffff as *mut [u8; 16] {
          v68 = *(&mut (*v76)[8] as *mut i64);
          *(&mut (*v76)[8] as *mut i64) = v68 + -1;
          LORelease();
          if v68 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,0x50,8);
          }
        }
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v27,v36);
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v36);
        v68 = CONCAT44(v36[3],v36[2]);
        if v68 != -1 {
          v69 = *((v68 + 8) as *mut i64);
          *((v68 + 8) as *mut i64) = v69 + -1;
          LORelease();
          if v69 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,0x50,8);
          }
        }
        v75 = v315;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
        v74 = v316;
        if v71 != core::ptr::null_mut__ {
          *v71 = v345;
          v71[1] = v346 as i64;
          v71[2] = v347;
          v71[3] = v77 as i64;
          v71[4] = v85._0_8_;
          v7._4_4_ = v27[1];
          v7._0_4_ = v27[0];
          v7._8_4_ = v350;
          v7._12_4_ = v351;
          v10._4_4_ = v353;
          v10._0_4_ = v352;
          v10._8_8_ = v354;
          *(&mut v71[5] as *mut [u8; 16]) = v7._0_16_;
          *(&mut v71[7] as *mut [u8; 16]) = v10._0_16_;
          if v75 != core::ptr::null_mut__ {
            if *v316 as *mut *const () != core::ptr::null_mut__ {
              (*(*v316 as *mut *const ()))(v75);
            }
            if v316[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v316[1],v316[2]);
            }
          }
          v315 = v71;
          v316 = 0x1097602e0 as *mut u64;
          __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v27,&mut v21,0x10975f0c8);
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v40,v27);
          memcpy(v27,v38,0x530);
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(v38,v27);
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v41,v38);
          memcpy(v38,v32,0x530);
          v73 = v157;
          if v157 != 0xff {
            v389 = ((v52 as u64) >> 8) as [u8; 7];
            v35 = CONCAT17(v52 as u8,v158);
            v391 = v160;
            v390 = v159;
            __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v27);
            v367 = v73;
            v394 = CONCAT71(v389,((v35 as u64) >> 0x38) as u8);
            v368 = v35 as [u8; 7];
            v370 = v391;
            v369 = v390;
            v371 = 0;
            v356 = CONCAT44(v356._4_4_,2);
            v361 = 8;
            __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v32,v27,0x10975f0c8);
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v40,v32);
          }
          memcpy(v32,v38,0x530);
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(a0,v32);
          if 0x19 <= (v42 as u8) {
            v68 = *v166;
            *v166 = v68 + -1;
            LORelease();
            if v68 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v42 as u64 | 8);
            }
          }
          if v149 as u8 != 0xfe {
            if (v149 as u8 != 0xff && (0x19 <= (v149 as u8))) {
              v68 = *v43;
              *v43 = v68 + -1;
              LORelease();
              if v68 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v43);
              }
            }
            if (v151 as u8 != 0xff && (0x19 <= (v151 as u8))) {
              v68 = *v44;
              *v44 = v68 + -1;
              LORelease();
              if v68 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v44);
              }
            }
            if (v153 as u8 != 0xff && (0x19 <= (v153 as u8))) {
              v68 = *v45;
              *v45 = v68 + -1;
              LORelease();
              if v68 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v45);
              }
            }
          }
          if (v155 as u8 != 0xff && (0x19 <= (v155 as u8))) {
            v68 = *v46;
            *v46 = v68 + -1;
            LORelease();
            if v68 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v46);
            }
          }
          if 0x19 <= (v163 as u8) {
            v68 = *v47;
            *v47 = v68 + -1;
            LORelease();
            if v68 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v47);
            }
          }
          if (v161 as u8 != 0xff && (0x19 <= (v161 as u8))) {
            v68 = *v48;
            *v48 = v68 + -1;
            LORelease();
            if v68 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v48);
            }
          }
          if (v49 as u8) <= 0x18 {
            return;
          }
          v68 = *v143;
          *v143 = v68 + -1;
          LORelease();
          if v68 != 1 {
            return;
          }
          v75 = &mut v49;
          DataMemoryBarrier(2,1); // return-dupe
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v75 as u64 | 8);
          return;
        }
      }
      else {
// label_103a41f58:
        v75 = core::ptr::null_mut__;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      }
      loop {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_103a41f70:
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v66,v15);
// label_103a41898:
        *v77 = v66;
        v77[1] = v139;
        v77[2] = v140;
        memcpy(v55,v56,0x6e8);
        v73 = 1;
        if ((v75 as u64 & 1 == 0 && (a1[0xc0] == 0xff)) && (a1[0x298] & 1 == 0)) {
          v73 = a1[0x299];
        }
        v100 = v73 & 1;
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v58,0x10975ffc8);
        *((v134 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v134 + 0x1f8) as *mut u64) = 0;
        *((v134 + 0x27c) as *mut u8) = 6;
        *((v134 + 0x1b8) as *mut u64) = 0x3f00000000000001;
        *((v134 + 0x1c0) as *mut u64) = 0x3f00000000000001;
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v59);
        *(&mut v79[0x314] as *mut [u8; 16]) = *(&mut a2[2][8] as *mut [u8; 16]);
        v136 = *(&mut a2[3][8] as *mut u64);
        v137 = 0;
        v135 = 1;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v21,v59,0x10975f0c8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v60,&mut v21);
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v61,0x10975ffe0);
        *((v138 + 0xf0) as *mut u64) = 1;
        *((v138 + 0xf8) as *mut u64) = 1;
        *((v138 + 0x238) as *mut u64) = 0xffffffff;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v62,v51);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v21,v61);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v60,&mut v21);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v21,v58);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs5yj3heXl1W2_12delta_common(v63,&mut v21);
        memcpy(&mut v13,v55,0x630);
        v77 = v99;
        a2 = v98;
        v80 = v79[0xd6];
        v81 = v79[0xd7];
        v82 = v79[0xd9];
        v83 = v79[0xda];
        v84 = v79[0xdb];
        *(v78[8] as *mut u64) = v79[0xd8];
        *((v78[8] as i64 + 8) as *mut u64) = v82;
        *(v78[9] as *mut u64) = v83;
        *((v78[9] as i64 + 8) as *mut u64) = v84;
        v191 = v101;
        v82 = v79[0xce];
        v83 = v79[0xcf];
        v84 = v79[0xd1];
        v5._0_16_ = *(&mut v79[0xd2] as *mut [u8; 16]);
        *(v78[4] as *mut u64) = v79[0xd0];
        *((v78[4] as i64 + 8) as *mut u64) = v84;
        v78[5] = v5._0_16_;
        v84 = v79[0xd5];
        *(v78[6] as *mut u64) = v79[0xd4];
        *((v78[6] as i64 + 8) as *mut u64) = v84;
        *(v78[7] as *mut u64) = v80;
        *((v78[7] as i64 + 8) as *mut u64) = v81;
        v80 = v79[0xc9];
        v5._0_16_ = *(&mut v79[0xca] as *mut [u8; 16]);
        *(*v78 as *mut u64) = v79[200];
        *((*v78 as i64 + 8) as *mut u64) = v80;
        v78[1] = v5._0_16_;
        v80 = v79[0xcd];
        *(v78[2] as *mut u64) = v79[0xcc];
        *((v78[2] as i64 + 8) as *mut u64) = v80;
        *(v78[3] as *mut u64) = v82;
        *((v78[3] as i64 + 8) as *mut u64) = v83;
        v75 = core::ptr::null_mut__;
        v74[0xb8] = v33;
        v74[0xb9] = v244;
        v182 = v245;
        v80 = a3[1];
        a1 = a3[2] as *mut u8;
        if (a1 != 0xffffffffffffffff as *mut u8 && (v68 = *(&mut a1[8] as *mut i64), *(&mut a1[8] as *mut i64) = v68 + 1, v68 < 0)) {
          break;
        }
        v5._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
        v354 = SUB168(v5._0_16_,8);
        v353 = SUB164(v5._0_16_,4);
        v352 = SUB164(v5._0_16_,0);
        v27[1] = ((v80 as u64) >> 0x20) as i32;
        v27[0] = v80 as i32;
        v351 = SUB84((a1 as u64) >> 0x20,0);
        v350 = SUB84(a1,0);
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v21,v27);
        if v21 == 0 {
          /* kuna: unstructured goto to label_103a41fb8 */ panic!("kuna: unstructured goto to label_103a41fb8");
        }
        v237 = v271;
        v236 = v270;
        v238 = v272;
        v6._4_4_ = v274;
        v6._0_4_ = v273;
        v6._8_7_ = v275;
        v6[0xf] = v276;
        v240._0_12_ = SUB1612(v6._0_16_,4);
        v239 = v273;
        v30 = v21;
        if a1 != 0xffffffffffffffff as *mut u8 {
          v68 = *(&mut a1[8] as *mut i64);
          *(&mut a1[8] as *mut i64) = v68 + -1;
          LORelease();
          if v68 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,0x50,8);
          }
        }
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v27,&mut v30);
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v30);
        v68 = CONCAT44(v238,v237);
        if v68 != -1 {
          v69 = *((v68 + 8) as *mut i64);
          *((v68 + 8) as *mut i64) = v69 + -1;
          LORelease();
          if v69 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,0x50,8);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
        if v72 != core::ptr::null_mut__ {
          v80 = v74[0xb9];
          *v72 = v74[0xb8];
          v72[1] = v80;
          v72[2] = v182;
          v72[3] = v85._0_8_;
          v72[4] = v85._8_8_;
          v8._4_4_ = v27[1];
          v8._0_4_ = v27[0];
          v8._8_4_ = v350;
          v8._12_4_ = v351;
          v11._4_4_ = v353;
          v11._0_4_ = v352;
          v11._8_8_ = v354;
          *(&mut v72[5] as *mut [u8; 16]) = v8._0_16_;
          *(&mut v72[7] as *mut [u8; 16]) = v11._0_16_;
          if a2 != core::ptr::null_mut__ {
            if *v77 as *mut *const () != core::ptr::null_mut__ {
              (*(*v77 as *mut *const ()))(a2);
            }
            if v77[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,v77[1],v77[2]);
            }
          }
          memcpy(&mut v21,&mut v13,0x630);
          v326 = *(v78[7] as *mut u64);
          v327 = *((v78[7] as i64 + 8) as *mut u64);
          v328 = *(v78[8] as *mut u64);
          v329 = *((v78[8] as i64 + 8) as *mut u64);
          v330 = *(v78[9] as *mut u64);
          v332 = ((*((v78[9] as i64 + 8) as *mut u64) as u64) >> 0x20) as u32;
          v331 = *((v78[9] as i64 + 8) as *mut u64) as u32;
          v319._0_16_ = v78[2];
          v320._0_16_ = v78[3];
          v321 = *(v78[4] as *mut u64);
          v322 = *((v78[4] as i64 + 8) as *mut u64);
          v323._0_16_ = v78[5];
          v324 = *(v78[6] as *mut u64);
          v325 = *((v78[6] as i64 + 8) as *mut u64);
          v317._0_16_ = *v78;
          v318._0_16_ = v78[1];
          v315 = v72;
          v316 = 0x10975fff8 as *mut u64;
          v334 = ((v191 as u64) >> 0x20) as u32;
          v333 = v191 as u32;
          __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,&mut v21,0x109760028);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common14model_registry18OAuthConfigurationEBF_(v76);
          return;
        }
      }
      (*(SoftwareBreakpoint(1,0x103a41fd4) as *mut *const ()))();
      return;
    }
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v21);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v64,0x10829ad68,0x23);
    v309 = 0;
    v297 = CONCAT44(v297._4_4_,2);
    v302 = 8;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,&mut v21,0x109760310);
    if 0x19 <= (v42 as u8) {
      v68 = *v166;
      *v166 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v42 as u64 | 8);
      }
    }
    if 0x19 <= v168 {
      v68 = *v65;
      *v65 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v65);
      }
    }
    if v149 as u8 != 0xfe {
      if (v149 as u8 != 0xff && (0x19 <= (v149 as u8))) {
        v68 = *v43;
        *v43 = v68 + -1;
        LORelease();
        if v68 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v43);
        }
      }
      if (v151 as u8 != 0xff && (0x19 <= (v151 as u8))) {
        v68 = *v44;
        *v44 = v68 + -1;
        LORelease();
        if v68 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v44);
        }
      }
      if (v153 as u8 != 0xff && (0x19 <= (v153 as u8))) {
        v68 = *v45;
        *v45 = v68 + -1;
        LORelease();
        if v68 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v45);
        }
      }
    }
    if (v155 as u8 != 0xff && (0x19 <= (v155 as u8))) {
      v68 = *v46;
      *v46 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v46);
      }
    }
    if 0x19 <= (v163 as u8) {
      v68 = *v47;
      *v47 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v47);
      }
    }
    if (v157 != 0xff && (0x19 <= v157)) {
      v68 = *v52;
      *v52 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v52);
      }
    }
    if (v161 as u8 != 0xff && (0x19 <= (v161 as u8))) {
      v68 = *v48;
      *v48 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v48);
      }
    }
    if 0x19 <= (v49 as u8) {
      v68 = *v143;
      *v143 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v49 as u64 | 8);
      }
    }
  }
  else {
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v21);
    v64._0_16_ = *(&mut a2[2][8] as *mut [u8; 16]);
    v308 = *(&mut a2[3][8] as *mut u64);
    v309 = 0;
    v297 = CONCAT44(v297._4_4_,2);
    v302 = 0xe;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,&mut v21,0x109760328);
    if v149 as u8 != 0xfe {
      if (v149 as u8 != 0xff && (0x19 <= (v149 as u8))) {
        v68 = *v43;
        *v43 = v68 + -1;
        LORelease();
        if v68 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v43);
        }
      }
      if (v151 as u8 != 0xff && (0x19 <= (v151 as u8))) {
        v68 = *v44;
        *v44 = v68 + -1;
        LORelease();
        if v68 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v44);
        }
      }
      if (v153 as u8 != 0xff && (0x19 <= (v153 as u8))) {
        v68 = *v45;
        *v45 = v68 + -1;
        LORelease();
        if v68 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v45);
        }
      }
    }
    if (v155 as u8 != 0xff && (0x19 <= (v155 as u8))) {
      v68 = *v46;
      *v46 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v46);
      }
    }
    if 0x19 <= (v163 as u8) {
      v68 = *v47;
      *v47 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v47);
      }
    }
    if (v157 != 0xff && (0x19 <= v157)) {
      v68 = *v52;
      *v52 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v52);
      }
    }
    if (v161 as u8 != 0xff && (0x19 <= (v161 as u8))) {
      v68 = *v48;
      *v48 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v48);
      }
    }
    if v53 != core::ptr::null_mut__ {
      v68 = *v53;
      *v53 = v68 + -1;
      LORelease();
      if v68 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCseVDtDuS7p7U_14language_model19LanguageModelClientEL_E9drop_slowCs5yj3heXl1W2_12delta_common(&mut v53);
      }
    }
  }
  if (v26 as u8) <= 0x18 {
    return;
  }
  v68 = *v141;
  *v141 = v68 + -1;
  LORelease();
  if v68 != 1 {
    return;
  }
  v75 = &mut v26;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v75 as u64 | 8);
  return;
}