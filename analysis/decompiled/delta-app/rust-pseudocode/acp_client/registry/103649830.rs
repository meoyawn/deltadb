// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::registry::RegistryIndex>::parse
// Address: 0x103649830; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5parse(mut a0: *mut struct_11, mut a1: i64, mut a2: *mut i64) // return-dupe x4
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut i64; // x25 | x8
  let mut v3: *mut u64; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x22 | x26 | x9
  let mut v4: u64; // x19 | x2 | x23 | x8
  let mut v5: u16; // tmp
  let mut v6: i64; // x20 | x8
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x308 | stack - 0x310 | stack - 0x498 | stack - 0x4b8 | stack - 0x4c0
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x308 | stack - 0x360 | x1:x0
  let mut v9: [u8; 16]; // q0 | stack - 0x4e0 | x1
  let mut v10: *mut u64; // stack - 0x578 | stack - 0x80 | x24 | x8
  let mut v11: *mut i64; // stack - 0x318 | x20 | x21 | x8
  let mut v12: u32; // stack - 0xa0 | w8
  let mut v13: i64; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x21 | x22 | x26 | x27 | x8 | x9
  let mut v14: *mut i64; // d1 | stack - 0x2f8 | stack - 0x318 | stack - 0x370 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x1 | x10 | x20 | x23 | x27 | x8 | x9
  let mut v15: *mut i64; // d0 | stack - 0x500 | stack - 0x98 | x0 | x19 | x26
  let mut v16: [u8; 16]; // q0 | ram 0x1096f24c8 | stack - 0x530 | x19 | x21 | x22 | x9
  let mut v17: i64; // stack - 0x4a8
  let mut v18: [u8; 280]; // stack - 0x1b8
  let mut v19: u64; // d0 | stack - 0x2d0
  let mut v20: i64; // stack - 0x548 | x8
  let mut v21: i32; // w0
  let mut v22: *mut struct_12; // x0 | x20
  let mut v23: *mut i64; // stack - 0x598 | stack - 0x98 | x0 | x21 | x9
  let mut v24: u64; // stack - 0x528 | x19 | x2
  let mut v25: u64; // stack - 0x560 | x19 | x20 | x24 | x8
  let mut v26: *mut i64; // stack - 0x2f8 | x21 | x25 | x8
  let mut v27: u64; // x19 | x9
  let mut v28: *mut i64; // x21
  let mut v29: *mut i64; // stack - 0x78 | x19 | x21 | x22
  let mut v30: *mut i64; // stack - 0x2f8 | stack - 0x318 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x10 | x22 | x23 | x27
  let mut v31: *mut u64; // stack - 0x568 | stack - 0x578 | stack - 0x80 | x21 | x24 | x8
  let mut v32: *mut u64; // stack - 0x568 | x21 | x24
  let mut v33: i64; // stack - 0x538 | x19 | x24
  let mut v34: *mut i64; // d0 | stack - 0x4d8 | stack - 0x500 | stack - 0x98 | x0 | x19 | x26 | x8
  let mut v35: i64; // q0 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x90 | x1 | x27
  let mut v36: *mut i64; // x22 | x28
  let mut v37: i64; // d0 | q1 | ram 0x1096f24e0 | stack - 0x518 | stack - 0x580 | x1 | x20 | x8 | x9
  let mut v38: i64; // d0 | stack - 0x518 | stack - 0x5a0 | stack - 0x90 | x1 | x10 | x20 | x8
  let mut v39: i64; // d0 | stack - 0x588 | stack - 0x88 | x8
  let mut v40: i64; // stack - 0x540 | x8
  let mut v41: i64; // stack - 0x538 | x19 | x8
  let mut v42: u64; // d1 | ram 0x1096f24d8 | stack - 0x520
  let mut v43: i64; // q1 | ram 0x1096f24e0 | stack - 0x518 | x20
  let mut v44: i64; // stack - 0x510 | x0 | x8
  let mut v45: i64; // stack - 0x508 | x1
  let mut v46: i64; // q0 | stack - 0x4f8 | stack - 0x90 | x27
  let mut v47: i64; // stack - 0x4f0 | stack - 0x88 | x8
  let mut v48: i64; // stack - 0x4d0 | stack - 0x90 | x8 | x9
  let mut v49: i64; // d0 | stack - 0x310 | stack - 0x4c0
  let mut v50: i64; // q0 | stack - 0x308 | stack - 0x4b8
  let mut v51: i64; // stack - 0x4b0 | x8
  let mut v52: *mut i64; // stack - 0x318 | stack - 0x4a0 | x20 | x8
  let mut v53: i64; // stack - 0x488 | stack - 0x4b0 | x8
  let mut v54: *mut i64; // stack - 0x2f8 | stack - 0x480 | x21
  let mut v55: i64; // d0 | stack - 0x2f0 | stack - 0x478
  let mut v56: i64; // q0 | stack - 0x2e8 | stack - 0x470
  let mut v57: i64; // d1 | stack - 0x2e0 | stack - 0x468
  let mut v58: i64; // q1 | stack - 0x2d8 | stack - 0x460
  let mut v59: u64; // d0 | stack - 0x2d0 | stack - 0x458
  let mut v60: u64; // q0 | stack - 0x2c8 | stack - 0x450
  let mut v61: u64; // d1 | stack - 0x2c0 | stack - 0x448
  let mut v62: u64; // q1 | stack - 0x2b8 | stack - 0x440
  let mut v63: [u8; 16]; // q1 | stack - 0x2b0 | stack - 0x438
  let mut v64: [u8; 16]; // q0 | stack - 0x2a0 | stack - 0x428
  let mut v65: u64; // d1 | stack - 0x290 | stack - 0x418
  let mut v66: u64; // q1 | stack - 0x288 | stack - 0x410
  let mut v67: u64; // d0 | stack - 0x280 | stack - 0x408
  let mut v68: u64; // q0 | stack - 0x278 | stack - 0x400
  let mut v69: u64; // d0 | stack - 0x270 | stack - 0x3f8
  let mut v70: u64; // q0 | stack - 0x268 | stack - 0x3f0
  let mut v71: u64; // d1 | stack - 0x260 | stack - 0x3e8
  let mut v72: u64; // q1 | stack - 0x258 | stack - 0x3e0
  let mut v73: u64; // d1 | stack - 0x250 | stack - 0x3d8
  let mut v74: u64; // q1 | stack - 0x248 | stack - 0x3d0
  let mut v75: u64; // d0 | stack - 0x240 | stack - 0x3c8
  let mut v76: u64; // q0 | stack - 0x238 | stack - 0x3c0
  let mut v77: u64; // d0 | stack - 0x230 | stack - 0x3b8
  let mut v78: u64; // q0 | stack - 0x228 | stack - 0x3b0
  let mut v79: u64; // d1 | stack - 0x220 | stack - 0x3a8
  let mut v80: u64; // q1 | stack - 0x218 | stack - 0x3a0
  let mut v81: u64; // d1 | stack - 0x210 | stack - 0x398
  let mut v82: u64; // q1 | stack - 0x208 | stack - 0x390
  let mut v83: u64; // d0 | stack - 0x200 | stack - 0x388
  let mut v84: u64; // q0 | stack - 0x1f8 | stack - 0x380
  let mut v85: u64; // stack - 0x1f0 | stack - 0x378 | x8
  let mut v86: *mut i64; // d1 | stack - 0x318 | stack - 0x370
  let mut v87: i64; // q1 | stack - 0x310 | stack - 0x368
  let mut v88: i64; // d0 | stack - 0x308 | stack - 0x360
  let mut v89: i64; // q0 | stack - 0x358
  let mut v90: *mut i64; // d0 | d1 | stack - 0x2f8 | stack - 0x350
  let mut v91: i64; // q0 | q1 | stack - 0x2f0 | stack - 0x348
  let mut v92: i64; // d1 | d2 | stack - 0x2e8 | stack - 0x340
  let mut v93: i64; // q1 | q2 | stack - 0x2e0 | stack - 0x338
  let mut v94: i64; // stack - 0x2d8 | stack - 0x330 | x8 | x9
  let mut v95: i64; // d0 | q1 | stack - 0x310 | stack - 0x368
  let mut v96: i64; // d0 | q0 | stack - 0x308 | stack - 0x360
  let mut v97: i64; // q0 | stack - 0x300 | stack - 0x320 | stack - 0x358 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x22 | x26 | x8 | x9
  let mut v98: *mut i64; // d0 | d1 | stack - 0x2f8 | stack - 0x318 | stack - 0x350 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x1 | x10 | x21 | x23 | x27 | x9
  let mut v99: i64; // d0 | q0 | q1 | stack - 0x2f0 | stack - 0x348
  let mut v100: i64; // d1 | d2 | q0 | stack - 0x2e8 | stack - 0x340
  let mut v101: i64; // d1 | q1 | q2 | stack - 0x2e0 | stack - 0x338
  let mut v102: i64; // q1 | stack - 0x2d8 | stack - 0x330 | x8
  let mut v103: u64; // q0 | stack - 0x2c8
  let mut v104: u64; // d1 | stack - 0x2c0
  let mut v105: u64; // q1 | stack - 0x2b8
  let mut v106: [u8; 16]; // q1 | stack - 0x2b0
  let mut v107: [u8; 16]; // q0 | stack - 0x2a0
  let mut v108: u64; // d1 | stack - 0x290
  let mut v109: u64; // q1 | stack - 0x288
  let mut v110: u64; // d0 | stack - 0x280
  let mut v111: u64; // q0 | stack - 0x278
  let mut v112: u64; // d0 | stack - 0x270
  let mut v113: u64; // q0 | stack - 0x268
  let mut v114: u64; // d1 | stack - 0x260
  let mut v115: u64; // q1 | stack - 0x258
  let mut v116: u64; // d1 | stack - 0x250
  let mut v117: u64; // q1 | stack - 0x248
  let mut v118: u64; // d0 | stack - 0x240
  let mut v119: u64; // q0 | stack - 0x238
  let mut v120: u64; // d0 | stack - 0x230
  let mut v121: u64; // q0 | stack - 0x228
  let mut v122: u64; // d1 | stack - 0x220
  let mut v123: u64; // q1 | stack - 0x218
  let mut v124: u64; // d1 | stack - 0x210
  let mut v125: u64; // q1 | stack - 0x208
  let mut v126: u64; // d0 | stack - 0x200
  let mut v127: u64; // q0 | stack - 0x1f8
  let mut v128: u64; // stack - 0x1f0 | x8
  let mut v129: u32; // stack - 0x9c
  let mut v130: *mut i64; // d0 | stack - 0x2f8 | stack - 0x318 | stack - 0x4d8 | stack - 0x500 | stack - 0x558 | stack - 0x598 | stack - 0x78 | stack - 0x98 | x0 | x10 | x19 | x23 | x26 | x27 | x9
  let mut v131: i64; // q0 | stack - 0x4f8 | stack - 0x5a0 | stack - 0x90 | x10 | x27 | x8
  let mut v132: i64; // stack - 0x588 | stack - 0x88 | x8
  let mut v133: *mut u64; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x578 | stack - 0x80 | stack - 0xa0 | x22 | x24 | x26 | x8 | x9
  let mut v134: *mut i64; // stack - 0x2f8 | stack - 0x318 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x10 | x19 | x23 | x27
  
  v96 = 0;
  v95 = 0;
  v13 = a1 as *mut u64;
  v14 = a2;
  v97 = a1 as *mut u64;
  v98 = a2;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNvMNtCslNuI3ivjBNK_10acp_client8registryNtB18_13RegistryIndex5parse8RawIndexEB1a_(&mut v12,&mut v13);
  v23 = v130;
  v37 = CONCAT44(v129,v12);
  if v37 == -1 {
    (*a0).field_0x0 = -0x7ffffffffffffffb;
    *((*a0).field_0x8 as *mut *mut i64) = v130;
    return;
  }
  v29 = v134;
  v10 = v133;
  v39 = v132;
  v38 = v131;
  v20 = 0;
  v40 = 8;
  v41 = 0;
  v22 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v22).field_0x10 != 0x1 { // branch-flip
    v8._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v45 = SUB168(v8._0_16_,8);
    v44 = SUB168(v8._0_16_,0);
    (*v22).field_0x8 = v45;
    (*v22).field_0x10 = 1;
  }
  else {
    v44 = (*v22).field_0x0;
    v45 = (*v22).field_0x8;
  }
  (*v22).field_0x0 = v44 + 1;
  v16._0_16_ = dat_1096f24c8;
  v42 = dat_1096f24d8;
  v43 = dat_1096f24e0;
  if v29 != core::ptr::null_mut__ {
    v25 = v29 as i64 * 0x10;
    v36 = &mut v10[3];
    v31 = v10;
    loop {
      v25 -= 0x10;
      v32 = &mut v31[2];
      v3 = *v31 as *mut u64;
      v30 = v31[1] as *mut i64;
      v95 = 0;
      v96 = 0;
      v13 = v3;
      v14 = v30;
      v97 = v3;
      v98 = v30;
      __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadINtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map8BTreeMapNtNtB1c_6string6StringRNtNtB4_3raw8RawValueEECslNuI3ivjBNK_10acp_client(&mut v12,&mut v13);
      if v12 & 1 != 0 { // branch-flip
        v34 = v130;
        if *v130 != 1 { // branch-flip
          if (*v130 == 0 && (v130[2] != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130[1],v130[2],1);
          }
        }
        else {
          v27 = v130[1] & 3;
          if 2 <= v27 - 2 && v27 != 0 {
            v14 = (v130[1] - 1) as *mut i64;
            v13 = CONCAT71(v13._1_7_,3) as i64;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v14);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x28,8);
      }
      else {
        v15 = v130;
        v46 = v131;
        v47 = v132;
        if v130 != core::ptr::null_mut__ {
          v34 = v130;
          v35 = v131;
          loop {
            v5 = *((v34 as i64 + 0x1c2) as *mut u16);
            v33 = v5 as u64 * 0x18;
            v27 = 0xffffffffffffffff;
            v26 = &mut v34[0x17];
            v11 = &mut v34[-1];
            loop {
              v28 = v11;
              v4 = v5 as u64;
              if v33 == 0 {
                /* kuna: unstructured goto to label_103649a60 */ panic!("kuna: unstructured goto to label_103649a60");
              }
              v2 = &mut v26[3];
              v4 = v26[2];
              v6 = 2 - v4;
              if 3 <= v4 || v6 == 0 {
                v4 = 2;
              }
              v21 = memcmp(_idNpmDistributionpackageargsenv_,v26[1] as *mut (),v4);
              if v21 != 0 {
                v6 = v21 as i64;
              }
              v1 = 0 < v6;
              if v6 <= -1 {
                v1 = 0xff;
              }
              v11 = &mut v28[2];
              v27 += 1;
              v33 -= 0x18;
              v26 = v2;
              if !(v1 == 0x1) {
                break;
              }
            }
            v4 = v27;
            if v1 == b'\0' {
              break;
            }
// label_103649a60:
            if v35 == 0 {
              /* kuna: unstructured goto to label_103649b98 */ panic!("kuna: unstructured goto to label_103649b98");
            }
            v34 = v34[v4 + 0x39] as *mut i64;
            v35 -= 1;
          }
          v13 = v28[1] as i64;
          v14 = *v11 as *mut i64;
          v95 = 0;
          v96 = 0;
          v97 = v13;
          v98 = v14;
          __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCshxvaOLs88l5_5alloc6string6StringECslNuI3ivjBNK_10acp_client(&mut v12,&mut v13);
          v34 = v130;
          if CONCAT44(v129,v12) != -1 { // branch-flip
            v35 = CONCAT44(v129,v12);
            v9._8_8_ = v130 as u64;
            v9._0_8_ = v35;
            v48 = v131;
            if (v131 == 10 && (s_107eb75ec._372_8_ == *v130 && s_107eb75ec._380_2_ == *(&mut v130[1] as *mut i16))) {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,v9);
              if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCslNuI3ivjBNK_10acp_client(v16,&mut v13) & 1 != 0 { // branch-flip
                *&mut (*a0).field_0x8 = v9._0_16_;
                (*a0).field_0x18 = v48;
                (*a0).field_0x0 = -0x7ffffffffffffff5;
              }
              else {
                v129 = ((v3 as u64) >> 0x20) as u32;
                v12 = v3 as u32;
                v131 = 0;
                v132 = 0;
                v130 = v30;
                v133 = v3;
                v134 = v30;
                __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCslNuI3ivjBNK_10acp_client8registry13RegistryAgentEB17_(&mut v13,&mut v12);
                v35 = v13 as i64;
                if v13 != 0xffffffffffffffff as *mut u64 { // branch-flip
                  v26 = v98;
                  v11 = v14;
                  v49 = v95;
                  v50 = v96;
                  v51 = v97 as i64;
                  v55 = v99;
                  v56 = v100;
                  v57 = v101;
                  v58 = v102;
                  v65 = v108;
                  v66 = v109;
                  v67 = v110;
                  v68 = v111;
                  v73 = v116;
                  v74 = v117;
                  v75 = v118;
                  v76 = v119;
                  v69 = v112;
                  v70 = v113;
                  v71 = v114;
                  v72 = v115;
                  v85 = v128;
                  v81 = v124;
                  v82 = v125;
                  v83 = v126;
                  v84 = v127;
                  v77 = v120;
                  v78 = v121;
                  v79 = v122;
                  v80 = v123;
                  v59 = v19;
                  v60 = v103;
                  v61 = v104;
                  v62 = v105;
                  v63._0_16_ = v106._0_16_;
                  v64._0_16_ = v107._0_16_;
                  if v9._0_8_ != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v9._0_8_,1);
                  }
                  v7._8_8_ = v50;
                  v7._0_8_ = v49;
                  v53 = v51;
                  v17 = v35;
                  v52 = v11;
                  v54 = v26;
                  __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry(&mut v13,&mut v17);
                  v35 = v13 as i64;
                  v90 = v98;
                  v91 = v99;
                  v92 = v100;
                  v93 = v101;
                  v94 = v102;
                  v86 = v14;
                  v87 = v95;
                  v88 = v96;
                  v89 = v97 as i64;
                  if v13 != 0xffffffffffffffff as *mut u64 {
                    memcpy(v18,&mut v19,0x118);
                    v33 = v41;
                    if v41 == v20 {
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCslNuI3ivjBNK_10acp_client9allowlist15AgentDefinitionE8grow_oneBQ_(&mut v20);
                    }
                    v34 = (v40 + v33 * 0x168) as *mut i64;
                    *v34 = v35;
                    v34[3] = v88;
                    v34[4] = v89;
                    v34[5] = v90 as i64;
                    v34[6] = v91;
                    v34[7] = v92;
                    v34[8] = v93;
                    v34[9] = v94;
                    v34[1] = v86 as i64;
                    v34[2] = v87;
                    memcpy(&mut v34[10],v18,0x118);
                    v41 = v33 + 1;
                    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v15);
                    /* kuna: unstructured goto to label_103649d68 */ panic!("kuna: unstructured goto to label_103649d68");
                  }
                  *((*a0).field_0x20 as *mut *mut i64) = v98;
                  (*a0).field_0x28 = v99;
                  (*a0).field_0x30 = v100;
                  (*a0).field_0x38 = v101;
                  (*a0).field_0x40 = v102;
                  v8._8_8_ = v97 as u64;
                  v8._0_8_ = v96;
                  (*a0).field_0x0 = v14 as i64;
                  *((*a0).field_0x8 as *mut i64) = v95;
                  *(&mut (*a0).field_0x8[8] as *mut [u8; 16]) = v8._0_16_;
                }
                else {
                  *&mut (*a0).field_0x8 = v9._0_16_;
                  (*a0).field_0x0 = -0x7ffffffffffffff8;
                  (*a0).field_0x18 = v48;
                  *((*a0).field_0x20 as *mut *mut i64) = v14;
                }
              }
              __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v15);
              if v30 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v30,1);
              }
              if &mut v10[v29 as i64 * 2] != v32 {
                v25 >>= 4;
                loop {
                  if *v36 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36[-1],*v36,1);
                  }
                  v36 = &mut v36[2];
                  v25 -= 1;
                  if !(v25 != 0) {
                    break;
                  }
                }
              }
              if v39 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v39 << 4,8);
              }
              v24 = v16._8_8_;
              if v16._8_8_ != 0 {
                if v43 != 0 {
                  v36 = (v16._0_8_ + 8) as *mut i64;
                  v38 = *(v16._0_8_ as *mut i64);
                  v25 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
                  v29 = v16._0_8_ as *mut i64;
                  v38 = v43;
                  loop {
                    while v25 == 0 {
                      v30 = &mut v36[1];
                      v39 = *v36;
                      v29 = &mut v29[-0x18];
                      v25 = CONCAT17(-(0 <= v39),CONCAT16(-(b'\0' <= (((v39 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v39 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v39 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v39 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v39 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v39 as u64) >> 8) as u8)),-(b'\0' <= (v39 as u8))))))))) & 0x8080808080808080;
                      v36 = v30;
                    }
                    v27 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
                    v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
                    v21 = ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) as i32;
                    if v29[-v21 as i64 * 3 + -3] != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29[-v21 as i64 * 3 + -2],v29[-v21 as i64 * 3 + -3],1);
                    }
                    v25 = v25 - 1 & v25;
                    v38 -= 1;
                    if !(v38 != 0) {
                      break;
                    }
                  }
                }
                v38 = v24 * 0x19 + 0x21;
                if v38 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16._0_8_ + v24 * -0x18 + -0x18,v38,8);
                }
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCslNuI3ivjBNK_10acp_client9allowlist15AgentDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v20);
              if v20 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v20 * 0x168,8);
              }
              if v37 == 0 {
                return;
              }
              v24 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v37,v24); // return-dupe
              return;
            }
            if v35 == 0 {
              /* kuna: unstructured goto to label_103649b98 */ panic!("kuna: unstructured goto to label_103649b98");
            }
            v24 = 1;
          }
          else {
            if *v130 != 1 { // branch-flip
              if (*v130 == 0 && (v130[2] != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130[1],v130[2],1);
              }
            }
            else {
              v27 = v130[1] & 3;
              if 2 <= v27 - 2 && v27 != 0 {
                v14 = (v130[1] - 1) as *mut i64;
                v13 = CONCAT71(v13._1_7_,3) as i64;
                __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v14);
              }
            }
            v35 = 0x28;
            v24 = 8;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v35,v24);
        }
