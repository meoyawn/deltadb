// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c6a6f8
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13open_subagent
// Demangled: <delta_app::DeltaWindow>::open_subagent

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13open_subagent(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: u32, mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut i64) // return-dupe x9
{
  let mut v1: *mut i64; // x28
  let mut v2: u8; // w9
  let mut v3: u8; // stack - 0xa488 | stack - 0xa4f1
  let mut v4: [[u8; 16]; 64]; // q0 | stack - 0x3f2c | stack - 0x3f30 | stack - 0xa470 | w8 | x0
  let mut v5: [u8; 16]; // q1 | stack - 0x3e03 | stack - 0x3e07 | stack - 0x3e08 | stack - 0x3e0f | stack - 0x3e10 | stack - 0x3e90 | stack - 0x3e98 | stack - 0x90
  let mut v6: [u8; 16]; // d0 | q0 | q1 | stack - 0x3e10 | stack - 0x3e20 | stack - 0x3e78 | stack - 0x3e80 | stack - 0x3f70 | stack - 0xa487 | stack - 0xa4e0 | x1:x0
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x3e17 | stack - 0x3e18 | stack - 0x3ef0
  let mut v8: [u8; 16]; // q0 | stack - 0x3e17 | stack - 0x3e18 | stack - 0x3ea8 | stack - 0xa0 | w8 | x0
  let mut v9: [u8; 16]; // d1 | q1 | stack - 0x3e03 | stack - 0x3e07 | stack - 0x3e08 | stack - 0x3e0f | stack - 0x3e10 | stack - 0x3ee0
  let mut v10: u32; // stack - 0x1500 | stack - 0x7bf0 | w21 | w8
  let mut v11: i32; // stack - 0x67d0
  let mut v12: i32; // stack - 0x67cc
  let mut v13: u32; // stack - 0x14fc | w24
  let mut v14: [i32; 2]; // stack - 0x67cc | stack - 0x67d0 | w8
  let mut v15: [u32; 2]; // stack - 0x14fc | stack - 0x1500 | stack - 0x1548 | stack - 0x7bf0 | w1 | w2 | w21 | w24 | w8
  let mut v16: *mut [u8; 16]; // d0 | stack - 0x3e20 | stack - 0x53b0 | stack - 0x67c8 | stack - 0x67d0 | x1 | x21 | x8 | x9
  let mut v17: *mut [u8; 16]; // d0 | stack - 0xa4f0 | x10
  let mut v18: [u32; 2]; // stack - 0x14fc | stack - 0x1500 | stack - 0x3f2c | stack - 0x3f30 | w8
  let mut v19: [*mut [u8; 16]; 644]; // q1 | stack - 0x14f0 | stack - 0x1500 | stack - 0x7bf0 | w1 | w21 | w8
  let mut v20: *mut [u8; 16]; // d0 | stack - 0x1500 | stack - 0x1548 | stack - 0x67d0 | stack - 0xa470 | w8 | x23 | x26 | x3
  let mut v21: [u8; 5152]; // stack - 0x9048
  let mut v22: u64; // d0 | stack - 0x15d0
  let mut v23: [u8; 5168]; // stack - 0x2a00
  let mut v24: u8; // stack - 0x3e18 | w8
  let mut v25: *mut [u8; 16]; // d0 | stack - 0x3f80 | x10
  let mut v26: *mut u8; // d0 | stack - 0x3f50
  let mut v27: u64; // d0 | stack - 0x3ec8 | stack - 0xc0
  let mut v28: [u8; 16]; // q0 | stack - 0x3ea8
  let mut v29: u64; // d0 | stack - 0x5388
  let mut v30: u8; // stack - 0x3e81 | w0
  let mut v31: [u8; 32]; // stack - 0x1568
  let mut v32: [u8; 8]; // stack - 0x1520 | w8
  let mut v33: *mut *mut [u8; 16]; // q0 | stack - 0x1540
  let mut v34: *mut u8; // d0 | stack - 0x3f50 | stack - 0xe0 | x8
  let mut v35: u32; // stack - 0xc0 | w1
  let mut v36: u64; // q1 | stack - 0x3e48
  let mut v37: u8; // stack - 0xa488 | stack - 0xa4f1
  let mut v38: *mut [u8; 16]; // stack - 0x1548 | tmp_ldxn | x26 | x8
  let mut v39: *mut [u8; 16]; // tmp_ldxn | x8
  let mut v40: *mut u64; // stack - 0x5328 | x0 | x2 | x28 | x8 | x9
  let mut v41: *mut (); // x0 | x21
  let mut v42: *mut u64; // x0
  let mut v43: u64; // x1
  let mut v44: u64; // x8
  let mut v45: i64; // x26 | x8
  let mut v46: u64; // q0 | stack - 0x3e18 | x1 | x8
  let mut v47: *mut u64; // x8
  let mut v48: u64; // x8
  let mut v49: bool; // w22
  let mut v50: i64; // tmp_ldxn | x20 | x22 | x8
  let mut v51: i64; // tmp_ldxn | x0 | x22 | x23 | x24 | x25 | x8
  let mut v52: u64; // q0 | q1 | stack - 0x3e08 | stack - 0x52e0 | x19 | x25
  let mut v53: [u8; 16]; // q1 | stack - 0x3e10 | stack - 0xa4b0
  let mut v54: i64; // d8 | tmp_ldxn | x23 | x8
  let mut v55: u8; // stack - 0xa4e8 | w9
  let mut v56: [u8; 7]; // stack - 0xa4e7
  let mut v57: u8; // stack - 0xa4e0
  let mut v58: i64; // stack - 0xa4df | x11
  let mut v59: [u8; 7]; // stack - 0xa4d7
  let mut v60: [u8; 16]; // q0 | stack - 0xa4d0 | x11 | x12
  let mut v61: i64; // d0 | d1 | stack - 0xa4c0 | x10
  let mut v62: u8; // stack - 0xa4b8 | w8
  let mut v63: [u8; 7]; // stack - 0xa4b7
  let mut v64: u8; // stack - 0xa4b0
  let mut v65: [u8; 7]; // stack - 0xa4af
  let mut v66: u8; // stack - 0xa4a8
  let mut v67: i32; // stack - 0xa4a7 | w14
  let mut v68: [u8; 3]; // stack - 0xa4a3
  let mut v69: i64; // d0 | stack - 0xa4a0 | x11
  let mut v70: i64; // q0 | stack - 0xa498 | x12
  let mut v71: i64; // d1 | stack - 0xa490 | x10 | x8
  let mut v72: u8; // stack - 0xa488 | stack - 0xa4f1
  let mut v73: u8; // stack - 0xa487 | w10
  let mut v74: [u8; 6]; // stack - 0xa486
  let mut v75: u16; // stack - 0xa480
  let mut v76: [u8; 6]; // stack - 0xa47e
  let mut v77: u8; // stack - 0xa478
  let mut v78: u8; // stack - 0xa477 | w8
  let mut v79: [u8; 6]; // stack - 0xa476
  let mut v80: u64; // stack - 0xa070
  let mut v81: u64; // d0 | stack - 0x7c28
  let mut v82: u64; // q0 | stack - 0x7c20
  let mut v83: u64; // d1 | stack - 0x7c18
  let mut v84: u64; // q1 | stack - 0x7c10
  let mut v85: u64; // d0 | stack - 0x7c08
  let mut v86: u64; // q0 | stack - 0x7c00
  let mut v87: u64; // stack - 0x7bf8 | x8
  let mut v88: *mut [u8; 16]; // q0 | stack - 0x3df8 | stack - 0x3e20 | stack - 0x52d0 | stack - 0x53b0 | stack - 0x67c8 | stack - 0x67d0 | stack - 0xa500 | stack - 0xa520 | x0 | x1 | x21 | x25 | x4 | x8 | x9
  let mut v89: *mut *mut u8; // d1 | stack - 0x67c0 | x8
  let mut v90: u64; // q1 | stack - 0x67b8
  let mut v91: *mut [u8; 16]; // stack - 0x3e20 | stack - 0x53b0 | stack - 0x67c8 | stack - 0x67d0 | x1 | x21
  let mut v92: *mut u8; // d0 | stack - 0x3f50 | stack - 0x53a8
  let mut v93: *mut *mut [u8; 16]; // q0 | stack - 0x3f48 | stack - 0x53a0
  let mut v94: *mut u8; // d1 | stack - 0x3f40 | stack - 0x5398
  let mut v95: u64; // q1 | stack - 0x3f38 | stack - 0x5390
  let mut v96: *mut *mut [u8; 16]; // q0 | stack - 0x3f28 | stack - 0x5380
  let mut v97: *mut *mut [u8; 16]; // d1 | stack - 0x3f20 | stack - 0x5378
  let mut v98: u64; // q1 | stack - 0x3f18 | stack - 0x5370
  let mut v99: u64; // d0 | stack - 0x3f10 | stack - 0x5368
  let mut v100: *mut [u8; 16]; // q0 | stack - 0x3f08 | stack - 0x5360
  let mut v101: *mut *mut u8; // d1 | stack - 0x3f00 | stack - 0x5358
  let mut v102: u64; // q1 | stack - 0x3ef8 | stack - 0x5350
  let mut v103: u64; // d0 | stack - 0x3ef0 | stack - 0x5348
  let mut v104: u64; // q0 | stack - 0x3ee8 | stack - 0x5340
  let mut v105: u64; // d1 | stack - 0x3ee0 | stack - 0x5338
  let mut v106: u64; // q1 | stack - 0x3ed8 | stack - 0x5330
  let mut v107: *mut u64; // stack - 0x5328 | x28
  let mut v108: u64; // d0 | stack - 0x3ec8 | stack - 0x5320
  let mut v109: i64; // q0 | stack - 0x3ec0 | stack - 0x5318
  let mut v110: [u8; 16]; // q0 | stack - 0x3ea8 | stack - 0x5300
  let mut v111: u64; // d0 | stack - 0x3e98 | stack - 0x52f0
  let mut v112: u64; // q0 | stack - 0x3e90 | stack - 0x52e8
  let mut v113: u64; // stack - 0x52e0 | x19 | x25
  let mut v114: *mut u8; // stack - 0x52d8 | x8
  let mut v115: *mut [u8; 16]; // stack - 0x3df8 | stack - 0x52d0 | stack - 0x67c8 | stack - 0xa500 | stack - 0xa520 | x25 | x4 | x8
  let mut v116: u8; // stack - 0x3f78 | w9
  let mut v117: [u8; 7]; // stack - 0x3f77
  let mut v118: u8; // stack - 0x3f70
  let mut v119: i64; // stack - 0x3f6f | x11
  let mut v120: [u8; 7]; // stack - 0x3f67
  let mut v121: [u8; 16]; // q0 | stack - 0x3f60 | x11 | x12
  let mut v122: *mut *mut [u8; 16]; // q0 | stack - 0x3f48
  let mut v123: *mut u8; // d1 | stack - 0x3f40
  let mut v124: u64; // q1 | stack - 0x3f38
  let mut v125: *mut *mut [u8; 16]; // q0 | stack - 0x14f8 | stack - 0x3f28
  let mut v126: *mut *mut [u8; 16]; // d1 | stack - 0x14f0 | stack - 0x3f20
  let mut v127: u64; // q1 | stack - 0x14e8 | stack - 0x3f18
  let mut v128: u64; // d0 | stack - 0x3f10
  let mut v129: *mut [u8; 16]; // q0 | stack - 0x3f08 | stack - 0x67c8
  let mut v130: *mut *mut u8; // d1 | stack - 0x3f00 | stack - 0x67c0
  let mut v131: u64; // q1 | stack - 0x3ef8 | stack - 0x67b8
  let mut v132: i64; // q0 | stack - 0x3ec0
  let mut v133: u64; // d1 | stack - 0x3eb8
  let mut v134: *mut [u8; 16]; // q1 | stack - 0x3eb0
  let mut v135: u64; // d0 | stack - 0x3e98
  let mut v136: u64; // q0 | stack - 0x3e90
  let mut v137: u64; // d0 | stack - 0x3e80
  let mut v138: u64; // q0 | stack - 0x3e78
  let mut v139: [u8; 16]; // q1 | stack - 0x3e70
  let mut v140: [u8; 16]; // d0 | q0 | stack - 0x3e60
  let mut v141: u64; // d1 | stack - 0x3e50 | x8
  let mut v142: u64; // d0 | stack - 0x3e40
  let mut v143: u64; // q0 | stack - 0x3e38
  let mut v144: u64; // stack - 0x3e30 | x8
  let mut v145: [u8; 7]; // stack - 0x3e17
  let mut v146: u8; // stack - 0x3e10
  let mut v147: [u8; 7]; // stack - 0x3e0f
  let mut v148: u8; // stack - 0x3e08
  let mut v149: i32; // stack - 0x3e07 | w12
  let mut v150: [u8; 3]; // stack - 0x3e03
  let mut v151: *mut [u8; 16]; // d0 | stack - 0x3e00 | stack - 0xa8 | x8 | x9
  let mut v152: *mut [u8; 16]; // q0 | stack - 0x3df8 | stack - 0x52d0 | stack - 0x67c8 | stack - 0xa500 | stack - 0xa520 | x10 | x25 | x4 | x8
  let mut v153: i64; // stack - 0x3df0 | x8 | x9
  let mut v154: u64; // q0 | stack - 0x15c8
  let mut v155: u64; // d1 | stack - 0x15c0
  let mut v156: u64; // q1 | stack - 0x15b8
  let mut v157: [u8; 16]; // q2 | stack - 0x15b0
  let mut v158: [u8; 16]; // q0 | stack - 0x15a0
  let mut v159: [u8; 16]; // q1 | stack - 0x1590
  let mut v160: [u8; 16]; // q3 | stack - 0x1580
  let mut v161: u64; // stack - 0x1570 | x9
  let mut v162: *mut *mut [u8; 16]; // d1 | stack - 0x1538 | x0
  let mut v163: u64; // q1 | stack - 0x1530
  let mut v164: u64; // q1 | stack - 0x1518
  let mut v165: u64; // d1 | stack - 0x1510
  let mut v166: u64; // q1 | stack - 0x1508
  let mut v167: *mut *mut [u8; 16]; // q0 | stack - 0x14f8 | stack - 0x1540 | x0 | x9
  let mut v168: *mut *mut [u8; 16]; // d1 | stack - 0x14f0 | stack - 0x1538 | x8
  let mut v169: u64; // d0 | q1 | stack - 0x14e8 | stack - 0x1530
  let mut v170: u64; // q1 | stack - 0x14d8 | stack - 0x1518
  let mut v171: u64; // d1 | stack - 0x14d0 | stack - 0x1510
  let mut v172: u64; // q1 | stack - 0x14c8 | stack - 0x1508
  let mut v173: *mut *mut [u8; 16]; // q0 | stack - 0x3f48 | stack - 0xd8 | x9
  let mut v174: *mut u8; // d1 | stack - 0x3f40 | stack - 0xd0 | x8
  let mut v175: u64; // q1 | stack - 0x3f38 | stack - 0xc8
  let mut v176: u32; // stack - 0xbc | w2
  let mut v177: i64; // q0 | stack - 0x3ec0 | stack - 0xb8 | x0
  let mut v178: u64; // d1 | stack - 0x3eb8 | stack - 0xb0
  let mut v179: *mut [u8; 16]; // q1 | stack - 0x3eb0 | stack - 0xa8
  
  v80 = 0;
  v3 = a2 as u8;
  v37 = v3;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x850);
  *((a0 as i64 + 0x850) as *mut u8) = 0xff;
  v51 = *a5;
  v14[1] = ((a1 as u64) >> 0x20) as i32;
  v12 = v14[1];
  v14[0] = a1 as i32;
  v11 = v14[0];
  v15[0] &= 0xffffff00;
  v16 = v14 as *mut [u8; 16];
  v145 = (((a0 as i64 + 0x978) as u64) >> 8) as [u8; 7];
  v24 = (a0 as i64 + 0x978) as u8;
  v147 = ((v15 as u64) >> 8) as [u8; 7];
  v146 = 0;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v51,a0 as i64 + 0x978,0x107806dee,0x39,&mut v16,0x10954a8a8);
  if v15[0] & 1 == 0 {
    /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
  }
  if a2 & 1 == 0 {
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,*((a0 as i64 + 0x930) as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
    v51 = SUB168(v6._0_16_,0);
    if v51 != 0 {
      (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v14);
      if v88 == 0xc9d60661509f9b0 as *mut [u8; 16] && CONCAT44(v14[1],v14[0]) == -0x7d03343d044ebdfb {
        v16 = *((v51 + 0x20) as *mut *mut [u8; 16]);
        v46 = *((v51 + 0x28) as *mut u64);
        v52 = *((v51 + 0x38) as *mut u64);
        v145 = (v46 >> 8) as [u8; 7];
        v24 = v46 as u8;
        v147 = ((*((v51 + 0x30) as *mut u64) as u64) >> 8) as [u8; 7];
        v146 = *((v51 + 0x30) as *mut u64) as u8;
        v150 = ((v52 as u64) >> 0x28) as [u8; 3];
        v149 = ((v52 as u64) >> 8) as i32;
        v148 = v52 as u8;
        v151 = *((v51 + 0x40) as *mut *mut [u8; 16]);
        v152 = *((v51 + 0x48) as *mut *mut [u8; 16]);
        v17 = *(*a1 as *mut *mut [u8; 16]);
        v6._0_16_ = a1[1];
        v56 = ((*((*a1 as i64 + 8) as *mut u64) as u64) >> 8) as [u8; 7];
        v55 = *((*a1 as i64 + 8) as *mut u64) as u8;
        v59 = SUB167(v6._0_16_,9);
        v58 = SUB168(v6._0_16_,1);
        v57 = SUB161(v6._0_16_,0);
        v60._0_16_ = a1[2];
        if v24 == 0x2 {
// label_100c6a978:
          v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
          v46 = SUB168(v6._0_16_,8);
          if SUB168(v6._0_16_,0) != 1 {
            /* kuna: unstructured goto to label_100c6a9c4 */ panic!("kuna: unstructured goto to label_100c6a9c4");
          }
          v44 = *((a0 as i64 + 0x208) as *mut u64);
          if v46 < v44 {
            if *((*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64) <= 1 {
              __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v17,a4,a5);
            }
            /* kuna: unstructured goto to label_100c6a9c4 */ panic!("kuna: unstructured goto to label_100c6a9c4");
          }
          /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
        }
        if ((v152 != v60._8_8_ as *mut [u8; 16] || v151 != v60._0_8_ as *mut [u8; 16] || (v16 != v17)) || (v24 != v55)) {
          /* kuna: unstructured goto to label_100c6a978 */ panic!("kuna: unstructured goto to label_100c6a978");
        }
        if v46 & 1 != 0 { // branch-flip
          if CONCAT17(v148,v147) != v58 || CONCAT17(v146,v145) != CONCAT17(v57,v56) {
            /* kuna: unstructured goto to label_100c6a978 */ panic!("kuna: unstructured goto to label_100c6a978");
          }
        }
        else if (CONCAT17(v146,v145) != *((*a1 as i64 + 9) as *mut i64) || CONCAT17(v148,v147) != *((a1[1] as i64 + 1) as *mut i64)) || v149 != *((a1[1] as i64 + 9) as *mut i32) {
          /* kuna: unstructured goto to label_100c6a978 */ panic!("kuna: unstructured goto to label_100c6a978");
        }
// label_100c6a9c4:
        v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
        v46 = SUB168(v6._0_16_,8);
        if SUB168(v6._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
        }
        v44 = *((a0 as i64 + 0x208) as *mut u64);
        if v44 <= v46 {
          /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
        }
        v40 = (*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64;
        if ((1 < *v40 || (*(&mut v40[0x2a0] as *mut i32) == 0)) || (__RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,&mut v40[0x2a0]), v18[0] == 0)) {
          /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
        }
        v4[0]._4_4_ = v18[1];
        v4[0]._0_4_ = v18[0];
        v4[0]._8_8_ = v125 as u64;
        v15[0] = CONCAT31(v15[0]._1_3_,2);
        v16 = v14 as *mut [u8; 16];
        v145 = ((v4 as u64) >> 8) as [u8; 7];
        v24 = v4 as u8;
        v147 = ((v15 as u64) >> 8) as [u8; 7];
        v146 = 0;
        v14[0] = v11;
        v14[1] = v12;
        v88 = a4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,v4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v16,0x10954a498);
        if v15[0] as u8 != 0x2 {
          if v15[0] & 1 == 0 {
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
            if v4[0]._8_8_ != -1 {
              v51 = *((v4[0]._8_8_ + 8) as *mut i64);
              *((v4[0]._8_8_ + 8) as *mut i64) = v51 + -1;
              LORelease();
              if v51 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0]._8_8_,0x50,8);
              }
            }
            /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
          }
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow21clear_active_subagent(a0,*a5);
          if ((*a3)[0] == 0x2 && (__RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow21focused_subagent_view(v19,a0,*a5), v19[0] as u32 != 0)) {
            v167 = SUB128(v19._4_12_,4);
            v15[1] = v19._4_12_ as u32;
            v15[0] = v19[0] as u32;
            v169 = SUB168(v19._16_16_,8);
            v168 = v19._16_16_ as *mut *mut [u8; 16];
            v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a5 + 0x28,v19[0] as u32,v15[1]);
            if (SUB168(v6._0_16_,0) == 0 || ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16), CONCAT71(v145,v24) != -0x6fbeef4515a6d17 || v16 != 0x75edf46a7e7832b1 as *mut [u8; 16])) {
              /* kuna: unstructured goto to label_100c6c374 */ panic!("kuna: unstructured goto to label_100c6c374");
            }
            __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,SUB168(v6._0_16_,0) + 0x1488);
            v8[0] = 2;
            v16 = &mut v20 as *mut [u8; 16];
            v145 = ((v14 as u64) >> 8) as [u8; 7];
            v24 = v14 as u8;
            v147 = ((v8 as u64) >> 8) as [u8; 7];
            v146 = SUB81(v8,0);
            v20 = a3;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,v14,0x107806da9,0x2b,&mut v16,0x109549ae8);
            if v8[0] == 2 {
              /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
            }
            if v8[0] & 1 == 0 {
              __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v16,0x10780754b,0x29,0x109551a20);
              __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a0,&mut v16,0,a5);
            }
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v14);
            if v88 != 0xffffffffffffffff as *mut [u8; 16] {
              v38 = *((*v88 as i64 + 8) as *mut *mut [u8; 16]);
              *((*v88 as i64 + 8) as *mut *mut [u8; 16]) = &mut v38[-1][0xf] as *mut [u8; 16];
              LORelease();
              if v38 == 0x1 as *mut [u8; 16] {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,0x50,8);
              }
            }
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v15);
            if v167 != 0xffffffffffffffff as *mut *mut [u8; 16] {
              v38 = v167[1];
              v167[1] = &mut v38[-1][0xf] as *mut [u8; 16];
              LORelease();
              if v38 == 0x1 as *mut [u8; 16] {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v167,0x50,8);
              }
            }
          }
          v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
          v46 = SUB168(v6._0_16_,8);
          if SUB168(v6._0_16_,0) == 1 {
            v44 = *((a0 as i64 + 0x208) as *mut u64);
            if v44 <= v46 {
              /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
            }
            v40 = (*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64;
            if (*v40 <= 1 && (*(&mut v40[0x2a0] as *mut i32) != 0)) {
              v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a5 + 0x28,*(&mut v40[0x2a0] as *mut i32),*((v40 as i64 + 0x1504) as *mut u32));
              if SUB168(v6._0_16_,0) == 0 {
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16);
              if CONCAT71(v145,v24) != 0x622b2340d1d71ebf || v16 != 0xa5e0f0e02782dd2e as *mut [u8; 16] {
                __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
              }
              __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,SUB168(v6._0_16_,0) + 0x30d8);
              if v14[0] != 0 {
                v16 = CONCAT44(v14[1],v14[0]) as *mut [u8; 16];
                v145 = ((v88 as u64) >> 8) as [u8; 7];
                v24 = v88 as u8;
                v150 = ((v90 as u64) >> 0x28) as [u8; 3];
                v149 = ((v90 as u64) >> 8) as i32;
                v148 = v90 as u8;
                v147 = ((v89 as u64) >> 8) as [u8; 7];
                v146 = SUB81(v89,0);
                v20 = CONCAT71(v20._1_7_,1) as *mut [u8; 16];
                v19[0] as u32 &= 0xffffff00;
                v167 = &mut v16;
                v15[1] = ((&mut v20 as u64) >> 0x20) as u32;
                v15[0] = &mut v20 as u32;
                v168 = v19;
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,&mut v16,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,v15,0x109548030);
                if v19[0] as u32 & 1 == 0 {
                  /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
                }
                __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
                v51 = CONCAT71(v145,v24);
                if v51 != -1 {
                  v54 = *((v51 + 8) as *mut i64);
                  *((v51 + 8) as *mut i64) = v54 + -1;
                  LORelease();
                  if v54 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x50,8);
                  }
                }
              }
            }
          }
          v15[0] &= 0xffffff00;
          v16 = v14 as *mut [u8; 16];
          v145 = (((a0 as i64 + 0xac0) as u64) >> 8) as [u8; 7];
          v24 = (a0 as i64 + 0xac0) as u8;
          v147 = ((v15 as u64) >> 8) as [u8; 7];
          v146 = 0;
          v14[0] = v11;
          v14[1] = v12;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,a0 as i64 + 0xac0,_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v16,0x109549ed0);
          if v15[0] & 1 != 0 {
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26observe_active_thread_view(a0,a5);
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27refresh_active_thread_error(a0,a5);
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a5,*(&mut a5[1] as *mut u32),*((a5 as i64 + 0xc) as *mut u32));
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
            if v4[0]._8_8_ == -1 {
              return;
            }
            v51 = *((v4[0]._8_8_ + 8) as *mut i64);
            *((v4[0]._8_8_ + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 != 1 {
              return;
            }
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0]._8_8_,0x50,8);
            return;
          }
        }
        /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
      }
    }
    /* kuna: unstructured goto to label_100c6c33c */ panic!("kuna: unstructured goto to label_100c6c33c");
  }
  if *((a0 as i64 + 0x3b0) as *mut u8) != 0x2 {
    v153 = *((a0 as i64 + 0x3d8) as *mut i64);
    v16 = *((a0 as i64 + 0x3a8) as *mut *mut [u8; 16]);
    v46 = *((a0 as i64 + 0x3b0) as *mut u64);
    v6._0_16_ = *((a0 as i64 + 0x3b8) as *mut [u8; 16]);
    v145 = (v46 >> 8) as [u8; 7];
    v24 = v46 as u8;
    v150 = SUB163(v6._0_16_,0xd);
    v149 = SUB164(v6._0_16_,9);
    v148 = SUB161(v6._0_16_,8);
    v147 = SUB167(v6._0_16_,1);
    v146 = SUB161(v6._0_16_,0);
    v152 = SUB168(*((a0 as i64 + 0x3c8) as *mut [u8; 16]),8);
    v151 = SUB168(*((a0 as i64 + 0x3c8) as *mut [u8; 16]),0);
    if (((v24 == 0x2 || (v152 != *((a1[2] as i64 + 8) as *mut *mut [u8; 16]) || v151 != *(a1[2] as *mut *mut [u8; 16]))) || (v16 != *(*a1 as *mut *mut [u8; 16]))) || (v24 != *((*a1 as i64 + 8) as *mut u8))) {
      /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
    }
    if v46 & 1 == 0 {
      if (CONCAT17(v146,v145) == *((*a1 as i64 + 9) as *mut i64) && SUB168(v6._0_16_,1) == *((a1[1] as i64 + 1) as *mut i64)) && v149 == *((a1[1] as i64 + 9) as *mut i32) {
        /* kuna: unstructured goto to label_100c6aed4 */ panic!("kuna: unstructured goto to label_100c6aed4");
      }
      /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
    }
    if SUB168(v6._0_16_,1) != *((a1[1] as i64 + 1) as *mut i64) || CONCAT17(v146,v145) != *((*a1 as i64 + 9) as *mut i64) {
      /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
    }
// label_100c6aed4:
    if v153 != *(a1[3] as *mut i64) {
      /* kuna: unstructured goto to label_100c6b094 */ panic!("kuna: unstructured goto to label_100c6b094");
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a0 as i64 + 0x3e0);
    v10 = v19[0] as u32;
    if v19[0] as u32 == 0 {
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27refresh_active_thread_error(a0,a5); // return-dupe
      return;
    }
    v167 = SUB128(v19._4_12_,4);
    v15[1] = v19._4_12_ as u32;
    v13 = v15[1];
    v15[0] = v19[0] as u32;
    v169 = SUB168(v19._16_16_,8);
    v168 = v19._16_16_ as *mut *mut [u8; 16];
    if (*a3)[0] != 0x2 { // branch-flip
// label_100c6b78c:
      v51 = *a5;
      v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,v10,v13);
      if (SUB168(v6._0_16_,0) != 0 && ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16), CONCAT71(v145,v24) == -0x6fbeef4515a6d17 && v16 == 0x75edf46a7e7832b1 as *mut [u8; 16])) {
        __RNvXs0_NtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB5_12SubagentViewNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(&mut v16,SUB168(v6._0_16_,0),v51);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut v16,a4,*a5);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
        v51 = *(CONCAT71(v145,v24) as *mut i64);
        *(CONCAT71(v145,v24) as *mut i64) = v51 + -1;
        LORelease();
        if v51 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v24);
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v15);
        if v167 != 0xffffffffffffffff as *mut *mut [u8; 16] {
          v38 = v167[1];
          v167[1] = &mut v38[-1][0xf] as *mut [u8; 16];
          LORelease();
          if v38 == 0x1 as *mut [u8; 16] {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v167,0x50,8);
          }
        }
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27refresh_active_thread_error(a0,a5);
        return;
      }
    }
    else {
      v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a5 + 0x28,v19[0] as u32,v15[1]);
      if (SUB168(v6._0_16_,0) != 0 && ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16), CONCAT71(v145,v24) == -0x6fbeef4515a6d17 && v16 == 0x75edf46a7e7832b1 as *mut [u8; 16])) {
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,SUB168(v6._0_16_,0) + 0x1488);
        v4[0]._0_8_ = a3 as u64;
        v18[0] = CONCAT31(v18[0]._1_3_,2);
        v16 = v4;
        v145 = ((v14 as u64) >> 8) as [u8; 7];
        v24 = v14 as u8;
        v147 = ((v18 as u64) >> 8) as [u8; 7];
        v146 = SUB81(v18,0);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,v14,0x107806da9,0x2b,&mut v16,0x109549b10);
        if v18[0] as u8 == 0x2 {
          /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
        }
        if v18[0] & 1 == 0 {
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v16,0x10780754b,0x29,0x109551a68);
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a0,&mut v16,0,a5);
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v14);
        if v88 != 0xffffffffffffffff as *mut [u8; 16] {
          v38 = *((*v88 as i64 + 8) as *mut *mut [u8; 16]);
          *((*v88 as i64 + 8) as *mut *mut [u8; 16]) = &mut v38[-1][0xf] as *mut [u8; 16];
          LORelease();
          if v38 == 0x1 as *mut [u8; 16] {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,0x50,8);
          }
        }
        /* kuna: unstructured goto to label_100c6b78c */ panic!("kuna: unstructured goto to label_100c6b78c");
      }
    }
    /* kuna: unstructured goto to label_100c6c374 */ panic!("kuna: unstructured goto to label_100c6c374");
  }
