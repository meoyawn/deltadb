// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1052007b8
// Symbol: __RNvMs0_NtCsd3o7nXBhynO_6thread13landed_changeNtB5_17LandResultDecoder5drain
// Demangled: <thread::landed_change::LandResultDecoder>::drain

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCsd3o7nXBhynO_6thread13landed_changeNtB5_17LandResultDecoder5drain(mut a0: *mut (), mut a1: u32, mut a2: *mut [u8; 16], mut a3: *mut [u8; 16])
{
  let mut v1: u32; // w13 | w14 | w15 | w16
  let mut v2: u64; // x0
  let mut v3: u64; // x1
  let mut v4: u32; // w15 | w16
  let mut v5: u16; // q0 | q1
  let mut v6: u16; // q1
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x10774e6b0 | ram 0x10774e6b8 | stack - 0x2c8 | stack - 0x2d0
  let mut v8: [u8; 16]; // q0 | x1:x0
  let mut v9: u64; // d0 | ram 0x10774e6b0 | stack - 0x2d0
  let mut v10: u64; // q0 | ram 0x10774e6b8 | stack - 0x2c8
  let mut v11: [u8; 16]; // q0 | q1 | stack - 0x290 | stack - 0x2f0 | w8 | x0 | x1 | x26 | x8 | x9
  let mut v12: *mut [u8; 16]; // stack - 0x1c0 | x22 | x25 | x8 | x9
  let mut v13: u32; // stack - 0xa0 | w8
  let mut v14: *mut [u8; 16]; // stack - 0xb8 | x1 | x10 | x8
  let mut v15: *mut [u8; 16]; // stack - 0xe8 | x8
  let mut v16: u64; // q0 | stack - 0x170 | stack - 0x240
  let mut v17: u64; // d0 | stack - 0x158 | stack - 0x228
  let mut v18: u64; // q0 | stack - 0x140 | stack - 0x210
  let mut v19: u64; // d0 | stack - 0x128 | stack - 0x1f8
  let mut v20: u64; // q0 | stack - 0x110 | stack - 0x1e0
  let mut v21: bool; // tmpzr | zr
  let mut v22: bool; // tmpzr | w8
  let mut v23: *mut [u8; 16]; // stack - 0x198 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x288 | stack - 0x2e8 | stack - 0x2f8 | stack - 0x300 | stack - 0x98 | stack - 0xa8 | x0 | x1 | x19 | x2 | x23 | x24 | x25 | x26 | x3 | x8 | x9
  let mut v24: *mut [u8; 16]; // stack - 0x290 | stack - 0x2f0 | x0 | x1 | x26 | x8 | x9
  let mut v25: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x278 | stack - 0x288 | stack - 0x290 | stack - 0x300 | stack - 0x98 | x0 | x1 | x10 | x19 | x2 | x22 | x23 | x24 | x25 | x26 | x3 | x8 | x9
  let mut v26: *mut [u8; 16]; // stack - 0x198 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x2a8 | stack - 0x2e8 | stack - 0xa8 | x1 | x19 | x23 | x24 | x26 | x8
  let mut v27: *mut [u8; 16]; // x1
  let mut v28: *mut [u8; 16]; // x1
  let mut v29: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x1b8 | stack - 0x278 | stack - 0x288 | stack - 0x290 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x308 | stack - 0x98 | stack - 0xd8 | x0 | x19 | x2 | x23 | x24 | x26 | x8 | x9
  let mut v30: i32; // w8
  let mut v31: *mut u64; // x8
  let mut v32: *mut u8; // x10 | x12 | x13 | x8
  let mut v33: i64; // x1 | x11 | x21 | x22 | x8 | x9
  let mut v34: u64; // x1 | x13 | x15 | x21 | x8 | x9
  let mut v35: *mut u8; // x10 | x11 | x9
  let mut v36: u64; // x9
  let mut v37: i64; // x10 | x11 | x19 | x9
  let mut v38: *mut [u8; 16]; // x9
  let mut v39: *mut i32; // x10
  let mut v40: *mut i32; // x10
  let mut v41: *mut u8; // x10 | x11 | x13 | x9
  let mut v42: *mut [u8; 16]; // stack - 0x278 | stack - 0x288 | stack - 0x2e8 | stack - 0x300 | stack - 0x308 | stack - 0x98 | stack - 0xb8 | stack - 0xd8 | x10 | x19 | x2 | x23 | x25 | x26 | x3 | x8 | x9
  let mut v43: *mut u8; // x10 | x11 | x13
  let mut v44: *mut u8; // x12
  let mut v45: u32; // stack - 0x2a8 | stack - 0x2dc | w11 | w13 | w8
  let mut v46: *mut u8; // x11 | x12 | x13 | x8
  let mut v47: u8; // w11 | w12 | w19 | w8
  let mut v48: *mut [u8; 16]; // stack - 0x198 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x288 | stack - 0x2e8 | stack - 0x300 | stack - 0x98 | stack - 0xa8 | x1 | x19 | x2 | x23 | x24 | x25 | x26 | x3 | x8
  let mut v49: u32; // w21
  let mut v50: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x290 | x0 | x12 | x22 | x24 | x26 | x8 | x9
  let mut v51: *mut [u8; 16]; // stack - 0x288 | stack - 0x300 | stack - 0x98 | x10 | x12 | x19 | x2 | x22 | x25 | x3 | x8 | x9
  let mut v52: *mut [u8; 16]; // stack - 0x278 | stack - 0x288 | stack - 0x2e8 | stack - 0x308 | stack - 0x98 | stack - 0xd8 | x19 | x23 | x26 | x9
  let mut v53: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x1b8 | stack - 0x278 | stack - 0x288 | stack - 0x290 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x308 | stack - 0x98 | stack - 0xd8 | x0 | x19 | x23 | x24 | x26 | x8 | x9
  let mut v54: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x1b8 | stack - 0x2b0 | x10 | x19 | x24 | x26 | x8
  let mut v55: *mut [u8; 16]; // stack - 0x1a8 | stack - 0x1b8 | stack - 0x290 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x2f8 | stack - 0xd8 | x0 | x10 | x19 | x23 | x24 | x26 | x8 | x9
  let mut v56: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x2d8 | x25 | x3 | x8 | x9
  let mut v57: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x2d8 | x25 | x3 | x8 | x9
  let mut v58: *mut [u8; 16]; // stack - 0x1a0 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x2e8 | x19 | x23 | x24 | x26 | x8
  let mut v59: *mut [u8; 16]; // stack - 0x2a0 | x2 | x27 | x8
  let mut v60: *mut [u8; 16]; // stack - 0x1c0 | x25 | x28 | x8 | x9
  let mut v61: u8; // b0 | w13 | w14 | w19 | w8 | w9
  let mut v62: u16; // h0 | q0 | q1
  let mut v63: u16; // h0 | q0
  let mut v64: u32; // s0
  let mut v65: [u8; 6]; // d0
  let mut v66: [u8; 16]; // d0 | q0
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: [u8; 16]; // d0 | q0
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: u8; // h0 | w12
  let mut v71: u8; // s0
  let mut v72: u8; // s0
  let mut v73: u8; // d0
  let mut v74: u8; // d0
  let mut v75: u8; // d0
  let mut v76: u8; // d0
  let mut v77: u8; // b1
  let mut v78: u16; // h1 | q0
  let mut v79: u32; // s1
  let mut v80: [u8; 6]; // d1
  let mut v81: [u8; 16]; // d1 | q1
  let mut v82: u8; // h1
  let mut v83: u8; // s1
  let mut v84: u8; // s1
  let mut v85: u8; // d1
  let mut v86: u8; // d1
  let mut v87: u8; // d1
  let mut v88: u8; // d1
  let mut v89: [u8; 16]; // b2 | d2 | h2 | q2 | s2
  let mut v90: u32; // stack - 0x2a8 | stack - 0x2dc | w8
  let mut v91: *mut (); // stack - 0x2b0 | x0 | x9
  let mut v92: *mut u8; // stack - 0x2a8 | stack - 0x2dc | stack - 0xb0 | w8 | x8 | x9
  let mut v93: u32; // stack - 0x294 | w10 | w8 | w9
  let mut v94: i64; // d0 | q0 | stack - 0x1b0 | stack - 0x280 | x8
  let mut v95: *mut [u8; 16]; // d0 | q0 | stack - 0x1a8 | stack - 0x278 | stack - 0x288 | stack - 0x300 | stack - 0x308 | stack - 0x98 | x19 | x2 | x23 | x25 | x26 | x3 | x8 | x9
  let mut v96: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x270
  let mut v97: *mut [u8; 16]; // d0 | q0 | stack - 0x198 | stack - 0x268
  let mut v98: u64; // d1 | q0 | stack - 0x190 | stack - 0x260
  let mut v99: u64; // d0 | q1 | stack - 0x188 | stack - 0x258
  let mut v100: u64; // d1 | q0 | stack - 0x180 | stack - 0x250
  let mut v101: u64; // d0 | q1 | stack - 0x178 | stack - 0x248
  let mut v102: u64; // d0 | q0 | stack - 0x170 | stack - 0x240
  let mut v103: u64; // d0 | q0 | stack - 0x168 | stack - 0x238
  let mut v104: u64; // d0 | q0 | stack - 0x160 | stack - 0x230
  let mut v105: u64; // d0 | q0 | stack - 0x158 | stack - 0x228
  let mut v106: u64; // d1 | q0 | stack - 0x150 | stack - 0x220
  let mut v107: u64; // d0 | q1 | stack - 0x148 | stack - 0x218
  let mut v108: u64; // d1 | q0 | stack - 0x140 | stack - 0x210
  let mut v109: u64; // d0 | q1 | stack - 0x138 | stack - 0x208
  let mut v110: u64; // d0 | q0 | stack - 0x130 | stack - 0x200
  let mut v111: u64; // d0 | q0 | stack - 0x128 | stack - 0x1f8
  let mut v112: u64; // d0 | q0 | stack - 0x120 | stack - 0x1f0
  let mut v113: u64; // d0 | q0 | stack - 0x118 | stack - 0x1e8
  let mut v114: u64; // d1 | q0 | stack - 0x110 | stack - 0x1e0
  let mut v115: u64; // d0 | q1 | stack - 0x108 | stack - 0x1d8
  let mut v116: u64; // q0 | stack - 0x100 | stack - 0x1d0 | x8
  let mut v117: u8; // stack - 0x1c8
  let mut v118: *mut [u8; 16]; // d0 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x288 | x24 | x26 | x9
  let mut v119: *mut (); // q0 | stack - 0x1b0 | stack - 0x280 | x0 | x20
  let mut v120: *mut [u8; 16]; // d0 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x278 | x24 | x26
  let mut v121: *mut [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x270 | stack - 0x2e8 | x19 | x23 | x26
  let mut v122: *mut [u8; 16]; // d0 | stack - 0x198 | stack - 0x268 | x19
  let mut v123: u64; // q0 | stack - 0x190 | stack - 0x260
  let mut v124: u64; // d0 | stack - 0x188 | stack - 0x258
  let mut v125: u64; // q0 | stack - 0x180 | stack - 0x250
  let mut v126: u64; // d0 | stack - 0x178 | stack - 0x248
  let mut v127: u64; // d0 | stack - 0x168 | stack - 0x238
  let mut v128: u64; // q0 | stack - 0x160 | stack - 0x230
  let mut v129: u64; // q0 | stack - 0x150 | stack - 0x220
  let mut v130: u64; // d0 | stack - 0x148 | stack - 0x218
  let mut v131: u64; // d0 | stack - 0x138 | stack - 0x208
  let mut v132: u64; // q0 | stack - 0x130 | stack - 0x200
  let mut v133: u64; // q0 | stack - 0x120 | stack - 0x1f0
  let mut v134: u64; // d0 | stack - 0x118 | stack - 0x1e8
  let mut v135: u64; // d0 | stack - 0x108 | stack - 0x1d8
  let mut v136: u64; // q0 | stack - 0x100 | stack - 0x1d0
  let mut v137: i64; // stack - 0xe0 | x1 | x8
  let mut v138: *mut [u8; 16]; // stack - 0xd8 | x19 | x2 | x23
  let mut v139: *mut u8; // d0 | stack - 0xb0 | stack - 0xd0
  let mut v140: *mut [u8; 16]; // q0 | stack - 0xa8 | stack - 0xc8 | x8
  let mut v141: *mut u8; // d0 | stack - 0xb0 | stack - 0xd0 | x8
  let mut v142: *mut [u8; 16]; // q0 | stack - 0xa8 | stack - 0xc8 | x1 | x19 | x8
  let mut v143: u32; // stack - 0x9c
  let mut v144: *mut [u8; 16]; // stack - 0x288 | stack - 0x300 | stack - 0x98 | x19 | x2 | x23 | x25 | x3 | x8
  
  v10 = dat_10774e6b8;
  v9 = dat_10774e6b0;
  v60 = *((a0 as i64 + 0x10) as *mut *mut [u8; 16]);
  if v60 == core::ptr::null_mut__ {
// label_105201fe8:
    v58 = core::ptr::null_mut__;
    v25 = *((a0 as i64 + 8) as *mut *mut [u8; 16]);
    v118 = &mut (*v58)[v25 as i64] as *mut u8; // return-dupe
    v120 = core::ptr::null_mut__;
    v12 = v25;
    v119 = a0;
    v121 = v58;
    __RNvXs18_NtCshxvaOLs88l5_5alloc6stringNtB6_5DrainNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
    return;
  }
  v29 = core::ptr::null_mut__;
// label_105200810:
  v59 = *((a0 as i64 + 8) as *mut *mut [u8; 16]);
  v57 = &mut (*v29)[*v59 as i64] as *mut [u8; 16];
  v61 = (*v57)[0];
  v33 = *((a0 as i64 + 0xb8) as *mut i64);
  if v61 != 0x60 && v33 != 0 {
    if *((a0 as i64 + 0xb0) as *mut i64) != 0 { // branch-flip
      if *((a0 as i64 + 0xb0) as *mut i64) == v33 {
        v33 = 0;
        /* kuna: unstructured goto to label_105200840 */ panic!("kuna: unstructured goto to label_105200840");
      }
    }
    else {
// label_105200840:
      *((a0 as i64 + 0xb0) as *mut i64) = v33;
    }
    *((a0 as i64 + 0xb8) as *mut u64) = 0;
  }
  v34 = *((a0 as i64 + 0x28) as *mut u64);
  v58 = v29;
  if *((a0 as i64 + 0xc0) as *mut u8) & 1 == 0 {
    if v34 != 0 { // branch-flip
      v35 = *((a0 as i64 + 0x20) as *mut *mut u8);
      v47 = *v35;
      if v47 != b' ' { // branch-flip
        v41 = v35;
        v43 = &mut v35[1];
      }
      else {
        if v34 == 1 {
          /* kuna: unstructured goto to label_105200914 */ panic!("kuna: unstructured goto to label_105200914");
        }
        v47 = v35[1];
        if v47 != b' ' { // branch-flip
          v41 = &mut v35[1];
          v43 = &mut v35[2];
        }
        else {
          if v34 == 2 {
            /* kuna: unstructured goto to label_105200914 */ panic!("kuna: unstructured goto to label_105200914");
          }
          v47 = v35[2];
          if v47 != b' ' { // branch-flip
            v41 = &mut v35[2];
            v43 = &mut v35[3];
          }
          else {
            if v34 == 3 {
              /* kuna: unstructured goto to label_105200914 */ panic!("kuna: unstructured goto to label_105200914");
            }
            v47 = v35[3];
            v41 = &mut v35[3];
            v43 = &mut v35[4];
          }
        }
      }
      if (((v47 != b'~' && (v47 != b'`')) || (v43 == &mut v35[v34])) || (&mut v41[2] == &mut v35[v34])) {
        /* kuna: unstructured goto to label_105200914 */ panic!("kuna: unstructured goto to label_105200914");
      }
      v49 = (*v43 != v47 || v41[2] != v47) as u32;
      v39 = *((a0 as i64 + 0x20) as *mut *mut i32);
    }
    else {
// label_105200914:
      v49 = 1;
      v39 = *((a0 as i64 + 0x20) as *mut *mut i32);
    }
    if 4 <= v34 {
      /* kuna: unstructured goto to label_105200924 */ panic!("kuna: unstructured goto to label_105200924");
    }
// label_105200934:
    loop {
      if v34 == 0 {
        /* kuna: unstructured goto to label_105200954 */ panic!("kuna: unstructured goto to label_105200954");
      }
      v40 = (v39 as i64 + 1) as *mut i32;
      v47 = *(v39 as *mut u8);
      v34 -= 1;
      v39 = v40;
      if !(v47 == b' ') {
        break;
      }
    }
    if v47 == b'\t' {
      /* kuna: unstructured goto to label_105200950 */ panic!("kuna: unstructured goto to label_105200950");
    }
    v93 = v49 ^ 1;
    if v93 == 0 {
      /* kuna: unstructured goto to label_10520097c */ panic!("kuna: unstructured goto to label_10520097c");
    }
    /* kuna: unstructured goto to label_105200a24 */ panic!("kuna: unstructured goto to label_105200a24");
  }
  v49 = 0;
  v39 = *((a0 as i64 + 0x20) as *mut *mut i32);
  if v34 <= 3 {
    /* kuna: unstructured goto to label_105200934 */ panic!("kuna: unstructured goto to label_105200934");
  }
// label_105200924:
  if *v39 != 0x20202020 {
    /* kuna: unstructured goto to label_105200934 */ panic!("kuna: unstructured goto to label_105200934");
  }
// label_105200950:
  v34 = 1;
// label_105200954:
  v93 = v34 as u32 | v49 ^ 1;
  if v93 & 1 != 0 {
    /* kuna: unstructured goto to label_105200a24 */ panic!("kuna: unstructured goto to label_105200a24");
  }
// label_10520097c:
  if (*((a0 as i64 + 0xb0) as *mut i64) != 0 || (*((a0 as i64 + 0xc2) as *mut u8) & 1 != 0)) {
    /* kuna: unstructured goto to label_105200a24 */ panic!("kuna: unstructured goto to label_105200a24");
  }
  if v29 != core::ptr::null_mut__ {
    if v60 <= v29 { // branch-flip
      if v60 != v29 {
        /* kuna: unstructured goto to label_105202108 */ panic!("kuna: unstructured goto to label_105202108");
      }
    }
    else if (v61 as u8) <= 0xbf {
      /* kuna: unstructured goto to label_105202108 */ panic!("kuna: unstructured goto to label_105202108");
    }
  }
  v54 = (v60 as i64 - v29 as i64) as *mut [u8; 16];
  if (v54 == core::ptr::null_mut__ || (v61 != 0x3c)) {
    /* kuna: unstructured goto to label_105200a24 */ panic!("kuna: unstructured goto to label_105200a24");
  }
  v61 = *((a0 as i64 + 0xc3) as *mut u8);
  v48 = (v61 as u64) as *mut [u8; 16];
  v52 = 0xe as *mut [u8; 16];
  if v61 == 0 {
    v52 = 0xc as *mut [u8; 16];
  }
  v50 = 0x1090f1618 as *mut [u8; 16];
  if v61 == 0 {
    v50 = 0x1090f160c as *mut [u8; 16];
  }
  if v52 <= v54 {
    v25 = v52;
    if memcmp(v50,&mut (*v29)[*v59 as i64],v52 as u64) != 0 {
      /* kuna: unstructured goto to label_105200a00 */ panic!("kuna: unstructured goto to label_105200a00");
    }
    if v61 == 0 {
      if *(*v57 as *mut i64) == 0x65722d646e616c3c && *(&mut (*v57)[8] as *mut i32) == 0x746c7573 {
        v55 = core::ptr::null_mut__;
        v51 = &mut v54[-1][4] as *mut [u8; 16];
        v15 = core::ptr::null_mut__;
        v137 = 8;
        v138 = core::ptr::null_mut__;
        v8._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(&mut (*v57)[0xc],v51);
        v24 = SUB168(v8._0_16_,8);
        v23 = SUB168(v8._0_16_,0);
        if v24 == 0x1 as *mut [u8; 16] {
          /* kuna: unstructured goto to label_105201260 */ panic!("kuna: unstructured goto to label_105201260");
        }
// label_105201244:
        v53 = v55;
        if v24 != core::ptr::null_mut__ {
          if *(*v23 as *mut i16) != 0x3e2f {
            v61 = (*v23)[0];
            loop {
              if v61 == 0x3e {
                v92 = core::ptr::null_mut__;
                v37 = -1;
                v33 = 1;
                /* kuna: unstructured goto to label_105201b34 */ panic!("kuna: unstructured goto to label_105201b34");
              }
              if v51 <= v24 {
                /* kuna: unstructured goto to label_105201d98 */ panic!("kuna: unstructured goto to label_105201d98");
              }
              v55 = v23;
              v51 = core::ptr::null_mut__;
              loop {
                v50 = v51;
                if v55 == &mut (*v24)[*v23 as i64] as *mut [u8; 16] {
                  /* kuna: unstructured goto to label_1052018d4 */ panic!("kuna: unstructured goto to label_1052018d4");
                }
                v51 = &mut (*v55)[1] as *mut [u8; 16];
                v45 = ((*v55)[0] as u8) as u32;
                if ((*v55)[0] as u8) <= 0xff {
                  v1 = (*v55)[1] as u8 & 0x3f;
                  if 0xe0 <= v45 { // branch-flip
                    v1 = (*v55)[2] as u8 & 0x3f | v1 << 6;
                    if 0xf0 <= v45 { // branch-flip
                      v51 = &mut (*v55)[4] as *mut [u8; 16];
                      v45 = (*v55)[3] as u8 & 0x3f | v1 << 6 | (v45 & 7) << 0x12;
                    }
                    else {
                      v51 = &mut (*v55)[3] as *mut [u8; 16];
                      v45 = v1 | (v45 & 0x1f) << 0xc;
                    }
                  }
                  else {
                    v51 = &mut (*v55)[2] as *mut [u8; 16];
                    v45 = v1 | (v45 & 0x1f) << 6;
                  }
                }
                v33 = v50 as i64 - v55 as i64;
                v55 = v51;
                v51 = (v33 + v51 as i64) as *mut [u8; 16];
                if !((v45 == 0x2d || 0xfffffff6 <= v45 - 0x3a) || 0xffffffe6 <= (v45 & 0xffffffdf) - 0x5b) {
                  break;
                }
              }
              if v24 == v50 {
// label_1052018d4:
                v50 = 0x3 as *mut [u8; 16];
                /* kuna: unstructured goto to label_105201da4 */ panic!("kuna: unstructured goto to label_105201da4");
              }
              if v50 == core::ptr::null_mut__ {
// label_105201d98:
                v12 = 0x4 as *mut [u8; 16];
                /* kuna: unstructured goto to label_105201da0 */ panic!("kuna: unstructured goto to label_105201da0");
              }
              v34 = v24 as i64 - v50 as i64;
              if v24 < v50 || v34 == 0 {
                /* kuna: unstructured goto to label_105202198 */ panic!("kuna: unstructured goto to label_105202198");
              }
              v32 = &mut (*v50)[*v23 as i64];
              if (*v32 as u8) <= 0xbf {
                /* kuna: unstructured goto to label_105202198 */ panic!("kuna: unstructured goto to label_105202198");
              }
              v53 = (v34 - 2) as *mut [u8; 16];
              if v34 <= 1 {
                if (v34 != 1 || (*v32 != 0x3d)) {
                  /* kuna: unstructured goto to label_105201d98 */ panic!("kuna: unstructured goto to label_105201d98");
                }
// label_105201d88:
                v12 = 0x3 as *mut [u8; 16];
                v50 = 0x3 as *mut [u8; 16];
                /* kuna: unstructured goto to label_105201da4 */ panic!("kuna: unstructured goto to label_105201da4");
              }
              v24 = &mut v32[2] as *mut [u8; 16];
              if *(v32 as *mut i16) != 0x223d {
                /* kuna: unstructured goto to label_105201d98 */ panic!("kuna: unstructured goto to label_105201d98");
              }
              v11._8_8_ = v53 as u64;
              v11._0_8_ = v24 as u64;
              v94 = core::ptr::null_mut__;
              v97 = CONCAT71(v97._1_7_,1) as *mut [u8; 16];
              v96 = 0x2200000022 as *mut [u8; 16];
              v95 = v53;
              __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v13,v11);
              if v13 & 1 == 0 {
                /* kuna: unstructured goto to label_105201d88 */ panic!("kuna: unstructured goto to label_105201d88");
              }
              v51 = v144;
              if v144 != core::ptr::null_mut__ {
                v55 = v24;
                if v53 <= v144 { // branch-flip
                  if v144 != v53 {
                    /* kuna: unstructured goto to label_1052021b0 */ panic!("kuna: unstructured goto to label_1052021b0");
                  }
                }
                else if ((*v144)[*v24 as i64] as u8) <= 0xbf {
                  /* kuna: unstructured goto to label_1052021b0 */ panic!("kuna: unstructured goto to label_1052021b0");
                }
              }
              v14 = core::ptr::null_mut__;
              v141 = 0x1 as *mut u8;
              v142 = core::ptr::null_mut__;
              v11._8_8_ = v144 as u64;
              v94 = core::ptr::null_mut__;
              v95 = v144;
              v97 = CONCAT71(v97._1_7_,1) as *mut [u8; 16];
              v96 = 0x2600000026 as *mut [u8; 16];
              a3 = v144;
              __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v13,v11);
              v55 = v24;
              if CONCAT44(v143,v13) != 1 { // branch-flip
                v42 = core::ptr::null_mut__;
                v92 = 0x1 as *mut u8;
                v26 = core::ptr::null_mut__;
                v25 = v51;
              }
              else {
                v26 = core::ptr::null_mut__;
                v92 = 0x1 as *mut u8;
                v48 = v51;
                v42 = v51;
                loop {
                  v52 = v144;
                  if v144 != core::ptr::null_mut__ {
                    v25 = v42; // branch-flip
                    if v42 <= v144 {
                      if v42 != v144 {
                        /* kuna: unstructured goto to label_105202164 */ panic!("kuna: unstructured goto to label_105202164");
                      }
                    }
                    else if ((*v144)[*v55 as i64] as u8) <= 0xbf {
                      /* kuna: unstructured goto to label_105202164 */ panic!("kuna: unstructured goto to label_105202164");
                    }
                    v48 = v26;
                    if ((v14 as i64 - v26 as i64) as *mut [u8; 16]) < v144 {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v26,v144,1,1);
                      v92 = v141;
                      v48 = v142;
                    }
                    v25 = v52;
                    memcpy(&mut v92[v48 as i64],v55,v52 as u64);
                    v26 = &mut (*v52)[*v48 as i64] as *mut [u8; 16];
                    v142 = v26; // branch-flip
                    if v42 <= v52 {
                      if v42 != v52 {
                        /* kuna: unstructured goto to label_105202180 */ panic!("kuna: unstructured goto to label_105202180");
                      }
                    }
                    else if ((*v52)[*v55 as i64] as u8) <= 0xbf {
                      /* kuna: unstructured goto to label_105202180 */ panic!("kuna: unstructured goto to label_105202180");
                    }
                  }
                  a3 = (v42 as i64 - v52 as i64) as *mut [u8; 16];
                  v55 = &mut (*v52)[*v55 as i64] as *mut [u8; 16];
                  if a3 <= (0x4 as *mut [u8; 16]) {
                    if a3 == 0x4 as *mut [u8; 16] {
                      /* kuna: unstructured goto to label_105201564 */ panic!("kuna: unstructured goto to label_105201564");
                    }
// label_105201ac0:
                    v53 = v52;
                    if v14 != core::ptr::null_mut__ {
                      v25 = 0x1 as *mut [u8; 16];
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v141);
                    }
                    /* kuna: unstructured goto to label_105201ad4 */ panic!("kuna: unstructured goto to label_105201ad4");
                  }
                  if *(*v55 as *mut i32) != 0x706d6126 || (*v55)[4] != 0x3b { // branch-flip
                    if a3 != 0x5 as *mut [u8; 16] { // branch-flip
                      if *(*v55 as *mut i32) != 0x6f757126 || *(&mut (*v55)[4] as *mut i16) != 0x3b74 { // branch-flip
                        if *(*v55 as *mut i32) != 0x6f706126 || *(&mut (*v55)[4] as *mut i16) != 0x3b73 {
                          /* kuna: unstructured goto to label_105201564 */ panic!("kuna: unstructured goto to label_105201564");
                        }
                        v47 = b'\'';
                      }
                      else {
                        v47 = b'\"';
                      }
                      v52 = 0x6 as *mut [u8; 16];
                    }
                    else {
// label_105201564:
                      if *(*v55 as *mut i32) != 0x3b746c26 { // branch-flip
                        if *(*v55 as *mut i32) != 0x3b746726 {
                          /* kuna: unstructured goto to label_105201ac0 */ panic!("kuna: unstructured goto to label_105201ac0");
                        }
                        v47 = b'>';
                      }
                      else {
                        v47 = b'<';
                      }
                      v52 = 0x4 as *mut [u8; 16];
                    }
                  }
                  else {
                    v47 = b'&';
                    v52 = 0x5 as *mut [u8; 16];
                  }
                  v56 = v57;
                  if v14 == v26 {
                    v25 = 0x1 as *mut [u8; 16];
                    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v26,1,1,1);
                    v56 = a3;
                  }
                  v141[v26 as i64] = v47;
                  v26 = &mut (*v26)[1] as *mut [u8; 16];
                  v42 = (a3 as i64 - v52 as i64) as *mut [u8; 16];
                  v92 = v141;
                  v142 = v26;
                  if v52 <= a3 && v42 != core::ptr::null_mut__ {
                    if ((*v52)[*v55 as i64] as u8) < 0xc0 {
                      /* kuna: unstructured goto to label_105202134 */ panic!("kuna: unstructured goto to label_105202134");
                    }
                  }
                  else if v42 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_105202134 */ panic!("kuna: unstructured goto to label_105202134");
                  }
                  v55 = &mut (*v52)[*v55 as i64] as *mut [u8; 16];
                  v11._8_8_ = v42 as u64;
                  v11._0_8_ = v55 as u64;
                  v94 = core::ptr::null_mut__;
                  v97 = CONCAT71(v97._1_7_,1) as *mut [u8; 16];
                  v96 = 0x2600000026 as *mut [u8; 16];
                  v95 = v42;
                  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v13,v11);
                  v48 = v26;
                  if !(v13 & 1 != 0) {
                    break;
                  }
                }
                v25 = v42;
                v42 = v14;
              }
              if v25 <= ((v42 as i64 - v26 as i64) as *mut [u8; 16]) { // branch-flip
                if v25 != core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_105201668 */ panic!("kuna: unstructured goto to label_105201668");
                }
              }
              else {
                a3 = 0x1 as *mut [u8; 16];
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v14,v26,v25,1,1);
                v92 = v141;
                v26 = v142;
