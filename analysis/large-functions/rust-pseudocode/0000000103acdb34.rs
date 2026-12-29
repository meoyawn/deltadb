// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103acdb34
// Symbol: __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter24sync_formatter_snapshots
// Demangled: <delta_common::thread_formatter::ThreadFormatter>::sync_formatter_snapshots

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter24sync_formatter_snapshots(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: *mut i64, mut a3: *mut u64) -> [u8; 16]
{
  let mut v1: i64; // stack - 0x1dc0 | x10 | x8 | x9
  let mut v2: u32; // s0 | w10 | w20 | w28
  let mut v3: u32; // w9
  let mut v4: u32; // w8
  let mut v5: u64; // tmp
  let mut v6: [u8; 5]; // d0 | stack - 0x19e0 | stack - 0x90 | x24 | x26
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x1930 | stack - 0x19a8 | stack - 0x19af | stack - 0x19b0 | stack - 0xce0 | x8 | x9
  let mut v8: [u8; 16]; // q0 | stack - 0x1938
  let mut v9: [u8; 16]; // q0 | stack - 0x1938
  let mut v10: [u8; 16]; // stack - 0xcfc
  let mut v11: [u8; 16]; // q0 | stack - 0xcf8
  let mut v12: *mut *const (); // pc
  let mut v13: [u8; 16]; // q0 | stack - 0x19d0 | stack - 0x1db0 | stack - 0xd00 | w19 | w8 | w9 | x8
  let mut v14: [u8; 8]; // d0 | q0 | stack - 0x1950 | stack - 0x19d0 | stack - 0x1d80 | stack - 0xd00 | w19 | w21 | w9 | x19 | x8 | x9
  let mut v15: *mut u8; // stack - 0x1d70 | x19
  let mut v16: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1c08 | x10
  let mut v17: [u8; 128]; // stack - 0x1a60 | w28
  let mut v18: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1b70 | x10
  let mut v19: *mut [u8; 16]; // d0 | stack - 0x19e0 | stack - 0xa0 | x26
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x1948 | stack - 0x194f | stack - 0x1950 | stack - 0x19d0 | stack - 0x1de0 | stack - 0x1e14 | stack - 0xd00 | w19 | w23 | w8 | w9 | x1
  let mut v21: *mut [u8; 16]; // stack - 0x19e0 | stack - 0xa0 | x0 | x1 | x22 | x26 | x27 | x28
  let mut v22: [u8; 16]; // d1 | q1 | stack - 0x19c0 | stack - 0xcf0 | x8
  let mut v23: u64; // q0 | stack - 0xcf8
  let mut v24: *mut [u8; 16]; // d0 | stack - 0x90 | x24
  let mut v25: bool; // tmpzr | w26 | zr
  let mut v26: *mut *mut *mut *mut *mut i64; // tmp_ldxn | x8
  let mut v27: *mut [u8; 16]; // d0 | stack - 0x19e0 | stack - 0x90 | stack - 0xa0 | x0 | x1 | x22 | x24 | x26 | x27
  let mut v28: *mut (); // x0
  let mut v29: *mut i64; // x0 | x10 | x19 | x25
  let mut v30: *mut [u8; 16]; // stack - 0x1d78 | stack - 0xa0 | x0 | x10 | x12 | x19 | x20 | x22 | x28
  let mut v31: *mut [u8; 16]; // d0 | stack - 0x19e0 | stack - 0x1d78 | stack - 0x1db0 | stack - 0x1de0 | stack - 0x88 | stack - 0xa0 | x0 | x10 | x11 | x12 | x20 | x21 | x22 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v32: *mut [u8; 16]; // stack - 0x1940 | stack - 0x1db0 | stack - 0xd00 | x0 | x1 | x11 | x21 | x27 | x8 | x9
  let mut v33: *mut u64; // stack - 0x1da0 | x0 | x10 | x9
  let mut v34: [u8; 16]; // x19 | x1:x0 | x20
  let mut v35: *mut (); // x1
  let mut v36: u64; // d0 | stack - 0x19d8 | stack - 0x1d98 | stack - 0x1da0 | stack - 0x1da8 | stack - 0x98 | x1 | x10 | x11 | x12 | x20 | x24 | x26 | x27 | x8 | x9
  let mut v37: u64; // stack - 0x19d8 | stack - 0x1af0 | stack - 0x1b68 | stack - 0x1b78 | stack - 0x1c00 | stack - 0x98 | x0 | x10 | x11 | x2 | x23 | x24 | x26 | x27 | x28 | x8 | x9
  let mut v38: u32; // stack - 0x1d80 | w19 | w25 | w27 | w8 | w9
  let mut v39: *mut i64; // stack - 0x1df0 | stack - 0x1e08 | stack - 0xd00 | x0 | x19 | x22 | x23 | x8 | x9
  let mut v40: i64; // stack - 0x1dd8 | stack - 0x1de8 | tmp_ldxn | x11 | x19 | x22 | x8 | x9
  let mut v41: *mut i64; // stack - 0x1dd8 | x10 | x19 | x21 | x22 | x26 | x28 | x8
  let mut v42: i64; // stack - 0x1dc0 | x10 | x19 | x20 | x24 | x25 | x8
  let mut v43: *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v44: u64; // q0 | stack - 0x1da0 | stack - 0x1da8 | stack - 0xcf8 | x10 | x12 | x27 | x8 | x9
  let mut v45: *mut u64; // stack - 0x1d90 | x8
  let mut v46: [u8; 8]; // stack - 0xd00 | x19 | x8
  let mut v47: *mut u64; // x8
  let mut v48: u8; // b8 | d8 | h8 | s8 | stack - 0x18f0 | stack - 0x1970 | stack - 0x1db0 | stack - 0x1dd0 | stack - 0x1df8 | w14 | w23 | w24 | w27 | w8 | w9
  let mut v49: u8; // b8 | d8 | h8 | s8 | w9
  let mut v50: i64; // d0 | x20 | x22 | x23 | x9
  let mut v51: *mut *mut *mut *mut *mut *mut i64; // x9
  let mut v52: *mut *mut *mut *mut *mut *mut i64; // x9
  let mut v53: *mut i64; // stack - 0x1dd8 | x10 | x22
  let mut v54: *mut [u8; 16]; // x0 | x10 | x19 | x20 | x22 | x25 | x28 | x8
  let mut v55: i64; // stack - 0x1980 | stack - 0x1da8 | x19 | x20 | x9
  let mut v56: i64; // stack - 0x1dd0 | stack - 0x1de0 | x10 | x21 | x8 | x9
  let mut v57: u64; // q0 | stack - 0x1de8 | stack - 0x1e00 | x0 | x2 | x20 | x22 | x8
  let mut v58: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1c08 | x10 | x22
  let mut v59: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1b70 | x10 | x22
  let mut v60: u64; // x22
  let mut v61: i64; // stack - 0x1978 | stack - 0x1da0 | stack - 0x1df8 | x10 | x23 | x8 | x9
  let mut v62: *mut *mut *mut *mut *mut *mut *mut i64; // x24
  let mut v63: i64; // d0 | stack - 0x1900 | stack - 0x1d68 | stack - 0x1d80 | stack - 0x1da0 | stack - 0x1dd8 | stack - 0x1e10 | tmp_ldxn | x1 | x10 | x22 | x24 | x25 | x26 | x8 | x9
  let mut v64: *mut i32; // x26
  let mut v65: *mut i32; // x26
  let mut v66: *mut u64; // stack - 0x1da8 | x26 | x27 | x8 | x9
  let mut v67: *mut i64; // stack - 0x1df0 | stack - 0x1e08 | x0 | x26 | x8 | x9
  let mut v68: *mut u8; // x21 | x26 | x28 | x8
  let mut v69: *mut i64; // stack - 0x1db0 | stack - 0x1dd8 | x10 | x21 | x22 | x26
  let mut v70: *mut i32; // x27
  let mut v71: *mut i32; // x27
  let mut v72: *mut u64; // stack - 0x1da8 | x27 | x9
  let mut v73: i64; // stack - 0x18f8 | stack - 0x1d38 | stack - 0x1da8 | stack - 0x1dc0 | stack - 0x1dd0 | x10 | x25 | x28 | x8 | x9
  let mut v74: *mut u8; // x21 | x28
  let mut v75: [u8; 16]; // d0 | q0 | q3 | ram 0x109763ea0 | stack - 0x1950 | stack - 0x1dc0 | stack - 0xc91 | stack - 0xd00
  let mut v76: [u8; 16]; // d0 | q0 | q1 | ram 0x109763eb0 | stack - 0x1dd0
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: u8; // h0 | stack - 0x1950 | stack - 0x19d0 | stack - 0x1a60 | w19 | w23 | w28 | w8
  let mut v81: u8; // s0 | stack - 0x194f | stack - 0x19cf | stack - 0x1db0 | stack - 0x1de0 | stack - 0x1e14 | w8 | w9
  let mut v82: u8; // s0 | stack - 0x18d8 | stack - 0x1958 | stack - 0x1d80 | w28 | w9
  let mut v83: u64; // d1 | stack - 0xcf0
  let mut v84: u64; // q1 | stack - 0xce8
  let mut v85: [u8; 16]; // b8 | d8 | h8 | q0 | q2 | q8 | s8 | stack - 0xca0 | w9 | x1:x0
  let mut v86: u32; // s9 | stack - 0x1d80 | stack - 0xd00 | w19 | w21 | w9
  let mut v87: u64; // d0 | d9 | stack - 0x19b0 | stack - 0xce0 | stack - 0xd00 | x1 | x19 | x8
  let mut v88: u8; // h9
  let mut v89: u8; // s9
  let mut v90: u8; // s9
  let mut v91: u8; // d9
  let mut v92: u8; // d9
  let mut v93: u8; // d9
  let mut v94: u8; // d9
  let mut v95: u64; // d1 | stack - 0x1dc0
  let mut v96: u64; // q1 | stack - 0x1db8
  let mut v97: i64; // stack - 0x1d98 | stack - 0x1db0 | x10 | x26 | x8 | x9
  let mut v98: *mut [u8; 16]; // stack - 0x1d78 | stack - 0xa0 | x0 | x10 | x12 | x20 | x27 | x28
  let mut v99: i64; // stack - 0x1d68 | stack - 0xd00 | x1 | x8
  let mut v100: i64; // stack - 0x1d60 | x8 | x9
  let mut v101: i64; // stack - 0x1d38 | stack - 0xcf0 | x10 | x8
  let mut v102: i64; // stack - 0x1d30 | x11 | x8 | x9
  let mut v103: u64; // stack - 0x1c00 | x11
  let mut v104: u64; // stack - 0x1b78 | x9
  let mut v105: u64; // stack - 0x1b68 | x11
  let mut v106: u64; // stack - 0x1af0 | x9
  let mut v107: u64; // stack - 0x19d8 | stack - 0x98 | x24 | x9
  let mut v108: u8; // stack - 0x19b0 | w8
  let mut v109: [u8; 7]; // stack - 0x19af
  let mut v110: u64; // stack - 0x19a8
  let mut v111: [u8; 16]; // q1 | stack - 0x19a0
  let mut v112: u64; // d0 | stack - 0x1990
  let mut v113: u64; // q0 | stack - 0x1988
  let mut v114: i64; // d1 | stack - 0x1980 | stack - 0x1da8 | x9
  let mut v115: i64; // q1 | stack - 0x1978 | stack - 0x1da0 | x10 | x9
  let mut v116: u8; // stack - 0x1970 | stack - 0x1df8 | w14 | w23
  let mut v117: [u8; 7]; // stack - 0x196f
  let mut v118: u8; // stack - 0x1968
  let mut v119: [u8; 7]; // stack - 0x1967
  let mut v120: u8; // stack - 0x1960
  let mut v121: i32; // stack - 0x195f | w12
  let mut v122: [u8; 3]; // stack - 0x195b
  let mut v123: u8; // stack - 0x1958 | stack - 0x1d80 | w9
  let mut v124: [u8; 7]; // stack - 0x1957
  let mut v125: *mut [u8; 16]; // d0 | d1 | stack - 0x1940 | stack - 0xcf0 | x21 | x8
  let mut v126: u64; // q0 | q1 | stack - 0x1938 | stack - 0x19b8 | stack - 0xce8
  let mut v127: [u8; 16]; // q0 | q1 | stack - 0x1920 | stack - 0x19a0
  let mut v128: u64; // d0 | stack - 0x1910 | stack - 0x1990 | stack - 0xcc0
  let mut v129: u64; // q0 | stack - 0x1908 | stack - 0x1988 | stack - 0xcb8
  let mut v130: i64; // d0 | d1 | stack - 0x1900 | stack - 0x1980 | stack - 0x1dd8 | stack - 0x1e10 | x8 | x9
  let mut v131: i64; // q0 | q1 | stack - 0x18f8 | stack - 0x1978 | stack - 0x1da8 | stack - 0x1dc0 | x10 | x8
  let mut v132: u8; // stack - 0x18f0 | stack - 0x1970 | stack - 0x1db0 | stack - 0x1dd0 | w8 | w9
  let mut v133: [u8; 7]; // stack - 0x18ef | stack - 0x196f
  let mut v134: u8; // stack - 0x18e8 | stack - 0x1968
  let mut v135: [u8; 7]; // stack - 0x18e7 | stack - 0x1967
  let mut v136: u8; // stack - 0x18e0 | stack - 0x1960
  let mut v137: i32; // stack - 0x18df | stack - 0x195f | w13
  let mut v138: [u8; 3]; // stack - 0x18db | stack - 0x195b
  let mut v139: u64; // q0 | q1 | stack - 0x18d8 | stack - 0xc88 | w28
  let mut v140: u64; // stack - 0x1070
  let mut v141: [u8; 16]; // d1 | q1 | stack - 0x1938 | stack - 0x19c0 | stack - 0x1d38 | stack - 0xce8 | stack - 0xcf0 | w8 | x10 | x11 | x24 | x8
  let mut v142: [u8; 16]; // d2 | q0 | q2 | stack - 0x1930 | stack - 0x19b0 | stack - 0xce0 | x8 | x9
  let mut v143: [u8; 16]; // d3 | q1 | q3 | stack - 0x1920 | stack - 0xcd0
  let mut v144: [u8; 16]; // d0 | q0 | stack - 0x1908 | stack - 0x1910 | stack - 0xcb8 | stack - 0xcc0
  let mut v145: i64; // d1 | stack - 0x1900 | stack - 0x1dd8 | stack - 0x1e10 | stack - 0xcb0 | x8 | x9
  let mut v146: i64; // q1 | stack - 0x18f8 | stack - 0x1da8 | stack - 0x1dc0 | stack - 0xca8 | x10 | x8
  let mut v147: u64; // d0 | d2 | stack - 0xca0
  let mut v148: [u8; 7]; // stack - 0xc98
  let mut v149: u8; // stack - 0xc91
  let mut v150: [u8; 7]; // stack - 0xc90
  let mut v151: u8; // stack - 0xc89
  let mut v152: [u8; 7]; // stack - 0xc88
  let mut v153: u8; // stack - 0xc81
  let mut v154: u64; // stack - 0x19d8 | stack - 0x98 | x2 | x24 | x26 | x28 | x9
  let mut v155: *mut [u8; 16]; // stack - 0x1d78 | stack - 0x88 | stack - 0xa0 | x0 | x10 | x12 | x20 | x27 | x28
  
  v140 = 0;
  v98 = &mut a0[0x152];
  v39 = *(a0[0x233] as *mut *mut i64);
  v57 = *a3;
  v85._0_16_ = __RNvNtCsl6pDUPZQ0oq_5theme23theme_settings_provider14theme_settings(v57);
  v27 = (**((SUB168(v85._0_16_,8) + 0x20) as *mut *mut *const ()))(SUB168(v85._0_16_,0),v57) as *mut [u8; 16];
  v54 = &mut a0[0x16f];
  if (a0[0x171][0xc] == 0xff || (__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v54,v27) == 0)) {
// label_103acdcb0:
    v25 = 1;
    /* kuna: unstructured goto to label_103acdcb4 */ panic!("kuna: unstructured goto to label_103acdcb4");
  }
  v40 = *(&mut a0[0x170][8] as *mut i64);
  v50 = *((v27[1] as i64 + 8) as *mut i64);
  if v40 != v50 {
    v63 = *((v40 + 0x20) as *mut i64);
    if v63 != *((v50 + 0x20) as *mut i64) {
      /* kuna: unstructured goto to label_103acdcb0 */ panic!("kuna: unstructured goto to label_103acdcb0");
    }
    if v63 != 0 {
      v64 = (*((v50 + 0x18) as *mut i64) + 0x18) as *mut i32;
      v70 = (*((v40 + 0x18) as *mut i64) + 0x18) as *mut i32;
      loop {
        v37 = *(&mut v70[-2] as *mut u64);
        if (v37 != *(&mut v64[-2] as *mut u64) || (v35 = *(&mut v64[-4] as *mut *mut ()), v28 = *(&mut v70[-4] as *mut *mut ()), memcmp(v28,v35,v37) != 0)) {
          /* kuna: unstructured goto to label_103acf6c4 */ panic!("kuna: unstructured goto to label_103acf6c4");
        }
        v71 = &mut v70[8];
        v65 = &mut v64[8];
        if *v70 != *v64 {
          /* kuna: unstructured goto to label_103acf6c4 */ panic!("kuna: unstructured goto to label_103acf6c4");
        }
        v63 -= 1;
        v64 = v65;
        v70 = v71;
        if !(v63 != 0) {
          break;
        }
      }
    }
  }
  v40 = *(a0[0x171] as *mut i64);
  v50 = *(v27[2] as *mut i64);
  if v40 != 0 { // branch-flip
    if v50 != 0 {
      if v40 != v50 {
        v63 = *((v40 + 0x20) as *mut i64);
        if v63 != *((v50 + 0x20) as *mut i64) {
          /* kuna: unstructured goto to label_103acf6c4 */ panic!("kuna: unstructured goto to label_103acf6c4");
        }
        if v63 != 0 {
          v66 = (*((v50 + 0x18) as *mut i64) + 0x10) as *mut u64;
          v72 = (*((v40 + 0x18) as *mut i64) + 0x10) as *mut u64;
          loop {
            v37 = *v72;
            if (v37 != *v66 || (v35 = v66[-1] as *mut (), v28 = v72[-1] as *mut (), memcmp(v28,v35,v37) != 0)) {
              /* kuna: unstructured goto to label_103acf6c4 */ panic!("kuna: unstructured goto to label_103acf6c4");
            }
            v66 = &mut v66[3];
            v72 = &mut v72[3];
            v63 -= 1;
            if !(v63 != 0) {
              break;
            }
          }
        }
      }
// label_103acf69c:
      if *(&mut a0[0x171][8] as *mut f32) == *((v27[2] as i64 + 8) as *mut f32) {
        v25 = a0[0x171][0xc] != *((v27[2] as i64 + 0xc) as *mut u8);
        /* kuna: unstructured goto to label_103acdcb4 */ panic!("kuna: unstructured goto to label_103acdcb4");
      }
    }
  }
  else if v50 == 0 {
    /* kuna: unstructured goto to label_103acf69c */ panic!("kuna: unstructured goto to label_103acf69c");
  }
