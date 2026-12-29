// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102a321f8; symbol: __RNvMs3_NtCs8IpwkmZUuEM_11thread_view12model_pickerNtB5_19ModelPickerDelegate13reload_models

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCs8IpwkmZUuEM_11thread_view12model_pickerNtB5_19ModelPickerDelegate13reload_models(mut a0: i64, mut a1: *mut i64, mut a2: *mut u32, mut a3: i64)
{
  let mut v1: u32; // stack - 0x62c | w1
  let mut v2: u32; // stack - 0x630 | w2
  let mut v3: *mut (); // stack - 0x5e0 | x27 | x8
  let mut v4: u8; // w24
  let mut v5: u8; // w19
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x2c0 | stack - 0x30f | stack - 0x310 | stack - 0x3b0 | stack - 0xc0 | w8 | x20 | x25
  let mut v7: [u8; 16]; // q0 | stack - 0x2b1 | stack - 0x2f8 | stack - 0x2ff | stack - 0x300
  let mut v8: [u8; 8]; // q0 | stack - 0x120 | stack - 0x2b1 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x30f | stack - 0x310 | stack - 0x3e7 | stack - 0x3e8 | w19 | w8 | x1 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0x2b1 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x310 | stack - 0x351 | x1:x0
  let mut v10: [u8; 8]; // q0 | stack - 0x100 | stack - 0x2b1 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | w8
  let mut v11: [u8; 16]; // q1 | stack - 0x2b1 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0
  let mut v12: [u8; 16]; // q0 | stack - 0x2b1 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x300
  let mut v13: [u8; 16]; // q0 | stack - 0x2b1 | stack - 0x2b7 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x300
  let mut v14: [u8; 16]; // q1 | stack - 0x2a7 | stack - 0x2a8 | stack - 0x300
  let mut v15: u64; // stack - 0xb8 | x25
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0x290 | stack - 0x29f | stack - 0x2f0 | stack - 0x310 | x8
  let mut v17: u8; // stack - 0x310 | stack - 0x3e8 | w19
  let mut v18: [u8; 7]; // stack - 0x28f | stack - 0x30f
  let mut v19: [u8; 8]; // stack - 0xa0 | x20
  let mut v20: [*mut i64; 2]; // stack - 0x478 | x8
  let mut v21: *mut i64; // stack - 0x458 | x8
  let mut v22: u8; // stack - 0x2c0 | stack - 0x3e8 | w19 | w25 | w8
  let mut v23: *mut i64; // stack - 0x5d0 | x19 | x8
  let mut v24: [u64; 7]; // stack - 0x5b0 | x8
  let mut v25: u8; // stack - 0x2b8
  let mut v26: u8; // stack - 0x310 | stack - 0x3e8 | w19 | w22 | w8
  let mut v27: i64; // stack - 0x3d0 | x8
  let mut v28: *mut i64; // stack - 0x390 | x8 | x9
  let mut v29: u8; // stack - 0x290 | stack - 0x2c0 | stack - 0x310 | stack - 0x3b0 | stack - 0x3e8 | w19 | w8
  let mut v30: *mut u8; // stack - 0x148 | w8 | x8
  let mut v31: u64; // d0 | stack - 0x340
  let mut v32: [u8; 8]; // d0 | q0 | stack - 0x120 | stack - 0xe0 | w8
  let mut v33: i64; // stack - 0x418 | x8
  let mut v34: [u8; 8]; // d0 | q0 | stack - 0x120 | stack - 0xa0 | w8 | x20
  let mut v35: *mut u8; // stack - 0x130 | x8 | x9
  let mut v36: *mut *const (); // q0 | stack - 0x98 | x25 | x8
  let mut v37: u8; // stack - 0x2a8
  let mut v38: *mut i64; // stack - 0xf8 | x8
  let mut v39: [*mut *const (); 2]; // stack - 0x140 | x8
  let mut v40: u8; // stack - 0x280 | stack - 0x2b0 | stack - 0x2b1 | stack - 0x300
  let mut v41: *mut *const (); // stack - 0x118 | x20 | x8 | x9
  let mut v42: *mut i64; // q0 | stack - 0xd8 | x8
  let mut v43: *mut i64; // stack - 0x380 | x8 | x9
  let mut v44: u64; // d0 | stack - 0x310 | stack - 0x3b0 | w8
  let mut v45: *mut i64; // q0 | stack - 0x3a8 | x8
  let mut v46: *mut i64; // stack - 0x3b8 | stack - 0x3c8 | x19 | x8 | x9
  let mut v47: *mut i64; // stack - 0x3c8 | x19 | x8
  let mut v48: *mut i64; // q0 | stack - 0x2b8 | stack - 0x308 | stack - 0x3e0 | x24 | x28 | x8
  let mut v49: u64; // stack - 0x400 | x8
  let mut v50: *mut i64; // q0 | q1 | stack - 0x288 | stack - 0x308 | stack - 0x3a8 | stack - 0x3e0 | x28 | x8
  let mut v51: *mut i64; // stack - 0x438 | stack - 0x458 | stack - 0x5d0 | x8
  let mut v52: *mut i64; // stack - 0x428 | stack - 0x448 | stack - 0x5c0 | x10 | x8
  let mut v53: [*mut i64; 2]; // stack - 0x468 | x8
  let mut v54: *mut i64; // stack - 0x448 | x10 | x8
  let mut v55: [*mut i64; 2]; // stack - 0x570 | x8
  let mut v56: [*mut i64; 2]; // stack - 0x558 | x8
  let mut v57: [*mut i64; 2]; // stack - 0x540 | x8
  let mut v58: [*mut i64; 2]; // stack - 0x528 | x8
  let mut v59: [*mut i64; 2]; // stack - 0x4f8 | x8
  let mut v60: [*mut i64; 2]; // stack - 0x4e0 | x8
  let mut v61: [*mut i64; 2]; // stack - 0x510 | x8
  let mut v62: [*mut i64; 2]; // stack - 0x4c8 | x8
  let mut v63: [*mut i64; 8]; // stack - 0x4b8 | x8
  let mut v64: *mut i64; // stack - 0x5c0 | x10 | x8
  let mut v65: bool; // stack - 0x5fc | tmpzr | w11 | w20 | w21 | w8 | w9 | zr
  let mut v66: i64; // stack - 0x5f8 | tmp_ldxn | x0 | x11 | x19 | x24 | x8 | x9
  let mut v67: i64; // d3 | stack - 0x5d8 | tmp_ldxn | x10 | x27 | x8
  let mut v68: i64; // q1 | stack - 0x3c0 | stack - 0x628 | stack - 0x640 | tmp_ldxn | x0 | x10 | x20 | x21 | x8 | x9
  let mut v69: u32; // stack - 0x600 | w0
  let mut v70: *mut (); // stack - 0x5e0 | stack - 0x5f0 | x0 | x1 | x27 | x8 | x9
  let mut v71: *mut (); // x0
  let mut v72: *mut [u8; 16]; // x0 | x19
  let mut v73: *mut i64; // stack - 0x3e0 | x1 | x20 | x28
  let mut v74: u64; // stack - 0x3d8 | stack - 0x5e8 | x10 | x19 | x2 | x24 | x25
  let mut v75: *mut i64; // stack - 0x3c8 | stack - 0x3e0 | stack - 0x5d0 | tmp_ldxn | x0 | x19 | x24 | x28 | x8 | x9
  let mut v76: u64; // d9 | q0 | stack - 0x2b0 | stack - 0x2b8 | stack - 0xc0 | x12 | x20 | x21 | x23 | x8
  let mut v77: i64; // d4 | stack - 0x408 | tmp_ldxn | x10 | x19 | x20 | x26 | x8
  let mut v78: i64; // x21 | x27 | x8
  let mut v79: *mut u64; // x0 | x20 | x21 | x8
  let mut v80: *mut u8; // stack - 0x5e8 | x8 | x9
  let mut v81: *mut u64; // x8
  let mut v82: *mut i64; // stack - 0x3e0 | stack - 0x5c0 | tmp_ldxn | x1 | x10 | x20 | x24 | x26 | x8
  let mut v83: *mut *const (); // pc | stack - 0x118 | stack - 0x98 | x20 | x25 | x9
  let mut v84: u64; // stack - 0x3d8 | stack - 0x3f0 | stack - 0x5c8 | x0 | x19 | x2 | x21 | x22 | x23 | x25 | x9
  let mut v85: u8; // b8 | d8 | h8 | s8 | stack - 0x290 | stack - 0x2c0 | stack - 0x310 | stack - 0x3e8 | w10 | w19 | w25 | w28 | w8
  let mut v86: *mut u64; // stack - 0x3f8 | stack - 0x638 | x0 | x10 | x19 | x22 | x8
  let mut v87: i64; // q3 | stack - 0x620 | x10 | x8
  let mut v88: *mut u64; // x10
  let mut v89: *mut u64; // x10
  let mut v90: u64; // stack - 0x3d8 | stack - 0x5e0 | x10 | x11 | x2 | x20 | x25 | x8
  let mut v91: u64; // stack - 0x3d8 | stack - 0x5e0 | stack - 0x5e8 | x10 | x11 | x2 | x22 | x25 | x28 | x8
  let mut v92: u64; // x2 | x22
  let mut v93: i64; // q4 | x21 | x23 | x8
  let mut v94: u8; // w28
  let mut v95: [u8; 16]; // d0 | q0
  let mut v96: i64; // d2 | stack - 0x648 | x10 | x8 | x9
  let mut v97: i64; // q2 | stack - 0x640 | x8
  let mut v98: *mut *mut i64; // stack - 0x678 | stack - 0x688 | x10 | x8
  let mut v99: *mut *mut i64; // stack - 0x670 | stack - 0x680 | x9
  let mut v100: u8; // stack - 0x65c
  let mut v101: *mut u64; // stack - 0x658 | x8
  let mut v102: u32; // stack - 0x600 | w0 | w10
  let mut v103: u64; // stack - 0x5c8 | x9
  let mut v104: u64; // stack - 0x2b0 | stack - 0x5b8 | x11 | x8
  let mut v105: u8; // stack - 0x578 | w8
  let mut v106: u8; // stack - 0x560 | w8
  let mut v107: u8; // stack - 0x548 | w8
  let mut v108: u8; // stack - 0x530 | w8
  let mut v109: u8; // stack - 0x518 | w8
  let mut v110: u8; // stack - 0x500 | w8
  let mut v111: u8; // stack - 0x4e8 | w8
  let mut v112: u8; // stack - 0x4d0 | w8
  let mut v113: u64; // stack - 0x450 | x9
  let mut v114: u64; // stack - 0x440 | x11
  let mut v115: u64; // stack - 0x430 | stack - 0x450 | stack - 0x5c8 | x2 | x9
  let mut v116: u64; // stack - 0x420 | stack - 0x440 | stack - 0x5b8 | x11 | x2
  let mut v117: i64; // stack - 0x410 | x8
  let mut v118: i64; // stack - 0x2b0 | stack - 0x408 | x20 | x8
  let mut v119: *mut u64; // stack - 0x3f8 | x19 | x22 | x8
  let mut v120: u64; // stack - 0x3f0 | x21 | x8
  let mut v121: [u8; 7]; // stack - 0x30f | stack - 0x3e7
  let mut v122: u64; // stack - 0x2b0 | stack - 0x300 | stack - 0x3d8 | x2 | x25 | x8
  let mut v123: i64; // stack - 0x3c0 | x20
  let mut v124: u64; // stack - 0x300 | stack - 0x3a0 | x8
  let mut v125: u64; // stack - 0x388 | x10
  let mut v126: u64; // stack - 0x378 | x10
  let mut v127: u64; // d0 | stack - 0x370
  let mut v128: u64; // q0 | stack - 0x368
  let mut v129: u64; // d1 | stack - 0x360
  let mut v130: [u8; 7]; // stack - 0x358
  let mut v131: u8; // stack - 0x351
  let mut v132: [u8; 7]; // stack - 0x350
  let mut v133: u64; // q0 | stack - 0x349
  let mut v134: u64; // q0 | stack - 0x338
  let mut v135: u64; // d1 | stack - 0x330
  let mut v136: u64; // q1 | stack - 0x328
  let mut v137: u64; // d0 | stack - 0x320
  let mut v138: u64; // q0 | stack - 0x318
  let mut v139: [u8; 7]; // stack - 0x28f | stack - 0x2bf | stack - 0x30f | stack - 0x3e7
  let mut v140: [u8; 7]; // stack - 0x2ff
  let mut v141: u64; // q0 | stack - 0x2f8
  let mut v142: u64; // d1 | stack - 0x2e0
  let mut v143: [u8; 7]; // stack - 0x287 | stack - 0x2d8
  let mut v144: u8; // stack - 0x280 | stack - 0x2d1 | stack - 0x300
  let mut v145: [u8; 7]; // stack - 0x2d0 | stack - 0x2ff
  let mut v146: [u8; 7]; // stack - 0x2bf
  let mut v147: [u8; 6]; // stack - 0x2b7
  let mut v148: u8; // stack - 0x2b1 | stack - 0x300
  let mut v149: u8; // stack - 0x2b0
  let mut v150: [u8; 6]; // stack - 0x2af
  let mut v151: u8; // stack - 0x2a9
  let mut v152: [u8; 7]; // stack - 0x2a7
  let mut v153: u8; // stack - 0x2a0
  let mut v154: [u8; 15]; // stack - 0x29f
  let mut v155: u8; // stack - 0x290 | stack - 0x310
  let mut v156: [u8; 7]; // stack - 0x28f | stack - 0x30f
  let mut v157: u8; // stack - 0x288
  let mut v158: [u8; 7]; // stack - 0x287
  let mut v159: u8; // stack - 0x280 | stack - 0x300
  let mut v160: [u8; 7]; // stack - 0x27f | stack - 0x2ff
  let mut v161: u64; // stack - 0x128 | x9
  let mut v162: *mut *mut u8; // stack - 0x110 | x8
  let mut v163: *mut *const (); // stack - 0x108
  let mut v164: u64; // stack - 0xf0 | x8
  let mut v165: *mut *mut u8; // stack - 0x110 | stack - 0x2b0 | stack - 0xd0 | x8 | x9
  let mut v166: u64; // stack - 0x2b0 | stack - 0xb0 | x8 | x9
  let mut v167: *mut *mut u8; // stack - 0x110 | stack - 0x90 | x8 | x9
  
  if *((a0 + 0x1510) as *mut i64) != 0 { // branch-flip
    (**((*((a0 + 0x1518) as *mut i64) + 0x98) as *mut *mut *const ()))(&mut v22,*((a0 + 0x1510) as *mut i64) + (*((*((a0 + 0x1518) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a3);
    v84 = CONCAT17(v151,CONCAT61(v150,v149));
    v65 = 1 < v84;
    if v84 != 0 {
      v86 = (CONCAT17(v148,CONCAT61(v147,v25)) + 0x20) as *mut u64;
      loop {
        if v86[-4] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86[-3],v86[-4],1);
        }
        if 0x19 <= *(&mut v86[-1] as *mut u8) {
          v66 = *(*v86 as *mut i64);
          *(*v86 as *mut i64) = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v86);
          }
        }
        if 0x19 <= *(&mut v86[2] as *mut u8) {
          v75 = v86[3] as *mut i64;
          v66 = *v75;
          *v75 = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v86[3]);
          }
        }
        v86 = &mut v86[10];
        v84 -= 1;
        if !(v84 != 0) {
          break;
        }
      }
    }
    v92 = 0;
    if CONCAT71(v146._0_7_,v22) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v148,CONCAT61(v147,v25)),CONCAT71(v146._0_7_,v22) * 0x50,8);
    }
    *((a0 + 0x1531) as *mut bool) = v65;
    if *a1 != 2 {
      /* kuna: unstructured goto to label_102a32398 */ panic!("kuna: unstructured goto to label_102a32398");
    }