// label_105201668:
                memcpy(&mut v92[v26 as i64],v55,v25 as u64);
                v42 = v14;
              }
              v55 = v138;
              v140 = &mut (*v25)[*v26 as i64] as *mut [u8; 16];
              v139 = v141;
              v142 = v140;
              if v42 == 0xffffffffffffffff as *mut [u8; 16] {
// label_105201ad4:
                v12 = 0x4 as *mut [u8; 16];
                /* kuna: unstructured goto to label_105201adc */ panic!("kuna: unstructured goto to label_105201adc");
              }
              v11._8_8_ = v140 as u64;
              v11._0_8_ = v141 as u64;
              if v138 == v15 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCsdUSM20XaA0S_8indexmap6BucketNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtB1n_5delta17LocalRepositoryIdEE8grow_oneCsd3o7nXBhynO_6thread(&mut v15);
              }
              v31 = (v137 + v55 as i64 * 0x28) as *mut u64;
              *v31 = v23 as u64;
              v31[1] = v50 as u64;
              v31[2] = v42 as u64;
              *(&mut v31[3] as *mut [u8; 16]) = v11._0_16_;
              v55 = &mut (*v55)[1] as *mut [u8; 16];
              v25 = &mut (*v51)[1] as *mut [u8; 16];
              v138 = v55;
              if v51 != 0xffffffffffffffff as *mut [u8; 16] {
                if v53 <= v25 { // branch-flip
                  if v53 != v25 {
                    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v53); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                  }
                }
                else if ((*v25)[*v24 as i64] as u8) <= 0xbf {
                  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v53);
                }
              }
              v51 = (v53 as i64 - v25 as i64) as *mut [u8; 16];
              v8._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(&mut (*v25)[*v24 as i64],v51);
              v24 = SUB168(v8._0_16_,8);
              v23 = SUB168(v8._0_16_,0);
              if v24 != 0x1 as *mut [u8; 16] {
                /* kuna: unstructured goto to label_105201244 */ panic!("kuna: unstructured goto to label_105201244");
              }
