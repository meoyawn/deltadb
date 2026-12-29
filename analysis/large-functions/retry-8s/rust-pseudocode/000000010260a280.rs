// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10260a280; symbol: __RNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB6_10ThreadView19send_ready_mentions

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB6_10ThreadView19send_ready_mentions(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: *mut i64; // stack - 0x1960 | stack - 0x1ce8 | x10 | x8 | x9
  let mut v2: u32; // w12
  let mut v3: i32; // stack - 0x1a4f | stack - 0x1a5f | w13
  let mut v4: i32; // w8
  let mut v5: u32; // s0 | w13
  let mut v6: *mut (); // stack - 0x1be8 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x1708 | stack - 0x1790 | stack - 0x1969 | stack - 0x1970 | stack - 0x1a5b | stack - 0x1a5f | stack - 0x1a60 | stack - 0x1a67 | stack - 0x1a68 | stack - 0x1a90 | stack - 0x1ba0 | stack - 0x1bd0 | stack - 0x1bf8 | stack - 0x1c70 | stack - 0x2b1 | stack - 0x2b8 | stack - 0x2bc | stack - 0x2c0 | w10 | w13 | w26 | w8 | w9 | x10 | x20 | x25 | x28 | x8
  let mut v8: i64; // stack - 0x1c88 | x10 | x9
  let mut v9: i64; // stack - 0x1c80 | x8 | x9
  let mut v10: i64; // stack - 0x1c98 | x8 | x9
  let mut v11: i64; // stack - 0x1c90 | x11 | x9
  let mut v12: [u8; 16]; // q0 | stack - 0x1961 | stack - 0x1968 | stack - 0x1969 | stack - 0x1970 | stack - 0x1bc0 | x9
  let mut v13: [u8; 16]; // q1 | stack - 0x1951 | stack - 0x1957 | stack - 0x1958 | stack - 0x1959 | stack - 0x195f | stack - 0x1960 | stack - 0x1bb0
  let mut v14: [u8; 16]; // q2 | stack - 0x1777 | stack - 0x1778
  let mut v15: [u8; 16]; // q1 | stack - 0x1777 | stack - 0x1778 | stack - 0x2b0
  let mut v16: [u8; 16]; // q1 | stack - 0x1767 | stack - 0x1768 | stack - 0x176f | stack - 0x1770
  let mut v17: [u8; 16]; // q0 | stack - 0x1ba0 | stack - 0x2b1 | stack - 0x2b8 | stack - 0x2bc | stack - 0x2c0 | x1 | x8
  let mut v18: [u8; 16]; // q0 | q1 | q2 | stack - 0x1768 | stack - 0x1970 | stack - 0x260 | stack - 0x2b1 | stack - 0x2b8 | x1:x0
  let mut v19: u64; // stack - 0x1d00 | x1 | x8
  let mut v20: [u8; 16]; // q1 | stack - 0x1778 | stack - 0x2a1 | stack - 0x2a8
  let mut v21: [u8; 16]; // q0 | q1 | stack - 0x1758 | stack - 0x1970 | stack - 0x2a1 | stack - 0x2a8
  let mut v22: [u8; 16]; // q0 | stack - 0x18a0 | stack - 0x1960 | stack - 0x2a1 | stack - 0x2a8 | stack - 0x2a9 | stack - 0x2b0
  let mut v23: u64; // stack - 0x1cf8 | x2 | x9
  let mut v24: [u8; 16]; // q0 | q1 | q3 | stack - 0x1730 | stack - 0x1747 | stack - 0x288
  let mut v25: bool; // tmp
  let mut v26: [u8; 7]; // stack - 0x1a8f | stack - 0x2b8
  let mut v27: u32; // stack - 0x2c0 | w8
  let mut v28: [u8; 7]; // stack - 0x1970 | stack - 0x2b8
  let mut v29: *mut i64; // d0 | stack - 0x100 | stack - 0x1790 | w19 | w8 | x0 | x22 | x8
  let mut v30: i64; // stack - 0x1b88 | x22
  let mut v31: u8; // stack - 0x1a88 | stack - 0x1a90 | w26 | w8
  let mut v32: u8; // stack - 0x100 | stack - 0x19f0 | w19
  let mut v33: [u32; 2]; // stack - 0x1a08 | w8
  let mut v34: [u8; 16]; // q0 | ram 0x109652698 | stack - 0x120 | stack - 0x1ca8 | stack - 0x1cb8 | x8 | x9
  let mut v35: u8; // stack - 0x100 | stack - 0x1960 | stack - 0x2a9 | w8
  let mut v36: u64; // q0 | q1 | stack - 0x1720 | stack - 0x172f | stack - 0x1748 | stack - 0x278
  let mut v37: [u8; 64]; // stack - 0x160
  let mut v38: i64; // q0 | stack - 0xf8
  let mut v39: [u8; 8]; // d0 | d1 | q0 | stack - 0x1757 | stack - 0x1768 | stack - 0x176f | stack - 0x1770 | stack - 0x2a0 | x8
  let mut v40: *mut i64; // q0 | q1 | stack - 0x1767 | stack - 0x1768 | stack - 0x298 | x8
  let mut v41: *mut i64; // d0 | d1 | d3 | stack - 0x1738 | stack - 0x1a38 | stack - 0x1c68 | stack - 0x290 | x10 | x8
  let mut v42: u8; // stack - 0x1a70 | stack - 0x1c0c | w8 | w9
  let mut v43: i64; // stack - 0x1a80 | stack - 0x1b68 | x8 | x9
  let mut v44: u64; // d1 | stack - 0x18b0
  let mut v45: u64; // d0 | stack - 0x1828 | x27
  let mut v46: u8; // stack - 0x1950
  let mut v47: *mut i64; // d0 | d1 | q0 | stack - 0x1780 | stack - 0x1959 | stack - 0x2b0 | x23 | x8
  let mut v48: u64; // stack - 0x1b50 | x11
  let mut v49: i64; // d0 | stack - 0x1810 | x8
  let mut v50: u64; // d0 | stack - 0x1800 | stack - 0x1a90 | stack - 0x1b10 | x20
  let mut v51: i64; // d0 | stack - 0x17f8
  let mut v52: bool; // cy | tmpcy
  let mut v53: i64; // d0 | d8 | q0 | stack - 0x1a40 | stack - 0x1b18 | stack - 0x1b58 | stack - 0x1ca0 | tmp_ldxn | x0 | x1 | x19 | x20 | x26 | x8 | x9
  let mut v54: u64; // d1 | q1 | stack - 0x1778 | stack - 0x1c48 | stack - 0x2a8 | tmp_ldxn | x11 | x8
  let mut v55: i32; // stack - 0x1a48 | stack - 0x1c4c | w0 | w10 | w11 | w22
  let mut v56: *mut (); // x0
  let mut v57: *mut i64; // stack - 0x1a78 | stack - 0x1b28 | stack - 0x1b60 | stack - 0x1be8 | x0 | x11 | x19 | x21 | x22 | x9
  let mut v58: *mut i64; // stack - 0x1790 | stack - 0x1970 | stack - 0x1a88 | stack - 0x1a90 | stack - 0x1b38 | stack - 0x1b60 | stack - 0x1be0 | x0 | x10 | x19 | x22 | x23 | x26 | x8 | x9
  let mut v59: *mut (); // stack - 0x1820 | stack - 0x1c08 | x0 | x8
  let mut v60: u64; // d1 | d9 | q0 | stack - 0x1951 | stack - 0x1960 | stack - 0x1968 | stack - 0x1970 | stack - 0x1a00 | stack - 0x2b1 | x2 | x22 | x24 | x8 | x9
  let mut v61: u8; // b0 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | stack - 0x1790 | stack - 0x1a90 | w10 | w26 | w8
  let mut v62: *mut [u8; 16]; // stack - 0x1bf0 | x19 | x8 | x9
  let mut v63: *mut u64; // stack - 0x1758 | stack - 0x1cd0 | x0 | x8 | x9
  let mut v64: *mut u64; // stack - 0x1d08 | x8 | x9
  let mut v65: *mut u64; // stack - 0x1c28 | x8 | x9
  let mut v66: u64; // stack - 0x1800 | x0 | x1 | x10 | x11 | x20 | x25 | x8 | x9
  let mut v67: *mut u64; // x21 | x22 | x8
  let mut v68: *mut u64; // x8
  let mut v69: u64; // stack - 0x1b80 | x20 | x23 | x8
  let mut v70: *mut i64; // stack - 0x1818 | stack - 0x1be0 | x10 | x8
  let mut v71: u64; // x8
  let mut v72: *mut *const (); // pc | x9
  let mut v73: *mut i64; // x9
  let mut v74: i64; // stack - 0x1710 | stack - 0x1968 | stack - 0x1970 | stack - 0x1c00 | x0 | x21 | x24 | x27 | x28 | x8 | x9
  let mut v75: u64; // stack - 0x1bd0 | x8 | x9
  let mut v76: i64; // x8 | x9
  let mut v77: i64; // x9
  let mut v78: i64; // d1 | stack - 0x1720 | stack - 0x1b88 | stack - 0x250 | stack - 0xf0 | x12 | x21 | x22 | x25 | x9
  let mut v79: i64; // x10
  let mut v80: i64; // q0 | stack - 0x15f8 | stack - 0x1728 | stack - 0x1808 | stack - 0x1968 | stack - 0x258 | x10 | x12 | x20 | x22 | x23 | x25 | x8
  let mut v81: i64; // x10 | x9
  let mut v82: *mut i64; // d1 | stack - 0x1780 | stack - 0x1a38 | stack - 0x1c68 | stack - 0x2b0 | x10 | x21 | x8
  let mut v83: *mut i64; // x10
  let mut v84: u32; // w11 | w19
  let mut v85: i64; // x11
  let mut v86: i64; // x12
  let mut v87: i64; // d0 | stack - 0x1790 | stack - 0x1970 | stack - 0x2c0 | x0 | x11 | x12 | x13 | x20 | x24 | x27 | x8
  let mut v88: *mut i64; // stack - 0x1788 | stack - 0x1b60 | stack - 0x1bf8 | x19 | x9
  let mut v89: *mut [u8; 16]; // stack - 0x1cd8 | x19 | x21 | x9
  let mut v90: *mut [u8; 16]; // x19
  let mut v91: i64; // stack - 0x1960 | x19 | x20 | x26
  let mut v92: *mut [u8; 16]; // stack - 0x1cd8 | x19 | x21 | x9
  let mut v93: u64; // stack - 0x1708 | stack - 0x1790 | stack - 0x1bd0 | stack - 0x1bf8 | x10 | x20 | x25 | x28 | x8
  let mut v94: *mut [u8; 16]; // stack - 0x1778 | stack - 0x1bd0 | stack - 0x1cc8 | stack - 0x1cd8 | x1 | x19 | x21 | x9
  let mut v95: *mut u64; // x21 | x22
  let mut v96: *mut i64; // stack - 0x100 | stack - 0x1790 | stack - 0x1cb0 | x0 | x10 | x19 | x22 | x26 | x8 | x9
  let mut v97: u64; // stack - 0x1800 | stack - 0x1828 | stack - 0x1b30 | x10 | x11 | x20 | x22 | x27 | x8 | x9
  let mut v98: i64; // q1 | stack - 0x1718 | stack - 0x248 | stack - 0xe8 | x12 | x13 | x21 | x22 | x26 | x28
  let mut v99: *mut i64; // stack - 0x1780 | stack - 0x1a88 | stack - 0x1be0 | x23 | x8
  let mut v100: *mut i64; // stack - 0x1cb0 | x0 | x1 | x10 | x19 | x22 | x26 | x8 | x9
  let mut v101: i64; // d0 | q0 | stack - 0x1970 | stack - 0x1b18 | stack - 0x1ce0 | tmp_ldxn | x1 | x10 | x20 | x24 | x8 | x9
  let mut v102: u64; // d0 | q1 | stack - 0x195f
  let mut v103: u8; // h0 | stack - 0x100 | stack - 0x19f0 | stack - 0x1a18 | stack - 0x1c50 | w10 | w19 | w9
  let mut v104: u8; // s0
  let mut v105: u8; // s0
  let mut v106: u64; // q0 | stack - 0x1957
  let mut v107: u64; // d1 | stack - 0x194f
  let mut v108: u64; // d1 | stack - 0x1960 | stack - 0x1968 | stack - 0x19f8 | stack - 0x2a9 | x23 | x8
  let mut v109: u8; // h1 | stack - 0x1a80 | w9
  let mut v110: u8; // s1 | stack - 0x1a70 | stack - 0x1c0c | w8 | w9
  let mut v111: u8; // s1 | stack - 0x1a60 | stack - 0x1c70 | w10 | w9
  let mut v112: u8; // d1 | stack - 0x1a30 | stack - 0x1c74 | w10 | w11 | w9
  let mut v113: u8; // d1 | stack - 0x1c54 | w9
  let mut v114: u8; // d1 | w8
  let mut v115: u8; // d1
  let mut v116: i64; // q1 | stack - 0x1c40 | x10 | x11
  let mut v117: i64; // d2 | stack - 0x1c38 | x10
  let mut v118: u64; // q2 | stack - 0x1c30 | x8 | x9
  let mut v119: *mut u64; // stack - 0x1cf0 | x1 | x19 | x20 | x8 | x9
  let mut v120: *mut [u8; 16]; // stack - 0x1cc8 | x19 | x21 | x9
  let mut v121: i64; // q1 | ram 0x1096526b0 | stack - 0x108 | stack - 0x1cc0 | x8
  let mut v122: i64; // stack - 0x120 | stack - 0x1cb8 | x10 | x12 | x9
  let mut v123: u64; // stack - 0x118 | stack - 0x1ca8 | x10 | x12 | x8 | x9
  let mut v124: *mut i64; // d1 | ram 0x109630608 | stack - 0x1818 | stack - 0x1960 | stack - 0x1a88 | stack - 0x1be0 | x10 | x23 | x8
  let mut v125: i64; // q1 | ram 0x109630610 | stack - 0x1958 | stack - 0x1bd8
  let mut v126: [u8; 16]; // d0 | q0 | ram 0x1096305f8 | stack - 0x1970 | stack - 0x1bd0 | x20 | x25 | x8 | x9
  let mut v127: u64; // stack - 0x1b90 | x8
  let mut v128: u64; // stack - 0x1b80 | x20
  let mut v129: i64; // stack - 0x1b70 | x8
  let mut v130: *mut i64; // stack - 0x1a88 | stack - 0x1a90 | stack - 0x1b60 | x19 | x8
  let mut v131: i64; // stack - 0x1b58 | x10 | x19 | x8
  let mut v132: i64; // stack - 0x1b48 | x10
  let mut v133: *mut i64; // stack - 0x1b40 | x9
  let mut v134: *mut i64; // stack - 0x1b38 | x19
  let mut v135: u64; // stack - 0x1b30 | x22
  let mut v136: *mut i64; // stack - 0x1b28 | x21
  let mut v137: i64; // stack - 0x1b20 | x8
  let mut v138: i64; // stack - 0x1b18 | x20
  let mut v139: *mut (); // q0 | stack - 0x1a88 | stack - 0x1b08 | x0
  let mut v140: u64; // d1 | stack - 0x1800 | stack - 0x1a80 | stack - 0x1b00 | x20
  let mut v141: i64; // q1 | stack - 0x1a78 | stack - 0x1af8
  let mut v142: u64; // d2 | stack - 0x1af0
  let mut v143: i64; // q2 | stack - 0x1ae8
  let mut v144: u64; // d3 | stack - 0x1ae0
  let mut v145: i64; // q3 | stack - 0x1ad8
  let mut v146: i64; // d0 | stack - 0x1a50 | stack - 0x1ad0
  let mut v147: i64; // q0 | stack - 0x1a48 | stack - 0x1ac8
  let mut v148: i64; // d1 | stack - 0x1a40 | stack - 0x1ac0
  let mut v149: *mut i64; // q1 | stack - 0x1a38 | stack - 0x1ab8
  let mut v150: [u8; 16]; // q2 | stack - 0x1ab0
  let mut v151: [u8; 16]; // q1 | q3 | stack - 0x1aa0
  let mut v152: [u8; 7]; // stack - 0x1a87 | stack - 0x1a8f
  let mut v153: u8; // stack - 0x1a88 | stack - 0x1a90
  let mut v154: [u8; 7]; // stack - 0x1a87 | stack - 0x1a8f
  let mut v155: u8; // stack - 0x1a80 | w9
  let mut v156: [u8; 7]; // stack - 0x1a7f
  let mut v157: u8; // stack - 0x1a78
  let mut v158: [u8; 7]; // stack - 0x1a77
  let mut v159: i32; // stack - 0x1a6f | w13
  let mut v160: u32; // stack - 0x1a6b
  let mut v161: [u8; 7]; // stack - 0x1a67
  let mut v162: u8; // stack - 0x1a60 | stack - 0x1c70 | w10 | w9
  let mut v163: i32; // stack - 0x1a5f | w13
  let mut v164: u32; // stack - 0x1a5b
  let mut v165: [u8; 7]; // stack - 0x1a57
  let mut v166: u8; // stack - 0x1a50
  let mut v167: i32; // stack - 0x1a4f | w13
  let mut v168: [u8; 3]; // stack - 0x1a4b
  let mut v169: i64; // d0 | q0 | stack - 0x1770 | stack - 0x1a48 | stack - 0x1ac8 | stack - 0x1c4c | stack - 0x2a0 | w10 | w11
  let mut v170: i64; // d1 | q0 | stack - 0x1768 | stack - 0x1a40 | stack - 0x1ac0 | stack - 0x1ca0 | stack - 0x298 | x8 | x9
  let mut v171: *mut i64; // d1 | q1 | stack - 0x1760 | stack - 0x1a38 | stack - 0x1ab8 | stack - 0x1c68 | x10 | x8
  let mut v172: u8; // stack - 0x1a30 | stack - 0x1c74 | w10 | w11 | w9
  let mut v173: [u8; 7]; // stack - 0x1a2f
  let mut v174: u8; // stack - 0x1a28
  let mut v175: [u8; 7]; // stack - 0x1a27
  let mut v176: u8; // stack - 0x1a20
  let mut v177: i32; // stack - 0x1a1f | w14
  let mut v178: [u8; 3]; // stack - 0x1a1b
  let mut v179: u64; // q1 | stack - 0x1a18 | stack - 0x1a98 | stack - 0x1c50 | w10 | w9 | x8 | x9
  let mut v180: u64; // stack - 0x1a00 | x22
  let mut v181: u64; // stack - 0x19f8 | x23
  let mut v182: [u8; 7]; // stack - 0x19ef
  let mut v183: u64; // q0 | stack - 0x1778 | stack - 0x19e8
  let mut v184: u64; // d1 | stack - 0x1770 | stack - 0x19e0
  let mut v185: u64; // q1 | stack - 0x1768 | stack - 0x19d8
  let mut v186: [u8; 16]; // q0 | stack - 0x1760 | stack - 0x19d0
  let mut v187: [u8; 16]; // q1 | stack - 0x1750 | stack - 0x19c0
  let mut v188: u64; // d0 | stack - 0x19b0
  let mut v189: u64; // q0 | stack - 0x1738 | stack - 0x19a8
  let mut v190: u64; // d1 | stack - 0x1730 | stack - 0x19a0
  let mut v191: u64; // q1 | stack - 0x1728 | stack - 0x1998
  let mut v192: u64; // d0 | stack - 0x1720 | stack - 0x1990
  let mut v193: u64; // q0 | stack - 0x1718 | stack - 0x1988
  let mut v194: u64; // d1 | stack - 0x1710 | stack - 0x1980
  let mut v195: u64; // q1 | stack - 0x1708 | stack - 0x1978
  let mut v196: u8; // stack - 0x1969 | stack - 0x2b1
  let mut v197: [u8; 7]; // stack - 0x1968 | stack - 0x2b0 | stack - 0x2b8
  let mut v198: u8; // stack - 0x1961 | stack - 0x2a9 | stack - 0x2b1
  let mut v199: [u8; 6]; // stack - 0x195f
  let mut v200: u8; // stack - 0x1959 | stack - 0x2a9
  let mut v201: u8; // stack - 0x1958
  let mut v202: [u8; 6]; // stack - 0x1957
  let mut v203: u8; // stack - 0x1778 | stack - 0x1951
  let mut v204: [u8; 6]; // stack - 0x194f
  let mut v205: u8; // stack - 0x1949
  let mut v206: u8; // stack - 0x1948
  let mut v207: u64; // q1 | stack - 0x1947
  let mut v208: [u8; 16]; // q0 | stack - 0x193f
  let mut v209: [u8; 16]; // q1 | stack - 0x192f
  let mut v210: u64; // d0 | stack - 0x191f
  let mut v211: u64; // q0 | stack - 0x1917
  let mut v212: u64; // d1 | stack - 0x190f
  let mut v213: u64; // q1 | stack - 0x1907
  let mut v214: u64; // d0 | stack - 0x18ff
  let mut v215: [u8; 7]; // stack - 0x18f7
  let mut v216: u8; // stack - 0x18f0
  let mut v217: [u8; 7]; // stack - 0x18ef
  let mut v218: u64; // q0 | stack - 0x18e8
  let mut v219: u64; // q1 | stack - 0x18a8
  let mut v220: u64; // d1 | stack - 0x1890 | stack - 0x2a0
  let mut v221: *mut i64; // q1 | stack - 0x1888 | stack - 0x298
  let mut v222: *mut i64; // d0 | stack - 0x1880 | stack - 0x290
  let mut v223: u64; // q0 | stack - 0x1878 | stack - 0x288
  let mut v224: u64; // d1 | stack - 0x1870 | stack - 0x280
  let mut v225: u64; // q1 | stack - 0x1868 | stack - 0x278
  let mut v226: u64; // d0 | stack - 0x1860 | stack - 0x270
  let mut v227: i64; // q0 | stack - 0x1858 | stack - 0x268
  let mut v228: i64; // d0 | stack - 0x1850 | stack - 0x260
  let mut v229: [u8; 7]; // stack - 0x1848 | stack - 0x258
  let mut v230: u8; // stack - 0x1841 | stack - 0x251
  let mut v231: [u8; 7]; // stack - 0x1840 | stack - 0x250
  let mut v232: u64; // q0 | stack - 0x1839
  let mut v233: *mut (); // q0 | stack - 0x1820 | stack - 0x1c08 | x8
  let mut v234: *mut i64; // stack - 0x1818 | stack - 0x1be0 | x10 | x9
  let mut v235: i64; // q0 | stack - 0x1808 | x22 | x25
  let mut v236: u64; // stack - 0x1800 | x20 | x8
  let mut v237: i64; // q0 | stack - 0x17f0
  let mut v238: [u8; 16]; // q1 | stack - 0x17e8
  let mut v239: [u8; 16]; // q0 | stack - 0x17d8
  let mut v240: i64; // d0 | stack - 0x17c8
  let mut v241: i64; // q0 | stack - 0x17c0
  let mut v242: i64; // d0 | stack - 0x17b8
  let mut v243: i64; // q0 | stack - 0x17b0
  let mut v244: i64; // d0 | stack - 0x17a8
  let mut v245: i64; // q0 | stack - 0x17a0
  let mut v246: i64; // stack - 0x1798 | x8
  let mut v247: u8; // stack - 0x1778 | stack - 0x1a50
  let mut v248: [u8; 7]; // stack - 0x1777
  let mut v249: u8; // stack - 0x1770
  let mut v250: [u8; 7]; // stack - 0x176f | stack - 0x1970 | stack - 0x2b8
  let mut v251: u8; // stack - 0x1768 | stack - 0x1969 | stack - 0x2b1
  let mut v252: [u8; 7]; // stack - 0x1767 | stack - 0x1968 | stack - 0x2b0
  let mut v253: u8; // stack - 0x1760 | stack - 0x1960 | stack - 0x1961 | stack - 0x2a9
  let mut v254: [u8; 7]; // stack - 0x175f | stack - 0x2a8
  let mut v255: u8; // stack - 0x1758 | stack - 0x1a30 | stack - 0x1c74 | stack - 0x2a1 | w10 | w11 | w9
  let mut v256: [u8; 7]; // stack - 0x1757 | stack - 0x1a2f
  let mut v257: u64; // d0 | stack - 0x1750 | stack - 0x280
  let mut v258: u8; // stack - 0x1748 | stack - 0x1a20
  let mut v259: [u8; 7]; // stack - 0x1747
  let mut v260: *mut i64; // d2 | q0 | stack - 0x1740 | stack - 0x298 | x8
  let mut v261: u8; // stack - 0x1738
  let mut v262: [u8; 7]; // stack - 0x1737
  let mut v263: u8; // stack - 0x1730
  let mut v264: [u8; 7]; // stack - 0x172f
  let mut v265: u8; // stack - 0x1728
  let mut v266: [u8; 7]; // stack - 0x1727
  let mut v267: u8; // stack - 0x1720
  let mut v268: [u8; 7]; // stack - 0x171f
  let mut v269: u8; // stack - 0x1718
  let mut v270: [u8; 7]; // stack - 0x1717
  let mut v271: u8; // stack - 0x1710
  let mut v272: [u8; 7]; // stack - 0x170f | stack - 0x258
  let mut v273: u8; // stack - 0x1708 | stack - 0x251
  let mut v274: [u8; 7]; // stack - 0x1707 | stack - 0x250
  let mut v275: u64; // q0 | stack - 0x1700
  let mut v276: u8; // stack - 0x16f8
  let mut v277: i64; // stack - 0x15f8 | x10
  let mut v278: u64; // stack - 0x1070
  let mut v279: u32; // stack - 0x2bc
  let mut v280: [u8; 7]; // stack - 0x1970 | stack - 0x2b8
  let mut v281: u8; // stack - 0x1969 | stack - 0x2b1
  let mut v282: [u8; 7]; // stack - 0x1968 | stack - 0x2b0
  let mut v283: u8; // stack - 0x1960 | stack - 0x1961 | stack - 0x2a9
  let mut v284: [u8; 7]; // stack - 0x2a8
  let mut v285: u8; // stack - 0x2a1
  let mut v286: u64; // q0 | q1 | q3 | stack - 0x1730 | stack - 0x288
  let mut v287: u64; // d0 | d1 | stack - 0x1728 | stack - 0x1737 | stack - 0x1750 | stack - 0x280
  let mut v288: u64; // d0 | d1 | stack - 0x1718 | stack - 0x1727 | stack - 0x1740 | stack - 0x1a18 | stack - 0x270 | x8 | x9
  let mut v289: i64; // q0 | q1 | stack - 0x171f | stack - 0x1738 | stack - 0x268
  let mut v290: i64; // d0 | stack - 0x1717 | stack - 0x1730 | stack - 0x260
  let mut v291: [u8; 7]; // stack - 0x258
  let mut v292: u8; // stack - 0x251
  let mut v293: [u8; 7]; // stack - 0x250
  let mut v294: u8; // stack - 0x249
  let mut v295: [u8; 7]; // stack - 0x248
  let mut v296: u8; // stack - 0x241
  let mut v297: u64; // d1 | ram 0x1096526a8 | stack - 0x110
  let mut v298: i64; // q1 | ram 0x1096526b0 | stack - 0x108 | stack - 0x1cc0 | x8
  let mut v299: i64; // d0 | d1 | stack - 0xf0 | x22
  let mut v300: [u8; 7]; // stack - 0xe8
  let mut v301: u8; // stack - 0x1951 | stack - 0xe1
  let mut v302: [u8; 7]; // stack - 0xe0
  let mut v303: [u8; 9]; // stack - 0xd9
  let mut v304: [u8; 16]; // q1 | stack - 0xd0
  let mut v305: i64; // d0 | stack - 0xc0
  let mut v306: i64; // q0 | stack - 0xb8
  let mut v307: i64; // d1 | stack - 0xb0
  let mut v308: i64; // q1 | stack - 0xa8
  let mut v309: i64; // d0 | stack - 0xa0
  let mut v310: i64; // q0 | stack - 0x98
  let mut v311: i64; // d1 | stack - 0x90
  let mut v312: i64; // q1 | stack - 0x88
  
  v278 = 0;
  if (*((a0 as i64 + 0x290b) as *mut u8) & 1 != 0 || (*((a0 as i64 + 0x290a) as *mut u8) & 1 != 0)) {
    return;
  }
  if a0[0x446] != 0 {
    /* kuna: unstructured goto to label_10260c030 */ panic!("kuna: unstructured goto to label_10260c030");
  }
  v120 = *a1 as *mut [u8; 16];
  a0[0x446] = -1;
  v7._0_8_ = a0[0x447] + 0x10;
  v18._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs8IpwkmZUuEM_11thread_view(v7);
  v100 = SUB168(v18._0_16_,8);
  v96 = SUB168(v18._0_16_,0);
  if v100 != core::ptr::null_mut__ {
    v53 = *v96;
    *v96 = v53 + 1;
    if v53 < 0 {
      (*(SoftwareBreakpoint(1,0x10260c0b0) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v1 = *v100 as *mut i64;
    if v1 == &mut v96[2] {
      *v100 = 3;
    }
    if v1 != &mut v96[2] {
      v7._0_8_ = v96 as u64;
      v53 = *v96;
      *v96 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2n_(v7);
      }
    }
  }
  a0[0x449] = v96[6];
  a0[0x446] = a0[0x446] + 1;
  v29 = v96;
  __RNvMNtCs8IpwkmZUuEM_11thread_view8presenceNtB4_10ThreadView19remote_participants(&mut v27,a0,&mut v96[2],v120);
  v124 = dat_109630608;
  v125 = dat_109630610;
  v126._0_16_ = dat_1096305f8;
  v198 = SUB161(dat_1096305f8,0xf);
  v197 = SUB167(dat_1096305f8,8);
  v196 = SUB161(dat_1096305f8,7);
  v28 = SUB167(dat_1096305f8,0);
  v200 = ((dat_109630608 as u64) >> 0x38) as u8;
  v199 = ((dat_109630608 as u64) >> 8) as [u8; 6];
  v35 = dat_109630608 as u8;
  v203 = ((dat_109630610 as u64) >> 0x38) as u8;
  v202 = ((dat_109630610 as u64) >> 8) as [u8; 6];
  v201 = dat_109630610 as u8;
  v93 = CONCAT44(v279,v27);
  v88 = CONCAT17(v281,v280) as *mut i64;
  v99 = CONCAT17(v283,v282) as *mut i64;
  v94 = CONCAT17(v285,v284) as *mut [u8; 16];
  v97 = v94 as i64 - v88 as i64;
  v100 = a0;
  v119 = a1;
  if v97 != 0 {
    /* kuna: unstructured goto to label_10260c03c */ panic!("kuna: unstructured goto to label_10260c03c");
  }
  loop {
    v7._8_8_ = v88 as u64;
    v7._0_8_ = v93;
    v248 = ((v94 as u64) >> 8) as [u8; 7];
    v247 = SUB81(v94,0);
    v47 = v99;
    __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCs8IpwkmZUuEM_11thread_view8presence17RemoteParticipantENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB21_8adapters3map8map_foldBX_NtCsa65VZgGohNJ_7user_id6UserIduNCNvMs_NtB11_13user_mentionsNtB11_10ThreadView15users_in_thread0NCIB2Z_B3y_TB3y_uEuNCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB5y_7HashSetB3y_INtNtB23_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB1Z_7collect6ExtendB3y_E6extendINtB31_3MapBI_B44_EE0NCINvNvB1V_8for_each4callB5h_NCINvXs1i_NtB5A_3mapINtB8Z_7HashMapB3y_uB6l_EIB7s_B5h_E6extendIB82_B81_B5p_EE0E0E0E0EB11_(v7,&mut v28);
    v12[7] = v196;
    v12._0_7_ = v28;
    v12._8_7_ = v197;
    v12[0xf] = v198;
    v13._1_6_ = v199;
    v13[0] = v35;
    v13[7] = v200;
    v13[8] = v201;
    v13._9_6_ = v202;
    v13[0xf] = v203;
    v53 = *v96;
    *v96 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2n_(&mut v29);
    }
    v47 = &mut v100[0x2f7];
    v1 = &mut v100[0x52];
    v7._8_8_ = &mut v100[0x52] as u64;
    v7._0_8_ = v12 as u64;
    __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeINtNtCshxvaOLs88l5_5alloc3vec3VecNtCsa65VZgGohNJ_7user_id6UserIdEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6retainNCNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB4E_10ThreadView19send_ready_mentions0EB4E_(&mut v100[0x307],v7);
    if v100[0x30a] == 0 {
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v120,*(&mut v119[1] as *mut u32),*((v119 as i64 + 0xc) as *mut u32));
// label_10260bfb8:
      if v12._8_8_ == 0 {
        return;
      }
      v53 = v12._8_8_ * 0x11 + 0x19;
      if v53 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._0_8_ + v12._8_8_ * -0x10 + -0x10,v53,0x10);
        return;
      }
      return;
    }
    v53 = v100[0x427];
    v93 = v100[0x426] + (*((v53 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0);
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread7root_id(v7,&mut v100[0x52]);
    (**((v53 + 0x18) as *mut *mut *const ()))(&mut v27,v93 + 0x10,v7,v120);
    if v27 & 1 != 0 {
      v23 = CONCAT17(v285,v284);
      v19 = CONCAT17(v283,v282);
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(v7,&mut v100[0x52]);
      if v7._0_8_ != -1 { // branch-flip
        if v7._0_8_ == 3 {
          (**((v7._8_8_ + 0x20) as *mut *mut *const ()))(CONCAT71(v250,v249),v47,CONCAT71(v248,v247));
        }
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v7,&mut v100[0x52]);
        __RNvMs2_Csd3o7nXBhynO_6threadNtB5_8ThreadId18subthread_selector(&mut v27,v7);
        v17._4_4_ = v279;
        v17._0_4_ = v27;
        v17._8_7_ = v280;
        v17[0xf] = v281;
        v127 = CONCAT17(v283,v282);
      }
      else {
        v17._0_8_ = 0xffffffffffffffff;
      }
      __RNvMs_NtCsd3o7nXBhynO_6thread21mention_notificationsNtB6_6Thread27mention_notification_states(&mut v30,&mut v100[0x52]);
      v43 = 0;
      v130 = 0x8 as *mut i64;
      v131 = 0;
      v134 = v100[0x307] as *mut i64;
      v53 = v100[0x308];
      v138 = v100[0x30a];
      v100[0x307] = v126._0_8_;
      v100[0x308] = v126._8_8_;
      v100[0x309] = v124 as i64;
      v100[0x30a] = v125;
      v101 = *v134;
      if v53 != 0 { // branch-flip
        v132 = v53 * 0x99 + 0xa1;
        v133 = &mut v134[v53 * -0x13 + -0x13];
        v48 = 8;
      }
      else {
        v48 = 0;
        v133 = v73;
        v132 = v79;
      }
      v135 = CONCAT17(-(0 <= v101),CONCAT16(-(b'\0' <= (((v101 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v101 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v101 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v101 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v101 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v101 as u64) >> 8) as u8)),-(b'\0' <= (v101 as u8))))))))) & 0x8080808080808080;
      v136 = &mut v134[1];
      v137 = v134 as i64 + v53 + 1;
      v53 = 0;
      v58 = v134;
      v57 = v136;
      v97 = v135;
      if v138 != 0 {
        v62 = (&mut v31 as u64 | 1) as *mut [u8; 16];
        v63 = (&mut v29 as u64 | 1) as *mut u64;
        v64 = (&mut v32 as u64 | 1) as *mut u64;
        v65 = (v7 as u64 | 1) as *mut u64;
        v101 = v138;
        loop {
          loop {
            while v97 == 0 {
              v82 = &mut v57[1];
              v53 = *v57;
              v58 = &mut v58[-0x98];
              v57 = v82;
              v97 = CONCAT17(-(0 <= v53),CONCAT16(-(b'\0' <= (((v53 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v53 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v53 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v53 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v53 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v53 as u64) >> 8) as u8)),-(b'\0' <= (v53 as u8))))))))) & 0x8080808080808080;
            }
            v66 = (v97 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v97 & 0x5555555555555555) << 1;
            v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
            v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
            v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
            v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
            v97 = v97 - 1 & v97;
            v55 = ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) as i32;
            v53 = v101 + -1;
            v50 = v58[-v55 as i64 * 0x13 + -0x13];
            v139 = v58[-v55 as i64 * 0x13 + -0x12] as *mut ();
            v140 = v58[-v55 as i64 * 0x13 + -0x11];
            v141 = v58[-v55 as i64 * 0x13 + -0x10];
            v142 = *(*(&mut v58[-v55 as i64 * 0x13 + -0xf] as *mut [u8; 16]) as *mut u64);
            v143 = v58[-v55 as i64 * 0x13 + -0xe];
            v144 = *(*(&mut v58[-v55 as i64 * 0x13 + -0xd] as *mut [u8; 16]) as *mut u64);
            v145 = v58[-v55 as i64 * 0x13 + -0xc];
            v146 = v58[-v55 as i64 * 0x13 + -0xb];
            v147 = v58[-v55 as i64 * 0x13 + -10];
            v148 = v58[-v55 as i64 * 0x13 + -9];
            v149 = v58[-v55 as i64 * 0x13 + -8] as *mut i64;
            v150._0_16_ = *(&mut v58[-v55 as i64 * 0x13 + -7] as *mut [u8; 16]);
            v151._0_16_ = *(&mut v58[-v55 as i64 * 0x13 + -5] as *mut [u8; 16]);
            v101 = v58[-v55 as i64 * 0x13 + -3];
            if v101 == -1 {
              /* kuna: unstructured goto to label_10260ba14 */ panic!("kuna: unstructured goto to label_10260ba14");
            }
            v92 = v58[-v55 as i64 * 0x13 + -2] as *mut [u8; 16];
            v91 = v58[-v55 as i64 * 0x13 + -1];
            v168 = ((v146 as u64) >> 0x28) as [u8; 3];
            v167 = ((v146 as u64) >> 8) as i32;
            v166 = v146 as u8;
            v173 = SUB167(v150._0_16_,1);
            v172 = SUB161(v150._0_16_,0);
            v175 = SUB167(v150._0_16_,9);
            v174 = SUB161(v150._0_16_,8);
            v178 = SUB163(v151._0_16_,5);
            v177 = SUB164(v151._0_16_,1);
            v176 = SUB161(v151._0_16_,0);
            v179 = v151._8_8_;
            v152 = (v50 >> 8) as [u8; 7];
            v31 = v50 as u8;
            v154 = ((v139 as u64) >> 8) as [u8; 7];
            v153 = v139 as u8;
            v156 = (v140 >> 8) as [u8; 7];
            v155 = v140 as u8;
            v158 = ((v141 as u64) >> 8) as [u8; 7];
            v157 = v141 as u8;
            v161 = ((v143 as u64) >> 8) as [u8; 7];
            v160 = SUB164(*(&mut v58[-v55 as i64 * 0x13 + -0xf] as *mut [u8; 16]),5);
            v159 = ((v142 as u64) >> 8) as i32;
            v42 = v142 as u8;
            v165 = ((v145 as u64) >> 8) as [u8; 7];
            v164 = SUB164(*(&mut v58[-v55 as i64 * 0x13 + -0xd] as *mut [u8; 16]),5);
            v163 = ((v144 as u64) >> 8) as i32;
            v162 = v144 as u8;
            v66 = v50 & 0xff;
            v74 = v66 - 2;
            if v31 <= 2 {
              v74 = 0;
            }
            v169 = v147;
            v170 = v148;
            v171 = v149;
            if v74 != 0 {
              break;
            }
            v134 = v58;
            v135 = v97;
            v136 = v57;
            v138 = v53;
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v7,&mut v100[0x52]);
            __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v33,v7,&mut v31);
            if v33[0] & 1 != 0 { // branch-flip
              v108 = v181;
              v60 = v180;
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread15buffer_snapshot(&mut v27,&mut v100[0x52]);
              __RNvNtCs5yj3heXl1W2_12delta_common8mentions26first_user_mention_offsets(&mut v28,&mut v27,v60,v108);
              v74 = CONCAT17(v200,CONCAT61(v199,v35));
              v67 = CONCAT17(v198,v197) as *mut u64;
              v53 = CONCAT17(v196,v28);
              v34._0_16_ = dat_109652698;
              v297 = dat_1096526a8;
              v298 = dat_1096526b0;
              if v74 != 0 {
                v95 = v67;
                loop {
                  v60 = *v95;
                  v108 = v95[1];
                  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(&mut v29,&mut v100[0x52],v95[2],0);
                  if v29 as u8 != 0xff {
                    v210 = v63[8];
                    v211 = v63[9];
                    v212 = v63[10];
                    v213 = v63[0xb];
                    v214 = v63[0xc];
                    v215 = v63[0xd] as [u8; 7];
                    v218 = *((v63 as i64 + 0x77) as *mut u64);
                    v217 = ((*((v63 as i64 + 0x6f) as *mut u64) as u64) >> 8) as [u8; 7];
                    v216 = *((v63 as i64 + 0x6f) as *mut u64) as u8;
                    v102 = *v63;
                    v106 = v63[1];
                    v107 = v63[2];
                    v207 = v63[3];
                    v201 = ((v102 as u64) >> 0x38) as u8;
                    v200 = ((v102 as u64) >> 0x30) as u8;
                    v199 = v102 as [u8; 6];
                    v46 = ((v106 as u64) >> 0x38) as u8;
                    v203 = ((v106 as u64) >> 0x30) as u8;
                    v202 = v106 as [u8; 6];
                    v206 = ((v107 as u64) >> 0x38) as u8;
                    v205 = ((v107 as u64) >> 0x30) as u8;
                    v204 = v107 as [u8; 6];
                    v208._0_16_ = *(&mut v63[4] as *mut [u8; 16]);
                    v209._0_16_ = *(&mut v63[6] as *mut [u8; 16]);
                    v196 = ((v60 as u64) >> 0x38) as u8;
                    v28 = v60 as [u8; 7];
                    v198 = ((v108 as u64) >> 0x38) as u8;
                    v197 = v108 as [u8; 7];
                    v35 = v29 as u8;
                    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsa65VZgGohNJ_7user_id6UserIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v29,v34,v60,v108,&mut v35);
                  }
                  v95 = &mut v95[4];
                  if !(v95 != &mut v67[v74 * 4]) {
                    break;
                  }
                }
              }
              if v53 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v53 << 5,0x10);
              }
              v121 = v298;
              v122 = v34._0_8_;
              v123 = v34._8_8_;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(&mut v36);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v37);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7);
            }
            else {
              v123 = 0;
              v121 = 0;
              v122 = 0x106fed2e0;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7);
            }
