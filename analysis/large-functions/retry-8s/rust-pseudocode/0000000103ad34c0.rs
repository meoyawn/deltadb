// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103ad34c0; symbol: __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter3new(mut a0: *mut (), mut a1: [u8; 16], mut a2: [u8; 16], mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut [u8; 16], mut a6: *mut [u8; 16], mut a7: *mut *mut [u8; 16], mut a8: *mut [u8; 16], mut a9: *mut *mut [u8; 16], mut a10: *mut [u8; 16], mut a11: u64, mut a12: u64, mut a13: u64, mut a14: u64, mut a15: u64, mut a16: *mut u64) // ternary
{
  let mut v1: u32; // stack - 0x5b38 | w9
  let mut v2: u32; // stack - 0x5b40 | w8
  let mut v3: u8; // w8
  let mut v4: u8; // stack - 0x5bcc | w8
  let mut v5: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q2 | q3 | ram 0x109763ea0 | ram 0x109763ea8 | stack - 0x5b18 | stack - 0x5b20
  let mut v6: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q3 | ram 0x109763ea0 | ram 0x109763ea8 | stack - 0x5b18 | stack - 0x5b20
  let mut v7: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q3 | ram 0x109763ea0 | ram 0x109763ea8 | stack - 0x5b18 | stack - 0x5b20
  let mut v8: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q3 | ram 0x109763ea0 | ram 0x109763ea8 | stack - 0x5b18 | stack - 0x5b20
  let mut v9: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q2 | q3 | ram 0x109763ea0 | ram 0x109763ea8 | stack - 0x5b18 | stack - 0x5b20
  let mut v10: [u8; 16]; // q0 | q1 | ram 0x106fe7120 | stack - 0x3d60 | stack - 0x5b50 | x1:x0
  let mut v11: [u8; 16]; // q1 | stack - 0x3d48
  let mut v12: [u8; 16]; // q0 | stack - 0x5ae0
  let mut v13: [u8; 16]; // q0 | q2 | x1:x0
  let mut v14: [u8; 16]; // q0
  let mut v15: [u8; 16]; // q0 | q1 | q10 | q2
  let mut v16: [u8; 16]; // q2
  let mut v17: [u8; 16]; // q1 | stack - 0x14f0 | stack - 0x14f8
  let mut v18: [u8; 16]; // q1 | stack - 0x14f0 | stack - 0x14f8
  let mut v19: u64; // stack + 0x10 | stack - 0x5c80 | x8
  let mut v20: u64; // stack + 0x18 | stack - 0x5c70 | x8 | x9
  let mut v21: u64; // stack + 0x20 | stack - 0x5c68 | x8
  let mut v22: *mut [u8; 16]; // stack - 0x1518 | x27
  let mut v23: u64; // d1 | stack - 0xf8
  let mut v24: u64; // d0 | stack - 0x5af0
  let mut v25: [u8; 2632]; // stack - 0x5ac8
  let mut v26: u64; // d0 | stack - 0x4620
  let mut v27: u64; // d0 | stack - 0x45f8
  let mut v28: u64; // stack - 0x13f8 | stack - 0x3d60 | x8
  let mut v29: [u8; 16]; // d0 | q0 | ram 0x109765790 | stack - 0x2940 | w27 | x21 | x22 | x27 | x8
  let mut v30: [u8; 2704]; // stack - 0xb88
  let mut v31: [u8; 1104]; // stack - 0x45e8
  let mut v32: [u8; 392]; // stack - 0x4198
  let mut v33: u64; // d0 | stack - 0x3ff0
  let mut v34: [u8; 16]; // q0 | stack - 0x3fe0
  let mut v35: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x3e38 | stack - 0x3e40
  let mut v36: i64; // stack - 0x3f50 | x8
  let mut v37: [u8; 184]; // stack - 0x3ef8
  let mut v38: [u8; 16]; // q1 | stack - 0x3db8
  let mut v39: u64; // d0 | stack - 0x3d80
  let mut v40: u64; // d0 | stack - 0x3da0
  let mut v41: i64; // tmp_ldxn | x23 | x8
  let mut v42: *mut [u8; 16]; // stack - 0x1518 | stack - 0x5b50 | stack - 0x5b98 | tmp_ldxn | x0 | x27 | x5 | x8
  let mut v43: *mut [u8; 16]; // stack - 0x5ba0 | stack - 0x5c78 | tmp_ldxn | x0 | x2 | x25 | x28 | x8
  let mut v44: *mut [u8; 16]; // d1 | stack - 0x13f0 | stack - 0x1510 | stack - 0x3d58 | stack - 0x5b58 | stack - 0x5b90 | stack - 0x5be0 | x0 | x21 | x22 | x26 | x27 | x28 | x8
  let mut v45: *mut [u8; 16]; // d2 | q1 | stack - 0x5ba8 | stack - 0x5bd8 | x0 | x28 | x8
  let mut v46: *mut [u8; 16]; // q2 | stack - 0x5b68 | stack - 0x5c38 | x0 | x20 | x24 | x8
  let mut v47: *mut [u8; 16]; // stack - 0x13f0 | stack - 0x3d58 | stack - 0x5b58 | stack - 0x5b90 | stack - 0x5be0 | x0 | x21 | x26 | x28 | x8
  let mut v48: *mut u64; // stack + 0x28 | stack - 0x5c28 | stack - 0x5c90 | x0 | x26 | x8
  let mut v49: *mut u64; // stack + 0x28 | stack - 0x5bb0 | stack - 0x5c28 | stack - 0x5c90 | x0 | x21 | x26 | x8
  let mut v50: *mut u8; // x0
  let mut v51: *mut *mut [u8; 16]; // stack - 0x1500 | stack - 0x1508 | stack - 0x5b58 | stack - 0x5b70 | stack - 0x5b80 | x0 | x22 | x4 | x6 | x8
  let mut v52: *mut [u8; 16]; // stack - 0x5be8 | x0 | x21 | x9
  let mut v53: *mut [u8; 16]; // stack - 0x5bf0 | x0 | x8
  let mut v54: *mut [u8; 16]; // stack - 0x5bf8 | x0 | x8
  let mut v55: *mut [u8; 16]; // stack - 0x5c00 | x0 | x9
  let mut v56: *mut [u8; 16]; // stack - 0x5c08 | x0 | x8
  let mut v57: *mut [u8; 16]; // stack - 0x5c10 | x0 | x9
  let mut v58: *mut [u8; 16]; // stack - 0x5c18 | x0 | x8
  let mut v59: *mut [u8; 16]; // stack - 0x5c20 | x0 | x8
  let mut v60: *mut [u8; 16]; // stack - 0x5c30 | x0 | x8
  let mut v61: *mut u64; // stack + 0x28 | stack - 0x5c28 | stack - 0x5c90 | x0 | x26 | x8
  let mut v62: *mut [u8; 16]; // stack - 0x5c38 | x0 | x24 | x8
  let mut v63: *mut [u8; 16]; // stack - 0x5c58 | x0 | x8
  let mut v64: *mut [u8; 16]; // q0 | ram 0x109754c58 | stack - 0x1518 | stack - 0x5b50 | stack - 0x5b98 | stack - 0x5ba0 | stack - 0x5c78 | x0 | x2 | x23 | x25 | x27 | x5 | x8
  let mut v65: *mut u64; // x0 | x22
  let mut v66: *mut [u8; 16]; // stack - 0x5b88 | stack - 0x5c48 | x0 | x20 | x21 | x7 | x8
  let mut v67: *mut u8; // x0 | x21
  let mut v68: *mut [u8; 16]; // stack - 0x4688 | stack - 0x5b60 | stack - 0x5b78 | stack - 0x5c50 | x0 | x1 | x23 | x3 | x8 | x9
  let mut v69: *mut [u8; 16]; // stack - 0x4688 | stack - 0x5b60 | stack - 0x5b78 | stack - 0x5c50 | x0 | x1 | x23 | x3 | x8 | x9
  let mut v70: *mut [u8; 16]; // q0 | stack - 0x5c38 | x0 | x24 | x8
  let mut v71: *mut [u8; 16]; // stack - 0x13f0 | stack - 0x3d58 | stack - 0x5b58 | stack - 0x5ba8 | x0 | x21 | x28
  let mut v72: [u8; 16]; // d0 | q0
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0
  let mut v75: [u8; 16]; // d0 | q0
  let mut v76: [u8; 16]; // d0 | q0
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: [u8; 16]; // d0 | q0
  let mut v81: [u8; 16]; // d0 | q0
  let mut v82: [u8; 16]; // d0 | q0
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: [u8; 16]; // d0 | q0
  let mut v85: [u8; 16]; // d0 | q0
  let mut v86: [u8; 16]; // d0 | q0
  let mut v87: [u8; 16]; // d0 | q0
  let mut v88: [u8; 16]; // d0 | q0
  let mut v89: u64; // d0 | q0 | q2 | stack + 0x0 | stack - 0x3f68 | x20
  let mut v90: u64; // q0 | stack + 0x8 | stack - 0x5c88 | x8 | x9
  let mut v91: [u8; 16]; // d1 | q1
  let mut v92: [u8; 16]; // d1 | q1
  let mut v93: *mut [u8; 16]; // d1
  let mut v94: *mut [u8; 16]; // q1
  let mut v95: u64; // stack - 0x5c60 | x0 | x8
  let mut v96: *mut u64; // stack - 0x5bb0 | x0 | x21 | x8
  let mut v97: *mut [u8; 16]; // stack - 0x5ba8 | x0 | x28 | x8
  let mut v98: *mut [u8; 16]; // stack - 0x5ba0 | x2 | x25 | x8
  let mut v99: *mut [u8; 16]; // stack - 0x5b98 | x27 | x5 | x8
  let mut v100: *mut [u8; 16]; // stack - 0x5b90 | x0 | x21 | x8
  let mut v101: *mut [u8; 16]; // stack - 0x5b88 | x20 | x7 | x8
  let mut v102: *mut *mut [u8; 16]; // stack - 0x5b80 | x22 | x4 | x8
  let mut v103: *mut [u8; 16]; // stack - 0x5b68 | x0 | x8
  let mut v104: [u8; 16]; // q0 | ram 0x106fe7120 | stack - 0x5b50 | x8
  let mut v105: u64; // stack - 0x5b40 | w8 | x1 | x8
  let mut v106: *mut [u8; 16]; // stack - 0x5b38 | w8 | w9 | x0 | x8
  let mut v107: [u8; 16]; // d0 | d2 | q0 | q1 | q2 | ram 0x109763eb0 | stack - 0x5b28 | stack - 0x5b30
  let mut v108: u64; // d0 | d1 | d3 | ram 0x109763ea0 | stack - 0x5b20
  let mut v109: u64; // q0 | q1 | q3 | ram 0x109763ea8 | stack - 0x5b18
  let mut v110: [u8; 16]; // d0 | q0 | stack - 0x5b10
  let mut v111: *mut *mut [u8; 16]; // stack - 0x1508 | stack - 0x5b00 | x8
  let mut v112: u64; // q0 | stack - 0x5ae8
  let mut v113: *mut *mut [u8; 16]; // stack - 0x1508 | stack - 0x5ad0 | x8
  let mut v114: u64; // stack - 0x5080
  let mut v115: [u8; 16]; // q0 | stack - 0x46a8 | stack - 0x5ae0
  let mut v116: *mut *mut [u8; 16]; // stack - 0x4698 | stack - 0x5ad0 | x8
  let mut v117: *mut [u8; 16]; // stack - 0x4690 | x0 | x21
  let mut v118: *mut [u8; 16]; // stack - 0x4688 | stack - 0x5b60 | x23 | x3 | x9
  let mut v119: u64; // stack - 0x4680 | x0
  let mut v120: u64; // stack - 0x4678 | x1
  let mut v121: u64; // stack - 0x4670
  let mut v122: u64; // d0 | ram 0x109763ea0 | stack - 0x4668
  let mut v123: u64; // q0 | ram 0x109763ea8 | stack - 0x4660
  let mut v124: [u8; 16]; // q1 | ram 0x109763eb0 | stack - 0x4658
  let mut v125: u64; // stack - 0x4648
  let mut v126: u64; // d0 | ram 0x109763ea0 | stack - 0x4640
  let mut v127: u64; // q0 | ram 0x109763ea8 | stack - 0x4638
  let mut v128: [u8; 16]; // q1 | ram 0x109763eb0 | stack - 0x4630
  let mut v129: u64; // q0 | stack - 0x4618
  let mut v130: [u8; 16]; // d0 | q0 | stack - 0x4610
  let mut v131: *mut *mut [u8; 16]; // stack - 0x1508 | stack - 0x4600 | x8
  let mut v132: u64; // q0 | stack - 0x45f0
  let mut v133: [u8; 16]; // d1 | q0 | q1 | stack - 0x2940 | stack - 0x4010
  let mut v134: [u8; 16]; // d0 | q0 | q1 | stack - 0x2930 | stack - 0x4000
  let mut v135: u64; // q0 | stack - 0x3fe8
  let mut v136: u64; // d0 | stack - 0x3fd0
  let mut v137: u64; // q0 | stack - 0x3fc8
  let mut v138: u64; // d1 | stack - 0x3fc0
  let mut v139: u64; // q1 | stack - 0x3fb8
  let mut v140: u64; // d0 | d2 | stack - 0x3fb0
  let mut v141: u64; // q0 | q2 | stack - 0x3fa8
  let mut v142: u64; // d1 | d3 | stack - 0x3fa0
  let mut v143: u64; // q1 | q3 | stack - 0x3f98
  let mut v144: [u8; 16]; // d0 | q0 | stack - 0x3f90
  let mut v145: u64; // d1 | stack - 0x3f80
  let mut v146: u64; // q1 | stack - 0x3f78
  let mut v147: u64; // d0 | d2 | stack - 0x3f70
  let mut v148: [u8; 7]; // stack - 0x3f68
  let mut v149: u8; // stack - 0x3f61
  let mut v150: [u8; 7]; // stack - 0x3f60
  let mut v151: *mut [u8; 16]; // q0 | q3 | stack - 0x3f59
  let mut v152: i64; // stack - 0x3f48 | x8
  let mut v153: u64; // stack - 0x3f40
  let mut v154: u64; // stack - 0x3f38
  let mut v155: u64; // stack - 0x3f30
  let mut v156: u64; // d0 | d1 | stack - 0x3e30
  let mut v157: u64; // q0 | q1 | stack - 0x3e28
  let mut v158: [u8; 16]; // d1 | q0 | q1 | stack - 0x3e20
  let mut v159: u64; // d0 | d1 | stack - 0x3e10
  let mut v160: u64; // q0 | q1 | stack - 0x3e08
  let mut v161: u64; // d0 | d1 | stack - 0x3e00
  let mut v162: u64; // q0 | q1 | stack - 0x3df8
  let mut v163: u64; // d0 | d1 | stack - 0x3df0
  let mut v164: u64; // q0 | q1 | stack - 0x3de8
  let mut v165: u64; // d0 | d2 | stack - 0x3de0
  let mut v166: [u8; 7]; // stack - 0x3dd8
  let mut v167: u8; // stack - 0x3dd1
  let mut v168: [u8; 7]; // stack - 0x3dd0
  let mut v169: u64; // q0 | stack - 0x3dc9
  let mut v170: u64; // stack - 0x3da8 | x8
  let mut v171: u64; // q0 | stack - 0x3d98
  let mut v172: u64; // d1 | stack - 0x3d90
  let mut v173: u64; // q1 | stack - 0x3d88
  let mut v174: u64; // q0 | stack - 0x3d78
  let mut v175: u64; // d1 | stack - 0x3d70
  let mut v176: u64; // q1 | stack - 0x3d68
  let mut v177: *mut [u8; 16]; // stack - 0x13f0 | stack - 0x3d58 | stack - 0x5b58 | x0 | x21 | x28
  let mut v178: *mut u8; // stack - 0x3d50 | x22
  let mut v179: u64; // stack - 0x3d48
  let mut v180: u64; // d0 | stack - 0x3d40
  let mut v181: u64; // q0 | stack - 0x3d38
  let mut v182: u64; // d1 | stack - 0x3d30
  let mut v183: u64; // q1 | stack - 0x3d28
  let mut v184: u64; // d0 | stack - 0x3d20
  let mut v185: u64; // q0 | stack - 0x3d18
  let mut v186: u64; // stack - 0x3d10 | x9
  let mut v187: [u8; 16]; // d1 | q1 | ram 0x1097657a0 | stack - 0x2930 | x23 | x8
  let mut v188: [u8; 16]; // q1 | stack - 0x2920
  let mut v189: [u8; 16]; // q0 | stack - 0x2910
  let mut v190: *mut [u8; 16]; // d0 | stack - 0x2900
  let mut v191: *mut [u8; 16]; // q0 | stack - 0x28f8
  let mut v192: *mut [u8; 16]; // d1 | stack - 0x28f0
  let mut v193: *mut [u8; 16]; // q1 | stack - 0x28e8
  let mut v194: u64; // stack - 0x28e0 | x8
  let mut v195: *mut [u8; 16]; // stack - 0x1510 | x21 | x8
  let mut v196: *mut *mut [u8; 16]; // stack - 0x1508 | stack - 0x2930 | x22 | x8
  let mut v197: *mut *mut [u8; 16]; // stack - 0x1500 | x22
  let mut v198: u64; // stack - 0x14f8
  let mut v199: u64; // stack - 0x14f0
  let mut v200: u64; // d0 | stack - 0x14e8
  let mut v201: u64; // q0 | stack - 0x14e0
  let mut v202: u64; // d0 | stack - 0x14d8
  let mut v203: u64; // q0 | stack - 0x14d0
  let mut v204: u64; // d2 | stack - 0x14c8
  let mut v205: u64; // q2 | stack - 0x14c0
  let mut v206: u64; // stack - 0x14b8 | x8
  let mut v207: u64; // stack - 0x13f8 | x8
  let mut v208: *mut [u8; 16]; // stack - 0x13f0 | stack - 0x3d58 | stack - 0x5b58 | x0 | x21 | x28
  let mut v209: u64; // stack - 0x1318 | stack - 0x28e0 | x8
  let mut v210: u64; // stack - 0x1098 | stack - 0x2930 | x8
  let mut v211: u64; // q1 | stack - 0xf0
  let mut v212: [u8; 16]; // q0 | stack - 0xe8
  let mut v213: [u8; 16]; // q1 | stack - 0xd8
  let mut v214: u64; // d1 | stack - 0xc8
  let mut v215: u64; // q1 | stack - 0xc0
  let mut v216: [u8; 16]; // q2 | stack - 0xb8
  let mut v217: u64; // d1 | stack - 0xa8
  let mut v218: u64; // q1 | stack - 0xa0
  let mut v219: u64; // stack - 0x98 | x8
  
  v61 = a16;
  v114 = 0;
  v1 = *(&mut a16[1] as *mut u32);
  v2 = *((a16 as i64 + 0xc) as *mut u32);
  v106 = (v1 as u64) as *mut [u8; 16];
  v105 = v2 as u64;
  v70 = a16[2] as *mut [u8; 16];
  if (v70 == 0xffffffffffffffff as *mut [u8; 16] || (v41 = *(&mut (*v70)[8] as *mut i64), *(&mut (*v70)[8] as *mut i64) = v41 + 1, 0 <= v41)) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
    v10._0_16_ = dat_106fe7120;
    v51 = a7;
    v43 = a5;
    v49 = v61;
    v42 = a8;
    if v44 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103ad4a34 */ panic!("kuna: unstructured goto to label_103ad4a34");
    }
    *(v44[1] as *mut u32) = v1;
    *(&mut v44[1][4] as *mut u32) = v2;
    *(&mut v44[1][8] as *mut *mut [u8; 16]) = v70;
    v89 = v61[4];
    *(v44[2] as *mut u64) = v61[3];
    *(&mut v44[2][8] as *mut u64) = v89;
    v104._0_16_ = dat_106fe7120;
    *v44 = dat_106fe7120;
    v66 = *v61 as *mut [u8; 16];
    v45 = __RNvMs5_NtCsdj9AVlkmQxo_8markdown7mermaidNtB5_15MermaidRenderer6shared(v44,0x109764ae8,v66) as *mut [u8; 16];
    v44 = __RNvMs0_NtCsdj9AVlkmQxo_8markdown4mathNtB5_12MathRenderer6shared(v44,0x109764ae8,v66) as *mut [u8; 16];
    __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs5yj3heXl1W2_12delta_common(&mut v22,1);
    v51 = v197;
    v110._8_8_ = v195 as u64;
    v110._0_8_ = v22 as u64;
    v111 = v196;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
    v68 = &mut v22 as *mut [u8; 16];
    v64 = a5;
    v71 = v45;
    v101 = a10;
    v102 = a7;
    if v46 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103ad4a1c */ panic!("kuna: unstructured goto to label_103ad4a1c");
    }
    v100 = v44;
    *(v46[1] as *mut u64) = 0;
    *(&mut v46[1][8] as *mut u64) = 0;
    *(&mut v46[2][8] as *mut u64) = 0;
    *(v46[3] as *mut u64) = 0;
    *(v46[2] as *mut u64) = 8;
    v103 = v46;
    *v46 = v10._0_16_;
    if (v70 == 0xffffffffffffffff as *mut [u8; 16] || (v41 = *(&mut (*v70)[8] as *mut i64), *(&mut (*v70)[8] as *mut i64) = v41 + 1, 0 <= v41)) {
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v23,v66,0x109764c60);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3c8,8) as *mut [u8; 16];
      v69 = &mut v22 as *mut [u8; 16];
      v62 = v70;
      if v47 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103ad4a40 */ panic!("kuna: unstructured goto to label_103ad4a40");
      }
      *(*v47 as *mut *mut [u8; 16]) = v46;
      *(&mut (*v47)[8] as *mut *mut *mut [u8; 16]) = v51;
      *(v47[1] as *mut u32) = v1;
      *(&mut v47[1][4] as *mut u32) = v2;
      *(&mut v47[1][8] as *mut *mut [u8; 16]) = v70;
      v89 = v61[3];
      v90 = v61[4];
      v51 = &mut v22;
      *(v47[6] as *mut u64) = v214;
      *(&mut v47[6][8] as *mut u64) = v215;
      v47[7] = v216._0_16_;
      *(v47[8] as *mut u64) = v217;
      *(&mut v47[8][8] as *mut u64) = v218;
      *(v47[9] as *mut u64) = v219;
      *(v47[2] as *mut u64) = v89;
      *(&mut v47[2][8] as *mut u64) = v90;
      *(v47[3] as *mut u64) = v23;
      *(&mut v47[3][8] as *mut u64) = v211;
      v47[4] = v212._0_16_;
      v47[5] = v213._0_16_;
      v47[0x3c][0] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v48 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103ad4a04 */ panic!("kuna: unstructured goto to label_103ad4a04");
      }
      v97 = v45;
      *v48 = v47 as u64;
      v48[1] = 0x109763b90;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs5yj3heXl1W2_12delta_common(&mut v24,&mut v66[0x29][8],v48,0x109763af0,0x109764c60);
      __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channelNtNtCs5yj3heXl1W2_12delta_common16thread_formatter27ScopedCodeBlockParseRequestEBQ_(&mut v22,0x40);
      v51 = v197;
      v12._8_8_ = v195 as u64;
      v12._0_8_ = v22 as u64;
      v113 = v196;
      v42 = *(*a6 as *mut *mut [u8; 16]);
      *(*a6 as *mut *mut [u8; 16]) = &mut (*v42)[1] as *mut [u8; 16];
      if 0 <= (v42 as i64) {
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,a3);
        v44 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread18transcript_changes(a3) as *mut [u8; 16];
        v13._0_16_ = __RNvXs_NtNtCsdj9AVlkmQxo_8markdown6render21code_block_highlightsNtB4_17InlineParseBudgetNtNtCs8Mbv00yxnRz_4core7default7Default7default();
        v120 = SUB168(v13._0_16_,8);
        v119 = SUB168(v13._0_16_,0);
        v117 = v44;
        v121 = 0;
        v122 = dat_109763ea0;
        v123 = dat_109763ea8;
        v124._0_16_ = dat_109763eb0;
        v125 = 0;
        v107._0_16_ = dat_109763eb0;
        v108 = dat_109763ea0;
        v109 = dat_109763ea8;
        v126 = dat_109763ea0;
        v127 = dat_109763ea8;
        v128._0_16_ = dat_109763eb0;
        v115._0_16_ = v12._0_16_;
        v116 = v113;
        v118 = a6;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14b8,8) as *mut [u8; 16];
        v47 = v44;
        v69 = a6;
        v64 = v25 as *mut [u8; 16];
        v71 = v25 as *mut [u8; 16];
        v98 = a5;
        v99 = a8;
        if v42 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103ad4a64 */ panic!("kuna: unstructured goto to label_103ad4a64");
        }
        memcpy(&mut v42[1],v25,0x14a8);
        *v42 = v10._0_16_;
        v43 = *(*a6 as *mut *mut [u8; 16]);
        *(*a6 as *mut *mut [u8; 16]) = &mut (*v43)[1] as *mut [u8; 16];
        if (0 <= (v43 as i64) && ((v70 == 0xffffffffffffffff as *mut [u8; 16] || (v41 = *(&mut (*v70)[8] as *mut i64), *(&mut (*v70)[8] as *mut i64) = v41 + 1, 0 <= v41)))) {
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v66,0x109764b30);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3c8,8) as *mut [u8; 16];
          v43 = &mut v22 as *mut [u8; 16];
          v71 = a3;
          if v47 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103ad4a40 */ panic!("kuna: unstructured goto to label_103ad4a40");
          }
          v89 = v61[4];
          *(&mut v47[2][8] as *mut u64) = v61[3];
          *(v47[3] as *mut u64) = v89;
          v17._8_8_ = v199;
          v17._0_8_ = v198;
          *(&mut v47[6][8] as *mut u64) = v200;
          *(v47[7] as *mut u64) = v201;
          *(&mut v47[7][8] as *mut u64) = v202;
          *(v47[8] as *mut u64) = v203;
          *(&mut v47[8][8] as *mut u64) = v204;
          *(v47[9] as *mut u64) = v205;
          v13._8_8_ = v195 as u64;
          v13._0_8_ = v22 as u64;
          v15._8_8_ = v197 as u64;
          v15._0_8_ = v196 as u64;
          *(&mut v47[3][8] as *mut [u8; 16]) = v13._0_16_;
          *(&mut v47[4][8] as *mut [u8; 16]) = v15._0_16_;
          *(*v47 as *mut *mut [u8; 16]) = a6;
          *(&mut (*v47)[8] as *mut *mut [u8; 16]) = v42;
          *(v47[1] as *mut *mut *mut [u8; 16]) = v51;
          *(&mut v47[1][8] as *mut u32) = v1;
          *(&mut v47[1][0xc] as *mut u32) = v2;
          *(v47[2] as *mut *mut [u8; 16]) = v70;
          *(&mut v47[9][8] as *mut u64) = v206;
          *(&mut v47[5][8] as *mut [u8; 16]) = v17._0_16_;
          v47[0x3c][0] = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          v64 = v43;
          if v48 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103ad4a04 */ panic!("kuna: unstructured goto to label_103ad4a04");
          }
          *v48 = v47 as u64;
          v48[1] = 0x109763b10;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs5yj3heXl1W2_12delta_common(&mut v26,&mut v66[0x29][8],v48,0x109763af0,0x109764b30);
          __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channelNtNtCs5yj3heXl1W2_12delta_common16thread_formatter16FormatterRequestEBQ_(&mut v22,0x40);
          v51 = v197;
          v130._8_8_ = v195 as u64;
          v130._0_8_ = v22 as u64;
          v131 = v196;
          if (v70 == 0xffffffffffffffff as *mut [u8; 16] || (v41 = *(&mut (*v70)[8] as *mut i64), *(&mut (*v70)[8] as *mut i64) = v41 + 1, 0 <= v41)) {
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v66,0x109764b48);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut [u8; 16];
            if v44 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103ad4a70 */ panic!("kuna: unstructured goto to label_103ad4a70");
            }
            v89 = v61[4];
            *(v44[1] as *mut u64) = v61[3];
            *(&mut v44[1][8] as *mut u64) = v89;
            v18._8_8_ = v199;
            v18._0_8_ = v198;
            *(&mut v44[5][8] as *mut u64) = v200;
            *(v44[6] as *mut u64) = v201;
            *(&mut v44[6][8] as *mut u64) = v202;
            *(v44[7] as *mut u64) = v203;
            *(&mut v44[7][8] as *mut u64) = v204;
            *(v44[8] as *mut u64) = v205;
            v14._8_8_ = v195 as u64;
            v14._0_8_ = v22 as u64;
            v16._8_8_ = v197 as u64;
            v16._0_8_ = v196 as u64;
            *(&mut v44[2][8] as *mut [u8; 16]) = v14._0_16_;
            *(&mut v44[3][8] as *mut [u8; 16]) = v16._0_16_;
            *(*v44 as *mut u32) = v1;
            *(&mut (*v44)[4] as *mut u32) = v2;
            *(&mut (*v44)[8] as *mut *mut [u8; 16]) = v70;
            *(v44[2] as *mut *mut *mut [u8; 16]) = v51;
            *(&mut v44[8][8] as *mut u64) = v206;
            *(&mut v44[4][8] as *mut [u8; 16]) = v18._0_16_;
            v44[0x13][0] = 0;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
            v47 = v44;
            if v48 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103ad4a04 */ panic!("kuna: unstructured goto to label_103ad4a04");
            }
            *v48 = v44 as u64;
            v48[1] = 0x109763b30;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs5yj3heXl1W2_12delta_common(&mut v27,&mut v66[0x29][8],v48,0x109763af0,0x109764b48);
            v47 = __RNvCse8sEpx4w0MC_14delta_settings22collapse_tool_activity(v66) as *mut [u8; 16];
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(&mut v28,a3);
            v51 = &mut v22;
            __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex5empty(&mut v22,a3,v47);
            __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex10initialize(&mut v22,&mut v28);
            __RNvMs0_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_17TranscriptChanges7consume(v29,v30);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeECs5yj3heXl1W2_12delta_common(v29);
            memcpy(v29,&mut v22,0xe90);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(&mut v28);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xea0,8) as *mut u64;
            if v49 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103ad4a7c */ panic!("kuna: unstructured goto to label_103ad4a7c");
            }
            v104._8_8_ = SUB168(v10._0_16_,8);
            v104._0_8_ = v42 as u64;
            v96 = v49;
            *v49 = 1;
            v49[1] = 1;
            memcpy(&mut v49[2],v29,0xe90);
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v31,a3);
            __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter26streaming_action_run_state(v32,a3,&mut v49[2],v31,0);
            __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot15source_segments(&mut v22,v31);
            v29._0_16_ = dat_109765790;
            v187._0_16_ = dat_1097657a0;
            v28 = v207;
            v177 = a3;
            v178 = v29;
            v208 = a3;
            __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBa_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB1C_5BTreeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB2B_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB44_16transcript_index17TranscriptSummaryENtNtB1E_9allocator11RcAllocatorE4iter0ENCNvMsH_B2x_INtB2x_18OrderedMapSnapshotB3p_B40_B4W_E4iter0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNtB8_6filter11filter_foldTRB3p_RB40_EuNCNvMs8_B4Y_NtB4Y_14ThreadSnapshot15source_segments0NCINvNtB8_10filter_map15filter_map_foldB8o_TINtNtCshxvaOLs88l5_5alloc4sync3ArceEB3p_EuNCNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtBaX_15ThreadFormatter3news_0NCINvNvB7g_8for_each4callBa8_NCINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtBcQ_7HashMapBa9_B3p_INtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB7k_7collect6ExtendBa8_E6extendINtB9w_9FilterMapINtB7Z_6FilterBN_B8B_EBaP_EE0E0E0E0EBaZ_(&mut v22,&mut v28);
            v133._0_16_ = v29._0_16_;
            v134._0_16_ = v187._0_16_;
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16composer_changes(v29,a3);
            __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEENCNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB32_15ThreadFormatter26spawn_action_group_updates0EB34_(&mut v22,&mut a3[1]);
            v44 = v195;
            v51 = v196;
            v68 = v187._0_8_ as *mut [u8; 16];
            v42 = v22;
            if ((v29._0_8_ - v187._0_8_) as *mut *mut [u8; 16]) < v196 {
              /* kuna: unstructured goto to label_103ad4ac4 */ panic!("kuna: unstructured goto to label_103ad4ac4");
            }
            v64 = v187._0_8_ as *mut [u8; 16];
            if v196 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103ad3b94 */ panic!("kuna: unstructured goto to label_103ad3b94");
            }
            loop {
              memcpy((v29._8_8_ + v64 as i64 * 8) as *mut (),v44,(v51 as i64) << 3);
              v70 = v62;
              v71 = a3;
// label_103ad3b94:
              v41 = *v64 as i64 + v51 as i64;
              if v42 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,(v42 as i64) << 3,8);
              }
              v51 = v29._0_8_ as *mut *mut [u8; 16];
              v47 = v29._8_8_ as *mut [u8; 16];
              __RNvMs4_NtNtCsbUEgOCc5a7I_12futures_util6stream17futures_unorderedINtB5_16FuturesUnorderedINtNtNtB7_6stream11into_future12StreamFutureINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEEE3newCs5yj3heXl1W2_12delta_common(&mut v22);
              v69 = core::ptr::null_mut__;
              if v41 != 0 {
                v69 = (v41 * 8) as *mut [u8; 16];
                v44 = v47;
                loop {
                  v42 = &mut (*v44)[8] as *mut [u8; 16];
                  __RNvMs4_NtNtCsbUEgOCc5a7I_12futures_util6stream17futures_unorderedINtB5_16FuturesUnorderedINtNtNtB7_6stream11into_future12StreamFutureINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEEE4pushCs5yj3heXl1W2_12delta_common(&mut v22,1,*(*v44 as *mut u64));
                  v69 = (v69[-1] as i64 + 8) as *mut [u8; 16];
                  v44 = v42;
                  if !(v69 != core::ptr::null_mut__) {
                    break;
                  }
                }
              }
              if v51 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,(v51 as i64) << 3,8);
              }
              v29._0_16_ = *v43;
              v187._0_8_ = v196 as u64;
              if (v70 != 0xffffffffffffffff as *mut [u8; 16] && (v41 = *(&mut (*v70)[8] as *mut i64), *(&mut (*v70)[8] as *mut i64) = v41 + 1, v41 < 0)) {
                break;
              }
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v66,0x109764b80);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x168,8) as *mut [u8; 16];
              v62 = v70; // branch-flip
              a3 = v71;
              if v44 != core::ptr::null_mut__ {
                *(*v44 as *mut u64) = v29._0_8_;
                *(&mut (*v44)[8] as *mut u64) = v29._8_8_;
                v89 = v61[4];
                *(&mut v44[2][8] as *mut u64) = v61[3];
                *(v44[3] as *mut u64) = v89;
                v10._0_16_ = v43[2];
                v64 = *((v43[3] as i64 + 8) as *mut *mut [u8; 16]);
                *(&mut v44[6][8] as *mut *mut [u8; 16]) = *(v43[3] as *mut *mut [u8; 16]);
                *(v44[7] as *mut *mut [u8; 16]) = v64;
                v64 = *((v43[4] as i64 + 8) as *mut *mut [u8; 16]);
                v45 = *(v43[5] as *mut *mut [u8; 16]);
                v46 = *((v43[5] as i64 + 8) as *mut *mut [u8; 16]);
                *(&mut v44[7][8] as *mut *mut [u8; 16]) = *(v43[4] as *mut *mut [u8; 16]);
                *(v44[8] as *mut *mut [u8; 16]) = v64;
                *(&mut v44[8][8] as *mut *mut [u8; 16]) = v45;
                *(v44[9] as *mut *mut [u8; 16]) = v46;
                v13._0_16_ = v43[1];
                *(&mut v44[3][8] as *mut [u8; 16]) = *v43;
                *(&mut v44[4][8] as *mut [u8; 16]) = v13._0_16_;
                *(v44[1] as *mut u64) = v187._0_8_;
                *(&mut v44[1][8] as *mut u32) = v106._0_4_;
                *(&mut v44[1][0xc] as *mut u32) = v105 as u32;
                *(v44[2] as *mut *mut [u8; 16]) = v70;
                *(&mut v44[9][8] as *mut u64) = v206;
                *(&mut v44[5][8] as *mut [u8; 16]) = v10._0_16_;
                v44[0x16][0] = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                v47 = v44;
                v64 = v43;
                v49 = v61;
                if v48 == core::ptr::null_mut__ {
// label_103ad4a04:
                  v44 = v47;
                  a10 = v66;
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
                  /* kuna: unstructured goto to label_103ad4a10 */ panic!("kuna: unstructured goto to label_103ad4a10");
                }
                *v48 = v44 as u64;
                v48[1] = 0x109763b50;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs5yj3heXl1W2_12delta_common(&mut v33,&mut v66[0x29][8],v48,0x109763af0,0x109764b80);
                __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread24generation_state_changes(&mut v28,v71);
                if (v70 != 0xffffffffffffffff as *mut [u8; 16] && (v41 = *(&mut (*v70)[8] as *mut i64), *(&mut (*v70)[8] as *mut i64) = v41 + 1, v41 < 0)) {
                  break;
                }
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v29,v66,0x109764c48);
                *(v43[0x1e] as *mut *mut [u8; 16]) = v190;
                *((v43[0x1e] as i64 + 8) as *mut *mut [u8; 16]) = v191;
                *(v43[0x1f] as *mut *mut [u8; 16]) = v192;
                *((v43[0x1f] as i64 + 8) as *mut *mut [u8; 16]) = v193;
                v209 = v194;
                *(v43[0x1a] as *mut u64) = v29._0_8_;
                *((v43[0x1a] as i64 + 8) as *mut u64) = v29._8_8_;
                *(v43[0x1b] as *mut u64) = v187._0_8_;
                *((v43[0x1b] as i64 + 8) as *mut u64) = v187._8_8_;
                v43[0x1c] = v188._0_16_;
                v43[0x1d] = v189._0_16_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x288,8) as *mut [u8; 16];
                v48 = v61;
                a8 = v42;
                if v47 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a94 */ panic!("kuna: unstructured goto to label_103ad4a94");
                }
                memcpy(v47,&mut v22,0x208);
                *(&mut v47[0x20][8] as *mut u32) = v106._0_4_;
                *(&mut v47[0x20][0xc] as *mut u32) = v105 as u32;
                *(v47[0x21] as *mut *mut [u8; 16]) = v70;
                v89 = v61[4];
                *(&mut v47[0x21][8] as *mut u64) = v61[3];
                *(v47[0x22] as *mut u64) = v89;
                *(&mut v47[0x24][8] as *mut u64) = v180;
                *(v47[0x25] as *mut u64) = v181;
                *(&mut v47[0x25][8] as *mut u64) = v182;
                *(v47[0x26] as *mut u64) = v183;
                *(&mut v47[0x26][8] as *mut u64) = v184;
                *(v47[0x27] as *mut u64) = v185;
                *(&mut v47[0x27][8] as *mut u64) = v186;
                v10._8_8_ = v177 as u64;
                v10._0_8_ = v28;
                v11._8_8_ = v179;
                v11._0_8_ = v178 as u64;
                *(&mut v47[0x22][8] as *mut [u8; 16]) = v10._0_16_;
                *(&mut v47[0x23][8] as *mut [u8; 16]) = v11._0_16_;
                v47[0x28][0] = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                if v48 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a04 */ panic!("kuna: unstructured goto to label_103ad4a04");
                }
                *v48 = v47 as u64;
                v48[1] = 0x109763b70;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs5yj3heXl1W2_12delta_common(v34,&mut v66[0x29][8],v48,0x109763af0,0x109764c48);
                __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v22,v71);
                __RNvMs4_NtNtCsd3o7nXBhynO_6thread8external7recordsNtB9_6Thread21external_turn_section(v29,v71);
                v3 = (*v43)[0];
                if 4 <= v3 { // branch-flip
                  if (2 <= v3 as u32 - 4 && (v3 == 6)) {
                    a8 = (v29[0] as u64) as *mut [u8; 16];
                    if v29[0] != 0xff {
                      v70 = &mut v29;
                      /* kuna: unstructured goto to label_103ad3edc */ panic!("kuna: unstructured goto to label_103ad3edc");
                    }
                  }
                  else {
// label_103ad3e9c:
                    if v3 == 7 {
                      (**(v195[2] as *mut *mut *const ()))(v198,v196,v197);
                    }
                    a8 = 0xff as *mut [u8; 16];
                  }
                }
                else {
                  if 2 <= v3 { // branch-flip
                    if v3 != 2 { // branch-flip
                      v70 = (v43[3] as i64 + 8) as *mut [u8; 16];
                    }
                    else {
                      v70 = &mut v43[5];
                    }
                  }
                  else {
                    if v3 == 0 {
                      /* kuna: unstructured goto to label_103ad3e9c */ panic!("kuna: unstructured goto to label_103ad3e9c");
                    }
                    v70 = (v43[0x14] as i64 + 8) as *mut [u8; 16];
                  }
                  a8 = (((*v70)[0] as u8) as u64) as *mut [u8; 16];
// label_103ad3edc:
                  v136 = *((*v70 as i64 + 1) as *mut u64);
                  v137 = *((*v70 as i64 + 9) as *mut u64);
                  v138 = *((v70[1] as i64 + 1) as *mut u64);
                  v139 = *((v70[1] as i64 + 9) as *mut u64);
                  v140 = *((v70[2] as i64 + 1) as *mut u64);
                  v141 = *((v70[2] as i64 + 9) as *mut u64);
                  v142 = *((v70[3] as i64 + 1) as *mut u64);
                  v143 = *((v70[3] as i64 + 9) as *mut u64);
                  v144._0_16_ = *((v70[4] as i64 + 1) as *mut [u8; 16]);
                  v145 = *((v70[5] as i64 + 1) as *mut u64);
                  v146 = *((v70[5] as i64 + 9) as *mut u64);
                  v147 = *((v70[6] as i64 + 1) as *mut u64);
                  v89 = *((v70[6] as i64 + 9) as *mut u64);
                  v151 = *((v70[7] as i64 + 8) as *mut *mut [u8; 16]);
                  v150 = ((*(v70[7] as *mut *mut [u8; 16]) as u64) >> 8) as [u8; 7];
                  v149 = ((v89 as u64) >> 0x38) as u8;
                  v148 = v89 as [u8; 7];
                }
                v70 = &mut v35;
                __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v36,v71);
                if v36 != -1 { // branch-flip
                  v67 = v37;
                  v10._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v31,v67);
                  if (SUB168(v10._0_16_,0) == 1 && (SUB168(v10._0_16_,8) != 0)) {
                    v50 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot44first_source_transcript_boundary_at_or_after(v31) as *mut u8;
                    if v50 != core::ptr::null_mut__ {
                      v67 = v50;
                    }
                  }
                  v4 = *v67;
                  v161 = *(&mut v67[0x41] as *mut u64);
                  v162 = *(&mut v67[0x49] as *mut u64);
                  v163 = *(&mut v67[0x51] as *mut u64);
                  v164 = *(&mut v67[0x59] as *mut u64);
                  v165 = *(&mut v67[0x61] as *mut u64);
                  v167 = ((*(&mut v67[0x69] as *mut u64) as u64) >> 0x38) as u8;
                  v166 = *(&mut v67[0x69] as *mut u64) as [u8; 7];
                  v168 = ((*(&mut v67[0x70] as *mut u64) as u64) >> 8) as [u8; 7];
                  v167 = *(&mut v67[0x70] as *mut u64) as u8;
                  v169 = *(&mut v67[0x78] as *mut u64);
                  v35._0_8_ = *(&mut v67[1] as *mut u64);
                  v35._8_8_ = *(&mut v67[9] as *mut u64);
                  v156 = *(&mut v67[0x11] as *mut u64);
                  v157 = *(&mut v67[0x19] as *mut u64);
                  v158._0_16_ = *(&mut v67[0x21] as *mut [u8; 16]);
                  v159 = *(&mut v67[0x31] as *mut u64);
                  v160 = *(&mut v67[0x39] as *mut u64);
                }
                else {
                  v4 = 0xff;
                }
                v10._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common16thread_formatter15ThreadFormatterE7observeNtNtCs8Xwf1g8Uyxg_8tools_ui22thread_terminal_layout20ThreadTerminalLayoutNCNvMs1_BV_BT_3news1_0EBX_(v61,a9);
                v105 = SUB168(v10._0_16_,8);
                v47 = SUB168(v10._0_16_,0);
                v10._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common16thread_formatter15ThreadFormatterE7observeNtNtCsd3o7nXBhynO_6thread11actor_cache10ActorCacheNCNvMs1_BV_BT_3news2_0EBX_(v61,a4);
                v13._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common16thread_formatter15ThreadFormatterE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs1_BV_BT_3news3_0EBX_(v61);
                v48 = SUB168(v13._0_16_,0);
                __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v22,a9);
                __RNvMs_NtCs8Xwf1g8Uyxg_8tools_ui12presentationNtB4_24ToolPresentationRegistry29built_in_with_terminal_layout(v38,&mut v22);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
                v44 = v47;
                v51 = a9;
                v69 = a4;
                v62 = v70;
                v61 = v48;
                v42 = a8;
                if v45 == core::ptr::null_mut__ {
// label_103ad4a4c:
                  a10 = v66;
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_103ad4a58:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
                  v66 = a10;
                  v47 = v44;
                  v64 = v42;
// label_103ad4a64:
                  a3 = v71;
                  v42 = v64;
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x14b8);
// label_103ad4a70:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
// label_103ad4a7c:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xea0);
                  /* kuna: unstructured goto to label_103ad4a88 */ panic!("kuna: unstructured goto to label_103ad4a88");
                }
                v72._8_8_ = 1;
                v72._0_8_ = 1;
                *v45 = v72._0_16_;
                v45[1] = v38._0_16_;
                *(v45[2] as *mut u64) = v170;
                __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a4);
                __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v40,a9);
                __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,v71);
                v15._0_16_ = __RNvCse8sEpx4w0MC_14delta_settings19code_font_size_rems(v66);
                v51 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread18transcript_changes(v71) as *mut *mut [u8; 16];
                __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v29,v71);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
                a10 = v66;
                if v46 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4aa0 */ panic!("kuna: unstructured goto to label_103ad4aa0");
                }
                *(*v46 as *mut u64) = 1;
                *(&mut (*v46)[8] as *mut u64) = 1;
                *(v46[1] as *mut u64) = 0;
                *(&mut v46[1][8] as *mut [u8; 16]) = dat_109757d38;
                *(&mut v46[2][8] as *mut [u8; 16]) = dat_109757d48;
                *(&mut v46[3][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
                v66 = v46;
                v49 = v48;
                if v52 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a04 */ panic!("kuna: unstructured goto to label_103ad4a04");
                }
                *(*v52 as *mut u64) = 1;
                *(&mut (*v52)[8] as *mut u64) = 1;
                memcpy(&mut v22,v29,0x1420);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v68 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1448,8) as *mut [u8; 16];
                a10 = v46;
                v44 = v52;
                if v68 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4aac */ panic!("kuna: unstructured goto to label_103ad4aac");
                }
                *(*v68 as *mut *mut [u8; 16]) = 0x1 as *mut [u8; 16];
                *((*v68 as i64 + 8) as *mut *mut [u8; 16]) = 0x1 as *mut [u8; 16];
                memcpy(&mut v68[1],&mut v22,0x1420);
                *(v68[0x143] as *mut *mut [u8; 16]) = v46;
                *((v68[0x143] as i64 + 8) as *mut *mut [u8; 16]) = v52;
                *(v68[0x144] as *mut *mut [u8; 16]) = 0x109756878 as *mut [u8; 16];
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                a10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
                v69 = v68;
                if a10 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a4c */ panic!("kuna: unstructured goto to label_103ad4a4c");
                }
                v73._8_8_ = 1;
                v73._0_8_ = 1;
                *a10 = v73._0_16_;
                *(a10[1] as *mut u64) = 0;
                *(a10[2] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
                a3 = v52;
                if v44 == core::ptr::null_mut__ {
// label_103ad4a34:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
                  v66 = a10;
                  v44 = a3;
                  v69 = v68;
                  v62 = v70;
                  v61 = v49;
// label_103ad4a40:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3c8);
                  /* kuna: unstructured goto to label_103ad4a4c */ panic!("kuna: unstructured goto to label_103ad4a4c");
                }
                v91._8_8_ = 1;
                v91._0_8_ = 1;
                v5._8_8_ = v109;
                v5._0_8_ = v108;
                *v44 = v91._0_16_;
                v44[1] = v5._0_16_;
                v44[2] = v107._0_16_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
                if v46 == core::ptr::null_mut__ {
// label_103ad4a28:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
                  a3 = v44;
                  v43 = v64;
                  /* kuna: unstructured goto to label_103ad4a34 */ panic!("kuna: unstructured goto to label_103ad4a34");
                }
                v74._8_8_ = 1;
                v74._0_8_ = 1;
                *v46 = v74._0_16_;
                *(v46[1] as *mut u64) = 1;
                *(&mut v46[7][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
                v70 = v46;
                if v52 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a28 */ panic!("kuna: unstructured goto to label_103ad4a28");
                }
                v75._8_8_ = 1;
                v75._0_8_ = 1;
                *v52 = v75._0_16_;
                *(v52[1] as *mut u64) = 1;
                *(&mut v52[0x11][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut [u8; 16];
                if v53 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a10 */ panic!("kuna: unstructured goto to label_103ad4a10");
                }
                v76._8_8_ = 1;
                v76._0_8_ = 1;
                *v53 = v76._0_16_;
                *(v53[1] as *mut u64) = 1;
                *(&mut v53[0x23][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x280,8) as *mut [u8; 16];
                if v54 == core::ptr::null_mut__ {
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x280);
// label_103ad4af4:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x260);
                  break;
                }
                v77._8_8_ = 1;
                v77._0_8_ = 1;
                *v54 = v77._0_16_;
                *(v54[1] as *mut u64) = 1;
                *(&mut v54[0x27][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v106 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
                v62 = v46;
                if v106 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a58 */ panic!("kuna: unstructured goto to label_103ad4a58");
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x260,8) as *mut [u8; 16];
                if v66 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4af4 */ panic!("kuna: unstructured goto to label_103ad4af4");
                }
                v78._8_8_ = 1;
                v78._0_8_ = 1;
                *v66 = v78._0_16_;
                *(v66[1] as *mut u64) = 1;
                *(&mut v66[0x25][8] as *mut u64) = 0;
                *v106 = v78._0_16_;
                *(v106[1] as *mut u64) = 0;
                *(&mut v106[1][8] as *mut *mut [u8; 16]) = v66;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
                if v55 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a28 */ panic!("kuna: unstructured goto to label_103ad4a28");
                }
                v79._8_8_ = 1;
                v79._0_8_ = 1;
                *v55 = v79._0_16_;
                *(v55[1] as *mut u64) = 1;
                *(&mut v55[7][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut [u8; 16];
                if v56 == core::ptr::null_mut__ {
// label_103ad4a10:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x240);
                  v66 = a10;
                  v68 = v69;
                  a8 = v42;
// label_103ad4a1c:
                  v42 = a8;
                  a10 = v66;
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
                  /* kuna: unstructured goto to label_103ad4a28 */ panic!("kuna: unstructured goto to label_103ad4a28");
                }
                v80._8_8_ = 1;
                v80._0_8_ = 1;
                *v56 = v80._0_16_;
                *(v56[1] as *mut u64) = 1;
                *(&mut v56[0x23][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut [u8; 16];
                if v57 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a10 */ panic!("kuna: unstructured goto to label_103ad4a10");
                }
                v81._8_8_ = 1;
                v81._0_8_ = 1;
                *v57 = v81._0_16_;
                *(v57[1] as *mut u64) = 1;
                *(&mut v57[0x23][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
                if v58 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a28 */ panic!("kuna: unstructured goto to label_103ad4a28");
                }
                v82._8_8_ = 1;
                v82._0_8_ = 1;
                *v58 = v82._0_16_;
                *(v58[1] as *mut u64) = 1;
                *(&mut v58[6][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut [u8; 16];
                if v59 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a10 */ panic!("kuna: unstructured goto to label_103ad4a10");
                }
                v83._8_8_ = 1;
                v83._0_8_ = 1;
                *v59 = v83._0_16_;
                *(v59[1] as *mut u64) = 1;
                *(&mut v59[0x23][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut [u8; 16];
                if v60 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a10 */ panic!("kuna: unstructured goto to label_103ad4a10");
                }
                v84._8_8_ = 1;
                v84._0_8_ = 1;
                *v60 = v84._0_16_;
                *(v60[1] as *mut u64) = 1;
                *(&mut v60[0x23][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
                v66 = a10;
                if v61 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a1c */ panic!("kuna: unstructured goto to label_103ad4a1c");
                }
                *v61 = 1;
                v61[1] = 1;
                v61[2] = 0;
                v6._8_8_ = v109;
                v6._0_8_ = v108;
                *(&mut v61[3] as *mut [u8; 16]) = v6._0_16_;
                *(&mut v61[5] as *mut [u8; 16]) = v107._0_16_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
                v49 = v61;
                if v62 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a1c */ panic!("kuna: unstructured goto to label_103ad4a1c");
                }
                *(*v62 as *mut u64) = 1;
                *(&mut (*v62)[8] as *mut u64) = 1;
                *(v62[1] as *mut u64) = 0;
                v7._8_8_ = v109;
                v7._0_8_ = v108;
                *(&mut v62[1][8] as *mut [u8; 16]) = v7._0_16_;
                *(&mut v62[2][8] as *mut [u8; 16]) = v107._0_16_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut [u8; 16];
                v70 = v62;
                if v42 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a1c */ panic!("kuna: unstructured goto to label_103ad4a1c");
                }
                *(*v42 as *mut u64) = 1;
                *(&mut (*v42)[8] as *mut u64) = 1;
                *(v42[1] as *mut u64) = 0;
                v8._8_8_ = v109;
                v8._0_8_ = v108;
                *(&mut v42[1][8] as *mut [u8; 16]) = v8._0_16_;
                *(&mut v42[2][8] as *mut [u8; 16]) = v107._0_16_;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
                if v66 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103ad4a28 */ panic!("kuna: unstructured goto to label_103ad4a28");
                }
                v85._8_8_ = 1;
                v85._0_8_ = 1;
                *v66 = v85._0_16_;
                *(v66[1] as *mut u64) = 1;
                *(&mut v66[6][8] as *mut u64) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x198,8) as *mut [u8; 16];
                a3 = v71;
                if v63 != core::ptr::null_mut__ {
                  v86._8_8_ = 1;
                  v86._0_8_ = 1;
                  *v63 = v86._0_16_;
                  *(v63[1] as *mut u64) = 2;
                  v63[1][8] = 0;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v69 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
                  a3 = v44;
                  if v69 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_103ad4a34 */ panic!("kuna: unstructured goto to label_103ad4a34");
                  }
                  v92._8_8_ = 1;
                  v92._0_8_ = 1;
                  v9._8_8_ = v109;
                  v9._0_8_ = v108;
                  *v69 = v92._0_16_;
                  v69[1] = v9._0_16_;
                  v69[2] = v107._0_16_;
                  v95 = if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(v71) != 0 { __RINvMs0_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB6_19ComposerPlaceholder5plainReEB8_(___for_mentions____for_commands__and___for_inline_terminals_nSecretcomment_avatar_group_subagent___subagent__,0x3a) } else { 0 }; // branch-flip
                  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(&mut v22,v71);
                  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8presence(v29,v71);
                  v64 = dat_109754c58;
                  *(v43[0x45] as *mut *mut [u8; 16]) = dat_109754c50;
                  *((v43[0x45] as i64 + 8) as *mut *mut [u8; 16]) = v64;
                  v43[0x46] = dat_109754c60;
                  v43[0x47] = v29._0_16_;
                  v210 = v187._0_8_;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
                  if v64 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_103ad4a58 */ panic!("kuna: unstructured goto to label_103ad4a58");
                  }
                  v87._8_8_ = 1;
                  v87._0_8_ = 1;
                  *v64 = v87._0_16_;
                  *(v64[1] as *mut *mut [u8; 16]) = core::ptr::null_mut__;
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut [u8; 16];
                  if v43 != core::ptr::null_mut__ {
                    v88._8_8_ = 1;
                    v88._0_8_ = 1;
                    *v43 = v88._0_16_;
                    *(v43[1] as *mut u64) = 1;
                    *(&mut v43[0x23][8] as *mut u64) = 0;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x240,8) as *mut u64;
                    v71 = v43;
                    if v65 != core::ptr::null_mut__ {
                      v21 = a15;
                      v20 = a14;
                      v19 = a13;
                      v90 = a12;
                      v89 = a11;
                      *v65 = 1;
                      v65[1] = 1;
                      v65[2] = 1;
                      v65[0x47] = 0;
                      memcpy(a0,&mut v28,0x1420);
                      *((a0 as i64 + 0x21f8) as *mut u64) = v39;
                      *((a0 as i64 + 0x2200) as *mut u64) = v174;
                      *((a0 as i64 + 0x2208) as *mut u64) = v175;
                      *((a0 as i64 + 0x2210) as *mut u64) = v176;
                      *((a0 as i64 + 0x2218) as *mut u64) = v40;
                      *((a0 as i64 + 0x2220) as *mut u64) = v171;
                      *((a0 as i64 + 0x2228) as *mut u64) = v172;
                      *((a0 as i64 + 0x2230) as *mut u64) = v173;
                      v70 = *((*a4 as i64 + 8) as *mut *mut [u8; 16]);
                      v93 = *(a4[1] as *mut *mut [u8; 16]);
                      v94 = *((a4[1] as i64 + 8) as *mut *mut [u8; 16]);
                      *((a0 as i64 + 0x17e0) as *mut *mut [u8; 16]) = *(*a4 as *mut *mut [u8; 16]);
                      *((a0 as i64 + 0x17e8) as *mut *mut [u8; 16]) = v70;
                      *((a0 as i64 + 0x17f0) as *mut *mut [u8; 16]) = v93;
                      *((a0 as i64 + 0x17f8) as *mut *mut [u8; 16]) = v94;
                      v93 = *(*v98 as *mut *mut [u8; 16]);
                      v94 = *((*v98 as i64 + 8) as *mut *mut [u8; 16]);
                      v70 = *((v98[1] as i64 + 8) as *mut *mut [u8; 16]);
                      *((a0 as i64 + 0x1810) as *mut *mut [u8; 16]) = *(v98[1] as *mut *mut [u8; 16]);
                      *((a0 as i64 + 0x1818) as *mut *mut [u8; 16]) = v70;
                      *((a0 as i64 + 0x21f0) as *mut *mut [u8; 16]) = v45;
                      *((a0 as i64 + 0x2238) as *mut *mut [u8; 16]) = v101;
                      *((a0 as i64 + 0x2240) as *mut u64) = v89;
                      *((a0 as i64 + 0x1800) as *mut *mut [u8; 16]) = v93;
                      *((a0 as i64 + 0x1808) as *mut *mut [u8; 16]) = v94;
                      *((a0 as i64 + 0x2248) as *mut *mut [u8; 16]) = a6;
                      *((a0 as i64 + 0x2358) as *mut i32) = SUB164(a2._0_16_,0);
                      *((a0 as i64 + 0x235c) as *mut i32) = SUB164(a1._0_16_,0);
                      *((a0 as i64 + 0x2360) as *mut i32) = SUB164(v15._0_16_,0);
                      *((a0 as i64 + 0x2250) as *mut *mut *mut [u8; 16]) = v51;
                      *((a0 as i64 + 0x2258) as *mut u64) = v104._0_8_;
                      *((a0 as i64 + 0x2260) as *mut *mut [u8; 16]) = v68;
                      *((a0 as i64 + 0x1960) as *mut u64) = 0;
                      *((a0 as i64 + 0x1968) as *mut u64) = 0;
                      *((a0 as i64 + 0x1970) as *mut u64) = 8;
                      *((a0 as i64 + 0x1978) as *mut u64) = 0;
                      *((a0 as i64 + 0x1980) as *mut *mut [u8; 16]) = a10;
                      *((a0 as i64 + 0x1988) as *mut *mut [u8; 16]) = v44;
                      *((a0 as i64 + 0x2268) as *mut *mut [u8; 16]) = v97;
                      *((a0 as i64 + 0x2270) as *mut *mut [u8; 16]) = v100;
                      v70 = a9[1];
                      v44 = a9[2];
                      v45 = a9[3];
                      *((a0 as i64 + 0x1820) as *mut *mut [u8; 16]) = *a9;
                      *((a0 as i64 + 0x1828) as *mut *mut [u8; 16]) = v70;
                      *((a0 as i64 + 0x1830) as *mut *mut [u8; 16]) = v44;
                      *((a0 as i64 + 0x1838) as *mut *mut [u8; 16]) = v45;
                      *((a0 as i64 + 0x2278) as *mut *mut [u8; 16]) = v46;
                      *((a0 as i64 + 0x1850) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x1858) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x1840) as *mut u64) = v108;
                      *((a0 as i64 + 0x1848) as *mut u64) = v109;
                      *((a0 as i64 + 0x1870) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x1878) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x1860) as *mut u64) = v108;
                      *((a0 as i64 + 0x1868) as *mut u64) = v109;
                      *((a0 as i64 + 0x2280) as *mut *mut [u8; 16]) = v52;
                      *((a0 as i64 + 0x1890) as *mut u64) = v134._0_8_;
                      *((a0 as i64 + 0x1898) as *mut u64) = v134._8_8_;
                      *((a0 as i64 + 0x1880) as *mut u64) = v133._0_8_;
                      *((a0 as i64 + 0x1888) as *mut u64) = v133._8_8_;
                      *((a0 as i64 + 0x2288) as *mut *mut [u8; 16]) = v53;
                      *((a0 as i64 + 0x18a0) as *mut u64) = v108;
                      *((a0 as i64 + 0x18a8) as *mut u64) = v109;
                      *((a0 as i64 + 0x18b0) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x18b8) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x18d0) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x18d8) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x18c0) as *mut u64) = v108;
                      *((a0 as i64 + 0x18c8) as *mut u64) = v109;
                      *((a0 as i64 + 0x2290) as *mut *mut [u8; 16]) = v54;
                      *((a0 as i64 + 0x18f0) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x18f8) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x18e0) as *mut u64) = v108;
                      *((a0 as i64 + 0x18e8) as *mut u64) = v109;
                      *((a0 as i64 + 0x17c0) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x1420) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x171c) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x2366) as *mut u8) = 2;
                      *((a0 as i64 + 0x1a10) as *mut u32) = 0;
                      *((a0 as i64 + 0x2298) as *mut *mut [u8; 16]) = v106;
                      *((a0 as i64 + 0x22a0) as *mut *mut [u8; 16]) = v55;
                      *((a0 as i64 + 0x22a8) as *mut *mut [u8; 16]) = v56;
                      *((a0 as i64 + 0x22b0) as *mut *mut [u8; 16]) = v57;
                      *((a0 as i64 + 0x22b8) as *mut *mut [u8; 16]) = v58;
                      *((a0 as i64 + 0x22c0) as *mut *mut [u8; 16]) = v59;
                      *((a0 as i64 + 0x22c8) as *mut *mut [u8; 16]) = v60;
                      *((a0 as i64 + 0x22d0) as *mut *mut u64) = v61;
                      *((a0 as i64 + 0x22d8) as *mut *mut [u8; 16]) = v62;
                      *((a0 as i64 + 0x22e0) as *mut *mut u64) = v96;
                      *((a0 as i64 + 0x22e8) as *mut *mut [u8; 16]) = v42;
                      memcpy((a0 as i64 + 0x1ed0) as *mut (),v32,0x188);
                      *((a0 as i64 + 0x1730) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x14a0) as *mut u8) = a8 as u8;
                      *((a0 as i64 + 0x14e1) as *mut u64) = v144._0_8_;
                      *((a0 as i64 + 0x14e9) as *mut u64) = v144._8_8_;
                      *((a0 as i64 + 0x14f1) as *mut u64) = v145;
                      *((a0 as i64 + 0x14f9) as *mut u64) = v146;
                      *((a0 as i64 + 0x1501) as *mut u64) = v147;
                      *((a0 as i64 + 0x1509) as *mut u64) = CONCAT17(v149,v148);
                      *((a0 as i64 + 0x1510) as *mut u64) = CONCAT71(v150,v149);
                      *((a0 as i64 + 0x1518) as *mut *mut [u8; 16]) = v151;
                      *((a0 as i64 + 0x14a1) as *mut u64) = v136;
                      *((a0 as i64 + 0x14a9) as *mut u64) = v137;
                      *((a0 as i64 + 0x14b1) as *mut u64) = v138;
                      *((a0 as i64 + 0x14b9) as *mut u64) = v139;
                      *((a0 as i64 + 0x14c1) as *mut u64) = v140;
                      *((a0 as i64 + 0x14c9) as *mut u64) = v141;
                      *((a0 as i64 + 0x14d1) as *mut u64) = v142;
                      *((a0 as i64 + 0x14d9) as *mut u64) = v143;
                      *((a0 as i64 + 0x22f0) as *mut *mut [u8; 16]) = v66;
                      *((a0 as i64 + 0x1900) as *mut u64) = v108;
                      *((a0 as i64 + 0x1908) as *mut u64) = v109;
                      *((a0 as i64 + 0x1910) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x1918) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x22f8) as *mut *mut [u8; 16]) = v63;
                      *((a0 as i64 + 0x2300) as *mut *mut [u8; 16]) = v99;
                      *((a0 as i64 + 0x1920) as *mut u64) = v108;
                      *((a0 as i64 + 0x1928) as *mut u64) = v109;
                      *((a0 as i64 + 0x1930) as *mut u64) = v107._0_8_;
                      *((a0 as i64 + 0x1938) as *mut u64) = v107._8_8_;
                      *((a0 as i64 + 0x2308) as *mut *mut [u8; 16]) = v69;
                      *((a0 as i64 + 0x2060) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x1520) as *mut u8) = v4;
                      *((a0 as i64 + 0x1541) as *mut u64) = v158._0_8_;
                      *((a0 as i64 + 0x1549) as *mut u64) = v158._8_8_;
                      *((a0 as i64 + 0x1551) as *mut u64) = v159;
                      *((a0 as i64 + 0x1559) as *mut u64) = v160;
                      *((a0 as i64 + 0x1521) as *mut u64) = v35._0_8_;
                      *((a0 as i64 + 0x1529) as *mut u64) = v35._8_8_;
                      *((a0 as i64 + 0x1531) as *mut u64) = v156;
                      *((a0 as i64 + 0x1539) as *mut u64) = v157;
                      *((a0 as i64 + 0x1590) as *mut u64) = CONCAT71(v168,v167);
                      *((a0 as i64 + 0x1598) as *mut u64) = v169;
                      *((a0 as i64 + 0x1571) as *mut u64) = v163;
                      *((a0 as i64 + 0x1579) as *mut u64) = v164;
                      *((a0 as i64 + 0x1581) as *mut u64) = v165;
                      *((a0 as i64 + 0x1589) as *mut u64) = CONCAT17(v167,v166);
                      *((a0 as i64 + 0x1561) as *mut u64) = v161;
                      *((a0 as i64 + 0x1569) as *mut u64) = v162;
                      *((a0 as i64 + 0x15a0) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x2330) as *mut u64) = 0;
                      *((a0 as i64 + 0x2338) as *mut u64) = 0;
                      *((a0 as i64 + 0x2340) as *mut u64) = v95;
                      *((a0 as i64 + 0x2348) as *mut u64) = 0;
                      memcpy((a0 as i64 + 0x1a18) as *mut (),&mut v22,0x488);
                      v70 = v102[1];
                      v15._0_16_ = *(&mut v102[2] as *mut [u8; 16]);
                      *((a0 as i64 + 0x1940) as *mut *mut [u8; 16]) = *v102;
                      *((a0 as i64 + 0x1948) as *mut *mut [u8; 16]) = v70;
                      *((a0 as i64 + 0x1720) as *mut u8) = 0xff;
                      *((a0 as i64 + 0x2364) as *mut u16) = 0;
                      *((a0 as i64 + 0x1990) as *mut u64) = 0;
                      *((a0 as i64 + 0x2310) as *mut *mut [u8; 16]) = v64;
                      *((a0 as i64 + 0x2318) as *mut *mut [u8; 16]) = v43;
                      *((a0 as i64 + 0x19a0) as *mut u64) = v90;
                      *((a0 as i64 + 0x19a8) as *mut u64) = v19;
                      *((a0 as i64 + 0x19b0) as *mut u64) = 0;
                      *((a0 as i64 + 0x2320) as *mut *mut u64) = v65;
                      *((a0 as i64 + 0x19d0) as *mut u64) = v20;
                      *((a0 as i64 + 0x19d8) as *mut u64) = v21;
                      *((a0 as i64 + 0x1950) as *mut [u8; 16]) = v15._0_16_;
                      *((a0 as i64 + 0x2350) as *mut u64) = 0;
                      *((a0 as i64 + 0x1eb0) as *mut *mut *mut [u8; 16]) = v111;
                      *((a0 as i64 + 0x1ea0) as *mut u64) = v110._0_8_;
                      *((a0 as i64 + 0x1ea8) as *mut u64) = v110._8_8_;
                      *((a0 as i64 + 9000) as *mut *mut [u8; 16]) = v103;
                      *((a0 as i64 + 0x1eb8) as *mut u64) = v130._0_8_;
                      *((a0 as i64 + 0x1ec0) as *mut u64) = v130._8_8_;
                      *((a0 as i64 + 0x1ec8) as *mut *mut *mut [u8; 16]) = v131;
                      *((a0 as i64 + 0x16a0) as *mut u64) = v24;
                      *((a0 as i64 + 0x16a8) as *mut u64) = v112;
                      *((a0 as i64 + 0x16b0) as *mut u64) = v26;
                      *((a0 as i64 + 0x16b8) as *mut u64) = v129;
                      *((a0 as i64 + 0x16c0) as *mut u64) = v27;
                      *((a0 as i64 + 0x16c8) as *mut u64) = v132;
                      *((a0 as i64 + 0x16d0) as *mut u64) = v33;
                      *((a0 as i64 + 0x16d8) as *mut u64) = v135;
                      *((a0 as i64 + 0x19e0) as *mut *mut [u8; 16]) = v47;
                      *((a0 as i64 + 0x19e8) as *mut u64) = v105;
                      *((a0 as i64 + 0x19f0) as *mut i64) = SUB168(v10._0_16_,0);
                      *((a0 as i64 + 0x19f8) as *mut i64) = SUB168(v10._0_16_,8);
                      *((a0 as i64 + 0x1a00) as *mut *mut u64) = v48;
                      *((a0 as i64 + 0x1a08) as *mut i64) = SUB168(v13._0_16_,8);
                      *((a0 as i64 + 0x16e0) as *mut [u8; 16]) = v34._0_16_;
                      if (v36 != -1 && (v36 == 3)) {
                        (**((v152 + 0x20) as *mut *mut *const ()))(v155,v153,v154);
                      }
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v31);
                      return;
                    }
                  }
                  /* kuna: unstructured goto to label_103ad4a10 */ panic!("kuna: unstructured goto to label_103ad4a10");
                }
              }
              else {
// label_103ad4a88:
                v44 = v47;
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x168);
                v70 = v62;
                v48 = v61;
                a8 = v42;
// label_103ad4a94:
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x288);
                a10 = v66;
// label_103ad4aa0:
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
                v62 = v70;
                v61 = v48;
                v42 = a8;
// label_103ad4aac:
                v68 = v69;
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1448);
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x198);
              v66 = a10;
// label_103ad4ac4:
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(v29,v68,v51,8,8);
              v64 = v187._0_8_ as *mut [u8; 16];
            }
          }
        }
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x103ad4b04) as *mut *const ()))(); // jump-as-call
  return;
}