// label_103acf6c4:
  v25 = 1;
// label_103acdcb4:
  v29 = __RNvCse8sEpx4w0MC_14delta_settings18diff_signs_enabled(*a3) as *mut i64;
  v48 = v29 as u8 ^ a0[0x236][6];
  if a0[0x236][6] == 2 {
    v48 = 1;
  }
  v85._0_16_ = __RNvNtCsl6pDUPZQ0oq_5theme23theme_settings_provider14theme_settings(*a3);
  v85._0_16_ = (**((SUB168(v85._0_16_,8) + 0x30) as *mut *mut *const ()))(SUB168(v85._0_16_,0),*a3);
  if *(a0[0x1a1] as *mut i32) == 1 {
    v30 = a0;
    if (v25 | (v39 == core::ptr::null_mut__ || v39 != a2) | v25 ^ v48 | (*(&mut a0[0x1a1][4] as *mut f32) != SUB164(v85._0_16_,0))) & 1 == 0 {
      /* kuna: unstructured goto to label_103ace010 */ panic!("kuna: unstructured goto to label_103ace010");
    }
  }
  if (*v27)[0] == 0x19 {
    /* kuna: unstructured goto to label_103acf760 */ panic!("kuna: unstructured goto to label_103acf760");
  }
  v14._0_16_ = *v27;
  v39 = *((v27[1] as i64 + 8) as *mut *mut i64);
  v141._0_8_ = *(v27[1] as *mut i64);
  v40 = *v39;
  *v39 = v40 + 1;
  v31 = v98;
  v75._0_16_ = v20._0_16_;
  loop {
    v20._0_16_ = v14._0_16_;
    v14._0_16_ = v20._0_16_;
    if v40 <= -1 {
      v20._0_16_ = v75._0_16_;
      v12 = SoftwareBreakpoint(1,0x103acf784) as *mut *const (); // jump-as-call, return-dupe
      return (*v12)();
    }
    v67 = *(v27[2] as *mut *mut i64);
    if v67 != core::ptr::null_mut__ {
      v40 = *v67;
      *v67 = v40 + 1;
      if v40 < 0 {
        v20._0_16_ = v75._0_16_;
        v12 = SoftwareBreakpoint(1,0x103acf784) as *mut *const ();
        return (*v12)();
      }
    }
    v86 = *((v27[2] as i64 + 8) as *mut u32);
    v48 = *((v27[2] as i64 + 0xc) as *mut u8);
    v27 = (v48 as u64) as *mut [u8; 16];
    v125 = v141._0_8_ as *mut [u8; 16];
    v40 = *a2;
    *a2 = v40 + 1;
    v75._0_16_ = v20._0_16_;
    if v40 < 0 {
      v20._0_16_ = v75._0_16_;
      v12 = SoftwareBreakpoint(1,0x103acf784) as *mut *const ();
      return (*v12)();
    }
    v41 = *(a0[0x233] as *mut *mut i64);
    if v41 != core::ptr::null_mut__ {
      v40 = *v41;
      *v41 = v40 + -1;
      LORelease();
      if v40 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCsl6pDUPZQ0oq_5theme5ThemeE9drop_slowBI_(&mut a0[0x233]);
      }
    }
    *(a0[0x233] as *mut *mut i64) = a2;
    v14._0_16_ = v20._0_16_;
    v141._0_8_ = v125 as u64;
    if v31[0x1f][0xc] != 0xff {
      if 0x19 <= ((*v54)[0] as u8) {
        v40 = **(&mut a0[0x16f][8] as *mut *mut i64);
        **(&mut a0[0x16f][8] as *mut *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x16f][8]);
        }
      }
      v40 = **(&mut a0[0x170][8] as *mut *mut i64);
      **(&mut a0[0x170][8] as *mut *mut i64) = v40 + -1;
      LORelease();
      if v40 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtB7_3vec3VecTNtNtB7_6string6StringmEEE9drop_slowCsknDSj2gI8Pz_4gpui(&mut a0[0x170][8]);
      }
      v41 = *(a0[0x171] as *mut *mut i64);
      if v41 != core::ptr::null_mut__ {
        v40 = *v41;
        *v41 = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtB7_3vec3VecNtNtB7_6string6StringEE9drop_slowCsknDSj2gI8Pz_4gpui(&mut a0[0x171]);
        }
      }
    }
    *v54 = v14._0_16_;
    *(v54[1] as *mut u64) = v141._0_8_;
    *(&mut a0[0x170][8] as *mut *mut i64) = v39;
    *(a0[0x171] as *mut *mut i64) = v67;
    *(&mut a0[0x171][8] as *mut u32) = v86;
    v31[0x1f][0xc] = v48;
    v31[0xe4][6] = v29 as u8;
    *(a0[0x1a1] as *mut u32) = 1;
    *(&mut a0[0x1a1][4] as *mut i32) = SUB164(v85._0_16_,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
    v98 = v31; // branch-flip
    if v30 != core::ptr::null_mut__ {
      v75._8_8_ = 1;
      v75._0_8_ = 1;
      *v30 = v75._0_16_;
      *(v30[1] as *mut i64) = 1;
      *((v30[0x11] as i64 + 8) as *mut i64) = 0;
      v40 = **(a0[0x228] as *mut *mut i64) + -1;
      **(a0[0x228] as *mut *mut i64) = v40;
      if v40 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtB7_4sync3ArceENtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter21AnyToolFormatSnapshotNtNtBI_9allocator11RcAllocatorEE9drop_slowCs5yj3heXl1W2_12delta_common(&mut a0[0x228]);
        v54 = v30;
      }
      *(a0[0x228] as *mut *mut [u8; 16]) = v30;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x280,8) as *mut [u8; 16];
      v32 = a1;
      if v30 != core::ptr::null_mut__ {
        v76._8_8_ = 1;
        v76._0_8_ = 1;
        *v30 = v76._0_16_;
        *(v30[1] as *mut u64) = 1;
        *(&mut v30[0x27][8] as *mut u64) = 0;
        v40 = **(a0[0x229] as *mut *mut i64) + -1;
        **(a0[0x229] as *mut *mut i64) = v40;
        if v40 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_DG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtB2P_5range5RangejEQL2_DG0_INtB2N_5FnMutTjQL1_INtCslcihR9Z1ZAY_8document15DocumentBuilderL0_EEEp6OutputuEL2_QL1_IB4g_L0_EEEp6OutputuEL_ENtNtBI_9allocator11RcAllocatorEE9drop_slowCs5yj3heXl1W2_12delta_common(&mut a0[0x229]);
        }
        *(a0[0x229] as *mut *mut [u8; 16]) = v30;
        v39 = *(a0[0x184] as *mut *mut i64);
        v40 = *(&mut a0[0x184][8] as *mut i64);
        v50 = *v39;
        v36 = *(&mut a0[0x185][8] as *mut u64);
        v37 = 0;
        if *(&mut a0[0x187][8] as *mut i64) != 0 {
          v37 = v36 >> 1;
        }
        if *(a0[0x187] as *mut u64) < v36 - v37 {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTINtNtCshxvaOLs88l5_5alloc4sync3ArceEuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs5yj3heXl1W2_12delta_common(&mut a0[0x186],v36 - v37,&mut a0[0x188],1);
        }
        v13._0_8_ = &mut a0[0x186] as u64;
        v23 = (CONCAT17(-(0 <= v50),CONCAT16(-(b'\0' <= (((v50 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v50 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v50 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v50 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v50 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v50 as u64) >> 8) as u8)),-(b'\0' <= (v50 as u8))))))))) & 0x8080808080808080) as *mut *const ();
        v14._0_8_ = v39 as [u8; 8];
        v141._8_8_ = v39 as i64 + v40 + 1;
        v141._0_8_ = &mut v39[1] as u64;
        v15 = v13;
        __RINvMsi_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_12RawIterRangeTINtNtCshxvaOLs88l5_5alloc4sync3ArceEINtNtCs5yj3heXl1W2_12delta_common16thread_formatter14FormatterEntryNtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter16AnyToolFormatterEEE9fold_implNCINvXsG_NtB8_3mapINtB3V_4IterBV_B1v_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvXsJ_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB5y_4KeysBV_B1v_EB4o_4folduNCINvNtNtB4u_8adapters3map8map_foldRBV_BV_uNvYBV_NtNtB4w_5clone5Clone5cloneNCIB6P_BV_TBV_uEuNCINvXs8_NtB8_3setINtB8p_7HashSetBV_INtNtB4w_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB4s_7collect6ExtendBV_E6extendINtNtB6T_6cloned6ClonedB6i_EE0NCINvNvB4o_8for_each4callB89_NCINvXs1i_B3V_INtB3V_7HashMapBV_uB8Q_EIB9X_B89_E6extendINtB6R_3MapBav_B8g_EE0E0E0E0E0E0uEB1A_(v14,v36,&mut v15);
        v39 = *(a0[0x18a] as *mut *mut i64);
        v40 = *(&mut a0[0x18a][8] as *mut i64);
        v50 = *v39;
        v36 = *(&mut a0[0x18b][8] as *mut u64);
        v37 = 0;
        if *(&mut a0[0x18d][8] as *mut i64) != 0 {
          v37 = v36 >> 1;
        }
        if *(a0[0x18d] as *mut u64) < v36 - v37 {
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECsd3o7nXBhynO_6thread(&mut a0[0x18c],v36 - v37,&mut a0[0x18e],1);
        }
        v13._0_8_ = &mut a0[0x18c] as u64;
        v23 = (CONCAT17(-(0 <= v50),CONCAT16(-(b'\0' <= (((v50 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v50 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v50 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v50 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v50 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v50 as u64) >> 8) as u8)),-(b'\0' <= (v50 as u8))))))))) & 0x8080808080808080) as *mut *const ();
        v14._0_8_ = v39 as [u8; 8];
        v141._8_8_ = v39 as i64 + v40 + 1;
        v141._0_8_ = &mut v39[1] as u64;
        v15 = v13;
        __RINvMsi_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_12RawIterRangeTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs5yj3heXl1W2_12delta_common16thread_formatter14FormatterEntryNtB1R_20NativeShellFormatterEEE9fold_implNCINvXsG_NtB8_3mapINtB3H_4IterBV_B1O_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvXsJ_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB5k_4KeysBV_B1O_EB4a_4folduNCINvNtNtB4g_8adapters3map8map_foldRBV_BV_uNvYBV_NtNtB4i_5clone5Clone5cloneNCIB6B_BV_TBV_uEuNCINvXs8_NtB8_3setINtB8b_7HashSetBV_INtNtB4i_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB4e_7collect6ExtendBV_E6extendINtNtB6F_6cloned6ClonedB64_EE0NCINvNvB4a_8for_each4callB7V_NCINvXs1i_B3H_INtB3H_7HashMapBV_uB8C_EIB9J_B7V_E6extendINtB6D_3MapBah_B82_EE0E0E0E0E0E0uEB1T_(v14,v36,&mut v15);
        v30 = a0;
