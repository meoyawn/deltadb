// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10509c87c
// Symbol: __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient18fork_from_metadataNtCsd3o7nXBhynO_6thread10ThreadDataEB1g_
// Demangled: <deltadb::client::LocalClient>::fork_from_metadata::<thread::ThreadData>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient18fork_from_metadataNtCsd3o7nXBhynO_6thread10ThreadDataEB1g_(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut (), mut a3: *mut i64)
{
  let mut v1: *mut i64; // stack - 0x9f0 | stack - 0xad8 | x2 | x20 | x25
  let mut v2: u32; // w19
  let mut v3: u32; // s0 | w14
  let mut v4: u64; // tmp
  let mut v5: *mut u8; // tmp
  let mut v6: [u8; 16]; // q1 | stack - 0x9e0
  let mut v7: [u8; 16]; // d1 | q0 | q1 | stack - 0xac0 | stack - 0xac8 | stack - 0xb38 | stack - 0xb40
  let mut v8: [u8; 16]; // q0 | stack - 0x9f0 | stack - 0xb17 | stack - 0xb18
  let mut v9: [u8; 16]; // q1 | stack - 0x9e0 | stack - 0xb03 | stack - 0xb07 | stack - 0xb08 | stack - 0xb0f | stack - 0xb10
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x9d8 | stack - 0x9df | stack - 0x9e0 | stack - 0x9e4 | stack - 0x9e7 | stack - 0xa60 | stack - 0xaa3 | stack - 0xaa7 | stack - 0xaa8 | stack - 0xc70 | stack - 0xc78 | w9 | x2 | x3 | x8 | x9
  let mut v11: [u8; 16]; // q1 | stack - 0x9c8 | stack - 0x9cf | stack - 0x9d0 | stack - 0x9d7 | stack - 0xa50 | stack - 0xa93 | stack - 0xa97 | stack - 0xa9b | stack - 0xa9f | stack - 0xaa0
  let mut v12: [u8; 16]; // q0 | stack - 0x9e4 | stack - 0x9e8 | stack - 0x9f0 | stack - 0xaa7 | stack - 0xb17 | x1:x0
  let mut v13: [u8; 16]; // q0 | q1 | q2 | ram 0x1098aa0b8 | stack - 0xc20
  let mut v14: [u8; 16]; // q0 | q1 | ram 0x1098aa0c8 | stack - 0xc30
  let mut v15: u8; // stack - 0x9e0
  let mut v16: [u8; 7]; // stack - 0x9df
  let mut v17: [u8; 7]; // stack - 0x9df
  let mut v18: [u8; 16]; // q0 | stack - 0xc08
  let mut v19: u32; // stack - 0x9e8 | w21 | w9
  let mut v20: *mut i64; // d0 | d1 | stack - 0x9f0 | stack - 0xb20 | x0 | x10 | x20 | x22 | x23 | x8
  let mut v21: [*mut i64; 2]; // stack - 0xbd0 | x22 | x3
  let mut v22: [u8; 16]; // q0 | stack - 0xbe0
  let mut v23: [u8; 16]; // stack - 0xbb0
  let mut v24: i64; // stack - 0xb80 | stack - 0xc50 | x8
  let mut v25: i64; // stack - 0xb68 | stack - 0xc60 | x14 | x20 | x6
  let mut v26: *mut i64; // d0 | stack - 0xad8 | x12 | x2 | x25 | x8
  let mut v27: u8; // stack - 0x9d0
  let mut v28: u8; // stack - 0x9b0
  let mut v29: *mut i64; // d1 | stack - 0x9f0 | stack - 0xab0 | stack - 0xb20 | x12 | x8 | x9
  let mut v30: *mut i64; // d1 | stack - 0x9f0 | stack - 0xab0 | x8 | x9
  let mut v31: *mut u64; // stack - 0xb88 | x0 | x22 | x8
  let mut v32: [u8; 5]; // stack - 0xaa7 | stack - 0xaa8 | w10 | w11 | w14 | w16 | w2 | w8
  let mut v33: *mut i64; // stack - 0x990 | stack - 0xad0 | stack - 0xb20 | x0 | x10 | x11 | x14 | x16 | x22 | x26 | x3 | x8
  let mut v34: *mut u64; // stack - 0xb88 | x0 | x22
  let mut v35: u64; // d1 | stack - 0x988 | stack - 0xa01 | stack - 0xa60 | stack - 0xc70 | x0 | x19 | x2 | x9
  let mut v36: u64; // x0 | x11
  let mut v37: u8; // b0 | b1 | d0 | h0 | h1 | s0 | w1 | w16
  let mut v38: *mut u64; // x1 | x24
  let mut v39: i64; // x15 | x2
  let mut v40: *mut i64; // x14 | x3 | x8
  let mut v41: u64; // stack - 0x988 | stack - 0x9e8 | stack - 0xa98 | stack - 0xb08 | x10 | x11 | x12 | x13 | x14 | x21 | x24 | x8
  let mut v42: *mut i64; // x8
  let mut v43: u64; // stack - 0x9e8 | x10 | x12 | x14 | x15 | x17 | x24 | x9
  let mut v44: u64; // d0 | x10 | x13 | x14 | x9
  let mut v45: u32; // w10 | w11
  let mut v46: u32; // stack - 0xa9b | w11
  let mut v47: u32; // w11
  let mut v48: *mut i64; // x11 | x16 | x3
  let mut v49: u8; // b0 | d0 | h0 | s0 | stack - 0xaa8 | stack - 0xb18 | w10 | w13 | w14 | w16 | w2 | w8
  let mut v50: *mut u64; // x10 | x11 | x13
  let mut v51: u64; // d0 | d2 | x0 | x1 | x10 | x14 | x15 | x16 | x9
  let mut v52: u64; // x16
  let mut v53: i64; // d0 | tmp_ldxn | x0 | x11 | x12 | x14 | x15 | x19 | x20 | x24 | x8
  let mut v54: *mut i64; // stack - 0xc10 | x20 | x8 | x9
  let mut v55: u8; // stack - 0x9e0 | stack - 0x9e8 | w21
  let mut v56: *mut u64; // stack - 0xb60 | stack - 0xb78 | stack - 0xc50 | x15 | x19 | x20 | x23 | x25 | x28 | x5
  let mut v57: *mut i64; // stack - 0x9d0 | stack - 0xc48 | x24 | x8 | x9
  let mut v58: i64; // d0 | x1 | x10 | x11 | x13 | x14 | x16 | x17
  let mut v59: i64; // d0 | stack - 0x9d8 | stack - 0xc50 | tmp_ldxn | x10 | x13 | x15 | x8 | x9
  let mut v60: [u8; 16]; // d0 | q0
  let mut v61: u8; // h0 | w8
  let mut v62: u8; // s0
  let mut v63: u8; // s0
  let mut v64: [u8; 16]; // d1 | q1
  let mut v65: u8; // h1 | s1
  let mut v66: u8; // s1
  let mut v67: u8; // d1 | s1
  let mut v68: u8; // d1
  let mut v69: u8; // d1
  let mut v70: u8; // d1
  let mut v71: u8; // d1
  let mut v72: i64; // d0 | stack - 0xc30
  let mut v73: i64; // q0 | stack - 0xc28
  let mut v74: [u8; 16]; // q1 | stack - 0xbf8
  let mut v75: u64; // stack - 0xbe8 | x8
  let mut v76: [u8; 16]; // q1 | stack - 0xbc0
  let mut v77: [u8; 16]; // q1 | stack - 0xba0 | stack - 0xbc0
  let mut v78: *mut u64; // stack - 0xb78 | x20 | x23 | x28
  let mut v79: i64; // stack - 0xb70 | x8
  let mut v80: *mut u64; // stack - 0xb60 | stack - 0xc50 | x15 | x19 | x25 | x5
  let mut v81: i64; // stack - 0xb58 | x8
  let mut v82: *mut i64; // d0 | stack - 0xad8 | stack - 0xb50
  let mut v83: *mut i64; // q0 | stack - 0xad0 | stack - 0xb48
  let mut v84: u64; // d1 | stack - 0xac8 | stack - 0xb40
  let mut v85: u64; // q1 | stack - 0xac0 | stack - 0xb38
  let mut v86: u64; // stack - 0xab8 | stack - 0xb30 | x8 | x9
  let mut v87: u8; // stack - 0xaa8 | stack - 0xb18 | w11 | w8
  let mut v88: [u8; 7]; // stack - 0xb17
  let mut v89: u8; // stack - 0xaa0 | stack - 0xb10
  let mut v90: [u8; 7]; // stack - 0xb0f
  let mut v91: u8; // stack - 0xa98 | stack - 0xb08
  let mut v92: u32; // stack - 0xa97 | stack - 0xb07 | w3
  let mut v93: [u8; 3]; // stack - 0xa93 | stack - 0xb03
  let mut v94: u64; // d0 | stack - 0xa90 | stack - 0xb00
  let mut v95: u64; // q0 | stack - 0xa88 | stack - 0xaf8
  let mut v96: u64; // d1 | stack - 0xa80 | stack - 0xaf0
  let mut v97: u64; // q1 | stack - 0xa78 | stack - 0xae8
  let mut v98: u64; // stack - 0xa70 | stack - 0xae0 | x8
  let mut v99: *mut i64; // q0 | stack - 0xa60 | stack - 0xad0 | x26 | x3
  let mut v100: u64; // d1 | stack - 0xac8
  let mut v101: u64; // q1 | stack - 0xac0
  let mut v102: u64; // stack - 0xab8 | x8
  let mut v103: u32; // stack - 0xaa0 | stack - 0xaa3 | w11
  let mut v104: u32; // stack - 0xa9f | w11
  let mut v105: u32; // stack - 0xa9b | w11
  let mut v106: u32; // stack - 0xa97 | w3 | w7
  let mut v107: [u8; 3]; // stack - 0xa93
  let mut v108: u64; // d0 | stack - 0xa90
  let mut v109: u64; // q0 | stack - 0xa88
  let mut v110: u64; // d1 | stack - 0xa80
  let mut v111: u64; // q1 | stack - 0xa78
  let mut v112: u64; // stack - 0xa70 | x8
  let mut v113: u64; // d1 | stack - 0xa40
  let mut v114: u64; // q1 | stack - 0xa38
  let mut v115: u64; // d0 | stack - 0xa30
  let mut v116: u64; // q0 | stack - 0xa28
  let mut v117: u64; // d0 | stack - 0xa20
  let mut v118: u64; // q0 | stack - 0xa18
  let mut v119: u64; // d2 | stack - 0xa10
  let mut v120: [u8; 7]; // stack - 0xa08
  let mut v121: u8; // stack - 0x988 | stack - 0xa01
  let mut v122: [u8; 7]; // stack - 0x987 | stack - 0xa00
  let mut v123: u32; // stack - 0x9e4 | stack - 0xa5d | w8 | w9
  let mut v124: u8; // stack - 0x9e0 | stack - 0xaa0 | stack - 0xb10
  let mut v125: [u8; 7]; // stack - 0x9df | stack - 0xb0f
  let mut v126: u8; // stack - 0x9d8 | stack - 0xb08
  let mut v127: [u8; 7]; // stack - 0x9d7
  let mut v128: [u8; 7]; // stack - 0x9cf
  let mut v129: u8; // stack - 0x9c8
  let mut v130: [u8; 7]; // stack - 0x9c7
  let mut v131: u8; // stack - 0x9c0
  let mut v132: [u8; 7]; // stack - 0x9bf
  let mut v133: u8; // stack - 0x9b8
  let mut v134: [u8; 7]; // stack - 0x9b7
  let mut v135: [u8; 7]; // stack - 0x9af
  let mut v136: u8; // stack - 0x9a8
  let mut v137: [u8; 7]; // stack - 0x9a7
  let mut v138: u8; // stack - 0x9a0
  let mut v139: [u8; 7]; // stack - 0x99f
  let mut v140: u8; // stack - 0x998
  let mut v141: [u8; 6]; // stack - 0x997
  let mut v142: u8; // stack - 0x988 | stack - 0x991 | stack - 0xa01
  let mut v143: u8; // stack - 0x990
  let mut v144: [u8; 6]; // stack - 0x98f
  let mut v145: u8; // stack - 0x989
  let mut v146: u8; // stack - 0x988
  let mut v147: [u8; 7]; // stack - 0x987 | stack - 0xa00
  let mut v148: *mut i64; // stack - 0x980 | x10
  let mut v149: i64; // stack - 0x978 | x9
  let mut v150: u64; // stack - 0x970 | x8
  
  v53 = *((a2 as i64 + 0x980) as *mut i64);
  if 0x7fffffffffffffff <= *((v53 + 0x10) as *mut u64) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aada0);