// label_10260ab04:
            if v91 != 0 {
              v94 = v92;
              loop {
                v74 = *(*v94 as *mut i64);
                v93 = *(&mut (*v94)[8] as *mut u64);
                v53 = v31 as u64 - 2;
                if v31 <= 2 {
                  v53 = 0;
                }
                if v53 != 0 { // branch-flip
                  if v53 != 1 { // branch-flip
                    (**(CONCAT71(v154,v153) as *mut *mut *const ()))(&mut v27,&mut v42,CONCAT71(v156,v155),CONCAT71(v158,v157));
                    v197 = (CONCAT44(v279,v27) >> 8) as [u8; 7];
                    v196 = v27 as u8;
                    v199 = (CONCAT17(v281,v280) >> 0x10) as [u8; 6];
                    v35 = ((v280 as [u8; 7]) >> 8) as u8;
                    v198 = v280 as u8;
                    v202 = (CONCAT17(v283,v282) >> 0x10) as [u8; 6];
                    v201 = ((v282 as [u8; 7]) >> 8) as u8;
                    v200 = v282 as u8;
                    v204 = (CONCAT17(v285,v284) >> 0x10) as [u8; 6];
                    v46 = ((v284 as [u8; 7]) >> 8) as u8;
                    v203 = v284 as u8;
                    v61 = 4;
                  }
                  else {
                    v196 = ((*(*v62 as *mut u64) as u64) >> 0x38) as u8;
                    v28 = *(*v62 as *mut u64) as [u8; 7];
                    v198 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 0x38) as u8;
                    v197 = *(&mut (*v62)[8] as *mut u64) as [u8; 7];
                    v61 = 3;
                  }
                }
                else {
                  v60 = *(v62[1] as *mut u64);
                  v196 = ((*(*v62 as *mut u64) as u64) >> 0x38) as u8;
                  v28 = *(*v62 as *mut u64) as [u8; 7];
                  v198 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 0x38) as u8;
                  v197 = *(&mut (*v62)[8] as *mut u64) as [u8; 7];
                  v200 = ((v60 as u64) >> 0x38) as u8;
                  v199 = ((v60 as u64) >> 8) as [u8; 6];
                  v35 = v60 as u8;
                  v202 = ((*(&mut v62[1][8] as *mut u64) as u64) >> 8) as [u8; 6];
                  v201 = *(&mut v62[1][8] as *mut u64) as u8;
                  v60 = *(&mut v62[1][0xf] as *mut u64);
                  v204 = ((v60 as u64) >> 0x10) as [u8; 6];
                  v46 = ((v60 as u64) >> 8) as u8;
                  v203 = v60 as u8;
                  v286 = CONCAT71(v173,v172);
                  v40 = v170 as *mut i64;
                  v39._0_8_ = v169 as [u8; 8];
                  v41 = v171;
                  v287 = CONCAT71(v175,v174);
                  v36 = CONCAT35(v178,CONCAT41(v177,v176));
                  v288 = v179;
                  v279 = ((v161 as [u8; 7]) >> 0x18) as u32;
                  v27 = CONCAT71(v161,v160._3_1_) as u32;
                  v281 = ((v164 as u32) >> 0x10) as u8;
                  v280 = CONCAT35(v164 as [u8; 3],CONCAT41(v163,v162)) as [u8; 7];
                  v283 = ((v165 as [u8; 7]) >> 0x30) as u8;
                  v282 = CONCAT71(v165,v164._3_1_) as [u8; 7];
                  v285 = ((v168 as [u8; 3]) >> 0x10) as u8;
                  v284 = CONCAT35(v168,CONCAT41(v167,v166)) as [u8; 7];
                  v61 = v31;
                }
                *v65 = CONCAT17(v196,v28);
                v65[1] = CONCAT17(v198,v197);
                v65[2] = CONCAT17(v200,CONCAT61(v199,v35));
                v65[3] = CONCAT17(v203,CONCAT61(v202,v201));
                v259 = SUB167(v39._0_16_,1);
                v258 = SUB161(v39._0_16_,0);
                v260 = v40;
                v262 = ((v41 as u64) >> 8) as [u8; 7];
                v261 = SUB81(v41,0);
                v264 = (v286 >> 8) as [u8; 7];
                v263 = v286 as u8;
                v266 = (v287 >> 8) as [u8; 7];
                v265 = v287 as u8;
                v268 = (v36 >> 8) as [u8; 7];
                v267 = v36 as u8;
                v18._8_7_ = v280;
                v18._0_8_ = CONCAT44(v279,v27);
                v18[0xf] = v281;
                v21._8_7_ = v284;
                v21._0_8_ = CONCAT17(v283,v282);
                v21[0xf] = v285;
                v254 = SUB167(v18._0_16_,9);
                v253 = v280 as u8;
                v252 = (CONCAT44(v279,v27) >> 8) as [u8; 7];
                v251 = v27 as u8;
                v7[0] = v61;
                *((v65 as i64 + 0x1f) as *mut u64) = CONCAT62(v204,CONCAT11(v46,v203));
                v270 = (v288 >> 8) as [u8; 7];
                v269 = v288 as u8;
                v257 = SUB168(v21._0_16_,8);
                v256 = (CONCAT17(v283,v282) >> 8) as [u8; 7];
                v255 = v282 as u8;
                v274 = (v93 >> 8) as [u8; 7];
                v273 = v93 as u8;
                v272 = ((v74 as u64) >> 8) as [u8; 7];
                v271 = v74 as u8;
                if v129 != 0 {
                  v126._0_8_ = v94 as u64;
                  v66 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdEECs8IpwkmZUuEM_11thread_view(&mut v43,v7);
                  v69 = v128;
                  v78 = v30;
                  v53 = 0;
                  v61 = (v66 >> 0x39) as u8;
                  v80 = CONCAT71(v274,v273);
                  v87 = CONCAT71(v272,v271);
                  v66 &= v128;
                  v60 = *((v30 + v66) as *mut u64);
                  v97 = CONCAT17(-(((v60 as u64) >> 0x38) as u8 == v61),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == v61),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == v61),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == v61),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == v61),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == v61),CONCAT11(-(((v60 as u64) >> 8) as u8 == v61),-(v60 as u8 == v61)))))))) & 0x8080808080808080;
                  loop {
                    if v97 == 0 {
                      if NEON_umaxv(CONCAT17(-(((v60 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v60 as u64) >> 8) as u8 == 0xff),-(v60 as u8 == 0xff)))))))),1) & 1 == 0 {
                        v53 += 8;
                        v66 = v66 + v53 & v69;
                        v60 = *((v78 + v66) as *mut u64);
                        v97 = CONCAT17(-(((v60 as u64) >> 0x38) as u8 == v61),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == v61),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == v61),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == v61),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == v61),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == v61),CONCAT11(-(((v60 as u64) >> 8) as u8 == v61),-(v60 as u8 == v61)))))))) & 0x8080808080808080;
                        continue;
                      }
                      v84 = 1;
                      if v7[0] <= 2 || v7[0] & 6 == 2 {
                        /* kuna: unstructured goto to label_10260b048 */ panic!("kuna: unstructured goto to label_10260b048");
                      }
                      /* kuna: unstructured goto to label_10260b144 */ panic!("kuna: unstructured goto to label_10260b144");
                    }
                    v75 = (v97 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v97 >> 7 & 0xff00ff00ff00ff) << 8;
                    v75 = (v75 & 0xffff0000ffff0000) >> 0x10 | (v75 & 0xffff0000ffff) << 0x10;
                    v98 = v78 + (v66 + ((LZCOUNT(v75 >> 0x20 | v75 << 0x20) as u64) >> 3) & v69) * -0x120;
                    if (__RNvXs4_NtCsd3o7nXBhynO_6thread21mention_notificationsNtB5_24MentionNotificationScopeNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v7,v98 + -0x120) != 0 && (v80 == *((v98 + -0x98) as *mut i64) && v87 == *((v98 + -0xa0) as *mut i64))) {
                      v84 = 1;
                      v52 = *((v98 + -0x90) as *mut u64) <= 1;
                      if !CARRY8(!(*((v98 + -0x88) as *mut i64) + !v52 as u64),v52 as u64) {
                        if !(v7[0] <= 2 || v7[0] & 6 == 2) {
                          /* kuna: unstructured goto to label_10260b144 */ panic!("kuna: unstructured goto to label_10260b144");
                        }
                        /* kuna: unstructured goto to label_10260b048 */ panic!("kuna: unstructured goto to label_10260b048");
                      }
                      v53 = *((v98 + -0x70) as *mut i64);
                      if v53 == 1 {
                        v97 = *((v98 + -0x60) as *mut u64);
                        v58 = *((v98 + -0x68) as *mut i64) as *mut i64;
                        if *((v98 + -0x58) as *mut u64) <= 0xc {
                          v97 = *((v98 + -0x58) as *mut u64);
                          v58 = (v98 + -0x68) as *mut i64;
                        }
                        v283 = 0;
                        v282 = 0;
                        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAhjc_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendhE6extendINtNtNtBV_8adapters6cloned6ClonedINtNtNtBX_5slice4iter4IterhEEECs8IpwkmZUuEM_11thread_view(&mut v27,v58,v58 as i64 + v97);
                        v26 = v280;
                        v108 = CONCAT17(v283,v282);
                        v200 = v283;
                        v199 = ((v282 as [u8; 7]) >> 8) as [u8; 6];
                        v35 = v282 as u8;
                        v60 = CONCAT17(v281,v280);
                        v196 = ((v279 as u32) >> 0x18) as u8;
                        v28 = CONCAT44(v279,v27) as [u8; 7];
                        v198 = v281;
                        v197 = v280;
                        v280 = (CONCAT44(v279,v27) >> 8) as [u8; 7];
                        v279._3_1_ = v27 as u8;
                        v282 = ((v60 as u64) >> 8) as [u8; 7];
                        v281 = v26 as u8;
                        v284 = ((v108 as u64) >> 8) as [u8; 7];
                        v222 = v41;
                        v223 = v286;
                        v220 = v39._0_8_;
                        v221 = v40;
                        v231 = v293;
                        v232 = CONCAT71(v295,v294);
                        v228 = v290;
                        v230 = v292;
                        v229 = v291;
                        v226 = v288;
                        v227 = v289;
                        v224 = v287;
                        v225 = v36;
                        v22[7] = v35;
                        v22._0_7_ = v282;
                        v22._8_7_ = v284;
                        v22[0xf] = v285;
                        v44 = CONCAT44(v279,v27);
                        v219 = CONCAT17(v281,v280);
                        v283 = v35;
                      }
                      v84 = v53 as u32 ^ 1;
                      if !(3 <= v7[0] && v7[0] & 6 != 2) {
                        /* kuna: unstructured goto to label_10260b048 */ panic!("kuna: unstructured goto to label_10260b048");
                      }
                      /* kuna: unstructured goto to label_10260b144 */ panic!("kuna: unstructured goto to label_10260b144");
                    }
                    v97 = v97 - 1 & v97;
                  }
                }
                v84 = 1;
                if 3 <= v61 && v61 & 6 != 2 { // branch-flip
// label_10260b144:
                  (**((v7._8_8_ + 0x20) as *mut *mut *const ()))(CONCAT71(v250,v249),v47,CONCAT71(v248,v247));
                }
                else {
// label_10260b048:
                }
                if v17._0_8_ != -1 { // branch-flip
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v27,v17);
                  v58 = CONCAT44(v279,v27) as *mut i64;
                  v28 = v280;
                  v196 = v281;
                  v197 = v282;
                  v198 = v283;
                }
                else {
                  v58 = 0xffffffffffffffff as *mut i64;
                }
                if v84 != 0 { // branch-flip
                  if v121 != 0 {
                    v53 = 0;
                    v97 = (v93 ^ (((v74 * 0x517cc1b727220a95) as u64) >> 0x3b | v74 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                    v61 = (v97 >> 0x39) as u8;
                    loop {
                      v97 &= v123;
                      v60 = *((v122 + v97) as *mut u64);
                      v109 = ((v60 as u64) >> 8) as u8;
                      v110 = ((v60 as u64) >> 0x10) as u8;
                      v111 = ((v60 as u64) >> 0x18) as u8;
                      v112 = ((v60 as u64) >> 0x20) as u8;
                      v113 = ((v60 as u64) >> 0x28) as u8;
                      v114 = ((v60 as u64) >> 0x30) as u8;
                      v115 = ((v60 as u64) >> 0x38) as u8;
                      v66 = CONCAT17(-(v115 == v61),CONCAT16(-(v114 == v61),CONCAT15(-(v113 == v61),CONCAT14(-(v112 == v61),CONCAT13(-(v111 == v61),CONCAT12(-(v110 == v61),CONCAT11(-(v109 == v61),-(v60 as u8 == v61)))))))) & 0x8080808080808080;
                      while v66 != 0 {
                        v69 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
                        v69 = (v69 & 0xffff0000ffff0000) >> 0x10 | (v69 & 0xffff0000ffff) << 0x10;
                        v87 = v122 + (v97 + ((LZCOUNT(v69 >> 0x20 | v69 << 0x20) as u64) >> 3) & v123) * -0x90;
                        if v93 == *((v87 + -0x88) as *mut u64) && v74 == *((v87 + -0x90) as *mut i64) {
                          v88 = (*((v87 + -0x80) as *mut u8) as u64) as *mut i64;
                          v67 = (v87 + -0x7f) as *mut u64;
                          /* kuna: unstructured goto to label_10260b1c4 */ panic!("kuna: unstructured goto to label_10260b1c4");
                        }
                        v66 = v66 - 1 & v66;
                      }
                      if NEON_umaxv(CONCAT17(-(v115 == 0xff),CONCAT16(-(v114 == 0xff),CONCAT15(-(v113 == 0xff),CONCAT14(-(v112 == 0xff),CONCAT13(-(v111 == 0xff),CONCAT12(-(v110 == 0xff),CONCAT11(-(v109 == 0xff),-(v60 as u8 == 0xff)))))))),1) & 1 != 0 {
                        break;
                      }
                      v53 += 8;
                      v97 += v53;
                    }
                  }
                  v88 = 0xfe as *mut i64;
                }
                else {
                  v88 = 0xff as *mut i64;
                  v67 = &mut v44;
// label_10260b1c4:
                  v39._0_16_ = *(&mut v67[4] as *mut [u8; 16]);
                  v41 = v67[6] as *mut i64;
                  v286 = v67[7];
                  v283 = ((v67[2] as u64) >> 0x38) as u8;
                  v282 = v67[2] as [u8; 7];
                  v285 = ((v67[3] as u64) >> 0x38) as u8;
                  v284 = v67[3] as [u8; 7];
                  v279 = ((*v67 as u64) >> 0x20) as u32;
                  v27 = *v67 as u32;
                  v281 = ((v67[1] as u64) >> 0x38) as u8;
                  v280 = v67[1] as [u8; 7];
                  v287 = v67[8];
                  v36 = v67[9];
                  v288 = v67[10];
                  v289 = v67[0xb];
                  v18._0_16_ = *(&mut v67[0xc] as *mut [u8; 16]);
                  v293 = ((*((v67 as i64 + 0x6f) as *mut u64) as u64) >> 8) as [u8; 7];
                  v295 = ((*((v67 as i64 + 0x77) as *mut u64) as u64) >> 8) as [u8; 7];
                  v294 = *((v67 as i64 + 0x77) as *mut u64) as u8;
                  v292 = SUB161(v18._0_16_,0xf);
                  v291 = SUB167(v18._0_16_,8);
                  v290 = SUB168(v18._0_16_,0);
                }
                v7[0xf] = v196;
                v7._8_7_ = v28;
                v47 = CONCAT17(v198,v197) as *mut i64;
                v263 = (v287 >> 0x38) as u8;
                v262 = v287 as [u8; 7];
                v265 = (v36 >> 0x38) as u8;
                v264 = v36 as [u8; 7];
                v267 = (v288 >> 0x38) as u8;
                v266 = v288 as [u8; 7];
                v269 = ((v289 as u64) >> 0x38) as u8;
                v268 = v289 as [u8; 7];
                v271 = ((v290 as u64) >> 0x38) as u8;
                v270 = v290 as [u8; 7];
                v272 = v291;
                v275 = CONCAT71(v295,v294);
                v274 = v293;
                v273 = v292;
                v249 = ((v279 as u32) >> 0x18) as u8;
                v248 = CONCAT44(v279,v27) as [u8; 7];
                v251 = v281;
                v250 = v280;
                v253 = v283;
                v252 = v282;
                v255 = v285;
                v254 = v284;
                v24._8_8_ = v286;
                v24._0_8_ = v41 as u64;
                v258 = SUB161(v39._0_16_,0xf);
                v257 = SUB168(v39._0_16_,7);
                v256 = SUB167(v39._0_16_,0);
                v7._0_8_ = v58 as u64;
                v247 = SUB81(v88,0);
                v261 = (v286 >> 0x38) as u8;
                v260 = SUB168(v24._0_16_,7);
                v259 = SUB87(v41,0);
                v276 = 0xff;
                __RNvMs1_NtCs5yj3heXl1W2_12delta_common10share_linkNtB5_12JoinFragment6encode(&mut v45,v7);
                if (v58 != 0xffffffffffffffff as *mut i64 && (v58 != core::ptr::null_mut__)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v58,1);
                }
                if (v88 as i32 == 0xff && (0xd <= CONCAT71(v254,v253))) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v250,v249),CONCAT71(v254,v253),1);
                }
                v70 = v234;
                v59 = v233;
                v97 = v45;
                v112 = v172;
                v82 = v171;
                v53 = v170;
                v111 = v162;
                v110 = v42;
                v109 = v155;
                v26 = v152;
                v61 = v31;
                v57 = v130;
                a0 = (v31 as u64) as *mut i64;
                if v131 != 0 {
                  v58 = core::ptr::null_mut__;
                  v80 = v131 * 0xb0;
                  v87 = 0;
                  if 3 <= v31 {
                    v87 = a0 as i64 + -2;
                  }
                  v69 = CONCAT71(v158,v157);
                  v6 = CONCAT71(v156,v155) as *mut ();
                  v124 = v234;
                  v98 = CONCAT17(v155,v154);
                  v78 = CONCAT17(v153,v152);
                  v75 = CONCAT71(0,v155);
                  v126._0_8_ = v75;
                  v113 = v42 & 1;
                  v118 = CONCAT17(v162,v161);
                  v117 = CONCAT44(v160,v159);
                  v66 = v153 as u64;
                  v116 = CONCAT17(v42,v158);
                  v54 = CONCAT17(v157,v156);
                  v55 = v169 as i32;
                  v84 = v160 >> 0x18;
                  v9 = CONCAT17(v166,v165);
                  v8 = CONCAT44(v164,v163);
                  v103 = v179 as u8;
                  v11 = CONCAT17(v176,v175);
                  v10 = CONCAT17(v174,v173);
                  loop {
                    v114 = *((v57 as i64 + v58 as i64 + 0x18) as *mut u8);
                    v76 = v114 as u64 - 2;
                    if v114 <= 2 {
                      v76 = 0;
                    }
                    if v76 == v87 {
                      if v87 != 0 { // branch-flip
                        v76 = v57 as i64 + v58 as i64;
                        if v87 != 1 { // branch-flip
                          if (*((v76 + 0x30) as *mut u64) == v69 && (v56 = *((v76 + 0x28) as *mut *mut ()), memcmp(v56,v6,v69) == 0)) {
// label_10260b470:
                            if (v97 != 0xffffffffffffffff && (*((v57 as i64 + v58 as i64) as *mut u64) != 0xffffffffffffffff)) {
                              if (*((v57 as i64 + v58 as i64 + 0x10) as *mut *mut i64) == v70 && (v56 = *((v57 as i64 + v58 as i64 + 8) as *mut *mut ()), memcmp(v56,v59,v70 as u64) == 0)) {
// label_10260b8b0:
                                v53 = v57 as i64 + v58 as i64;
                                v87 = *((v53 + 0xa8) as *mut i64);
                                if v87 == *((v53 + 0x98) as *mut i64) {
                                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsa65VZgGohNJ_7user_id6UserIdE8grow_oneCs5yj3heXl1W2_12delta_common((v53 + 0x98) as *mut i64);
                                  v97 = v45;
                                }
                                v58 = (*((v53 + 0xa0) as *mut i64) + v87 * 0x10) as *mut i64;
                                *v58 = v74;
                                v58[1] = v93;
                                *((v53 + 0xa8) as *mut i64) = v87 + 1;
                                if 1 <= (v97 as i64) {
                                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v97,1);
                                }
                                /* kuna: unstructured goto to label_10260b89c */ panic!("kuna: unstructured goto to label_10260b89c");
                              }
                            }
                            else if *((v57 as i64 + v58 as i64) as *mut u64) & v97 == 0xffffffffffffffff {
                              /* kuna: unstructured goto to label_10260b8b0 */ panic!("kuna: unstructured goto to label_10260b8b0");
                            }
                          }
                        }
                        else if *((v76 + 0x21) as *mut i64) == v98 && *((v76 + 0x19) as *mut i64) == v78 {
                          /* kuna: unstructured goto to label_10260b470 */ panic!("kuna: unstructured goto to label_10260b470");
                        }
                      }
                      else if v114 == v61 {
                        v114 = *((v57 as i64 + v58 as i64 + 0x28) as *mut u8);
                        if (v75 == 2) != (v114 != 2) {
                          if v114 != 2 { // branch-flip
                            if (*((v57 as i64 + v58 as i64 + 0x20) as *mut u64) == v66 | v98 << 8 && (v114 == v109)) {
                              v76 = v57 as i64 + v58 as i64;
                              if v109 & 1 != 0 { // branch-flip
                                if *((v76 + 0x31) as *mut i64) == v116 && *((v76 + 0x29) as *mut i64) == v54 {
// label_10260b600:
                                  if ((*((v57 as i64 + v58 as i64 + 0x60) as *mut i32) == v55 && (*((v57 as i64 + v58 as i64 + 0x40) as *mut u64) == v84 as u64 | v118 << 8)) && (v76 = v57 as i64 + v58 as i64, *((v76 + 0x48) as *mut u8) == v111)) {
                                    if v111 & 1 == 0 {
                                      v77 = *((v76 + 0x49) as *mut i64);
                                      v81 = CONCAT44(v164,v163);
                                      v85 = *((v76 + 0x51) as *mut i64);
                                      v86 = CONCAT17(v166,v165);
                                      v4 = *((v76 + 0x59) as *mut i32);
                                      v3 = v167;
                                      /* kuna: unstructured goto to label_10260b5a8 */ panic!("kuna: unstructured goto to label_10260b5a8");
                                    }
                                    v52 = *((v76 + 0x49) as *mut i64) == v8 && *((v76 + 0x51) as *mut i64) == v9;
                                    /* kuna: unstructured goto to label_10260b500 */ panic!("kuna: unstructured goto to label_10260b500");
                                  }
                                }
                              }
                              else if (*((v76 + 0x29) as *mut i64) == CONCAT17(v157,v156) && *((v76 + 0x31) as *mut i64) == CONCAT17(v42,v158)) && *((v76 + 0x39) as *mut i32) == v159 {
                                /* kuna: unstructured goto to label_10260b600 */ panic!("kuna: unstructured goto to label_10260b600");
                              }
                            }
                          }
                          else {
                            v114 = *((v57 as i64 + v58 as i64 + 0x38) as *mut u8);
                            if (v110 == 2) == (v114 == 2) {
                              if v114 != 2 { // branch-flip
                                if (*((v57 as i64 + v58 as i64 + 0x30) as *mut u64) != v69 || (v114 != v113)) {
                                  /* kuna: unstructured goto to label_10260b384 */ panic!("kuna: unstructured goto to label_10260b384");
                                }
                                v76 = v57 as i64 + v58 as i64;
                                if v110 & 1 != 0 {
                                  /* kuna: unstructured goto to label_10260b4e0 */ panic!("kuna: unstructured goto to label_10260b4e0");
                                }
                                v77 = *((v76 + 0x39) as *mut i64);
                                v81 = CONCAT44(v160,v159);
                                v85 = *((v76 + 0x41) as *mut i64);
                                v86 = CONCAT17(v162,v161);
                                v4 = *((v76 + 0x49) as *mut i32);
                                v3 = v163;
// label_10260b5a8:
                                v52 = (v77 == v81 && v85 == v86) && v4 == v3;
                              }
                              else {
// label_10260b4e0:
                                v52 = *((v57 as i64 + v58 as i64 + 0x39) as *mut i64) == v117 && *((v57 as i64 + v58 as i64 + 0x41) as *mut i64) == v118;
                              }
// label_10260b500:
                              v25 = v52;
                              if (v61 != 2 || (v25 = 0, !v52)) {
                                v25 = (v25 ^ 1) as bool;
                                if v61 == 2 {
                                  v25 = 1;
                                }
                                if !v25 {
                                  /* kuna: unstructured goto to label_10260b470 */ panic!("kuna: unstructured goto to label_10260b470");
                                }
                              }
                              else {
                                v76 = v57 as i64 + v58 as i64;
                                if (*((v76 + 0x90) as *mut u8) == v103 && ((*((v76 + 0x70) as *mut *mut i64) == v82 && (v81 = v57 as i64 + v58 as i64, *((v81 + 0x78) as *mut u8) == v112)))) {
                                  if v112 & 1 != 0 { // branch-flip
                                    if *((v81 + 0x81) as *mut i64) == v11 && *((v81 + 0x79) as *mut i64) == v10 {
// label_10260b6b4:
                                      if (*((v76 + 0x68) as *mut i64) == v53 && (*((v57 as i64 + v58 as i64 + 0x19) as *mut u8) as u32 == v26 as u32 & 0xff)) {
                                        /* kuna: unstructured goto to label_10260b470 */ panic!("kuna: unstructured goto to label_10260b470");
                                      }
                                    }
                                  }
                                  else if (*((v81 + 0x79) as *mut i64) == CONCAT17(v174,v173) && *((v81 + 0x81) as *mut i64) == CONCAT17(v176,v175)) && *((v81 + 0x89) as *mut i32) == v177 {
                                    /* kuna: unstructured goto to label_10260b6b4 */ panic!("kuna: unstructured goto to label_10260b6b4");
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    }
// label_10260b384:
                    v58 = &mut v58[0x16];
                    v88 = v57;
                    if !(v80 - v58 as i64 != 0) {
                      break;
                    }
                  }
                }
                v99 = v7 as *mut i64;
                v53 = a0 as i64 + -2;
                if v61 <= 2 {
                  v53 = 0;
                }
                if v53 != 2 { // branch-flip
                  if v53 != 1 { // branch-flip
                    v60 = *(v62[1] as *mut u64);
                    v196 = ((*(*v62 as *mut u64) as u64) >> 0x38) as u8;
                    v28 = *(*v62 as *mut u64) as [u8; 7];
                    v198 = ((*(&mut (*v62)[8] as *mut u64) as u64) >> 0x38) as u8;
                    v197 = *(&mut (*v62)[8] as *mut u64) as [u8; 7];
                    v200 = ((v60 as u64) >> 0x38) as u8;
                    v199 = ((v60 as u64) >> 8) as [u8; 6];
                    v35 = v60 as u8;
                    v202 = ((*(&mut v62[1][8] as *mut u64) as u64) >> 8) as [u8; 6];
                    v201 = *(&mut v62[1][8] as *mut u64) as u8;
                    v60 = *(&mut v62[1][0xf] as *mut u64);
                    v204 = ((v60 as u64) >> 0x10) as [u8; 6];
                    v46 = ((v60 as u64) >> 8) as u8;
                    v203 = v60 as u8;
                    v250 = ((v169 as u64) >> 8) as [u8; 7];
                    v249 = v169 as u8;
                    v252 = ((v170 as u64) >> 8) as [u8; 7];
                    v251 = v170 as u8;
                    v254 = ((v171 as u64) >> 8) as [u8; 7];
                    v253 = v171 as u8;
                    v256 = v173;
                    v255 = v172;
                    v257 = CONCAT71(v175,v174);
                    v259 = (CONCAT35(v178,CONCAT41(v177,v176)) >> 8) as [u8; 7];
                    v258 = v176;
                    v260 = v179 as *mut i64;
                    v7._1_7_ = v161;
                    v7[0] = v160._3_1_;
                    v7[8] = v162;
                    v7._9_4_ = v163;
                    v7._13_3_ = v164 as [u8; 3];
                    v47 = CONCAT71(v165,v164._3_1_) as *mut i64;
                    v248 = (CONCAT35(v168,CONCAT41(v167,v166)) >> 8) as [u8; 7];
                    v247 = v166;
                  }
                  else {
                    v18._0_16_ = *v62;
                    v198 = SUB161(v18._0_16_,0xf);
                    v197 = SUB167(v18._0_16_,8);
                    v196 = SUB161(v18._0_16_,7);
                    v28 = SUB167(v18._0_16_,0);
                    a0 = 0x3 as *mut i64;
                  }
                }
                else {
                  (**(CONCAT71(v154,v153) as *mut *mut *const ()))(v7,&mut v42,CONCAT71(v156,v155),CONCAT71(v158,v157));
                  v199 = SUB166(v7._0_16_,10);
                  v35 = SUB161(v7._0_16_,9);
                  v198 = SUB161(v7._0_16_,8);
                  v197 = SUB167(v7._0_16_,1);
                  v196 = SUB161(v7._0_16_,0);
                  v202 = ((v47 as u64) >> 0x10) as [u8; 6];
                  v201 = ((v47 as u64) >> 8) as u8;
                  v200 = SUB81(v47,0);
                  v204 = ((v248 as [u8; 7]) >> 8) as [u8; 6];
                  v46 = v248 as u8;
                  v203 = v247;
                  a0 = 0x4 as *mut i64;
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,0x10) as *mut i64;
                if v57 == core::ptr::null_mut__ {
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x10);
                  /* kuna: unstructured goto to label_10260c018 */ panic!("kuna: unstructured goto to label_10260c018");
                }
                v53 = v131;
                *v57 = v74;
                v57[1] = v93;
                v29 = CONCAT17(v196,v28) as *mut i64;
                v38 = CONCAT17(v198,v197);
                v299 = CONCAT17(v200,CONCAT61(v199,v35));
                v300 = CONCAT61(v202,v201);
                v302 = (CONCAT62(v204,CONCAT11(v46,v203)) >> 8) as [u8; 7];
                v301 = v203;
                v39._1_7_ = v250;
                v39[0] = v249;
                v40._1_7_ = v252;
                v40._0_1_ = v251;
                v41 = CONCAT71(v254,v253) as *mut i64;
                v286 = CONCAT71(v256,v255);
                v36 = CONCAT71(v259,v258);
                v287 = v257;
                v288 = v260 as u64;
                v15[8] = v247;
                v15._0_8_ = v47 as u64;
                v15._9_7_ = v248;
                v281 = SUB161(v7._0_16_,0xf);
                v280 = SUB167(v7._0_16_,8);
                v279 = SUB164(v7._0_16_,4);
                v27 = SUB164(v7._0_16_,0);
                v285 = ((v248 as [u8; 7]) >> 0x30) as u8;
                v284 = SUB167(v15._0_16_,8);
                v283 = ((v47 as u64) >> 0x38) as u8;
                v282 = SUB87(v47,0);
                if v131 == v43 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_6string6StringEINtNtB7_3vec3VecNtCsa65VZgGohNJ_7user_id6UserIdEEE8grow_oneCs8IpwkmZUuEM_11thread_view(&mut v43);
                }
                v68 = &mut v130[v53 * 0x16] as *mut u64;
                *v68 = v45;
                v68[1] = v233 as u64;
                v68[2] = v234 as u64;
                *(&mut v68[3] as *mut u8) = a0 as u8;
                *((v68 as i64 + 0x19) as *mut *mut i64) = v29;
                *((v68 as i64 + 0x21) as *mut i64) = v38;
                *((v68 as i64 + 0x29) as *mut i64) = v299;
                *((v68 as i64 + 0x31) as *mut u64) = CONCAT17(v301,v300);
                v68[7] = CONCAT71(v302,v301);
                v68[10] = CONCAT17(v283,v282);
                v68[0xb] = CONCAT17(v285,v284);
                v68[0x12] = v288;
                v68[0x10] = v287;
                v68[0x11] = v36;
                v68[0xe] = v41 as u64;
                v68[0xf] = v286;
                v68[0xc] = v39._0_8_ as u64;
                v68[0xd] = v40 as u64;
                v68[8] = CONCAT44(v279,v27);
                v68[9] = CONCAT17(v281,v280);
                v68[0x13] = 1;
                v68[0x14] = v57 as u64;
                v68[0x15] = 1;
                v131 = v53 + 1;
// label_10260b89c:
                v94 = &mut v94[1];
                if !(v94 != &mut v92[v91]) {
                  break;
                }
              }
            }
// label_10260b994:
            if v101 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v101 << 4,0x10);
            }
            if (v123 != 0 && (v53 = v123 * 0x91 + 0x99, v53 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122 + v123 * -0x90 + -0x90,v53,0x10);
            }
            if (3 <= v31 && (v31 & 6 != 2)) {
              (**((CONCAT71(v154,v153) + 0x20) as *mut *mut *const ()))(CONCAT35(v160 as [u8; 3],CONCAT41(v159,v42)),CONCAT71(v156,v155),CONCAT71(v158,v157));
            }
            v53 = 0;
            v58 = v134;
            v57 = v136;
            v97 = v135;
            v101 = v138;
            if v138 == 0 {
              /* kuna: unstructured goto to label_10260ba14 */ panic!("kuna: unstructured goto to label_10260ba14");
            }
          }
          if v74 == 1 {
            v134 = v58;
            v135 = v97;
            v136 = v57;
            v138 = v53;
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread11comment_set(&mut v28,&mut v100[0x52]);
            __RNvXs3_NtCsjU9zNRQX3kr_7editor611comment_setINtNtCs3D23YHuNlAj_7deltadb6client7ReplicaINtCs4f27QHmVCtk_11comment_set10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorEENtB5_20CommentSetReplicaExt8snapshot(v7,&mut v28);
            v84 = 0;
            v53 = CONCAT17(v153,v152);
            v74 = CONCAT17(v155,v154);
            v2 = ((v53 as u64) >> 0x20) as u32 ^ (((v152 as i32 * 0x27220a95) as u32) >> 0x1b | v152 as i32 * -0x1bbead60);
            v2 = v154 as u32 ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60);
            v87 = *((v277 + 0x10) as *mut i64);
            v80 = v277;
            while v87 == 0 {
              v5 = 1 << (((((v74 as u64) >> 0x20) as u32 ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60)) * 0x27220a95 >> ((v84 & 0x1f) as u64) & 0x1f) as u64);
              if *((v80 + 0x120) as *mut u32) & v5 == 0 {
                /* kuna: unstructured goto to label_10260ac34 */ panic!("kuna: unstructured goto to label_10260ac34");
              }
              v5 = *((v80 + 0x120) as *mut u32) & v5 - 1;
              v103 = POPCOUNT((v5 >> 8) as u8);
              v104 = POPCOUNT((v5 >> 0x10) as u8);
              v105 = POPCOUNT((v5 >> 0x18) as u8);
              v80 = *((v80 + CONCAT41(CONCAT13(v105,CONCAT12(v104,CONCAT11(v103,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v103 + v104 + v105) as u64 * 8 + 0x20) as *mut i64);
              v84 += 5;
              v87 = *((v80 + 0x10) as *mut i64);
            }
            if v87 != 1 { // branch-flip
              v58 = (*((v80 + 0x20) as *mut i64) + 0x4a8) as *mut i64;
              v87 = *((v80 + 0x28) as *mut i64) * 0x4c0;
              loop {
                if v87 == 0 {
                  /* kuna: unstructured goto to label_10260ac34 */ panic!("kuna: unstructured goto to label_10260ac34");
                }
                v80 = *v58;
                v57 = &mut v58[1];
                v87 -= 0x4c0;
                v58 = &mut v58[0x98];
                if !(*v57 != v74 || v80 != v53) {
                  break;
                }
              }
            }
            else {
              v97 = *((v80 + 0x1318) as *mut u64);
              if 5 <= v97 { // branch-flip
                v87 = *((v80 + 0x18) as *mut i64);
                v97 = *((v80 + 0x20) as *mut u64);
              }
              else {
                v87 = v80 + 0x18;
              }
              v58 = (v87 + 0x4a8) as *mut i64;
              v87 = v97 * 0x4c0;
              loop {
                if v87 == 0 {
                  /* kuna: unstructured goto to label_10260ac34 */ panic!("kuna: unstructured goto to label_10260ac34");
                }
                v80 = *v58;
                v57 = &mut v58[1];
                v87 -= 0x4c0;
                v58 = &mut v58[0x98];
                if !(*v57 != v74 || v80 != v53) {
                  break;
                }
              }
            }
            if 3 <= *(&mut v58[-0xed] as *mut u8) { // branch-flip
// label_10260ac34:
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread18comment_deliveries(&mut v27,&mut v100[0x52]);
              __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaINtNtB6_3map3MapNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtB8_13buffer_anchor12BufferAnchorEE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionB1I_ENCNCNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB3j_10ThreadView19send_ready_mentionss3_00EB3j_(&mut v32,&mut v27,&mut v31 as u64 | 1);
              v53 = *(v39._0_8_ as *mut i64);
              *(v39._0_8_ as *mut i64) = v53 + -1;
              LORelease();
              if v53 != 1 { // branch-flip
                v53 = *v40;
                *v40 = v53 + -1;
                if v53 + -1 == 0 {
                  /* kuna: unstructured goto to label_10260ac9c */ panic!("kuna: unstructured goto to label_10260ac9c");
                }
// label_10260acd8:
                v53 = *v41;
                *v41 = v53 + -1;
                LORelease();
              }
              else {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(v39);
                v53 = *v40;
                *v40 = v53 + -1;
                if v53 + -1 != 0 {
                  /* kuna: unstructured goto to label_10260acd8 */ panic!("kuna: unstructured goto to label_10260acd8");
                }
// label_10260ac9c:
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v40);
                v53 = *v41;
                *v41 = v53 + -1;
                LORelease();
              }
              if v53 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v41);
              }
              v103 = v32;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECs8IpwkmZUuEM_11thread_view(v7);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb6client7ReplicaINtCs4f27QHmVCtk_11comment_set10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorEEECs8IpwkmZUuEM_11thread_view(&mut v28);
              if v103 == 0xff {
                v123 = 0;
                v121 = 0;
                v122 = 0x106fed2e0;
                /* kuna: unstructured goto to label_10260ab04 */ panic!("kuna: unstructured goto to label_10260ab04");
              }
            }
            else {
              v305 = v58[-0xe5];
              v306 = v58[-0xe4];
              v307 = v58[-0xe3];
              v308 = v58[-0xe2];
              v309 = v58[-0xe1];
              v310 = v58[-0xe0];
              v311 = v58[-0xdf];
              v312 = v58[-0xde];
              v29 = v58[-0xed] as *mut i64;
              v38 = v58[-0xec];
              v299 = v58[-0xeb];
              v301 = ((v58[-0xea] as u64) >> 0x38) as u8;
              v300 = v58[-0xea] as [u8; 7];
              v304._0_16_ = *(&mut v58[-0xe7] as *mut [u8; 16]);
              v303 = SUB169(*(&mut v58[-0xe9] as *mut [u8; 16]),7);
              v302 = SUB167(*(&mut v58[-0xe9] as *mut [u8; 16]),0);
              v103 = v29 as u8;
              if v29 as u8 == 0xff {
                /* kuna: unstructured goto to label_10260ac34 */ panic!("kuna: unstructured goto to label_10260ac34");
              }
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread15buffer_snapshot(&mut v27,&mut v100[0x52]);
              v55 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v38,&mut v27);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(&mut v36);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v37);
              if v55 == 0 {
                /* kuna: unstructured goto to label_10260ac34 */ panic!("kuna: unstructured goto to label_10260ac34");
              }
              v60 = v63[9];
              v108 = v63[10];
              v102 = v63[0xb];
              v64[8] = v63[8];
              v64[9] = v60;
              v64[10] = v108;
              v64[0xb] = v102;
              v60 = v63[0xd];
              v64[0xc] = v63[0xc];
              v64[0xd] = v60;
              v60 = *((v63 as i64 + 0x77) as *mut u64);
              *((v64 as i64 + 0x6f) as *mut u64) = *((v63 as i64 + 0x6f) as *mut u64);
              *((v64 as i64 + 0x77) as *mut u64) = v60;
              v60 = v63[1];
              v108 = v63[2];
              v102 = v63[3];
              *v64 = *v63;
              v64[1] = v60;
              v64[2] = v108;
              v64[3] = v102;
              v18._0_16_ = *(&mut v63[6] as *mut [u8; 16]);
              *(&mut v64[4] as *mut [u8; 16]) = *(&mut v63[4] as *mut [u8; 16]);
              *(&mut v64[6] as *mut [u8; 16]) = v18._0_16_;
              v32 = v103;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECs8IpwkmZUuEM_11thread_view(v7);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb6client7ReplicaINtCs4f27QHmVCtk_11comment_set10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorEEECs8IpwkmZUuEM_11thread_view(&mut v28);
            }
            v198 = SUB161(dat_109652698,0xf);
            v197 = SUB167(dat_109652698,8);
            v196 = SUB161(dat_109652698,7);
            v28 = SUB167(dat_109652698,0);
            v203 = ((dat_1096526b0 as u64) >> 0x38) as u8;
            v202 = ((dat_1096526b0 as u64) >> 8) as [u8; 6];
            v201 = dat_1096526b0 as u8;
            v200 = ((dat_1096526a8 as u64) >> 0x38) as u8;
            v199 = ((dat_1096526a8 as u64) >> 8) as [u8; 6];
            v35 = dat_1096526a8 as u8;
            if v91 != 0 {
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCsa65VZgGohNJ_7user_id6UserIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1l_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs8IpwkmZUuEM_11thread_view(&mut v28,v91,&mut v46,1);
              v89 = v92;
              v53 = v91;
              loop {
                v90 = &mut v89[1];
                v7._0_16_ = *v89;
                v260 = v188 as *mut i64;
                v262 = ((v189 as u64) >> 8) as [u8; 7];
                v261 = v189 as u8;
                v264 = ((v190 as u64) >> 8) as [u8; 7];
                v263 = v190 as u8;
                v266 = ((v191 as u64) >> 8) as [u8; 7];
                v265 = v191 as u8;
                v268 = ((v192 as u64) >> 8) as [u8; 7];
                v267 = v192 as u8;
                v270 = ((v193 as u64) >> 8) as [u8; 7];
                v269 = v193 as u8;
                v272 = ((v194 as u64) >> 8) as [u8; 7];
                v271 = v194 as u8;
                v274 = ((v195 as u64) >> 8) as [u8; 7];
                v273 = v195 as u8;
                v47 = CONCAT71(v182,v32) as *mut i64;
                v248 = ((v183 as u64) >> 8) as [u8; 7];
                v247 = v183 as u8;
                v250 = ((v184 as u64) >> 8) as [u8; 7];
                v249 = v184 as u8;
                v252 = ((v185 as u64) >> 8) as [u8; 7];
                v251 = v185 as u8;
                v256 = SUB167(v186._0_16_,9);
                v255 = SUB161(v186._0_16_,8);
                v254 = SUB167(v186._0_16_,1);
                v253 = SUB161(v186._0_16_,0);
                v259 = SUB167(v187._0_16_,9);
                v258 = SUB161(v187._0_16_,8);
                v257 = SUB168(v187._0_16_,0);
                __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsa65VZgGohNJ_7user_id6UserIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v27,&mut v28,*(*v89 as *mut u64),*(&mut (*v89)[8] as *mut u64),&mut v47);
                v53 -= 1;
                v89 = v90;
                if !(v53 != 0) {
                  break;
                }
              }
              v122 = CONCAT17(v196,v28);
              v123 = CONCAT17(v198,v197);
              v121 = CONCAT17(v203,CONCAT61(v202,v201));
              /* kuna: unstructured goto to label_10260ab04 */ panic!("kuna: unstructured goto to label_10260ab04");
            }
            v123 = 0;
            v122 = 0x107e52740;
            /* kuna: unstructured goto to label_10260b994 */ panic!("kuna: unstructured goto to label_10260b994");
          }
          if v101 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v101 << 4,0x10);
            v66 = v31 as u64;
          }
          if (3 <= (v66 as u32) && (v66 as u32 & 6 != 2)) {
            (**((CONCAT71(v154,v153) + 0x20) as *mut *mut *const ()))(CONCAT35(v160 as [u8; 3],CONCAT41(v159,v42)),CONCAT71(v156,v155),CONCAT71(v158,v157));
          }
          v101 = v53;
          if !(v53 != 0) {
            break;
          }
        }
      }