// label_105201260:
              v61 = (*v23)[0];
              v53 = v55;
              if v61 == 0x2f {
                /* kuna: unstructured goto to label_105201b00 */ panic!("kuna: unstructured goto to label_105201b00");
              }
            }
          }
          v92 = 0x1 as *mut u8;
          v37 = -2;
          v33 = 2;
// label_105201b34:
          v32 = &mut (*v23)[v33];
          v52 = &mut (*v24)[v37] as *mut [u8; 16];
          if v52 != core::ptr::null_mut__ {
            v55 = core::ptr::null_mut__;
            v46 = v32;
            /* kuna: unstructured goto to label_105201b74 */ panic!("kuna: unstructured goto to label_105201b74");
          }
          v55 = core::ptr::null_mut__;
          /* kuna: unstructured goto to label_105201c68 */ panic!("kuna: unstructured goto to label_105201c68");
        }
// label_105201b00:
        v12 = 0x3 as *mut [u8; 16];
        v50 = 0x3 as *mut [u8; 16];
        /* kuna: unstructured goto to label_105201da4 */ panic!("kuna: unstructured goto to label_105201da4");
      }
      if v54 <= (0xc as *mut [u8; 16]) {
        v34 = (*(*v57 as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(*v57 as *mut u64) & 0xff00ff00ff00ff) << 8;
        v34 = (v34 & 0xffff0000ffff0000) >> 0x10 | (v34 & 0xffff0000ffff) << 0x10;
        v34 = v34 >> 0x20 | v34 << 0x20;
        v36 = 0x3c6c616e642d7265;
        if v34 != 0x3c6c616e642d7265 { // branch-flip
// label_105201a98:
          v30 = 1;
          if v34 < v36 {
            v30 = -1;
          }
        }
        else {
          v45 = (*(&mut (*v57)[8] as *mut u32) & 0xff00ff00) >> 8 | (*(&mut (*v57)[8] as *mut u32) & 0xff00ff) << 8;
          v45 = v45 >> 0x10 | v45 << 0x10;
          v34 = v45 as u64;
          if v45 != 0x73756c74 {
            v36 = 0x73756c74;
            /* kuna: unstructured goto to label_105201a98 */ panic!("kuna: unstructured goto to label_105201a98");
          }
          v30 = 0;
        }
        v50 = 0x3 as *mut [u8; 16];
        if v30 != 0 {
          v50 = 0x4 as *mut [u8; 16];
        }
        v32 = core::ptr::null_mut__;
        if (0x2 as *mut [u8; 16]) <= v50 {
          v32 = &mut v50[-1][0xe];
        }
        if v32 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105201e04 */ panic!("kuna: unstructured goto to label_105201e04");
        }
        /* kuna: unstructured goto to label_105201008 */ panic!("kuna: unstructured goto to label_105201008");
      }
      v50 = 0x4 as *mut [u8; 16];
      v32 = 0x2 as *mut u8;
      /* kuna: unstructured goto to label_105201e04 */ panic!("kuna: unstructured goto to label_105201e04");
    }
    v50 = 0xffffffffffffffff as *mut [u8; 16];
    v11._0_8_ = 0xffffffffffffffff;
    v25 = 0xe as *mut [u8; 16];
    v21 = v54 == 0xe as *mut [u8; 16];
    if v54 <= (0xe as *mut [u8; 16]) {
      /* kuna: unstructured goto to label_10520108c */ panic!("kuna: unstructured goto to label_10520108c");
    }
    /* kuna: unstructured goto to label_105200d94 */ panic!("kuna: unstructured goto to label_105200d94");
  }
