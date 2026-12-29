// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100fe9644
// Symbol: __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient18fork_with_metadataNtCsd3o7nXBhynO_6thread10ThreadDataNtB1g_15ThreadForkPointECs8hsSsqM5tuH_9delta_app
// Demangled: <deltadb::client::LocalClient>::fork_with_metadata::<thread::ThreadData, thread::ThreadForkPoint>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient18fork_with_metadataNtCsd3o7nXBhynO_6thread10ThreadDataNtB1g_15ThreadForkPointECs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i64, mut a3: u64) // return-dupe
{
  let mut v1: u64; // x0 | x16
  let mut v2: *mut i64; // stack - 0x9f0 | stack - 0xae0 | x2 | x21 | x24
  let mut v3: u32; // stack - 0xc90 | w27
  let mut v4: u64; // tmp
  let mut v5: *mut u8; // tmp
  let mut v6: [u8; 16]; // q0 | q1 | stack - 0x9f0 | stack - 0xaa7 | stack - 0xad8 | stack - 0xb27 | stack - 0xb58 | x1:x0
  let mut v7: [u8; 16]; // d1 | q0 | q1 | stack - 0x9e0 | stack - 0xac8 | stack - 0xad0 | stack - 0xb48 | stack - 0xb50
  let mut v8: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x9d8 | stack - 0x9df | stack - 0x9e0 | stack - 0x9e4 | stack - 0x9e7 | stack - 0x9e8 | stack - 0x9f0 | stack - 0xa60 | stack - 0xaa7 | stack - 0xaa8 | stack - 0xad8 | stack - 0xb27 | stack - 0xb28 | w9 | x24 | x25 | x3
  let mut v9: [u8; 16]; // q0 | stack - 0x9f0 | stack - 0xb27 | stack - 0xb28
  let mut v10: [u8; 16]; // q1 | stack - 0x9e0 | stack - 0xb13 | stack - 0xb17 | stack - 0xb18 | stack - 0xb1f | stack - 0xb20
  let mut v11: [u8; 16]; // d0 | q0 | q1 | stack - 0x9c8 | stack - 0x9cf | stack - 0x9d0 | stack - 0x9d7 | stack - 0x9e0 | stack - 0xa48 | stack - 0xa50 | stack - 0xa93 | stack - 0xa97 | stack - 0xa98 | stack - 0xa9f | stack - 0xaa0 | stack - 0xb1f | stack - 0xb20
  let mut v12: *mut i64; // x8
  let mut v13: [u8; 16]; // q0 | q1 | q2 | ram 0x10956fc90 | stack - 0xc50
  let mut v14: [u8; 16]; // q0 | q1 | ram 0x10956fca0 | stack - 0xc60
  let mut v15: *mut u64; // stack - 0xb98 | x20
  let mut v16: u32; // stack - 0x9e8
  let mut v17: u8; // stack - 0x9c0 | stack - 0x9d8 | stack - 0x9e0
  let mut v18: [u8; 7]; // stack - 0x9c7 | stack - 0x9df
  let mut v19: [u8; 7]; // stack - 0x9bf | stack - 0x9d7 | stack - 0x9df
  let mut v20: [u8; 7]; // stack - 0x9b7 | stack - 0x9cf
  let mut v21: *mut i64; // d1 | stack - 0x9f0 | stack - 0xab0 | stack - 0xb30 | stack - 0xc38 | x1 | x10 | x11 | x12 | x19 | x24 | x9
  let mut v22: *mut i64; // d1 | stack - 0x9f0 | stack - 0xab0 | x25 | x8
  let mut v23: *mut i64; // d0 | stack - 0xae0 | stack - 0xb60 | x0
  let mut v24: u32; // stack - 0x9e8 | w19 | w9
  let mut v25: [u8; 16]; // q0 | stack - 0xc18
  let mut v26: *mut i64; // d0 | d1 | stack - 0x9f0 | stack - 0xb30 | x0 | x10 | x20 | x21 | x22 | x8
  let mut v27: [u64; 2]; // stack - 0xbe0 | x22 | x3
  let mut v28: [u8; 16]; // q0 | stack - 0xbf0
  let mut v29: [u8; 16]; // stack - 0xbc0
  let mut v30: i64; // stack - 0xb90 | stack - 0xc80 | x8
  let mut v31: i64; // stack - 0xb78 | stack - 0xc80 | x8
  let mut v32: i64; // q0 | q4 | stack - 0x9b8 | stack - 0xa28
  let mut v33: *mut i64; // d0 | stack - 0xae0 | x2 | x24 | x8
  let mut v34: u8; // stack - 0x9b8 | stack - 0x9d0
  let mut v35: u8; // stack - 0x9b0
  let mut v36: *mut u64; // stack - 0xb98 | x0 | x20 | x22
  let mut v37: [u8; 17]; // stack - 0x71
  let mut v38: *mut i64; // stack - 0x990 | stack - 0x9d0 | stack - 0x9f0 | stack - 0xab0 | stack - 0xb30 | stack - 0xc38 | x0 | x1 | x10 | x11 | x19 | x20 | x22 | x24 | x25 | x26 | x8 | x9
  let mut v39: *mut u64; // stack - 0xb98 | x0 | x22
  let mut v40: u64; // d0 | d1 | stack - 0x988 | stack - 0x990 | stack - 0xa01 | stack - 0xa60 | stack - 0xa98 | x0 | x25 | x8
  let mut v41: *mut u64; // x0 | x1 | x24
  let mut v42: i64; // x0 | x15 | x21 | x25
  let mut v43: u8; // w8
  let mut v44: u64; // stack - 0x988 | stack - 0x9e8 | stack - 0xad8 | x11 | x13 | x20 | x25 | x3 | x8 | x9
  let mut v45: u64; // d0 | stack - 0xc78 | x10 | x11 | x12 | x14 | x15 | x16 | x17 | x20 | x8 | x9
  let mut v46: i64; // stack - 0x9d0 | stack - 0x9e8 | stack - 0xb18 | stack - 0xc80 | tmp_ldxn | x0 | x19 | x20 | x26 | x8
  let mut v47: bool; // w10
  let mut v48: *mut i64; // x11
  let mut v49: u8; // b0 | d0 | h0 | s0 | stack - 0x9c8 | stack - 0x9e0 | stack - 0xaa8 | stack - 0xb28 | w0 | w10 | w11 | w13 | w24 | w8
  let mut v50: u8; // b0 | b1 | d0 | h0 | h1 | s0 | w14
  let mut v51: u8; // stack - 0x9b8 | stack - 0x9d0 | stack - 0x9e8 | w19
  let mut v52: u64; // d0 | d2 | x0 | x10 | x11 | x12 | x14 | x17 | x19 | x20 | x23 | x8
  let mut v53: *mut u64; // stack - 0xb70 | stack - 0xc78 | x1 | x19 | x24 | x9
  let mut v54: u64; // stack - 0xc78 | x12 | x13 | x20 | x8 | x9
  let mut v55: i64; // d0 | stack - 0xc98 | tmp_ldxn | x10 | x15 | x19 | x20 | x21 | x23 | x28 | x8
  let mut v56: *mut i64; // stack - 0xc70 | x10 | x21 | x23 | x8
  let mut v57: *mut i64; // stack - 0x9d0 | stack - 0xb88 | stack - 0xc78 | stack - 0xc90 | x19 | x23 | x8 | x9
  let mut v58: i64; // d0 | x1 | x12 | x13 | x15 | x26
  let mut v59: i64; // d0 | stack - 0x9d8 | tmp_ldxn | x1 | x10 | x11 | x13 | x16 | x21 | x25 | x8 | x9
  let mut v60: [u8; 16]; // d0 | q0
  let mut v61: [u8; 16]; // d1 | q1
  let mut v62: u8; // h1 | s1
  let mut v63: u8; // s1
  let mut v64: u8; // d1 | s1
  let mut v65: u8; // d1
  let mut v66: u8; // d1
  let mut v67: u8; // d1
  let mut v68: u8; // d1
  let mut v69: i64; // d0 | stack - 0xc60
  let mut v70: i64; // q0 | stack - 0xc58
  let mut v71: [u8; 16]; // q1 | stack - 0xc08
  let mut v72: u64; // stack - 0xbf8 | x8
  let mut v73: [u8; 16]; // q1 | stack - 0xbd0
  let mut v74: [u8; 16]; // q1 | stack - 0xbb0 | stack - 0xbd0
  let mut v75: *mut i64; // stack - 0xb88 | stack - 0xc78 | x23 | x9
  let mut v76: i64; // stack - 0xb80 | x8
  let mut v77: *mut u64; // stack - 0xb70 | stack - 0xc78 | x19 | x9
  let mut v78: i64; // stack - 0xb68 | x8
  let mut v79: u64; // q0 | stack - 0xad8 | stack - 0xb58
  let mut v80: u64; // d1 | stack - 0xad0 | stack - 0xb50
  let mut v81: u64; // q1 | stack - 0xac8 | stack - 0xb48
  let mut v82: u64; // stack - 0xac0 | stack - 0xb40 | x8 | x9
  let mut v83: u8; // stack - 0xaa8 | stack - 0xb28 | w11 | w8
  let mut v84: [u8; 7]; // stack - 0xaa7 | stack - 0xb27
  let mut v85: u8; // stack - 0x9e0 | stack - 0xaa0 | stack - 0xb20
  let mut v86: [u8; 7]; // stack - 0x9df | stack - 0xa9f | stack - 0xb1f
  let mut v87: u8; // stack - 0x9d8 | stack - 0xa98 | stack - 0xb18
  let mut v88: u32; // stack - 0xa97 | stack - 0xb17
  let mut v89: [u8; 3]; // stack - 0xa93 | stack - 0xb13
  let mut v90: u64; // d0 | stack - 0xa90 | stack - 0xb10
  let mut v91: u64; // q0 | stack - 0xa88 | stack - 0xb08
  let mut v92: u64; // d1 | stack - 0xa80 | stack - 0xb00
  let mut v93: u64; // q1 | stack - 0xa78 | stack - 0xaf8
  let mut v94: u64; // stack - 0xa70 | stack - 0xaf0 | x8
  let mut v95: u64; // q0 | stack - 0xa60 | stack - 0xad8 | x25 | x3
  let mut v96: u64; // d1 | stack - 0x9b8 | stack - 0xad0 | stack - 0xc20 | x8
  let mut v97: u64; // q1 | stack - 0xac8
  let mut v98: u64; // stack - 0xac0 | x8
  let mut v99: u8; // stack - 0xaa8 | w0 | w10 | w11 | w24
  let mut v100: [u8; 7]; // stack - 0xaa7
  let mut v101: u8; // stack - 0x9e0 | stack - 0xaa0
  let mut v102: [u8; 7]; // stack - 0x9df | stack - 0xa9f
  let mut v103: u8; // stack - 0x9d8 | stack - 0xa98
  let mut v104: u32; // stack - 0xa97 | w5
  let mut v105: [u8; 3]; // stack - 0xa93
  let mut v106: u64; // d0 | stack - 0xa90
  let mut v107: u64; // q0 | stack - 0xa88
  let mut v108: u64; // d1 | stack - 0xa80
  let mut v109: u64; // q1 | stack - 0xa78
  let mut v110: u64; // stack - 0xa70 | x8
  let mut v111: i64; // d1 | d5 | q0 | stack - 0x9d0 | stack - 0xa40
  let mut v112: i64; // q1 | q5 | stack - 0x9c8 | stack - 0xa38
  let mut v113: i64; // d0 | d4 | stack - 0x9c0 | stack - 0xa30
  let mut v114: i64; // d0 | d3 | stack - 0x9b0 | stack - 0xa20
  let mut v115: i64; // q0 | q3 | stack - 0x9a8 | stack - 0xa18
  let mut v116: i64; // d2 | stack - 0x9a0 | stack - 0xa10
  let mut v117: [u8; 7]; // stack - 0xa08
  let mut v118: u8; // stack - 0x988 | stack - 0xa01
  let mut v119: [u8; 7]; // stack - 0x987 | stack - 0xa00
  let mut v120: u32; // stack - 0x9e4 | stack - 0xa5d | w8 | w9
  let mut v121: u8; // stack - 0x9c8 | stack - 0x9e0 | stack - 0xaa8 | stack - 0xb20
  let mut v122: [u8; 7]; // stack - 0x9c7 | stack - 0x9df | stack - 0xaa7 | stack - 0xb1f
  let mut v123: u8; // stack - 0x9c0 | stack - 0x9d8 | stack - 0xaa0 | stack - 0xb18
  let mut v124: [u8; 7]; // stack - 0x9bf | stack - 0x9d7 | stack - 0xa9f
  let mut v125: [u8; 7]; // stack - 0x9b7 | stack - 0x9cf
  let mut v126: u8; // stack - 0x9c8
  let mut v127: [u8; 7]; // stack - 0x9c7
  let mut v128: u8; // stack - 0x9c0
  let mut v129: [u8; 7]; // stack - 0x9bf
  let mut v130: u8; // stack - 0x9b8
  let mut v131: [u8; 7]; // stack - 0x9b7
  let mut v132: [u8; 7]; // stack - 0x9af
  let mut v133: u8; // stack - 0x9a8
  let mut v134: [u8; 7]; // stack - 0x9a7
  let mut v135: u8; // stack - 0x9a0
  let mut v136: [u8; 7]; // stack - 0x99f
  let mut v137: u8; // stack - 0x998
  let mut v138: [u8; 6]; // stack - 0x997
  let mut v139: u8; // stack - 0x988 | stack - 0x991 | stack - 0xa01
  let mut v140: u8; // stack - 0x990
  let mut v141: [u8; 6]; // stack - 0x98f
  let mut v142: u8; // stack - 0x989
  let mut v143: u8; // stack - 0x988
  let mut v144: [u8; 7]; // stack - 0x987 | stack - 0xa00
  let mut v145: *mut i64; // d0 | d3 | stack - 0x980 | x10
  let mut v146: i64; // q0 | q3 | stack - 0x978 | x9
  let mut v147: u64; // stack - 0x970 | x12
  
  v21 = core::ptr::null_mut__;
  v84 = 0;
  v83 = 1;
  v86 = 0;
  v85 = 0;
  v38 = __RINvXs1m_Csd3o7nXBhynO_6threadNtB7_15ThreadForkPointNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(a3,&mut v21) as *mut i64;
  if v38 == core::ptr::null_mut__ {
    if 0x1001 <= CONCAT71(v86,v85) {
      v120 = 0x80000000;
      v24 = 2;
      /* kuna: unstructured goto to label_100fe975c */ panic!("kuna: unstructured goto to label_100fe975c");
    }
    v8[8] = v83;
    v8._0_8_ = v21 as u64;
    v8._9_7_ = v84;
    v11._1_7_ = v86;
    v11[0] = v85;
    __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v24,v8);
    v20 = v125;
    v51 = v34;
    v19 = v124;
    v17 = v123;
    v18 = v122;
    v49 = v121;
    v16 = v24;
    v46 = CONCAT44(v120,v24);
    v96 = CONCAT71(v125,v34);
    v55 = a2[0x130];
    if 0x7fffffffffffffff <= *((v55 + 0x10) as *mut u64) { // branch-flip
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10957cac8);
// label_100feab2c:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10957c988);
// label_100feab38:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc30);
// label_100feab44:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc48);
// label_100feab50:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc60);
// label_100feab5c:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc78);
// label_100feab68:
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fda0);
      v38 = a2;