// label_10509df98:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aac98);
// label_10509dfa4:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa058);
// label_10509dfb0:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa070);
// label_10509dfbc:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa088);
// label_10509dfc8:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa0a0);
  }
  else {
    *((v53 + 0x10) as *mut u64) = *((v53 + 0x10) as *mut u64) + 1;
    __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,v53 + 0x280);
    *((v53 + 0x10) as *mut i64) = *((v53 + 0x10) as *mut i64) + -1;
    v54 = *a1 as *mut i64;
    v33 = __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion13max_timestamp(v18) as *mut i64;
    __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client8actor_id(&mut v19 as i64 + 1,&mut v54[2]);
    v20 = v33;
    v19 = CONCAT31(v19._1_3_,1);
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock7observe(&mut v54[0xa7],&mut v20);
    if 0x7fffffffffffffff <= *((*((a2 as i64 + 0x980) as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_10509df98 */ panic!("kuna: unstructured goto to label_10509df98");
    }
    v22._0_16_ = *((*((a2 as i64 + 0x980) as *mut i64) + 0x460) as *mut [u8; 16]);
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock4next(v21,&mut v54[0xa7]);
    v77._0_16_ = v76._0_16_;
    if 0x7fffffffffffffff <= *((*((a2 as i64 + 0x980) as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_10509dfa4 */ panic!("kuna: unstructured goto to label_10509dfa4");
    }
    v2 = *((*((a2 as i64 + 0x980) as *mut i64) + 0x2a8) as *mut u32);
    v34 = __RNvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB6_11LocalClient14track_timeline(a1,v22,v23,v21[0],__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client25supported_history_version(&mut v54[2]),0) as *mut u64;
    v31 = v34;
    v41 = *v34;
    *v34 = v41 + 1;
    if 0xffffffffffffffff <= v41 {
      (*(SoftwareBreakpoint(1,0x10509df8c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v53 = *((a2 as i64 + 0x980) as *mut i64);
    if 0x7fffffffffffffff <= *((v53 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_10509dfb0 */ panic!("kuna: unstructured goto to label_10509dfb0");
    }
    *((v53 + 0x10) as *mut u64) = *((v53 + 0x10) as *mut u64) + 1;
    v20 = *((v53 + 0x2b0) as *mut *mut i64);
    v59 = v20 as i64 + *((v53 + 0x2b8) as *mut i64) + 1;
    v58 = *v20;
    v41 = CONCAT17(-(0 <= v58),CONCAT16(-(b'\0' <= (((v58 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v58 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v58 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v58 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v58 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v58 as u64) >> 8) as u8)),-(b'\0' <= (v58 as u8))))))))) & 0x8080808080808080;
    v123 = (v41 >> 0x20) as u32;
    v19 = v41 as u32;
    v125 = ((&mut v20[1] as u64) >> 8) as [u8; 7];
    v124 = SUB81(&mut v20[1],0);
    v127 = ((v59 as u64) >> 8) as [u8; 7];
    v126 = v59 as u8;
    v128 = ((*((v53 + 0x2c8) as *mut u64) as u64) >> 8) as [u8; 7];
    v27 = *((v53 + 0x2c8) as *mut u64) as u8;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_INtNtB6_5boxed3BoxDNtNtB15_6client11AnyRegisterEL_EEEE9from_iterCsd3o7nXBhynO_6thread(&mut v24,&mut v20);
    *((v53 + 0x10) as *mut i64) = *((v53 + 0x10) as *mut i64) + -1;
    v53 = *((a2 as i64 + 0x980) as *mut i64);
    if 0x7fffffffffffffff <= *((v53 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_10509dfbc */ panic!("kuna: unstructured goto to label_10509dfbc");
    }
    *((v53 + 0x10) as *mut u64) = *((v53 + 0x10) as *mut u64) + 1;
    v33 = *((v53 + 0x2d0) as *mut *mut i64);
    v148 = &mut v33[1];
    v59 = *v33;
    v149 = v33 as i64 + *((v53 + 0x2d8) as *mut i64) + 1;
    v41 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8))))))))) & 0x8080808080808080;
    v147 = (v41 >> 8) as [u8; 7];
    v146 = v41 as u8;
    v145 = ((v33 as u64) >> 0x38) as u8;
    v144 = ((v33 as u64) >> 8) as [u8; 6];
    v143 = SUB81(v33,0);
    v150 = *((v53 + 0x2e8) as *mut u64);
    v20 = core::ptr::null_mut__;
    v132 = 0;
    v131 = 0;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history5MapIdNtNtCs8Mbv00yxnRz_4core3any6TypeIdEEINtB2_12SpecFromIterBU_INtNtNtNtB1D_4iter8adapters7flatten7FlatMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterBV_INtB3g_7HashMapB1z_INtNtB6_5boxed3BoxDNtNtNtBZ_6client3map6AnyMapEL_EINtNtB1D_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEINtNtB2B_3map3MapINtB3g_4KeysB1z_B4r_ENCNCINvMs18_B4O_NtB4O_11LocalClient18fork_from_metadataNtCsd3o7nXBhynO_6thread10ThreadDataE00ENCB72_0EE9from_iterB7T_(&mut v25,&mut v20);
    *((v53 + 0x10) as *mut i64) = *((v53 + 0x10) as *mut i64) + -1;
    v53 = *((a2 as i64 + 0x980) as *mut i64);
    if 0x7fffffffffffffff <= *((v53 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_10509dfc8 */ panic!("kuna: unstructured goto to label_10509dfc8");
    }
    *((v53 + 0x10) as *mut u64) = *((v53 + 0x10) as *mut u64) + 1;
    if v34[2] == 0 {
      v34[2] = 0xffffffffffffffff;
      v59 = **((v53 + 0x268) as *mut *mut i64);
      **((v53 + 0x268) as *mut *mut i64) = v59 + 1;
      if 0 <= v59 {
        v41 = *((v53 + 0x268) as *mut u64);
        v59 = *(v34[0x4d] as *mut i64);
        *(v34[0x4d] as *mut i64) = v59 + -1;
        LORelease();
        v33 = v21[0];
        if v59 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1O_13RegisterEntryNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(&mut v34[0x4d]);
          v33 = v21[0];
        }
        v34[0x4d] = v41;
        v59 = **((v53 + 0x270) as *mut *mut i64);
        **((v53 + 0x270) as *mut *mut i64) = v59 + 1;
        if v59 < 0 {
          (*(SoftwareBreakpoint(1,0x10509df8c) as *mut *const ()))();
          return;
        }
        v41 = *((v53 + 0x270) as *mut u64);
        v59 = *(v34[0x4e] as *mut i64);
        *(v34[0x4e] as *mut i64) = v59 + -1;
        LORelease();
        if v59 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBJ_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtBL_9allocator12ArcAllocatorEB3y_EE9drop_slowB1Q_(&mut v34[0x4e]);
        }
        v34[0x4e] = v41;
        v59 = **((v53 + 0x260) as *mut *mut i64);
        **((v53 + 0x260) as *mut *mut i64) = v59 + 1;
        if v59 < 0 {
          (*(SoftwareBreakpoint(1,0x10509df8c) as *mut *const ()))();
          return;
        }
        v41 = *((v53 + 0x260) as *mut u64);
        v59 = *(v34[0x4c] as *mut i64);
        *(v34[0x4c] as *mut i64) = v59 + -1;
        LORelease();
        if v59 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdINtNtB1Q_4text4TextNtNtB1Q_5delta7DeltaIdNtNtBL_9allocator12ArcAllocatorEB3g_EE9drop_slowB1Q_(&mut v34[0x4c]);
        }
        v34[0x4c] = v41;
        v59 = **((v53 + 0x278) as *mut *mut i64);
        **((v53 + 0x278) as *mut *mut i64) = v59 + 1;
        if v59 < 0 {
          (*(SoftwareBreakpoint(1,0x10509df8c) as *mut *const ()))();
          return;
        }
        v41 = *((v53 + 0x278) as *mut u64);
        v59 = *(v34[0x4f] as *mut i64);
        *(v34[0x4f] as *mut i64) = v59 + -1;
        LORelease();
        if v59 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1O_16WorktreeSnapshotNtNtBL_9allocator12ArcAllocatorNtB1O_12WorktreeFileEB2V_EE9drop_slowB1Q_(&mut v34[0x4f]);
        }
        v34[0x4f] = v41;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBT_6client11AnyRegisterEL_EEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v34[0x56]);
        v14 = dat_1098aa0c8;
        v13 = dat_1098aa0b8;
        *(&mut v34[0x56] as *mut [u8; 16]) = dat_1098aa0b8;
        *(&mut v34[0x58] as *mut [u8; 16]) = v14;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBT_6client3map6AnyMapEL_EINtNtB2s_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEENtNtNtB2s_3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v34[0x5a]);
        *(&mut v34[0x5a] as *mut [u8; 16]) = v13;
        *(&mut v34[0x5c] as *mut [u8; 16]) = v14;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history8BufferIdNtNtBT_6client15BufferObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v34[0x5e]);
        *(&mut v34[0x5e] as *mut [u8; 16]) = v13;
        *(&mut v34[0x60] as *mut [u8; 16]) = v14;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtBT_6client17RegisterObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v34[0x62]);
        *(&mut v34[0x62] as *mut [u8; 16]) = v13;
        *(&mut v34[100] as *mut [u8; 16]) = v14;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtBT_6client17RegisterObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v34[0x66]);
        *(&mut v34[0x66] as *mut [u8; 16]) = v13;
        *(&mut v34[0x68] as *mut [u8; 16]) = v14;
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client13WriteObserverENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v34[3]);
        if v34[3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[4],v34[3] << 5,8);
        }
        v34[3] = 0;
        v34[4] = 8;
        v34[5] = 0;
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client19UnsavedHistoryDeltaENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(&mut v20,v53 + 0x48);
        v41 = v34[0xb];
        if v41 != 0 {
          v57 = v34[10] as *mut i64;
          loop {
            if 2 <= (v57[0xb] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57[7],v57[0xb] << 5,8);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(v57);
            if *v57 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57[1],*v57 * 0x110,8);
            }
            v57 = &mut v57[0x10];
            v41 -= 1;
            if !(v41 != 0) {
              break;
            }
          }
        }
        if v34[9] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[10],v34[9] << 7,8);
        }
        v12._8_4_ = v19;
        v12._0_8_ = v20 as u64;
        v12._12_4_ = v123;
        *(&mut v34[9] as *mut [u8; 16]) = v12._0_16_;
        v34[0xb] = CONCAT71(v125,v124);
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26,v18);
        v12._0_16_ = *((v53 + 0xa8) as *mut [u8; 16]);
        v6._0_16_ = *((v53 + 0xb8) as *mut [u8; 16]);
        v123 = SUB164(v12._0_16_,0xc);
        v19 = SUB164(v12._0_16_,8);
        v20 = SUB168(v12._0_16_,0);
        v127 = SUB167(v6._0_16_,9);
        v126 = SUB161(v6._0_16_,8);
        v125 = SUB167(v6._0_16_,1);
        v124 = SUB161(v6._0_16_,0);
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v27,v18);
        v108 = CONCAT71(v128,v27);
        v109 = CONCAT71(v130,v129);
        v110 = CONCAT71(v132,v131);
        v111 = CONCAT71(v134,v133);
        v112 = CONCAT71(v135,v28);
        v30 = v20;
        v32._1_4_ = SUB84(CONCAT44(v123,v19) >> 8,0);
        v32[0] = v19 as u8;
        v107 = ((v127 as [u8; 7]) >> 0x20) as [u8; 3];
        v106 = v127 as u32;
        v105 = CONCAT13(v126,((v125 as [u8; 7]) >> 0x20) as [u8; 3]);
        v104 = v125 as u32;
        v103 = CONCAT13(v124,((v123 as u32) >> 8) as [u8; 3]);
        if *a3 != 0 { // branch-flip
          v59 = *((a2 as i64 + 0x980) as *mut i64);
          if 0x7fffffffffffffff <= *((v59 + 0x10) as *mut u64) {
            /* kuna: unstructured goto to label_10509dfe0 */ panic!("kuna: unstructured goto to label_10509dfe0");
          }
          v12._0_16_ = *((v59 + 0xa8) as *mut [u8; 16]);
          v6._0_16_ = *((v59 + 0xb8) as *mut [u8; 16]);
          v123 = SUB164(v12._0_16_,0xc);
          v19 = SUB164(v12._0_16_,8);
          v20 = SUB168(v12._0_16_,0);
          v127 = SUB167(v6._0_16_,9);
          v126 = SUB161(v6._0_16_,8);
          v125 = SUB167(v6._0_16_,1);
          v124 = SUB161(v6._0_16_,0);
          __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,v18);
          v35 = __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client17wall_clock_millis(&mut v54[2]);
          v128 = ((*a3 as u64) >> 8) as [u8; 7];
          v27 = *a3 as u8;
          v130 = ((a3[1] as u64) >> 8) as [u8; 7];
          v129 = a3[1] as u8;
          v132 = ((a3[2] as u64) >> 8) as [u8; 7];
          v131 = a3[2] as u8;
          v134 = ((a3[3] as u64) >> 8) as [u8; 7];
          v133 = a3[3] as u8;
          v147 = ((v35 as u64) >> 8) as [u8; 7];
          v146 = v35 as u8;
          v117 = CONCAT17(v138,v137);
          v118 = CONCAT17(v140,v139);
          v10._3_4_ = v123;
          v10._0_3_ = v19._1_3_;
          v10[7] = v124;
          v10[0xf] = v126;
          v10._8_7_ = v125;
          v119 = CONCAT17(v143,CONCAT16(v142,v141));
          v120 = CONCAT16(v145,v144);
          v121 = v146;
          v115 = CONCAT17(v28,v134);
          v116 = CONCAT17(v136,v135);
          v11[7] = v27;
          v11._0_7_ = v127;
          v11[0xf] = v129;
          v11._8_7_ = v128;
          v113 = CONCAT17(v131,v130);
          v114 = CONCAT17(v133,v132);
          a3 = v20;
          v55 = v19 as u8;
          v122 = v147;
        }
        else {
          v55 = 2;
        }
        v82 = v26;
        v83 = v99;
        v84 = v100;
        v85 = v101;
        v86 = v102;
        v94 = v108;
        v95 = v109;
        v96 = v110;
        v97 = v111;
        v98 = v112;
        v29 = v30;
        v88 = (CONCAT35(v103 as [u8; 3],CONCAT41(v32._1_4_,v32[0])) >> 8) as [u8; 7];
        v87 = v32[0];
        v90 = (CONCAT35(v105 as [u8; 3],CONCAT41(v104,v103._3_1_)) >> 8) as [u8; 7];
        v89 = v103._3_1_;
        v93 = v107;
        v92 = v106;
        v91 = v105._3_1_;
        v20 = v10._0_8_ as *mut i64;
        v123 = SUB164(v10._0_16_,0xc);
        v19 = SUB164(v10._0_16_,8);
        v125 = SUB167(v11._0_16_,1);
        v124 = SUB161(v11._0_16_,0);
        v127 = SUB167(v11._0_16_,9);
        v126 = SUB161(v11._0_16_,8);
        v144 = ((v122 as [u8; 7]) >> 8) as [u8; 6];
        v143 = v122 as u8;
        v137 = ((v118 as u64) >> 8) as [u8; 7];
        v136 = v118 as u8;
        v135 = ((v117 as u64) >> 8) as [u8; 7];
        v28 = v117 as u8;
        v142 = v121;
        v141 = ((v120 as [u8; 7]) >> 8) as [u8; 6];
        v140 = v120 as u8;
        v139 = ((v119 as u64) >> 8) as [u8; 7];
        v138 = v119 as u8;
        v130 = ((v114 as u64) >> 8) as [u8; 7];
        v129 = v114 as u8;
        v128 = ((v113 as u64) >> 8) as [u8; 7];
        v27 = v113 as u8;
        v134 = ((v116 as u64) >> 8) as [u8; 7];
        v133 = v116 as u8;
        v132 = ((v115 as u64) >> 8) as [u8; 7];
        v131 = v115 as u8;
        v61 = *(&mut v34[0x2d] as *mut u8);
        if v61 != 0xff {
          if 2 <= v34[0x47] {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[0x43],v34[0x47] << 5,8);
            v61 = *(&mut v34[0x2d] as *mut u8);
          }
          if (v61 != 0x2 && (2 <= v34[0x34])) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[0x30],v34[0x34] << 5,8);
          }
          if *(&mut v34[0x36] as *mut u8) != 0x2 {
            if 2 <= v34[0x41] {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[0x3d],v34[0x41] << 5,8);
            }
            (**((v34[0x39] + 0x20) as *mut *mut *const ()))(v34[0x3c],v34[0x3a],v34[0x3b]);
          }
        }
        v34[0x30] = v94;
        v34[0x31] = v95;
        v34[0x32] = v96;
        v34[0x33] = v97;
        v34[0x2c] = v29 as u64;
        v34[0x2d] = CONCAT71(v88,v87);
        v34[0x2e] = CONCAT71(v90,v89);
        v34[0x2f] = CONCAT35(v93,CONCAT41(v92,v91));
        v34[0x34] = v98;
        v34[0x35] = a3 as u64;
        *(&mut v34[0x36] as *mut u8) = v55;
        v34[0x42] = CONCAT62(v144,CONCAT11(v143,v142));
        *((v34 as i64 + 0x1f1) as *mut u64) = CONCAT71(v135,v28);
        *((v34 as i64 + 0x1f9) as *mut u64) = CONCAT71(v137,v136);
        *((v34 as i64 + 0x201) as *mut u64) = CONCAT71(v139,v138);
        *((v34 as i64 + 0x209) as *mut u64) = CONCAT17(v142,CONCAT61(v141,v140));
        *((v34 as i64 + 0x1b1) as *mut *mut i64) = v20;
        *((v34 as i64 + 0x1b9) as *mut u64) = CONCAT44(v123,v19);
        *((v34 as i64 + 0x1c1) as *mut u64) = CONCAT71(v125,v124);
        *((v34 as i64 + 0x1c9) as *mut u64) = CONCAT71(v127,v126);
        *((v34 as i64 + 0x1d1) as *mut u64) = CONCAT71(v128,v27);
        *((v34 as i64 + 0x1d9) as *mut u64) = CONCAT71(v130,v129);
        *((v34 as i64 + 0x1e1) as *mut u64) = CONCAT71(v132,v131);
        *((v34 as i64 + 0x1e9) as *mut u64) = CONCAT71(v134,v133);
        v34[0x47] = v86;
        v6._8_8_ = v83 as u64;
        v6._0_8_ = v82 as u64;
        v7._8_8_ = v85;
        v7._0_8_ = v84;
        *(&mut v34[0x43] as *mut [u8; 16]) = v6._0_16_;
        *(&mut v34[0x45] as *mut [u8; 16]) = v7._0_16_;
        if 2 <= v34[0x54] {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*(&mut v34[0x50] as *mut [u8; 16]) as *mut u64),v34[0x54] << 5,8);
        }
        v16 = v125;
        v55 = v124;
        *(&mut v34[0x50] as *mut [u8; 16]) = v18._0_16_;
        *(&mut v34[0x52] as *mut [u8; 16]) = v74._0_16_;
        v34[0x54] = v75;
        *(&mut v34[0x55] as *mut u32) = v2;
        v34[2] = v34[2] + 1;
        *((v53 + 0x10) as *mut i64) = *((v53 + 0x10) as *mut i64) + -1;
        v124 = SUB81(a1,0);
        v15 = v124;
        v125 = ((a1 as u64) >> 8) as [u8; 7];
        v17 = v125;
        v124 = v55;
        v125 = v16;
        if v79 != 0 {
          v57 = &mut v54[0xa8];
          v56 = v78;
// label_10509cfd8:
          v49 = *(&mut v56[1] as *mut u8);
          if v49 == 0xff {
            /* kuna: unstructured goto to label_10509d420 */ panic!("kuna: unstructured goto to label_10509d420");
          }
          v29 = *v56 as *mut i64;
          v12._0_16_ = *((v56 as i64 + 9) as *mut [u8; 16]);
          v90 = SUB167(v12._0_16_,8);
          v89 = SUB161(v12._0_16_,7);
          v88 = SUB167(v12._0_16_,0);
          v41 = v56[3];
          v93 = (v41 >> 0x28) as [u8; 3];
          v92 = (v41 >> 8) as u32;
          v91 = v41 as u8;
          v41 = v34[2];
          v87 = v49;
          if 0x7fffffffffffffff <= v41 {
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa150);
            /* kuna: unstructured goto to label_10509df24 */ panic!("kuna: unstructured goto to label_10509df24");
          }
          v34[2] = v41 + 1;
          v53 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE3getB1b_ECsd3o7nXBhynO_6thread(v34[0x4d],&mut v29);
          if v53 != 0 {
            (*(**((v53 + 0x20) as *mut *mut u64) as *mut *const ()))(&mut v30,v53 + 0x38,*((v53 + 0x28) as *mut u64),*((v53 + 0x30) as *mut u64));
            v34[2] = v34[2] - 1;
            v53 = *((a2 as i64 + 0x980) as *mut i64);
            v41 = *((v53 + 0x10) as *mut u64);
            if v41 <= 0x7ffffffffffffffe {
              *((v53 + 0x10) as *mut u64) = v41 + 1;
              if *((v53 + 0x2c8) as *mut i64) != 0 {
                if v87 as u64 != 2 { // branch-flip
                  v43 = v87 as u64 ^ (((v29 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v29 as i64 * 0x2f9836e4e44152a0);
                  if v87 & 1 != 0 { // branch-flip
                    v44 = CONCAT17(v89,v88) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v43 = CONCAT17(v91,v90);
                  }
                  else {
                    v43 = (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0) ^ 0x14;
                    v43 = CONCAT17(v89,v88) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v44 = CONCAT17(v91,v90) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v43 = v92 as u64;
                  }
                  v43 ^= v44 * 0x517cc1b727220a95 >> 0x3b | v44 * 0x2f9836e4e44152a0;
                }
                else {
                  v43 = CONCAT17(v89,v88) ^ 0xa230ac173e8d4844;
                  v43 = CONCAT17(v91,v90) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                }
                v43 *= 0x517cc1b727220a95;
                v44 = *((v53 + 0x2b8) as *mut u64);
                v59 = *((v53 + 0x2b0) as *mut i64);
                v49 = (v43 >> 0x39) as u8;
                if v87 != 2 { // branch-flip
                  if v87 & 1 != 0 { // branch-flip
                    v58 = 0;
                    v43 &= v44;
                    v5 = (v59 + v43) as *mut u8;
                    v37 = *v5;
                    v65 = v5[1];
                    v66 = v5[2];
                    v67 = v5[3];
                    v68 = v5[4];
                    v69 = v5[5];
                    v70 = v5[6];
                    v71 = v5[7];
                    v51 = CONCAT17(-(v71 == v49),CONCAT16(-(v70 == v49),CONCAT15(-(v69 == v49),CONCAT14(-(v68 == v49),CONCAT13(-(v67 == v49),CONCAT12(-(v66 == v49),CONCAT11(-(v65 == v49),-(v37 == v49)))))))) & 0x8080808080808080;
// label_10509d158:
                    if v51 != 0 {
                      v36 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
                      v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
                      v39 = v59 + (v43 + ((LZCOUNT(v36 >> 0x20 | v36 << 0x20) as u64) >> 3) & v44) * -0x30;
                      if ((*((v39 + -0x28) as *mut u8) != 2 && (v29 == *((v39 + -0x30) as *mut *mut i64) && v87 == *((v39 + -0x28) as *mut u8))) && (CONCAT17(v91,v90) == *((v39 + -0x1f) as *mut i64) && CONCAT17(v89,v88) == *((v39 + -0x27) as *mut i64))) {
                        /* kuna: unstructured goto to label_10509d2d0 */ panic!("kuna: unstructured goto to label_10509d2d0");
                      }
                      v51 = v51 - 1 & v51;
                      /* kuna: unstructured goto to label_10509d158 */ panic!("kuna: unstructured goto to label_10509d158");
                    }
                    if NEON_umaxv(CONCAT17(-(v71 == 0xff),CONCAT16(-(v70 == 0xff),CONCAT15(-(v69 == 0xff),CONCAT14(-(v68 == 0xff),CONCAT13(-(v67 == 0xff),CONCAT12(-(v66 == 0xff),CONCAT11(-(v65 == 0xff),-(v37 == 0xff)))))))),1) & 1 == 0 {
                      v58 += 8;
                      v43 = v43 + v58 & v44;
                      v5 = (v59 + v43) as *mut u8;
                      v37 = *v5;
                      v65 = v5[1];
                      v66 = v5[2];
                      v67 = v5[3];
                      v68 = v5[4];
                      v69 = v5[5];
                      v70 = v5[6];
                      v71 = v5[7];
                      v51 = CONCAT17(-(v71 == v49),CONCAT16(-(v70 == v49),CONCAT15(-(v69 == v49),CONCAT14(-(v68 == v49),CONCAT13(-(v67 == v49),CONCAT12(-(v66 == v49),CONCAT11(-(v65 == v49),-(v37 == v49)))))))) & 0x8080808080808080;
                      /* kuna: unstructured goto to label_10509d158 */ panic!("kuna: unstructured goto to label_10509d158");
                    }
                  }
                  else {
                    v58 = 0;
                    v43 &= v44;
                    v5 = (v59 + v43) as *mut u8;
                    v37 = *v5;
                    v65 = v5[1];
                    v66 = v5[2];
                    v67 = v5[3];
                    v68 = v5[4];
                    v69 = v5[5];
                    v70 = v5[6];
                    v71 = v5[7];
                    v51 = CONCAT17(-(v71 == v49),CONCAT16(-(v70 == v49),CONCAT15(-(v69 == v49),CONCAT14(-(v68 == v49),CONCAT13(-(v67 == v49),CONCAT12(-(v66 == v49),CONCAT11(-(v65 == v49),-(v37 == v49)))))))) & 0x8080808080808080;
// label_10509d204:
                    if v51 != 0 {
                      v36 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
                      v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
                      v39 = v59 + (v43 + ((LZCOUNT(v36 >> 0x20 | v36 << 0x20) as u64) >> 3) & v44) * -0x30;
                      if ((*((v39 + -0x28) as *mut u8) != 2 && (v29 == *((v39 + -0x30) as *mut *mut i64) && v87 == *((v39 + -0x28) as *mut u8))) && (v33 = (v92 as u64) as *mut i64, (CONCAT17(v89,v88) == *((v39 + -0x27) as *mut i64) && CONCAT17(v91,v90) == *((v39 + -0x1f) as *mut i64)) && v33 == (*((v39 + -0x17) as *mut u32) as u64) as *mut i64)) {
                        /* kuna: unstructured goto to label_10509d2d0 */ panic!("kuna: unstructured goto to label_10509d2d0");
                      }
                      v51 = v51 - 1 & v51;
                      /* kuna: unstructured goto to label_10509d204 */ panic!("kuna: unstructured goto to label_10509d204");
                    }
                    if NEON_umaxv(CONCAT17(-(v71 == 0xff),CONCAT16(-(v70 == 0xff),CONCAT15(-(v69 == 0xff),CONCAT14(-(v68 == 0xff),CONCAT13(-(v67 == 0xff),CONCAT12(-(v66 == 0xff),CONCAT11(-(v65 == 0xff),-(v37 == 0xff)))))))),1) & 1 == 0 {
                      v58 += 8;
                      v43 = v43 + v58 & v44;
                      v5 = (v59 + v43) as *mut u8;
                      v37 = *v5;
                      v65 = v5[1];
                      v66 = v5[2];
                      v67 = v5[3];
                      v68 = v5[4];
                      v69 = v5[5];
                      v70 = v5[6];
                      v71 = v5[7];
                      v51 = CONCAT17(-(v71 == v49),CONCAT16(-(v70 == v49),CONCAT15(-(v69 == v49),CONCAT14(-(v68 == v49),CONCAT13(-(v67 == v49),CONCAT12(-(v66 == v49),CONCAT11(-(v65 == v49),-(v37 == v49)))))))) & 0x8080808080808080;
                      /* kuna: unstructured goto to label_10509d204 */ panic!("kuna: unstructured goto to label_10509d204");
                    }
                  }
                }
                else {
                  v58 = 0;
                  loop {
                    v43 &= v44;
                    v35 = *((v59 + v43) as *mut u64);
                    v37 = ((v35 as u64) >> 8) as u8;
                    v65 = ((v35 as u64) >> 0x10) as u8;
                    v66 = ((v35 as u64) >> 0x18) as u8;
                    v67 = ((v35 as u64) >> 0x20) as u8;
                    v68 = ((v35 as u64) >> 0x28) as u8;
                    v69 = ((v35 as u64) >> 0x30) as u8;
                    v70 = ((v35 as u64) >> 0x38) as u8;
                    v51 = CONCAT17(-(v70 == v49),CONCAT16(-(v69 == v49),CONCAT15(-(v68 == v49),CONCAT14(-(v67 == v49),CONCAT13(-(v66 == v49),CONCAT12(-(v65 == v49),CONCAT11(-(v37 == v49),-(v35 as u8 == v49)))))))) & 0x8080808080808080;
                    while v51 != 0 {
                      v36 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
                      v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
                      v39 = v59 + (v43 + ((LZCOUNT(v36 >> 0x20 | v36 << 0x20) as u64) >> 3) & v44) * -0x30;
                      if (*((v39 + -0x28) as *mut u8) == 0x2 && (CONCAT17(v91,v90) == *((v39 + -0x1f) as *mut i64) && CONCAT17(v89,v88) == *((v39 + -0x27) as *mut i64))) {
                        /* kuna: unstructured goto to label_10509d2d0 */ panic!("kuna: unstructured goto to label_10509d2d0");
                      }
                      v51 = v51 - 1 & v51;
                    }
                    if NEON_umaxv(CONCAT17(-(v70 == 0xff),CONCAT16(-(v69 == 0xff),CONCAT15(-(v68 == 0xff),CONCAT14(-(v67 == 0xff),CONCAT13(-(v66 == 0xff),CONCAT12(-(v65 == 0xff),CONCAT11(-(v37 == 0xff),-(v35 as u8 == 0xff)))))))),1) & 1 != 0 {
                      break;
                    }
                    v58 += 8;
                    v43 += v58;
                  }
                }
              }
              *((v53 + 0x10) as *mut u64) = v41;
              (*(v30[4] as *mut *const ()))(CONCAT35(v107,CONCAT41(v106,v105._3_1_)),CONCAT35(v103 as [u8; 3],CONCAT41(v32._1_4_,v32[0])),CONCAT35(v105 as [u8; 3],CONCAT41(v104,v103._3_1_)));
              /* kuna: unstructured goto to label_10509d0b4 */ panic!("kuna: unstructured goto to label_10509d0b4");
            }
            /* kuna: unstructured goto to label_10509df30 */ panic!("kuna: unstructured goto to label_10509df30");
          }
          v34[2] = v41;
          /* kuna: unstructured goto to label_10509d0b4 */ panic!("kuna: unstructured goto to label_10509d0b4");
        }
// label_10509d420:
        if v24 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v24 << 5,8);
        }
        if v81 != 0 { // branch-flip
          v57 = &mut v54[0xa8];
          v56 = v80;
// label_10509d484:
          v49 = *(&mut v56[1] as *mut u8);
          if v49 == 0xff {
            /* kuna: unstructured goto to label_10509de80 */ panic!("kuna: unstructured goto to label_10509de80");
          }
          v30 = *v56 as *mut i64;
          v12._0_16_ = *((v56 as i64 + 9) as *mut [u8; 16]);
          v104 = SUB164(v12._0_16_,8);
          v103 = SUB164(v12._0_16_,4);
          v32._1_4_ = SUB164(v12._0_16_,0);
          v41 = v56[3];
          v107 = (v41 >> 0x28) as [u8; 3];
          v106 = (v41 >> 8) as u32;
          v105._0_3_ = SUB163(v12._0_16_,0xc);
          v105._3_1_ = v41 as u8;
          v41 = v34[2];
          v32[0] = v49;
          if v41 <= 0x7ffffffffffffffe {
            v1 = v56[4] as *mut i64;
            v43 = v56[5];
            v34[2] = v41 + 1;
            if v49 != 2 { // branch-flip
              v45 = ((v30 as u64) >> 0x20) as u32 ^ (((v30 as i32 * 0x27220a95) as u32) >> 0x1b | v30 as i32 * -0x1bbead60);
              v45 = v49 as u32 ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
              v45 = v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60;
              if v49 & 1 != 0 { // branch-flip
                v45 = v32._1_4_ ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
                v58 = 5;
                v59 = 9;
                v53 = 0xd;
              }
              else {
                v45 = (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60) ^ 0x14;
                v45 = v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60;
                v45 = v32._1_4_ ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
                v45 = v103 ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
                v58 = 9;
                v59 = 0xd;
                v53 = 0x11;
              }
              v45 = *(&mut v32[v58] as *mut u32) ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
              v45 = *(&mut v32[v59] as *mut u32) ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
              v46 = *(&mut v32[v53] as *mut u32);
            }
            else {
              v45 = v103 ^ ((v32._1_4_ ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (v32._1_4_ ^ 0xab13c2e7) * -0x1bbead60);
              v45 = v104 ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
              v46 = v105;
            }
            v47 = 0;
            v56 = &mut v56[6];
            v44 = v34[0x4e];
            v53 = *((v44 + 0x10) as *mut i64);
            while v53 == 0 {
              v3 = 1 << (((v46 ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60)) * 0x27220a95 >> ((v47 & 0x1f) as u64) & 0x1f) as u64);
              if *((v44 + 0x120) as *mut u32) & v3 == 0 {
                /* kuna: unstructured goto to label_10509d88c */ panic!("kuna: unstructured goto to label_10509d88c");
              }
              v3 = *((v44 + 0x120) as *mut u32) & v3 - 1;
              v61 = POPCOUNT((v3 >> 8) as u8);
              v62 = POPCOUNT((v3 >> 0x10) as u8);
              v63 = POPCOUNT((v3 >> 0x18) as u8);
              v44 = *((v44 + CONCAT41(CONCAT13(v63,CONCAT12(v62,CONCAT11(v61,POPCOUNT(v3 as u8)))) >> 8,POPCOUNT(v3 as u8) + v61 + v62 + v63) as u64 * 8 + 0x20) as *mut u64);
              v47 += 5;
              v53 = *((v44 + 0x10) as *mut i64);
            }
            v48 = SUB168(v12._0_16_,0);
            if v53 != 1 { // branch-flip
              if *((v44 + 0x28) as *mut i64) != 0 {
                v50 = *((v44 + 0x20) as *mut *mut u64);
                v53 = *((v44 + 0x28) as *mut i64) * 0x30;
                if v49 & 1 != 0 { // branch-flip
                  loop {
                    v37 = *(&mut v50[1] as *mut u8);
                    if ((v49 == 2) == (v37 == 2) && (((v37 == 2 || (v37 == v49 & 1 && *v50 as *mut i64 == v30)) && (*((v50 as i64 + 0x11) as *mut u64) == CONCAT44(v105,v104) && *((v50 as i64 + 9) as *mut *mut i64) == v48)))) {
                      /* kuna: unstructured goto to label_10509d808 */ panic!("kuna: unstructured goto to label_10509d808");
                    }
                    v50 = &mut v50[6];
                    v53 -= 0x30;
                    if !(v53 != 0) {
                      break;
                    }
                  }
                }
                else {
                  v50 = (v50 as i64 + 9) as *mut u64;
                  loop {
                    v37 = *((v50 as i64 + -1) as *mut u8);
                    if (v49 == 2) == (v37 == 2) {
                      if v37 != 2 { // branch-flip
                        if (v37 == v49 & 1 && *((v50 as i64 + -9) as *mut *mut i64) == v30 && (v33 = (v106 as u64) as *mut i64, (*v50 as *mut i64 == v48 && v50[1] == CONCAT44(v105,v104)) && (*(&mut v50[2] as *mut u32) as u64) as *mut i64 == v33)) {
                          /* kuna: unstructured goto to label_10509d804 */ panic!("kuna: unstructured goto to label_10509d804");
                        }
                      }
                      else if v50[1] == CONCAT44(v105,v104) && *v50 as *mut i64 == v48 {
                        /* kuna: unstructured goto to label_10509d804 */ panic!("kuna: unstructured goto to label_10509d804");
                      }
                    }
                    v50 = &mut v50[6];
                    v53 -= 0x30;
                    if !(v53 != 0) {
                      break;
                    }
                  }
                }
              }
            }
            else {
              v51 = *((v44 + 0x20) as *mut u64);
              v50 = *(((v44 + 0x18) as *mut u64) as *mut *mut u64);
              if *((v44 + 0xd8) as *mut u64) <= 4 {
                v51 = *((v44 + 0xd8) as *mut u64);
                v50 = (v44 + 0x18) as *mut u64;
              }
              if v51 != 0 {
                v53 = v51 * 0x30;
                if v49 & 1 != 0 { // branch-flip
                  loop {
                    v37 = *(&mut v50[1] as *mut u8);
                    if (((v49 == 2) == (v37 == 2) && ((v37 == 2 || (v37 == v49 & 1 && *v50 as *mut i64 == v30)))) && (*((v50 as i64 + 0x11) as *mut u64) == CONCAT44(v105,v104) && *((v50 as i64 + 9) as *mut *mut i64) == v48)) {
                      /* kuna: unstructured goto to label_10509d808 */ panic!("kuna: unstructured goto to label_10509d808");
                    }
                    v50 = &mut v50[6];
                    v53 -= 0x30;
                    if !(v53 != 0) {
                      break;
                    }
                  }
                }
                else {
                  v50 = (v50 as i64 + 9) as *mut u64;
                  loop {
                    v37 = *((v50 as i64 + -1) as *mut u8);
                    if (v49 == 2) == (v37 == 2) {
                      if v37 != 2 { // branch-flip
                        if (v37 == v49 & 1 && *((v50 as i64 + -9) as *mut *mut i64) == v30 && (v33 = (v106 as u64) as *mut i64, (*v50 as *mut i64 == v48 && v50[1] == CONCAT44(v105,v104)) && (*(&mut v50[2] as *mut u32) as u64) as *mut i64 == v33)) {
                          /* kuna: unstructured goto to label_10509d804 */ panic!("kuna: unstructured goto to label_10509d804");
                        }
                      }
                      else if v50[1] == CONCAT44(v105,v104) && *v50 as *mut i64 == v48 {
                        /* kuna: unstructured goto to label_10509d804 */ panic!("kuna: unstructured goto to label_10509d804");
                      }
                    }
                    v50 = &mut v50[6];
                    v53 -= 0x30;
                    if !(v53 != 0) {
                      break;
                    }
                  }
                }
              }
            }
// label_10509d88c:
            v34[2] = v41;
            /* kuna: unstructured goto to label_10509d890 */ panic!("kuna: unstructured goto to label_10509d890");
          }
// label_10509df24:
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa0d8);
// label_10509df30:
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa168);
// label_10509df3c:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa1b0);
          v99 = v33;