// label_100c6b094:
  v61 = *(*a1 as *mut i64);
  v53 = a1[1];
  v63 = ((*((*a1 as i64 + 8) as *mut u64) as u64) >> 8) as [u8; 7];
  v62 = *((*a1 as i64 + 8) as *mut u64) as u8;
  v68 = SUB163(v53,0xd);
  v67 = SUB164(v53,9);
  v66 = SUB161(v53,8);
  v65 = SUB167(v53,1);
  v64 = SUB161(v53,0);
  v69 = *(a1[2] as *mut i64);
  v70 = *((a1[2] as i64 + 8) as *mut i64);
  v71 = *(a1[3] as *mut i64);
  v6._0_16_ = *a3;
  v77 = SUB161(v6._0_16_,0xf);
  v76 = SUB166(v6._0_16_,9);
  v75 = SUB162(v6._0_16_,7);
  v74 = SUB166(v6._0_16_,1);
  v73 = SUB161(v6._0_16_,0);
  v78 = a3[1][0];
  v1 = (a0 as i64 + 0x400) as *mut i64;
  v2 = *((a0 as i64 + 0x408) as *mut u8);
  if (((v2 != 2 && (*((a0 as i64 + 0x428) as *mut i64) == v70 && *((a0 as i64 + 0x420) as *mut i64) == v69)) && (*v1 == v61)) && (v2 == v62)) {
    if v2 & 1 != 0 { // branch-flip
      if *((a0 as i64 + 0x411) as *mut i64) == SUB168(v53,1) && *((a0 as i64 + 0x409) as *mut i64) == CONCAT17(v64,v63) {
// label_100c6b154:
        if ((*((a0 as i64 + 0x430) as *mut i64) == v71 && (*((a0 as i64 + 0x438) as *mut u8) == a2)) && (*((a0 as i64 + 0x439) as *mut u8) == v73)) {
          if *((a0 as i64 + 0x439) as *mut u8) != 0x2 {
            return;
          }
          if *((a0 as i64 + 0x442) as *mut i64) == CONCAT17(v78,SUB167(v6._0_16_,9)) && *((a0 as i64 + 0x43a) as *mut i64) == SUB168(v6._0_16_,1) {
            return;
          }
        }
      }
    }
    else if (*((a0 as i64 + 0x409) as *mut i64) == CONCAT17(v64,v63) && *((a0 as i64 + 0x411) as *mut i64) == SUB168(v53,1)) && *((a0 as i64 + 0x419) as *mut i32) == v67 {
      /* kuna: unstructured goto to label_100c6b154 */ panic!("kuna: unstructured goto to label_100c6b154");
    }
  }
  v72 = v3;
  v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
  v46 = SUB168(v6._0_16_,8);
  if SUB168(v6._0_16_,0) != 1 {
// label_100c6b1dc:
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a5 + 0x28,*((a0 as i64 + 0x930) as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
    if (SUB168(v6._0_16_,0) != 0 && ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16), CONCAT71(v145,v24) == 0xc9d60661509f9b0 && v16 == 0x82fccbc2fbb14205 as *mut [u8; 16])) {
      if __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace10get_thread(SUB168(v6._0_16_,0),a1) == 0 {
        *((a0 as i64 + 0x408) as *mut u8) = 2;
        return;
      }
      v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
      v46 = SUB168(v6._0_16_,8);
      if SUB168(v6._0_16_,0) == 1 {
        v44 = *((a0 as i64 + 0x208) as *mut u64);
        if v44 <= v46 {
          /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
        }
        if (*((*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut i64) == 5 && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12shift_removeBO_EB1m_(&mut v16,a0 as i64 + 0x1f8,a1), v16 != 0xffffffffffffffff as *mut [u8; 16])) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs8hsSsqM5tuH_9delta_app11ThreadStateEBD_(&mut v16);
        }
      }
      *((a0 as i64 + 0x420) as *mut i64) = v69;
      *((a0 as i64 + 0x428) as *mut i64) = v70;
      *((a0 as i64 + 0x430) as *mut i64) = v71;
      *((a0 as i64 + 0x438) as *mut u64) = CONCAT62(v74,CONCAT11(v73,v72));
      *((a0 as i64 + 0x440) as *mut u64) = CONCAT62(v76,v75);
      *((a0 as i64 + 0x448) as *mut u64) = CONCAT62(v79,CONCAT11(v78,v77));
      *v1 = v61;
      *((a0 as i64 + 0x408) as *mut u64) = CONCAT71(v63,v62);
      *((a0 as i64 + 0x410) as *mut u64) = CONCAT71(v65,v64);
      *((a0 as i64 + 0x418) as *mut u64) = CONCAT35(v68,CONCAT41(v67,v66));
