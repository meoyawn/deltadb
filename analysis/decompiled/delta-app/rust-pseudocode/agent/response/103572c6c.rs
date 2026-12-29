// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::response::split_request_for_compaction
// Address: 0x103572c6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent8response28split_request_for_compaction(mut a0: *mut u64, mut a1: *mut struct_147) // return-dupe
{
  let mut v1: bool; // tmp
  let mut v2: u32; // stack - 0x2b0 | w22
  let mut v3: u8; // w10 | w26
  let mut v4: u8; // stack - 0x2a5 | w26
  let mut v5: u8; // stack - 0x2a6 | stack - 0x3c4 | w14 | w8
  let mut v6: u8; // stack - 0x2a8 | w23
  let mut v7: [u8; 16]; // q0 | stack - 0x297 | stack - 0x298
  let mut v8: [u8; 16]; // q0 | stack - 0x297 | stack - 0x298
  let mut v9: [u8; 16]; // d1 | q0 | q1 | stack - 0x297 | stack - 0x298 | stack - 0xf0
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x297 | stack - 0x298 | stack - 0xe0
  let mut v11: [u8; 16]; // d1 | q0 | q1 | stack - 0x297 | stack - 0x298 | stack - 0xd0
  let mut v12: [u8; 16]; // q0 | stack - 0x288 | stack - 0x297
  let mut v13: [u8; 16]; // q0 | stack - 0x288 | stack - 0x297
  let mut v14: [u8; 16]; // q0 | stack - 0x288 | stack - 0x297
  let mut v15: bool; // tmp
  let mut v16: *mut u64; // stack - 0x3c0 | x8
  let mut v17: *mut u64; // stack - 0x390 | x19 | x8
  let mut v18: u64; // stack - 0x3a8 | x19 | x8
  let mut v19: *mut u64; // d0 | stack - 0x2a0 | stack - 0x3c0 | x19 | x24 | x25 | x8
  let mut v20: i64; // d0 | stack - 0x358 | stack - 0xc0 | x8
  let mut v21: u64; // d0 | stack - 0xa8
  let mut v22: i64; // d0 | d4 | stack - 0x358 | stack - 0xc0 | x8
  let mut v23: *mut i64; // x0 | x13 | x21 | x8
  let mut v24: *mut i64; // x13 | x8
  let mut v25: *mut u64; // d1 | stack - 0x2a0 | stack - 0x390 | stack - 0x3d8 | x0 | x19 | x22 | x23 | x24 | x8 | x9
  let mut v26: i64; // q1 | stack - 0x3d0 | x11 | x13 | x23 | x8 | x9
  let mut v27: *mut u8; // x10 | x9
  let mut v28: *mut (); // q0 | stack - 0x3a0 | x10 | x21
  let mut v29: *mut u8; // x10 | x9
  let mut v30: *mut (); // x12
  let mut v31: i64; // q0 | q1 | tmp_ldxn | x13 | x14 | x22 | x23 | x28 | x8
  let mut v32: i64; // x15 | x25
  let mut v33: *mut u64; // stack - 0x2a0 | stack - 0x2e0 | stack - 0x3b0 | x19 | x26 | x8
  let mut v34: *mut (); // stack - 0x388 | x21
  let mut v35: *mut u64; // stack - 0x380 | x0 | x22 | x24 | x9
  let mut v36: i64; // d1 | stack - 0x320 | x0 | x21 | x23 | x8
  let mut v37: u64; // x23
  let mut v38: *mut u64; // stack - 0x2a0 | stack - 0x2f8 | stack - 0x380 | stack - 0x3d0 | x0 | x24 | x27 | x8
  let mut v39: *mut u64; // stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  let mut v40: u64; // stack - 0x318 | stack - 0x328 | stack - 0x398 | x22 | x25 | x28
  let mut v41: u64; // stack - 0x318 | stack - 0x328 | stack - 0x398 | stack - 0x3a8 | x19 | x25 | x27 | x28 | x8
  let mut v42: u32; // s8 | stack - 0x2ac
  let mut v43: *mut u64; // stack - 0x3d8 | x19 | x8
  let mut v44: i64; // stack - 0x3b8 | x8
  let mut v45: *mut u64; // stack - 0x3b0 | x26 | x8
  let mut v46: *mut (); // stack - 0x3a0 | x21 | x8
  let mut v47: u64; // stack - 0x398 | x22 | x27 | x8
  let mut v48: *mut (); // stack - 0x388 | x21 | x8
  let mut v49: *mut u64; // stack - 0x380 | x22 | x27 | x8
  let mut v50: i64; // d0 | stack - 0x378 | w9 | x10
  let mut v51: i64; // q0 | stack - 0x370 | x11
  let mut v52: i64; // d1 | stack - 0x368 | x12
  let mut v53: i64; // q1 | stack - 0x360 | x13
  let mut v54: i64; // q0 | q4 | stack - 0x350 | stack - 0xb8 | x8
  let mut v55: i64; // d3 | stack - 0x348 | stack - 0xb0 | x14 | x23 | x8
  let mut v56: u64; // d0 | q3 | stack - 0x340 | stack - 0xa8
  let mut v57: u64; // d0 | q0 | stack - 0x338 | stack - 0xa0
  let mut v58: u64; // q0 | stack - 0x330 | stack - 0x98 | x15
  let mut v59: u64; // d2 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v60: i64; // q2 | stack - 0x320 | x0 | x21
  let mut v61: u64; // d1 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v62: *mut u64; // q1 | stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  let mut v63: u64; // d1 | d2 | stack - 0x308 | stack - 0xf0
  let mut v64: u64; // q1 | q2 | stack - 0x300 | stack - 0xe8
  let mut v65: *mut u64; // d3 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | x0 | x24
  let mut v66: u64; // d0 | q3 | stack - 0x2f0 | stack - 0xe0
  let mut v67: u64; // d4 | q0 | stack - 0x2e8 | stack - 0xd8
  let mut v68: *mut u64; // q4 | stack - 0x2a0 | stack - 0x2e0 | x19
  let mut v69: u64; // d0 | d1 | stack - 0x2d8 | stack - 0xd0
  let mut v70: u64; // q0 | q1 | stack - 0x2d0 | stack - 0xc8
  let mut v71: *mut u64; // d1 | stack - 0x2a0 | stack - 0x2c8 | x8
  let mut v72: [u8; 16]; // d0 | d2 | q0 | q1 | stack - 0x2c0 | stack - 0x90
  let mut v73: u32; // stack - 0x2b0 | w22
  let mut v74: u32; // s8 | stack - 0x2ac
  let mut v75: u8; // stack - 0x2a8 | w23
  let mut v76: u8; // stack - 0x2a7 | w9
  let mut v77: u8; // stack - 0x2a6 | stack - 0x3c4 | w14 | w8
  let mut v78: u8; // stack - 0x2a5 | w26
  let mut v79: u32; // stack - 0x2a4
  let mut v80: u8; // stack - 0x298
  let mut v81: [u8; 7]; // stack - 0x297
  let mut v82: *mut u64; // d1 | q0 | stack - 0x290 | stack - 0x3b0 | x26 | x8
  let mut v83: u8; // stack - 0x288
  let mut v84: [u8; 7]; // stack - 0x287
  let mut v85: u64; // d0 | stack - 0x280
  let mut v86: *mut (); // q0 | stack - 0x278
  let mut v87: *mut u64; // d1 | stack - 0x270
  let mut v88: i64; // q1 | stack - 0x268
  let mut v89: i64; // d0 | stack - 0x260
  let mut v90: i64; // q0 | stack - 0x258
  let mut v91: i64; // d1 | stack - 0x250
  let mut v92: i64; // q1 | stack - 0x248
  let mut v93: u64; // d0 | stack - 0x240
  let mut v94: i64; // q0 | stack - 0x238
  let mut v95: i64; // d1 | stack - 0x230
  let mut v96: i64; // q1 | stack - 0x228
  let mut v97: i64; // d0 | stack - 0x220
  let mut v98: i64; // q0 | stack - 0x218
  let mut v99: i64; // d1 | stack - 0x210
  let mut v100: i64; // q1 | stack - 0x208
  let mut v101: i64; // d0 | stack - 0x200
  let mut v102: i64; // q0 | stack - 0x1f8
  let mut v103: i64; // d1 | stack - 0x1f0
  let mut v104: i64; // q1 | stack - 0x1e8
  let mut v105: i64; // d0 | stack - 0x1e0
  let mut v106: i64; // q0 | stack - 0x1d8
  let mut v107: i64; // stack - 0x1d0 | x8
  let mut v108: i64; // d0 | stack - 0x1c8 | stack - 0x378 | x10
  let mut v109: i64; // q0 | stack - 0x1c0 | stack - 0x370 | x11
  let mut v110: i64; // d1 | stack - 0x1b8 | stack - 0x368 | x12
  let mut v111: i64; // q1 | stack - 0x1b0 | stack - 0x360 | x13
  let mut v112: i64; // d0 | d4 | stack - 0x1a8 | stack - 0x358 | stack - 0xc0 | x8
  let mut v113: i64; // q0 | q4 | stack - 0x1a0 | stack - 0x350 | stack - 0xb8
  let mut v114: i64; // d3 | stack - 0x198 | stack - 0x348 | x8
  let mut v115: u64; // d0 | q3 | stack - 0x190 | stack - 0x340 | stack - 0xa8
  let mut v116: u64; // d0 | q0 | stack - 0x188 | stack - 0x338 | stack - 0xa0
  let mut v117: u64; // q0 | stack - 0x180 | stack - 0x330 | stack - 0x98 | x15
  let mut v118: u64; // d2 | stack - 0x178 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v119: i64; // q2 | stack - 0x170 | stack - 0x320 | x0 | x21
  let mut v120: u64; // d1 | stack - 0x168 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v121: *mut u64; // q1 | stack - 0x160 | stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  let mut v122: u64; // d1 | d2 | stack - 0x158 | stack - 0x308 | stack - 0xf0
  let mut v123: u64; // q1 | q2 | stack - 0x150 | stack - 0x300 | stack - 0xe8
  let mut v124: *mut u64; // d3 | stack - 0x148 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | x0 | x24
  let mut v125: u64; // d0 | q3 | stack - 0x140 | stack - 0x2f0 | stack - 0xe0
  let mut v126: u64; // d4 | q0 | stack - 0x138 | stack - 0x2e8 | stack - 0xd8
  let mut v127: *mut u64; // q4 | stack - 0x130 | stack - 0x2a0 | stack - 0x2e0 | x19
  let mut v128: u64; // d0 | d1 | stack - 0x128 | stack - 0x2d8 | stack - 0xd0
  let mut v129: u64; // q0 | q1 | stack - 0x120 | stack - 0x2d0 | stack - 0xc8
  let mut v130: *mut u64; // d1 | stack - 0x118 | stack - 0x2a0 | stack - 0x2c8 | x8
  let mut v131: u64; // q1 | stack - 0x110 | stack - 0x2c0
  let mut v132: u64; // d2 | stack - 0x108 | stack - 0x2b8
  let mut v133: u64; // q2 | stack - 0x100
  let mut v134: u64; // stack - 0xf8 | x9
  let mut v135: i64; // q0 | stack - 0xb8
  let mut v136: i64; // stack - 0x348 | stack - 0xb0 | x14 | x23 | x8
  let mut v137: u64; // q0 | stack - 0xa0
  let mut v138: u64; // stack - 0x98 | x15
  let mut v139: u64; // d0 | stack - 0x90
  let mut v140: *mut u64; // q0 | stack - 0x290 | stack - 0x88
  
  v34 = (*a1).field_0x28;
  v25 = (*a1).field_0x30;
  v36 = v25 as i64 * 0x28;
  v28 = (v34 as i64 + v36) as *mut ();
  v30 = (v34 as i64 + v36) as *mut ();
  v31 = v25 as i64 * -0x28;
  v35 = v25;
  loop {
    v26 = v31;
    if v26 == 0 {
      if v25 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103572d5c */ panic!("kuna: unstructured goto to label_103572d5c");
      }
      break;
    }
    v27 = (v30 as i64 + -7) as *mut u8;
    v30 = (v30 as i64 + -0x28) as *mut ();
    v35 = (v35 as i64 + -1) as *mut u64;
    v31 = v26 + 0x28;
    if !(*v27 != b'\0') {
      break;
    }
  }
  loop {
    v25 = (v25 as i64 + -1) as *mut u64;
    if (*((v28 as i64 + -7) as *mut u8) == b'\0' && (*((v28 as i64 + -0x18) as *mut i64) != 0)) {
      v31 = *((v28 as i64 + -0x18) as *mut i64) * 0xa0;
      v23 = *((v28 as i64 + -0x20) as *mut *mut i64);
      while v31 != 0 {
        v24 = &mut v23[0x14];
        v32 = *v23;
        v31 -= 0xa0;
        v23 = v24;
        if v32 != -0x7ffffffffffffffb {
          v35 = v25;
          /* kuna: unstructured goto to label_103572d38 */ panic!("kuna: unstructured goto to label_103572d38");
        }
      }
    }
    v28 = (v28 as i64 + -0x28) as *mut ();
    if !(v34 != v28) {
      break;
    }
  }
  if v26 != 0 { // branch-flip
// label_103572d38:
    v25 = core::ptr::null_mut__;
    v31 = v36;
    v27 = (v34 as i64 + 0x21) as *mut u8;
    loop {
      v29 = &mut v27[0x28];
      if *v27 != 0x2 && v25 < v35 {
        v15 = 1;
        /* kuna: unstructured goto to label_103572dc8 */ panic!("kuna: unstructured goto to label_103572dc8");
      }
      v25 = (v25 as i64 + 1) as *mut u64;
      v31 -= 0x28;
      v27 = v29;
      if !(v31 != 0) {
        break;
      }
    }
// label_103572d5c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd8,8) as *mut i64;
    if v23 != core::ptr::null_mut__ {
      v31 = (*a1).field_0xa8;
      v36 = (*a1).field_0xb0;
      v26 = (*a1).field_0xb8;
      v23[0x14] = (*a1).field_0xa0;
      v23[0x15] = v31;
      v23[0x16] = v36;
      v23[0x17] = v26;
      v31 = (*a1).field_0xc8;
      v23[0x18] = (*a1).field_0xc0;
      v23[0x19] = v31;
      v23[0x1a] = (*a1).field_0xd0;
      v31 = (*a1).field_0x68;
      v36 = (*a1).field_0x70;
      v26 = (*a1).field_0x78;
      v23[0xc] = (*a1).field_0x60;
      v23[0xd] = v31;
      v23[0xe] = v36;
      v23[0xf] = v26;
      v31 = (*a1).field_0x88;
      v36 = (*a1).field_0x90;
      v26 = (*a1).field_0x98;
      v23[0x10] = (*a1).field_0x80;
      v23[0x11] = v31;
      v23[0x12] = v36;
      v23[0x13] = v26;
      v28 = (*a1).field_0x28;
      v25 = (*a1).field_0x30;
      v31 = (*a1).field_0x38;
      v23[4] = *((*a1).field_0x20 as *mut i64);
      v23[5] = v28 as i64;
      v23[6] = v25 as i64;
      v23[7] = v31;
      v31 = (*a1).field_0x48;
      v36 = (*a1).field_0x50;
      v26 = (*a1).field_0x58;
      v23[8] = (*a1).field_0x40;
      v23[9] = v31;
      v23[10] = v36;
      v23[0xb] = v26;
      v31 = (*a1).field_0x8;
      v36 = (*a1).field_0x10;
      v26 = (*a1).field_0x18;
      *v23 = (*a1).field_0x0;
      v23[1] = v31;
      v23[2] = v36;
      v23[3] = v26;
      *a0 = 2;
      a0[1] = v23 as u64;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd8);
    v25 = a0;
    v136 = v36;
    v38 = v65;
    v33 = v68;
    v2 = v73;
    v42 = v74;
    v6 = v75;
    v5 = v77;
    v4 = v78;
// label_1035734c0:
    v78 = v4;
    v77 = v5;
    v75 = v6;
    v74 = v42;
    v73 = v2;
    v68 = v33;
    v65 = v38;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent(&mut v22,v136,v35,8,0x28);
    v136 = v55;
// label_103573350:
    memcpy((v54 + v136 * 0x28) as *mut (),v34,v35 as i64 * 0x28);
    v2 = v73;
    v42 = v74;
    v6 = v75;
    v5 = v77;
    v4 = v78;
  }
  else {
    if *((v34 as i64 + 0x21) as *mut u8) == 0x2 {
      v27 = (v34 as i64 + 0x49) as *mut u8;
      v31 = v36;
      loop {
        v31 -= 0x28;
        if v31 == 0 {
          /* kuna: unstructured goto to label_103572d5c */ panic!("kuna: unstructured goto to label_103572d5c");
        }
        v29 = &mut v27[0x28];
        v3 = *v27;
        v27 = v29;
        if !(v3 == 0x2) {
          break;
        }
      }
    }
    v15 = 0;
// label_103572dc8:
    v31 = 0;
    v25 = core::ptr::null_mut__;
    v16 = core::ptr::null_mut__;
    v44 = 8;
    v45 = core::ptr::null_mut__;
    v18 = 0;
    v46 = 0x8 as *mut ();
    v47 = 0;
    v17 = core::ptr::null_mut__;
    v48 = 0x8 as *mut ();
    v49 = core::ptr::null_mut__;
    v26 = *((*a1).field_0x20 as *mut i64);
    *((*a1).field_0x20 as *mut u64) = 0;
    (*a1).field_0x28 = 0x8 as *mut ();
    (*a1).field_0x30 = core::ptr::null_mut__;
    loop {
      loop {
        v38 = v49;
        v41 = v47;
        v33 = v45;
        v32 = *((v34 as i64 + v31) as *mut i64);
        if v32 == -1 {
          if v36 + -0x28 != v31 {
            v25 = (v34 as i64 + v31 + 0x40) as *mut u64;
            v41 = ((v36 - v31) - 0x28) as u64 / 0x28;
            loop {
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut v25[-3]);
              if v25[-3] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25[-2],v25[-3] * 0xa0,8);
              }
              v23 = *v25 as *mut i64;
              if v23 != core::ptr::null_mut__ {
                v31 = *v23;
                *v23 = v31 + -1;
                LORelease();
                if v31 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(v25);
                }
              }
              v25 = &mut v25[5];
              v41 -= 1;
              if !(v41 != 0) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_103573018 */ panic!("kuna: unstructured goto to label_103573018");
        }
        v19 = *((v34 as i64 + v31 + 8) as *mut *mut u64);
        v80 = *((v34 as i64 + v31 + 0x10) as *mut u64) as u8;
        v14._0_16_ = *((v34 as i64 + v31 + 0x11) as *mut [u8; 16]);
        v83 = SUB161(v14._0_16_,0xf);
        v82 = SUB168(v14._0_16_,7);
        v81 = SUB167(v14._0_16_,0);
        v3 = *((v34 as i64 + v31 + 0x21) as *mut u8);
        v50 = CONCAT26(v50._6_2_,*((v34 as i64 + v31 + 0x22) as *mut [u8; 6]));
        if v3 != 0x2 {
          break;
        }
        if v45 == v16 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v16);
        }
        v23 = (v44 + v33 as i64 * 0x28) as *mut i64;
        *v23 = v32;
        v23[1] = v19 as i64;
        v23[2] = CONCAT71(v81,v80);
        v12._7_8_ = v82 as u64;
        v12._0_7_ = v81;
        v12[0xf] = v83;
        *((v23 as i64 + 0x11) as *mut [u8; 16]) = v12._0_16_;
        *((v23 as i64 + 0x21) as *mut u8) = 2;
        *((v23 as i64 + 0x22) as *mut u32) = v50 as u32;
        *((v23 as i64 + 0x26) as *mut u16) = v50._4_2_;
        v45 = (v33 as i64 + 1) as *mut u64;
