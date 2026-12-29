// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102624134; symbol: __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18render_send_button

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18render_send_button(mut a0: u64, mut a1: i64, mut a2: u32, mut a3: *mut i64) // return-dupe x3
{
  let mut v1: *mut i64; // x8
  let mut v2: u64; // x12
  let mut v3: u32; // w26
  let mut v4: u8; // stack - 0x2ffc | w23 | w26
  let mut v5: u8; // w10 | w20 | w28
  let mut v6: u32; // w19 | w25
  let mut v7: u64; // tmp
  let mut v8: [u8; 16]; // q0 | stack - 0x1854 | stack - 0x1858 | stack - 0x185c | stack - 0x1860 | stack - 0x19c8 | stack - 0xc10
  let mut v9: [u8; 16]; // q1 | stack - 0x1848 | stack - 0x184c | stack - 0x1850 | stack - 0x18f8 | stack - 0x1900 | stack - 0x19b8 | stack - 0xc00
  let mut v10: [u8; 16]; // q0 | stack - 0x1244 | stack - 0x1248 | stack - 0x124c | stack - 0x1250
  let mut v11: [u8; 16]; // q1 | stack - 0x1238 | stack - 0x123c | stack - 0x1240
  let mut v12: [u8; 16]; // q0 | stack - 0x5c8 | stack - 0x5d0
  let mut v13: [u8; 16]; // q0 | stack - 0x5c8 | stack - 0x5d0
  let mut v14: [u8; 16]; // stack - 0xc08
  let mut v15: u32; // stack - 0x1250 | w8
  let mut v16: [u8; 1328]; // stack - 0x2fc8
  let mut v17: [u8; 32]; // stack - 0x28e0
  let mut v18: u64; // d1 | stack - 0x1850 | stack - 0x2978
  let mut v19: i64; // d0 | stack - 0x2008
  let mut v20: i64; // d0 | stack - 0x5d0
  let mut v21: u32; // stack - 0x1250 | stack - 0x1910 | w8
  let mut v22: [u8; 1328]; // stack - 0x2880
  let mut v23: u32; // stack - 0x1250 | stack - 0x1860 | w8
  let mut v24: [u8; 4]; // stack - 0xb74 | w19
  let mut v25: u64; // d0 | stack - 0x1870 | stack - 0x19e8 | stack - 0xb60 | stack - 0xc30
  let mut v26: u64; // d0 | stack - 0x29a8 | stack - 0xb60
  let mut v27: [u8; 7]; // stack - 0x1920 | stack - 0x192b | x8 | x9
  let mut v28: [u8; 1016]; // stack - 0xb00
  let mut v29: [u8; 304]; // stack - 0x700
  let mut v30: [u8; 304]; // stack - 0x1d0
  let mut v31: [[u8; 16]; 3]; // q0 | stack - 0xa0
  let mut v32: u64; // x0 | x24
  let mut v33: *mut u64; // x0 | x24
  let mut v34: *mut u32; // x0 | x24
  let mut v35: *mut u32; // stack - 0x1250 | x0 | x20
  let mut v36: *mut u64; // stack - 0x1240 | stack - 0x2fe8 | x0 | x21 | x23
  let mut v37: u64; // d0 | x0
  let mut v38: *mut [u8; 16]; // stack - 0x19f8 | x0 | x22
  let mut v39: u64; // q0 | x1
  let mut v40: i64; // d0 | stack - 0x5d0 | tmp_ldxn | x23 | x8 | x9
  let mut v41: i64; // d0 | stack - 0x2008 | stack - 0x2998 | stack - 0x2fd8 | tmp_ldxn | x20 | x8 | x9
  let mut v42: u64; // x9
  let mut v43: i64; // tmp_ldxn | x10 | x8
  let mut v44: u8; // stack - 0x2fe8 | w11 | w8
  let mut v45: u64; // x11
  let mut v46: i64; // x13
  let mut v47: *mut [u8; 16]; // stack - 0x19f8 | stack - 0x2250 | x0 | x19 | x20 | x21 | x22
  let mut v48: u32; // w20 | w21
  let mut v49: *mut u64; // stack - 0xc38 | x10 | x20 | x28
  let mut v50: i64; // stack - 0x2000 | stack - 0x29b8 | stack - 0x2fe0 | stack - 0x5c8 | x0 | x10 | x20 | x21 | x24 | x8
  let mut v51: *mut [u8; 16]; // stack - 0x19d8 | stack - 0xc20 | x0 | x21 | x25
  let mut v52: u64; // stack - 0xc40 | x23 | x26
  let mut v53: *mut u32; // x26
  let mut v54: *mut [u8; 7]; // x27
  let mut v55: *mut u64; // x10 | x20 | x28
  let mut v56: [u8; 16]; // d2 | q2
  let mut v57: u32; // s1 | s8 | w10
  let mut v58: u64; // stack - 0x3000
  let mut v59: u32; // stack - 0x2ff8 | w8
  let mut v60: u32; // stack - 0x2ff4 | w9
  let mut v61: *mut u64; // stack - 0x19d0 | stack - 0x2ff0 | stack - 0xc18 | x23 | x8
  let mut v62: *mut u64; // stack - 0x2fe8 | x0 | x21 | x23
  let mut v63: u64; // stack - 0x2a98
  let mut v64: u64; // stack - 0x2a88
  let mut v65: u64; // stack - 0x2a80
  let mut v66: u64; // d0 | ram 0x107e30aa0 | stack - 0x2a78
  let mut v67: u64; // q0 | ram 0x107e30aa8 | stack - 0x2a70
  let mut v68: u64; // stack - 0x2a68
  let mut v69: u8; // stack - 0x2a48
  let mut v70: u8; // stack - 0x2a40
  let mut v71: u8; // stack - 0x2a38
  let mut v72: u64; // stack - 0x2a30
  let mut v73: u64; // stack - 0x2a28
  let mut v74: u8; // stack - 0x2a18
  let mut v75: u8; // stack - 0x2a00
  let mut v76: u8; // stack - 0x29e8
  let mut v77: u8; // stack - 0x29d0
  let mut v78: i64; // stack - 0x29b8 | x21
  let mut v79: *mut u64; // stack - 0x29b0 | x25
  let mut v80: u64; // d0 | stack - 0x29a8
  let mut v81: u64; // q0 | stack - 0x29a0
  let mut v82: i64; // stack - 0x2998 | x20
  let mut v83: *mut u64; // stack - 0x2990 | x19
  let mut v84: u64; // d0 | stack - 0x1860 | stack - 0x2988
  let mut v85: u64; // q0 | stack - 0x1858 | stack - 0x2980
  let mut v86: u64; // q1 | stack - 0x2970
  let mut v87: u64; // d1 | stack - 0x2968
  let mut v88: u64; // q1 | stack - 0x2960
  let mut v89: u64; // d0 | stack - 0x2958
  let mut v90: u64; // q0 | stack - 0x2950
  let mut v91: u64; // d0 | stack - 0x2948
  let mut v92: u32; // stack - 0x2940
  let mut v93: u32; // stack - 0x293c
  let mut v94: u64; // d1 | stack - 0x2938
  let mut v95: u32; // stack - 0x2930
  let mut v96: u32; // stack - 0x292c
  let mut v97: u64; // d1 | stack - 0x2928
  let mut v98: u64; // q1 | stack - 0x2920
  let mut v99: u32; // stack - 0x2918
  let mut v100: u16; // stack - 0x2914
  let mut v101: u16; // stack - 0x2912
  let mut v102: u64; // q0 | stack - 0x2910
  let mut v103: u64; // d0 | stack - 0x2908
  let mut v104: u8; // stack - 0x2900
  let mut v105: [u8; 7]; // stack - 0x28ff
  let mut v106: u64; // d1 | stack - 0x28f8
  let mut v107: u32; // stack - 0x28f0
  let mut v108: u32; // stack - 0x28ec
  let mut v109: u32; // stack - 0x28e8
  let mut v110: u32; // stack - 0x28e4
  let mut v111: u32; // stack - 0x28c0
  let mut v112: u32; // stack - 0x2898
  let mut v113: u64; // stack - 0x2350
  let mut v114: u64; // stack - 0x2340
  let mut v115: u64; // stack - 0x2338
  let mut v116: u64; // stack - 0x2330
  let mut v117: u64; // stack - 0x2328 | x10
  let mut v118: u32; // stack - 0x2320
  let mut v119: u8; // stack - 0x2300
  let mut v120: u8; // stack - 0x22f8
  let mut v121: u8; // stack - 0x22f0
  let mut v122: u64; // stack - 0x22e8
  let mut v123: u64; // stack - 0x22e0
  let mut v124: u8; // stack - 0x22d0
  let mut v125: u8; // stack - 0x22b8
  let mut v126: u8; // stack - 0x22a0
  let mut v127: u8; // stack - 0x2288
  let mut v128: u64; // stack - 0x2270
  let mut v129: u64; // stack - 0x2268
  let mut v130: u64; // stack - 0x2260
  let mut v131: *mut [u8; 16]; // stack - 0x2250 | x0 | x20 | x21
  let mut v132: *mut u64; // stack - 0x2248 | x19
  let mut v133: u64; // stack - 0x2240
  let mut v134: u64; // stack - 0x2230
  let mut v135: u64; // stack - 0x2228
  let mut v136: u64; // stack - 0x2220
  let mut v137: u64; // stack - 0x2218
  let mut v138: u64; // stack - 0x2210
  let mut v139: u64; // stack - 0x2208
  let mut v140: u64; // stack - 0x2200
  let mut v141: u32; // stack - 0x21f8
  let mut v142: u32; // stack - 0x21e4
  let mut v143: u32; // stack - 0x21d0
  let mut v144: u16; // stack - 0x21cc
  let mut v145: u8; // stack - 0x21b8
  let mut v146: u64; // d0 | ram 0x106fee0c0 | stack - 0x21a4
  let mut v147: [u8; 3]; // stack - 0x219f
  let mut v148: u64; // stack - 0x2198
  let mut v149: u32; // stack - 0x20a0
  let mut v150: u32; // stack - 0x2098
  let mut v151: u32; // stack - 0x2090
  let mut v152: u32; // stack - 0x207c
  let mut v153: u64; // stack - 0x2070
  let mut v154: u32; // stack - 0x2068
  let mut v155: u32; // stack - 0x2054
  let mut v156: u8; // stack - 0x2040
  let mut v157: u32; // stack - 0x202c
  let mut v158: u8; // stack - 0x2028
  let mut v159: [u8; 16]; // q0 | stack - 0x2020
  let mut v160: i64; // stack - 0x2000 | x20
  let mut v161: [u8; 16]; // q1 | stack - 0x1ff8
  let mut v162: *mut [u8; 16]; // stack - 0x19f8 | x0 | x22
  let mut v163: u64; // stack - 0x19f0
  let mut v164: u64; // d0 | stack - 0x19e8 | stack - 0xc30
  let mut v165: u64; // q0 | stack - 0x19e0 | stack - 0xc28
  let mut v166: *mut u32; // stack - 0x19d8 | stack - 0xc20 | x25
  let mut v167: *mut u64; // stack - 0x19d0 | stack - 0x2ff0 | stack - 0xc18 | x23 | x8
  let mut v168: [u8; 16]; // q0 | stack - 0x19c8 | stack - 0xc10
  let mut v169: [u8; 16]; // q1 | stack - 0x19b8 | stack - 0xc00
  let mut v170: u64; // d0 | stack - 0x19a8 | stack - 0xbf0
  let mut v171: u64; // q0 | stack - 0x19a0 | stack - 0xbe8
  let mut v172: u64; // d1 | stack - 0x1998 | stack - 0xbe0
  let mut v173: u64; // q1 | stack - 0x1990 | stack - 0xbd8
  let mut v174: u64; // d0 | stack - 0x1988 | stack - 0xbd0
  let mut v175: u64; // q0 | stack - 0x1980 | stack - 0xbc8
  let mut v176: u64; // d1 | stack - 0x1978 | stack - 0xbc0
  let mut v177: u64; // q1 | stack - 0x1970 | stack - 0xbb8
  let mut v178: u64; // d0 | stack - 0x1968 | stack - 0xbb0
  let mut v179: u64; // q0 | stack - 0x1960 | stack - 0xba8
  let mut v180: u64; // d1 | stack - 0x1958 | stack - 0xba0
  let mut v181: u64; // q1 | stack - 0x1950 | stack - 0xb98
  let mut v182: u64; // d0 | stack - 0x1948 | stack - 0xb90
  let mut v183: u32; // stack - 0x1940 | stack - 0xb88
  let mut v184: u32; // stack - 0x193c | stack - 0xb84
  let mut v185: u32; // stack - 0x1938 | stack - 0xb80
  let mut v186: u64; // q0 | stack - 0x1934
  let mut v187: u8; // stack - 0x192c
  let mut v188: [u8; 7]; // stack - 0x1920 | stack - 0x192b | x9
  let mut v189: u32; // stack - 0x1924 | stack - 0xb6c | w8
  let mut v190: u32; // stack - 0x1919 | stack - 0xb6c | w8
  let mut v191: u32; // stack - 0x124c | stack - 0x190c
  let mut v192: u32; // stack - 0x1248 | stack - 0x1908
  let mut v193: u32; // stack - 0x1244 | stack - 0x1904
  let mut v194: u32; // stack - 0x1240 | stack - 0x1900
  let mut v195: u32; // stack - 0x123c | stack - 0x18fc
  let mut v196: u64; // q1 | stack - 0x1238 | stack - 0x18f8 | stack - 0xbf8
  let mut v197: u64; // d0 | stack - 0x18f0 | stack - 0xbf0
  let mut v198: u64; // q0 | stack - 0x18e8 | stack - 0xbe8
  let mut v199: u64; // d1 | stack - 0x18e0 | stack - 0xbe0
  let mut v200: u64; // q1 | stack - 0x18d8 | stack - 0xbd8
  let mut v201: u64; // d0 | stack - 0x18d0 | stack - 0xbd0
  let mut v202: u64; // q0 | stack - 0x18c8 | stack - 0xbc8
  let mut v203: u64; // d1 | stack - 0x18c0 | stack - 0xbc0
  let mut v204: u64; // q1 | stack - 0x18b8 | stack - 0xbb8
  let mut v205: u64; // d0 | stack - 0x18b0 | stack - 0xbb0
  let mut v206: u64; // q0 | stack - 0x18a8 | stack - 0xba8
  let mut v207: u64; // d1 | stack - 0x18a0 | stack - 0xba0
  let mut v208: u64; // q1 | stack - 0x1898 | stack - 0xb98
  let mut v209: u64; // d0 | stack - 0x1890 | stack - 0xb90
  let mut v210: u32; // stack - 0x1888 | stack - 0xb88
  let mut v211: u32; // stack - 0x1884 | stack - 0xb84
  let mut v212: u32; // stack - 0x1880 | stack - 0xb80
  let mut v213: u64; // d0 | stack - 0x1870 | stack - 0xc30
  let mut v214: u64; // q0 | stack - 0x1868 | stack - 0xc28
  let mut v215: u32; // stack - 0x124c | stack - 0x185c
  let mut v216: u32; // stack - 0x1248 | stack - 0x1858
  let mut v217: u32; // stack - 0x1244 | stack - 0x1854
  let mut v218: u32; // stack - 0x1240 | stack - 0x1850
  let mut v219: u32; // stack - 0x123c | stack - 0x184c
  let mut v220: u64; // q1 | stack - 0x1238 | stack - 0x1848 | stack - 0x2970
  let mut v221: u64; // d1 | stack - 0x1840 | stack - 0x2968
  let mut v222: u64; // q1 | stack - 0x1838 | stack - 0x2960
  let mut v223: u64; // d0 | stack - 0x1830 | stack - 0x2958
  let mut v224: u64; // q0 | stack - 0x1828 | stack - 0x2950
  let mut v225: u64; // d0 | stack - 0x1820 | stack - 0x2948
  let mut v226: u64; // q0 | stack - 0x1818
  let mut v227: u64; // d1 | stack - 0x1810 | stack - 0x2938
  let mut v228: u64; // q1 | stack - 0x1808
  let mut v229: u64; // d1 | stack - 0x1800 | stack - 0x2928
  let mut v230: u64; // q1 | stack - 0x17f8 | stack - 0x2920
  let mut v231: u64; // d0 | stack - 0x17f0
  let mut v232: u64; // q0 | stack - 0x17e8 | stack - 0x2910
  let mut v233: u64; // d0 | stack - 0x17e0 | stack - 0x2908
  let mut v234: u64; // q0 | stack - 0x17d8 | stack - 0xb88
  let mut v235: u64; // d1 | d2 | stack - 0x17d0 | stack - 0x28f8 | stack - 0xb80
  let mut v236: u64; // q1 | q2 | stack - 0x17c8 | stack - 0xb78
  let mut v237: u64; // stack - 0x17c0 | stack - 0xb70 | x8
  let mut v238: u32; // stack - 0x124c
  let mut v239: u32; // stack - 0x1248
  let mut v240: u32; // stack - 0x1244
  let mut v241: u32; // stack - 0x1240
  let mut v242: u32; // stack - 0x123c
  let mut v243: u64; // stack - 0x1238
  let mut v244: u8; // stack - 0x1230
  let mut v245: [u8; 7]; // stack - 0x122f
  let mut v246: u8; // stack - 0x1228
  let mut v247: u64; // stack - 0x1220
  let mut v248: u64; // stack - 0x1218
  let mut v249: u16; // stack - 0x1208
  let mut v250: u64; // stack - 0x1070
  let mut v251: u64; // stack - 0xd20
  let mut v252: u64; // stack - 0xd10
  let mut v253: u64; // stack - 0xd08
  let mut v254: u64; // d0 | ram 0x107e30aa0 | stack - 0xd00
  let mut v255: u64; // q0 | ram 0x107e30aa8 | stack - 0xcf8
  let mut v256: u64; // stack - 0xcf0
  let mut v257: u8; // stack - 0xcd0
  let mut v258: u8; // stack - 0xcc8
  let mut v259: u8; // stack - 0xcc0
  let mut v260: u64; // stack - 0xcb8
  let mut v261: u64; // stack - 0xcb0
  let mut v262: u8; // stack - 0xca0
  let mut v263: u8; // stack - 0xc88
  let mut v264: u8; // stack - 0xc70
  let mut v265: u8; // stack - 0xc58
  let mut v266: u64; // stack - 0xc40 | x23
  let mut v267: *mut u64; // stack - 0xc38 | x20
  let mut v268: u64; // q0 | stack - 0x1868 | stack - 0x19e0 | stack - 0xb58 | stack - 0xc28
  let mut v269: *mut [u8; 16]; // stack - 0x19d8 | stack - 0xc20 | x0 | x21 | x25
  let mut v270: *mut u64; // stack - 0x19d0 | stack - 0x2ff0 | stack - 0xc18 | x8
  let mut v271: [u8; 16]; // d0 | q0 | q2 | stack - 0x1838 | stack - 0x1840 | stack - 0x18e8 | stack - 0x18f0 | stack - 0x19a0 | stack - 0x19a8 | stack - 0xbf0
  let mut v272: u64; // d0 | d1 | stack - 0x1830 | stack - 0x18e0 | stack - 0x1998 | stack - 0xbe0
  let mut v273: u64; // q0 | q1 | stack - 0x1828 | stack - 0x18d8 | stack - 0x1990 | stack - 0xbd8
  let mut v274: u64; // d0 | stack - 0x1820 | stack - 0x18d0 | stack - 0x1988 | stack - 0xbd0
  let mut v275: u64; // q0 | stack - 0x1818 | stack - 0x18c8 | stack - 0x1980 | stack - 0xbc8
  let mut v276: [u8; 16]; // d1 | q1 | q3 | stack - 0x1808 | stack - 0x1810 | stack - 0x18b8 | stack - 0x18c0 | stack - 0x1970 | stack - 0x1978 | stack - 0xbc0
  let mut v277: u64; // d0 | d1 | stack - 0x1800 | stack - 0x18b0 | stack - 0x1968 | stack - 0xbb0
  let mut v278: u64; // q0 | q1 | stack - 0x17f8 | stack - 0x18a8 | stack - 0x1960 | stack - 0xba8
  let mut v279: u64; // d0 | d1 | stack - 0x17f0 | stack - 0x18a0 | stack - 0x1958 | stack - 0xba0
  let mut v280: u64; // q0 | q1 | stack - 0x17e8 | stack - 0x1898 | stack - 0x1950 | stack - 0xb98
  let mut v281: u64; // d0 | stack - 0x17e0 | stack - 0x1890 | stack - 0x1948 | stack - 0xb90
  let mut v282: u32; // stack - 0x1888 | stack - 0x1940 | stack - 0xb88
  let mut v283: u32; // stack - 0x1884 | stack - 0x193c | stack - 0xb84
  let mut v284: u32; // stack - 0x1880 | stack - 0x1938 | stack - 0xb80
  let mut v285: u32; // stack - 0xb7c
  let mut v286: u32; // stack - 0xb78
  let mut v287: u32; // stack - 0xb70
  let mut v288: u32; // stack - 0x1919 | stack - 0x1924 | stack - 0xb6c | w8
  let mut v289: u64; // q0 | stack - 0x29a0 | stack - 0xb58
  let mut v290: u32; // stack - 0xb40
  let mut v291: u32; // stack - 0xb18
  let mut v292: i64; // stack - 0x1d8 | stack - 0x708 | x20
  let mut v293: i64; // stack - 0x5c8 | x21
  let mut v294: [u8; 16]; // q1 | stack - 0x5c0 | x8
  let mut v295: i64; // stack - 0x1d8 | x20
  
  v250 = 0;
  v153 = 0;
  v58 = 0;
  v50 = *a3;
  v6 = a2 | __RNvNtCs5yj3heXl1W2_12delta_common10responsive14is_touch_input(v50);
  v57 = 0x40300000;
  if v6 == 0 {
    v57 = 0x3fb00000;
  }
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v15,a1 + 0x290);
  v48 = v15 & 0xff;
  if v48 == 7 {
    (**((CONCAT44(v240,v239) + 0x20) as *mut *mut *const ()))(CONCAT71(v245,v244),CONCAT44(v242,v241),v243);
  }
  v32 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView20has_sendable_content(a1,v50);
  if v48 != 0 && v32 as u32 == 0 { // branch-flip
    if a2 & 1 != 0 { // branch-flip
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v16,s_10963c700);
      v70 = 2;
      v71 = 0x18;
      v72 = 0x107e30d50;
      v73 = 0x10;
      v104 = 0xff;
      v92 = 0;
      v96 = 0;
      v63 = 0;
      v99 = 0x1010101;
      v74 = 0xff;
      v75 = 0xff;
      v76 = 0xff;
      v77 = 0xff;
      v78 = 0;
      v80 = 0;
      v82 = 0;
      v84 = 0;
      v64 = 0;
      v65 = 8;
      v91 = 0;
      v89 = 0;
      v90 = 0;
      v87 = 0;
      v88 = 0;
      v18 = 0;
      v86 = 0;
      v69 = 2;
      v66 = dat_107e30aa0;
      v67 = dat_107e30aa8;
      v68 = 0x4214000000000000;
      v109 = ((dat_107db6af0 as u64) >> 0x20) as u32;
      v108 = dat_107db6af0 as u32;
      v100 = 0x101;
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v17,0xf3);
      v112 = 0x3f600000;
      v111 = 8;
      __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v15,v17,0x10963d438);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(&mut v18,&mut v15);
      v41 = v82;
      v50 = v78;
      if v78 != 0 {
        if *v79 as *mut *const () != core::ptr::null_mut__ {
          (*(*v79 as *mut *const ()))(v78);
        }
        if v79[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v79[1],v79[2]);
        }
      }
      memcpy(&mut v19,v16,0x610);
      v26 = v80;
      v289 = v81;
      v234 = CONCAT71(v105,v104);
      v236 = CONCAT44(v108,v107);
      v233 = v103;
      v235 = v106;
      v237 = CONCAT44(v110,v109);
      v226 = CONCAT44(v93,v92);
      v228 = CONCAT44(v96,v95);
      v225 = v91;
      v227 = v94;
      v231 = CONCAT26(v101,CONCAT24(v100,v99));
      v229 = v97;
      v230 = v98;
      v232 = v102;
      v215 = ((v84 as u64) >> 0x20) as u32;
      v23 = v84 as u32;
      v217 = ((v85 as u64) >> 0x20) as u32;
      v216 = v85 as u32;
      v219 = ((v18 as u64) >> 0x20) as u32;
      v218 = v18 as u32;
      v220 = v86;
      v221 = v87;
      v222 = v88;
      v223 = v89;
      v224 = v90;
      v40 = a3[1];
      v50 = a3[2];
      if (v50 != -1 && (v43 = *((v50 + 8) as *mut i64), *((v50 + 8) as *mut i64) = v43 + 1, v43 < 0)) {
        (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v294._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
      v20 = v40;
      v293 = v50;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v15,&mut v20);
      if v15 == 0 {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextinternal_nodes_are_nonemptynon_root_leaves_are_nonempty_,0x34,0x10964c678); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v192 = v239;
      v191 = v238;
      v193 = v240;
      v196 = v243;
      v195 = v242;
      v194 = v241;
      v21 = v15;
      if v50 != -1 {
        v40 = *((v50 + 8) as *mut i64);
        *((v50 + 8) as *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v20,&mut v21);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v21);
      v50 = CONCAT44(v193,v192);
      if v50 != -1 {
        v40 = *((v50 + 8) as *mut i64);
        *((v50 + 8) as *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,0x50,8);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v47 != core::ptr::null_mut__ {
        v12._8_8_ = v293;
        v12._0_8_ = v20;
        *v47 = v12._0_16_;
        v47[1] = v294._0_16_;
        if v41 != 0 {
          if *v83 as *mut *const () != core::ptr::null_mut__ {
            (*(*v83 as *mut *const ()))(v41);
          }
          if v83[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v83[1],v83[2]);
          }
        }
        memcpy(&mut v15,&mut v19,0x610);
        v25 = v26;
        v268 = v289;
        v279 = v231;
        v280 = v232;
        v281 = v233;
        v283 = ((v234 as u64) >> 0x20) as u32;
        v282 = v234 as u32;
        v285 = ((v235 as u64) >> 0x20) as u32;
        v284 = v235 as u32;
        v24._0_4_ = SUB84((v236 as u64) >> 0x20,0);
        v286 = v236 as u32;
        v271._8_8_ = v222;
        v271._0_8_ = v221;
        v272 = v223;
        v273 = v224;
        v276._8_8_ = v228;
        v276._0_8_ = v227;
        v274 = v225;
        v275 = v226;
        v277 = v229;
        v278 = v230;
        v8._4_4_ = v215;
        v8._0_4_ = v23;
        v8._8_4_ = v216;
        v8._12_4_ = v217;
        v9._4_4_ = v219;
        v9._0_4_ = v218;
        v9._8_8_ = v220;
        v266 = 1;
        v267 = 0x109637690 as *mut u64;
        v269 = v47;
        v270 = 0x1096376c0 as *mut u64;
        v288 = ((v237 as u64) >> 0x20) as u32;
        v287 = v237 as u32;
        __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,&mut v15,0x1096376f0);
        return;
      }
    }
    else {
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v22,s_10963c700);
      v120 = 2;
      v121 = 0x18;
      v122 = 0x107e30d50;
      v123 = 0x10;
      v145 = 0xff;
      v141 = 0;
      v142 = 0;
      v118 = 0xffffffff;
      v113 = 0;
      v143 = 0x1010101;
      v124 = 0xff;
      v125 = 0xff;
      v126 = 0xff;
      v127 = 0xff;
      v130 = 0;
      v146 = dat_106fee0c0;
      v131 = core::ptr::null_mut__;
      v133 = 0;
      v114 = 0;
      v115 = 8;
      v116 = 0;
      v134 = 0;
      v135 = 0;
      v136 = 0;
      v137 = 0;
      v138 = 0;
      v139 = 0;
      v140 = 0;
      v119 = 2;
      v158 = 1;
      v157 = 0xffff00f3;
      v154 = 0xffffffff;
      v155 = 0xffffffff;
      v156 = 0xff;
      v148 = 0xfffffffffffffffd;
      v151 = 0;
      v149 = 0;
      v117 = (v57 as u64) << 0x20 | 1;
      if v6 & 1 != 0 {
        v147 = ((dat_106fee0c0 as u64) >> 0x28) as [u8; 3];
        v146._0_4_ = dat_106fee0c0 as u32;
        v146 = (v146 as u32) as [u8; 5];
      }
      v144 = 0x101;
      v152 = 8;
      v150 = 2;
      v128 = 1;
      v129 = 0x109637618;
      v41 = a3[1];
      v50 = a3[2];
      if (v50 != -1 && (v40 = *((v50 + 8) as *mut i64), *((v50 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
        (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))();
        return;
      }
      v161._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
      v19 = v41;
      v160 = v50;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v15,&mut v19);
      if v15 == 0 {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextinternal_nodes_are_nonemptynon_root_leaves_are_nonempty_,0x34,0x10964c678);
      }
      v216 = v239;
      v215 = v238;
      v217 = v240;
      v220 = v243;
      v219 = v242;
      v218 = v241;
      v23 = v15;
      if v50 != -1 {
        v41 = *((v50 + 8) as *mut i64);
        *((v50 + 8) as *mut i64) = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v15,&mut v23);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v23);
      v50 = CONCAT44(v217,v216);
      if v50 != -1 {
        v41 = *((v50 + 8) as *mut i64);
        *((v50 + 8) as *mut i64) = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,0x50,8);
        }
      }
      v47 = v131;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v51 != core::ptr::null_mut__ {
        v10._4_4_ = v238;
        v10._0_4_ = v15;
        v10._8_4_ = v239;
        v10._12_4_ = v240;
        v11._4_4_ = v242;
        v11._0_4_ = v241;
        v11._8_8_ = v243;
        *v51 = v10._0_16_;
        v51[1] = v11._0_16_;
        if v47 != core::ptr::null_mut__ {
          if *v132 as *mut *const () != core::ptr::null_mut__ {
            (*(*v132 as *mut *const ()))(v47);
          }
          if v132[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v132[1],v132[2]);
          }
        }
        v131 = v51;
        v132 = 0x109637648 as *mut u64;
        __RNvXsi_NtNtNtCsEUXNfmgVVH_2ui10components6button11icon_buttonNtB5_10IconButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,v22,0x109637678);
        return;
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20); // crossjump-dupe
// label_1026254b4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  }
  else {
    v41 = *((a1 + 0x2600) as *mut i64);
    v4 = *((a1 + 0x290a) as *mut u8);
    v52 = v4 as u64;
    v5 = *((a1 + 0x290b) as *mut u8);
    v49 = (v5 as u64) as *mut u64;
    v47 = *((a1 + 0x1880) as *mut *mut [u8; 16]);
    if *((v50 + 0x408) as *mut i64) != 0 {
      v40 = 0;
      v42 = *((v50 + 0x3f8) as *mut u64);
      v43 = *((v50 + 0x3f0) as *mut i64);
      v10._0_16_ = ZEXT816(0x6363636363636363);
      v45 = v42 & 0xc71ac4e68ddd59f2;
      v56._0_8_ = *((v43 + v45) as *mut u64);
      v56._8_8_ = 0;
      v2 = CONCAT17(-((v56._0_8_ >> 0x38) as u8 == SUB161(v10._0_16_,7)),CONCAT16(-((v56._0_8_ >> 0x30) as u8 == SUB161(v10._0_16_,6)),CONCAT15(-((v56._0_8_ >> 0x28) as u8 == SUB161(v10._0_16_,5)),CONCAT14(-((v56._0_8_ >> 0x20) as u8 == SUB161(v10._0_16_,4)),CONCAT13(-((v56._0_8_ >> 0x18) as u8 == SUB161(v10._0_16_,3)),CONCAT12(-((v56._0_8_ >> 0x10) as u8 == SUB161(v10._0_16_,2)),CONCAT11(-((v56._0_8_ >> 8) as u8 == SUB161(v10._0_16_,1)),-(v56._0_8_ as u8 == SUB161(v10._0_16_,0))))))))) & 0x8080808080808080;
// label_102624280:
      if v2 != 0 {
        v7 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
        v46 = v43 + (v45 + ((LZCOUNT(v7 >> 0x20 | v7 << 0x20) as u64) >> 3) & v42) * -0x20;
        if *((v46 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v46 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
          v40 = *((v46 + -0x10) as *mut i64);
          (**((*((v46 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v15,v40);
          if CONCAT44(v240,v239) != -0x38e53b197222a60e || CONCAT44(v238,v15) != -0x2d620ed814110a65 {
            /* kuna: unstructured goto to label_1026254cc */ panic!("kuna: unstructured goto to label_1026254cc");
          }
          v44 = *((v40 + 0x1cb) as *mut u8);
          /* kuna: unstructured goto to label_102624908 */ panic!("kuna: unstructured goto to label_102624908");
        }
        v2 = v2 - 1 & v2;
        /* kuna: unstructured goto to label_102624280 */ panic!("kuna: unstructured goto to label_102624280");
      }
      if NEON_umaxv(CONCAT17(-(SUB161(v56._0_16_,7) == 0xff),CONCAT16(-(SUB161(v56._0_16_,6) == 0xff),CONCAT15(-(SUB161(v56._0_16_,5) == 0xff),CONCAT14(-(SUB161(v56._0_16_,4) == 0xff),CONCAT13(-(SUB161(v56._0_16_,3) == 0xff),CONCAT12(-(SUB161(v56._0_16_,2) == 0xff),CONCAT11(-(SUB161(v56._0_16_,1) == 0xff),-(SUB161(v56._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v40 += 8;
        v45 = v45 + v40 & v42;
        v56._0_8_ = *((v43 + v45) as *mut u64);
        v56._8_8_ = 0;
        v2 = CONCAT17(-((v56._0_8_ >> 0x38) as u8 == SUB161(v10._0_16_,7)),CONCAT16(-((v56._0_8_ >> 0x30) as u8 == SUB161(v10._0_16_,6)),CONCAT15(-((v56._0_8_ >> 0x28) as u8 == SUB161(v10._0_16_,5)),CONCAT14(-((v56._0_8_ >> 0x20) as u8 == SUB161(v10._0_16_,4)),CONCAT13(-((v56._0_8_ >> 0x18) as u8 == SUB161(v10._0_16_,3)),CONCAT12(-((v56._0_8_ >> 0x10) as u8 == SUB161(v10._0_16_,2)),CONCAT11(-((v56._0_8_ >> 8) as u8 == SUB161(v10._0_16_,1)),-(v56._0_8_ as u8 == SUB161(v10._0_16_,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_102624280 */ panic!("kuna: unstructured goto to label_102624280");
      }
    }
    v44 = 0;
// label_102624908:
    v6 = v32 as u32 & (v47 == 0xffffffffffffffff as *mut [u8; 16]) as u32 & (((v41 != 0) | v4 | v5) as u8 ^ 1);
    v51 = (v6 as u64) as *mut u32;
    if a2 & 1 != 0 {
      v58 = CONCAT14(v4,v5 as u32) as u64;
      v60 = *(&mut a3[1] as *mut u32);
      v59 = *((a3 as i64 + 0xc) as *mut u32);
      v62 = a3[2] as *mut u64;
      v53 = &mut v15;
      if (v62 != 0xffffffffffffffff as *mut u64 && (v40 = v62[1], v62[1] = v40 + 1, v40 < 0)) {
        (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))();
        return;
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v15,s_10963c700);
      v258 = 2;
      v259 = 0x18;
      v260 = 0x107e30d50;
      v261 = 0x10;
      v36 = &mut v24[1] as *mut u64;
      v282 = CONCAT31(v282._1_3_,0xff);
      v275 &= 0xffffffff00000000;
      v276._12_4_ = 0;
      v251 = 0;
      v262 = 0xff;
      v263 = 0xff;
      v264 = 0xff;
      v265 = 0xff;
      v266 = 0;
      v55 = &mut v25;
      v25 = 0;
      v269 = core::ptr::null_mut__;
      v47 = &mut v8;
      v14._8_8_ = 0;
      v14._0_8_ = v8._8_8_;
      v8._0_16_ = v14._0_16_ << 0x40;
      v252 = 0;
      v253 = 8;
      v274 = 0;
      v272 = 0;
      v273 = 0;
      v271._0_16_ = ZEXT816(0);
      v9._0_16_ = ZEXT816(0);
      v257 = 2;
      v254 = dat_107e30aa0;
      v255 = dat_107e30aa8;
      v287 = ((dat_107db6af0 as u64) >> 0x20) as u32;
      v24._0_4_ = SUB84(dat_107db6af0,0);
      v256 = 0x4214000000000000;
      v279 = CONCAT35(v279._5_3_,0x601010101);
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v26,0xe0);
      v291 = 0x3f900000;
      v54 = &mut v27;
      if v6 != 0 {
        v290 = 1;
        __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v19,&mut v26,0x10963d438);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v9,&mut v19);
        memcpy(&mut v23,&mut v15,0x610);
        v191 = SUB164(v8._0_16_,4);
        v21 = SUB164(v8._0_16_,0);
        v193 = SUB164(v8._0_16_,0xc);
        v192 = SUB164(v8._0_16_,8);
        v195 = SUB164(v9._0_16_,4);
        v194 = SUB164(v9._0_16_,0);
        v47 = (v24[0] as u64) as *mut [u8; 16];
        v27 = CONCAT43(v287,v24._1_3_);
        v31[0]._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
        v36 = v62;
        v213 = v25;
        v214 = v268;
        v61 = v270;
        v205 = v277;
        v206 = v278;
        v207 = v279;
        v208 = v280;
        v209 = v281;
        v197 = v271._0_8_;
        v198 = v271._8_8_;
        v199 = v272;
        v200 = v273;
        v201 = v274;
        v202 = v275;
        v203 = v276._0_8_;
        v204 = v276._8_8_;
        v196 = v9._8_8_;
        v190 = v288;
        v210 = v282;
        v211 = v283;
        v212 = v284;
        v52 = v266;
        v49 = v267;
        v51 = v269;
        /* kuna: unstructured goto to label_102624b08 */ panic!("kuna: unstructured goto to label_102624b08");
      }
      v290 = 0xe;
      __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v19,&mut v26,0x10963d438);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v9,&mut v19);
      memcpy(&mut v23,&mut v15,0x610);
      v51 = v269;
      v52 = v266;
      v213 = v25;
      v214 = v268;
      v61 = v270;
      v205 = v277;
      v206 = v278;
      v207 = v279;
      v208 = v280;
      v209 = v281;
      v210 = v282;
      v212 = v284;
      v211 = v283;
      v197 = v271._0_8_;
      v198 = v271._8_8_;
      v199 = v272;
      v200 = v273;
      v201 = v274;
      v202 = v275;
      v203 = v276._0_8_;
      v204 = v276._8_8_;
      v191 = SUB164(v8._0_16_,4);
      v21 = SUB164(v8._0_16_,0);
      v193 = SUB164(v8._0_16_,0xc);
      v192 = SUB164(v8._0_16_,8);
      v196 = SUB168(v9._0_16_,8);
      v195 = SUB164(v9._0_16_,4);
      v194 = SUB164(v9._0_16_,0);
      v27 = CONCAT43(v287,v24._1_3_);
      v190 = v288;
      v31[0]._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
      v49 = v267;
      if v41 == 0 {
        /* kuna: unstructured goto to label_102625090 */ panic!("kuna: unstructured goto to label_102625090");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v20,0x107e33ad0,0x34);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v47 != core::ptr::null_mut__ {
        v13._8_8_ = v293;
        v13._0_8_ = v20;
        *v47 = v13._0_16_;
        *(v47[1] as *mut u64) = v294._0_8_;
        if v52 != 0 {
          if *v267 as *mut *const () != core::ptr::null_mut__ {
            (*(*v267 as *mut *const ()))(v52);
          }
          if v267[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v267[1],v267[2]);
          }
        }
        memcpy(&mut v19,&mut v15,0x610);
        v186 = CONCAT44(v286,v285);
        v162 = v47;
        v187 = 1;
        v188 = CONCAT43(v287,v24._1_3_);
        v36 = v62;
        v164 = v25;
        v165 = v268;
        v178 = v277;
        v179 = v278;
        v180 = v279;
        v181 = v280;
        v182 = v281;
        v170 = v271._0_8_;
        v171 = v271._8_8_;
        v172 = v272;
        v173 = v273;
        v174 = v274;
        v175 = v275;
        v176 = v276._0_8_;
        v177 = v276._8_8_;
        v168._0_16_ = v8._0_16_;
        v47 = v162;
        v166 = v51;
        v167 = v270;
        v169._0_16_ = v9._0_16_;
        v189 = v288;
        v183 = v282;
        v184 = v283;
        v185 = v284;
// label_102625058:
        v163 = 0x109634b00;
        if v36 != 0xffffffffffffffff as *mut u64 {
          v163 = 0x109634b00;
          v41 = v36[1];
          v36[1] = v41 + -1;
          LORelease();
          v47 = v162;
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,0x50,8);
            v47 = v162;
          }
        }
        /* kuna: unstructured goto to label_1026253ac */ panic!("kuna: unstructured goto to label_1026253ac");
      }
      /* kuna: unstructured goto to label_1026254b4 */ panic!("kuna: unstructured goto to label_1026254b4");
    }
    v48 = *(&mut a3[1] as *mut u32);
    v36 = (v48 as u64) as *mut u64;
    v3 = *((a3 as i64 + 0xc) as *mut u32);
    v53 = (v3 as u64) as *mut u32;
    v54 = a3[2] as *mut [u8; 7];
    v62 = CONCAT44(v62._4_4_,v44 as u32) as *mut u64;
    if v54 != 0xffffffffffffffff as *mut [u8; 7] { // branch-flip
      v1 = &mut v54[1] as *mut i64;
      v40 = *v1;
      *v1 = v40 + 1;
      if v40 < 0 {
        (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))();
        return;
      }
      v159._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
      v40 = *v1;
      *v1 = v40 + 1;
      if v40 < 0 {
        (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))();
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u32;
    }
    else {
      v159._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u32;
    }
    v55 = v49;
    if v35 == core::ptr::null_mut__ {
      loop {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_102625090:
        if v58 & 0x100000000 != 0 {
          v37 = 0x107e33aa5;
          v39 = 0x2b;
// label_1026250cc:
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v20,v37,v39);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
          if v38 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1026254b4 */ panic!("kuna: unstructured goto to label_1026254b4");
          }
          *v38 = *(&mut v53[800] as *mut [u8; 16]);
          *(v38[1] as *mut u64) = v294._0_8_;
          if v52 != 0 {
            if *v49 as *mut *const () != core::ptr::null_mut__ {
              (*(*v49 as *mut *const ()))(v52);
            }
            if v49[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v49[1],v49[2]);
            }
          }
          memcpy(&mut v19,&mut v15,0x610);
          v164 = *v55;
          v165 = v55[1];
          v186 = *(&mut v47[9][4] as *mut u64);
          v185 = ((*(&mut v47[8][0xc] as *mut u64) as u64) >> 0x20) as u32;
          v178 = *(v47[6] as *mut u64);
          v179 = *(&mut v47[6][8] as *mut u64);
          v180 = *(v47[7] as *mut u64);
          v181 = *(&mut v47[7][8] as *mut u64);
          v182 = *(v47[8] as *mut u64);
          v184 = ((*(&mut v47[8][8] as *mut u64) as u64) >> 0x20) as u32;
          v183 = *(&mut v47[8][8] as *mut u64) as u32;
          v170 = *(v47[2] as *mut u64);
          v171 = *(&mut v47[2][8] as *mut u64);
          v172 = *(v47[3] as *mut u64);
          v173 = *(&mut v47[3][8] as *mut u64);
          v174 = *(v47[4] as *mut u64);
          v175 = *(&mut v47[4][8] as *mut u64);
          v176 = *(v47[5] as *mut u64);
          v177 = *(&mut v47[5][8] as *mut u64);
          v168._0_16_ = *v47;
          v169._0_16_ = v47[1];
          v162 = v38;
          v187 = 1;
          v188 = *v36 as [u8; 7];
          v189 = *((v36 as i64 + 7) as *mut u32);
          v36 = v62;
          v47 = v162;
          v166 = v51;
          v167 = v61;
          /* kuna: unstructured goto to label_102625058 */ panic!("kuna: unstructured goto to label_102625058");
        }
        if v58 & 1 != 0 {
          v37 = 0x107e33a8f;
          v39 = 0x16;
          /* kuna: unstructured goto to label_1026250cc */ panic!("kuna: unstructured goto to label_1026250cc");
        }
        v47 = 0x1 as *mut [u8; 16];
        v36 = v62;
// label_102624b08:
        v187 = v47 as u8;
        if v32 & 1 == 0 {
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v20,0x107e33a83,0xc);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
          if v47 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1026254b4 */ panic!("kuna: unstructured goto to label_1026254b4");
          }
          *v47 = *(&mut v53[800] as *mut [u8; 16]);
          *(v47[1] as *mut u64) = v294._0_8_;
          if v52 != 0 {
            if *v49 as *mut *const () != core::ptr::null_mut__ {
              (*(*v49 as *mut *const ()))(v52);
            }
            if v49[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v49[1],v49[2]);
            }
          }
          memcpy(&mut v19,&mut v23,0x610);
          v186 = *((v54 as i64 + 0xa4) as *mut u64);
          v185 = ((*((v54 as i64 + 0x9c) as *mut u64) as u64) >> 0x20) as u32;
          v164 = *(&mut v54[0x16] as *mut u64);
          v165 = *(&mut v54[0x17] as *mut u64);
          v178 = *(&mut v54[0xe] as *mut u64);
          v179 = *(&mut v54[0xf] as *mut u64);
          v180 = *(&mut v54[0x10] as *mut u64);
          v181 = *(&mut v54[0x11] as *mut u64);
          v182 = *(&mut v54[0x12] as *mut u64);
          v184 = ((*(&mut v54[0x13] as *mut u64) as u64) >> 0x20) as u32;
          v183 = *(&mut v54[0x13] as *mut u64) as u32;
          v170 = *(&mut v54[6] as *mut u64);
          v171 = *(&mut v54[7] as *mut u64);
          v172 = *(&mut v54[8] as *mut u64);
          v173 = *(&mut v54[9] as *mut u64);
          v174 = *(&mut v54[10] as *mut u64);
          v175 = *(&mut v54[0xb] as *mut u64);
          v176 = *(&mut v54[0xc] as *mut u64);
          v177 = *(&mut v54[0xd] as *mut u64);
          v168._0_16_ = *(&mut v54[2] as *mut [u8; 16]);
          v169._0_16_ = *(&mut v54[4] as *mut [u8; 16]);
          v162 = v47;
          v189 = *((v54 as i64 + 7) as *mut u32);
          v166 = v51;
          v167 = v61;
          v188 = v27;
          /* kuna: unstructured goto to label_102625058 */ panic!("kuna: unstructured goto to label_102625058");
        }
        if (v36 != 0xffffffffffffffff as *mut u64 && (v41 = v36[1], v36[1] = v41 + 1, v41 < 0)) {
          (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
        v62 = v36;
        if !(v33 == core::ptr::null_mut__) {
          break;
        }
      }
      *v33 = 1;
      v33[1] = 1;
      *(&mut v33[2] as *mut u32) = v60;
      *((v33 as i64 + 0x14) as *mut u32) = v59;
      v33[3] = v36 as u64;
      *(&mut v33[4] as *mut [u8; 16]) = *(&mut a3[3] as *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v47 != core::ptr::null_mut__ {
        (*v47)[0] = 0xff;
        *(&mut (*v47)[8] as *mut *mut u64) = v33;
        *(v47[1] as *mut u64) = 0x109634e28;
        if v52 != 0 {
          if *v49 as *mut *const () != core::ptr::null_mut__ {
            (*(*v49 as *mut *const ()))(v52);
          }
          if v49[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v49[1],v49[2]);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u32;
        if v34 != core::ptr::null_mut__ {
          *v34 = v60;
          v34[1] = v59;
          *(&mut v34[2] as *mut *mut u64) = v36;
          *(&mut v34[4] as *mut [u8; 16]) = *(&mut v53[0x46c] as *mut [u8; 16]);
          if v51 != core::ptr::null_mut__ {
            if *v61 as *mut *const () != core::ptr::null_mut__ {
              (*(*v61 as *mut *const ()))(v51);
            }
            if v61[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v61[1],v61[2]);
            }
          }
          memcpy(&mut v19,&mut v23,0x610);
          v186 = *((v54 as i64 + 0xa4) as *mut u64);
          v185 = ((*((v54 as i64 + 0x9c) as *mut u64) as u64) >> 0x20) as u32;
          v164 = *(&mut v54[0x16] as *mut u64);
          v165 = *(&mut v54[0x17] as *mut u64);
          v178 = *(&mut v54[0xe] as *mut u64);
          v179 = *(&mut v54[0xf] as *mut u64);
          v180 = *(&mut v54[0x10] as *mut u64);
          v181 = *(&mut v54[0x11] as *mut u64);
          v182 = *(&mut v54[0x12] as *mut u64);
          v184 = ((*(&mut v54[0x13] as *mut u64) as u64) >> 0x20) as u32;
          v183 = *(&mut v54[0x13] as *mut u64) as u32;
          v170 = *(&mut v54[6] as *mut u64);
          v171 = *(&mut v54[7] as *mut u64);
          v172 = *(&mut v54[8] as *mut u64);
          v173 = *(&mut v54[9] as *mut u64);
          v174 = *(&mut v54[10] as *mut u64);
          v175 = *(&mut v54[0xb] as *mut u64);
          v176 = *(&mut v54[0xc] as *mut u64);
          v177 = *(&mut v54[0xd] as *mut u64);
          v168._0_16_ = *(&mut v54[2] as *mut [u8; 16]);
          v169._0_16_ = *(&mut v54[4] as *mut [u8; 16]);
          v162 = v47;
          v163 = 0x109634e58;
          v166 = v34 as *mut [u8; 16];
          v167 = 0x109634e88 as *mut u64;
          v188 = v27;
          v189 = *((v54 as i64 + 7) as *mut u32);
          v47 = v162;
// label_1026253ac:
          v162 = v47;
          __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v20,0x109636ce0);
          *((v295 + 0x130) as *mut u64) = 0x3e80000000000001;
          *((v295 + 0x138) as *mut u64) = 0x3e80000000000001;
          *((v295 + 0x140) as *mut u64) = 0x3e80000000000001;
          *((v295 + 0x148) as *mut u64) = 0x3e80000000000001;
          *((v295 + 0x110) as *mut u64) = 0x3f80000000000000;
          *((v295 + 0x118) as *mut u64) = 0x3f80000000000000;
          *((v295 + 0x120) as *mut u64) = 0x3f80000000000000;
          *((v295 + 0x128) as *mut u64) = 0x3f80000000000000;
          v50 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v50) as *mut i64);
          v37 = *((v50 + 0x34c) as *mut u64);
          v39 = *((v50 + 0x354) as *mut u64);
          *(&mut v53[0x46c] as *mut u64) = v37;
          *(&mut v53[0x46e] as *mut u64) = v39;
          *((v295 + 0x250) as *mut u32) = 1;
          *((v295 + 0x254) as *mut u64) = v37;
          *((v295 + 0x25c) as *mut u64) = v39;
          memcpy(v28,&mut v20,0x3f8);
          memcpy(v29,v30,0x130);
          *((v295 + 0x270) as *mut u16) = 0x202;
          v292 = v295;
          __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v31,&mut v19,0x10963d438);
          __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v28,v31);
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(a0,v28);
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
      }
      /* kuna: unstructured goto to label_1026254b4 */ panic!("kuna: unstructured goto to label_1026254b4");
    }
    *v35 = v48;
    v35[1] = v3;
    *(&mut v35[2] as *mut *mut [u8; 7]) = v54;
    *(&mut v35[4] as *mut [u8; 16]) = v159._0_16_;
    v35[8] = v57;
    *(&mut v35[9] as *mut u8) = v6 as u8;
    *((v35 as i64 + 0x25) as *mut bool) = v41 != 0;
    *((v35 as i64 + 0x26) as *mut bool) = v47 != 0xffffffffffffffff as *mut [u8; 16];
    *((v35 as i64 + 0x27) as *mut u8) = v4;
    *(&mut v35[10] as *mut u8) = v5;
    *((v35 as i64 + 0x29) as *mut u8) = v32 as u8;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
    if v36 != core::ptr::null_mut__ {
      *v36 = 1;
      v36[1] = 1;
      *(&mut v36[2] as *mut u32) = v48;
      *((v36 as i64 + 0x14) as *mut u32) = v3;
      v36[3] = v54 as u64;
      *(&mut v36[4] as *mut [u8; 16]) = *(&mut a3[3] as *mut [u8; 16]);
      *(&mut v36[6] as *mut u8) = v44 & 1;
      v238 = ((v35 as u64) >> 0x20) as u32;
      v15 = v35 as u32;
      v240 = 1;
      v239 = 0x964d120;
      v242 = ((v36 as u64) >> 0x20) as u32;
      v241 = SUB84(v36,0);
      v243 = 0x10964d0f0;
      v244 = 2;
      v246 = 0x18;
      v247 = 0x107e45402;
      v248 = 0x12;
      v249 = 0x103;
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components16right_click_menu14RightClickMenuNtNtBZ_12context_menu11ContextMenuEECs8IpwkmZUuEM_11thread_view(a0,&mut v15);
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
// label_1026254cc:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096571f0);
  (*(SoftwareBreakpoint(1,0x1026254dc) as *mut *const ()))();
  return;
}