// label_100c6b314:
      v16 = *(*a1 as *mut *mut [u8; 16]);
      v6._0_16_ = a1[1];
      v145 = ((*((*a1 as i64 + 8) as *mut u64) as u64) >> 8) as [u8; 7];
      v24 = *((*a1 as i64 + 8) as *mut u64) as u8;
      v150 = SUB163(v6._0_16_,0xd);
      v149 = SUB164(v6._0_16_,9);
      v148 = SUB161(v6._0_16_,8);
      v147 = SUB167(v6._0_16_,1);
      v146 = SUB161(v6._0_16_,0);
      v152 = SUB168(a1[2],8);
      v151 = SUB168(a1[2],0);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v16,a4,a5);
      return;
    }
    /* kuna: unstructured goto to label_100c6c33c */ panic!("kuna: unstructured goto to label_100c6c33c");
  }
  v44 = *((a0 as i64 + 0x208) as *mut u64);
  if v44 <= v46 {
    /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
  }
  if 2 <= *((*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64) {
    /* kuna: unstructured goto to label_100c6b1dc */ panic!("kuna: unstructured goto to label_100c6b1dc");
  }
  v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
  v46 = SUB168(v6._0_16_,8);
  if SUB168(v6._0_16_,0) != 1 {
// label_100c6b30c:
    *((a0 as i64 + 0x408) as *mut u8) = 2;
    /* kuna: unstructured goto to label_100c6b314 */ panic!("kuna: unstructured goto to label_100c6b314");
  }
  v44 = *((a0 as i64 + 0x208) as *mut u64);
  if v44 <= v46 {
    /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
  }
  v40 = (*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64;
  if 2 <= *v40 {
    /* kuna: unstructured goto to label_100c6b30c */ panic!("kuna: unstructured goto to label_100c6b30c");
  }
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,v40);
  memcpy(v4,&mut v16,0x1420);
  v51 = *(a1[3] as *mut i64);
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread17attached_subagent(v14,v4,v51);
  if CONCAT44(v14[1],v14[0]) != 2 { // branch-flip
    memcpy(&mut v16,v14,0x2848);
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,v23);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(&mut v16);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v23);
    *((a0 as i64 + 0x408) as *mut u8) = 2;
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a5 + 0x28,*((a0 as i64 + 0x930) as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
    v51 = SUB168(v6._0_16_,0);
    if v51 == 0 {
      /* kuna: unstructured goto to label_100c6c33c */ panic!("kuna: unstructured goto to label_100c6c33c");
    }
    (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v14);
    if v88 != 0xc9d60661509f9b0 as *mut [u8; 16] || CONCAT44(v14[1],v14[0]) != -0x7d03343d044ebdfb {
      /* kuna: unstructured goto to label_100c6c33c */ panic!("kuna: unstructured goto to label_100c6c33c");
    }
    v16 = *((v51 + 0x20) as *mut *mut [u8; 16]);
    v46 = *((v51 + 0x28) as *mut u64);
    v52 = *((v51 + 0x38) as *mut u64);
    v145 = (v46 >> 8) as [u8; 7];
    v24 = v46 as u8;
    v147 = ((*((v51 + 0x30) as *mut u64) as u64) >> 8) as [u8; 7];
    v146 = *((v51 + 0x30) as *mut u64) as u8;
    v150 = ((v52 as u64) >> 0x28) as [u8; 3];
    v149 = ((v52 as u64) >> 8) as i32;
    v148 = v52 as u8;
    v151 = *((v51 + 0x40) as *mut *mut [u8; 16]);
    v152 = *((v51 + 0x48) as *mut *mut [u8; 16]);
    v25 = *(*a1 as *mut *mut [u8; 16]);
    v6._0_16_ = a1[1];
    v117 = ((*((*a1 as i64 + 8) as *mut u64) as u64) >> 8) as [u8; 7];
    v116 = *((*a1 as i64 + 8) as *mut u64) as u8;
    v120 = SUB167(v6._0_16_,9);
    v119 = SUB168(v6._0_16_,1);
    v118 = SUB161(v6._0_16_,0);
    v121._0_16_ = a1[2];
    if v24 != 0x2 { // branch-flip
      if ((v152 != v121._8_8_ as *mut [u8; 16] || v151 != v121._0_8_ as *mut [u8; 16] || (v16 != v25)) || (v24 != v116)) {
        /* kuna: unstructured goto to label_100c6b8b8 */ panic!("kuna: unstructured goto to label_100c6b8b8");
      }
      if v46 & 1 != 0 { // branch-flip
        if CONCAT17(v148,v147) != v119 || CONCAT17(v146,v145) != CONCAT17(v118,v117) {
          /* kuna: unstructured goto to label_100c6b8b8 */ panic!("kuna: unstructured goto to label_100c6b8b8");
        }
      }
      else if (CONCAT17(v146,v145) != *((*a1 as i64 + 9) as *mut i64) || CONCAT17(v148,v147) != *((a1[1] as i64 + 1) as *mut i64)) || v149 != *((a1[1] as i64 + 9) as *mut i32) {
        /* kuna: unstructured goto to label_100c6b8b8 */ panic!("kuna: unstructured goto to label_100c6b8b8");
      }
    }
    else {
// label_100c6b8b8:
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v25,a4,a5);
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26,a0 as i64 + 0x930);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v15,a0 as i64 + 0x998);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,a0 as i64 + 0x9b8);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,a0 as i64 + 0x9f8);
    v40 = *((a0 as i64 + 0xae0) as *mut *mut u64);
    v46 = *v40;
    *v40 = v46 + 1;
    if 0xffffffffffffffff <= v46 {
      (*(SoftwareBreakpoint(1,0x100c6c324) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v18[1] = v15[1];
    v18[0] = v15[0];
    v125 = v167;
    v126 = v168;
    v127 = v169;
    v128 = CONCAT44(v14[1],v14[0]);
    v129 = v88;
    v130 = v89;
    v131 = v90;
    v7[8] = v24;
    v7._0_8_ = v16 as u64;
    v7._9_7_ = v145;
    v9._1_7_ = v147;
    v9[0] = v146;
    v9[8] = v148;
    v9._9_4_ = v149;
    v9._13_3_ = v150;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v27,a0 as i64 + 0xaa0);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,a0 as i64 + 0xa80);
    v51 = **((a0 as i64 + 0x928) as *mut *mut i64);
    **((a0 as i64 + 0x928) as *mut *mut i64) = v51 + 1;
    if v51 < 0 {
      (*(SoftwareBreakpoint(1,0x100c6c324) as *mut *const ()))();
      return;
    }
    v52 = *((a0 as i64 + 0x928) as *mut u64);
    if a2 & 1 != 0 { // branch-flip
      v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
      v46 = SUB168(v6._0_16_,8);
      if SUB168(v6._0_16_,0) == 1 {
        v44 = *((a0 as i64 + 0x208) as *mut u64);
        if v44 <= v46 {
          /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
        }
        v47 = (*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64;
        if (*v47 <= 1 && (*(&mut v47[0x2a0] as *mut i32) != 0)) {
          v30 = __RNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB7_11DeltaWindow13open_subagentsb_0B7_(*a5,a1,*(&mut v47[0x2a0] as *mut i32),*((v47 as i64 + 0x1504) as *mut u32));
          /* kuna: unstructured goto to label_100c6b9ec */ panic!("kuna: unstructured goto to label_100c6b9ec");
        }
      }
      v30 = 0;
    }
    else {
      v30 = 2;
    }
// label_100c6b9ec:
    memcpy(v14,v19,0x1420);
    v92 = v26;
    v93 = v122;
    v94 = v123;
    v95 = v124;
    v99 = v128;
    v100 = v129;
    v101 = v130;
    v102 = v131;
    v103 = v7._0_8_;
    v104 = v7._8_8_;
    v105 = v9._0_8_;
    v106 = v9._8_8_;
    v29 = CONCAT44(v18[1],v18[0]);
    v96 = v125;
    v97 = v126;
    v98 = v127;
    v108 = v27;
    v109 = v132;
    v111 = v135;
    v112 = v136;
    v110._0_16_ = v28._0_16_;
    v38 = *a5 as *mut [u8; 16];
    v114 = &mut v30;
    *(&mut v38[0x56][8] as *mut i64) = *(&mut v38[0x56][8] as *mut i64) + 1;
    v91 = a1;
    v107 = v40;
    v113 = v52;
    v115 = a4;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEB1a_(v31,&mut v38[2][8]);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v32,v31);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v33,v31);
    v20 = v38;
    memcpy(v15,v19,0x1420);
    v34 = v26;
    v173 = v122;
    v174 = v123;
    v175 = v124;
    v176 = ((v27 as u64) >> 0x20) as u32;
    v35 = v27 as u32;
    v177 = v132;
    v178 = v133;
    v179 = v134;
    v5._8_8_ = v136;
    v5._0_8_ = v135;
    v8._0_16_ = v28._0_16_;
    __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView3new(&mut v16,a1,v15,&mut v34,&mut v29,&mut v35,v8,v52,v30,a4,&mut v20);
    if v162 != 0xffffffffffffffff as *mut *mut [u8; 16] {
      v39 = v162[1];
      v162[1] = &mut v39[-1][0xf] as *mut [u8; 16];
      LORelease();
      if v39 == 0x1 as *mut [u8; 16] {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v162,0x50,8);
      }
    }
    if *(&mut v38[0x14][8] as *mut i64) != 0 { // branch-flip
      v169 = *((*(v38[0x14] as *mut i64) + *(&mut v38[0x14][8] as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v169 = 0;
    }
    v170 = v164;
    v171 = v165;
    v172 = v166;
    v168 = SUB168(dat_1073978b0,8);
    v167 = SUB168(dat_1073978b0,0);
    v15[0] = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,v15);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewEB19_(&mut v35,&mut v38[2][8],v31,&mut v16);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a5 + 0x28,v35,v176);
    if SUB168(v6._0_16_,0) == 0 {
      /* kuna: unstructured goto to label_100c6c374 */ panic!("kuna: unstructured goto to label_100c6c374");
    }
    (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16);
    if CONCAT71(v145,v24) != -0x6fbeef4515a6d17 || v16 != 0x75edf46a7e7832b1 as *mut [u8; 16] {
      /* kuna: unstructured goto to label_100c6c374 */ panic!("kuna: unstructured goto to label_100c6c374");
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,SUB168(v6._0_16_,0) + 0x1488);
    v8[8] = v24;
    v8._0_8_ = v16 as u64;
    v8._9_7_ = v145;
    v5._1_7_ = v147;
    v5[0] = v146;
    v5[8] = v148;
    v5._9_4_ = v149;
    v5._13_3_ = v150;
    v14[1] = ((a3 as u64) >> 0x20) as i32;
    v14[0] = a3 as i32;
    v15[0] = CONCAT31(v15[0]._1_3_,2);
    v16 = v14 as *mut [u8; 16];
    v145 = ((v8 as u64) >> 8) as [u8; 7];
    v24 = v8 as u8;
    v147 = ((v15 as u64) >> 8) as [u8; 7];
    v146 = 0;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,v8,0x107806da9,0x2b,&mut v16,0x109549b38);
    if v15[0] as u8 == 0x2 {
      /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
    }
    if v15[0] & 1 == 0 {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v16,0x10780754b,0x29,0x109551a50);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow32show_error_with_thread_dismissal(a0,&mut v16,0,a5);
    }
    if a2 == 0 {
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow21clear_active_subagent(a0,*a5);
      v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
      v46 = SUB168(v6._0_16_,8);
      if SUB168(v6._0_16_,0) != 1 {
        /* kuna: unstructured goto to label_100c6c210 */ panic!("kuna: unstructured goto to label_100c6c210");
      }
      v44 = *((a0 as i64 + 0x208) as *mut u64);
      if v44 <= v46 {
        /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
      }
      v40 = (*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64;
      if (2 <= *v40 || (*(&mut v40[0x2a0] as *mut i32) == 0)) {
// label_100c6c210:
        v49 = 1;
// label_100c6c214:
        v14[1] = ((&mut v37 as u64) >> 0x20) as i32;
        v14[0] = &mut v37 as i32;
        v15[0] &= 0xffffff00;
        v16 = v14 as *mut [u8; 16];
        v145 = (((a0 as i64 + 0xac0) as u64) >> 8) as [u8; 7];
        v24 = (a0 as i64 + 0xac0) as u8;
        v147 = ((v15 as u64) >> 8) as [u8; 7];
        v146 = 0;
        v88 = a1;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,a0 as i64 + 0xac0,_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v16,0x109549ef8);
        if v15[0] & 1 != 0 {
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26observe_active_thread_view(a0,a5);
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27refresh_active_thread_error(a0,a5);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a5,*(&mut a5[1] as *mut u32),*((a5 as i64 + 0xc) as *mut u32));
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
          if v8._8_8_ != -1 {
            v51 = *((v8._8_8_ + 8) as *mut i64);
            *((v8._8_8_ + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._8_8_,0x50,8);
            }
          }
          if (v49 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v35), v177 != -1)) {
            v51 = *((v177 + 8) as *mut i64);
            *((v177 + 8) as *mut i64) = v51 + -1;
            LORelease();
            if v51 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v177,0x50,8);
            }
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v4); // return-dupe
          return;
        }
      }
      else {
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,&mut v40[0x2a0]);
        if v20 as u32 == 0 {
          /* kuna: unstructured goto to label_100c6c210 */ panic!("kuna: unstructured goto to label_100c6c210");
        }
        v15[1] = ((v20 as u64) >> 0x20) as u32;
        v167 = v33;
        v168 = v162;
        v169 = v163;
        v147 = ((v177 as u64) >> 8) as [u8; 7];
        v146 = v177 as u8;
        v145 = (CONCAT44(v176,v35) >> 8) as [u8; 7];
        v24 = v35 as u8;
        v151 = v179;
        v150 = ((v178 as u64) >> 0x28) as [u8; 3];
        v149 = ((v178 as u64) >> 8) as i32;
        v148 = v178 as u8;
        v34 = (v34 as u64 & 0xffffffffffffff00) as *mut u8;
        v14[1] = ((&mut v16 as u64) >> 0x20) as i32;
        v14[0] = &mut v16 as i32;
        v88 = v15 as *mut [u8; 16];
        v89 = &mut v34;
        v16 = a1;
        v152 = a4;
        v15[0] = v20 as u32;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,v15,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,v14,0x10954a4e8);
        if v34 as u64 & 1 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB15_11DeltaWindow13open_subagentsf_0EEB15_(&mut v16);
          v40 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE3getBO_EB1m_(a0 as i64 + 0x1f8,a1) as *mut u64;
          if ((v40 != core::ptr::null_mut__ && (*v40 <= 1)) && (__RNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB7_11DeltaWindow13open_subagentsg_0B7_(v14,*a5,v40), v14[0] != 0)) {
            v16 = CONCAT44(v14[1],v14[0]) as *mut [u8; 16];
            v145 = ((v88 as u64) >> 8) as [u8; 7];
            v24 = v88 as u8;
            v150 = ((v90 as u64) >> 0x28) as [u8; 3];
            v149 = ((v90 as u64) >> 8) as i32;
            v148 = v90 as u8;
            v147 = ((v89 as u64) >> 8) as [u8; 7];
            v146 = SUB81(v89,0);
            v31[0] = 1;
            v32[0] = 0;
            v34 = v31;
            v173 = &mut v16;
            v174 = v32;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,&mut v16,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,&mut v34,0x109548058);
            if v32[0] & 1 == 0 {
              /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
            }
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
            v51 = CONCAT71(v145,v24);
            if v51 != -1 {
              v54 = *((v51 + 8) as *mut i64);
              *((v51 + 8) as *mut i64) = v54 + -1;
              LORelease();
              if v54 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x50,8);
              }
            }
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v15);
          if v167 != 0xffffffffffffffff as *mut *mut [u8; 16] {
            v38 = v167[1];
            v167[1] = &mut v38[-1][0xf] as *mut [u8; 16];
            LORelease();
            if v38 == 0x1 as *mut [u8; 16] {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v167,0x50,8);
            }
          }
          v49 = 0;
          /* kuna: unstructured goto to label_100c6c214 */ panic!("kuna: unstructured goto to label_100c6c214");
        }
      }