// label_105200a00:
  if (a1 & 1 == 0 && (v52 >= v54)) {
    if memcmp(&mut (*v29)[*v59 as i64],v50,v54 as u64) != 0 {
      /* kuna: unstructured goto to label_105200a24 */ panic!("kuna: unstructured goto to label_105200a24");
    }
    /* kuna: unstructured goto to label_105202030 */ panic!("kuna: unstructured goto to label_105202030");
  }
  /* kuna: unstructured goto to label_105200a24 */ panic!("kuna: unstructured goto to label_105200a24");
// label_105201b74:
  loop {
    v44 = &mut v46[1];
    v45 = *v46 as u32;
    v34 = v45 as u64;
    if (*v46 as u8) <= 0xff {
      if 0xe0 <= v45 { // branch-flip
        v1 = v46[2] & 0x3f | (v46[1] & 0x3f) << 6;
        if 0xf0 <= v45 { // branch-flip
          v44 = &mut v46[4];
          v34 = (v46[3] & 0x3f | v1 << 6 | (v45 & 7) << 0x12) as u64;
        }
        else {
          v44 = &mut v46[3];
          v34 = (v1 | (v45 & 0x1f) << 0xc) as u64;
        }
      }
      else {
        v44 = &mut v46[2];
        v34 = (v46[1] & 0x3f | (v45 & 0x1f) << 6) as u64;
      }
    }
    v45 = v34 as u32;
    if v45 != 0x20 {
      if v45 == 10 {
        /* kuna: unstructured goto to label_105201c68 */ panic!("kuna: unstructured goto to label_105201c68");
      }
      if 5 <= v45 - 9 {
        if v45 <= 0x84 {
          /* kuna: unstructured goto to label_105201c68 */ panic!("kuna: unstructured goto to label_105201c68");
        }
        v1 = v45 >> 8;
        if 0x20 <= v1 { // branch-flip
          if v1 != 0x20 { // branch-flip
            if (v1 != 0x30 || (v45 != 0x3000)) {
              /* kuna: unstructured goto to label_105201c68 */ panic!("kuna: unstructured goto to label_105201c68");
            }
          }
          else {
            v61 = (WHITESPACE_MAP[v34 & 0xff] as u8) >> 1;
// label_105201b60:
            if v61 & 1 == 0 {
              /* kuna: unstructured goto to label_105201c68 */ panic!("kuna: unstructured goto to label_105201c68");
            }
          }
        }
        else {
          if v1 == 0 {
            v61 = WHITESPACE_MAP[v34 & 0xff] as u8;
            /* kuna: unstructured goto to label_105201b60 */ panic!("kuna: unstructured goto to label_105201b60");
          }
          if (v1 != 0x16 || (v45 != 0x1680)) {
            /* kuna: unstructured goto to label_105201c68 */ panic!("kuna: unstructured goto to label_105201c68");
          }
        }
      }
    }
    v55 = &mut v44[v55 as i64 - v46 as i64] as *mut [u8; 16];
    v46 = v44;
    if !(v44 != &mut v32[v52 as i64]) {
      break;
    }
  }
  v55 = v52;
// label_105201c68:
  if (v52 != v55 && (v32[v55 as i64] != 10)) {
// label_105201adc:
    v50 = 0x4 as *mut [u8; 16];
  }
  else {
    if v53 != core::ptr::null_mut__ {
      v37 = v53 as i64 * 0x28;
      v33 = v137 + 0x10;
      loop {
        if ((*((v33 + -8) as *mut i64) == 7 && (**((v33 + -0x10) as *mut *mut i32) == 0x6374756f && *((*((v33 + -0x10) as *mut *mut i32) as i64 + 3) as *mut i32) == 0x656d6f63)) && (v2 = *((v33 + 8) as *mut u64), v3 = *((v33 + 0x10) as *mut u64), SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(v2,v3),8) != 0)) {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v33);
          if v11._0_8_ != -1 {
            if v94 != 0x6 as *mut () {
// label_105201d48:
              v12 = 0x4 as *mut [u8; 16];
              if v11._0_8_ != 0 {
                v25 = 0x1 as *mut [u8; 16];
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_,1);
              }
              /* kuna: unstructured goto to label_105201da0 */ panic!("kuna: unstructured goto to label_105201da0");
            }
            if *(v11._8_8_ as *mut i32) != 0x646e616c || *((v11._8_8_ + 4) as *mut i16) != 0x6465 { // branch-flip
              v53 = v52;
              if *(v11._8_8_ as *mut i32) != 0x6c696166 || *((v11._8_8_ + 4) as *mut i16) != 0x6465 {
                /* kuna: unstructured goto to label_105201d48 */ panic!("kuna: unstructured goto to label_105201d48");
              }
              v50 = 0x1 as *mut [u8; 16];
            }
            else {
              v50 = core::ptr::null_mut__;
            }
            if v11._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_,1);
            }
            __RNCNvNtCsd3o7nXBhynO_6thread13landed_change17parse_opening_tags0_0B5_(v11,v137,v138,_ci_statusci_urlunknown_,9);
            if v11._0_8_ != -1 { // branch-flip
              if v94 != 0x6 as *mut () { // branch-flip
                v48 = 0xffffffffffffffff as *mut [u8; 16];
              }
              else if *(v11._8_8_ as *mut i32) != 0x73736170 || *((v11._8_8_ + 4) as *mut i16) != 0x6465 { // branch-flip
                v48 = 0x1 as *mut [u8; 16];
                if *(v11._8_8_ as *mut i32) != 0x6c696166 || *((v11._8_8_ + 4) as *mut i16) != 0x6465 {
                  v48 = 0xffffffffffffffff as *mut [u8; 16];
                }
              }
              else {
                v48 = core::ptr::null_mut__;
              }
              if v11._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_,1);
              }
            }
            else {
              v48 = 0xffffffffffffffff as *mut [u8; 16];
            }
            __RNCNvNtCsd3o7nXBhynO_6thread13landed_change17parse_opening_tags0_0B5_(&mut v16,v137,v138,_targettarget_urlcommitcommit_urlci_statusci_urlunknown_,6);
            __RNCNvNtCsd3o7nXBhynO_6thread13landed_change17parse_opening_tags0_0B5_(&mut v17,v137,v138,_target_urlcommitcommit_urlci_statusci_urlunknown_,10);
            __RNCNvNtCsd3o7nXBhynO_6thread13landed_change17parse_opening_tags0_0B5_(&mut v18,v137,v138,_commitcommit_urlci_statusci_urlunknown_,6);
            __RNCNvNtCsd3o7nXBhynO_6thread13landed_change17parse_opening_tags0_0B5_(&mut v19,v137,v138,_commit_urlci_statusci_urlunknown_,10);
            a3 = 0x1090f2466 as *mut [u8; 16];
            __RNCNvNtCsd3o7nXBhynO_6thread13landed_change17parse_opening_tags0_0B5_(&mut v20,v137,v138,_ci_urlunknown_,6);
            v12 = v50;
            v122 = v48;
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejENtNtB7_6string6StringEENtNtBL_4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v15);
            if v15 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v137,v15 as i64 * 0x28,8);
            }
            v25 = (v54 as i64 - v52 as i64) as *mut [u8; 16];
            v32 = core::ptr::null_mut__;
            if (0x2 as *mut [u8; 16]) <= v50 {
              v32 = &mut v50[-1][0xe];
            }
            /* kuna: unstructured goto to label_105201fd4 */ panic!("kuna: unstructured goto to label_105201fd4");
          }
          break;
        }
        v33 += 0x28;
        v37 -= 0x28;
        if !(v37 != 0) {
          break;
        }
      }
    }
    v12 = 0x4 as *mut [u8; 16];
// label_105201da0:
    v50 = 0x4 as *mut [u8; 16];
  }
// label_105201da4:
  if v138 != core::ptr::null_mut__ {
    v53 = (v137 + 0x18) as *mut [u8; 16];
    v55 = v138;
    loop {
      if *(&mut v53[-1][8] as *mut i64) != 0 {
        v25 = 0x1 as *mut [u8; 16];
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*v53 as *mut u64));
      }
      v53 = &mut v53[2][8] as *mut [u8; 16];
      v55 = &mut v55[-1][0xf] as *mut [u8; 16];
      if !(v55 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v48 = core::ptr::null_mut__;
  if v15 != core::ptr::null_mut__ {
    v25 = 0x8 as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v137,v15 as i64 * 0x28);
  }
  v52 = v53;
  v32 = core::ptr::null_mut__;
  if (0x2 as *mut [u8; 16]) <= v50 {
    v32 = &mut v50[-1][0xe];
  }