// label_103ace010:
        __RNvMs0_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_17TranscriptChanges7consume(&mut v15,&mut v30[0x225]);
        v23 = (v99 + v100 * 0x80) as *mut *const ();
        v14._0_8_ = v99 as [u8; 8];
        v141._8_8_ = v101 + v102 * 0x80;
        v141._0_8_ = v101;
        if __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chainINtB5_5ChainINtNtNtBb_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEB10_ENtNtNtB9_6traits8iterator8Iterator8try_folduNCINvNvB2p_3any5checkRB1q_NCNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB3F_15ThreadFormatter24sync_formatter_snapshotss1_0E0INtNtNtBb_3ops12control_flow11ControlFlowuEEB3H_(v14,&mut v30[0x229][8]) & 1 != 0 {
          v54 = *(&mut v30[0x229][8] as *mut *mut [u8; 16]);
          if *(*v54 as *mut i64) != 1 { // branch-flip
            v27 = __RNvMsd_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_NtNtCs8Xwf1g8Uyxg_8tools_ui25external_edits_navigation23ExternalEditsNavigationENtNtB1j_9allocator11RcAllocatorEEE17clone_from_ref_inCs5yj3heXl1W2_12delta_common(&mut v54[1]) as *mut [u8; 16];
            v40 = *(*v54 as *mut i64) + -1;
            *(*v54 as *mut i64) = v40;
            v54 = v27;
            if v40 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBv_NtNtCs8Xwf1g8Uyxg_8tools_ui25external_edits_navigation23ExternalEditsNavigationENtNtB1j_9allocator11RcAllocatorEEE9drop_slowCs5yj3heXl1W2_12delta_common(&mut v30[0x229][8]);
            }
          }
          else {
            if *(&mut (*v54)[8] as *mut i64) == 1 {
              /* kuna: unstructured goto to label_103ace110 */ panic!("kuna: unstructured goto to label_103ace110");
            }
            v85._0_16_ = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,0x10);
            v27 = SUB168(v85._0_16_,8);
            a2 = SUB168(v85._0_16_,0);
            v85._0_16_ = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,0x10);
            v31 = SUB168(v85._0_16_,0);
            if SUB168(v85._0_16_,8) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v85._0_16_,8),v31) as *mut [u8; 16];
            }
            if v31 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(a2,v27); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            *(*v31 as *mut u64) = 1;
            *(&mut (*v31)[8] as *mut u64) = 1;
            v57 = *(&mut v54[1][8] as *mut u64);
            *(v31[1] as *mut u64) = *(v54[1] as *mut u64);
            *(&mut v31[1][8] as *mut u64) = v57;
            v77._0_8_ = *(*v54 as *mut i64) + -1;
            v77._8_8_ = *(&mut (*v54)[8] as *mut i64) + -1;
            *v54 = v77._0_16_;
            v54 = v31;
          }
          *(&mut v30[0x229][8] as *mut *mut [u8; 16]) = v54;