// label_100c6c314:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10);
      (*(SoftwareBreakpoint(1,0x100c6c324) as *mut *const ()))();
      return;
    }
    v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
    v46 = SUB168(v6._0_16_,8);
    if SUB168(v6._0_16_,0) == 1 {
      v44 = *((a0 as i64 + 0x208) as *mut u64);
      if v46 < v44 {
        v40 = (*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64;
        if (*v40 <= 1 && (__RNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB7_11DeltaWindow13open_subagentsg_0B7_(v14,*a5,v40), v14[0] != 0)) {
          v16 = CONCAT44(v14[1],v14[0]) as *mut [u8; 16];
          v145 = ((v88 as u64) >> 8) as [u8; 7];
          v24 = v88 as u8;
          v150 = ((v90 as u64) >> 0x28) as [u8; 3];
          v149 = ((v90 as u64) >> 8) as i32;
          v148 = v90 as u8;
          v147 = ((v89 as u64) >> 8) as [u8; 7];
          v146 = SUB81(v89,0);
          v34 = CONCAT71(v34._1_7_,1) as *mut u8;
          v20 = (v20 as u64 & 0xffffffffffffff00) as *mut [u8; 16];
          v167 = &mut v16;
          v15[1] = ((&mut v34 as u64) >> 0x20) as u32;
          v15[0] = &mut v34 as u32;
          v168 = &mut v20;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a5,&mut v16,_thread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x17,v15,0x109548080);
          if v20 as u64 & 1 == 0 {
            /* kuna: unstructured goto to label_100c6c314 */ panic!("kuna: unstructured goto to label_100c6c314");
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
          v51 = CONCAT71(v145,v24);
          if v51 != -1 {
            v54 = *((v51 + 8) as *mut i64);
            *((v51 + 8) as *mut i64) = v54 + -1;
            LORelease();
            if v54 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,0x50,8);
            }
          }
        }
        /* kuna: unstructured goto to label_100c6be5c */ panic!("kuna: unstructured goto to label_100c6be5c");
      }
      /* kuna: unstructured goto to label_100c6c360 */ panic!("kuna: unstructured goto to label_100c6c360");
    }