// label_102a32340:
    v75 = a1[4] as *mut i64;
    if v75 == core::ptr::null_mut__ {
      v23 = core::ptr::null_mut__;
      /* kuna: unstructured goto to label_102a324dc */ panic!("kuna: unstructured goto to label_102a324dc");
    }
    v66 = *v75;
    *v75 = v66 + 1;
    if v66 < 0 {
      (*(SoftwareBreakpoint(1,0x102a33e90) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v84 = a1[5];
    v82 = a1[6] as *mut i64;
    v66 = *v82;
    *v82 = v66 + 1;
    if v66 < 0 {
      (*(SoftwareBreakpoint(1,0x102a33e90) as *mut *const ()))();
      return;
    }
    v104 = a1[7];
    v23 = v75;
    v103 = v84;
    v64 = v82;
// label_102a323ac:
    v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*a2,a2[1]);
    if (SUB168(v9._0_16_,0) != 0 && ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT17(v148,CONCAT61(v147,v25)) == -0x4bf75b26fbd50ca1 && CONCAT71(v146._0_7_,v22) == 0x7e7e69e1564a67fc)) {
      __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13resolve_model(&mut v22,SUB168(v9._0_16_,0),&mut v23,a3);
      memcpy(v24,&mut v22,0x178);
      if (*a1 == 2 || (2 <= v24[0])) {
        if v23 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102a324e4 */ panic!("kuna: unstructured goto to label_102a324e4");
        }
        v66 = *v23;
        *v23 = v66 + 1;
        if (v66 < 0 || (v66 = *v64, *v64 = v66 + 1, v66 < 0)) {
          (*(SoftwareBreakpoint(1,0x102a33e90) as *mut *const ()))();
          return;
        }
        v51 = v23;
        v115 = v103;
        v52 = v64;
        v116 = v104;
        /* kuna: unstructured goto to label_102a324ec */ panic!("kuna: unstructured goto to label_102a324ec");
      }
      v66 = *v21;
      *v21 = v66 + 1;
      if (v66 < 0 || (v66 = *v54, *v54 = v66 + 1, v66 < 0)) {
        (*(SoftwareBreakpoint(1,0x102a33e90) as *mut *const ()))();
        return;
      }
      v51 = v21;
      v115 = v113;
      v52 = v54;
      v116 = v114;
      v101 = v24;
      v98 = v20;
      v99 = &mut v21;
      /* kuna: unstructured goto to label_102a324fc */ panic!("kuna: unstructured goto to label_102a324fc");
    }
  }
  else {
    *((a0 + 0x1531) as *mut u8) = 0;
    if *a1 == 2 {
      /* kuna: unstructured goto to label_102a32340 */ panic!("kuna: unstructured goto to label_102a32340");
    }
// label_102a32398:
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(&mut v23);
    if v23 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102a323ac */ panic!("kuna: unstructured goto to label_102a323ac");
    }