// label_103572f1c:
        v32 = v31 + 0x28;
        v25 = (v25 as i64 + 1) as *mut u64;
        v31 += 0x28;
        if v36 - v32 == 0 {
          /* kuna: unstructured goto to label_103573018 */ panic!("kuna: unstructured goto to label_103573018");
        }
      }
      v1 = 0;
      if v35 <= v25 {
        v1 = v15;
      }
      if v1 {
        if v49 == v17 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v17);
        }
        v23 = (v48 as i64 + v38 as i64 * 0x28) as *mut i64;
        *v23 = v32;
        v23[1] = v19 as i64;
        v23[2] = CONCAT71(v81,v80);
        v13._7_8_ = v82 as u64;
        v13._0_7_ = v81;
        v13[0xf] = v83;
        *((v23 as i64 + 0x11) as *mut [u8; 16]) = v13._0_16_;
        *((v23 as i64 + 0x21) as *mut u8) = v3;
        *((v23 as i64 + 0x22) as *mut u32) = v50 as u32;
        *((v23 as i64 + 0x26) as *mut u16) = v50._4_2_;
        v49 = (v38 as i64 + 1) as *mut u64;
        /* kuna: unstructured goto to label_103572f1c */ panic!("kuna: unstructured goto to label_103572f1c");
      }
      if v47 == v18 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v18);
      }
      v23 = (v46 as i64 + v41 * 0x28) as *mut i64;
      *v23 = v32;
      v23[1] = v19 as i64;
      v23[2] = CONCAT71(v81,v80);
      v14._7_8_ = v82 as u64;
      v14._0_7_ = v81;
      v14[0xf] = v83;
      *((v23 as i64 + 0x11) as *mut [u8; 16]) = v14._0_16_;
      *((v23 as i64 + 0x21) as *mut u8) = v3;
      *((v23 as i64 + 0x22) as *mut u32) = v50 as u32;
      *((v23 as i64 + 0x26) as *mut u16) = v50._4_2_;
      v47 = v41 + 1;
      v31 += 0x28;
      v25 = (v25 as i64 + 1) as *mut u64;
      if !(v36 - v31 != 0) {
        break;
      }
    }