// label_100feab74:
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fd10);
// label_100feab80:
      v21 = v38;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_mapResourcerawInputSKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,&mut v21,0x10957bf58,0x10956fce0);
// label_100feaba8:
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fcf8);
    }
    else {
      *((v55 + 0x10) as *mut u64) = *((v55 + 0x10) as *mut u64) + 1;
      __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,v55 + 0x280);
      *((v55 + 0x10) as *mut i64) = *((v55 + 0x10) as *mut i64) + -1;
      v56 = *a1 as *mut i64;
      v38 = __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion13max_timestamp(v25) as *mut i64;
      __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client8actor_id(&mut v24 as i64 + 1,&mut v56[2]);
      v26 = v38;
      v24 = CONCAT31(v24._1_3_,1);
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock7observe(&mut v56[0xa7],&mut v26);
      if 0x7fffffffffffffff <= *((a2[0x130] + 0x10) as *mut u64) {
        /* kuna: unstructured goto to label_100feab2c */ panic!("kuna: unstructured goto to label_100feab2c");
      }
      v28._0_16_ = *((a2[0x130] + 0x460) as *mut [u8; 16]);
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock4next(v27,&mut v56[0xa7]);
      v74._0_16_ = v73._0_16_;
      if 0x7fffffffffffffff <= *((a2[0x130] + 0x10) as *mut u64) {
        /* kuna: unstructured goto to label_100feab38 */ panic!("kuna: unstructured goto to label_100feab38");
      }
      v3 = *((a2[0x130] + 0x2a8) as *mut u32);
      v39 = __RNvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB6_11LocalClient14track_timeline(a1,v28,v29,v27[0],__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client25supported_history_version(&mut v56[2]),0) as *mut u64;
      v36 = v39;
      v44 = *v39;
      *v39 = v44 + 1;
      if 0xffffffffffffffff <= v44 {
        (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v55 = a2[0x130];
      if 0x7fffffffffffffff <= *((v55 + 0x10) as *mut u64) {
        /* kuna: unstructured goto to label_100feab44 */ panic!("kuna: unstructured goto to label_100feab44");
      }
      *((v55 + 0x10) as *mut u64) = *((v55 + 0x10) as *mut u64) + 1;
      v26 = *((v55 + 0x2b0) as *mut *mut i64);
      v59 = v26 as i64 + *((v55 + 0x2b8) as *mut i64) + 1;
      v58 = *v26;
      v44 = CONCAT17(-(0 <= v58),CONCAT16(-(b'\0' <= (((v58 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v58 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v58 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v58 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v58 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v58 as u64) >> 8) as u8)),-(b'\0' <= (v58 as u8))))))))) & 0x8080808080808080;
      v120 = (v44 >> 0x20) as u32;
      v24 = v44 as u32;
      v122 = ((&mut v26[1] as u64) >> 8) as [u8; 7];
      v121 = &mut v26[1] as u8;
      v124 = ((v59 as u64) >> 8) as [u8; 7];
      v123 = v59 as u8;
      v125 = ((*((v55 + 0x2c8) as *mut u64) as u64) >> 8) as [u8; 7];
      v34 = *((v55 + 0x2c8) as *mut u64) as u8;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_INtNtB6_5boxed3BoxDNtNtB15_6client11AnyRegisterEL_EEEE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v30,&mut v26);
      *((v55 + 0x10) as *mut i64) = *((v55 + 0x10) as *mut i64) + -1;
      v55 = a2[0x130];
      if 0x7fffffffffffffff <= *((v55 + 0x10) as *mut u64) {
        /* kuna: unstructured goto to label_100feab50 */ panic!("kuna: unstructured goto to label_100feab50");
      }
      *((v55 + 0x10) as *mut u64) = *((v55 + 0x10) as *mut u64) + 1;
      v38 = *((v55 + 0x2d0) as *mut *mut i64);
      v145 = &mut v38[1];
      v59 = *v38;
      v146 = v38 as i64 + *((v55 + 0x2d8) as *mut i64) + 1;
      v44 = CONCAT17(-(0 <= v59),CONCAT16(-(b'\0' <= (((v59 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v59 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v59 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v59 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v59 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v59 as u64) >> 8) as u8)),-(b'\0' <= (v59 as u8))))))))) & 0x8080808080808080;
      v147 = *((v55 + 0x2e8) as *mut u64);
      v142 = ((v38 as u64) >> 0x38) as u8;
      v141 = ((v38 as u64) >> 8) as [u8; 6];
      v140 = SUB81(v38,0);
      v144 = (v44 >> 8) as [u8; 7];
      v143 = v44 as u8;
      v26 = core::ptr::null_mut__;
      v129 = 0;
      v128 = 0;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history5MapIdNtNtCs8Mbv00yxnRz_4core3any6TypeIdEEINtB2_12SpecFromIterBU_INtNtNtNtB1D_4iter8adapters7flatten7FlatMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterBV_INtB3g_7HashMapB1z_INtNtB6_5boxed3BoxDNtNtNtBZ_6client3map6AnyMapEL_EINtNtB1D_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEINtNtB2B_3map3MapINtB3g_4KeysB1z_B4r_ENCNCINvMs18_B4O_NtB4O_11LocalClient18fork_from_metadataNtCsd3o7nXBhynO_6thread10ThreadDataE00ENCB72_0EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v31,&mut v26);
      *((v55 + 0x10) as *mut i64) = *((v55 + 0x10) as *mut i64) + -1;
      v55 = a2[0x130];
      if 0x7fffffffffffffff <= *((v55 + 0x10) as *mut u64) {
        /* kuna: unstructured goto to label_100feab5c */ panic!("kuna: unstructured goto to label_100feab5c");
      }
      *((v55 + 0x10) as *mut u64) = *((v55 + 0x10) as *mut u64) + 1;
      if v39[2] != 0 {
        /* kuna: unstructured goto to label_100feab68 */ panic!("kuna: unstructured goto to label_100feab68");
      }
      v39[2] = 0xffffffffffffffff;
      v59 = **((v55 + 0x268) as *mut *mut i64);
      **((v55 + 0x268) as *mut *mut i64) = v59 + 1;
      if v59 < 0 {
        (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
        return;
      }
      v52 = *((v55 + 0x268) as *mut u64);
      v59 = *(v39[0x4d] as *mut i64);
      *(v39[0x4d] as *mut i64) = v59 + -1;
      LORelease();
      v44 = v27[0];
      if v59 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1O_13RegisterEntryNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(&mut v39[0x4d]);
        v44 = v27[0];
      }
      v39[0x4d] = v52;
      v59 = **((v55 + 0x270) as *mut *mut i64);
      **((v55 + 0x270) as *mut *mut i64) = v59 + 1;
      if v59 < 0 {
        (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
        return;
      }
      v52 = *((v55 + 0x270) as *mut u64);
      v59 = *(v39[0x4e] as *mut i64);
      *(v39[0x4e] as *mut i64) = v59 + -1;
      LORelease();
      if v59 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBJ_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtBL_9allocator12ArcAllocatorEB3y_EE9drop_slowB1Q_(&mut v39[0x4e]);
      }
      v39[0x4e] = v52;
      v59 = **((v55 + 0x260) as *mut *mut i64);
      **((v55 + 0x260) as *mut *mut i64) = v59 + 1;
      if v59 < 0 {
        (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
        return;
      }
      v52 = *((v55 + 0x260) as *mut u64);
      v59 = *(v39[0x4c] as *mut i64);
      *(v39[0x4c] as *mut i64) = v59 + -1;
      LORelease();
      if v59 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdINtNtB1Q_4text4TextNtNtB1Q_5delta7DeltaIdNtNtBL_9allocator12ArcAllocatorEB3g_EE9drop_slowB1Q_(&mut v39[0x4c]);
      }
      v39[0x4c] = v52;
      v59 = **((v55 + 0x278) as *mut *mut i64);
      **((v55 + 0x278) as *mut *mut i64) = v59 + 1;
      if v59 < 0 {
        (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
        return;
      }
      v52 = *((v55 + 0x278) as *mut u64);
      v59 = *(v39[0x4f] as *mut i64);
      *(v39[0x4f] as *mut i64) = v59 + -1;
      LORelease();
      if v59 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1O_16WorktreeSnapshotNtNtBL_9allocator12ArcAllocatorNtB1O_12WorktreeFileEB2V_EE9drop_slowB1Q_(&mut v39[0x4f]);
      }
      v39[0x4f] = v52;
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBT_6client11AnyRegisterEL_EEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v39[0x56]);
      v14 = dat_10956fca0;
      v13 = dat_10956fc90;
      *(&mut v39[0x56] as *mut [u8; 16]) = dat_10956fc90;
      *(&mut v39[0x58] as *mut [u8; 16]) = v14;
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBT_6client3map6AnyMapEL_EINtNtB2s_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEENtNtNtB2s_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v39[0x5a]);
      *(&mut v39[0x5a] as *mut [u8; 16]) = v13;
      *(&mut v39[0x5c] as *mut [u8; 16]) = v14;
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history8BufferIdNtNtBT_6client15BufferObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v39[0x5e]);
      *(&mut v39[0x5e] as *mut [u8; 16]) = v13;
      *(&mut v39[0x60] as *mut [u8; 16]) = v14;
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtBT_6client17RegisterObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v39[0x62]);
      *(&mut v39[0x62] as *mut [u8; 16]) = v13;
      *(&mut v39[100] as *mut [u8; 16]) = v14;
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtBT_6client17RegisterObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v39[0x66]);
      *(&mut v39[0x66] as *mut [u8; 16]) = v13;
      *(&mut v39[0x68] as *mut [u8; 16]) = v14;
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client13WriteObserverENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v39[3]);
      if v39[3] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[4],v39[3] << 5,8);
      }
      v52 = 8;
      v39[3] = 0;
      v39[4] = 8;
      v39[5] = 0;
      v45 = *((v55 + 0x58) as *mut u64);
      if v45 != 0 {
        v59 = *((v55 + 0x50) as *mut i64);
        v38 = (v45 * 0x80) as *mut i64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v38,8);
        if v52 == 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v38); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v58 = 0;
        v54 = v45;
        loop {
          if v38 as i64 - v58 == 0 {
            break;
          }
          v54 -= 1;
          v42 = v59 + 0x80;
          v57 = (v52 + v58) as *mut i64;
          v40 = *((v59 + 0x60) as *mut u64);
          v142 = ((v40 as u64) >> 0x38) as u8;
          v141 = ((v40 as u64) >> 8) as [u8; 6];
          v140 = v40 as u8;
          v144 = ((*((v59 + 0x68) as *mut u64) as u64) >> 8) as [u8; 7];
          v143 = *((v59 + 0x68) as *mut u64) as u8;
          v145 = *((v59 + 0x70) as *mut *mut i64);
          v146 = *((v59 + 0x78) as *mut i64);
          v111 = *((v59 + 0x20) as *mut i64);
          v11._8_8_ = *((v59 + 0x18) as *mut u64);
          v113 = SUB168(*((v59 + 0x28) as *mut [u8; 16]),8);
          v112 = SUB168(*((v59 + 0x28) as *mut [u8; 16]),0);
          __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v32,v59 + 0x38);
          __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v8,v59);
          v26 = v8._0_8_ as *mut i64;
          v120 = SUB164(v8._0_16_,0xc);
          v24 = SUB164(v8._0_16_,8);
          v124 = SUB167(v11._0_16_,9);
          v123 = SUB161(v11._0_16_,8);
          v122 = SUB167(v11._0_16_,1);
          v121 = SUB161(v11._0_16_,0);
          v132 = ((v114 as u64) >> 8) as [u8; 7];
          v35 = v114 as u8;
          v134 = ((v115 as u64) >> 8) as [u8; 7];
          v133 = v115 as u8;
          v136 = ((v116 as u64) >> 8) as [u8; 7];
          v135 = v116 as u8;
          v139 = v118;
          v138 = ((v117 as [u8; 7]) >> 8) as [u8; 6];
          v137 = v117 as u8;
          v125 = ((v111 as u64) >> 8) as [u8; 7];
          v34 = v111 as u8;
          v127 = ((v112 as u64) >> 8) as [u8; 7];
          v126 = v112 as u8;
          v129 = ((v113 as u64) >> 8) as [u8; 7];
          v128 = v113 as u8;
          v131 = ((v32 as u64) >> 8) as [u8; 7];
          v130 = v32 as u8;
          v57[8] = v114;
          v57[9] = v115;
          v57[10] = v116;
          v57[0xb] = CONCAT17(v118,v117);
          v57[0xc] = CONCAT17(v142,CONCAT61(v141,v140));
          v57[0xd] = CONCAT71(v144,v143);
          v57[0xe] = v145 as i64;
          v57[0xf] = v146;
          *v57 = v8._0_8_;
          v57[1] = v8._8_8_;
          *(&mut v57[2] as *mut [u8; 16]) = v11._0_16_;
          v58 += 0x80;
          v57[4] = v111;
          v57[5] = v112;
          v57[6] = v113;
          v57[7] = v32;
          v59 = v42;
          if !(v54 != 0) {
            break;
          }
        }
      }
      v54 = v39[0xb];
      if v54 != 0 {
        v38 = v39[10] as *mut i64;
        loop {
          if 2 <= (v38[0xb] as u64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[7],v38[0xb] << 5,8);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v38);
          if *v38 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[1],*v38 * 0x110,8);
          }
          v38 = &mut v38[0x10];
          v54 -= 1;
          if !(v54 != 0) {
            break;
          }
        }
      }
      v38 = core::ptr::null_mut__;
      if v39[9] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[10],v39[9] << 7,8);
      }
      v39[9] = v45;
      v39[10] = v52;
      v39[0xb] = v45;
      __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v25);
      v6._0_16_ = *((v55 + 0xa8) as *mut [u8; 16]);
      v7._0_16_ = *((v55 + 0xb8) as *mut [u8; 16]);
      v120 = SUB164(v6._0_16_,0xc);
      v24 = SUB164(v6._0_16_,8);
      v26 = SUB168(v6._0_16_,0);
      v124 = SUB167(v7._0_16_,9);
      v123 = SUB161(v7._0_16_,8);
      v122 = SUB167(v7._0_16_,1);
      v121 = SUB161(v7._0_16_,0);
      __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v25);
      v106 = CONCAT71(v125,v34);
      v107 = CONCAT71(v127,v126);
      v108 = CONCAT71(v129,v128);
      v109 = CONCAT71(v131,v130);
      v110 = CONCAT71(v132,v35);
      v22 = v26;
      v100 = (CONCAT44(v120,v24) >> 8) as [u8; 7];
      v99 = v24 as u8;
      v105 = ((v124 as [u8; 7]) >> 0x20) as [u8; 3];
      v104 = v124 as u32;
      v103 = v123;
      v102 = v122;
      v101 = v121;
      if v46 == 0 {
        v51 = 2;
// label_100fe9d44:
        v23 = v33;
        v79 = v95;
        v80 = v96;
        v81 = v97;
        v82 = v98;
        v90 = v106;
        v91 = v107;
        v92 = v108;
        v93 = v109;
        v94 = v110;
        v21 = v22;
        v84 = v100;
        v83 = v99;
        v86 = v102;
        v85 = v101;
        v89 = v105;
        v88 = v104;
        v87 = v103;
        v26 = v8._0_8_ as *mut i64;
        v120 = SUB164(v8._0_16_,0xc);
        v24 = SUB164(v8._0_16_,8);
        v122 = SUB167(v11._0_16_,1);
        v121 = SUB161(v11._0_16_,0);
        v124 = SUB167(v11._0_16_,9);
        v123 = SUB161(v11._0_16_,8);
        v141 = ((v119 as [u8; 7]) >> 8) as [u8; 6];
        v140 = v119 as u8;
        v134 = ((v115 as u64) >> 8) as [u8; 7];
        v133 = v115 as u8;
        v132 = ((v114 as u64) >> 8) as [u8; 7];
        v35 = v114 as u8;
        v139 = v118;
        v138 = ((v117 as [u8; 7]) >> 8) as [u8; 6];
        v137 = v117 as u8;
        v136 = ((v116 as u64) >> 8) as [u8; 7];
        v135 = v116 as u8;
        v127 = ((v112 as u64) >> 8) as [u8; 7];
        v126 = v112 as u8;
        v125 = ((v111 as u64) >> 8) as [u8; 7];
        v34 = v111 as u8;
        v131 = ((v32 as u64) >> 8) as [u8; 7];
        v130 = v32 as u8;
        v129 = ((v113 as u64) >> 8) as [u8; 7];
        v128 = v113 as u8;
        v43 = *(&mut v39[0x2d] as *mut u8);
        if v43 != 0xff {
          if 2 <= v39[0x47] {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[0x43],v39[0x47] << 5,8);
            v43 = *(&mut v39[0x2d] as *mut u8);
          }
          if (v43 != 0x2 && (2 <= v39[0x34])) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[0x30],v39[0x34] << 5,8);
          }
          if *(&mut v39[0x36] as *mut u8) != 0x2 {
            if 2 <= v39[0x41] {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[0x3d],v39[0x41] << 5,8);
            }
            (**((v39[0x39] + 0x20) as *mut *mut *const ()))(v39[0x3c],v39[0x3a],v39[0x3b]);
          }
        }
        v39[0x30] = v90;
        v39[0x31] = v91;
        v39[0x32] = v92;
        v39[0x33] = v93;
        v39[0x2c] = v21 as u64;
        v39[0x2d] = CONCAT71(v84,v83);
        v39[0x2e] = CONCAT71(v86,v85);
        v39[0x2f] = CONCAT35(v89,CONCAT41(v88,v87));
        v39[0x34] = v94;
        v39[0x35] = v38 as u64;
        *(&mut v39[0x36] as *mut u8) = v51;
        v39[0x42] = CONCAT62(v141,CONCAT11(v140,v139));
        *((v39 as i64 + 0x1f1) as *mut u64) = CONCAT71(v132,v35);
        *((v39 as i64 + 0x1f9) as *mut u64) = CONCAT71(v134,v133);
        *((v39 as i64 + 0x201) as *mut u64) = CONCAT71(v136,v135);
        *((v39 as i64 + 0x209) as *mut u64) = CONCAT17(v139,CONCAT61(v138,v137));
        *((v39 as i64 + 0x1b1) as *mut *mut i64) = v26;
        *((v39 as i64 + 0x1b9) as *mut u64) = CONCAT44(v120,v24);
        *((v39 as i64 + 0x1c1) as *mut u64) = CONCAT71(v122,v121);
        *((v39 as i64 + 0x1c9) as *mut u64) = CONCAT71(v124,v123);
        *((v39 as i64 + 0x1d1) as *mut u64) = CONCAT71(v125,v34);
        *((v39 as i64 + 0x1d9) as *mut u64) = CONCAT71(v127,v126);
        *((v39 as i64 + 0x1e1) as *mut u64) = CONCAT71(v129,v128);
        *((v39 as i64 + 0x1e9) as *mut u64) = CONCAT71(v131,v130);
        v39[0x47] = v82;
        v6._8_8_ = v79;
        v6._0_8_ = v23 as u64;
        v7._8_8_ = v81;
        v7._0_8_ = v80;
        *(&mut v39[0x43] as *mut [u8; 16]) = v6._0_16_;
        *(&mut v39[0x45] as *mut [u8; 16]) = v7._0_16_;
        if 2 <= v39[0x54] {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*(&mut v39[0x50] as *mut [u8; 16]) as *mut u64),v39[0x54] << 5,8);
        }
        v18 = v122;
        v49 = v121;
        *(&mut v39[0x50] as *mut [u8; 16]) = v25._0_16_;
        *(&mut v39[0x52] as *mut [u8; 16]) = v71._0_16_;
        v39[0x54] = v72;
        *(&mut v39[0x55] as *mut u32) = v3;
        v39[2] = v39[2] + 1;
        *((v55 + 0x10) as *mut i64) = *((v55 + 0x10) as *mut i64) + -1;
        v121 = a1 as u8;
        v17 = v121;
        v122 = ((a1 as u64) >> 8) as [u8; 7];
        v19 = v122;
        v121 = v49;
        v122 = v18;
        if v76 != 0 {
          v38 = &mut v56[0xa8];
          v57 = v75;
// label_100fe9f7c:
          loop {
            v49 = *(&mut v57[1] as *mut u8);
            if v49 == 0xff {
              break;
            }
            v21 = *v57 as *mut i64;
            v6._0_16_ = *((v57 as i64 + 9) as *mut [u8; 16]);
            v86 = SUB167(v6._0_16_,8);
            v85 = SUB161(v6._0_16_,7);
            v84 = SUB167(v6._0_16_,0);
            v46 = v57[3];
            v89 = ((v46 as u64) >> 0x28) as [u8; 3];
            v88 = ((v46 as u64) >> 8) as u32;
            v87 = v46 as u8;
            v52 = v39[2];
            v83 = v49;
            if 0x7fffffffffffffff <= v52 {
              __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fd28);
              /* kuna: unstructured goto to label_100feaa94 */ panic!("kuna: unstructured goto to label_100feaa94");
            }
            v39[2] = v52 + 1;
            v46 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE3getB1b_ECs8hsSsqM5tuH_9delta_app(v39[0x4d],&mut v21);
            if v46 != 0 {
              (*(**((v46 + 0x20) as *mut *mut u64) as *mut *const ()))(&mut v22,v46 + 0x38,*((v46 + 0x28) as *mut u64),*((v46 + 0x30) as *mut u64));
              v39[2] = v39[2] - 1;
              v46 = a2[0x130];
              v52 = *((v46 + 0x10) as *mut u64);
              if v52 <= 0x7ffffffffffffffe {
                *((v46 + 0x10) as *mut u64) = v52 + 1;
                if *((v46 + 0x2c8) as *mut i64) != 0 {
                  if v83 as u64 != 2 { // branch-flip
                    v45 = v83 as u64 ^ (((v21 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v21 as i64 * 0x2f9836e4e44152a0);
                    if v83 & 1 != 0 { // branch-flip
                      v54 = CONCAT17(v85,v84) ^ (v45 * 0x517cc1b727220a95 >> 0x3b | v45 * 0x2f9836e4e44152a0);
                      v45 = CONCAT17(v87,v86);
                    }
                    else {
                      v45 = (v45 * 0x517cc1b727220a95 >> 0x3b | v45 * 0x2f9836e4e44152a0) ^ 0x14;
                      v45 = CONCAT17(v85,v84) ^ (v45 * 0x517cc1b727220a95 >> 0x3b | v45 * 0x2f9836e4e44152a0);
                      v54 = CONCAT17(v87,v86) ^ (v45 * 0x517cc1b727220a95 >> 0x3b | v45 * 0x2f9836e4e44152a0);
                      v45 = v88 as u64;
                    }
                    v45 ^= v54 * 0x517cc1b727220a95 >> 0x3b | v54 * 0x2f9836e4e44152a0;
                  }
                  else {
                    v45 = CONCAT17(v85,v84) ^ 0xa230ac173e8d4844;
                    v45 = CONCAT17(v87,v86) ^ (v45 * 0x517cc1b727220a95 >> 0x3b | v45 * 0x2f9836e4e44152a0);
                  }
                  v45 *= 0x517cc1b727220a95;
                  v54 = *((v46 + 0x2b8) as *mut u64);
                  v55 = *((v46 + 0x2b0) as *mut i64);
                  v49 = (v45 >> 0x39) as u8;
                  if v83 != 2 { // branch-flip
                    if v83 & 1 != 0 { // branch-flip
                      v59 = 0;
                      v45 &= v54;
                      v5 = (v55 + v45) as *mut u8;
                      v50 = *v5;
                      v62 = v5[1];
                      v63 = v5[2];
                      v64 = v5[3];
                      v65 = v5[4];
                      v66 = v5[5];
                      v67 = v5[6];
                      v68 = v5[7];
                      v1 = CONCAT17(-(v68 == v49),CONCAT16(-(v67 == v49),CONCAT15(-(v66 == v49),CONCAT14(-(v65 == v49),CONCAT13(-(v64 == v49),CONCAT12(-(v63 == v49),CONCAT11(-(v62 == v49),-(v50 == v49)))))))) & 0x8080808080808080;
// label_100fea0f4:
                      if v1 != 0 {
                        v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
                        v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                        v58 = v55 + (v45 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v54) * -0x30;
                        if ((*((v58 + -0x28) as *mut u8) != 2 && (v21 == *((v58 + -0x30) as *mut *mut i64) && v83 == *((v58 + -0x28) as *mut u8))) && (CONCAT17(v87,v86) == *((v58 + -0x1f) as *mut i64) && CONCAT17(v85,v84) == *((v58 + -0x27) as *mut i64))) {
                          /* kuna: unstructured goto to label_100fea270 */ panic!("kuna: unstructured goto to label_100fea270");
                        }
                        v1 = v1 - 1 & v1;
                        /* kuna: unstructured goto to label_100fea0f4 */ panic!("kuna: unstructured goto to label_100fea0f4");
                      }
                      if NEON_umaxv(CONCAT17(-(v68 == 0xff),CONCAT16(-(v67 == 0xff),CONCAT15(-(v66 == 0xff),CONCAT14(-(v65 == 0xff),CONCAT13(-(v64 == 0xff),CONCAT12(-(v63 == 0xff),CONCAT11(-(v62 == 0xff),-(v50 == 0xff)))))))),1) & 1 == 0 {
                        v59 += 8;
                        v45 = v45 + v59 & v54;
                        v5 = (v55 + v45) as *mut u8;
                        v50 = *v5;
                        v62 = v5[1];
                        v63 = v5[2];
                        v64 = v5[3];
                        v65 = v5[4];
                        v66 = v5[5];
                        v67 = v5[6];
                        v68 = v5[7];
                        v1 = CONCAT17(-(v68 == v49),CONCAT16(-(v67 == v49),CONCAT15(-(v66 == v49),CONCAT14(-(v65 == v49),CONCAT13(-(v64 == v49),CONCAT12(-(v63 == v49),CONCAT11(-(v62 == v49),-(v50 == v49)))))))) & 0x8080808080808080;
                        /* kuna: unstructured goto to label_100fea0f4 */ panic!("kuna: unstructured goto to label_100fea0f4");
                      }
                    }
                    else {
                      v59 = 0;
                      v45 &= v54;
                      v5 = (v55 + v45) as *mut u8;
                      v50 = *v5;
                      v62 = v5[1];
                      v63 = v5[2];
                      v64 = v5[3];
                      v65 = v5[4];
                      v66 = v5[5];
                      v67 = v5[6];
                      v68 = v5[7];
                      v1 = CONCAT17(-(v68 == v49),CONCAT16(-(v67 == v49),CONCAT15(-(v66 == v49),CONCAT14(-(v65 == v49),CONCAT13(-(v64 == v49),CONCAT12(-(v63 == v49),CONCAT11(-(v62 == v49),-(v50 == v49)))))))) & 0x8080808080808080;
// label_100fea1a0:
                      if v1 != 0 {
                        v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
                        v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                        v58 = v55 + (v45 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v54) * -0x30;
                        if ((*((v58 + -0x28) as *mut u8) != 2 && (v21 == *((v58 + -0x30) as *mut *mut i64) && v83 == *((v58 + -0x28) as *mut u8))) && (v44 = v88 as u64, (CONCAT17(v85,v84) == *((v58 + -0x27) as *mut i64) && CONCAT17(v87,v86) == *((v58 + -0x1f) as *mut i64)) && v44 == *((v58 + -0x17) as *mut u32))) {
                          /* kuna: unstructured goto to label_100fea270 */ panic!("kuna: unstructured goto to label_100fea270");
                        }
                        v1 = v1 - 1 & v1;
                        /* kuna: unstructured goto to label_100fea1a0 */ panic!("kuna: unstructured goto to label_100fea1a0");
                      }
                      if NEON_umaxv(CONCAT17(-(v68 == 0xff),CONCAT16(-(v67 == 0xff),CONCAT15(-(v66 == 0xff),CONCAT14(-(v65 == 0xff),CONCAT13(-(v64 == 0xff),CONCAT12(-(v63 == 0xff),CONCAT11(-(v62 == 0xff),-(v50 == 0xff)))))))),1) & 1 == 0 {
                        v59 += 8;
                        v45 = v45 + v59 & v54;
                        v5 = (v55 + v45) as *mut u8;
                        v50 = *v5;
                        v62 = v5[1];
                        v63 = v5[2];
                        v64 = v5[3];
                        v65 = v5[4];
                        v66 = v5[5];
                        v67 = v5[6];
                        v68 = v5[7];
                        v1 = CONCAT17(-(v68 == v49),CONCAT16(-(v67 == v49),CONCAT15(-(v66 == v49),CONCAT14(-(v65 == v49),CONCAT13(-(v64 == v49),CONCAT12(-(v63 == v49),CONCAT11(-(v62 == v49),-(v50 == v49)))))))) & 0x8080808080808080;
                        /* kuna: unstructured goto to label_100fea1a0 */ panic!("kuna: unstructured goto to label_100fea1a0");
                      }
                    }
                  }
                  else {
                    v59 = 0;
                    loop {
                      v45 &= v54;
                      v40 = *((v55 + v45) as *mut u64);
                      v50 = ((v40 as u64) >> 8) as u8;
                      v62 = ((v40 as u64) >> 0x10) as u8;
                      v63 = ((v40 as u64) >> 0x18) as u8;
                      v64 = ((v40 as u64) >> 0x20) as u8;
                      v65 = ((v40 as u64) >> 0x28) as u8;
                      v66 = ((v40 as u64) >> 0x30) as u8;
                      v67 = ((v40 as u64) >> 0x38) as u8;
                      v1 = CONCAT17(-(v67 == v49),CONCAT16(-(v66 == v49),CONCAT15(-(v65 == v49),CONCAT14(-(v64 == v49),CONCAT13(-(v63 == v49),CONCAT12(-(v62 == v49),CONCAT11(-(v50 == v49),-(v40 as u8 == v49)))))))) & 0x8080808080808080;
                      while v1 != 0 {
                        v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
                        v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
                        v58 = v55 + (v45 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v54) * -0x30;
                        if (*((v58 + -0x28) as *mut u8) == 0x2 && (CONCAT17(v87,v86) == *((v58 + -0x1f) as *mut i64) && CONCAT17(v85,v84) == *((v58 + -0x27) as *mut i64))) {
                          /* kuna: unstructured goto to label_100fea270 */ panic!("kuna: unstructured goto to label_100fea270");
                        }
                        v1 = v1 - 1 & v1;
                      }
                      if NEON_umaxv(CONCAT17(-(v67 == 0xff),CONCAT16(-(v66 == 0xff),CONCAT15(-(v65 == 0xff),CONCAT14(-(v64 == 0xff),CONCAT13(-(v63 == 0xff),CONCAT12(-(v62 == 0xff),CONCAT11(-(v50 == 0xff),-(v40 as u8 == 0xff)))))))),1) & 1 != 0 {
                        break;
                      }
                      v59 += 8;
                      v45 += v59;
                    }
                  }
                }
                *((v46 + 0x10) as *mut u64) = v52;
                (*(v22[4] as *mut *const ()))(CONCAT35(v105,CONCAT41(v104,v103)),CONCAT71(v100,v99),CONCAT71(v102,v101));
                /* kuna: unstructured goto to label_100fea3b4 */ panic!("kuna: unstructured goto to label_100fea3b4");
              }
              /* kuna: unstructured goto to label_100feaaa0 */ panic!("kuna: unstructured goto to label_100feaaa0");
            }
            v39[2] = v52;
            v57 = &mut v57[4];
            if !(v57 != &mut v75[v76 * 4]) {
              break;
            }
          }
          /* kuna: unstructured goto to label_100fea3b8 */ panic!("kuna: unstructured goto to label_100fea3b8");
        }
// label_100fea3b8:
        if v30 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v30 << 5,8);
        }
        if v78 != 0 {
          v57 = &mut v56[0xa8];
          v53 = v77;
// label_100fea410:
          v49 = *(&mut v53[1] as *mut u8);
          if v49 != 0xff {
            v38 = *v53 as *mut i64;
            v6._0_16_ = *((v53 as i64 + 9) as *mut [u8; 16]);
            v102 = SUB167(v6._0_16_,8);
            v101 = SUB161(v6._0_16_,7);
            v100 = SUB167(v6._0_16_,0);
            v40 = v53[3];
            v105 = ((v40 as u64) >> 0x28) as [u8; 3];
            v104 = ((v40 as u64) >> 8) as u32;
            v103 = v40 as u8;
            v44 = v39[2];
            v22 = v38;
            v99 = v49;
            if 0x7fffffffffffffff <= v44 {
              /* kuna: unstructured goto to label_100feaa94 */ panic!("kuna: unstructured goto to label_100feaa94");
            }
            v2 = v53[4] as *mut i64;
            v46 = v53[5];
            v39[2] = v44 + 1;
            v41 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_ECs8hsSsqM5tuH_9delta_app(v39[0x4e],&mut v22) as *mut u64;
            if v41 == core::ptr::null_mut__ {
              v39[2] = v44;
              /* kuna: unstructured goto to label_100fea404 */ panic!("kuna: unstructured goto to label_100fea404");
            }
            v55 = *(*v41 as *mut i64);
            *(*v41 as *mut i64) = v55 + 1;
            if 0 <= v55 {
              v33 = *v41 as *mut i64;
              v39[2] = v39[2] - 1;
              v55 = a2[0x130];
              v44 = *((v55 + 0x10) as *mut u64);
              if v44 <= 0x7ffffffffffffffe {
                *((v55 + 0x10) as *mut u64) = v44 + 1;
                if *((v55 + 0x2e8) as *mut i64) != 0 {
                  if v49 != 2 { // branch-flip
                    v52 = v49 as u64 ^ (((v38 as i64 * 0x517cc1b727220a95) as u64) >> 0x3b | v38 as i64 * 0x2f9836e4e44152a0);
                    if v49 & 1 == 0 {
                      v52 = (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0) ^ 0x14;
                      v52 = CONCAT17(v101,v100) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                      v45 = CONCAT17(v103,v102) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                      v52 = v104 as u64;
                      /* kuna: unstructured goto to label_100fea564 */ panic!("kuna: unstructured goto to label_100fea564");
                    }
                    v52 = CONCAT17(v101,v100) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                    v52 = CONCAT17(v103,v102) ^ (v52 * 0x517cc1b727220a95 >> 0x3b | v52 * 0x2f9836e4e44152a0);
                    v47 = 1;
                  }
                  else {
                    v45 = CONCAT17(v101,v100) ^ 0xa230ac173e8d4844;
                    v52 = CONCAT17(v103,v102);
// label_100fea564:
                    v47 = 0;
                    v52 ^= v45 * 0x517cc1b727220a95 >> 0x3b | v45 * 0x2f9836e4e44152a0;
                  }
                  v59 = 0;
                  v54 = *((v55 + 0x2d8) as *mut u64);
                  v58 = *((v55 + 0x2d0) as *mut i64);
                  v50 = (v52 * 0x517cc1b727220a95 >> 0x39) as u8;
                  v45 = v52 * 0x517cc1b727220a95 & v54;
                  v40 = *((v58 + v45) as *mut u64);
                  v52 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == v50),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == v50),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == v50),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == v50),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == v50),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == v50),CONCAT11(-(((v40 as u64) >> 8) as u8 == v50),-(v40 as u8 == v50))))))));
                  loop {
                    v52 &= 0x8080808080808080;
                    if v52 != 0 {
                      if v49 != 2 { // branch-flip
                        if v47 {
                          loop {
                            v1 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
                            v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
                            v42 = v58 + (v45 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v54) * -0x40;
                            if ((*((v42 + -0x38) as *mut u8) != 2 && (v38 == *((v42 + -0x40) as *mut *mut i64))) && ((*((v42 + -0x38) as *mut u8) == v49 && (CONCAT17(v103,v102) == *((v42 + -0x2f) as *mut i64) && CONCAT17(v101,v100) == *((v42 + -0x37) as *mut i64))))) {
                              /* kuna: unstructured goto to label_100fea6ec */ panic!("kuna: unstructured goto to label_100fea6ec");
                            }
                            v52 = v52 - 1 & v52;
                            if !(v52 != 0) {
                              break;
                            }
                          }
                        }
                        else {
                          loop {
                            v1 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
                            v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
                            v42 = v58 + (v45 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v54) * -0x40;
                            if (((*((v42 + -0x38) as *mut u8) != 2 && (v38 == *((v42 + -0x40) as *mut *mut i64))) && (*((v42 + -0x38) as *mut u8) == v49)) && ((CONCAT17(v101,v100) == *((v42 + -0x37) as *mut i64) && CONCAT17(v103,v102) == *((v42 + -0x2f) as *mut i64)) && v104 == *((v42 + -0x27) as *mut u32))) {
                              /* kuna: unstructured goto to label_100fea6ec */ panic!("kuna: unstructured goto to label_100fea6ec");
                            }
                            v52 = v52 - 1 & v52;
                            if !(v52 != 0) {
                              break;
                            }
                          }
                        }
                      }
                      else {
                        loop {
                          v1 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
                          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
                          v42 = v58 + (v45 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v54) * -0x40;
                          if (*((v42 + -0x38) as *mut u8) == 0x2 && (CONCAT17(v103,v102) == *((v42 + -0x2f) as *mut i64) && CONCAT17(v101,v100) == *((v42 + -0x37) as *mut i64))) {
                            /* kuna: unstructured goto to label_100fea6ec */ panic!("kuna: unstructured goto to label_100fea6ec");
                          }
                          v52 = v52 - 1 & v52;
                          if !(v52 != 0) {
                            break;
                          }
                        }
                      }
                    }
                    if NEON_umaxv(CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff)))))))),1) & 1 != 0 {
                      break;
                    }
                    v59 += 8;
                    v45 = v45 + v59 & v54;
                    v40 = *((v58 + v45) as *mut u64);
                    v52 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == v50),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == v50),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == v50),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == v50),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == v50),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == v50),CONCAT11(-(((v40 as u64) >> 8) as u8 == v50),-(v40 as u8 == v50))))))));
                  }
                }
                /* kuna: unstructured goto to label_100fea798 */ panic!("kuna: unstructured goto to label_100fea798");
              }
              /* kuna: unstructured goto to label_100feaaac */ panic!("kuna: unstructured goto to label_100feaaac");
            }
            (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
            return;
          }
          /* kuna: unstructured goto to label_100feaa08 */ panic!("kuna: unstructured goto to label_100feaa08");
        }