// label_103ace110:
          v40 = v99 + v100 * 0x80;
          v50 = v101 + v102 * 0x80;
          v63 = v99;
          v73 = v101;
// label_103ace12c:
          if (v63 != 0 && (v63 != v40)) {
            v42 = v63 + 0x80;
            v39 = __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCs8Xwf1g8Uyxg_8tools_ui25external_edits_navigation23ExternalEditsNavigationENtNtB7_9allocator11RcAllocatorE6removeCs5yj3heXl1W2_12delta_common(&mut v54[1][8],v63) as *mut i64;
            v14._0_8_ = v39 as [u8; 8];
            v63 = v42;
          }
          else {
            if v73 == v50 {
              /* kuna: unstructured goto to label_103ace198 */ panic!("kuna: unstructured goto to label_103ace198");
            }
            v42 = v73 + 0x80;
            v39 = __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCs8Xwf1g8Uyxg_8tools_ui25external_edits_navigation23ExternalEditsNavigationENtNtB7_9allocator11RcAllocatorE6removeCs5yj3heXl1W2_12delta_common(&mut v54[1][8],v73) as *mut i64;
            v14._0_8_ = v39 as [u8; 8];
            v63 = 0;
            v73 = v42;
          }
          if v39 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103ace12c */ panic!("kuna: unstructured goto to label_103ace12c");
          }
          v42 = *v39;
          *v39 = v42 + -1;
          if v42 + -1 != 0 {
            /* kuna: unstructured goto to label_103ace12c */ panic!("kuna: unstructured goto to label_103ace12c");
          }
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs8Xwf1g8Uyxg_8tools_ui25external_edits_navigation23ExternalEditsNavigationE9drop_slowCs5yj3heXl1W2_12delta_common(v14);
          /* kuna: unstructured goto to label_103ace12c */ panic!("kuna: unstructured goto to label_103ace12c");
        }