// label_105201fd4:
  if v32 != core::ptr::null_mut__ { // branch-flip
// label_105201e04:
    if (v32 == 0x1 as *mut u8 && (a1 & 1 == 0)) {
      if v54 <= (0x1000 as *mut [u8; 16]) {
        /* kuna: unstructured goto to label_105202030 */ panic!("kuna: unstructured goto to label_105202030");
      }
    }
  }
  else {
// label_105201008:
    v109 = v131;
    v110 = v132;
    v111 = v19;
    v112 = v133;
    v113 = v134;
    v114 = v20;
    v115 = v135;
    v116 = v136;
    v101 = v126;
    v102 = v16;
    v103 = v127;
    v104 = v128;
    v105 = v17;
    v106 = v129;
    v107 = v130;
    v108 = v18;
    v94 = v119;
    v95 = v120;
    v96 = v121;
    v97 = v122;
    v98 = v123;
    v99 = v124;
    v100 = v125;
    v11._8_8_ = v118 as u64;
    v11._0_8_ = v50 as u64;
    v90 = v92 as u32;
    v117 = SUB81(v92,0);
    if v25 != core::ptr::null_mut__ { // branch-flip
      v21 = v25 == v54;
      if v25 < v54 {
// label_105200d94:
        v55 = v29;
        if ((*v25)[*v57 as i64] as u8) <= 0xbf {
          /* kuna: unstructured goto to label_10520214c */ panic!("kuna: unstructured goto to label_10520214c");
        }
        v55 = (v54 as i64 - v25 as i64) as *mut [u8; 16];
        v45 = v90;
        /* kuna: unstructured goto to label_1052018f4 */ panic!("kuna: unstructured goto to label_1052018f4");
      }
// label_10520108c:
      v55 = v29;
      if !v21 {
        /* kuna: unstructured goto to label_10520214c */ panic!("kuna: unstructured goto to label_10520214c");
      }
    }
    else {
      v25 = core::ptr::null_mut__;
      v55 = v54;
      v45 = v92 as u32;
      v109 = v131;
      v110 = v132;
      v111 = v19;
      v112 = v133;
      v113 = v134;
      v114 = v20;
      v115 = v135;
      v116 = v136;
      v101 = v126;
      v102 = v16;
      v103 = v127;
      v104 = v128;
      v105 = v17;
      v106 = v129;
      v107 = v130;
      v108 = v18;
      v94 = v119;
      v95 = v120;
      v96 = v121;
      v97 = v122;
      v98 = v123;
      v99 = v124;
      v100 = v125;
// label_1052018f4:
      if v55 != core::ptr::null_mut__ {
        v24 = core::ptr::null_mut__;
        v32 = &mut (*v25)[*v57 as i64];
        loop {
          v46 = &mut v32[1];
          v1 = *v32 as u32;
          if (*v32 as u8) < b'\0' {
            if 0xe0 <= v1 { // branch-flip
              v4 = v32[2] & 0x3f | (v32[1] & 0x3f) << 6;
              if 0xf0 <= v1 { // branch-flip
                v46 = &mut v32[4];
                v1 = v32[3] & 0x3f | v4 << 6 | (v1 & 7) << 0x12;
              }
              else {
                v46 = &mut v32[3];
                v1 = v4 | (v1 & 0x1f) << 0xc;
              }
            }
            else {
              v46 = &mut v32[2];
              v1 = v32[1] & 0x3f | (v1 & 0x1f) << 6;
            }
          }
          v90 = v45;
          if v1 != 0x20 {
            if v1 != 10 {
              if v1 - 9 <= 4 {
                /* kuna: unstructured goto to label_1052010cc */ panic!("kuna: unstructured goto to label_1052010cc");
              }
              if 0x85 <= v1 {
                v4 = v1 >> 8;
                if 0x20 <= v4 { // branch-flip
                  if v4 != 0x20 { // branch-flip
                    if (v4 == 0x30 && (v1 == 0x3000)) {
                      /* kuna: unstructured goto to label_1052010cc */ panic!("kuna: unstructured goto to label_1052010cc");
                    }
                  }
                  else {
                    v61 = (WHITESPACE_MAP[v1 as u64 & 0xff] as u8) >> 1;
// label_1052010c8:
                    if v61 & 1 != 0 {
                      /* kuna: unstructured goto to label_1052010cc */ panic!("kuna: unstructured goto to label_1052010cc");
                    }
                  }
                }
                else {
                  if v4 == 0 {
                    v61 = WHITESPACE_MAP[v1 as u64 & 0xff] as u8;
                    /* kuna: unstructured goto to label_1052010c8 */ panic!("kuna: unstructured goto to label_1052010c8");
                  }
                  if (v4 == 0x16 && (v1 == 0x1680)) {
                    /* kuna: unstructured goto to label_1052010cc */ panic!("kuna: unstructured goto to label_1052010cc");
                  }
                }
              }
            }
            if v55 != v24 {
              if (&mut (*v25)[*v57 as i64])[v24 as i64] != 10 {
                v48 = core::ptr::null_mut__;
                /* kuna: unstructured goto to label_105201a88 */ panic!("kuna: unstructured goto to label_105201a88");
              }
              v54 = (v24 as i64 + (v54 as i64 + (1 - v55 as i64)) as i64) as *mut [u8; 16];
              v25 = v50;
              /* kuna: unstructured goto to label_105201904 */ panic!("kuna: unstructured goto to label_105201904");
            }
            /* kuna: unstructured goto to label_1052018f8 */ panic!("kuna: unstructured goto to label_1052018f8");
          }
// label_1052010cc:
          v24 = &mut v46[v24 as i64 - v32 as i64] as *mut [u8; 16];
          v32 = v46;
          if !(v46 != &mut (*v60)[*v59 as i64]) {
            break;
          }
        }
      }
    }
// label_1052018f8:
    v25 = v50;
    if a1 & 1 != 0 {
// label_105201904:
      if v25 != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
        if v90 & 1 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a0,8) as *mut [u8; 16];
          v59 = a2;
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105202098 */ panic!("kuna: unstructured goto to label_105202098");
          }
          *(v50[10] as *mut u64) = v112;
          *(&mut v50[10][8] as *mut u64) = v113;
          *(v50[0xb] as *mut u64) = v114;
          *(&mut v50[0xb][8] as *mut u64) = v115;
          *(v50[6] as *mut u64) = v104;
          *(&mut v50[6][8] as *mut u64) = v105;
          *(v50[7] as *mut u64) = v106;
          *(&mut v50[7][8] as *mut u64) = v107;
          *(v50[8] as *mut u64) = v108;
          *(&mut v50[8][8] as *mut u64) = v109;
          *(v50[9] as *mut u64) = v110;
          *(&mut v50[9][8] as *mut u64) = v111;
          *(v50[2] as *mut *mut [u8; 16]) = v96;
          *(&mut v50[2][8] as *mut *mut [u8; 16]) = v97;
          *(v50[3] as *mut u64) = v98;
          *(&mut v50[3][8] as *mut u64) = v99;
          *(v50[4] as *mut u64) = v100;
          *(&mut v50[4][8] as *mut u64) = v101;
          *(v50[5] as *mut u64) = v102;
          *(&mut v50[5][8] as *mut u64) = v103;
          *v50 = v11._0_16_;
          *(v50[1] as *mut *mut ()) = v94;
          *(&mut v50[1][8] as *mut *mut [u8; 16]) = v95;
          *(v50[0xc] as *mut u64) = v116;
          *(&mut v50[0xc][8] as *mut *mut [u8; 16]) = v54;
          v52 = 0x2 as *mut [u8; 16];
          v7._8_8_ = v10;
          v7._0_8_ = v9;
          v50[0xd] = v7._0_16_;
        }
        else {
          *((a0 as i64 + 0xc3) as *mut u8) = 1;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd0,8) as *mut [u8; 16];
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10520208c */ panic!("kuna: unstructured goto to label_10520208c");
          }
          *(v50[10] as *mut u64) = v112;
          *(&mut v50[10][8] as *mut u64) = v113;
          *(v50[0xb] as *mut u64) = v114;
          *(&mut v50[0xb][8] as *mut u64) = v115;
          *(v50[6] as *mut u64) = v104;
          *(&mut v50[6][8] as *mut u64) = v105;
          *(v50[7] as *mut u64) = v106;
          *(&mut v50[7][8] as *mut u64) = v107;
          *(v50[8] as *mut u64) = v108;
          *(&mut v50[8][8] as *mut u64) = v109;
          *(v50[9] as *mut u64) = v110;
          *(&mut v50[9][8] as *mut u64) = v111;
          *(v50[2] as *mut *mut [u8; 16]) = v96;
          *(&mut v50[2][8] as *mut *mut [u8; 16]) = v97;
          *(v50[3] as *mut u64) = v98;
          *(&mut v50[3][8] as *mut u64) = v99;
          *(v50[4] as *mut u64) = v100;
          *(&mut v50[4][8] as *mut u64) = v101;
          *(v50[5] as *mut u64) = v102;
          *(&mut v50[5][8] as *mut u64) = v103;
          v8._8_8_ = v95 as u64;
          v8._0_8_ = v94 as u64;
          *v50 = v11._0_16_;
          v50[1] = v8._0_16_;
          v52 = 0x1 as *mut [u8; 16];
          *(v50[0xc] as *mut u64) = v116;
          *(&mut v50[0xc][8] as *mut *mut [u8; 16]) = v54;
        }
      }
      else {
        *((a0 as i64 + 0xc3) as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd0,8) as *mut [u8; 16];
        if v50 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10520208c */ panic!("kuna: unstructured goto to label_10520208c");
        }
        *((v50 as i64 + 0) as *mut u8) = 5;
        *((v50 as i64 + 1) as *mut u8) = 0;
        *((v50 as i64 + 2) as *mut u8) = 0;
        *((v50 as i64 + 3) as *mut u8) = 0;
        *((v50 as i64 + 4) as *mut u8) = 0;
        *((v50 as i64 + 5) as *mut u8) = 0;
        *((v50 as i64 + 6) as *mut u8) = 0;
        *((v50 as i64 + 7) as *mut u8) = 0;
        *(&mut (*v50)[8] as *mut *mut [u8; 16]) = v54;
        v52 = 0x1 as *mut [u8; 16];
      }
      *((a0 as i64 + 0x28) as *mut u64) = 0;
      v57 = *(a2[1] as *mut *mut [u8; 16]);
      if ((*(*a2 as *mut i64) - v57 as i64) as *mut [u8; 16]) < v52 {
        a3 = 0x8 as *mut [u8; 16];
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(a2,v57,v52,8,0xd0);
        v57 = *(a2[1] as *mut *mut [u8; 16]);
      }
      memcpy((*(&mut (*a2)[8] as *mut i64) + v57 as i64 * 0xd0) as *mut (),v50,v52 as i64 * 0xd0);
      *(a2[1] as *mut *mut u8) = &mut (*v52)[*v57 as i64];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v52 as i64 * 0xd0,8);
      v60 = *((a0 as i64 + 0x10) as *mut *mut [u8; 16]);
      v58 = &mut (*v29)[*v54 as i64] as *mut [u8; 16];
      v48 = v29;
      v29 = v58;
      v59 = a2;
      if v60 <= v58 {
        /* kuna: unstructured goto to label_105202030 */ panic!("kuna: unstructured goto to label_105202030");
      }
      /* kuna: unstructured goto to label_105200810 */ panic!("kuna: unstructured goto to label_105200810");
    }
    v48 = 0x1 as *mut [u8; 16];
    v59 = a2;