// label_100feaa08:
        if v31 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v31 * 0x30,8);
        }
        __RNvXs69_Csd3o7nXBhynO_6threadNtB6_10ThreadDataNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26,a2);
        v46 = *v56;
        *v56 = v46 + 1;
        if (0 <= v46 && (v46 = *(a2[0x131] as *mut i64), *(a2[0x131] as *mut i64) = v46 + 1, 0 <= v46)) {
          v46 = a2[0x131];
          memcpy(a0,&mut v26,0x978);
          v15 = v36;
          __RNvMsR_NtCs3D23YHuNlAj_7deltadb6clientNtB5_19TimelinePublication7publish(v39);
          *((a0 as i64 + 0x978) as *mut *mut i64) = v56;
          *((a0 as i64 + 0x980) as *mut *mut u64) = v15;
          *((a0 as i64 + 0x988) as *mut i64) = v46;
          return;
        }
        (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
        return;
      }
      v59 = a2[0x130];
      v38 = a2;
      if *((v59 + 0x10) as *mut u64) <= 0x7ffffffffffffffe {
        v6._0_16_ = *((v59 + 0xa8) as *mut [u8; 16]);
        v7._0_16_ = *((v59 + 0xb8) as *mut [u8; 16]);
        v120 = SUB164(v6._0_16_,0xc);
        v24 = SUB164(v6._0_16_,8);
        v26 = SUB168(v6._0_16_,0);
        v124 = SUB167(v7._0_16_,9);
        v123 = SUB161(v7._0_16_,8);
        v122 = SUB167(v7._0_16_,1);
        v121 = SUB161(v7._0_16_,0);
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,v25);
        v40 = __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client17wall_clock_millis(&mut v56[2]);
        v125 = ((v46 as u64) >> 8) as [u8; 7];
        v34 = v16 as u8;
        v144 = ((v40 as u64) >> 8) as [u8; 7];
        v143 = v40 as u8;
        v114 = CONCAT17(v135,v134);
        v115 = CONCAT17(v137,v136);
        v8._3_4_ = v120;
        v8._0_3_ = v24._1_3_;
        v8[7] = v121;
        v8[0xf] = v123;
        v8._8_7_ = v122;
        v116 = CONCAT17(v140,CONCAT16(v139,v138));
        v117 = CONCAT16(v142,v141);
        v118 = v143;
        v113 = CONCAT17(v35,v20);
        v32 = CONCAT17(v133,v132);
        v11[7] = v34;
        v11._0_7_ = v124;
        v11[0xf] = v49;
        v11._8_7_ = v125;
        v111 = CONCAT17(v17,v18);
        v112 = CONCAT17(v51,v19);
        v38 = v26;
        v51 = v24 as u8;
        v119 = v144;
        /* kuna: unstructured goto to label_100fe9d44 */ panic!("kuna: unstructured goto to label_100fe9d44");
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10957c9a0);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v38);
  }
  v23 = v38;
  v22 = core::ptr::null_mut__;
  v100 = 0;
  v99 = 1;
  v102 = 0;
  v101 = 0;
  v11._0_8_ = 0x60000020;
  v8._8_8_ = 0x10957ed90;
  v8._0_8_ = &mut v22 as u64;
  if __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v23,v8) == 0 {
    v122 = v100;
    v121 = v99;
    v120 = ((v22 as u64) >> 0x20) as u32;
    v24 = SUB84(v22,0);
    v124 = v102;
    v123 = v101;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v23);