// label_103649b98:
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v15);
      }
// label_103649d68:
      if v30 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v30,1);
      }
      v36 = &mut v36[2];
      v31 = v32;
      if !(v32 != &mut v10[v29 as i64 * 2]) {
        break;
      }
    }
  }
  if v39 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v39 << 4,8);
  }
  (*a0).field_0x20[0] = v20 as u8;
  (*a0).field_0x20[1] = ((v20 as u64) >> 8) as u8;
  (*a0).field_0x20[2] = ((v20 as u64) >> 0x10) as u8;
  (*a0).field_0x20[3] = ((v20 as u64) >> 0x18) as u8;
  (*a0).field_0x20[4] = ((v20 as u64) >> 0x20) as u8;
  (*a0).field_0x20[5] = ((v20 as u64) >> 0x28) as u8;
  (*a0).field_0x20[6] = ((v20 as u64) >> 0x30) as u8;
  (*a0).field_0x20[7] = ((v20 as u64) >> 0x38) as u8;
  (*a0).field_0x28 = v40;
  (*a0).field_0x30 = v41;
  *(&mut (*a0).field_0x8[8] as *mut *mut i64) = v23;
  (*a0).field_0x18 = v38;
  (*a0).field_0x0 = -1;
  *((*a0).field_0x8 as *mut i64) = v37;
  v24 = v16._8_8_;
  if v16._8_8_ == 0 {
    return;
  }
  if v43 != 0 {
    v29 = (v16._0_8_ + 8) as *mut i64;
    v37 = *(v16._0_8_ as *mut i64);
    v25 = CONCAT17(-(0 <= v37),CONCAT16(-(b'\0' <= (((v37 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v37 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v37 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v37 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v37 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v37 as u64) >> 8) as u8)),-(b'\0' <= (v37 as u8))))))))) & 0x8080808080808080;
    v23 = v16._0_8_ as *mut i64;
    v37 = v43;
    loop {
      while v25 == 0 {
        v36 = &mut v29[1];
        v38 = *v29;
        v23 = &mut v23[-0x18];
        v25 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
        v29 = v36;
      }
      v27 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
      v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
      v21 = ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) as i32;
      if v23[-v21 as i64 * 3 + -3] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[-v21 as i64 * 3 + -2],v23[-v21 as i64 * 3 + -3],1);
      }
      v25 = v25 - 1 & v25;
      v37 -= 1;
      if !(v37 != 0) {
        break;
      }
    }
  }
  v37 = v24 * 0x19 + 0x21;
  if v37 == 0 {
    return;
  }
  v23 = (v16._0_8_ + v24 * -0x18 + -0x18) as *mut i64;
  v24 = 8;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v37,v24);
  return;
}