// label_105201a88:
    if v50 != 0xffffffffffffffff as *mut [u8; 16] {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread13landed_change10LandResultEBF_(v11);
    }
    if v48 as i32 != 0 {
      /* kuna: unstructured goto to label_105202030 */ panic!("kuna: unstructured goto to label_105202030");
    }
    v59 = *((a0 as i64 + 8) as *mut *mut [u8; 16]);
  }
// label_105200a24:
  v25 = *((a0 as i64 + 0x10) as *mut *mut [u8; 16]);
  if v29 != core::ptr::null_mut__ {
    if v25 <= v29 { // branch-flip
      if v25 != v29 {
        /* kuna: unstructured goto to label_1052020d4 */ panic!("kuna: unstructured goto to label_1052020d4");
      }
    }
    else if ((*v29)[*v59 as i64] as u8) <= 0xbf {
      /* kuna: unstructured goto to label_1052020d4 */ panic!("kuna: unstructured goto to label_1052020d4");
    }
  }
  v54 = (v25 as i64 - v29 as i64) as *mut [u8; 16];
  v57 = &mut (*v29)[*v59 as i64] as *mut [u8; 16];
  v58 = v54; // branch-flip
  v55 = v54;
  if v49 != 0 {
    v21 = *((a0 as i64 + 0xc3) as *mut u8) == b'\0';
    v50 = 0xe as *mut [u8; 16];
    if v21 {
      v50 = 0xc as *mut [u8; 16];
    }
    v92 = ___land_result__;
    if v21 {
      v92 = __land_result__land_result__;
    }
    if v54 == core::ptr::null_mut__ {
      v34 = 0;
      v60 = &mut (*v25)[*v59 as i64] as *mut [u8; 16];
      if v57 < v60 {
        /* kuna: unstructured goto to label_105200afc */ panic!("kuna: unstructured goto to label_105200afc");
      }
      /* kuna: unstructured goto to label_105200d2c */ panic!("kuna: unstructured goto to label_105200d2c");
    }
    v34 = ((*v57)[0] == 0x3c) as u64;
    v60 = &mut (*v25)[*v59 as i64] as *mut [u8; 16];
    if v60 <= (&mut (*v57)[v34] as *mut [u8; 16]) {
      /* kuna: unstructured goto to label_105200d2c */ panic!("kuna: unstructured goto to label_105200d2c");
    }
// label_105200afc:
    v60 = &mut (*v25)[*v59 as i64] as *mut [u8; 16];
    v48 = &mut (*v57)[v34] as *mut [u8; 16];
    loop {
      if 0x10 <= ((v60 as i64 - v48 as i64) as u64) { // branch-flip
        v62 = CONCAT11(-((*v48)[1] == 0x3c) | -((*v48)[1] == 10),-((*v48)[0] == 0x3c) | -((*v48)[0] == 10));
        v64 = CONCAT13(-((*v48)[3] == 0x3c) | -((*v48)[3] == 10),CONCAT12(-((*v48)[2] == 0x3c) | -((*v48)[2] == 10),v62));
        v65 = CONCAT15(-((*v48)[5] == 0x3c) | -((*v48)[5] == 10),CONCAT14(-((*v48)[4] == 0x3c) | -((*v48)[4] == 10),v64));
        v66._0_8_ = CONCAT17(-((*v48)[7] == 0x3c) | -((*v48)[7] == 10),CONCAT16(-((*v48)[6] == 0x3c) | -((*v48)[6] == 10),v65));
        v66[8] = -((*v48)[8] == 0x3c) | -((*v48)[8] == 10);
        v66[9] = -((*v48)[9] == 0x3c) | -((*v48)[9] == 10);
        v66[10] = -((*v48)[10] == 0x3c) | -((*v48)[10] == 10);
        v66[0xb] = -((*v48)[0xb] == 0x3c) | -((*v48)[0xb] == 10);
        v66[0xc] = -((*v48)[0xc] == 0x3c) | -((*v48)[0xc] == 10);
        v66[0xd] = -((*v48)[0xd] == 0x3c) | -((*v48)[0xd] == 10);
        v66[0xe] = -((*v48)[0xe] == 0x3c) | -((*v48)[0xe] == 10);
        v66[0xf] = -((*v48)[0xf] == 0x3c) | -((*v48)[0xf] == 10);
        v5 = CONCAT11(v66[9],v66[8]);
        v78 = CONCAT11(v66[0xb],v66[10]);
        v63 = CONCAT11(v66[0xd],v66[0xc]);
        v34 = CONCAT17((SUB162(v66._0_16_,0xe) >> 4) as u8,CONCAT16((v63 >> 4) as u8,CONCAT15((v78 >> 4) as u8,CONCAT14((v5 >> 4) as u8,CONCAT13((((v66._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v65 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v64 as u32) >> 0x14) as u16) as u8,(v62 >> 4) as u8))))))) & 0x8888888888888888;
        if v34 == 0 {
          v59 = ((v48 as u64 & 0xfffffffffffffff0) + 0x10) as *mut [u8; 16];
          if 0x20 <= ((v60 as i64 - v48 as i64) as u64) { // branch-flip
            while v59 <= &mut v60[-2] {
              v77 = -((*v59)[0] == 10) | -((*v59)[0] == 0x3c);
              v82 = -((*v59)[1] == 10) | -((*v59)[1] == 0x3c);
              v78 = CONCAT11(v82,v77);
              v83 = -((*v59)[2] == 10) | -((*v59)[2] == 0x3c);
              v84 = -((*v59)[3] == 10) | -((*v59)[3] == 0x3c);
              v79 = CONCAT13(v84,CONCAT12(v83,v78));
              v85 = -((*v59)[4] == 10) | -((*v59)[4] == 0x3c);
              v86 = -((*v59)[5] == 10) | -((*v59)[5] == 0x3c);
              v80 = CONCAT15(v86,CONCAT14(v85,v79));
              v87 = -((*v59)[6] == 10) | -((*v59)[6] == 0x3c);
              v88 = -((*v59)[7] == 10) | -((*v59)[7] == 0x3c);
              v81._0_8_ = CONCAT17(v88,CONCAT16(v87,v80));
              v81[8] = -((*v59)[8] == 10) | -((*v59)[8] == 0x3c);
              v81[9] = -((*v59)[9] == 10) | -((*v59)[9] == 0x3c);
              v81[10] = -((*v59)[10] == 10) | -((*v59)[10] == 0x3c);
              v81[0xb] = -((*v59)[0xb] == 10) | -((*v59)[0xb] == 0x3c);
              v81[0xc] = -((*v59)[0xc] == 10) | -((*v59)[0xc] == 0x3c);
              v81[0xd] = -((*v59)[0xd] == 10) | -((*v59)[0xd] == 0x3c);
              v81[0xe] = -((*v59)[0xe] == 10) | -((*v59)[0xe] == 0x3c);
              v81[0xf] = -((*v59)[0xf] == 10) | -((*v59)[0xf] == 0x3c);
              v61 = -(v59[1][0] == 10) | -(v59[1][0] == 0x3c);
              v70 = -(v59[1][1] == 10) | -(v59[1][1] == 0x3c);
              v63 = CONCAT11(v70,v61);
              v71 = -(v59[1][2] == 10) | -(v59[1][2] == 0x3c);
              v72 = -(v59[1][3] == 10) | -(v59[1][3] == 0x3c);
              v64 = CONCAT13(v72,CONCAT12(v71,v63));
              v73 = -(v59[1][4] == 10) | -(v59[1][4] == 0x3c);
              v74 = -(v59[1][5] == 10) | -(v59[1][5] == 0x3c);
              v65 = CONCAT15(v74,CONCAT14(v73,v64));
              v75 = -(v59[1][6] == 10) | -(v59[1][6] == 0x3c);
              v76 = -(v59[1][7] == 10) | -(v59[1][7] == 0x3c);
              v67._0_8_ = CONCAT17(v76,CONCAT16(v75,v65));
              v67[8] = -(v59[1][8] == 10) | -(v59[1][8] == 0x3c);
              v67[9] = -(v59[1][9] == 10) | -(v59[1][9] == 0x3c);
              v67[10] = -(v59[1][10] == 10) | -(v59[1][10] == 0x3c);
              v67[0xb] = -(v59[1][0xb] == 10) | -(v59[1][0xb] == 0x3c);
              v67[0xc] = -(v59[1][0xc] == 10) | -(v59[1][0xc] == 0x3c);
              v67[0xd] = -(v59[1][0xd] == 10) | -(v59[1][0xd] == 0x3c);
              v67[0xe] = -(v59[1][0xe] == 10) | -(v59[1][0xe] == 0x3c);
              v67[0xf] = -(v59[1][0xf] == 10) | -(v59[1][0xf] == 0x3c);
              v89[0] = v61 | v77;
              v89[1] = v70 | v82;
              v89[2] = v71 | v83;
              v89[3] = v72 | v84;
              v89[4] = v73 | v85;
              v89[5] = v74 | v86;
              v89[6] = v75 | v87;
              v89[7] = v76 | v88;
              v89[8] = v67[8] | v81[8];
              v89[9] = v67[9] | v81[9];
              v89[10] = v67[10] | v81[10];
              v89[0xb] = v67[0xb] | v81[0xb];
              v89[0xc] = v67[0xc] | v81[0xc];
              v89[0xd] = v67[0xd] | v81[0xd];
              v89[0xe] = v67[0xe] | v81[0xe];
              v89[0xf] = v67[0xf] | v81[0xf];
              if SUB168(NEON_umaxp(v89._0_16_,v89._0_16_,1),0) != 0 {
                v6 = CONCAT11(v81[9],v81[8]);
                v62 = CONCAT11(v81[0xb],v81[10]);
                v5 = CONCAT11(v81[0xd],v81[0xc]);
                v34 = CONCAT17((SUB162(v81._0_16_,0xe) >> 4) as u8,CONCAT16((v5 >> 4) as u8,CONCAT15((v62 >> 4) as u8,CONCAT14((v6 >> 4) as u8,CONCAT13((((v81._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v80 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v79 as u32) >> 0x14) as u16) as u8,(v78 >> 4) as u8))))))) & 0x8888888888888888;
                if v34 != 0 {
                  /* kuna: unstructured goto to label_105200c70 */ panic!("kuna: unstructured goto to label_105200c70");
                }
                v62 = CONCAT11(v67[9],v67[8]);
                v5 = CONCAT11(v67[0xb],v67[10]);
                v78 = CONCAT11(v67[0xd],v67[0xc]);
                v34 = (CONCAT17((SUB162(v67._0_16_,0xe) >> 4) as u8,CONCAT16((v78 >> 4) as u8,CONCAT15((v5 >> 4) as u8,CONCAT14((v62 >> 4) as u8,CONCAT13((((v67._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v65 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v64 as u32) >> 0x14) as u16) as u8,(v63 >> 4) as u8))))))) & 0x8888888888888888) >> 3;
                v34 = (v34 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v34 & 0xf0f0f0f0f0f0f0f) << 4;
                v34 = (v34 & 0xff00ff00ff00ff00) >> 8 | (v34 & 0xff00ff00ff00ff) << 8;
                v34 = (v34 & 0xffff0000ffff0000) >> 0x10 | (v34 & 0xffff0000ffff) << 0x10;
                v48 = &mut v59[1][(LZCOUNT(v34 >> 0x20 | v34 << 0x20) as u64) >> 2] as *mut [u8; 16];
                v58 = (v48 as i64 - v57 as i64) as *mut [u8; 16];
                v59 = (v54 as i64 - v58 as i64) as *mut [u8; 16];
                if !(v58 <= v54 && v59 != core::ptr::null_mut__) {
                  /* kuna: unstructured goto to label_1052020a4 */ panic!("kuna: unstructured goto to label_1052020a4");
                }
                /* kuna: unstructured goto to label_105200c90 */ panic!("kuna: unstructured goto to label_105200c90");
              }
              v59 = &mut v59[2];
            }
            if v59 <= &mut v60[-1] {
// label_105200bf4:
              loop {
                v62 = CONCAT11(-((*v59)[1] == 10) | -((*v59)[1] == 0x3c),-((*v59)[0] == 10) | -((*v59)[0] == 0x3c));
                v64 = CONCAT13(-((*v59)[3] == 10) | -((*v59)[3] == 0x3c),CONCAT12(-((*v59)[2] == 10) | -((*v59)[2] == 0x3c),v62));
                v65 = CONCAT15(-((*v59)[5] == 10) | -((*v59)[5] == 0x3c),CONCAT14(-((*v59)[4] == 10) | -((*v59)[4] == 0x3c),v64));
                v68._0_8_ = CONCAT17(-((*v59)[7] == 10) | -((*v59)[7] == 0x3c),CONCAT16(-((*v59)[6] == 10) | -((*v59)[6] == 0x3c),v65));
                v68[8] = -((*v59)[8] == 10) | -((*v59)[8] == 0x3c);
                v68[9] = -((*v59)[9] == 10) | -((*v59)[9] == 0x3c);
                v68[10] = -((*v59)[10] == 10) | -((*v59)[10] == 0x3c);
                v68[0xb] = -((*v59)[0xb] == 10) | -((*v59)[0xb] == 0x3c);
                v68[0xc] = -((*v59)[0xc] == 10) | -((*v59)[0xc] == 0x3c);
                v68[0xd] = -((*v59)[0xd] == 10) | -((*v59)[0xd] == 0x3c);
                v68[0xe] = -((*v59)[0xe] == 10) | -((*v59)[0xe] == 0x3c);
                v68[0xf] = -((*v59)[0xf] == 10) | -((*v59)[0xf] == 0x3c);
                v5 = CONCAT11(v68[9],v68[8]);
                v78 = CONCAT11(v68[0xb],v68[10]);
                v63 = CONCAT11(v68[0xd],v68[0xc]);
                v34 = CONCAT17((SUB162(v68._0_16_,0xe) >> 4) as u8,CONCAT16((v63 >> 4) as u8,CONCAT15((v78 >> 4) as u8,CONCAT14((v5 >> 4) as u8,CONCAT13((((v68._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v65 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v64 as u32) >> 0x14) as u16) as u8,(v62 >> 4) as u8))))))) & 0x8888888888888888;
                if v34 != 0 {
                  /* kuna: unstructured goto to label_105200c70 */ panic!("kuna: unstructured goto to label_105200c70");
                }
                v59 = &mut v59[1];
                if !(v59 <= &mut v60[-1]) {
                  break;
                }
              }
            }
          }
          else if v59 <= &mut v60[-1] {
            /* kuna: unstructured goto to label_105200bf4 */ panic!("kuna: unstructured goto to label_105200bf4");
          }
          if v59 < v60 {
            v59 = &mut v60[-1];
            v62 = CONCAT11(-(v60[-1][1] == 10) | -(v60[-1][1] == 0x3c),-((*v59)[0] == 10) | -((*v59)[0] == 0x3c));
            v64 = CONCAT13(-(v60[-1][3] == 10) | -(v60[-1][3] == 0x3c),CONCAT12(-(v60[-1][2] == 10) | -(v60[-1][2] == 0x3c),v62));
            v65 = CONCAT15(-(v60[-1][5] == 10) | -(v60[-1][5] == 0x3c),CONCAT14(-(v60[-1][4] == 10) | -(v60[-1][4] == 0x3c),v64));
            v69._0_8_ = CONCAT17(-(v60[-1][7] == 10) | -(v60[-1][7] == 0x3c),CONCAT16(-(v60[-1][6] == 10) | -(v60[-1][6] == 0x3c),v65));
            v69[8] = -(v60[-1][8] == 10) | -(v60[-1][8] == 0x3c);
            v69[9] = -(v60[-1][9] == 10) | -(v60[-1][9] == 0x3c);
            v69[10] = -(v60[-1][10] == 10) | -(v60[-1][10] == 0x3c);
            v69[0xb] = -(v60[-1][0xb] == 10) | -(v60[-1][0xb] == 0x3c);
            v69[0xc] = -(v60[-1][0xc] == 10) | -(v60[-1][0xc] == 0x3c);
            v69[0xd] = -(v60[-1][0xd] == 10) | -(v60[-1][0xd] == 0x3c);
            v69[0xe] = -(v60[-1][0xe] == 10) | -(v60[-1][0xe] == 0x3c);
            v69[0xf] = -(v60[-1][0xf] == 10) | -(v60[-1][0xf] == 0x3c);
            v5 = CONCAT11(v69[9],v69[8]);
            v78 = CONCAT11(v69[0xb],v69[10]);
            v63 = CONCAT11(v69[0xd],v69[0xc]);
            v34 = CONCAT17((SUB162(v69._0_16_,0xe) >> 4) as u8,CONCAT16((v63 >> 4) as u8,CONCAT15((v78 >> 4) as u8,CONCAT14((v5 >> 4) as u8,CONCAT13((((v69._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v65 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v64 as u32) >> 0x14) as u16) as u8,(v62 >> 4) as u8))))))) & 0x8888888888888888;
            if v34 != 0 {
// label_105200c70:
              v34 = (v34 >> 3 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v34 >> 3 & 0xf0f0f0f0f0f0f0f) << 4;
              v34 = (v34 & 0xff00ff00ff00ff00) >> 8 | (v34 & 0xff00ff00ff00ff) << 8;
              v34 = (v34 & 0xffff0000ffff0000) >> 0x10 | (v34 & 0xffff0000ffff) << 0x10;
              v48 = &mut (*v59)[(LZCOUNT(v34 >> 0x20 | v34 << 0x20) as u64) >> 2] as *mut [u8; 16];
              /* kuna: unstructured goto to label_105200c7c */ panic!("kuna: unstructured goto to label_105200c7c");
            }
          }