// label_103573018:
    if v26 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v26 * 0x28,8);
    }
    v81 = ((v44 as u64) >> 8) as [u8; 7];
    v80 = v44 as u8;
    v19 = v16;
    v82 = v45;
    v25 = (*a1).field_0x30;
    if v25 != core::ptr::null_mut__ {
      v23 = (*a1).field_0x28;
      loop {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(v23);
        if *v23 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[1],*v23 * 0xa0,8);
        }
        v24 = v23[3] as *mut i64;
        if v24 != core::ptr::null_mut__ {
          v31 = *v24;
          *v24 = v31 + -1;
          LORelease();
          if v31 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(&mut v23[3]);
          }
        }
        v23 = &mut v23[5];
        v25 = (v25 as i64 + -1) as *mut u64;
        if !(v25 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if *((*a1).field_0x20 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x28,*((*a1).field_0x20 as *mut i64) * 0x28,8);
    }
    v7[8] = v80;
    v7._0_8_ = v19 as u64;
    v7._9_7_ = v81;
    (*a1).field_0x20[0] = v19 as u8;
    (*a1).field_0x20[1] = ((v19 as u64) >> 8) as u8;
    (*a1).field_0x20[2] = ((v19 as u64) >> 0x10) as u8;
    (*a1).field_0x20[3] = ((v19 as u64) >> 0x18) as u8;
    (*a1).field_0x20[4] = ((v19 as u64) >> 0x20) as u8;
    (*a1).field_0x20[5] = ((v19 as u64) >> 0x28) as u8;
    (*a1).field_0x20[6] = ((v19 as u64) >> 0x30) as u8;
    (*a1).field_0x20[7] = ((v19 as u64) >> 0x38) as u8;
    (*a1).field_0x28 = SUB168(v7._0_16_,8) as *mut ();
    (*a1).field_0x30 = v82;
    if (*a1).field_0x68 != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut (*a1).field_0x68);
      v9._1_7_ = v81;
      v9[0] = v80;
      v9._8_8_ = v82 as u64;
      v39 = v19;
      if (*a1).field_0x80 != -1 {
        /* kuna: unstructured goto to label_10357310c */ panic!("kuna: unstructured goto to label_10357310c");
      }