// label_100c6be5c:
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,&mut v35);
    v137 = *(*a1 as *mut u64);
    v138 = *((*a1 as i64 + 8) as *mut u64);
    v139._0_16_ = a1[1];
    v140._0_16_ = a1[2];
    v141 = *(a1[3] as *mut u64);
    if *((a0 as i64 + 0x3b0) as *mut u8) != 0x2 {
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0 as i64 + 0x3e0);
      __RNvXsO_NtCshxvaOLs88l5_5alloc4syncINtB5_4WeakINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskNtCsd3o7nXBhynO_6thread8ThreadIdEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(a0 as i64 + 1000);
    }
    *((a0 as i64 + 0x3c8) as *mut u64) = v140._0_8_;
    *((a0 as i64 + 0x3d0) as *mut u64) = v140._8_8_;
    *((a0 as i64 + 0x3d8) as *mut u64) = v141;
    *((a0 as i64 + 0x3e0) as *mut u64) = v36;
    *((a0 as i64 + 1000) as *mut u64) = v142;
    *((a0 as i64 + 0x3f0) as *mut u64) = v143;
    *((a0 as i64 + 0x3f8) as *mut u64) = v144;
    v6._8_8_ = v138;
    v6._0_8_ = v137;
    *((a0 as i64 + 0x3a8) as *mut [u8; 16]) = v6._0_16_;
    *((a0 as i64 + 0x3b8) as *mut [u8; 16]) = v139._0_16_;
    v54 = *a5;
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v54 + 0x28,v35,v176);
    v51 = SUB168(v6._0_16_,0);
    if v51 == 0 {
      /* kuna: unstructured goto to label_100c6c374 */ panic!("kuna: unstructured goto to label_100c6c374");
    }
    (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16);
    if CONCAT71(v145,v24) != -0x6fbeef4515a6d17 || v16 != 0x75edf46a7e7832b1 as *mut [u8; 16] {
      /* kuna: unstructured goto to label_100c6c374 */ panic!("kuna: unstructured goto to label_100c6c374");
    }
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v54 + 0x28,*((v51 + 0x1488) as *mut u32),*((v51 + 0x148c) as *mut u32));
    if (SUB168(v6._0_16_,0) != 0 && ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v16), CONCAT71(v145,v24) == 0x882ba23dc1d0bb && v16 == 0x3c1063ddb4a9fd19 as *mut [u8; 16])) {
      __RNvXs0_NtCs5yj3heXl1W2_12delta_common14thread_surfaceNtB5_13ThreadSurfaceNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(&mut v16,SUB168(v6._0_16_,0),v54);
      __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut v16,a4,*a5);
      __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
      v51 = *(CONCAT71(v145,v24) as *mut i64);
      *(CONCAT71(v145,v24) as *mut i64) = v51 + -1;
      LORelease();
      if v51 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v24);
      }
      v6._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtNtBV_13subagent_view12SubagentViewNtB1N_17SubagentViewEventNCNvMse_BV_BT_13open_subagentsk_0EBV_(a5,&mut v35,a4,a1);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v6._0_16_,0),SUB168(v6._0_16_,8));
      /* kuna: unstructured goto to label_100c6c210 */ panic!("kuna: unstructured goto to label_100c6c210");
    }
  }
  else {
    __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread21attached_subagent_ids(&mut v16,v4);
    v50 = CONCAT71(v147,v146) * 8;
    v54 = 0;
    loop {
      v45 = v54;
      if v50 - v45 == 0 {
        break;
      }
      v54 = v45 + 8;
      if !(*((CONCAT71(v145,v24) + v45) as *mut i64) != v51) {
        break;
      }
    }
    if v16 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v145,v24),(v16 as i64) << 3,8);
    }
    if v50 - v45 == 0 {
      *((a0 as i64 + 0x408) as *mut u8) = 2;
      v16 = *(*a1 as *mut *mut [u8; 16]);
      v6._0_16_ = a1[1];
      v145 = ((*((*a1 as i64 + 8) as *mut u64) as u64) >> 8) as [u8; 7];
      v24 = *((*a1 as i64 + 8) as *mut u64) as u8;
      v150 = SUB163(v6._0_16_,0xd);
      v149 = SUB164(v6._0_16_,9);
      v148 = SUB161(v6._0_16_,8);
      v147 = SUB167(v6._0_16_,1);
      v146 = SUB161(v6._0_16_,0);
      v152 = SUB168(a1[2],8);
      v151 = SUB168(a1[2],0);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v16,a4,a5);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v4);
      return;
    }
    v16 = *(*a1 as *mut *mut [u8; 16]);
    v6._0_16_ = a1[1];
    v145 = ((*((*a1 as i64 + 8) as *mut u64) as u64) >> 8) as [u8; 7];
    v24 = *((*a1 as i64 + 8) as *mut u64) as u8;
    v150 = SUB163(v6._0_16_,0xd);
    v149 = SUB164(v6._0_16_,9);
    v148 = SUB161(v6._0_16_,8);
    v147 = SUB167(v6._0_16_,1);
    v146 = SUB161(v6._0_16_,0);
    v152 = SUB168(a1[2],8);
    v151 = SUB168(a1[2],0);
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v16,a4,a5);
    *((a0 as i64 + 0x420) as *mut i64) = v69;
    *((a0 as i64 + 0x428) as *mut i64) = v70;
    *((a0 as i64 + 0x430) as *mut i64) = v71;
    *((a0 as i64 + 0x438) as *mut u64) = CONCAT62(v74,CONCAT11(v73,v72));
    *((a0 as i64 + 0x440) as *mut u64) = CONCAT62(v76,v75);
    *((a0 as i64 + 0x448) as *mut u64) = CONCAT62(v79,CONCAT11(v78,v77));
    *v1 = v61;
    *((a0 as i64 + 0x408) as *mut u64) = CONCAT71(v63,v62);
    *((a0 as i64 + 0x410) as *mut u64) = CONCAT71(v65,v64);
    *((a0 as i64 + 0x418) as *mut u64) = CONCAT35(v68,CONCAT41(v67,v66));
    memcpy(v21,v4,0x1420);
    v81 = *(*a1 as *mut u64);
    v82 = *((*a1 as i64 + 8) as *mut u64);
    v83 = *(a1[1] as *mut u64);
    v84 = *((a1[1] as i64 + 8) as *mut u64);
    v85 = *(a1[2] as *mut u64);
    v86 = *((a1[2] as i64 + 8) as *mut u64);
    v87 = *(a1[3] as *mut u64);
    v54 = a5[1];
    v6._0_16_ = *(&mut a5[3] as *mut [u8; 16]);
    v145 = SUB167(v6._0_16_,9);
    v24 = SUB161(v6._0_16_,8);
    v16 = SUB168(v6._0_16_,0);
    v51 = a5[2];
    if (v51 != -1 && (v50 = *((v51 + 8) as *mut i64), *((v51 + 8) as *mut i64) = v50 + 1, v50 < 0)) {
      (*(SoftwareBreakpoint(1,0x100c6c324) as *mut *const ()))();
      return;
    }
    v88 = SUB168(v6._0_16_,8);
    v14[1] = SUB164(v6._0_16_,4);
    v14[0] = SUB164(v6._0_16_,0);
    v50 = *a5;
    v6._0_16_ = a4[0x1a2];
    v53 = a4[0x1a3];
    v145 = SUB167(v6._0_16_,9);
    v24 = SUB161(v6._0_16_,8);
    v16 = SUB168(v6._0_16_,0);
    v150 = SUB163(v53,0xd);
    v149 = SUB164(v53,9);
    v148 = SUB161(v53,8);
    v147 = SUB167(v53,1);
    v146 = SUB161(v53,0);
    v151 = *(a4[0x1a4] as *mut *mut [u8; 16]);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v50,0x109551a38);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x5428,8) as *mut ();
    if v41 != core::ptr::null_mut__ { // branch-flip
      memcpy(v41,v21,0x1458);
      *((v41 as i64 + 0x1458) as *mut u8) = v3;
      v52 = *(&mut (*a3)[8] as *mut u64);
      *((v41 as i64 + 0x1459) as *mut u64) = *(*a3 as *mut u64);
      *((v41 as i64 + 0x1461) as *mut u64) = v52;
      *((v41 as i64 + 0x1469) as *mut u8) = a3[1][0];
      *((v41 as i64 + 0x1470) as *mut i64) = v54;
      *((v41 as i64 + 0x1478) as *mut i64) = v51;
      *((v41 as i64 + 0x1480) as *mut u64) = CONCAT44(v14[1],v14[0]);
      *((v41 as i64 + 0x1488) as *mut *mut [u8; 16]) = v88;
      *((v41 as i64 + 0x1490) as *mut *mut [u8; 16]) = v16;
      *((v41 as i64 + 0x1498) as *mut u64) = CONCAT71(v145,v24);
      *((v41 as i64 + 0x14a0) as *mut u64) = CONCAT71(v147,v146);
      *((v41 as i64 + 0x14a8) as *mut u64) = CONCAT35(v150,CONCAT41(v149,v148));
      *((v41 as i64 + 0x14b0) as *mut *mut [u8; 16]) = v151;
      *((v41 as i64 + 0x14b8) as *mut u64) = v22;
      *((v41 as i64 + 0x14c0) as *mut u64) = v154;
      *((v41 as i64 + 0x14c8) as *mut u64) = v155;
      *((v41 as i64 + 0x14d0) as *mut u64) = v156;
      *((v41 as i64 + 0x1518) as *mut u64) = v161;
      *((v41 as i64 + 0x14f8) as *mut [u8; 16]) = v159._0_16_;
      *((v41 as i64 + 0x1508) as *mut [u8; 16]) = v160._0_16_;
      *((v41 as i64 + 0x14d8) as *mut [u8; 16]) = v157._0_16_;
      *((v41 as i64 + 0x14e8) as *mut [u8; 16]) = v158._0_16_;
      *((v41 as i64 + 0x5420) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v42 != core::ptr::null_mut__ {
        *v42 = v41 as u64;
        v42[1] = 0x1095478c0;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECs8hsSsqM5tuH_9delta_app(&mut v16,v50 + 0x298,v42,0x109547180,0x109551a38);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCs8hsSsqM5tuH_9delta_app(&mut v16);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a5,*(&mut a5[1] as *mut u32),*((a5 as i64 + 0xc) as *mut u32));
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x5428);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_100c6c33c:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
    v46 = v43;
    v44 = v48;
// label_100c6c360:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v44,0x10957fe08);
// label_100c6c374:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x26,0x1095468c0);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x2b,0x10956fe30);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
}