// label_105200d28:
          v58 = v54;
          /* kuna: unstructured goto to label_105200d2c */ panic!("kuna: unstructured goto to label_105200d2c");
        }
        v34 >>= 3;
        v34 = (v34 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v34 & 0xf0f0f0f0f0f0f0f) << 4;
        v34 = (v34 & 0xff00ff00ff00ff00) >> 8 | (v34 & 0xff00ff00ff00ff) << 8;
        v34 = (v34 & 0xffff0000ffff0000) >> 0x10 | (v34 & 0xffff0000ffff) << 0x10;
        v48 = &mut (*v48)[(LZCOUNT(v34 >> 0x20 | v34 << 0x20) as u64) >> 2] as *mut [u8; 16];
        v58 = (v48 as i64 - v57 as i64) as *mut [u8; 16];
        v59 = (v54 as i64 - v58 as i64) as *mut [u8; 16];
        if v54 < v58 || v59 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1052020a4 */ panic!("kuna: unstructured goto to label_1052020a4");
        }
      }
      else {
        while  {
          ((*v48)[0] != 10 && ((*v48)[0] != 0x3c))
        } {
          v48 = &mut (*v48)[1] as *mut [u8; 16];
          if v48 == v60 {
            /* kuna: unstructured goto to label_105200d28 */ panic!("kuna: unstructured goto to label_105200d28");
          }
        }
// label_105200c7c:
        v58 = (v48 as i64 - v57 as i64) as *mut [u8; 16];
        v59 = (v54 as i64 - v58 as i64) as *mut [u8; 16];
        if v54 < v58 || v59 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1052020a4 */ panic!("kuna: unstructured goto to label_1052020a4");
        }
      }
// label_105200c90:
      if (*v58)[*v57 as i64] == 10 {
        v58 = &mut (*v58)[1] as *mut [u8; 16];
        /* kuna: unstructured goto to label_105200dc4 */ panic!("kuna: unstructured goto to label_105200dc4");
      }
      if (v58 != core::ptr::null_mut__ && (((*v58)[*v57 as i64] as u8) < 0xc0)) {
        /* kuna: unstructured goto to label_1052020b8 */ panic!("kuna: unstructured goto to label_1052020b8");
      }
      if v50 <= v59 {
        if memcmp(v92,&mut (*v58)[*v57 as i64],v50 as u64) == 0 {
          /* kuna: unstructured goto to label_105200d2c */ panic!("kuna: unstructured goto to label_105200d2c");
        }
      }
      if (v59 <= v50 && (memcmp(&mut (*v58)[*v57 as i64],v92,v59 as u64) == 0)) {
        /* kuna: unstructured goto to label_105200d2c */ panic!("kuna: unstructured goto to label_105200d2c");
      }
      v48 = &mut (*v48)[1] as *mut [u8; 16];
      if !(v48 < v60) {
        break;
      }
    }
// label_105200f28:
    if v93 & 1 == 0 {
      v60 = core::ptr::null_mut__;
      v61 = *((a0 as i64 + 0xc2) as *mut u8);
      v37 = *((a0 as i64 + 0xb0) as *mut i64);
      v33 = *((a0 as i64 + 0xb8) as *mut i64);
      loop {
        while  {
          v70 = (*v60)[*v57 as i64];
          !(v70 != 0x60 || v61 & (v37 == 0) != 0)
        } {
          v61 = 0;
          v33 += 1;
          *((a0 as i64 + 0xb8) as *mut i64) = v33;
          v60 = &mut (*v60)[1] as *mut [u8; 16];
          *((a0 as i64 + 0xc2) as *mut u8) = 0;
          if v55 == v60 {
            /* kuna: unstructured goto to label_105200dd8 */ panic!("kuna: unstructured goto to label_105200dd8");
          }
        }
        if v33 != 0 {
          if v37 != 0 { // branch-flip
            if v37 == v33 {
              v33 = 0;
              /* kuna: unstructured goto to label_105200f7c */ panic!("kuna: unstructured goto to label_105200f7c");
            }
          }
          else {
// label_105200f7c:
            v37 = v33;
            *((a0 as i64 + 0xb0) as *mut i64) = v37;
          }
          *((a0 as i64 + 0xb8) as *mut u64) = 0;
        }
        v33 = 0;
        v71 = v61 ^ 0xff;
        v61 = 0;
        if v37 == 0 {
          v61 = (v70 == 0x5c) & v71;
        }
        v60 = &mut (*v60)[1] as *mut [u8; 16];
        *((a0 as i64 + 0xc2) as *mut u8) = v61;
        if !(v55 != v60) {
          break;
        }
      }
    }
// label_105200dd8:
    v21 = 0;
    v34 = *((a0 as i64 + 0x28) as *mut u64);
    if 5 < v34 {
      /* kuna: unstructured goto to label_105200e28 */ panic!("kuna: unstructured goto to label_105200e28");
    }