// label_103ace198:
        if (v100 != 0 || (v102 != 0)) {
          (*v98)[0] = 0xff;
        }
        v37 = v103;
        v58 = v16;
        if v104 <= 1 {
          v37 = v104;
          v58 = &mut v16 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        if v37 != 0 {
          v62 = &mut v58[v37 * 0x12];
          loop {
            v37 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceENtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_ECs5yj3heXl1W2_12delta_common(&mut v30[0x188],v58);
            v39 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(a1,&mut v58[2]) as *mut i64;
            if v39 != core::ptr::null_mut__ { // branch-flip
              if *v39 != 0x12 {
                v80 = 0xff;
                v17[0] = 0xff;
                if v37 & 1 != 0 {
                  /* kuna: unstructured goto to label_103ace2a0 */ panic!("kuna: unstructured goto to label_103ace2a0");
                }
                /* kuna: unstructured goto to label_103ace2c4 */ panic!("kuna: unstructured goto to label_103ace2c4");
              }
              __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_13buffer_anchor12BufferAnchorENCNCNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2T_15ThreadFormatter24sync_formatter_snapshotss2_00EB2V_(v17,&mut v30[1],&mut v39[1],&mut v58[2]);
              v80 = v17[0];
              if (v37 as u32 ^ (v17[0] != 0xff) as u32) & 1 != 0 {
// label_103ace2a0:
                __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter32invalidate_tool_action_run_title(v30,a1,v58,&mut v58[2],*a3);
              }
              if v80 == 0xff {
                /* kuna: unstructured goto to label_103ace2c4 */ panic!("kuna: unstructured goto to label_103ace2c4");
              }
              v26 = **v58;
              **v58 = (v26 as i64 + 1) as *mut *mut *mut *mut *mut i64;
              v75._0_16_ = v20._0_16_;
              if (v26 as i64) < 0 {
                v20._0_16_ = v75._0_16_;
                v12 = SoftwareBreakpoint(1,0x103acf784) as *mut *const ();
                return (*v12)();
              }
              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceENtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(v14,&mut v30[0x188],*v58,v58[1],v17);
            }
            else {
              v17[0] = 0xff;
              if v37 as u32 != 0 {
                __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter32invalidate_tool_action_run_title(v30,a1,v58,&mut v58[2],*a3);
              }
// label_103ace2c4:
              v43 = v58[1];
              v52 = &mut (*v58)[2];
              if 8 <= v43 { // branch-flip
                v37 = 0;
                v51 = v52;
                loop {
                  v52 = &mut v51[1];
                  v37 = (*v51 as u64 ^ (v37 >> 0x3b | v37 << 5)) * 0x517cc1b727220a95;
                  v43 = &mut v43[-1];
                  v51 = v52;
                  if !((0x7 as *mut *mut *mut *mut *mut *mut i64) < v43) {
                    break;
                  }
                }
              }
              else {
                v37 = 0;
              }
              v51 = v52;
              if (0x3 as *mut *mut *mut *mut *mut *mut i64) < v43 {
                v51 = (v52 as i64 + 4) as *mut *mut *mut *mut *mut *mut i64;
                v37 = (*(v52 as *mut u32) as u64 ^ (v37 >> 0x3b | v37 << 5)) * 0x517cc1b727220a95;
                v43 = (v43 as i64 - 4) as *mut *mut *mut *mut *mut *mut i64;
              }
              while v43 != core::ptr::null_mut__ {
                v52 = (v51 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
                v37 = (*(v51 as *mut u8) as u64 ^ (v37 >> 0x3b | v37 << 5)) * 0x517cc1b727220a95;
                v43 = (v43 as i64 - 1) as *mut *mut *mut *mut *mut *mut i64;
                v51 = v52;
              }
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTINtNtCshxvaOLs88l5_5alloc4sync3ArceENtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1q_E0ECs5yj3heXl1W2_12delta_common(v14,&mut v30[0x188],((v37 >> 0x3b | v37 << 5) ^ 0xff) * 0x517cc1b727220a95,v58);
              if v141[0] != 0xff {
                v40 = *(v14._0_8_ as *mut i64);
                *(v14._0_8_ as *mut i64) = v40 + -1;
                LORelease();
                if v40 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14);
                }
              }
            }
            __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceEuNtNtB7_9allocator11RcAllocatorE6removeCs5yj3heXl1W2_12delta_common(&mut v30[0x227][8],v58);
            if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceEINtNtCs5yj3heXl1W2_12delta_common16thread_formatter14FormatterEntryNtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter16AnyToolFormatterEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EB1t_(&mut v30[0x184],v58) & 1 != 0 {
              __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter19sync_tool_formatter(v30,v58,&mut v58[2],a1,a3);
            }
            v58 = &mut v58[0x12];
            if !(v58 != v62) {
              break;
            }
          }
        }
        v37 = v105;
        v59 = v18;
        if v106 <= 1 {
          v37 = v106;
          v59 = &mut v18 as *mut *mut *mut *mut *mut *mut *mut u64;
        }
        if v37 != 0 {
          v40 = v37 << 7;
          loop {
            __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtB7_9allocator11RcAllocatorE6removeCs5yj3heXl1W2_12delta_common(&mut v30[0x228][8],v59);
            if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCs5yj3heXl1W2_12delta_common16thread_formatter14FormatterEntryNtB1K_20NativeShellFormatterEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EB1M_(&mut v30[0x18a],v59) & 1 != 0 {
              __RNvMs1_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_15ThreadFormatter20sync_shell_formatter(v30,v59,a1,a3);
            }
            v59 = &mut v59[0x10];
            v40 -= 0x80;
            if !(v40 != 0) {
              break;
            }
          }
        }
        v76._0_16_ = dat_109763eb0;
        v75._0_16_ = dat_109763ea0;
        a2 = *(v30[0x186] as *mut *mut i64);
        v40 = *(&mut v30[0x186][8] as *mut i64);
        v50 = *(&mut v30[0x187][8] as *mut i64);
        v30[0x186] = dat_109763ea0;
        v30[0x187] = v76._0_16_;
        v67 = &mut a2[v40 * -2 + -2];
        v39 = v67;
        if v40 != 0 {
          v39 = (v40 * 0x11 + 0x19) as *mut i64;
        }
        v57 = 0;
        if v40 != 0 {
          v57 = 8;
        }
        v98 = v30;
        if v50 != 0 {
          v63 = *a2;
          v41 = &mut a2[1];
          a1 = (CONCAT17(-(0 <= v63),CONCAT16(-(b'\0' <= (((v63 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v63 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v63 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v63 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v63 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v63 as u64) >> 8) as u8)),-(b'\0' <= (v63 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
          loop {
            while a1 == core::ptr::null_mut__ {
              v29 = &mut v41[1];
              v63 = *v41;
              a2 = &mut a2[-0x10];
              a1 = (CONCAT17(-(0 <= v63),CONCAT16(-(b'\0' <= (((v63 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v63 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v63 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v63 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v63 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v63 as u64) >> 8) as u8)),-(b'\0' <= (v63 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
              v41 = v29;
            }
            v37 = ((a1 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((a1 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
            v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
            v37 = LZCOUNT(v37 >> 0x20 | v37 << 0x20) & 0x78;
            v27 = *((a2 as i64 + v37 * -2 + -0x10) as *mut *mut [u8; 16]);
            v37 = *((a2 as i64 + v37 * -2 + -8) as *mut u64);
            v19 = v27;
            v107 = v37;
            if *(&mut v30[0x185][8] as *mut i64) != 0 {
              v36 = v37;
              if 8 <= v37 { // branch-flip
                v44 = 0;
                v31 = &mut v27[1];
                loop {
                  v54 = &mut (*v31)[8] as *mut [u8; 16];
                  v44 = (*(*v31 as *mut u64) ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
                  v36 -= 8;
                  v31 = v54;
                  if !(7 < v36) {
                    break;
                  }
                }
              }
              else {
                v44 = 0;
                v54 = &mut v27[1];
              }
              v31 = v54;
              if 4 <= v36 {
                v31 = &mut (*v54)[4] as *mut [u8; 16];
                v44 = (*(*v54 as *mut u32) as u64 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
                v36 -= 4;
              }
              while v36 != 0 {
                v44 = (((*v31)[0] as u8) as u64 ^ (v44 >> 0x3b | v44 << 5)) * 0x517cc1b727220a95;
                v36 -= 1;
                v31 = &mut (*v31)[1] as *mut [u8; 16];
              }
              v63 = 0;
              v44 = ((v44 >> 0x3b | v44 << 5) ^ 0xff) * 0x517cc1b727220a95;
              v60 = *(&mut v30[0x184][8] as *mut u64);
              v73 = *(v30[0x184] as *mut i64);
              v48 = (v44 >> 0x39) as u8;
              v85[1] = v48;
              v85[0] = v48;
              v85[2] = v48;
              v85[3] = v48;
              v85[4] = v48;
              v85[5] = v48;
              v85[6] = v48;
              v85[7] = v48;
              v85._8_8_ = 0;
              v44 &= v60;
              v87 = *((v73 + v44) as *mut u64);
              v36 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v87 as u64) >> 8) as u8 == v48),-(v87 as u8 == v48))))))));
              loop {
                v36 &= 0x8080808080808080;
                if v36 != 0 {
                  loop {
                    v5 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                    v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
                    v42 = v73 + (v44 + ((LZCOUNT(v5 >> 0x20 | v5 << 0x20) as u64) >> 3) & v60) * -0x28;
                    v54 = *((v42 + -0x28) as *mut *mut [u8; 16]);
                    if !(v27 == v54 || v37 != *((v42 + -0x20) as *mut u64)) {
                      if memcmp(&mut v27[1],&mut v54[1],v37) != 0 {
                        /* kuna: unstructured goto to label_103ace68c */ panic!("kuna: unstructured goto to label_103ace68c");
                      }
// label_103ace6f8:
                      __RNvMs2_NtCs8Xwf1g8Uyxg_8tools_ui14tool_formatterNtB5_16AnyToolFormatter8snapshot(v20,*((v42 + -0x18) as *mut i64) + 0x10,*a3);
                      v36 = v37;
                      if 4 <= v37 { // branch-flip
                        v38 = 0;
                        v31 = &mut v27[1];
                        loop {
                          v54 = &mut (*v31)[4] as *mut [u8; 16];
                          v38 = (*(*v31 as *mut u32) ^ (v38 >> 0x1b | v38 << 5)) * 0x27220a95;
                          v36 -= 4;
                          v31 = v54;
                          if !(3 < v36) {
                            break;
                          }
                        }
                      }
                      else {
                        v38 = 0;
                        v54 = &mut v27[1];
                      }
                      while v36 != 0 {
                        v38 = (((*v54)[0] as u8) as u32 ^ (v38 >> 0x1b | v38 << 5)) * 0x27220a95;
                        v36 -= 1;
                        v54 = &mut (*v54)[1] as *mut [u8; 16];
                      }
                      v38 = ((v38 >> 0x1b | v38 << 5) ^ 0xff) * 0x27220a95;
                      v21 = v27;
                      v154 = v37;
                      v29 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeINtNtCshxvaOLs88l5_5alloc4sync3ArceENtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter21AnyToolFormatSnapshotNtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCs5yj3heXl1W2_12delta_common(&mut v30[0x228]) as *mut i64;
                      a0 = core::ptr::null_mut__;
                      v63 = 0;
                      loop {
                        v37 = v154;
                        v27 = v21;
                        v31 = 0x1 as *mut [u8; 16];
                        if *v29 != 0 {
                          if *v29 != 1 { // branch-flip
                            v97 = v29[2] as i64;
                            v63 = v29[3];
                            if v63 != 0 {
                              v54 = (v97 as i64 + 0x10) as *mut [u8; 16];
                              loop {
                                v31 = *(v54[-1] as *mut *mut [u8; 16]);
                                if v31 != v27 && *(&mut v54[-1][8] as *mut u64) == v37 { // branch-flip
                                  if memcmp(&mut v31[1],&mut v27[1],v37) == 0 {
// label_103ace9e4:
                                    v13._0_16_ = *v54;
                                    v22._0_16_ = v54[1];
                                    v109 = ((*(v54[2] as *mut u64) as u64) >> 8) as [u8; 7];
                                    v108 = *(v54[2] as *mut u64) as u8;
                                    *(*v54 as *mut u64) = v20._0_8_;
                                    *(&mut (*v54)[8] as *mut i64) = v20._8_8_;
                                    v9._8_8_ = v126;
                                    v9._0_8_ = v125 as u64;
                                    v54[1] = v9._0_16_;
                                    *(v54[2] as *mut u64) = v7._0_8_;
                                    v63 = *(*v27 as *mut i64);
                                    *(*v27 as *mut i64) = v63 + -1;
                                    LORelease();
// label_103ace940:
                                    if v63 == 1 {
                                      DataMemoryBarrier(2,1);
                                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v21);
                                    }
                                    if v108 != 0x2 {
                                      v63 = *(v13._0_8_ as *mut i64);
                                      *(v13._0_8_ as *mut i64) = v63 + -1;
                                      if v63 + -1 != 0 { // branch-flip
                                        v63 = *(v22._0_8_ as *mut i64) + -1;
                                        *(v22._0_8_ as *mut i64) = v63;
                                      }
                                      else {
                                        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB2p_3app3AppEEp6OutputuEL_E9drop_slowCs5yj3heXl1W2_12delta_common(v13);
                                        v63 = *(v22._0_8_ as *mut i64) + -1;
                                        *(v22._0_8_ as *mut i64) = v63;
                                      }
                                      if v63 == 0 {
                                        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB2p_3app3AppEEp6OutputuEL_E9drop_slowCs5yj3heXl1W2_12delta_common(v22);
                                      }
                                    }
                                    /* kuna: unstructured goto to label_103ace528 */ panic!("kuna: unstructured goto to label_103ace528");
                                  }
                                }
                                else if v31 == v27 && *(&mut v54[-1][8] as *mut u64) == v37 {
                                  /* kuna: unstructured goto to label_103ace9e4 */ panic!("kuna: unstructured goto to label_103ace9e4");
                                }
                                v31 = &mut v54[4];
                                v32 = &mut v54[3];
                                v54 = v31;
                                if !(v32 != (v97 as i64 + v63 * 0x40) as *mut [u8; 16]) {
                                  break;
                                }
                              }
                            }
                            if v63 == v29[1] {
                              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtB7_4sync3ArceENtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter21AnyToolFormatSnapshotEE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v29[1]);
                              v97 = v29[2] as i64;
                            }
                            v66 = (v97 as i64 + v63 * 0x40) as *mut u64;
                            *v66 = v27 as u64;
                            v66[1] = v37;
                            v66[2] = v20._0_8_;
                            v66[3] = v20._8_8_;
                            v8._8_8_ = v126;
                            v8._0_8_ = v125 as u64;
                            *(&mut v66[4] as *mut [u8; 16]) = v8._0_16_;
                            v66[6] = v7._0_8_;
                            *(&mut v66[7] as *mut u32) = v38;
                            v29[3] = v63 + 1;
                          }
                          else {
                            v69 = &mut v29[1];
                            v36 = v29[0x21];
                            v97 = v69;
                            if 5 <= v36 {
                              v97 = *v69 as *mut i64;
                            }
                            v73 = 0x108;
                            v66 = &mut v29[0x21] as *mut u64;
                            if 5 <= v36 {
                              v73 = 0x10;
                              v66 = &mut v29[2] as *mut u64;
                            }
                            v73 = *((v29 as i64 + v73) as *mut i64);
                            if v73 != 0 {
                              v54 = &mut v97[2] as *mut [u8; 16];
                              loop {
                                v31 = *(v54[-1] as *mut *mut [u8; 16]);
                                if v31 != v27 && *(&mut v54[-1][8] as *mut u64) == v37 { // branch-flip
                                  if memcmp(&mut v31[1],&mut v27[1],v37) == 0 {
// label_103ace8ec:
                                    v14._0_16_ = *v54;
                                    v22._0_16_ = v54[1];
                                    v87 = *(v54[2] as *mut u64);
                                    v142._0_8_ = v87;
                                    *(v54[2] as *mut u64) = v7._0_8_;
                                    *(*v54 as *mut u64) = v20._0_8_;
                                    *(&mut (*v54)[8] as *mut i64) = v20._8_8_;
                                    *(v54[1] as *mut *mut [u8; 16]) = v125;
                                    *(&mut v54[1][8] as *mut u64) = v126;
                                    v109 = ((v87 as u64) >> 8) as [u8; 7];
                                    v108 = v87 as u8;
                                    v63 = *(*v27 as *mut i64);
                                    *(*v27 as *mut i64) = v63 + -1;
                                    LORelease();
                                    v141._0_16_ = v22._0_16_;
                                    v13._0_16_ = v14._0_16_;
                                    /* kuna: unstructured goto to label_103ace940 */ panic!("kuna: unstructured goto to label_103ace940");
                                  }
                                }
                                else if v31 == v27 && *(&mut v54[-1][8] as *mut u64) == v37 {
                                  /* kuna: unstructured goto to label_103ace8ec */ panic!("kuna: unstructured goto to label_103ace8ec");
                                }
                                v31 = &mut v54[4];
                                v32 = &mut v54[3];
                                v54 = v31;
                                if !(v32 != &mut v97[v73 * 8] as *mut [u8; 16]) {
                                  break;
                                }
                              }
                            }
                            v37 = v154;
                            v27 = v21;
                            v72 = &mut v29[2] as *mut u64;
                            if (5 <= v36 && (0x20 <= *v72)) {
                              __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceENtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter21AnyToolFormatSnapshotNtNtB7_9allocator11RcAllocatorE15split_leaf_nodeCs5yj3heXl1W2_12delta_common(v29,v21,v154,v20,v38,v63);
                            }
                            else {
                              v141._8_8_ = v126;
                              v141._0_8_ = v125 as u64;
                              v14._0_16_ = v20._0_16_;
                              v142._0_8_ = v7._0_8_;
                              if 5 <= v36 { // branch-flip
                                v44 = v36;
                                v36 = *v72;
                              }
                              else {
                                v44 = 4;
                              }
                              if v36 != v44 { // branch-flip
                                v72 = v66;
                              }
                              else {
                                __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1R_5delta7DeltaIdENtNtBN_5btree11BTreeNodeIdEj4_E21reserve_one_uncheckedCs5yj3heXl1W2_12delta_common(v69);
                                v97 = *v69 as i64;
                                v36 = *v72;
                              }
                              v66 = (v97 as i64 + v36 * 0x40) as *mut u64;
                              *v66 = v27 as u64;
                              v66[1] = v37;
                              v66[6] = v142._0_8_;
                              *(&mut v66[2] as *mut [u8; 16]) = v14._0_16_;
                              *(&mut v66[4] as *mut [u8; 16]) = v141._0_16_;
                              *(&mut v66[7] as *mut u32) = v38;
                              *v72 = *v72 + 1;
                            }
                          }
                          /* kuna: unstructured goto to label_103ace528 */ panic!("kuna: unstructured goto to label_103ace528");
                        }
                        v4 = 1 << ((v38 >> ((a0 as u32 & 0x1f) as u64) & 0x1f) as u64);
                        v3 = *(&mut v29[0x22] as *mut u32);
                        v2 = v3 & v4 - 1;
                        v80 = POPCOUNT((v2 >> 8) as u8);
                        v81 = POPCOUNT((v2 >> 0x10) as u8);
                        v82 = POPCOUNT((v2 >> 0x18) as u8);
                        v6 = CONCAT41(CONCAT13(v82,CONCAT12(v81,CONCAT11(v80,POPCOUNT(v2 as u8)))) >> 8,POPCOUNT(v2 as u8) + v80 + v81 + v82);
                        v27 = (v6 as u64) as *mut [u8; 16];
                        v54 = &mut v29[v27 as i64] as *mut [u8; 16];
                        if v3 & v4 == 0 {
                          *(&mut v29[0x22] as *mut u32) = v3 | v4;
                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                          v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
                          if v32 == core::ptr::null_mut__ {
                            /* kuna: unstructured goto to label_103acf6d0 */ panic!("kuna: unstructured goto to label_103acf6d0");
                          }
                          v78._8_8_ = 1;
                          v78._0_8_ = 1;
                          *v32 = v78._0_16_;
                          *(v32[1] as *mut u64) = 1;
                          *(&mut v32[0x11][8] as *mut u64) = 0;
                          v2 = *(&mut v29[1] as *mut u32);
                          v31 = (v2 as u64) as *mut [u8; 16];
                          v24 = v27;
                          if v2 < (v6 as u32) {
                            /* kuna: unstructured goto to label_103acf6dc */ panic!("kuna: unstructured goto to label_103acf6dc");
                          }
                          if v2 != 0x20 {
                            memmove((v54[1] as i64 + 8) as *mut i64,&mut v54[1],(v31 as i64 - v27 as i64) * 8);
                            *(v54[1] as *mut *mut [u8; 16]) = v32;
                            *(&mut v29[1] as *mut u32) = v2 + 1;
                            /* kuna: unstructured goto to label_103ace7b4 */ panic!("kuna: unstructured goto to label_103ace7b4");
                          }
                          v14._0_8_ = v32 as [u8; 8];
                          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuesubthread_eventRoute_to_subthreadSubthread_creation_failedinternal_error__entered_unreachable_code__invalid_Once_statethread_snapshot_must_match_the_editor_document_snapshotthinking_foldredaction_pill_,0x2b,v14,0x109764928,s_109765088);
                          v14._0_8_ = a1 as [u8; 8]; // return-dupe
                          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuesubthread_eventRoute_to_subthreadSubthread_creation_failedinternal_error__entered_unreachable_code__invalid_Once_statethread_snapshot_must_match_the_editor_document_snapshotthinking_foldredaction_pill_,0x2b,v14,0x109764988,s_109765088);
                          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(a2,v27);
                        }
// label_103ace7b4:
                        v29 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeINtNtCshxvaOLs88l5_5alloc4sync3ArceENtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter21AnyToolFormatSnapshotNtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCs5yj3heXl1W2_12delta_common(&mut v54[1]) as *mut i64;
                        v63 += 1;
                        a0 = ((a0 as u32 + 5) as u64) as *mut [u8; 16];
                      }
                    }
                    if !(v27 != v54 || v37 != *((v42 + -0x20) as *mut u64)) {
                      /* kuna: unstructured goto to label_103ace6f8 */ panic!("kuna: unstructured goto to label_103ace6f8");
                    }
// label_103ace68c:
                    v36 = v36 - 1 & v36;
                    if !(v36 != 0) {
                      break;
                    }
                  }
                }
                if NEON_umaxv(CONCAT17(-(((v87 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v87 as u64) >> 8) as u8 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v63 += 8;
                v44 = v44 + v63 & v60;
                v87 = *((v73 + v44) as *mut u64);
                v36 = CONCAT17(-(((v87 as u64) >> 0x38) as u8 == SUB161(v85._0_16_,7)),CONCAT16(-(((v87 as u64) >> 0x30) as u8 == SUB161(v85._0_16_,6)),CONCAT15(-(((v87 as u64) >> 0x28) as u8 == SUB161(v85._0_16_,5)),CONCAT14(-(((v87 as u64) >> 0x20) as u8 == SUB161(v85._0_16_,4)),CONCAT13(-(((v87 as u64) >> 0x18) as u8 == SUB161(v85._0_16_,3)),CONCAT12(-(((v87 as u64) >> 0x10) as u8 == SUB161(v85._0_16_,2)),CONCAT11(-(((v87 as u64) >> 8) as u8 == SUB161(v85._0_16_,1)),-(v87 as u8 == SUB161(v85._0_16_,0)))))))));
              }
            }
            v63 = *(*v27 as *mut i64);
            *(*v27 as *mut i64) = v63 + -1;
            LORelease();
            if v63 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v19);
            }
// label_103ace528:
            a1 = (&mut a1[-1][0xf] as u64 & a1 as u64) as *mut [u8; 16];
            v50 -= 1;
            if !(v50 != 0) {
              break;
            }
          }
        }
        if (v40 != 0 && (v39 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v39,v57);
        }
        v29 = *(v30[0x18c] as *mut *mut i64);
        v40 = *(&mut v30[0x18c][8] as *mut i64);
        v50 = *(&mut v30[0x18d][8] as *mut i64);
        v95 = SUB168(v75._0_16_,0);
        v96 = SUB168(v75._0_16_,8);
        *(v30[0x18c] as *mut u64) = v95;
        *(&mut v30[0x18c][8] as *mut u64) = v96;
        v30[0x18d] = v76._0_16_;
        v67 = &mut v29[v40 * -0x10 + -0x10];
        v39 = v67;
        if v40 != 0 {
          v39 = (v40 * 0x81 + 0x89) as *mut i64;
        }
        v57 = 0;
        if v40 != 0 {
          v57 = 8;
        }
        if v50 != 0 {
          v63 = *v29;
          v27 = &mut v29[1] as *mut [u8; 16];
          v37 = CONCAT17(-(0 <= v63),CONCAT16(-(b'\0' <= (((v63 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v63 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v63 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v63 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v63 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v63 as u64) >> 8) as u8)),-(b'\0' <= (v63 as u8))))))))) & 0x8080808080808080;
          v45 = (v13 as u64 | 1) as *mut u64;