// label_10357315c:
      v25 = 0xffffffffffffffff as *mut u64;
      if (*a1).field_0x98 == -1 {
        /* kuna: unstructured goto to label_103573170 */ panic!("kuna: unstructured goto to label_103573170");
      }
// label_103573130:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut (*a1).field_0x98);
      v11._1_7_ = v81;
      v11[0] = v80;
      v11._8_8_ = v82 as u64;
      v33 = v19;
    }
    else {
      v39 = 0xffffffffffffffff as *mut u64;
      if (*a1).field_0x80 == -1 {
        /* kuna: unstructured goto to label_10357315c */ panic!("kuna: unstructured goto to label_10357315c");
      }
// label_10357310c:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut (*a1).field_0x80);
      v10._1_7_ = v81;
      v10[0] = v80;
      v10._8_8_ = v82 as u64;
      v25 = v19;
      if (*a1).field_0x98 != -1 {
        /* kuna: unstructured goto to label_103573130 */ panic!("kuna: unstructured goto to label_103573130");
      }
// label_103573170:
      v33 = 0xffffffffffffffff as *mut u64;
    }
    v4 = *((&mut (*a1).field_0xd0 as i64 + 3) as *mut u8);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsdNV5Aq88hmr_5agent(&mut v20,(*a1).field_0x20);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsdNV5Aq88hmr_5agent(&mut v21,&mut (*a1).field_0x38);
    v41 = (*a1).field_0x60;
    v31 = v41 * 0x18;
    v38 = v25;
    if v41 <= 0x555555555555555 {
      /* kuna: unstructured goto to label_1035731bc */ panic!("kuna: unstructured goto to label_1035731bc");
    }
    v37 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v37,v31);
      v38 = v25;