// label_100fe975c:
    if v21 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v84,v83),v21,1);
    }
    *((a0 as i64 + 0x18) as *mut u64) = CONCAT71(v122,v121);
    *((a0 as i64 + 0x20) as *mut u64) = CONCAT71(v124,v123);
    *((a0 as i64 + 0x10) as *mut u64) = CONCAT44(v120,v24);
    *((a0 as i64 + 8) as *mut u8) = 0xff;
    return;
  }
  /* kuna: unstructured goto to label_100feaab8 */ panic!("kuna: unstructured goto to label_100feaab8");
// label_100fea270:
  if v39[2] != 0 {
    /* kuna: unstructured goto to label_100feaadc */ panic!("kuna: unstructured goto to label_100feaadc");
  }
  v39[2] = 0xffffffffffffffff;
  v26 = (*v38 + 0x10) as *mut i64;
  v120 = ((&mut v39[3] as u64) >> 0x20) as u32;
  v24 = SUB84(&mut v39[3],0);
  v124 = ((&mut v36 as u64) >> 8) as [u8; 7];
  v123 = &mut v36 as u8;
  v125 = ((v38 as u64) >> 8) as [u8; 7];
  v34 = SUB81(v38,0);
  v127 = 0;
  v126 = 0;
  v8[8] = v99;
  v8._0_8_ = v22 as u64;
  v8._9_7_ = v100;
  v11._1_7_ = v102;
  v11[0] = v101;
  v11[8] = v103;
  v11._9_4_ = v104;
  v11._13_3_ = v105;
  v121 = v17;
  v122 = v19;
  (**((*((v58 + -8) as *mut i64) + 0x38) as *mut *mut *const ()))(&mut v33,*((v58 + -0x10) as *mut u64),v8,&mut v26);
  v44 = v95;
  v2 = v33;
  if v33 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_100feaae8 */ panic!("kuna: unstructured goto to label_100feaae8");
  }
  if ((CONCAT71(v127,v126) != 0 && (v55 = CONCAT71(v129,v128), v55 != 0)) && (v59 = v55 * 0x21 + 0x29, v59 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v127,v126) + v55 * -0x20 + -0x20,v59,8);
  }
  v39[2] = v39[2] + 1;
  *((v46 + 0x10) as *mut i64) = *((v46 + 0x10) as *mut i64) + -1;
  if v39[2] != 0 {
    /* kuna: unstructured goto to label_100feab10 */ panic!("kuna: unstructured goto to label_100feab10");
  }
  v39[2] = 0xffffffffffffffff;
  v9[8] = v83;
  v9._0_8_ = v21 as u64;
  v9._9_7_ = v84;
  v10._1_7_ = v86;
  v10[0] = v85;
  v10[8] = v87;
  v10._9_4_ = v88;
  v10._13_3_ = v89;
  v120 = ((v84 as [u8; 7]) >> 0x18) as u32;
  v24 = SUB164(v9._0_16_,8);
  v26 = v21;
  v124 = SUB167(v10._0_16_,9);
  v123 = v87;
  v122 = v86;
  v121 = v85;
  v6._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBR_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8hsSsqM5tuH_9delta_app(&mut v39[0x56],&mut v26,v2);
  v53 = SUB168(v6._0_16_,8);
  if SUB168(v6._0_16_,0) != 0 {
    if *v53 as *mut *const () != core::ptr::null_mut__ {
      (*(*v53 as *mut *const ()))();
    }
    if v53[1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v6._0_16_,0),v53[1],v53[2]);
    }
  }
  v39[2] = v39[2] + 1;