// label_103acf4d4:
          while v37 == 0 {
            v63 = *(*v27 as *mut i64);
            v29 = &mut v29[-0x80];
            v37 = CONCAT17(-(0 <= v63),CONCAT16(-(b'\0' <= (((v63 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v63 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v63 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v63 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v63 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v63 as u64) >> 8) as u8)),-(b'\0' <= (v63 as u8))))))))) & 0x8080808080808080;
            v27 = (*v27 as i64 + 8) as *mut [u8; 16];
          }
          v36 = (v37 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v37 >> 7 & 0xff00ff00ff00ff) << 8;
          v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
          v36 = LZCOUNT(v36 >> 0x20 | v36 << 0x20) & 0x78;
          v80 = *(&mut v29[v36 * -2 + -0x10] as *mut u8);
          v54 = (v29 as i64 + v36 * -0x10 + -0x7f) as *mut [u8; 16];
          v87 = *(*v54 as *mut u64);
          v44 = *((v29 as i64 + v36 * -0x10 + -0x77) as *mut u64);
          v14._0_16_ = *v54;
          v54 = (v29 as i64 + v36 * -0x10 + -0x6f) as *mut [u8; 16];
          v83 = *(*v54 as *mut u64);
          v84 = *((v29 as i64 + v36 * -0x10 + -0x67) as *mut u64);
          v141._0_16_ = *v54;
          v142._0_16_ = *((v29 as i64 + v36 * -0x10 + -0x5f) as *mut [u8; 16]);
          v143._0_16_ = *((v29 as i64 + v36 * -0x10 + -0x4f) as *mut [u8; 16]);
          v144._0_16_ = *((v29 as i64 + v36 * -0x10 + -0x3f) as *mut [u8; 16]);
          v145 = *((v29 as i64 + v36 * -0x10 + -0x2f) as *mut i64);
          v146 = *((v29 as i64 + v36 * -0x10 + -0x27) as *mut i64);
          v85._0_16_ = *((v29 as i64 + v36 * -0x10 + -0x1f) as *mut [u8; 16]);
          v75._0_16_ = *(&mut v29[v36 * -2 + -2] as *mut [u8; 16]);
          v152 = SUB167(v75._0_16_,9);
          v151 = SUB161(v75._0_16_,8);
          v150 = SUB167(v75._0_16_,1);
          v149 = SUB161(v85._0_16_,0xf);
          v148 = SUB167(v85._0_16_,8);
          v147 = SUB168(v85._0_16_,0);
          if v80 != 0xff {
            v13[0] = v80;
            v45[8] = v144._0_8_;
            v45[9] = v144._8_8_;
            v45[10] = v145;
            v45[0xb] = v146;
            v45[0xc] = v147;
            v45[0xd] = SUB168(v85._0_16_,8);
            *((v45 as i64 + 0x6f) as *mut u64) = CONCAT71(v150,v149);
            *((v45 as i64 + 0x77) as *mut i64) = SUB168(v75._0_16_,8);
            *v45 = v87;
            v45[1] = v44;
            v45[2] = v83;
            v45[3] = v84;
            *(&mut v45[4] as *mut [u8; 16]) = v142._0_16_;
            *(&mut v45[6] as *mut [u8; 16]) = v143._0_16_;
            if *(&mut v30[0x18b][8] as *mut i64) != 0 {
              v11._8_8_ = 0;
              v11._0_8_ = v44;
              v14._0_16_ = v11._0_16_ << 0x40;
              __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECs5yj3heXl1W2_12delta_common(v13,v14);
              v82 = v123;
              v48 = v116;
              v61 = v115;
              v55 = v114;
              v63 = 0;
              a2 = *(&mut v30[0x18a][8] as *mut *mut i64);
              v56 = *(v30[0x18a] as *mut i64);
              v49 = SUB161(v14._0_16_,7) >> 1;
              v85[1] = v49;
              v85[0] = v49;
              v85[2] = v49;
              v85[3] = v49;
              v85[4] = v49;
              v85[5] = v49;
              v85[6] = v49;
              v85[7] = v49;
              v85._8_8_ = 0;
              v42 = CONCAT17(v120,v119);
              v73 = CONCAT17(v118,v117);
              v81 = v13[1];
              v46 = v14._0_8_;
              loop {
                a0 = (v46 as u64 & a2 as u64) as *mut [u8; 16];
                v87 = *(&mut (*a0)[v56] as *mut u64);
                v88 = ((v87 as u64) >> 8) as u8;
                v89 = ((v87 as u64) >> 0x10) as u8;
                v90 = ((v87 as u64) >> 0x18) as u8;
                v91 = ((v87 as u64) >> 0x20) as u8;
                v92 = ((v87 as u64) >> 0x28) as u8;
                v93 = ((v87 as u64) >> 0x30) as u8;
                v94 = ((v87 as u64) >> 0x38) as u8;
                v36 = CONCAT17(-(v94 == SUB161(v85._0_16_,7)),CONCAT16(-(v93 == SUB161(v85._0_16_,6)),CONCAT15(-(v92 == SUB161(v85._0_16_,5)),CONCAT14(-(v91 == SUB161(v85._0_16_,4)),CONCAT13(-(v90 == SUB161(v85._0_16_,3)),CONCAT12(-(v89 == SUB161(v85._0_16_,2)),CONCAT11(-(v88 == SUB161(v85._0_16_,1)),-(v87 as u8 == SUB161(v85._0_16_,0))))))))) & 0x8080808080808080;
                if v36 != 0 {
                  if v80 != 0x2 { // branch-flip
                    loop {
                      v44 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                      v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
                      v54 = (&mut (*a0)[(LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3] as u64 & a2 as u64) as *mut [u8; 16];
                      v1 = v56 + v54 as i64 * -0x98;
                      if *((v1 + -0x98) as *mut u8) == v80 {
                        v31 = v54;
                        if __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v13[8],v1 + -0x90) & 1 != 0 {
                          /* kuna: unstructured goto to label_103acedd4 */ panic!("kuna: unstructured goto to label_103acedd4");
                        }
                      }
                      v36 = v36 - 1 & v36;
                      if !(v36 != 0) {
                        break;
                      }
                    }
                  }
                  else {
                    loop {
                      v44 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                      v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
                      v31 = (&mut (*a0)[(LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3] as u64 & a2 as u64) as *mut [u8; 16];
                      v54 = (v56 + v31 as i64 * -0x98) as *mut [u8; 16];
                      if (((*((v54[-10] as i64 + 8) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v13[8],&mut v54[-9]) != 0)) && (v82 == v54[-2][0])) && ((v61 == *(v54[-4] as *mut i64) && (v48 == *((v54[-4] as i64 + 8) as *mut u8))))) {
                        if v48 != 0 { // branch-flip
                          if v42 == *((v54[-3] as i64 + 1) as *mut i64) && v73 == *((v54[-4] as i64 + 9) as *mut i64) {
// label_103aced10:
                            if (v55 == *((v54[-5] as i64 + 8) as *mut i64) && (v81 == *((v54[-10] as i64 + 9) as *mut u8))) {
                              /* kuna: unstructured goto to label_103acedd4 */ panic!("kuna: unstructured goto to label_103acedd4");
                            }
                          }
                        }
                        else if (CONCAT17(v118,v117) == *((v54[-4] as i64 + 9) as *mut i64) && CONCAT17(v120,v119) == *((v54[-3] as i64 + 1) as *mut i64)) && v121 == *((v54[-3] as i64 + 9) as *mut i32) {
                          /* kuna: unstructured goto to label_103aced10 */ panic!("kuna: unstructured goto to label_103aced10");
                        }
                      }
                      v36 = v36 - 1 & v36;
                      if !(v36 != 0) {
                        break;
                      }
                    }
                  }
                }
                if NEON_umaxv(CONCAT17(-(v94 == 0xff),CONCAT16(-(v93 == 0xff),CONCAT15(-(v92 == 0xff),CONCAT14(-(v91 == 0xff),CONCAT13(-(v90 == 0xff),CONCAT12(-(v89 == 0xff),CONCAT11(-(v88 == 0xff),-(v87 as u8 == 0xff)))))))),1) & 1 != 0 {
                  break;
                }
                v63 += 8;
                v46 = &mut (*a0)[v63] as *mut u8;
              }
            }
            /* kuna: unstructured goto to label_103acf600 */ panic!("kuna: unstructured goto to label_103acf600");
          }
          /* kuna: unstructured goto to label_103acf614 */ panic!("kuna: unstructured goto to label_103acf614");
        }