// label_10509df48:
          v10._0_8_ = v99 as u64;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_registerworktree_not_foundfile_backed_buffer_inode_must_have_a_file_pathdeltadb::client_nthe_composer_boundary_disappeared_while_receiving_the_message_n_nthe_inserted_agent_block_is_in_boundsthe_inserted_agent_title_is_in_boundsthe_inserted_agent_content_is_in_boundsthe_relocated_composer_is_in_boundsassertion_failed__data_move_composer_segment__composer_anchor__new_composer_anchor__cx_internal_error__entered_unreachable_codethe_received_message_insertion_offset_is_not_a_character_boundary_,0xd,v10,0x1098aab70,0x1098aa180);
// label_10509df70:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa198);
// label_10509df7c:
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aa0f0);
        }
        else {
// label_10509de80:
          if v25 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v25 * 0x30,8);
          }
          __RNvXs69_Csd3o7nXBhynO_6threadNtB6_10ThreadDataNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,a2);
          v53 = *v54;
          *v54 = v53 + 1;
          if (0 <= v53 && (v53 = **((a2 as i64 + 0x988) as *mut *mut i64), **((a2 as i64 + 0x988) as *mut *mut i64) = v53 + 1, 0 <= v53)) {
            v35 = *((a2 as i64 + 0x988) as *mut u64);
            memcpy(a0,&mut v20,0x978);
            *((a0 as i64 + 0x978) as *mut *mut i64) = v54;
            *((a0 as i64 + 0x980) as *mut *mut u64) = v31;
            *((a0 as i64 + 0x988) as *mut u64) = v35;
            *((a0 as i64 + 0x990) as *mut *mut u64) = v34;
            return;
          }
        }
      }
      (*(SoftwareBreakpoint(1,0x10509df8c) as *mut *const ()))();
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa1c8);
// label_10509dfe0:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aacb0);
// label_10509dfec:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa138);
  v29 = v33; // return-dupe
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_mapResourcerawInputSKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,&mut v29,0x1098aab70,0x1098aa108);
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa120); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
// label_10509d2d0:
  if v34[2] != 0 {
    /* kuna: unstructured goto to label_10509df3c */ panic!("kuna: unstructured goto to label_10509df3c");
  }
  v34[2] = 0xffffffffffffffff;
  v20 = (*v57 + 0x10) as *mut i64;
  v123 = ((&mut v34[3] as u64) >> 0x20) as u32;
  v19 = SUB84(&mut v34[3],0);
  v127 = ((&mut v31 as u64) >> 8) as [u8; 7];
  v126 = SUB81(&mut v31,0);
  v128 = ((v57 as u64) >> 8) as [u8; 7];
  v27 = SUB81(v57,0);
  v130 = 0;
  v129 = 0;
  v10[8] = v32[0];
  v10._0_8_ = v30 as u64;
  v10._9_4_ = v32._1_4_;
  v10._13_3_ = v103 as [u8; 3];
  v11._1_4_ = v104;
  v11[0] = v103._3_1_;
  v11._5_4_ = v105;
  v11._9_4_ = v106;
  v11._13_3_ = v107;
  v124 = v15;
  v125 = v17;
  (**((*((v39 + -8) as *mut i64) + 0x38) as *mut *mut *const ()))(&mut v26,*((v39 + -0x10) as *mut u64),v10,&mut v20);
  v33 = v99;
  v1 = v26;
  if v26 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10509df48 */ panic!("kuna: unstructured goto to label_10509df48");
  }
  if ((CONCAT71(v130,v129) != 0 && (v59 = CONCAT71(v132,v131), v59 != 0)) && (v58 = v59 * 0x21 + 0x29, v58 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v130,v129) + v59 * -0x20 + -0x20,v58,8);
  }
  v34[2] = v34[2] + 1;
  *((v53 + 0x10) as *mut i64) = *((v53 + 0x10) as *mut i64) + -1;
  if v34[2] != 0 {
    /* kuna: unstructured goto to label_10509df70 */ panic!("kuna: unstructured goto to label_10509df70");
  }
  v34[2] = 0xffffffffffffffff;
  v8[8] = v87;
  v8._0_8_ = v29 as u64;
  v8._9_7_ = v88;
  v9._1_7_ = v90;
  v9[0] = v89;
  v9[8] = v91;
  v9._9_4_ = v92;
  v9._13_3_ = v93;
  v123 = ((v88 as [u8; 7]) >> 0x18) as u32;
  v19 = SUB164(v8._0_16_,8);
  v20 = v29;
  v127 = SUB167(v9._0_16_,9);
  v126 = v91;
  v125 = v90;
  v124 = v89;
  v12._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBR_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(&mut v34[0x56],&mut v20,v1);
  v38 = SUB168(v12._0_16_,8);
  if SUB168(v12._0_16_,0) != 0 {
    if *v38 as *mut *const () != core::ptr::null_mut__ {
      (*(*v38 as *mut *const ()))();
    }
    if v38[1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v12._0_16_,0),v38[1],v38[2]);
    }
  }
  v34[2] = v34[2] + 1;