// label_102a324dc:
    v24[0] = 0xffffffffffffffff;
// label_102a324e4:
    v51 = core::ptr::null_mut__;
// label_102a324ec:
    v101 = core::ptr::null_mut__;
    v98 = 0x138 as *mut *mut i64;
    v99 = 0x158 as *mut *mut i64;
// label_102a324fc:
    v66 = __RNvCse8sEpx4w0MC_14delta_settings7current(a3);
    v33 = 0;
    v117 = 8;
    v118 = 0;
    v49 = 0;
    v119 = 0x8 as *mut u64;
    v120 = 0;
    v1 = *a2;
    v2 = a2[1];
    v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v1,v2);
    v68 = SUB168(v9._0_16_,0);
    if (v68 != 0 && ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT17(v148,CONCAT61(v147,v25)) == -0x4bf75b26fbd50ca1 && CONCAT71(v146._0_7_,v22) == 0x7e7e69e1564a67fc)) {
      if *((v68 + 0x10) as *mut i64) != 0 { // branch-flip
        v100 = 0;
        v96 = *((v68 + 8) as *mut i64) + *((v68 + 0x10) as *mut i64) * 0x40;
        v86 = (&mut v22 as u64 | 1) as *mut u64;
        v68 = *((v68 + 8) as *mut i64);
// label_102a325c4:
        loop {
          v97 = v68 + 0x40;
          if (*a1 != 2 || (*(&mut a1[1] as *mut u8) == 0xff)) {
// label_102a3264c:
            v67 = *((v68 + 0x18) as *mut i64);
            v87 = *((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64);
            v83 = *((*((v68 + 0x20) as *mut i64) + 0x30) as *mut *mut *const ());
            if (*v83)(v67 + (v87 - 1 & 0xfffffffffffffff0) + 0x10,a3) & 1 != 0 {
              (**((*((v68 + 0x20) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v26,*((v68 + 0x18) as *mut i64) + (*((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
              (**((*((v68 + 0x20) as *mut i64) + 0x60) as *mut *mut *const ()))(&mut v27,*((v68 + 0x18) as *mut i64) + (*((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a3);
              if v27 != 0 {
                v68 = v123;
                v75 = v47;
                v84 = v120;
                if v27 != 2 { // branch-flip
                  v100 = 1;
                  __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENtNtNtB1X_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v47);
// label_102a3349c:
                  v85 = v26;
                  if v47 != core::ptr::null_mut__ {
                    v68 = *v47;
                    *v47 = v68 + -1;
                    LORelease();
                    if v68 == 1 {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut v47);
                      v85 = v26;
                    }
                  }
                }
                else {
                  if v120 == v49 {
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArceEE8grow_oneCs43gzWtAWN6D_13language_core(&mut v49);
                  }
                  v119[v84 * 2] = v75 as u64;
                  (&mut v119[v84 * 2])[1] = v68;
                  v120 = v84 + 1;
                  v85 = v26;
                  if v27 == 1 {
                    __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENtNtNtB1X_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v47);
                    /* kuna: unstructured goto to label_102a3349c */ panic!("kuna: unstructured goto to label_102a3349c");
                  }
                }
                if 0x19 <= v85 {
                  v68 = *v48;
                  *v48 = v68 + -1;
                  LORelease();
                  if v68 == 1 {
                    DataMemoryBarrier(2,1);
                    v80 = &mut v26;
                    /* kuna: unstructured goto to label_102a334cc */ panic!("kuna: unstructured goto to label_102a334cc");
                  }
                }
                v68 = v97;
                if v97 == v96 {
                  break;
                }
                /* kuna: unstructured goto to label_102a325c4 */ panic!("kuna: unstructured goto to label_102a325c4");
              }
              v46 = v47;
              (**((*((v68 + 0x20) as *mut i64) + 0x20) as *mut *mut *const ()))(&mut v22,*((v68 + 0x18) as *mut i64) + (*((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
              v44 = CONCAT71(v146._0_7_,v22);
              v45 = CONCAT17(v148,CONCAT61(v147,v25)) as *mut i64;
              v124 = CONCAT17(v151,CONCAT61(v150,v149));
              if v46[4] != 0 {
                v67 = v46[3];
                v87 = v67 + v46[4] * 0x158;
                loop {
                  if v26 != 0x19 { // branch-flip
                    v146._0_7_ = v121 as [u8; 7];
                    v22 = v26;
                    v148 = ((v48 as u64) >> 0x38) as u8;
                    v147 = ((v48 as u64) >> 8) as [u8; 6];
                    v25 = SUB81(v48,0);
                    v151 = (v122 >> 0x38) as u8;
                    v150 = (v122 >> 8) as [u8; 6];
                    v149 = v122 as u8;
                  }
                  else {
                    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v22,&mut v26);
                  }
                  v80 = (v67 + 0x138) as *mut u8;
                  v8._1_7_ = v146._0_7_;
                  v8[0] = v22;
                  v8[8] = v25;
                  v8._9_6_ = v147;
                  v8[0xf] = v148;
                  v162 = CONCAT17(v151,CONCAT61(v150,v149)) as *mut *mut u8;
                  if *v80 != 0x19 { // branch-flip
                    v76 = *((v67 + 0x140) as *mut u64);
                    v146._0_7_ = SUB87((*(v80 as *mut u64) as u64) >> 8,0);
                    v22 = *(v80 as *mut u64) as u8;
                    v148 = ((v76 as u64) >> 0x38) as u8;
                    v147 = ((v76 as u64) >> 8) as [u8; 6];
                    v25 = v76 as u8;
                    v76 = *((v67 + 0x148) as *mut u64);
                    v151 = ((v76 as u64) >> 0x38) as u8;
                    v150 = ((v76 as u64) >> 8) as [u8; 6];
                    v149 = v76 as u8;
                  }
                  else {
                    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v22,v67 + 0x138);
                  }
                  v9._1_7_ = v146._0_7_;
                  v9[0] = v22;
                  v9[8] = v25;
                  v9._9_6_ = v147;
                  v9[0xf] = v148;
                  v50 = SUB168(v9._0_16_,8);
                  v139 = v146._0_7_;
                  v29 = v22;
                  v140 = (CONCAT17(v151,CONCAT61(v150,v149)) >> 8) as [u8; 7];
                  v40 = v149;
                  __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey3new(&mut v28,v8,&mut v29);
                  if v51 != core::ptr::null_mut__ { // branch-flip
                    if (v51 != v28 || (v115 != v125)) {
                      if v115 != v125 {
                        /* kuna: unstructured goto to label_102a3284c */ panic!("kuna: unstructured goto to label_102a3284c");
                      }
                      v75 = &mut v51[2];
                      v82 = &mut v28[2];
                      if memcmp(v75,v82,v115) == 0 {
                        /* kuna: unstructured goto to label_102a327cc */ panic!("kuna: unstructured goto to label_102a327cc");
                      }
                      v65 = 0;
                    }
                    else {
// label_102a327cc:
                      v65 = v116 == v126 && v52 == v43;
                      if (v52 != v43 && (v116 == v126)) {
                        v75 = &mut v52[2];
                        v82 = &mut v43[2];
                        v65 = memcmp(v75,v82,v116) == 0;
                        v77 = *((v66 + 0x58) as *mut i64);
                        v75 = v48;
                        v84 = v122;
                        /* kuna: unstructured goto to label_102a32858 */ panic!("kuna: unstructured goto to label_102a32858");
                      }
                    }
                    v77 = *((v66 + 0x58) as *mut i64);
                    v75 = v48;
                    v84 = v122;
                  }
                  else {
// label_102a3284c:
                    v65 = 0;
                    v77 = *((v66 + 0x58) as *mut i64);
                    v75 = v48;
                    v84 = v122;
                  }
// label_102a32858:
                  v48 = v75;
                  v122 = v84;
                  if v77 != 0 {
                    v77 *= 0x30;
                    v92 = v26 as u64;
                    v93 = v92 - 0x17;
                    if v26 <= 0x17 {
                      v93 = 0;
                    }
                    v85 = *((v67 + 0x138) as *mut u8);
                    v78 = v85 as u64 - 0x17;
                    if v85 <= 0x17 {
                      v78 = 0;
                    }
                    v3 = *((v67 + 0x140) as *mut *mut ());
                    v90 = *((v67 + 0x148) as *mut u64);
                    v79 = (*((v66 + 0x50) as *mut i64) + 0x20) as *mut u64;
                    loop {
                      v82 = (&mut v26 as u64 | 1) as *mut i64;
                      v91 = v92;
                      if v93 != 0 {
                        v82 = v75;
                        if v93 != 1 {
                          v82 = &mut v75[2];
                        }
                        v91 = v84;
                      }
                      if (v79[-2] == v91 && (v70 = v79[-3] as *mut (), memcmp(v70,v82,v91) == 0)) {
                        v70 = (v67 + 0x139) as *mut ();
                        v91 = v85 as u64;
                        if v78 != 0 {
                          v70 = (v3 as i64 + 0x10) as *mut ();
                          if v78 != 2 {
                            v70 = v3;
                          }
                          v91 = v90;
                        }
                        if (v79[1] == v91 && (v71 = *v79 as *mut (), memcmp(v71,v70,v91) == 0)) {
                          if v65 == 0 {
                            v77 = *v28;
                            *v28 = v77 + -1;
                            LORelease();
                            if v77 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v28);
                            }
                            v77 = *v43;
                            *v43 = v77 + -1;
                            LORelease();
                            if v77 == 1 {
                              DataMemoryBarrier(2,1);
                              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v43);
                            }
                            /* kuna: unstructured goto to label_102a32730 */ panic!("kuna: unstructured goto to label_102a32730");
                          }
                          break;
                        }
                      }
                      v79 = &mut v79[6];
                      v77 -= 0x30;
                      if !(v77 != 0) {
                        break;
                      }
                    }
                  }
                  if v46[0x26] != 0 {
                    v84 = *v80 as u64;
                    v77 = v84 - 0x17;
                    if *v80 <= 0x17 {
                      v77 = 0;
                    }
                    if v77 != 0 { // branch-flip
                      if v77 != 1 { // branch-flip
                        v84 = *((v67 + 0x148) as *mut u64);
                        v89 = (*((v67 + 0x140) as *mut i64) + 0x10) as *mut u64;
                      }
                      else {
                        v89 = *((v67 + 0x140) as *mut *mut u64);
                        v84 = *((v67 + 0x148) as *mut u64);
                      }
                    }
                    else {
                      v89 = (v67 + 0x139) as *mut u64;
                    }
                    if 8 <= v84 { // branch-flip
                      v90 = 0;
                      v88 = v89;
                      loop {
                        v89 = &mut v88[1];
                        v90 = (*v88 ^ (v90 >> 0x3b | v90 << 5)) * 0x517cc1b727220a95;
                        v84 -= 8;
                        v88 = v89;
                        if !(7 < v84) {
                          break;
                        }
                      }
                    }
                    else {
                      v90 = 0;
                    }
                    v88 = v89;
                    if 4 <= v84 {
                      v88 = (v89 as i64 + 4) as *mut u64;
                      v90 = (*(v89 as *mut u32) as u64 ^ (v90 >> 0x3b | v90 << 5)) * 0x517cc1b727220a95;
                      v84 -= 4;
                    }
                    while v84 != 0 {
                      v89 = (v88 as i64 + 1) as *mut u64;
                      v90 = (*(v88 as *mut u8) as u64 ^ (v90 >> 0x3b | v90 << 5)) * 0x517cc1b727220a95;
                      v84 -= 1;
                      v88 = v89;
                    }
                    v77 = 0;
                    v84 = ((v90 >> 0x3b | v90 << 5) ^ 0xff) * 0x517cc1b727220a95;
                    v93 = v46[0x23];
                    v90 = v46[0x24];
                    v85 = (v84 >> 0x39) as u8;
                    v92 = v84 & v90;
                    v76 = *((v93 + v92) as *mut u64);
                    v84 = CONCAT17(-(((v76 as u64) >> 0x38) as u8 == v85),CONCAT16(-(((v76 as u64) >> 0x30) as u8 == v85),CONCAT15(-(((v76 as u64) >> 0x28) as u8 == v85),CONCAT14(-(((v76 as u64) >> 0x20) as u8 == v85),CONCAT13(-(((v76 as u64) >> 0x18) as u8 == v85),CONCAT12(-(((v76 as u64) >> 0x10) as u8 == v85),CONCAT11(-(((v76 as u64) >> 8) as u8 == v85),-(v76 as u8 == v85)))))))) & 0x8080808080808080;
                    loop {
                      if v84 == 0 {
                        if NEON_umaxv(CONCAT17(-(((v76 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v76 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v76 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v76 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v76 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v76 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v76 as u64) >> 8) as u8 == 0xff),-(v76 as u8 == 0xff)))))))),1) & 1 == 0 {
                          v77 += 8;
                          v92 = v92 + v77 & v90;
                          v76 = *((v93 + v92) as *mut u64);
                          v84 = CONCAT17(-(((v76 as u64) >> 0x38) as u8 == v85),CONCAT16(-(((v76 as u64) >> 0x30) as u8 == v85),CONCAT15(-(((v76 as u64) >> 0x28) as u8 == v85),CONCAT14(-(((v76 as u64) >> 0x20) as u8 == v85),CONCAT13(-(((v76 as u64) >> 0x18) as u8 == v85),CONCAT12(-(((v76 as u64) >> 0x10) as u8 == v85),CONCAT11(-(((v76 as u64) >> 8) as u8 == v85),-(v76 as u8 == v85)))))))) & 0x8080808080808080;
                          continue;
                        }
                        v94 = 0;
                        v77 = *a1;
                        /* kuna: unstructured goto to label_102a32ac8 */ panic!("kuna: unstructured goto to label_102a32ac8");
                      }
                      v91 = (v84 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v84 >> 7 & 0xff00ff00ff00ff) << 8;
                      v91 = (v91 & 0xffff0000ffff0000) >> 0x10 | (v91 & 0xffff0000ffff) << 0x10;
                      if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v67 + 0x138,v93 + (v92 + ((LZCOUNT(v91 >> 0x20 | v91 << 0x20) as u64) >> 3) & v90) * -0x18 + -0x18) & 1 != 0 {
                        v94 = 1;
                        v77 = *a1;
                        /* kuna: unstructured goto to label_102a32ac8 */ panic!("kuna: unstructured goto to label_102a32ac8");
                      }
                      v84 = v84 - 1 & v84;
                    }
                  }
                  v94 = 0;
                  v77 = *a1;
// label_102a32ac8:
                  if v77 != 2 { // branch-flip
                    __RNvMs8_NtCsd3o7nXBhynO_6thread16request_messagesNtB7_6Thread34compatible_request_start_for_model(&mut v29,a1,v67);
                    if CONCAT71(v139,v29) != 0 { // branch-flip
                      __RNvXsh_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc4sync3ArceEE4from(&mut v30,CONCAT71(v139,v29),v50);
                      v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v1,v2);
                      if (SUB168(v9._0_16_,0) == 0 || ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT17(v148,CONCAT61(v147,v25)) != -0x4bf75b26fbd50ca1 || CONCAT71(v146._0_7_,v22) != 0x7e7e69e1564a67fc)) {
                        /* kuna: unstructured goto to label_102a33e68 */ panic!("kuna: unstructured goto to label_102a33e68");
                      }
                      v75 = __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry8provider(SUB168(v9._0_16_,0),&mut v30) as *mut i64;
                      if v75 != core::ptr::null_mut__ { // branch-flip
                        (**((v75[1] + 0x20) as *mut *mut *const ()))(&mut v22,*v75 + (*((v75[1] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
                        v10._1_7_ = v146._0_7_;
                        v10[0] = v22;
                        v10[8] = v25;
                        v10._9_6_ = v147;
                        v10[0xf] = v148;
                        v164 = CONCAT17(v151,CONCAT61(v150,v149));
                      }
                      else {
                        __RNvNtCs275vtTs9oZI_19language_model_core8provider20provider_name_for_id(v10,&mut v30);
                      }
                      v35 = _all_content_in_the_threadcontent_from_the_last_compatible_context_summarycmdctrlSubthreadPickertab_;
                      if v16._0_8_ != 0 {
                        v35 = _content_from_the_last_compatible_context_summarycmdctrlSubthreadPickertab_;
                      }
                      v161 = 0x19;
                      if v16._0_8_ != 0 {
                        v161 = 0x30;
                      }
                      v36 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      v34._0_8_ = v10 as [u8; 8];
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10939c7f5,v34);
                      v83 = v41;
                      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v32,v41,v162);
                      if v8._0_8_ != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v8._0_8_,1);
                      }
                      __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel22upstream_provider_name(v34,v67);
                      v41 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      v8._0_8_ = v34 as [u8; 8];
                      v162 = &mut v35;
                      v163 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x10939c822,v8);
                      if 0x19 <= v34[0] {
                        v77 = *(v36 as *mut i64);
                        *(v36 as *mut i64) = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v36);
                        }
                      }
                      v76 = v6._0_8_;
                      v15 = v6._8_8_;
                      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v37,v6._8_8_,v166);
                      if v76 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v76,1);
                      }
                      v146._0_7_ = SUB167(v32._0_16_,1);
                      v22 = SUB161(v32._0_16_,0);
                      v85 = v22;
                      v148 = SUB161(v32._0_16_,0xf);
                      v147 = SUB166(v32._0_16_,9);
                      v25 = SUB161(v32._0_16_,8);
                      v151 = ((v165 as u64) >> 0x38) as u8;
                      v150 = ((v165 as u64) >> 8) as [u8; 6];
                      v149 = SUB81(v165,0);
                      v127 = *v86;
                      v128 = v86[1];
                      v130 = SUB167(*(&mut v86[2] as *mut [u8; 16]),8);
                      v129 = SUB168(*(&mut v86[2] as *mut [u8; 16]),0);
                      v9._0_16_ = *((v86 as i64 + 0x1f) as *mut [u8; 16]);
                      v133 = SUB168(v9._0_16_,8);
                      v132 = SUB167(v9._0_16_,1);
                      v131 = SUB161(v9._0_16_,0);
                      if 0x19 <= v10[0] {
                        v77 = *v38;
                        *v38 = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v38);
                        }
                      }
                      if 0x19 <= (v30 as u8) {
                        v77 = *(v39[0] as *mut i64);
                        *(v39[0] as *mut i64) = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v39);
                        }
                      }
                      v75 = CONCAT71(v140,v40) as *mut i64;
                      if v75 != core::ptr::null_mut__ {
                        v77 = *v75;
                        *v75 = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v40);
                        }
                      }
                    }
                    else {
                      if CONCAT71(v140,v40) == 0 {
                        /* kuna: unstructured goto to label_102a32c88 */ panic!("kuna: unstructured goto to label_102a32c88");
                      }
                      __RNvXsh_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc4sync3ArceEE4from(v10,CONCAT71(v140,v40),v141);
                      v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v1,v2);
                      if SUB168(v9._0_16_,0) == 0 {
                        /* kuna: unstructured goto to label_102a33e68 */ panic!("kuna: unstructured goto to label_102a33e68");
                      }
                      (**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(v8);
                      if v41 != 0xb408a4d9042af35f as *mut *const () || v8._0_8_ != 0x7e7e69e1564a67fc {
                        /* kuna: unstructured goto to label_102a33e68 */ panic!("kuna: unstructured goto to label_102a33e68");
                      }
                      v75 = __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry8provider(SUB168(v9._0_16_,0),v10) as *mut i64;
                      if v75 != core::ptr::null_mut__ { // branch-flip
                        (**((v75[1] + 0x20) as *mut *mut *const ()))(v8,*v75 + (*((v75[1] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
                        v32._0_16_ = v8._0_16_;
                        v165 = v162;
                      }
                      else {
                        __RNvNtCs275vtTs9oZI_19language_model_core8provider20provider_name_for_id(v32,v10);
                      }
                      v36 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      v34._0_8_ = v32 as [u8; 8];
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10939c70c,v34);
                      v83 = v41;
                      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v6,v41,v162);
                      if v8._0_8_ != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v8._0_8_,1);
                      }
                      __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel22upstream_provider_name(v8,v67);
                      v30 = v8;
                      v39[0] = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v34,0x10939c73a,&mut v30);
                      if 0x19 <= v8[0] {
                        v77 = *(v41 as *mut i64);
                        *(v41 as *mut i64) = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v41);
                        }
                      }
                      v19 = v34._0_8_;
                      v83 = v36;
                      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v37,v36,v167);
                      if v19 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v19,1);
                      }
                      v148 = SUB161(v6._0_16_,0xf);
                      v147 = SUB166(v6._0_16_,9);
                      v25 = SUB161(v6._0_16_,8);
                      v146._0_7_ = SUB167(v6._0_16_,1);
                      v22 = SUB161(v6._0_16_,0);
                      v151 = ((v166 as u64) >> 0x38) as u8;
                      v150 = ((v166 as u64) >> 8) as [u8; 6];
                      v149 = v166 as u8;
                      if 0x19 <= v32[0] {
                        v77 = *v42;
                        *v42 = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v42);
                        }
                      }
                      if 0x19 <= v10[0] {
                        v77 = *v38;
                        *v38 = v77 + -1;
                        LORelease();
                        if v77 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v38);
                        }
                      }
                      v127 = *v86;
                      v128 = v86[1];
                      v129 = v86[2];
                      v130 = v86[3] as [u8; 7];
                      v133 = *((v86 as i64 + 0x27) as *mut u64);
                      v132 = ((*((v86 as i64 + 0x1f) as *mut u64) as u64) >> 8) as [u8; 7];
                      v131 = *((v86 as i64 + 0x1f) as *mut u64) as u8;
                      v85 = v22;
                    }
                  }
                  else {
// label_102a32c88:
                    v85 = 0xff;
                  }
                  v69 = (**((*((v68 + 0x20) as *mut i64) + 0x48) as *mut *mut *const ()))(*((v68 + 0x18) as *mut i64) + (*((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v67 + 0x138,a3);
                  v102 = v69;
                  (**((*((v68 + 0x20) as *mut i64) + 0x50) as *mut *mut *const ()))(&mut v31,*((v68 + 0x18) as *mut i64) + (*((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v67 + 0x138,a3);
                  v17 = v26;
                  v84 = v26 as u64;
                  if *((v66 + 0x40) as *mut i64) != 0 { // branch-flip
                    v90 = v122;
                    v75 = v48;
                    v92 = 0;
                    v93 = *((v66 + 0x40) as *mut i64) * 0x30;
                    v77 = v84 - 0x17;
                    if v26 <= 0x17 {
                      v77 = 0;
                    }
                    v82 = &mut v48[2];
                    v4 = *((v67 + 0x138) as *mut u8);
                    v78 = v4 as u64 - 0x17;
                    if v4 <= 0x17 {
                      v78 = 0;
                    }
                    v3 = *((v67 + 0x140) as *mut *mut ());
                    v91 = *((v67 + 0x148) as *mut u64);
                    v79 = (*((v66 + 0x38) as *mut i64) + 0x20) as *mut u64;
                    loop {
                      v73 = (&mut v26 as u64 | 1) as *mut i64;
                      v74 = v84;
                      if v77 != 0 {
                        v73 = v75;
                        if v77 != 1 {
                          v73 = v82;
                        }
                        v74 = v90;
                      }
                      if (v79[-2] == v74 && (v70 = v79[-3] as *mut (), memcmp(v70,v73,v74) == 0)) {
                        v70 = (v67 + 0x139) as *mut ();
                        v74 = v4 as u64;
                        if v78 != 0 {
                          v70 = (v3 as i64 + 0x10) as *mut ();
                          if v78 != 2 {
                            v70 = v3;
                          }
                          v74 = v91;
                        }
                        if (v79[1] == v74 && (v71 = *v79 as *mut (), memcmp(v71,v70,v74) == 0)) {
                          v76 = 1;
                          break;
                        }
                      }
                      v92 += 1;
                      v79 = &mut v79[6];
                      v93 -= 0x30;
                      v76 = 0;
                      if !(v93 != 0) {
                        break;
                      }
                    }
                    v148 = (v125 >> 0x38) as u8;
                    v147 = (v125 >> 8) as [u8; 6];
                    v25 = v125 as u8;
                    v146._0_7_ = SUB87((v28 as u64) >> 8,0);
                    v22 = v28 as u8;
                    v152 = (v126 >> 8) as [u8; 7];
                    v37 = v126 as u8;
                    v151 = ((v43 as u64) >> 0x38) as u8;
                    v150 = ((v43 as u64) >> 8) as [u8; 6];
                    v149 = SUB81(v43,0);
                  }
                  else {
                    v76 = 0;
                    v148 = (v125 >> 0x38) as u8;
                    v147 = (v125 >> 8) as [u8; 6];
                    v25 = v125 as u8;
                    v146._0_7_ = SUB87((v28 as u64) >> 8,0);
                    v22 = v28 as u8;
                    v152 = (v126 >> 8) as [u8; 7];
                    v37 = v126 as u8;
                    v151 = ((v43 as u64) >> 0x38) as u8;
                    v150 = ((v43 as u64) >> 8) as [u8; 6];
                    v149 = SUB81(v43,0);
                  }
                  if v17 != 0x19 { // branch-flip
                    v140 = (v122 >> 8) as [u8; 7];
                    v40 = v122 as u8;
                    v102 = v69;
                    v29 = v26;
                    v139 = v121;
                    v50 = v48;
                  }
                  else {
                    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v29,&mut v26);
                  }
                  v8._1_7_ = v139;
                  v8[0] = v29;
                  v41 = v50 as *mut *const ();
                  v162 = CONCAT71(v140,v40) as *mut *mut u8;
                  if v44 as u8 != 0x19 { // branch-flip
                    v139 = ((v44 as u64) >> 8) as [u8; 7];
                    v50 = v45;
                    v140 = ((v124 as u64) >> 8) as [u8; 7];
                    v40 = v124 as u8;
                    v29 = v44 as u8;
                  }
                  else {
                    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v29,&mut v44);
                  }
                  v6._1_7_ = v139;
                  v6[0] = v29;
                  v6._8_8_ = v50 as u64;
                  v166 = CONCAT71(v140,v40);
                  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel4name(v32,v67);
                  v77 = v118;
                  v5 = *((v67 + 0x128) as *mut u8);
                  v50 = CONCAT17(v148,CONCAT61(v147,v25)) as *mut i64;
                  v15 = CONCAT17(v151,CONCAT61(v150,v149));
                  v14[8] = v37;
                  v14._0_8_ = v15;
                  v14._9_7_ = v152;
                  v139 = v146._0_7_;
                  v29 = v22;
                  v141 = SUB168(v14._0_16_,8);
                  v140 = ((v15 as u64) >> 8) as [u8; 7];
                  v40 = v149;
                  v34._0_16_ = v8._0_16_;
                  v167 = v162;
                  if v118 == v33 {
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8IpwkmZUuEM_11thread_view12model_picker14ModelCandidateE8grow_oneBQ_(&mut v33);
                  }
                  v79 = (v117 + v77 * 0xe0) as *mut u64;
                  *v79 = v76;
                  v79[1] = v92;
                  v79[2] = v34._0_8_;
                  v79[3] = v36 as u64;
                  v79[4] = v167 as u64;
                  v79[5] = v6._0_8_;
                  v79[6] = v6._8_8_;
                  v79[7] = v166;
                  v79[8] = v32._0_8_;
                  v79[9] = v42 as u64;
                  v79[10] = v165 as u64;
                  v79[0xb] = v31;
                  v79[0xc] = v134;
                  v79[0xf] = v137;
                  v79[0x10] = v138;
                  v79[0xd] = v135;
                  v79[0xe] = v136;
                  *(&mut v79[0x11] as *mut u8) = v85;
                  *((v79 as i64 + 0x89) as *mut u64) = v127;
                  *((v79 as i64 + 0x91) as *mut u64) = v128;
                  v79[0x15] = CONCAT71(v132,v131);
                  v79[0x16] = v133;
                  *((v79 as i64 + 0x99) as *mut u64) = v129;
                  *((v79 as i64 + 0xa1) as *mut u64) = CONCAT17(v131,v130);
                  v79[0x17] = CONCAT71(v139,v29);
                  v79[0x18] = v50 as u64;
                  v79[0x19] = CONCAT71(v140,v40);
                  v79[0x1a] = v141;
                  *(&mut v79[0x1b] as *mut u32) = v102;
                  *((v79 as i64 + 0xdc) as *mut u8) = v5;
                  *((v79 as i64 + 0xdd) as *mut bool) = v65;
                  *((v79 as i64 + 0xde) as *mut u8) = v94;
                  v118 = v77 + 1;
// label_102a32730:
                  v67 += 0x158;
                  if !(v67 != v87) {
                    break;
                  }
                }
              }
              if 0x19 <= (v44 as u8) {
                v68 = *v45;
                *v45 = v68 + -1;
                LORelease();
                if v68 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v45);
                }
              }
              v68 = *v46;
              *v46 = v68 + -1;
              LORelease();
              if v68 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v46);
              }
              if (v27 == 1 && (__RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuINtNtCshxvaOLs88l5_5alloc4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENtNtNtB1X_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v47), v47 != core::ptr::null_mut__)) {
                v68 = *v47;
                *v47 = v68 + -1;
                LORelease();
                if v68 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut v47);
                }
              }
              if 0x19 <= v26 {
                v68 = *v48;
                *v48 = v68 + -1;
                LORelease();
                if v68 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v48);
                }
              }
            }
          }
          else {
            (**((*((v68 + 0x20) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v22,*((v68 + 0x18) as *mut i64) + (*((*((v68 + 0x20) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
            if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v22,&mut a1[1]) != 0 {
              if 0x19 <= v22 {
                v75 = CONCAT17(v148,CONCAT61(v147,v25)) as *mut i64;
                v67 = *v75;
                *v75 = v67 + -1;
                LORelease();
                if v67 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v25);
                }
              }
              /* kuna: unstructured goto to label_102a3264c */ panic!("kuna: unstructured goto to label_102a3264c");
            }
            if v22 <= 0x18 {
              /* kuna: unstructured goto to label_102a325c0 */ panic!("kuna: unstructured goto to label_102a325c0");
            }
            v75 = CONCAT17(v148,CONCAT61(v147,v25)) as *mut i64;
            v68 = *v75;
            *v75 = v68 + -1;
            LORelease();
            if v68 != 1 {
              /* kuna: unstructured goto to label_102a325c0 */ panic!("kuna: unstructured goto to label_102a325c0");
            }
            DataMemoryBarrier(2,1);
            v80 = &mut v22;
// label_102a334cc:
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v80[8]);
          }
// label_102a325c0:
          v68 = v97;
          if !(v97 != v96) {
            break;
          }
        }
      }
      else {
        v100 = 0;
      }
      v148 = ((v117 as u64) >> 0x38) as u8;
      v147 = ((v117 as u64) >> 8) as [u8; 6];
      v25 = v117 as u8;
      v146._0_7_ = SUB87((v33 as u64) >> 8,0);
      v22 = v33 as u8;
      v151 = ((v118 as u64) >> 0x38) as u8;
      v150 = ((v118 as u64) >> 8) as [u8; 6];
      v149 = v118 as u8;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v72 != core::ptr::null_mut__ {
        v95._8_8_ = 1;
        v95._0_8_ = 1;
        v11._1_7_ = v146._0_7_;
        v11[0] = v22;
        v11[8] = v25;
        v11._9_6_ = v147;
        v11[0xf] = v148;
        *v72 = v95._0_16_;
        v72[1] = v11._0_16_;
        *(v72[2] as *mut u64) = CONCAT17(v151,CONCAT61(v150,v149));
        v66 = **((a0 + 0x14c8) as *mut *mut i64);
        **((a0 + 0x14c8) as *mut *mut i64) = v66 + -1;
        LORelease();
        if v66 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtB7_3vec3VecNtNtCs8IpwkmZUuEM_11thread_view12model_picker14ModelCandidateEE9drop_slowB10_(a0 + 0x14c8);
        }
        v84 = v120;
        v86 = v119;
        *((a0 + 0x14c8) as *mut *mut [u8; 16]) = v72;
        *((a0 + 0x1530) as *mut u8) = v100;
        if v120 != 0 { // branch-flip
          v66 = v120 * 0x10;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v66,8) as *mut u64;
          if v79 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v66); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if (4 <= v84 && ((&mut v86[v84 * 2] <= v79 || (&mut v79[v84 * 2] <= v86)))) {
            v90 = v84 & 0x7fffffffffffffc;
            v75 = &mut v86[4];
            v82 = &mut v79[4];
            v91 = v84 & 0x7fffffffffffffc;
            loop {
              v96 = v75[-3];
              v68 = v75[-2];
              v97 = v75[-1];
              v67 = *v75;
              v77 = v75[1];
              v87 = v75[2];
              v93 = v75[3];
              v82[-4] = v75[-4] + 0x10;
              v82[-3] = v96;
              v82[-2] = v68 + 0x10;
              v82[-1] = v97;
              *v82 = v67 + 0x10;
              v82[1] = v77;
              v82[2] = v87 + 0x10;
              v82[3] = v93;
              v75 = &mut v75[8];
              v82 = &mut v82[8];
              v91 -= 4;
              if !(v91 != 0) {
                break;
              }
            }
            if v84 != v90 {
              /* kuna: unstructured goto to label_102a33614 */ panic!("kuna: unstructured goto to label_102a33614");
            }
          }
          else {
            v90 = 0;
// label_102a33614:
            v68 = v84 - v90;
            v90 = v90 << 4 | 8;
            v81 = (v79 as i64 + v90) as *mut u64;
            v86 = (v86 as i64 + v90) as *mut u64;
            loop {
              v76 = *v86;
              v81[-1] = v86[-1] + 0x10;
              *v81 = v76;
              v81 = &mut v81[2];
              v86 = &mut v86[2];
              v68 -= 1;
              if !(v68 != 0) {
                break;
              }
            }
          }
          __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECs8IpwkmZUuEM_11thread_view(&mut v22,v79,v84,0x107e53e2c,1);
          v76 = CONCAT17(v148,CONCAT61(v147,v25));
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v29,v76,CONCAT17(v151,CONCAT61(v150,v149)));
          if CONCAT71(v146._0_7_,v22) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,CONCAT71(v146._0_7_,v22),1);
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v66,8);
          v147 = ((v50 as u64) >> 0x10) as [u8; 6];
          v25 = ((v50 as u64) >> 8) as u8;
          v146[6] = v50 as u8;
          v146._0_6_ = ((v139 as [u8; 7]) >> 8) as [u8; 6];
          v22 = v139 as u8;
          v150 = ((v140 as [u8; 7]) >> 8) as [u8; 6];
          v149 = v140 as u8;
          v85 = *((a0 + 0x1458) as *mut u8);
          v17 = v29;
          v148 = v40;
        }
        else {
          v85 = *((a0 + 0x1458) as *mut u8);
          v17 = 0xff;
        }
        if (v85 != 0xff && (0x19 <= v85)) {
          v66 = **((a0 + 0x1460) as *mut *mut i64);
          **((a0 + 0x1460) as *mut *mut i64) = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1460);
          }
        }
        *((a0 + 0x1458) as *mut u8) = v17;
        v12._1_7_ = v146._0_7_;
        v12[0] = v22;
        v12[8] = v25;
        v12._9_6_ = v147;
        v12[0xf] = v148;
        *((a0 + 0x1459) as *mut [u8; 16]) = v12._0_16_;
        *((a0 + 0x1468) as *mut u64) = CONCAT62(v150,CONCAT11(v149,v148));
        if v24[0] != 0xffffffffffffffff { // branch-flip
          v65 = 1;
          v75 = core::ptr::null_mut__;
          if (v24[0] == 3 && (*a1 != 2)) {
            v65 = 0;
            v148 = ((v64 as u64) >> 0x38) as u8;
            v147 = ((v64 as u64) >> 8) as [u8; 6];
            v25 = SUB81(v64,0);
            v146._0_7_ = SUB87(v103 >> 8,0);
            v22 = v103 as u8;
            v151 = (v104 >> 0x38) as u8;
            v150 = (v104 >> 8) as [u8; 6];
            v149 = v104 as u8;
            v75 = v23;
          }
          v82 = *((a0 + 0x14f0) as *mut *mut i64);
        }
        else {
          v75 = core::ptr::null_mut__;
          v65 = 1;
          v82 = *((a0 + 0x14f0) as *mut *mut i64);
        }
        if v82 != core::ptr::null_mut__ {
          v66 = *v82;
          *v82 = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x14f0);
          }
          v66 = **((a0 + 0x1500) as *mut *mut i64);
          **((a0 + 0x1500) as *mut *mut i64) = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1500);
          }
        }
        *((a0 + 0x14f0) as *mut *mut i64) = v75;
        v13._1_7_ = v146._0_7_;
        v13[0] = v22;
        v13[8] = v25;
        v13._9_6_ = v147;
        v13[0xf] = v148;
        *((a0 + 0x14f8) as *mut [u8; 16]) = v13._0_16_;
        *((a0 + 0x1508) as *mut u64) = CONCAT17(v151,CONCAT61(v150,v149));
        v85 = 0xff;
        if ((v101 != core::ptr::null_mut__ && (*a1 != 2)) && (__RNvMs1_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21ResolvedLanguageModel15is_substitution(v101) != 0)) {
          __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(&mut v29,v98);
          __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(&mut v22,v99);
          v84 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v29,&mut v22);
          if 0x19 <= v22 {
            v75 = CONCAT17(v148,CONCAT61(v147,v25)) as *mut i64;
            v66 = *v75;
            *v75 = v66 + -1;
            LORelease();
            if v66 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v25);
            }
          }
          if 0x19 <= v29 {
            v66 = *v50;
            *v50 = v66 + -1;
            LORelease();
            if v66 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v50);
            }
          }
          if v84 & 1 != 0 { // branch-flip
            v85 = 0xff;
          }
          else {
            v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v1,v2);
            v66 = SUB168(v9._0_16_,0);
            if (v66 == 0 || ((**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22), CONCAT17(v148,CONCAT61(v147,v25)) != -0x4bf75b26fbd50ca1 || CONCAT71(v146._0_7_,v22) != 0x7e7e69e1564a67fc)) {
              /* kuna: unstructured goto to label_102a33e68 */ panic!("kuna: unstructured goto to label_102a33e68");
            }
            __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel4name(&mut v22,v101);
            __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13provider_name(&mut v37,v66,v98);
            __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13provider_name(&mut v29,v66,v99);
            v144 = v40;
            v18 = v139;
            v85 = v29;
            v160 = v140;
            v159 = v40;
            v156 = v139;
            v155 = v29;
            v158 = ((v50 as u64) >> 8) as [u8; 7];
            v157 = SUB81(v50,0);
            v141 = CONCAT17(v153,v152);
            v145 = v140;
            v50 = CONCAT17(v149,CONCAT16(v148,v147)) as *mut i64;
            v139 = (CONCAT17(v25,v146._0_7_) >> 8) as [u8; 7];
            v29 = SUB71(v146._0_7_,0);
            v140 = (CONCAT17(v37,CONCAT16(v151,v150)) >> 8) as [u8; 7];
            v40 = v150 as u8;
            v16[0xf] = v85;
            v16._0_15_ = v154._0_15_;
            v142 = CONCAT17(v157,v18);
            v143 = v158;
            v85 = v22;
          }
        }
        if *((a0 + 0x1470) as *mut u8) != 0xff {
          if 0x19 <= *((a0 + 0x1470) as *mut u8) {
            v66 = **((a0 + 0x1478) as *mut *mut i64);
            **((a0 + 0x1478) as *mut *mut i64) = v66 + -1;
            LORelease();
            if v66 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1478);
            }
          }
          if 0x19 <= *((a0 + 0x1488) as *mut u8) {
            v66 = **((a0 + 0x1490) as *mut *mut i64);
            **((a0 + 0x1490) as *mut *mut i64) = v66 + -1;
            LORelease();
            if v66 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1490);
            }
          }
          if 0x19 <= *((a0 + 0x14a0) as *mut u8) {
            v66 = **((a0 + 0x14a8) as *mut *mut i64);
            **((a0 + 0x14a8) as *mut *mut i64) = v66 + -1;
            LORelease();
            if v66 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x14a8);
            }
          }
        }
        *((a0 + 0x1470) as *mut u8) = v85;
        *((a0 + 0x14b0) as *mut u64) = CONCAT71(v145,v144);
        *((a0 + 0x1491) as *mut u64) = v16._0_8_;
        *((a0 + 0x1499) as *mut u64) = v16._8_8_;
        *((a0 + 0x14a1) as *mut u64) = v142;
        *((a0 + 0x14a9) as *mut u64) = CONCAT17(v144,v143);
        v7._1_7_ = v140;
        v7[0] = v40;
        v7._8_8_ = v141;
        *((a0 + 0x1471) as *mut u64) = CONCAT71(v139,v29);
        *((a0 + 0x1479) as *mut *mut i64) = v50;
        *((a0 + 0x1481) as *mut [u8; 16]) = v7._0_16_;
        if v120 != 0 {
          v86 = v119;
          v84 = v120;
          loop {
            v66 = *(*v86 as *mut i64);
            *(*v86 as *mut i64) = v66 + -1;
            LORelease();
            if v66 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v86);
            }
            v86 = &mut v86[2];
            v84 -= 1;
            if !(v84 != 0) {
              break;
            }
          }
        }
        if v49 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v119,v49 << 4,8);
        }
        if v51 != core::ptr::null_mut__ {
          v66 = *v51;
          *v51 = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v51);
          }
          v66 = *v52;
          *v52 = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v52);
          }
        }
        if 1 < v24[0] {
          /* kuna: unstructured goto to label_102a33df0 */ panic!("kuna: unstructured goto to label_102a33df0");
        }
        v66 = *v20[0];
        *v20[0] = v66 + -1;
        LORelease();
        if v66 != 1 { // branch-flip
          v66 = *v53[0];
          *v53[0] = v66 + -1;
          LORelease();
          if v66 != 1 {
            /* kuna: unstructured goto to label_102a33ba8 */ panic!("kuna: unstructured goto to label_102a33ba8");
          }
// label_102a33bf4:
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v53);
          v66 = *v21;
          *v21 = v66 + -1;
          LORelease();
          if v66 == 1 {
            /* kuna: unstructured goto to label_102a33bb8 */ panic!("kuna: unstructured goto to label_102a33bb8");
          }