// label_1035731bc:
      v5 = *((&mut (*a1).field_0xd0 as i64 + 2) as *mut u8);
      if v31 == 0 {
        v36 = 8;
        /* kuna: unstructured goto to label_103573284 */ panic!("kuna: unstructured goto to label_103573284");
      }
      v25 = (*a1).field_0x58 as *mut u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v37 = 8;
      v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,8);
      if !(v36 == 0) {
        break;
      }
    }
    if v41 != 0 {
      v26 = 0;
      v40 = v41;
      loop {
        if v31 - v26 == 0 {
          break;
        }
        v40 -= 1;
        v35 = &mut v25[3];
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,v25);
        v8[8] = v80;
        v8._0_8_ = v19 as u64;
        v8._9_7_ = v81;
        *((v36 + v26) as *mut [u8; 16]) = v8._0_16_;
        *(((v36 + v26) as *mut [u8; 16])[1] as *mut *mut u64) = v82;
        v26 += 0x18;
        v25 = v35;
        if !(v40 != 0) {
          break;
        }
      }
    }
// label_103573284:
    v2 = *(&mut (*a1).field_0xc8 as *mut u32);
    v42 = *((&mut (*a1).field_0xc8 as i64 + 4) as *mut u32);
    v6 = *(&mut (*a1).field_0xd0 as *mut u8);
    v71 = (*a1).field_0xb0 as *mut u64;
    if v71 != 0xffffffffffffffff as *mut u64 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut (*a1).field_0xb0);
      v139 = CONCAT71(v81,v80);
      v140 = v82;
      v71 = v19;
    }
    v76 = *((&mut (*a1).field_0xd0 as i64 + 1) as *mut u8);
    v50 = (*a1).field_0x0;
    v51 = (*a1).field_0x8;
    v52 = (*a1).field_0x10;
    v53 = (*a1).field_0x18;
    v63 = v9._0_8_;
    v64 = v9._8_8_;
    v66 = v10._0_8_;
    v67 = v10._8_8_;
    v69 = v11._0_8_;
    v70 = v11._8_8_;
    v22 = v20;
    v54 = v135;
    v56 = v21;
    v57 = v137;
    v55 = v136;
    v58 = v138;
    v72._8_8_ = v140 as u64;
    v72._0_8_ = v139;
    v25 = v17;
    v34 = v48;
    v35 = v49;
    v43 = a0;
    v59 = v41;
    v60 = v36;
    v61 = v41;
    v62 = v39;
    if ((v20 - v136) as *mut u64) < v49 {
      /* kuna: unstructured goto to label_1035734c0 */ panic!("kuna: unstructured goto to label_1035734c0");
    }
    v65 = v38;
    v68 = v33;
    v73 = v2;
    v74 = v42;
    v75 = v6;
    v77 = v5;
    v78 = v4;
    if v49 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103573350 */ panic!("kuna: unstructured goto to label_103573350");
    }
  }
  v78 = v4;
  v77 = v5;
  v75 = v6;
  v74 = v42;
  v73 = v2;
  v55 = v136 + v35 as i64;
  if v25 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v25 as i64 * 0x28,8);
  }
  v40 = v47;
  v28 = v46;
  v41 = v18;
  v25 = (*a1).field_0x30;
  if v47 <= ((*((*a1).field_0x20 as *mut i64) - v25 as i64) as u64) { // branch-flip
    if v47 == 0 {
      /* kuna: unstructured goto to label_1035733c8 */ panic!("kuna: unstructured goto to label_1035733c8");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent((*a1).field_0x20,v25,v47,8,0x28);
    v25 = (*a1).field_0x30;
  }
  memcpy(((*a1).field_0x28 as i64 + v25 as i64 * 0x28) as *mut (),v28,v40 * 0x28);
// label_1035733c8:
  (*a1).field_0x30 = (v25 as i64 + v40) as *mut u64;
  if v41 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v41 * 0x28,8);
  }
  v101 = (*a1).field_0xa0;
  v102 = (*a1).field_0xa8;
  v103 = (*a1).field_0xb0;
  v104 = (*a1).field_0xb8;
  v105 = (*a1).field_0xc0;
  v106 = (*a1).field_0xc8;
  v93 = (*a1).field_0x60;
  v94 = (*a1).field_0x68;
  v95 = (*a1).field_0x70;
  v96 = (*a1).field_0x78;
  v97 = (*a1).field_0x80;
  v98 = (*a1).field_0x88;
  v99 = (*a1).field_0x90;
  v100 = (*a1).field_0x98;
  v85 = *((*a1).field_0x20 as *mut u64);
  v86 = (*a1).field_0x28;
  v87 = (*a1).field_0x30;
  v88 = (*a1).field_0x38;
  v89 = (*a1).field_0x40;
  v90 = (*a1).field_0x48;
  v91 = (*a1).field_0x50;
  v92 = (*a1).field_0x58;
  v19 = (*a1).field_0x0 as *mut u64;
  v82 = (*a1).field_0x10 as i64;
  v81 = (((*a1).field_0x8 as u64) >> 8) as [u8; 7];
  v80 = (*a1).field_0x8 as u8;
  v84 = (((*a1).field_0x18 as u64) >> 8) as [u8; 7];
  v83 = (*a1).field_0x18 as u8;
  v133 = CONCAT44(v74,v73);
  v130 = v71;
  v131 = v72._0_8_;
  v132 = v72._8_8_;
  v122 = v63;
  v123 = v64;
  v124 = v65;
  v125 = v66;
  v126 = v67;
  v127 = v68;
  v128 = v69;
  v129 = v70;
  v114 = v55;
  v115 = v56;
  v116 = v57;
  v117 = v58;
  v118 = v59;
  v119 = v60;
  v120 = v61;
  v121 = v62;
  v112 = v22;
  v113 = v54;
  v108 = v50;
  v109 = v51;
  v107 = (*a1).field_0xd0;
  v134 = CONCAT44(v79,CONCAT13(v78,CONCAT12(v77,CONCAT11(v76,v75))));
  v110 = v52;
  v111 = v53;
  memcpy(v43,&mut v19,0x1b0);
  return;
}