// label_10509d0b4:
  v56 = &mut v56[4];
  if v56 == &mut v78[v79 * 4] {
    /* kuna: unstructured goto to label_10509d420 */ panic!("kuna: unstructured goto to label_10509d420");
  }
  /* kuna: unstructured goto to label_10509cfd8 */ panic!("kuna: unstructured goto to label_10509cfd8");
// label_10509d804:
  v50 = (v50 as i64 + -9) as *mut u64;
// label_10509d808:
  v41 = CONCAT44(v105,v104);
  v53 = *(v50[4] as *mut i64);
  *(v50[4] as *mut i64) = v53 + 1;
  if v53 <= -1 {
    (*(SoftwareBreakpoint(1,0x10509df8c) as *mut *const ()))();
    return;
  }
  v26 = v50[4] as *mut i64;
  v34[2] = v34[2] - 1;
  v53 = *((a2 as i64 + 0x980) as *mut i64);
  v44 = *((v53 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v44 {
    /* kuna: unstructured goto to label_10509df7c */ panic!("kuna: unstructured goto to label_10509df7c");
  }
  *((v53 + 0x10) as *mut u64) = v44 + 1;
  if *((v53 + 0x2e8) as *mut i64) != 0 {
    if v49 != 2 { // branch-flip
      v51 = v49 as u64 ^ (((v30 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v30 as i64 * 0x2f9836e4e44152a0);
      v51 = v51 * 0x517cc1b727220a95 >> 0x3b | v51 * 0x2f9836e4e44152a0;
      if v49 & 1 != 0 { // branch-flip
        v51 = v48 as u64 ^ v51;
        v51 = v41 ^ (v51 * 0x517cc1b727220a95 >> 0x3b | v51 * 0x2f9836e4e44152a0);
        v40 = 0x1 as *mut i64;
      }
      else {
        v40 = core::ptr::null_mut__;
        v51 ^= 0x14;
        v51 = v48 as u64 ^ (v51 * 0x517cc1b727220a95 >> 0x3b | v51 * 0x2f9836e4e44152a0);
        v51 = v41 ^ (v51 * 0x517cc1b727220a95 >> 0x3b | v51 * 0x2f9836e4e44152a0);
        v51 = v106 as u64 ^ (v51 * 0x517cc1b727220a95 >> 0x3b | v51 * 0x2f9836e4e44152a0);
      }
    }
    else {
      v40 = core::ptr::null_mut__;
      v51 = v41 ^ ((v48 as u64 ^ 0xa230ac173e8d4844) * 0x517cc1b727220a95 >> 0x3b | (v48 as u64 ^ 0xa230ac173e8d4844) * 0x2f9836e4e44152a0);
    }
    v59 = 0;
    v52 = *((v53 + 0x2d8) as *mut u64);
    v58 = *((v53 + 0x2d0) as *mut i64);
    v37 = (v51 * 0x517cc1b727220a95 >> 0x39) as u8;
    v36 = v51 * 0x517cc1b727220a95 & v52;
    v35 = *((v58 + v36) as *mut u64);
    v51 = CONCAT17(-(((v35 as u64) >> 0x38) as u8 == v37),CONCAT16(-(((v35 as u64) >> 0x30) as u8 == v37),CONCAT15(-(((v35 as u64) >> 0x28) as u8 == v37),CONCAT14(-(((v35 as u64) >> 0x20) as u8 == v37),CONCAT13(-(((v35 as u64) >> 0x18) as u8 == v37),CONCAT12(-(((v35 as u64) >> 0x10) as u8 == v37),CONCAT11(-(((v35 as u64) >> 8) as u8 == v37),-(v35 as u8 == v37))))))));
    loop {
      v51 &= 0x8080808080808080;
      if v51 != 0 {
        if v49 != 2 { // branch-flip
          if v40 != core::ptr::null_mut__ { // branch-flip
            loop {
              v4 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
              v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
              v39 = v58 + (v36 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v52) * -0x40;
              if ((*((v39 + -0x38) as *mut u8) != 2 && (v30 == *((v39 + -0x40) as *mut *mut i64))) && ((*((v39 + -0x38) as *mut u8) == v49 && (v33 = *((v39 + -0x37) as *mut *mut i64), v41 == *((v39 + -0x2f) as *mut u64) && v48 == *((v39 + -0x37) as *mut *mut i64))))) {
                /* kuna: unstructured goto to label_10509dac8 */ panic!("kuna: unstructured goto to label_10509dac8");
              }
              v51 = v51 - 1 & v51;
              if !(v51 != 0) {
                break;
              }
            }
          }
          else {
            loop {
              v4 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
              v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
              v39 = v58 + (v36 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v52) * -0x40;
              if (((*((v39 + -0x38) as *mut u8) != 2 && (v30 == *((v39 + -0x40) as *mut *mut i64))) && (*((v39 + -0x38) as *mut u8) == v49)) && (v33 = v48, (v48 == *((v39 + -0x37) as *mut *mut i64) && CONCAT44(v105,v104) == *((v39 + -0x2f) as *mut i64)) && v106 == *((v39 + -0x27) as *mut u32))) {
                /* kuna: unstructured goto to label_10509dac8 */ panic!("kuna: unstructured goto to label_10509dac8");
              }
              v51 = v51 - 1 & v51;
              if !(v51 != 0) {
                break;
              }
            }
          }
        }
        else {
          loop {
            v4 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
            v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
            v39 = v58 + (v36 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v52) * -0x40;
            if (*((v39 + -0x38) as *mut u8) == 0x2 && (v33 = *((v39 + -0x37) as *mut *mut i64), v41 == *((v39 + -0x2f) as *mut u64) && v48 == *((v39 + -0x37) as *mut *mut i64))) {
              /* kuna: unstructured goto to label_10509dac8 */ panic!("kuna: unstructured goto to label_10509dac8");
            }
            v51 = v51 - 1 & v51;
            if !(v51 != 0) {
              break;
            }
          }
        }
      }
      v33 = v40;
      if NEON_umaxv(CONCAT17(-(((v35 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v35 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v35 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v35 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v35 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v35 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v35 as u64) >> 8) as u8 == 0xff),-(v35 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v59 += 8;
      v36 = v36 + v59 & v52;
      v35 = *((v58 + v36) as *mut u64);
      v51 = CONCAT17(-(((v35 as u64) >> 0x38) as u8 == v37),CONCAT16(-(((v35 as u64) >> 0x30) as u8 == v37),CONCAT15(-(((v35 as u64) >> 0x28) as u8 == v37),CONCAT14(-(((v35 as u64) >> 0x20) as u8 == v37),CONCAT13(-(((v35 as u64) >> 0x18) as u8 == v37),CONCAT12(-(((v35 as u64) >> 0x10) as u8 == v37),CONCAT11(-(((v35 as u64) >> 8) as u8 == v37),-(v35 as u8 == v37))))))));
    }
  }
// label_10509db78:
  *((v53 + 0x10) as *mut u64) = v44;
  v53 = *v26;
  *v26 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2q_(&mut v26);
  }
// label_10509d890:
  if v56 == &mut v80[v81 * 6] {
    /* kuna: unstructured goto to label_10509de80 */ panic!("kuna: unstructured goto to label_10509de80");
  }
  /* kuna: unstructured goto to label_10509d484 */ panic!("kuna: unstructured goto to label_10509d484");
// label_10509dac8:
  if *((v39 + -8) as *mut i64) != 0 {
    v59 = 0;
    v58 = *((v39 + -0x20) as *mut i64);
    v51 = *((v39 + -0x18) as *mut u64);
    v49 = (v43 * 0x517cc1b727220a95 >> 0x39) as u8;
    v36 = v43 * 0x517cc1b727220a95 & v51;
    v64._0_8_ = *((v58 + v36) as *mut u64);
    v64._8_8_ = 0;
    v41 = CONCAT17(-((v64._0_8_ >> 0x38) as u8 == v49),CONCAT16(-((v64._0_8_ >> 0x30) as u8 == v49),CONCAT15(-((v64._0_8_ >> 0x28) as u8 == v49),CONCAT14(-((v64._0_8_ >> 0x20) as u8 == v49),CONCAT13(-((v64._0_8_ >> 0x18) as u8 == v49),CONCAT12(-((v64._0_8_ >> 0x10) as u8 == v49),CONCAT11(-((v64._0_8_ >> 8) as u8 == v49),-(v64._0_8_ as u8 == v49)))))))) & 0x8080808080808080;
// label_10509db0c:
    loop {
      if v41 == 0 {
        /* kuna: unstructured goto to label_10509db40 */ panic!("kuna: unstructured goto to label_10509db40");
      }
      v52 = (v41 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v41 >> 7 & 0xff00ff00ff00ff) << 8;
      v52 = (v52 & 0xffff0000ffff0000) >> 0x10 | (v52 & 0xffff0000ffff) << 0x10;
      v39 = v58 + (v36 + ((LZCOUNT(v52 >> 0x20 | v52 << 0x20) as u64) >> 3) & v51) * -0x20;
      if v43 == *((v39 + -0x18) as *mut u64) && v1 == *((v39 + -0x20) as *mut *mut i64) {
        if v34[2] != 0 {
          /* kuna: unstructured goto to label_10509dfec */ panic!("kuna: unstructured goto to label_10509dfec");
        }
        v34[2] = 0xffffffffffffffff;
        v20 = (*v57 + 0x10) as *mut i64;
        v123 = ((&mut v34[3] as u64) >> 0x20) as u32;
        v19 = SUB84(&mut v34[3],0);
        v127 = ((&mut v31 as u64) >> 8) as [u8; 7];
        v126 = SUB81(&mut v31,0);
        v128 = ((v57 as u64) >> 8) as [u8; 7];
        v27 = SUB81(v57,0);
        v130 = 0;
        v129 = 0;
        v124 = v15;
        v125 = v17;
        (**((*((v39 + -8) as *mut i64) + 0x40) as *mut *mut *const ()))(v10,*((v39 + -0x10) as *mut u64),&mut v26,&mut v20);
        v35 = v10._0_8_;
        v33 = v10._8_8_ as *mut i64;
        if v10._0_8_ == 0 {
          v29 = v33;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_mapResourcerawInputSKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,&mut v29,0x1098aab70,0x1098aa108);
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa120);
        }
        if ((CONCAT71(v130,v129) != 0 && (v59 = CONCAT71(v132,v131), v59 != 0)) && (v58 = v59 * 0x21 + 0x29, v58 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v130,v129) + v59 * -0x20 + -0x20,v58,8);
        }
        v34[2] = v34[2] + 1;
        *((v53 + 0x10) as *mut i64) = *((v53 + 0x10) as *mut i64) + -1;
        if v34[2] == 0 {
          v34[2] = 0xffffffffffffffff;
          v10[8] = v32[0];
          v10._0_8_ = v30 as u64;
          v10._9_4_ = v32._1_4_;
          v10._13_3_ = v103 as [u8; 3];
          v11._1_4_ = v104;
          v11[0] = v103._3_1_;
          v11._5_4_ = v105;
          v11._9_4_ = v106;
          v11._13_3_ = v107;
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB13_6client3map6AnyMapEL_EINtNtB2C_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB4c_E11rustc_entryCsd3o7nXBhynO_6thread(&mut v20,&mut v34[0x5a],v10);
          if v19 as u8 != 0xff { // branch-flip
            v10._0_7_ = CONCAT43(v123,((v19 as u32) >> 8) as [u8; 3]);
            v40 = CONCAT71(v128,v27) as *mut i64;
            v48 = *v40 as *mut i64;
            v41 = v40[1];
            v44 = v41 & CONCAT71(v130,v129);
            v53 = *((v48 as i64 + v44) as *mut i64);
            v51 = CONCAT17(-(v53 < 0),CONCAT16(-((((v53 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v53 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v53 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v53 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v53 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v53 as u64) >> 8) as u8) < b'\0'),-((v53 as u8) < b'\0'))))))));
            if v51 == 0 {
              v53 = 8;
              loop {
                v44 = v44 + v53 & v41;
                v59 = *((v48 as i64 + v44) as *mut i64);
                v51 = CONCAT17(-(v59 < 0),CONCAT16(-((((v59 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v59 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v59 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v59 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v59 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v59 as u64) >> 8) as u8) < b'\0'),-((v59 as u8) < b'\0'))))))));
                v53 += 8;
                if !(v51 == 0) {
                  break;
                }
              }
            }
            v51 = (v51 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v51 & 0x5555555555555555) << 1;
            v51 = (v51 & 0xcccccccccccccccc) >> 2 | (v51 & 0x3333333333333333) << 2;
            v51 = (v51 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v51 & 0xf0f0f0f0f0f0f0f) << 4;
            v51 = (v51 & 0xff00ff00ff00ff00) >> 8 | (v51 & 0xff00ff00ff00ff) << 8;
            v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
            v51 = v44 + ((LZCOUNT(v51 >> 0x20 | v51 << 0x20) as u64) >> 3) & v41;
            v44 = *((v48 as i64 + v51) as *mut u8) as u64;
            if b'\0' <= *((v48 as i64 + v51) as *mut u8) {
              v53 = *v48;
              v44 = CONCAT17(-(v53 < 0),CONCAT16(-((((v53 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v53 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v53 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v53 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v53 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v53 as u64) >> 8) as u8) < b'\0'),-((v53 as u8) < b'\0'))))))));
              v44 = (v44 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v44 & 0x5555555555555555) << 1;
              v44 = (v44 & 0xcccccccccccccccc) >> 2 | (v44 & 0x3333333333333333) << 2;
              v44 = (v44 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v44 & 0xf0f0f0f0f0f0f0f) << 4;
              v44 = (v44 & 0xff00ff00ff00ff00) >> 8 | (v44 & 0xff00ff00ff00ff) << 8;
              v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
              v51 = (LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3;
              v44 = *((v48 as i64 + v51) as *mut u8) as u64;
            }
            v49 = ((v130 as [u8; 7]) >> 0x30) as u8;
            *((v48 as i64 + v51) as *mut u8) = v49 >> 1;
            *((v48 as i64 + (v51 - 8 & v41) + 8) as *mut u8) = v49 >> 1;
            v48 = &mut v48[v51 * -8];
            v48[-8] = v20 as i64;
            *(&mut v48[-7] as *mut u8) = v19 as u8;
            *((v48 as i64 + -0x37) as *mut u32) = v10._0_4_;
            *((v48 as i64 + -0x34) as *mut u32) = v123;
            v72 = SUB168(v14,0);
            v73 = SUB168(v14,8);
            v48[-6] = CONCAT71(v125,v124);
            v48[-5] = CONCAT71(v127,v126);
            *(&mut v48[-4] as *mut [u8; 16]) = v13;
            v48[-2] = v72;
            v48[-1] = v73;
            v60._0_8_ = v40[2] - (v44 & 1);
            v60._8_8_ = v40[3] + 1;
            *(&mut v40[2] as *mut [u8; 16]) = v60._0_16_;
          }
          else {
            v48 = CONCAT71(v125,v124) as *mut i64;
          }
          v123 = (v43 >> 0x20) as u32;
          v19 = v43 as u32;
          v20 = v1;
          v12._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EINtNtBR_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsd3o7nXBhynO_6thread(&mut v48[-4],&mut v20,v35,v33);
          v38 = SUB168(v12._0_16_,8);
          if SUB168(v12._0_16_,0) != 0 {
            if *v38 as *mut *const () != core::ptr::null_mut__ {
              (*(*v38 as *mut *const ()))();
            }
            if v38[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v12._0_16_,0),v38[1],v38[2]);
            }
          }
          v34[2] = v34[2] + 1;
          v53 = *v26;
          *v26 = v53 + -1;
          LORelease();
          if v53 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2q_(&mut v26);
          }
          /* kuna: unstructured goto to label_10509d890 */ panic!("kuna: unstructured goto to label_10509d890");
        }
        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098aa120);
      }
      v41 = v41 - 1 & v41;
    }
  }
  /* kuna: unstructured goto to label_10509db78 */ panic!("kuna: unstructured goto to label_10509db78");