// label_105200de8:
    v50 = (6 - v34) as *mut [u8; 16];
    if v55 <= ((6 - v34) as *mut [u8; 16]) {
      v50 = v55;
    }
    if ((*((a0 as i64 + 0x18) as *mut i64) - v34) as *mut [u8; 16]) < v50 {
      a3 = 0x1 as *mut [u8; 16];
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(a0 as i64 + 0x18,v34,v50,1,1);
      v34 = *((a0 as i64 + 0x28) as *mut u64);
// label_105200e0c:
      v33 = *((a0 as i64 + 0x20) as *mut i64);
      v60 = v57;
      loop {
        *((v33 + v34) as *mut u8) = (*v60)[0];
        v34 += 1;
        v50 = &mut v50[-1][0xf] as *mut [u8; 16];
        v60 = &mut (*v60)[1] as *mut [u8; 16];
        if !(v50 != core::ptr::null_mut__) {
          break;
        }
      }
      /* kuna: unstructured goto to label_105200e28 */ panic!("kuna: unstructured goto to label_105200e28");
    }
    if v55 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105200e0c */ panic!("kuna: unstructured goto to label_105200e0c");
    }
// label_105200e98:
    v22 = 1;
    v33 = *(a2[1] as *mut i64);
    v54 = v55;
  }
  else {
    v119 = core::ptr::null_mut__;
    v122 = CONCAT71(v122._1_7_,1) as *mut [u8; 16];
    v121 = 0xa0000000a as *mut [u8; 16];
    v12 = v57;
    v118 = v54;
    v120 = v54;
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v11,&mut v12);
    if v11._0_4_ != 0 {
      v58 = (v11._8_8_ + 1) as *mut [u8; 16];
    }
// label_105200d2c:
    if v58 != core::ptr::null_mut__ {
// label_105200dc4:
      if v54 <= v58 { // branch-flip
        if v58 != v54 {
          /* kuna: unstructured goto to label_1052020ec */ panic!("kuna: unstructured goto to label_1052020ec");
        }
      }
      else {
        v55 = v58;
        if ((*v58)[*v57 as i64] as u8) <= 0xbf {
          /* kuna: unstructured goto to label_1052020ec */ panic!("kuna: unstructured goto to label_1052020ec");
        }
      }
      /* kuna: unstructured goto to label_105200f28 */ panic!("kuna: unstructured goto to label_105200f28");
    }
    v55 = core::ptr::null_mut__;
    v21 = 1;
    v34 = *((a0 as i64 + 0x28) as *mut u64);
    if v34 < 6 {
      /* kuna: unstructured goto to label_105200de8 */ panic!("kuna: unstructured goto to label_105200de8");
    }
// label_105200e28:
    *((a0 as i64 + 0x28) as *mut u64) = v34;
    if v55 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105200e98 */ panic!("kuna: unstructured goto to label_105200e98");
    }
    v54 = v55;
    if v55[-1][&mut (*v57)[0xf] as i64] != 10 { // branch-flip
      v22 = 0;
      v33 = *(a2[1] as *mut i64);
    }
    else {
      if v34 != 0 {
        v35 = *((a0 as i64 + 0x20) as *mut *mut u8);
        v47 = *v35;
        if v47 != b' ' { // branch-flip
          v41 = v35;
          v43 = &mut v35[1];
        }
        else {
          if v34 == 1 {
            /* kuna: unstructured goto to label_1052017b4 */ panic!("kuna: unstructured goto to label_1052017b4");
          }
          v47 = v35[1];
          if v47 != b' ' { // branch-flip
            v41 = &mut v35[1];
            v43 = &mut v35[2];
          }
          else {
            if v34 == 2 {
              /* kuna: unstructured goto to label_1052017b4 */ panic!("kuna: unstructured goto to label_1052017b4");
            }
            v47 = v35[2];
            if v47 != b' ' { // branch-flip
              v41 = &mut v35[2];
              v43 = &mut v35[3];
            }
            else {
              if v34 == 3 {
                /* kuna: unstructured goto to label_1052017b4 */ panic!("kuna: unstructured goto to label_1052017b4");
              }
              v47 = v35[3];
              v41 = &mut v35[3];
              v43 = &mut v35[4];
            }
          }
        }
        if (((v47 == b'~' || (v47 == b'`')) && (v43 != &mut v35[v34])) && ((&mut v41[2] != &mut v35[v34] && (v22 = v41[2] == v47, *v43 == v47 && v22)))) {
          if *((a0 as i64 + 0xc0) as *mut u8) & 1 != 0 { // branch-flip
            if *((a0 as i64 + 0xc1) as *mut u8) == v47 {
              *((a0 as i64 + 0xc0) as *mut u8) = 0;
            }
          }
          else {
            *((a0 as i64 + 0xc0) as *mut bool) = *v43 == v47 && v22;
            *((a0 as i64 + 0xc1) as *mut u8) = v47;
          }
        }
      }
// label_1052017b4:
      v22 = 0;
      *((a0 as i64 + 0xc2) as *mut u8) = 0;
      *((a0 as i64 + 0x28) as *mut u64) = 0;
      *((a0 as i64 + 0xb0) as *mut u64) = 0;
      *((a0 as i64 + 0xb8) as *mut u64) = 0;
      v33 = *(a2[1] as *mut i64);
    }
  }
  v52 = v29;
  if (v33 != 0 && (v48 = (*(&mut (*a2)[8] as *mut i64) + v33 * 0xd0) as *mut [u8; 16], *(v48[-0xd] as *mut i64) == 3)) {
    v33 = *(&mut v48[-0xc][8] as *mut i64);
    if ((*(&mut v48[-0xd][8] as *mut i64) - v33) as *mut [u8; 16]) < v54 {
      a3 = 0x1 as *mut [u8; 16];
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(&mut v48[-0xd][8],v33,v54,1,1);
      v33 = *(&mut v48[-0xc][8] as *mut i64);
    }
    if !v21 {
      memcpy((*(v48[-0xc] as *mut i64) + v33) as *mut (),v57,v54 as u64);
      v33 = *(&mut v48[-0xc][8] as *mut i64);
    }
    *(&mut v48[-0xc][8] as *mut *mut u8) = &mut (*v54)[v33];
    v60 = *((a0 as i64 + 0x10) as *mut *mut [u8; 16]);
    v58 = &mut (*v29)[*v54 as i64] as *mut [u8; 16];
    v29 = v58;
    v59 = a2;
    if v60 <= v58 {
      /* kuna: unstructured goto to label_105202030 */ panic!("kuna: unstructured goto to label_105202030");
    }
    /* kuna: unstructured goto to label_105200810 */ panic!("kuna: unstructured goto to label_105200810");
  }
  if (v54 as i64) < 0 {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v91);
    /* kuna: unstructured goto to label_105201fe8 */ panic!("kuna: unstructured goto to label_105201fe8");
  }
  if v22 {
    v91 = 0x1 as *mut ();
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v91 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v54,1) as *mut ();
    v26 = v48;
    v56 = v57;
    v55 = v29;
    if v91 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105202124 */ panic!("kuna: unstructured goto to label_105202124");
    }
  }
  if v21 {
    v48 = core::ptr::null_mut__;
    v33 = *(a2[1] as *mut i64);
    if v33 != *(*a2 as *mut i64) {
      /* kuna: unstructured goto to label_10520189c */ panic!("kuna: unstructured goto to label_10520189c");
    }
  }
  else {
    memcpy(v91,v57,v54 as u64);
    v33 = *(a2[1] as *mut i64);
    v48 = v54;
    if v33 != *(*a2 as *mut i64) {
      /* kuna: unstructured goto to label_10520189c */ panic!("kuna: unstructured goto to label_10520189c");
    }
  }
  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread13landed_change15LandResultChunkE8grow_oneBQ_(a2);
// label_10520189c:
  v31 = (*(&mut (*a2)[8] as *mut i64) + v33 * 0xd0) as *mut u64;
  *v31 = 3;
  v31[1] = v54 as u64;
  v31[2] = v91 as u64;
  v31[3] = v48 as u64;
  *(a2[1] as *mut i64) = v33 + 1;
  v60 = *((a0 as i64 + 0x10) as *mut *mut [u8; 16]);
  v58 = &mut (*v29)[*v54 as i64] as *mut [u8; 16];
  v29 = v58;
  v59 = a2;
  if v60 <= v58 {
    /* kuna: unstructured goto to label_105202030 */ panic!("kuna: unstructured goto to label_105202030");
  }
  /* kuna: unstructured goto to label_105200810 */ panic!("kuna: unstructured goto to label_105200810");
// label_105202030:
  v29 = *((a0 as i64 + 0x10) as *mut *mut [u8; 16]);
  if v58 <= v29 {
    v25 = *((a0 as i64 + 8) as *mut *mut [u8; 16]);
    if v58 == core::ptr::null_mut__ {
      v118 = &mut (*v58)[v25 as i64] as *mut u8;
      v120 = core::ptr::null_mut__;
      v12 = v25;
      v119 = a0;
      v121 = v58;
      __RNvXs18_NtCshxvaOLs88l5_5alloc6stringNtB6_5DrainNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
      return;
    }
    if v29 <= v58 { // branch-flip
      if v58 == v29 {
        v118 = &mut (*v58)[v25 as i64] as *mut u8;
        v120 = core::ptr::null_mut__;
        v12 = v25;
        v119 = a0;
        v121 = v58;
        __RNvXs18_NtCshxvaOLs88l5_5alloc6stringNtB6_5DrainNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
        return;
      }
    }
    else if 0xbf < ((*v58)[v25 as i64] as u8) {
      v118 = &mut (*v58)[v25 as i64] as *mut u8;
      v120 = core::ptr::null_mut__;
      v12 = v25;
      v119 = a0;
      v121 = v58;
      __RNvXs18_NtCshxvaOLs88l5_5alloc6stringNtB6_5DrainNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__self_is_char_boundary_end__n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_________________________________________________________________________________________________________________________________,0x2c,0x1098ad490);
  }
  __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v58);
  v25 = v50;
  v29 = v58;
  a2 = v59;
// label_10520208c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd0);
  v58 = v29;
  v59 = a2;
// label_105202098:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1a0);
  v50 = v25;
  v29 = v52;
// label_1052020a4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v58,v54,0x1098ad4c0);
// label_1052020b8:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v54,v58,v54,0x1098ad4d8);
  v25 = v27;
  v52 = v29;
// label_1052020d4:
  a2 = v59;
  v29 = v52;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a2,v25,v58,v25,0x1098ad4a8);
// label_1052020ec:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v54,0,v58,0x1098ad4f0);
  v52 = v29;
  v29 = v58;
  v59 = a2;
// label_105202108:
  a3 = v60;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v59,a3,v29,a3,0x1098ad478);
  v26 = v48;
  v56 = v57;
  v55 = v29;
// label_105202124:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v54);
// label_105202134:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v55,a3,v52);
  v48 = v26;
  v57 = v56;
// label_10520214c:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v54);
  v25 = v38;
// label_105202164:
  v42 = v52;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v55,v25,0,v52,0x1098adc48);
// label_105202180:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v55,v42,v52);
  v24 = v28;
  v23 = v48;
  v53 = v52;
  v29 = v55;
// label_105202198:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v23,v24,0,v50,0x1098ad520);
  v55 = v29;
// label_1052021b0:
  v24 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v55,v53,0) as *mut [u8; 16];
  v53 = v55;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v53);
}