// label_100fea3b4:
  v57 = &mut v57[4];
  if v57 == &mut v75[v76 * 4] {
    /* kuna: unstructured goto to label_100fea3b8 */ panic!("kuna: unstructured goto to label_100fea3b8");
  }
  /* kuna: unstructured goto to label_100fe9f7c */ panic!("kuna: unstructured goto to label_100fe9f7c");
// label_100fea6ec:
  if *((v42 + -8) as *mut i64) != 0 {
    v59 = 0;
    v58 = *((v42 + -0x20) as *mut i64);
    v45 = *((v42 + -0x18) as *mut u64);
    v50 = (((v46 * 0x517cc1b727220a95) as u64) >> 0x39) as u8;
    v54 = v46 * 0x517cc1b727220a95 & v45;
    v61._0_8_ = *((v58 + v54) as *mut u64);
    v61._8_8_ = 0;
    v52 = CONCAT17(-((v61._0_8_ >> 0x38) as u8 == v50),CONCAT16(-((v61._0_8_ >> 0x30) as u8 == v50),CONCAT15(-((v61._0_8_ >> 0x28) as u8 == v50),CONCAT14(-((v61._0_8_ >> 0x20) as u8 == v50),CONCAT13(-((v61._0_8_ >> 0x18) as u8 == v50),CONCAT12(-((v61._0_8_ >> 0x10) as u8 == v50),CONCAT11(-((v61._0_8_ >> 8) as u8 == v50),-(v61._0_8_ as u8 == v50)))))))) & 0x8080808080808080;
// label_100fea72c:
    loop {
      if v52 == 0 {
        /* kuna: unstructured goto to label_100fea760 */ panic!("kuna: unstructured goto to label_100fea760");
      }
      v1 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v42 = v58 + (v54 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v45) * -0x20;
      if v46 == *((v42 + -0x18) as *mut i64) && v2 == *((v42 + -0x20) as *mut *mut i64) {
        v38 = (v49 as u64) as *mut i64;
        if v39[2] != 0 {
          /* kuna: unstructured goto to label_100feab74 */ panic!("kuna: unstructured goto to label_100feab74");
        }
        v39[2] = 0xffffffffffffffff;
        v26 = (*v57 + 0x10) as *mut i64;
        v120 = ((&mut v39[3] as u64) >> 0x20) as u32;
        v24 = SUB84(&mut v39[3],0);
        v124 = ((&mut v36 as u64) >> 8) as [u8; 7];
        v123 = &mut v36 as u8;
        v125 = ((v57 as u64) >> 8) as [u8; 7];
        v34 = SUB81(v57,0);
        v127 = 0;
        v126 = 0;
        v121 = v17;
        v122 = v19;
        (**((*((v42 + -8) as *mut i64) + 0x40) as *mut *mut *const ()))(v8,*((v42 + -0x10) as *mut u64),&mut v33,&mut v26);
        v40 = v8._0_8_;
        v38 = v8._8_8_ as *mut i64;
        if v8._0_8_ == 0 {
          /* kuna: unstructured goto to label_100feab80 */ panic!("kuna: unstructured goto to label_100feab80");
        }
        if ((CONCAT71(v127,v126) != 0 && (v59 = CONCAT71(v129,v128), v59 != 0)) && (v58 = v59 * 0x21 + 0x29, v58 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v127,v126) + v59 * -0x20 + -0x20,v58,8);
        }
        v39[2] = v39[2] + 1;
        *((v55 + 0x10) as *mut i64) = *((v55 + 0x10) as *mut i64) + -1;
        if v39[2] == 0 {
          v39[2] = 0xffffffffffffffff;
          v8[8] = v99;
          v8._0_8_ = v22 as u64;
          v8._9_7_ = v100;
          v11._1_7_ = v102;
          v11[0] = v101;
          v11[8] = v103;
          v11._9_4_ = v104;
          v11._13_3_ = v105;
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB13_6client3map6AnyMapEL_EINtNtB2C_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB4c_E11rustc_entryCs8hsSsqM5tuH_9delta_app(&mut v26,&mut v39[0x5a],v8);
          if v24 as u8 != 0xff { // branch-flip
            v8._0_7_ = CONCAT43(v120,((v24 as u32) >> 8) as [u8; 3]);
            v12 = CONCAT71(v125,v34) as *mut i64;
            v48 = *v12 as *mut i64;
            v44 = v12[1];
            v52 = v44 & CONCAT71(v127,v126);
            v55 = *((v48 as i64 + v52) as *mut i64);
            v45 = CONCAT17(-(v55 < 0),CONCAT16(-((((v55 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v55 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v55 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v55 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v55 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v55 as u64) >> 8) as u8) < b'\0'),-((v55 as u8) < b'\0'))))))));
            if v45 == 0 {
              v55 = 8;
              loop {
                v52 = v52 + v55 & v44;
                v59 = *((v48 as i64 + v52) as *mut i64);
                v45 = CONCAT17(-(v59 < 0),CONCAT16(-((((v59 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v59 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v59 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v59 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v59 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v59 as u64) >> 8) as u8) < b'\0'),-((v59 as u8) < b'\0'))))))));
                v55 += 8;
                if !(v45 == 0) {
                  break;
                }
              }
            }
            v45 = (v45 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v45 & 0x5555555555555555) << 1;
            v45 = (v45 & 0xcccccccccccccccc) >> 2 | (v45 & 0x3333333333333333) << 2;
            v45 = (v45 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v45 & 0xf0f0f0f0f0f0f0f) << 4;
            v45 = (v45 & 0xff00ff00ff00ff00) >> 8 | (v45 & 0xff00ff00ff00ff) << 8;
            v45 = (v45 & 0xffff0000ffff0000) >> 0x10 | (v45 & 0xffff0000ffff) << 0x10;
            v45 = v52 + ((LZCOUNT(v45 >> 0x20 | v45 << 0x20) as u64) >> 3) & v44;
            v52 = *((v48 as i64 + v45) as *mut u8) as u64;
            if b'\0' <= *((v48 as i64 + v45) as *mut u8) {
              v55 = *v48;
              v52 = CONCAT17(-(v55 < 0),CONCAT16(-((((v55 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v55 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v55 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v55 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v55 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v55 as u64) >> 8) as u8) < b'\0'),-((v55 as u8) < b'\0'))))))));
              v52 = (v52 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v52 & 0x5555555555555555) << 1;
              v52 = (v52 & 0xcccccccccccccccc) >> 2 | (v52 & 0x3333333333333333) << 2;
              v52 = (v52 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v52 & 0xf0f0f0f0f0f0f0f) << 4;
              v52 = (v52 & 0xff00ff00ff00ff00) >> 8 | (v52 & 0xff00ff00ff00ff) << 8;
              v52 = (v52 & 0xffff0000ffff0000) >> 0x10 | (v52 & 0xffff0000ffff) << 0x10;
              v45 = (LZCOUNT(v52 >> 0x20 | v52 << 0x20) as u64) >> 3;
              v52 = *((v48 as i64 + v45) as *mut u8) as u64;
            }
            v49 = ((v127 as [u8; 7]) >> 0x30) as u8;
            *((v48 as i64 + v45) as *mut u8) = v49 >> 1;
            *((v48 as i64 + (v45 - 8 & v44) + 8) as *mut u8) = v49 >> 1;
            v48 = &mut v48[v45 * -8];
            v48[-8] = v26 as i64;
            *(&mut v48[-7] as *mut u8) = v24 as u8;
            *((v48 as i64 + -0x37) as *mut u32) = v8._0_4_;
            *((v48 as i64 + -0x34) as *mut u32) = v120;
            v69 = SUB168(v14,0);
            v70 = SUB168(v14,8);
            v48[-6] = CONCAT71(v122,v121);
            v48[-5] = CONCAT71(v124,v123);
            *(&mut v48[-4] as *mut [u8; 16]) = v13;
            v48[-2] = v69;
            v48[-1] = v70;
            v60._0_8_ = v12[2] - (v52 & 1);
            v60._8_8_ = v12[3] + 1;
            *(&mut v12[2] as *mut [u8; 16]) = v60._0_16_;
          }
          else {
            v48 = CONCAT71(v122,v121) as *mut i64;
          }
          v120 = ((v46 as u64) >> 0x20) as u32;
          v24 = v46 as u32;
          v26 = v2;
          v6._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EINtNtBR_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8hsSsqM5tuH_9delta_app(&mut v48[-4],&mut v26,v40,v38);
          v41 = SUB168(v6._0_16_,8);
          if SUB168(v6._0_16_,0) != 0 {
            if *v41 as *mut *const () != core::ptr::null_mut__ {
              (*(*v41 as *mut *const ()))();
            }
            if v41[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v6._0_16_,0),v41[1],v41[2]);
            }
          }
          v39[2] = v39[2] + 1;
          v46 = *v33;
          *v33 = v46 + -1;
          LORelease();
          /* kuna: unstructured goto to label_100fea9bc */ panic!("kuna: unstructured goto to label_100fea9bc");
        }
        /* kuna: unstructured goto to label_100feaba8 */ panic!("kuna: unstructured goto to label_100feaba8");
      }
      v52 = v52 - 1 & v52;
    }
  }