// label_10509db40:
  if NEON_umaxv(CONCAT17(-(SUB161(v64._0_16_,7) == 0xff),CONCAT16(-(SUB161(v64._0_16_,6) == 0xff),CONCAT15(-(SUB161(v64._0_16_,5) == 0xff),CONCAT14(-(SUB161(v64._0_16_,4) == 0xff),CONCAT13(-(SUB161(v64._0_16_,3) == 0xff),CONCAT12(-(SUB161(v64._0_16_,2) == 0xff),CONCAT11(-(SUB161(v64._0_16_,1) == 0xff),-(SUB161(v64._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
    v59 += 8;
    v36 = v36 + v59 & v51;
    v64._0_8_ = *((v58 + v36) as *mut u64);
    v64._8_8_ = 0;
    v41 = CONCAT17(-((v64._0_8_ >> 0x38) as u8 == v49),CONCAT16(-((v64._0_8_ >> 0x30) as u8 == v49),CONCAT15(-((v64._0_8_ >> 0x28) as u8 == v49),CONCAT14(-((v64._0_8_ >> 0x20) as u8 == v49),CONCAT13(-((v64._0_8_ >> 0x18) as u8 == v49),CONCAT12(-((v64._0_8_ >> 0x10) as u8 == v49),CONCAT11(-((v64._0_8_ >> 8) as u8 == v49),-(v64._0_8_ as u8 == v49)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_10509db0c */ panic!("kuna: unstructured goto to label_10509db0c");
  }
  /* kuna: unstructured goto to label_10509db78 */ panic!("kuna: unstructured goto to label_10509db78");
}