// label_102a33c14:
          v66 = *v54;
          *v54 = v66 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v20);
          v66 = *v53[0];
          *v53[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            /* kuna: unstructured goto to label_102a33bf4 */ panic!("kuna: unstructured goto to label_102a33bf4");
          }
// label_102a33ba8:
          v66 = *v21;
          *v21 = v66 + -1;
          LORelease();
          if v66 != 1 {
            /* kuna: unstructured goto to label_102a33c14 */ panic!("kuna: unstructured goto to label_102a33c14");
          }
// label_102a33bb8:
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v21);
          v66 = *v54;
          *v54 = v66 + -1;
          LORelease();
        }
        if v66 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v54);
        }
        if 0x19 <= v105 {
          v66 = *v55[0];
          *v55[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v55);
          }
        }
        if 0x19 <= v106 {
          v66 = *v56[0];
          *v56[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v56);
          }
        }
        if 0x19 <= v107 {
          v66 = *v57[0];
          *v57[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v57);
          }
        }
        if 0x19 <= v108 {
          v66 = *v58[0];
          *v58[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v58);
          }
        }
        if (v110 != 0xff && (0x19 <= v110)) {
          v66 = *v59[0];
          *v59[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v59);
          }
        }
        if (v111 != 0xff && (0x19 <= v111)) {
          v66 = *v60[0];
          *v60[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v60);
          }
        }
        if 0x19 <= v109 {
          v66 = *v61[0];
          *v61[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v61);
          }
        }
        if (v112 != 0xff && (0x19 <= v112)) {
          v66 = *v62[0];
          *v62[0] = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v62);
          }
        }
        v66 = *v63[0];
        *v63[0] = v66 + -1;
        LORelease();
        if v66 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(v63);
        }
// label_102a33df0:
        if (v65 && (v23 != core::ptr::null_mut__)) {
          v66 = *v23;
          *v23 = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v23);
          }
          v66 = *v64;
          *v64 = v66 + -1;
          LORelease();
          if v66 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v64);
          }
        }
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
    }
  }
// label_102a33e68:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::model_picker::ModelPickerthread_view::share_popover::SharePopover_,0x33,s_109653900);
  (*(SoftwareBreakpoint(1,0x102a33e90) as *mut *const ()))();
  return;
}