// label_10260ba14:
      v134 = v58;
      v135 = v97;
      v136 = v57;
      v138 = v53;
      __RNvXsC_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_11RawIntoIterTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeINtNtCshxvaOLs88l5_5alloc3vec3VecNtCsa65VZgGohNJ_7user_id6UserIdEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v48);
      v57 = &mut v130[v131 * 0x16];
      v152 = ((v130 as u64) >> 8) as [u8; 7];
      v31 = v130 as u8;
      v156 = ((v43 as u64) >> 8) as [u8; 7];
      v155 = v43 as u8;
      v158 = ((v57 as u64) >> 8) as [u8; 7];
      v157 = SUB81(v57,0);
      v153 = v31;
      v154 = v152;
      if v131 != 0 {
        v53 = v119[1];
        v88 = v119[2] as *mut i64;
        v58 = v130;
        loop {
          v124 = &mut v58[0x16];
          v154 = ((v124 as u64) >> 8) as [u8; 7];
          v153 = v124 as u8;
          v101 = *v58;
          v74 = v58[1];
          v91 = v58[2];
          v287 = v58[0xb];
          v36 = v58[0xc];
          v288 = v58[0xd];
          v289 = v58[0xe];
          v290 = v58[0xf];
          v80 = v58[0x10];
          v78 = v58[0x11];
          v98 = v58[0x12];
          v292 = ((v80 as u64) >> 0x38) as u8;
          v291 = v80 as [u8; 7];
          v294 = ((v78 as u64) >> 0x38) as u8;
          v293 = v78 as [u8; 7];
          v296 = ((v98 as u64) >> 0x38) as u8;
          v295 = v98 as [u8; 7];
          v87 = *(*(&mut v58[3] as *mut [u8; 16]) as *mut i64);
          v82 = v58[5] as *mut i64;
          v54 = v58[6];
          v279 = ((v87 as u64) >> 0x20) as u32;
          v27 = v87 as u32;
          v281 = ((v58[4] as u64) >> 0x38) as u8;
          v280 = v58[4] as [u8; 7];
          v283 = ((v82 as u64) >> 0x38) as u8;
          v282 = SUB87(v82,0);
          v285 = (v54 >> 0x38) as u8;
          v284 = v54 as [u8; 7];
          v39._0_16_ = *(&mut v58[7] as *mut [u8; 16]);
          v41 = v58[9] as *mut i64;
          v286 = v58[10];
          v93 = v58[0x13];
          if v93 == 0xffffffffffffffff {
            break;
          }
          v259 = (v36 >> 8) as [u8; 7];
          v258 = v36 as u8;
          v262 = ((v289 as u64) >> 8) as [u8; 7];
          v261 = v289 as u8;
          v264 = ((v290 as u64) >> 8) as [u8; 7];
          v263 = v290 as u8;
          v266 = ((v80 as u64) >> 8) as [u8; 7];
          v265 = v80 as u8;
          v268 = ((v78 as u64) >> 8) as [u8; 7];
          v267 = v78 as u8;
          v270 = ((v98 as u64) >> 8) as [u8; 7];
          v269 = v98 as u8;
          v248 = (v54 >> 8) as [u8; 7];
          v247 = v54 as u8;
          v252 = SUB167(v39._0_16_,9);
          v251 = SUB161(v39._0_16_,8);
          v250 = SUB167(v39._0_16_,1);
          v249 = SUB161(v39._0_16_,0);
          v256 = (v286 >> 8) as [u8; 7];
          v255 = v286 as u8;
          v254 = ((v41 as u64) >> 8) as [u8; 7];
          v253 = v41 as u8;
          v87 = v58[0x14];
          v80 = v58[0x15];
          v7._0_16_ = *(&mut v58[3] as *mut [u8; 16]);
          v47 = v82;
          v257 = v287;
          v260 = v288 as *mut i64;
          v18._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v120[2][8],*(&mut v100[0x42a] as *mut u32),*((v100 as i64 + 0x2154) as *mut u32));
          v99 = v124;
          if (SUB168(v18._0_16_,0) == 0 || ((**((SUB168(v18._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v28), CONCAT17(v198,v197) != -0x5163a711ec642c27 || CONCAT17(v196,v28) != -0x58713a7d42ee8aab)) {
            /* kuna: unstructured goto to label_10260c07c */ panic!("kuna: unstructured goto to label_10260c07c");
          }
          v58 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache12current_user(SUB168(v18._0_16_,0)) as *mut i64;
          if v58 != core::ptr::null_mut__ { // branch-flip
            v196 = ((v58 as u64) >> 0x38) as u8;
            v28 = SUB87(v58,0);
            v78 = v58[2];
            v98 = v58[3];
            v54 = *v58;
            *v58 = v54 + -1;
            LORelease();
            if v54 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsd3o7nXBhynO_6thread4user4UserE9drop_slowBK_(&mut v28);
            }
            v301 = ((v98 as u64) >> 0x38) as u8;
            v300 = v98 as [u8; 7];
            v29 = 0x1 as *mut i64;
            v299 = v78;
          }
          else {
            v29 = core::ptr::null_mut__;
          }
          v38 = 0;
          v80 = v87 + v80 * 0x10;
          v196 = ((v87 as u64) >> 0x38) as u8;
          v28 = v87 as [u8; 7];
          v198 = ((v80 as u64) >> 0x38) as u8;
          v197 = v80 as [u8; 7];
          v200 = ((v1 as u64) >> 0x38) as u8;
          v199 = ((v1 as u64) >> 8) as [u8; 6];
          v35 = v1 as u8;
          v203 = ((v7 as u64) >> 0x38) as u8;
          v202 = ((v7 as u64) >> 8) as [u8; 6];
          v201 = SUB81(v7,0);
          v205 = ((&mut v29 as u64) >> 0x38) as u8;
          v204 = ((&mut v29 as u64) >> 8) as [u8; 6];
          v46 = 0;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtCsa65VZgGohNJ_7user_id6UserIdNtCsghpBqRFaYSg_4uuid4UuidEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2C_5slice4iter4IterB12_ENCNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB4a_10ThreadView19send_ready_mentionss8_0EE9from_iterB4a_(&mut v49,&mut v28);
          v97 = v236;
          v80 = v235;
          if v236 != 0 { // branch-flip
            v99 = (v236 << 4) as *mut i64;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v99,0x10) as *mut i64;
            if a0 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10260c0a0 */ panic!("kuna: unstructured goto to label_10260c0a0");
            }
            v126._0_8_ = v93;
            if 4 <= v97 { // branch-flip
              v69 = v97 & 0xfffffffffffffffc;
              v58 = (v80 + 0x40) as *mut i64;
              v82 = &mut a0[4];
              v66 = v97 & 0xfffffffffffffffc;
              loop {
                v54 = v58[-4];
                v116 = v58[-3];
                v117 = *v58;
                v118 = v58[1];
                v78 = v58[4];
                v98 = v58[5];
                *(&mut v82[-4] as *mut [u8; 16]) = *(&mut v58[-8] as *mut [u8; 16]);
                v82[-2] = v54;
                v82[-1] = v116;
                *v82 = v117;
                v82[1] = v118;
                v82[2] = v78;
                v82[3] = v98;
                v58 = &mut v58[0x10];
                v82 = &mut v82[8];
                v66 -= 4;
                if !(v66 != 0) {
                  break;
                }
              }
              if v97 != v69 {
                /* kuna: unstructured goto to label_10260bcb4 */ panic!("kuna: unstructured goto to label_10260bcb4");
              }
            }
            else {
              v69 = 0;
// label_10260bcb4:
              v78 = v97 - v69;
              v58 = (v80 + v69 * 0x20) as *mut i64;
              v82 = &mut a0[v69 * 2];
              loop {
                v70 = &mut v58[4];
                v98 = v58[1];
                v83 = &mut v82[2];
                *v82 = *v58;
                v82[1] = v98;
                v78 -= 1;
                v58 = v70;
                v82 = v83;
                if !(v78 != 0) {
                  break;
                }
              }
            }
            v98 = v100[0x420];
            v78 = v100[0x421];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v99,0x10) as *mut ();
            if v59 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10260c0a0 */ panic!("kuna: unstructured goto to label_10260c0a0");
            }
            v54 = *((v78 + 0x10) as *mut i64);
            v50 = v97;
            v139 = v59;
            memcpy(v59,a0,v99 as u64);
            v140 = v97;
            v196 = ((v101 as u64) >> 0x38) as u8;
            v28 = v101 as [u8; 7];
            v198 = ((v74 as u64) >> 0x38) as u8;
            v197 = v74 as [u8; 7];
            v200 = ((v91 as u64) >> 0x38) as u8;
            v199 = ((v91 as u64) >> 8) as [u8; 6];
            v35 = v91 as u8;
            v18._0_16_ = (**((v78 + 0x78) as *mut *mut *const ()))(v98 + (v54 - 1 & 0xfffffffffffffff0) + 0x10,v19,v23,&mut v50,&mut v28,0,v120);
            if SUB168(v18._0_16_,0) == 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,v99,0x10);
              if v49 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v49 << 5,0x10);
              }
              if v93 != 0 {
                v101 = v93 << 4;
                v60 = 0x10;
                v74 = v87;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v101,v60); // crossjump-dupe
              }
              /* kuna: unstructured goto to label_10260bf28 */ panic!("kuna: unstructured goto to label_10260bf28");
            }
            v66 = v97;
            if v100[0x2fe] != 0 {
              v66 = (v97 & 1) + (v97 >> 1);
            }
            if (v100[0x2fd] as u64) < v66 {
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCsghpBqRFaYSg_4uuid4UuiduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs8IpwkmZUuEM_11thread_view(&mut v100[0x2fb],v66,&mut v100[0x2ff],1);
            }
            v62 = (v80 + 0x10) as *mut [u8; 16];
            loop {
              v92 = &mut v62[2];
              v21._0_16_ = *v62;
              v198 = SUB161(v21._0_16_,0xf);
              v197 = SUB167(v21._0_16_,8);
              v196 = SUB161(v21._0_16_,7);
              v28 = SUB167(v21._0_16_,0);
              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsghpBqRFaYSg_4uuid4UuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v100[0x2fb],&mut v28);
              v97 -= 1;
              v62 = v92;
              if !(v97 != 0) {
                break;
              }
            }
            if (v88 != 0xffffffffffffffff as *mut i64 && (v101 = v88[1], v88[1] = v101 + 1, v101 < 0)) {
              (*(SoftwareBreakpoint(1,0x10260c0b0) as *mut *const ()))();
              return;
            }
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v51,v120,0x109636fe0);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a0,8) as *mut i64;
            v94 = v120;
            v96 = v100;
            if v58 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10260c024 */ panic!("kuna: unstructured goto to label_10260c024");
            }
            *v58 = v49;
            v58[1] = v235;
            v101 = v119[4];
            v58[7] = v119[3];
            v58[8] = v101;
            v58[0xf] = v240;
            v58[0x10] = v241;
            v58[0x11] = v242;
            v58[0x12] = v243;
            v58[0x13] = v244;
            v58[0x14] = v245;
            v58[9] = v51;
            v58[10] = v237;
            v58[2] = v236;
            v58[3] = SUB168(v18._0_16_,0);
            v58[4] = SUB168(v18._0_16_,8);
            v58[5] = v53;
            v58[6] = v88 as i64;
            v58[0x15] = v246;
            *(&mut v58[0xb] as *mut [u8; 16]) = v238._0_16_;
            *(&mut v58[0xd] as *mut [u8; 16]) = v239._0_16_;
            *(&mut v58[0x33] as *mut u8) = 0;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
            if v63 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10260c018 */ panic!("kuna: unstructured goto to label_10260c018");
            }
            *v63 = v58 as u64;
            v63[1] = 0x109630098;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8IpwkmZUuEM_11thread_view(&mut v28,&mut v120[0x29][8],v63,0x10962fff8,0x109636fe0);
            __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8IpwkmZUuEM_11thread_view(&mut v28);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,v99,0x10);
            if v93 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v93 << 4,0x10);
            }
          }
          else {
            if v49 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v235,v49 << 5,0x10);
            }
            if v93 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v93 << 4,0x10);
            }
            if ((v101 - 1) as u64) <= 0xfffffffffffffffd {
              v60 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v101,v60);
            }