// label_100fea798:
  *((v55 + 0x10) as *mut u64) = v44;
  v46 = *v33;
  *v33 = v46 + -1;
  LORelease();
// label_100fea9bc:
  if v46 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2q_(&mut v33);
  }
// label_100fea404:
  v53 = &mut v53[6];
  if v53 == &mut v77[v78 * 6] {
    /* kuna: unstructured goto to label_100feaa08 */ panic!("kuna: unstructured goto to label_100feaa08");
  }
  /* kuna: unstructured goto to label_100fea410 */ panic!("kuna: unstructured goto to label_100fea410");
// label_100fea760:
  if NEON_umaxv(CONCAT17(-(SUB161(v61._0_16_,7) == 0xff),CONCAT16(-(SUB161(v61._0_16_,6) == 0xff),CONCAT15(-(SUB161(v61._0_16_,5) == 0xff),CONCAT14(-(SUB161(v61._0_16_,4) == 0xff),CONCAT13(-(SUB161(v61._0_16_,3) == 0xff),CONCAT12(-(SUB161(v61._0_16_,2) == 0xff),CONCAT11(-(SUB161(v61._0_16_,1) == 0xff),-(SUB161(v61._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
    v59 += 8;
    v54 = v54 + v59 & v45;
    v61._0_8_ = *((v58 + v54) as *mut u64);
    v61._8_8_ = 0;
    v52 = CONCAT17(-((v61._0_8_ >> 0x38) as u8 == v50),CONCAT16(-((v61._0_8_ >> 0x30) as u8 == v50),CONCAT15(-((v61._0_8_ >> 0x28) as u8 == v50),CONCAT14(-((v61._0_8_ >> 0x20) as u8 == v50),CONCAT13(-((v61._0_8_ >> 0x18) as u8 == v50),CONCAT12(-((v61._0_8_ >> 0x10) as u8 == v50),CONCAT11(-((v61._0_8_ >> 8) as u8 == v50),-(v61._0_8_ as u8 == v50)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_100fea72c */ panic!("kuna: unstructured goto to label_100fea72c");
  }
  /* kuna: unstructured goto to label_100fea798 */ panic!("kuna: unstructured goto to label_100fea798");
// label_100feaa94:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fcb0);
// label_100feaaa0:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fd40);
// label_100feaaac:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fcc8);
// label_100feaab8:
  v44 = 0x10957c178;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyDownloadFailedInvalidContentUnsupportedFormatformat_versionUnsupportedResponseAttachedSubagentRefsubagent_idOrderedMapKeykeykey_bytesWorktreeLabelLastEntryKeyExcerptResolutionErrorEmptyExcerptErrorACP_formatted_record_exceeds_display_budgetNoTenantConfiguredlink_domainWrongTenantcurrent_domainMissingTenantInvalidTenantDomainGitOperationFailureoperationstream_did_not_contain_valid_UTF_8_Ready__polled_after_completionInvalidMarkerReadInvalidDataReadTypeMismatchTask::poll__downcast_type_mismatchInvalidCharKernelMessagemenu::ConfirmOutOfRangeRawFormattedPendingWorktreeLoadErrorInvalidGapMissingAnchorsInvalidTypeKeyTooLargeValueTooLargeTooManyKeysReportedFileOpenErrorBacktraceSpawnedLaunchContextInitializedClosedShutdownRequestedStylefgbgunderlineeffectsParseIntErrorMountShutdownErrorWorktreeSelectionStaleContentAmbiguousMatchMalformedInputOutputReferenceNotFoundUncategorizedInsertionIdis_basePointrowcolumnFileOpenTimeoutMissingDeltasErrorEmptyHostIdnaErrorInvalidPortInvalidIpv4AddressInvalidIpv6AddressInvalidDomainCharacterRelativeUrlWithoutBaseRelativeUrlWithCannotBeABaseBaseSetHostOnCannotBeABaseUrlEmptyInvalidDigitPosOverflowNegOverflowNotAPowerOfTwoAlreadyAttachedAlreadySelectedCancelledFailureAbsPathBufToolErrorRepositoriesHistoryUnclosedClassUnopenedAlternatesUnclosedAlternatesDanglingEscapeRegexArchiveBaseUnreachableRangeTooLargeSupersededNotSignedInAsRequesteddescription___is_deprecated__use_Display_,0x37,v37,0x10957c178,0x10957edc0);
// label_100feaadc:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fd88);
  v95 = v44;
// label_100feaae8:
  v8._0_8_ = v95;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_registera_sibling_timeline_has_pending_creationreadpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0xd,v8,0x10957bf58,0x10956fd58);
// label_100feab10:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fd70);
  (*(SoftwareBreakpoint(1,0x100feab20) as *mut *const ()))();
  return;
}