// label_103acf614:
        if (v40 != 0 && (v39 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v39,v57);
        }
        v40 = **(v30[0x228] as *mut *mut i64);
        **(v30[0x228] as *mut *mut i64) = v40 + 1;
        v75._0_16_ = v20._0_16_;
        if v40 != -1 {
          v57 = *(v30[0x228] as *mut u64);
          v40 = **(v30[0x229] as *mut *mut i64);
          **(v30[0x229] as *mut *mut i64) = v40 + 1;
          if v40 != -1 {
            v87 = *(v30[0x229] as *mut u64);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeECs5yj3heXl1W2_12delta_common(&mut v15);
            v34._8_8_ = v87;
            v34._0_8_ = v57;
            return v34._0_16_;
          }
        }
        v20._0_16_ = v75._0_16_;
        v12 = SoftwareBreakpoint(1,0x103acf784) as *mut *const ();
        return (*v12)();
      }
// label_103acf6fc:
      a1 = v32;
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x280);
// label_103acf708:
      v14._0_8_ = &mut v19 as *mut *mut [u8; 16];
      v40 = -0x90;
      v21 = a0;
    }
    else {
// label_103acf6d0:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
// label_103acf6dc:
      v14._0_8_ = &mut v24 as *mut *mut [u8; 16];
      v40 = -0x78;
      v155 = v31;
    }
    v23 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v141._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
    v141._0_8_ = &mut (&mut Stackfffffffffffffff0)[v40] as u64;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093b46a7,v14,s_1097094d8);
// label_103acf748:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc68);
// label_103acf754:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109763f18);
// label_103acf760:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v14,v27);
    v39 = *((v27[1] as i64 + 8) as *mut *mut i64);
    v40 = *v39;
    *v39 = v40 + 1;
    v31 = v98;
    v75._0_16_ = v20._0_16_;
  }
// label_103acedd4:
  v20._8_8_ = *((v56 + v31 as i64 * -0x98 + -0x18) as *mut i64) + 0x10;
  v21 = CONCAT71(v21._1_7_,1) as *mut [u8; 16];
  v14._0_8_ = 2;
  v20._0_8_ = &mut v21 as u64;
  a1 = v14 as *mut [u8; 16];
  v125 = a1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,v20._8_8_,_tools_ui::terminal_formatter::TerminalFormatter_,0x2f,v20,0x109764390);
  v46 = v14._0_8_;
  if v14._0_8_ == 2 {
    /* kuna: unstructured goto to label_103acf754 */ panic!("kuna: unstructured goto to label_103acf754");
  }
  memcpy(v20,&mut v23,0xc50);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc68,8) as *mut u64;
  if v33 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_103acf748 */ panic!("kuna: unstructured goto to label_103acf748");
  }
  *v33 = 1;
  v33[1] = 1;
  v33[2] = v46;
  memcpy(&mut v33[3],v20,0xc50);
  v128 = v112;
  v129 = v113;
  v130 = v114;
  v131 = v115;
  v139 = CONCAT71(v124,v123);
  v133 = v117;
  v132 = v116;
  v135 = v119;
  v134 = v118;
  v138 = v122;
  v137 = v121;
  v136 = v120;
  v20._0_16_ = v13._0_16_;
  v125 = v22._0_8_ as *mut [u8; 16];
  v126 = v22._8_8_;
  v7._1_7_ = v109;
  v7[0] = v108;
  v7._8_8_ = v110;
  v127._0_16_ = v111._0_16_;
  v10._12_4_ = 0;
  v10._0_12_ = v14._4_12_;
  v14._0_16_ = v10._0_16_ << 0x20;
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher32ECs5yj3heXl1W2_12delta_common(v13,v14);
  v86 = v14._0_4_;
  v54 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtB3a_5range5RangejEQL2_DG0_INtB38_5FnMutTjQL1_INtCslcihR9Z1ZAY_8document15DocumentBuilderL0_EEEp6OutputuEL2_QL1_IB4B_L0_EEEp6OutputuEL_ENtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCs5yj3heXl1W2_12delta_common(&mut v30[0x229]) as *mut [u8; 16];
  v38 = 0;
  a2 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_103acef1c */ panic!("kuna: unstructured goto to label_103acef1c");
// label_103acef1c:
  v48 = v132;
  v73 = v131;
  v63 = v130;
  if *(*v54 as *mut i64) != 0 {
    /* kuna: unstructured goto to label_103acefcc */ panic!("kuna: unstructured goto to label_103acefcc");
  }
  v4 = 1 << (((v86 as u32) >> ((v38 & 0x1f) as u64) & 0x1f) as u64);
  v3 = *(v54[0x11] as *mut u32);
  v2 = v3 & v4 - 1;
  v80 = POPCOUNT((v2 >> 8) as u8);
  v81 = POPCOUNT((v2 >> 0x10) as u8);
  v82 = POPCOUNT((v2 >> 0x18) as u8);
  v6 = CONCAT41(CONCAT13(v82,CONCAT12(v81,CONCAT11(v80,POPCOUNT(v2 as u8)))) >> 8,POPCOUNT(v2 as u8) + v80 + v81 + v82);
  v31 = (v6 as u64) as *mut [u8; 16];
  if v3 & v4 == 0 {
    *(v54[0x11] as *mut u32) = v3 | v4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    a1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x280,8) as *mut [u8; 16];
    v32 = ((v86 as u32) as u64) as *mut [u8; 16];
    if a1 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103acf6fc */ panic!("kuna: unstructured goto to label_103acf6fc");
    }
    v79._8_8_ = 1;
    v79._0_8_ = 1;
    *a1 = v79._0_16_;
    *(a1[1] as *mut u64) = 1;
    *(&mut a1[0x27][8] as *mut u64) = 0;
    v2 = *((*v54 as i64 + 8) as *mut u32);
    a0 = (v2 as u64) as *mut [u8; 16];
    v19 = v31;
    if v2 < (v6 as u32) {
      /* kuna: unstructured goto to label_103acf708 */ panic!("kuna: unstructured goto to label_103acf708");
    }
    if v2 == 0x20 {
      v14._0_8_ = a1 as [u8; 8];
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuesubthread_eventRoute_to_subthreadSubthread_creation_failedinternal_error__entered_unreachable_code__invalid_Once_statethread_snapshot_must_match_the_editor_document_snapshotthinking_foldredaction_pill_,0x2b,v14,0x109764988,s_109765088);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(a2,v27);
    }
    memmove((v54[1] as i64 + &mut (*v31)[1] * 8) as *mut i64,(v54[1] as i64 + v31 * 8) as *mut i64,(a0 as i64 - v31 as i64) * 8);
    *((v54[1] as i64 + v31 * 8) as *mut *mut [u8; 16]) = a1;
    *((*v54 as i64 + 8) as *mut u32) = v2 + 1;
  }
  v54 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtB3a_5range5RangejEQL2_DG0_INtB38_5FnMutTjQL1_INtCslcihR9Z1ZAY_8document15DocumentBuilderL0_EEEp6OutputuEL2_QL1_IB4B_L0_EEEp6OutputuEL_ENtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCs5yj3heXl1W2_12delta_common((v54[1] as i64 + v31 * 8) as *mut i64) as *mut [u8; 16];
  a2 = (a2 as i64 + 1) as *mut i64;
  v38 += 5;
  /* kuna: unstructured goto to label_103acef1c */ panic!("kuna: unstructured goto to label_103acef1c");