// label_10260bf28:
          }
          if 3 <= v7[0] {
            if v7[0] & 6 != 2 {
              (**((v7._8_8_ + 0x20) as *mut *mut *const ()))(CONCAT71(v250,v249),v47,CONCAT71(v248,v247));
            }
          }
          v58 = v124;
          if v124 == v57 {
            break;
          }
        }
      }
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB9_6string6StringEINtB7_3VecNtCsa65VZgGohNJ_7user_id6UserIdEEENtNtNtB2e_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v31);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v120,*(&mut v119[1] as *mut u32),*((v119 as i64 + 0xc) as *mut u32));
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTTNtNtCsd3o7nXBhynO_6thread21mention_notifications24MentionNotificationScopeNtCsa65VZgGohNJ_7user_id6UserIdENtBS_24MentionNotificationStateEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v30);
      if (v17._0_8_ != -1 && (v17._0_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._8_8_,v17._0_8_,1);
      }
      /* kuna: unstructured goto to label_10260bfb8 */ panic!("kuna: unstructured goto to label_10260bfb8");
    }
    if (*(&mut v100[0x30f] as *mut u8) & 1 != 0 || (v53 = v100[0x420], v101 = *((v100[0x421] + 0x10) as *mut i64), v72 = *((v100[0x421] + 0x38) as *mut *mut *const ()), (*v72)(v53 + (v101 - 1 & 0xfffffffffffffff0) + 0x10,v120) == 0)) {
      /* kuna: unstructured goto to label_10260bfb8 */ panic!("kuna: unstructured goto to label_10260bfb8");
    }
    *(&mut v100[0x30f] as *mut u8) = 1;
    v18._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel7oneshot7channelINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEECs8IpwkmZUuEM_11thread_view();
    v94 = SUB168(v18._0_16_,8);
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread7root_id(&mut v27,v1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
    if v63 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_10260c070:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
// label_10260c07c:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32929,0x1f,0x10962ffc0);
// label_10260c0a0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0x10,v99);
      (*(SoftwareBreakpoint(1,0x10260c0b0) as *mut *const ()))();
      return;
    }
    *v63 = 1;
    v63[1] = 1;
    v63[2] = 0;
    v63[3] = SUB168(v18._0_16_,0);
    v7._12_4_ = v279;
    v7._8_4_ = v27;
    v47 = CONCAT17(v281,v280) as *mut i64;
    v20._8_7_ = v284;
    v20._0_8_ = CONCAT17(v283,v282);
    v20[0xf] = v285;
    v250 = SUB167(v20._0_16_,9);
    v249 = v284 as u8;
    v248 = (CONCAT17(v283,v282) >> 8) as [u8; 7];
    v247 = v282 as u8;
    v254 = SUB167(v39._0_16_,9);
    v253 = SUB161(v39._0_16_,8);
    v252 = SUB167(v39._0_16_,1);
    v251 = SUB161(v39._0_16_,0);
    v256 = ((v63 as u64) >> 8) as [u8; 7];
    v255 = v63 as u8;
    v7._0_8_ = 0x11;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(v119,v7);
    v53 = v119[1];
    v88 = v119[2] as *mut i64;
    if (v88 != 0xffffffffffffffff as *mut i64 && (v101 = v88[1], v88[1] = v101 + 1, v101 < 0)) {
      (*(SoftwareBreakpoint(1,0x10260c0b0) as *mut *const ()))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v7,v120,0x109636fc8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut i64;
    if v58 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10260c070 */ panic!("kuna: unstructured goto to label_10260c070");
    }
    v58[1] = v53;
    v53 = v119[4];
    v58[3] = v119[3];
    v58[4] = v53;
    v16._1_7_ = v250;
    v16[0] = v249;
    v16[8] = v251;
    v16._9_7_ = v252;
    v58[0xb] = CONCAT71(v254,v253);
    v58[0xc] = CONCAT71(v256,v255);
    v58[0xd] = v257;
    v58[0xe] = CONCAT71(v259,v258);
    v58[0xf] = v260 as i64;
    v58[0x10] = CONCAT71(v262,v261);
    v14[8] = v247;
    v14._0_8_ = v47 as u64;
    v14._9_7_ = v248;
    *(&mut v58[5] as *mut [u8; 16]) = v7._0_16_;
    *(&mut v58[7] as *mut [u8; 16]) = v14._0_16_;
    *v58 = v94 as i64;
    v58[2] = v88 as i64;
    v58[0x11] = CONCAT71(v264,v263);
    *(&mut v58[9] as *mut [u8; 16]) = v16._0_16_;
    *(&mut v58[0x26] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    a0 = v100;
    if v63 != core::ptr::null_mut__ {
      *v63 = v58 as u64;
      v63[1] = 0x109630078;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8IpwkmZUuEM_11thread_view(&mut v27,&mut v120[0x29][8],v63,0x10962fff8,0x109636fc8);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8IpwkmZUuEM_11thread_view(&mut v27);
      /* kuna: unstructured goto to label_10260bfb8 */ panic!("kuna: unstructured goto to label_10260bfb8");
    }
// label_10260c018:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
    v96 = v58;
// label_10260c024:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1a0);
// label_10260c030:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109636fb0);
    v97 = v71;
// label_10260c03c:
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCsa65VZgGohNJ_7user_id6UserIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs5yj3heXl1W2_12delta_common(&mut v28,(v97 >> 3) * -0x3333333333333333,&mut v46,1);
    v100 = a0;
  }
}