// label_103acefcc:
  v80 = v20[0];
  v81 = v20[1];
  v82 = v139 as u8;
  if *(*v54 as *mut i64) != 1 { // branch-flip
    v68 = *(v54[1] as *mut *mut u8);
    v42 = *((v54[1] as i64 + 8) as *mut i64);
    if v42 != 0 {
      v55 = v42 * 0x98;
      v41 = v68 as *mut i64;
      if v20[0] != 0x2 { // branch-flip
        loop {
          v74 = (v41 as i64 + 0x98) as *mut u8;
          if (*(v41 as *mut u8) == v80 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq((v41 as i64 + 8) as *mut u8,&mut v20[8]) & 1 != 0)) {
            /* kuna: unstructured goto to label_103acf128 */ panic!("kuna: unstructured goto to label_103acf128");
          }
          v55 -= 0x98;
          v41 = v74 as *mut i64;
          if !(v55 != 0) {
            break;
          }
        }
      }
      else {
        v61 = 0;
        v1 = CONCAT17(v136,v135);
        v56 = CONCAT17(v134,v133);
        loop {
          if (((v68[v61] == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v68[v61 + 8],&mut v20[8]) != 0)) && (v68[v61 + 0x78] == v82)) && ((*(&mut v68[v61 + 0x58] as *mut i64) == v73 && (v68[v61 + 0x60] as u8 == v48)))) {
            if v48 & 1 != 0 { // branch-flip
              if *(&mut v68[v61 + 0x69] as *mut i64) == v1 && *(&mut v68[v61 + 0x61] as *mut i64) == v56 {
// label_103acf3e0:
                if (*(&mut v68[v61 + 0x50] as *mut i64) == v63 && (v41 = &mut v68[v61] as *mut u8, *((v41 as i64 + 1) as *mut u8) == v81)) {
                  /* kuna: unstructured goto to label_103acf128 */ panic!("kuna: unstructured goto to label_103acf128");
                }
              }
            }
            else if (*(&mut v68[v61 + 0x61] as *mut i64) == CONCAT17(v134,v133) && *(&mut v68[v61 + 0x69] as *mut i64) == CONCAT17(v136,v135)) && *(&mut v68[v61 + 0x71] as *mut i32) == v137 {
              /* kuna: unstructured goto to label_103acf3e0 */ panic!("kuna: unstructured goto to label_103acf3e0");
            }
          }
          v61 += 0x98;
          if !(v55 - v61 != 0) {
            break;
          }
        }
      }
    }
    if v42 == *((*v54 as i64 + 8) as *mut i64) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtB36_5range5RangejEQL2_DG0_INtB34_5FnMutTjQL1_INtCslcihR9Z1ZAY_8document15DocumentBuilderL0_EEEp6OutputuEL2_QL1_IB4x_L0_EEEp6OutputuEL_EEE8grow_oneCs5yj3heXl1W2_12delta_common((*v54 as i64 + 8) as *mut i64);
      v68 = *(v54[1] as *mut *mut u8);
    }
    v68 = &mut v68[v42 * 0x98];
    *(&mut v68[0x40] as *mut u64) = v128;
    *(&mut v68[0x48] as *mut u64) = v129;
    *(&mut v68[0x50] as *mut i64) = v130;
    *(&mut v68[0x58] as *mut i64) = v131;
    *(&mut v68[0x60] as *mut u64) = CONCAT71(v133,v132);
    *(&mut v68[0x68] as *mut u64) = CONCAT71(v135,v134);
    *(&mut v68[0x70] as *mut u64) = CONCAT35(v138,CONCAT41(v137,v136));
    *(&mut v68[0x78] as *mut u64) = v139;
    *(v68 as *mut u64) = v20._0_8_;
    *(&mut v68[8] as *mut i64) = v20._8_8_;
    *(&mut v68[0x10] as *mut *mut [u8; 16]) = v125;
    *(&mut v68[0x18] as *mut u64) = v126;
    *(&mut v68[0x20] as *mut u64) = v7._0_8_;
    *(&mut v68[0x28] as *mut u64) = v7._8_8_;
    *(&mut v68[0x30] as *mut [u8; 16]) = v127._0_16_;
    *(&mut v68[0x80] as *mut *mut u64) = v33;
    v68[0x88] = 0xa0;
    v68[0x89] = b'P';
    v68[0x8a] = b'v';
    v68[0x8b] = b'\t';
    v68[0x8c] = 0x1;
    v68[0x8d] = b'\0';
    v68[0x8e] = b'\0';
    v68[0x8f] = b'\0';
    *(&mut v68[0x90] as *mut u32) = v86;
    *((v54[1] as i64 + 8) as *mut i64) = v42 + 1;
  }
  else {
    v53 = (*v54 as i64 + 8) as *mut i64;
    v36 = *((v54[0x26] as i64 + 8) as *mut u64);
    v69 = v53;
    if 5 <= v36 {
      v69 = *v53 as *mut i64;
    }
    v42 = 0x268;
    v31 = (v54[0x26] as i64 + 8) as *mut [u8; 16];
    if 5 <= v36 {
      v42 = 0x10;
      v31 = &mut v54[1];
    }
    v42 = *((*v54 as i64 + v42) as *mut i64);
    if v42 != 0 {
      v42 *= 0x98;
      v41 = v69;
      if v20[0] != 0x2 { // branch-flip
        loop {
          v68 = (v41 as i64 + 0x98) as *mut u8;
          if (*(v41 as *mut u8) == v80 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq((v41 as i64 + 8) as *mut u8,&mut v20[8]) & 1 != 0)) {
            /* kuna: unstructured goto to label_103acf128 */ panic!("kuna: unstructured goto to label_103acf128");
          }
          v42 -= 0x98;
          v41 = v68 as *mut i64;
          if !(v42 != 0) {
            break;
          }
        }
      }
      else {
        v55 = 0;
        v56 = CONCAT17(v136,v135);
        v61 = CONCAT17(v134,v133);
        loop {
          if (((*((v69 as i64 + v55) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v69 as i64 + v55 + 8,&mut v20[8]) != 0)) && (*((v69 as i64 + v55 + 0x78) as *mut u8) == v82)) && ((*((v69 as i64 + v55 + 0x58) as *mut i64) == v73 && (*((v69 as i64 + v55 + 0x60) as *mut u8) == v48)))) {
            if v48 & 1 != 0 { // branch-flip
              if *((v69 as i64 + v55 + 0x69) as *mut i64) == v56 && *((v69 as i64 + v55 + 0x61) as *mut i64) == v61 {
// label_103acf220:
                if (*((v69 as i64 + v55 + 0x50) as *mut i64) == v63 && (v41 = (v69 as i64 + v55) as *mut u8, *((v41 as i64 + 1) as *mut u8) == v81)) {
                  /* kuna: unstructured goto to label_103acf128 */ panic!("kuna: unstructured goto to label_103acf128");
                }
              }
            }
            else if (*((v69 as i64 + v55 + 0x61) as *mut i64) == CONCAT17(v134,v133) && *((v69 as i64 + v55 + 0x69) as *mut i64) == CONCAT17(v136,v135)) && *((v69 as i64 + v55 + 0x71) as *mut i32) == v137 {
              /* kuna: unstructured goto to label_103acf220 */ panic!("kuna: unstructured goto to label_103acf220");
            }
          }
          v55 += 0x98;
          if !(v42 - v55 != 0) {
            break;
          }
        }
      }
    }
    v32 = &mut v54[1];
    if (5 <= v36 && (0x20 <= *(*v32 as *mut u64))) {
      __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtB2H_5range5RangejEQL2_DG0_INtB2F_5FnMutTjQL1_INtCslcihR9Z1ZAY_8document15DocumentBuilderL0_EEEp6OutputuEL2_QL1_IB48_L0_EEEp6OutputuEL_ENtNtB7_9allocator11RcAllocatorE15split_leaf_nodeCs5yj3heXl1W2_12delta_common(v54,v20,v33,0x1097650a0,v86,a2);
    }
    else {
      v144._8_8_ = v129;
      v144._0_8_ = v128;
      v145 = v130;
      v146 = v131;
      v147 = CONCAT71(v133,v132);
      v149 = ((v135 as [u8; 7]) >> 0x30) as u8;
      v148 = CONCAT71(v135,v134) as [u8; 7];
      v151 = ((v138 as [u8; 3]) >> 0x10) as u8;
      v150 = CONCAT35(v138,CONCAT41(v137,v136)) as [u8; 7];
      v153 = ((v139 as u64) >> 0x38) as u8;
      v152 = v139 as [u8; 7];
      v14._0_16_ = v20._0_16_;
      v141._8_8_ = v126;
      v141._0_8_ = v125 as u64;
      if 5 <= v36 { // branch-flip
        v44 = v36;
        v36 = *(*v32 as *mut u64);
      }
      else {
        v44 = 4;
      }
      v142._0_16_ = v7._0_16_;
      v143._0_16_ = v127._0_16_;
      if v36 != v44 { // branch-flip
        v32 = v31;
      }
      else {
        __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEj4_E21reserve_one_uncheckedCs5yj3heXl1W2_12delta_common(v53);
        v69 = *v53 as i64;
        v36 = *(*v32 as *mut u64);
      }
      v47 = (v69 as i64 + v36 * 0x98) as *mut u64;
      v47[4] = v142._0_8_;
      v47[5] = v142._8_8_;
      v47[6] = v143._0_8_;
      v47[7] = v143._8_8_;
      *v47 = v14._0_8_;
      v47[1] = v23 as u64;
      v47[2] = v141._0_8_;
      v47[3] = v141._8_8_;
      v47[0xc] = v147;
      v47[0xd] = CONCAT17(v149,v148);
      v47[0xe] = CONCAT17(v151,v150);
      v47[0xf] = CONCAT17(v153,v152);
      *(&mut v47[8] as *mut [u8; 16]) = v144._0_16_;
      v47[10] = v145;
      v47[0xb] = v146;
      v47[0x10] = v33 as u64;
      v47[0x11] = 0x1097650a0;
      *(&mut v47[0x12] as *mut u32) = v86;
      *(*v32 as *mut i64) = *(*v32 as *mut i64) + 1;
    }
  }
// label_103acf600:
  v37 = v37 - 1 & v37;
  v50 -= 1;
  if v50 == 0 {
    /* kuna: unstructured goto to label_103acf614 */ panic!("kuna: unstructured goto to label_103acf614");
  }
  /* kuna: unstructured goto to label_103acf4d4 */ panic!("kuna: unstructured goto to label_103acf4d4");
// label_103acf128:
  v14._0_16_ = *((v41 as i64 + 0x80) as *mut [u8; 16]);
  *((v41 as i64 + 0x80) as *mut *mut u64) = v33;
  *((v41 as i64 + 0x88) as *mut u8) = 0xa0;
  *((v41 as i64 + 0x89) as *mut u8) = b'P';
  *((v41 as i64 + 0x8a) as *mut u8) = b'v';
  *((v41 as i64 + 0x8b) as *mut u8) = b'\t';
  *((v41 as i64 + 0x8c) as *mut u8) = 0x1;
  *((v41 as i64 + 0x8d) as *mut u8) = b'\0';
  *((v41 as i64 + 0x8e) as *mut u8) = b'\0';
  *((v41 as i64 + 0x8f) as *mut u8) = b'\0';
  v63 = *SUB168(v14._0_16_,0) + -1;
  *SUB168(v14._0_16_,0) = v63;
  if v63 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB2p_3app3AppEEp6OutputuEL_E9drop_slowCs5yj3heXl1W2_12delta_common(v14);
  }
  /* kuna: unstructured goto to label_103acf600 */ panic!("kuna: unstructured goto to label_103acf600");
  v14._0_8_ = a1 as [u8; 8];
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuesubthread_eventRoute_to_subthreadSubthread_creation_failedinternal_error__entered_unreachable_code__invalid_Once_statethread_snapshot_must_match_the_editor_document_snapshotthinking_foldredaction_pill_,0x2b,v14,0x109764988,s_109765088);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(a2,v27);
}