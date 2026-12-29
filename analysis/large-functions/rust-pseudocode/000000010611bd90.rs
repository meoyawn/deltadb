// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10611bd90
// Symbol: __RNvNtCs3D23YHuNlAj_7deltadb16repository_store10load_state
// Demangled: deltadb::repository_store::load_state

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb16repository_store10load_state(mut a0: *mut i64, mut a1: *mut i64) // return-dupe x4
{
  let mut v1: i64; // stack - 0x150 | stack - 0x260 | stack - 0x438 | stack - 0xb0 | stack - 0xc0 | x0 | x24
  let mut v2: u32; // stack - 0x25c | stack - 0x26d | w26 | w8 | w9
  let mut v3: [u8; 16]; // q0 | q1 | ram 0x1099441f8 | stack - 0x1d0 | stack - 0x2a0 | stack - 0x2c0
  let mut v4: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x290 | stack - 0x2b8 | x0 | x23
  let mut v5: [u8; 16]; // q0 | stack - 0x220 | stack - 0x261 | stack - 0x269 | stack - 0x26c | stack - 0x270
  let mut v6: [u8; 16]; // q0 | stack - 0x261 | stack - 0x269 | stack - 0x26c | stack - 0x270 | stack - 0xc0 | x1:x0
  let mut v7: [u8; 8]; // q0 | stack - 0x310 | x19 | x8
  let mut v8: *mut i64; // stack - 0x180 | stack - 0x188 | stack - 0x298 | stack - 0x340 | x9
  let mut v9: u64; // stack - 0x130 | stack - 0x210 | stack - 0x408 | stack - 0x80 | stack - 0xc0 | x1 | x14
  let mut v10: u8; // stack - 0xf3
  let mut v11: u8; // stack - 0xe2
  let mut v12: u8; // stack - 0xd1
  let mut v13: u8; // stack - 0x99
  let mut v14: *mut i64; // stack - 0x190
  let mut v15: *mut i64; // stack - 0x188
  let mut v16: *mut i64; // stack - 0x180
  let mut v17: *mut i64; // stack - 0x178
  let mut v18: *mut i64; // stack - 0x170
  let mut v19: i64; // stack - 0x138
  let mut v20: u64; // stack - 0x130
  let mut v21: i64; // stack - 0x200 | stack - 0x248 | stack - 0x3e0 | stack - 0x420 | stack - 0xb0 | x15 | x20 | x25 | x8
  let mut v22: u64; // stack - 0xa8 | x16
  let mut v23: u64; // stack - 0x80
  let mut v24: u32; // stack - 0x1a0
  let mut v25: i64; // stack - 0x328 | x0 | x8
  let mut v26: u8; // stack - 0x1b0 | stack - 0x260 | w10 | w11 | w8
  let mut v27: u64; // stack - 0x248 | x2 | x8
  let mut v28: [u8; 16]; // q0 | ram 0x1099441e0 | stack - 0x258 | stack - 0x25c | stack - 0x260 | stack - 0x430 | stack - 0x438 | stack - 0xb8 | stack - 0xc0 | w26 | w8 | w9 | x0 | x17 | x20 | x24 | x25 | x26 | x27 | x28 | x8
  let mut v29: *mut i64; // d0 | stack - 0x188 | stack - 0x250 | stack - 0x2a0 | stack - 0x350 | x8 | x9
  let mut v30: *mut i64; // stack - 0x108 | x9
  let mut v31: [u8; 16]; // stack - 0x208 | stack - 0x210 | stack - 0x248 | stack - 0x3c8 | stack - 0x400 | stack - 0x408 | stack - 0xc0 | x0 | x1 | x13 | x14 | x17 | x20 | x24 | x8
  let mut v32: [u8; 17]; // stack - 0xf3
  let mut v33: [u8; 17]; // stack - 0xe2
  let mut v34: i64; // stack - 0x2b8 | x0 | x23
  let mut v35: u32; // stack - 0x270
  let mut v36: [u8; 16]; // d0 | q0 | stack - 0x250 | stack - 0x2a0 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x310 | x0 | x19 | x21 | x8
  let mut v37: *mut i64; // d0 | q1 | stack - 0x170 | stack - 0x288 | stack - 0x2d8 | stack - 0x378 | x13 | x8 | x9
  let mut v38: [u8; 17]; // stack - 0xd1
  let mut v39: [u8; 17]; // stack - 0x99
  let mut v40: *mut i64; // stack - 0x198 | stack - 0x308 | x8
  let mut v41: [u8; 17]; // stack - 0x71
  let mut v42: *mut u8; // stack - 0x88
  let mut v43: *mut i64; // stack - 0x108 | stack - 0x170 | stack - 0x240 | x0 | x26 | x28 | x9
  let mut v44: u64; // stack - 0x148 | stack - 0x208 | stack - 0x248 | stack - 0x3c8 | stack - 0x400 | stack - 0x80 | stack - 0xb8 | x0 | x13 | x20 | x25 | x8
  let mut v45: u64; // stack - 0x148 | stack - 0x1a0 | stack - 0x440 | stack - 0x80 | x0 | x9
  let mut v46: *mut i64; // stack - 0x108 | stack - 0x178 | stack - 0x1e0 | stack - 0x348 | stack - 0x380 | stack - 0x3b8 | x0 | x1 | x10 | x21 | x22 | x25
  let mut v47: *mut i64; // stack - 0x108 | stack - 0x1e0 | stack - 0x380 | stack - 0x3b8 | x0 | x1 | x10 | x22 | x25
  let mut v48: *mut u8; // stack - 0x190 | stack - 0x228 | stack - 0x248 | stack - 0x448 | stack - 0x88 | x2 | x21 | x25 | x8 | x9
  let mut v49: *mut *const (); // pc | x8
  let mut v50: u64; // stack - 0x358 | x10 | x19 | x8 | x9
  let mut v51: *mut i64; // stack - 0x190 | stack - 0x198 | stack - 0x2a0 | stack - 0x2b0 | stack - 0x350 | stack - 0x440 | x1 | x14 | x20 | x24 | x8
  let mut v52: i64; // d0 | stack - 0x100 | stack - 0x150 | stack - 0x1a8 | stack - 0x238 | stack - 0x248 | stack - 0x250 | stack - 0x258 | stack - 0x260 | stack - 0x2b8 | stack - 0x3e0 | stack - 0x3e8 | x0 | x1 | x12 | x20 | x23 | x24 | x25 | x26 | x27 | x8 | x9
  let mut v53: i64; // stack - 0x100 | stack - 0x150 | stack - 0x210 | stack - 0x408 | stack - 0x438 | stack - 0xc0 | tmp_ldxn | x0 | x1 | x10 | x14 | x8 | x9
  let mut v54: *mut u32; // stack - 0x3c0 | x9
  let mut v55: *mut i64; // stack - 0x198 | stack - 0x298 | stack - 0x340 | x9
  let mut v56: *mut i64; // stack - 0x108 | x9
  let mut v57: u8; // w10 | w11
  let mut v58: *mut u16; // stack - 0x418 | x10 | x11
  let mut v59: u64; // stack - 0x1a8 | stack - 0x310 | x0 | x1 | x11 | x12 | x13 | x14 | x16 | x17 | x19 | x8 | x9
  let mut v60: u64; // x11
  let mut v61: *mut u64; // x11 | x12
  let mut v62: *mut u64; // x11
  let mut v63: bool; // w12
  let mut v64: i64; // x12
  let mut v65: i64; // x12
  let mut v66: i64; // x12
  let mut v67: *mut i64; // x13
  let mut v68: *mut i64; // x13
  let mut v69: *mut i64; // x13
  let mut v70: u64; // x13 | x14 | x16 | x17 | x9
  let mut v71: u64; // x1 | x13 | x14 | x16 | x9
  let mut v72: u64; // x15
  let mut v73: u64; // stack - 0x248 | stack - 0x428 | stack - 0xa8 | x16 | x19
  let mut v74: u64; // x0 | x13 | x14 | x16 | x9
  let mut v75: *mut i64; // stack - 0x198 | stack - 0x260 | stack - 0x2e0 | stack - 0x320 | stack - 0x370 | stack - 0x398 | stack - 0x3d0 | x0 | x1 | x10 | x12 | x19 | x20 | x26 | x27 | x8
  let mut v76: *mut i64; // stack - 0x258 | stack - 0x260 | stack - 0x298 | stack - 0x2b0 | stack - 0xc0 | x1 | x20
  let mut v77: *mut u64; // x20
  let mut v78: *mut i64; // stack - 0x180 | stack - 0x198 | stack - 0x1b0 | stack - 0x2d8 | stack - 0x320 | stack - 0x3d0 | stack - 0x3f8 | x1 | x20 | x24 | x26 | x27 | x9
  let mut v79: *mut i64; // stack - 0x108 | stack - 0x188 | stack - 0x1e0 | stack - 0x258 | stack - 0x260 | stack - 0x290 | stack - 0x318 | stack - 0x348 | stack - 0x380 | stack - 0x3b8 | x0 | x1 | x10 | x11 | x21 | x22 | x25 | x27
  let mut v80: *mut i64; // stack - 0x190 | x22 | x8
  let mut v81: *mut i64; // stack - 0x2e0 | stack - 0x318 | x0 | x10 | x21 | x23 | x27
  let mut v82: i32; // w24
  let mut v83: *mut i64; // stack - 0x108 | stack - 0x190 | stack - 0x2d0 | stack - 0x3b8 | x22 | x25 | x9
  let mut v84: i64; // d0 | stack - 0x100 | stack - 0x138 | stack - 0x430 | stack - 0xb8 | x17 | x25
  let mut v85: *mut u8; // stack - 0x88 | x25 | x9
  let mut v86: i64; // stack - 0x100 | stack - 0x258 | stack - 0x430 | stack - 0xb8 | x17 | x25 | x28
  let mut v87: *mut i64; // stack - 0x108 | stack - 0x188 | stack - 0x190 | stack - 0x1e0 | stack - 0x318 | stack - 0x370 | stack - 0x380 | stack - 0x388 | stack - 0x398 | x1 | x10 | x12 | x19 | x21 | x22 | x26 | x27 | x28 | x8 | x9
  let mut v88: *mut i64; // stack - 0x198 | stack - 0x1a0 | stack - 0x290 | stack - 0x2d8 | stack - 0x3f0 | stack - 0xc0 | x1 | x10 | x13 | x20 | x24 | x26 | x28
  let mut v89: *mut i64; // d0 | stack - 0x178 | stack - 0x180 | stack - 0x288 | stack - 0x378 | x13 | x9
  let mut v90: *mut i64; // stack - 0x198 | stack - 0x1f8 | stack - 0x290 | stack - 0x2d8 | stack - 0x3f0 | stack - 0x440 | x1 | x24 | x28 | x8
  let mut v91: i64; // stack - 0x210 | stack - 0x408 | stack - 0xc0 | x1 | x14
  let mut v92: u64; // stack - 0x208 | stack - 0x248 | stack - 0x400 | stack - 0xb8 | x0 | x13 | x20
  let mut v93: *mut i64; // stack - 0x320 | stack - 0x3d0 | stack - 0x3f8 | x1 | x20 | x26 | x27
  let mut v94: *mut i64; // stack - 0x3f0 | x24 | x28
  let mut v95: i64; // stack - 0x100 | stack - 0x250 | stack - 0x3e8 | x26 | x8
  let mut v96: i64; // stack - 0x100 | stack - 0x248 | stack - 0x250 | stack - 0x3e0 | stack - 0xb0 | x20 | x8 | x9
  let mut v97: i64; // stack - 0x3d8 | stack - 0xb0 | x8
  let mut v98: u64; // stack - 0x248 | stack - 0x3c8 | stack - 0xb8 | x8
  let mut v99: *mut i64; // stack - 0x3b0 | x8 | x9
  let mut v100: i64; // stack - 0x1e8 | stack - 0x3a8 | stack - 0x3d8 | stack - 0xb0 | x12 | x8
  let mut v101: u64; // stack - 0x248 | stack - 0x3a0 | stack - 0x3c8 | stack - 0xb8 | x0 | x11 | x8 | x9
  let mut v102: i64; // stack - 0x390 | x1 | x8
  let mut v103: *mut i64; // stack - 0x1e0 | stack - 0x380 | stack - 0x388 | x1 | x10 | x22 | x8
  let mut v104: i64; // stack - 0x360 | x1 | x8
  let mut v105: u64; // stack - 0x358 | x9
  let mut v106: *mut i64; // stack - 0x2a0 | stack - 0x350 | x8
  let mut v107: *mut i64; // stack - 0x348 | x0
  let mut v108: *mut i64; // stack - 0x338 | stack - 0x3f0 | x0 | x24 | x28
  let mut v109: *mut i64; // stack - 0x330 | x0 | x8
  let mut v110: *mut i64; // stack - 0x320 | x27
  let mut v111: *mut i64; // stack - 0x318 | x10 | x21 | x27
  let mut v112: *mut i64; // stack - 0x190 | stack - 0x300 | x8
  let mut v113: *mut i64; // d1 | stack - 0x178 | stack - 0x2e0 | x19 | x23
  let mut v114: *mut i64; // q1 | stack - 0x170 | stack - 0x2d8 | x24 | x9
  let mut v115: *mut i64; // stack - 0x2d0 | x25 | x9
  let mut v116: *mut i64; // d1 | ram 0x1099441f0 | stack - 0x2c8 | stack - 0x2d0 | x10 | x9
  let mut v117: u64; // q1 | ram 0x1099441f8 | stack - 0x2c0
  let mut v118: *mut i64; // stack - 0x2b0 | x1 | x20
  let mut v119: *mut i64; // q0 | stack - 0x180 | stack - 0x298 | stack - 0x340 | x20 | x9
  let mut v120: *mut i64; // d1 | stack - 0x178 | stack - 0x290 | stack - 0x2e0 | x21 | x24
  let mut v121: i64; // q0 | stack - 0x280 | x9
  let mut v122: [u8; 3]; // stack - 0x26c
  let mut v123: u64; // stack - 0x269 | x8
  let mut v124: u8; // stack - 0x19d | stack - 0x261 | w9
  let mut v125: [u8; 8]; // q0 | q1 | stack - 0x250 | x26 | x8
  let mut v126: *mut i64; // stack - 0x190 | stack - 0x240 | x26 | x28 | x8
  let mut v127: i64; // stack - 0x238 | stack - 0x258 | x25
  let mut v128: i64; // stack - 0x230
  let mut v129: *mut u8; // stack - 0x228 | stack - 0x248 | stack - 0x448 | x2 | x21
  let mut v130: i64; // stack - 0x210 | stack - 0x408 | stack - 0xc0 | x1 | x14
  let mut v131: u64; // stack - 0x208 | stack - 0x248 | stack - 0x400 | stack - 0xb8 | x0 | x13 | x20
  let mut v132: *mut i64; // stack - 0x1f8 | stack - 0x440 | x24 | x8
  let mut v133: u64; // stack - 0x1f0 | stack - 0x248 | stack - 0x3a0 | stack - 0x3c8 | stack - 0xb8 | x11 | x8 | x9
  let mut v134: i64; // stack - 0x1e8 | stack - 0x3a8 | stack - 0x3d8 | stack - 0xb0 | x12 | x8
  let mut v135: *mut i64; // stack - 0x1e0 | stack - 0x380 | x1 | x10 | x22
  let mut v136: u8; // stack - 0x1af | w8
  let mut v137: u16; // stack - 0x1ae
  let mut v138: u32; // stack - 0x1ac | stack - 0x25c | w26 | w9
  let mut v139: [u8; 3]; // stack - 0x1a8
  let mut v140: [u8; 5]; // stack - 0x1a5
  let mut v141: u32; // stack - 0x1a0 | w9
  let mut v142: u32; // stack - 0x19c
  let mut v143: *mut i64; // stack - 0x178 | stack - 0x198 | stack - 0x248 | x24 | x8
  let mut v144: *mut i64; // stack - 0x190 | x22 | x25 | x8
  let mut v145: *mut i64; // stack - 0x188
  let mut v146: *mut i64; // stack - 0x180
  let mut v147: *mut i64; // d1 | stack - 0x178 | stack - 0x2e0
  let mut v148: *mut i64; // q1 | stack - 0x170 | stack - 0x2d8
  let mut v149: i64; // stack - 0x150 | x24
  let mut v150: u64; // stack - 0x148 | x25
  let mut v151: i64; // stack - 0x138 | x1
  let mut v152: u64; // stack - 0x130
  let mut v153: i64; // stack - 0x100 | stack - 0x3e0 | x8
  let mut v154: i64; // stack - 0x200 | stack - 0x248 | stack - 0x3e0 | stack - 0x420 | stack - 0xb0 | x15 | x20 | x25 | x8
  let mut v155: u64; // stack - 0xa8 | x16
  let mut v156: u64; // stack - 0x80
  
  v75 = *a1 as *mut i64;
  v52 = v75[0x24];
  v49 = *((v75[0x25] + 0x20) as *mut *mut *const ());
  v108 = a0; // branch-flip
  if (*v49)(v52) != 0 {
    v109 = &mut v75[0x24];
    v88 = &mut v25;
    v25 = 0x10994e250;
    __RNvXsa_NtCs3D23YHuNlAj_7deltadb7storageNtB5_27TransactionSqliteConnectionNtNtB5_17sqlite_connection24ReadOnlySqliteConnection5query(&mut v26,v109,_SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x68,8,0);
    v75 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26))) as *mut i64;
    v79 = CONCAT53(v140,v139) as *mut i64;
    v90 = v88;
    if v75 == 0xffffffffffffffff as *mut i64 {
      /* kuna: unstructured goto to label_10611cfcc */ panic!("kuna: unstructured goto to label_10611cfcc");
    }
    v52 = CONCAT44(v142,v141);
    v27 = v143 as *mut u8;
    v125._0_8_ = v52 as [u8; 8];
    v126 = v144;
    v28._8_8_ = v79 as u64;
    v28._0_8_ = v75 as u64;
    v53 = *v143;
    *v143 = v53 + -1;
    if v53 + -1 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v27);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v28);
    if v75 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v75 as i64 * 0x28,8);
    }
    v76 = core::ptr::null_mut__;
    if v52 != 0 {
      (**((v25 + 0x18) as *mut *mut *const ()))(&mut v26,v109,_SELECT_id__repository_index__state_n_________FROM_app_repositories_n_________ORDER_BY_repository_indexidinvalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,100,8,0);
      v24 = v141;
      v78 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26))) as *mut i64;
      v79 = CONCAT53(v140,v139) as *mut i64;
      if v78 != 0xffffffffffffffff as *mut i64 {
        v59 = CONCAT44(v142,v141);
        v40 = v143;
        v7._0_8_ = v59;
        v112 = v144;
        v110 = v78;
        v111 = v79;
        v75 = (*dat_1099fcff8)() as *mut i64;
        if *(&mut v75[2] as *mut u8) != 0x1 { // branch-flip
          v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v51 = SUB168(v6._0_16_,8);
          v52 = SUB168(v6._0_16_,0);
          *(&mut v75[2] as *mut u8) = 1;
          *v75 = v52 + 1;
          v75[1] = v51 as i64;
        }
        else {
          v52 = *v75;
          v51 = v75[1] as *mut i64;
          *v75 = v52 + 1;
        }
        if v59 != 0 { // branch-flip
          v80 = (0x4 as *mut u8) as *mut i64;
          if 4 <= v59 {
            v80 = ((v24 as u64 & 8) + 8) as *mut i64;
          }
          if 0xf <= v59 {
            v80 = ((0xffffffffffffffff >> (LZCOUNT((SUB168(ZEXT816(v59 << 3) * ZEXT816(0x4924924924924925),8) >> 1) - 1) & 0x3f)) + 1) as *mut u8;
          }
          v90 = (v80 as i64 * 8) as *mut i64;
          v85 = (v80 as i64 + 8) as *mut u8;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(&mut v85[v90 as i64],8);
          v76 = v51;
          v87 = a1;
          v108 = v88;
          if v53 == 0 {
// label_10611d26c:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,&mut v85[v90 as i64]);
            a1 = v87;
            /* kuna: unstructured goto to label_10611d278 */ panic!("kuna: unstructured goto to label_10611d278");
          }
          _quirks_memset_memset((v53 + v90 as i64) as *mut i64,0xff,(v80 as i64 + 8) as *mut u8);
          v84 = v59 * 0xb0;
          if v59 <= 0xba2e8ba2e8ba2e {
            /* kuna: unstructured goto to label_10611bf94 */ panic!("kuna: unstructured goto to label_10611bf94");
          }
          v87 = core::ptr::null_mut__;
          v75 = v78;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v87,v84);
            a1 = v87;
            v78 = v75;
// label_10611bf94:
            if v84 == 0 {
              v36._0_8_ = 0;
              v36._8_8_ = 0x10;
              /* kuna: unstructured goto to label_10611bfcc */ panic!("kuna: unstructured goto to label_10611bfcc");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v87 = 0x10 as *mut i64;
            v36._8_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v84,0x10);
            v75 = a1;
            if !(v36._8_8_ == 0) {
              break;
            }
          }
          v36._0_8_ = v59;
// label_10611bfcc:
          v63 = 0;
          v115 = (v80 as i64 + -1) as *mut i64;
          v116 = v115;
          if (0x9 as *mut u8) <= v80 {
            v116 = (((v80 as u64) >> 3) * 7) as *mut i64;
          }
          v113 = core::ptr::null_mut__;
          v50 = v59 * 0x28;
          v99 = &mut v79[v59 * 5];
          v117 = 0;
          v58 = (&mut v26 as u64 | 1) as *mut u16;
          v54 = (&mut v26 as u64 | 4) as *mut u32;
          v80 = 0x6469 as *mut i64;
          v76 = 0x65 as *mut i64;
          v87 = v79;
          v81 = v79;
          v114 = (v53 + v90 as i64) as *mut i64;
          v34 = v52;
          v118 = v51;
          loop {
            v81 = &mut v81[5];
            v50 -= 0x28;
            v75 = &mut v87[5];
            v51 = *v87 as *mut i64;
            v93 = v78;
            v94 = v88;
            if v51 == 0xffffffffffffffff as *mut i64 {
              v80 = (v103 as i64 + 1) as *mut u8;
              if v103 == 0xffffffffffffffff as *mut i64 {
                v80 = 0xffffffffffffffff as *mut i64;
              }
              if !v63 {
                v80 = core::ptr::null_mut__;
              }
              if v99 != v75 { // branch-flip
                v50 /= 0x28;
                loop {
                  v75 = v81[3] as *mut i64;
                  v52 = *v75 + -1;
                  *v75 = v52;
                  if v52 == 0 {
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v81[3]);
                  }
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v81);
                  if *v81 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81[1],*v81 << 5,8);
                  }
                  v81 = &mut v81[5];
                  v50 -= 1;
                  if !(v50 != 0) {
                    break;
                  }
                }
              }
              else {
              }
              /* kuna: unstructured goto to label_10611cf4c */ panic!("kuna: unstructured goto to label_10611cf4c");
            }
            v89 = v87[3] as *mut i64;
            v121 = v87[4];
            v120 = SUB168(*(&mut v87[1] as *mut [u8; 16]),8);
            v90 = v120;
            v119 = SUB168(*(&mut v87[1] as *mut [u8; 16]),0);
            v8 = v119;
            v31._8_8_ = 2;
            v31._0_8_ = 0x109215920;
            v105 = v50;
            v106 = v51;
            v29 = v51;
            v37 = v89;
            if v121 == 0 {
// label_10611c6a0:
              v28._8_8_ = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb as u64;
              v28._0_8_ = v31 as u64;
              v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943d222,v28) as *mut i64;
              /* kuna: unstructured goto to label_10611c7a0 */ panic!("kuna: unstructured goto to label_10611c7a0");
            }
            v43 = core::ptr::null_mut__;
            v85 = (v121 * 0x18) as *mut u8;
            v87 = &mut v89[4];
            v46 = &mut v89[4];
            v48 = v85;
            while  {
              (*v46 != 2 || (*(v46[-1] as *mut i16) != 0x6469))
            } {
              v43 = (v43 as i64 + 1) as *mut i64;
              v46 = &mut v46[3];
              v48 = &mut v48[-0x18];
              if v48 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_10611c6a0 */ panic!("kuna: unstructured goto to label_10611c6a0");
              }
            }
            if v120 <= v43 {
// label_10611d25c:
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v43,v90,0x10994cb80);
              v108 = a0;
              /* kuna: unstructured goto to label_10611d26c */ panic!("kuna: unstructured goto to label_10611d26c");
            }
            __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v26,&mut v119[v43 as i64 * 4]);
            v104 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26)));
            v46 = CONCAT53(v140,v139) as *mut i64;
            if v104 == -1 {
              /* kuna: unstructured goto to label_10611c7a0 */ panic!("kuna: unstructured goto to label_10611c7a0");
            }
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v26,v46,CONCAT44(v142,v141));
            v107 = v46;
            if CONCAT22(v137,CONCAT11(v136,v26)) != -1 {
              v47 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsghpBqRFaYSg_4uuid5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(&mut v26,_invalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x1b) as *mut i64;
              /* kuna: unstructured goto to label_10611c78c */ panic!("kuna: unstructured goto to label_10611c78c");
            }
            v2 = *((v54 as i64 + 3) as *mut u32);
            v122 = ((v2 as u32) >> 8) as [u8; 3];
            v35._0_3_ = *v54 as [u8; 3];
            v35._3_1_ = v2 as u8;
            v123 = CONCAT35(v141 as [u8; 3],v140);
            v124 = v141._3_1_;
            v6._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&mut v29,0x109213970,0x10);
            v47 = SUB168(v6._0_16_,8);
            if SUB168(v6._0_16_,0) & 1 != 0 {
              /* kuna: unstructured goto to label_10611c78c */ panic!("kuna: unstructured goto to label_10611c78c");
            }
            if (v47 as i64) <= -1 {
              v47 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3num5error15TryFromIntErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(3,_invalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x18) as *mut i64;
              /* kuna: unstructured goto to label_10611c78c */ panic!("kuna: unstructured goto to label_10611c78c");
            }
            v43 = core::ptr::null_mut__;
            v31._8_8_ = 5;
            v31._0_8_ = 0x109215955;
            v55 = v8;
            while  {
              (*v87 != 5 || (*(v87[-1] as *mut i32) != 0x74617473 || *(&mut (v87[-1] as *mut i32)[1] as *mut u8) != b'e'))
            } {
              v43 = (v43 as i64 + 1) as *mut i64;
              v55 = &mut v55[4];
              v87 = &mut v87[3];
              v85 = &mut v85[-0x18];
              if v85 == core::ptr::null_mut__ {
                v28._8_8_ = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb as u64;
                v28._0_8_ = v31 as u64;
                v47 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943d222,v28) as *mut i64;
                /* kuna: unstructured goto to label_10611c78c */ panic!("kuna: unstructured goto to label_10611c78c");
              }
            }
            if v90 <= v43 {
              /* kuna: unstructured goto to label_10611d25c */ panic!("kuna: unstructured goto to label_10611d25c");
            }
            __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v26,v55);
            v102 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26)));
            v83 = CONCAT53(v140,v139) as *mut i64;
            if v102 == -1 {
              v47 = v83;
              /* kuna: unstructured goto to label_10611c78c */ panic!("kuna: unstructured goto to label_10611c78c");
            }
            v52 = CONCAT44(v142,v141);
            __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(v28,&mut v30);
            v2 = v28._4_4_;
            if v28[0] != 0xff {
              *v58 = *((v28 as u64 | 1) as *mut u16);
              *(&mut v58[1] as *mut u8) = *(&mut ((v28 as u64 | 1) as *mut u16)[1] as *mut u8);
              v26 = v28[0];
              v138 = v28._4_4_;
              v140 = SUB165(v28._0_16_,0xb);
              v139 = SUB163(v28._0_16_,8);
              v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&mut v26);
              /* kuna: unstructured goto to label_10611d08c */ panic!("kuna: unstructured goto to label_10611d08c");
            }
            if v28._4_4_ == 0 {
              v52 = __RNCINvXse_NtCs3D23YHuNlAj_7deltadb16repository_storeNtB8_21StoredRepositoryStateNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Ba_();
              /* kuna: unstructured goto to label_10611d08c */ panic!("kuna: unstructured goto to label_10611d08c");
            }
            if v153 == 0 {
              v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_,0x17);
              /* kuna: unstructured goto to label_10611d08c */ panic!("kuna: unstructured goto to label_10611d08c");
            }
            v87 = (v30 as i64 + 1) as *mut i64;
            if *(v30 as *mut u8) != 0xc0 { // branch-flip
              v32[0] = 0;
              __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(v31,&mut v30,v32);
              v44 = v31._8_8_;
              v98 = v31._8_8_;
              if v31._0_8_ as *mut i64 == 0xfffffffffffffffe as *mut i64 {
                v42 = 0x1091d4224 as *mut u8;
                v156 = 0x30;
                v138 = ((&mut v42 as u64) >> 0x20) as u32;
                v137 = ((&mut v42 as u64) >> 0x10) as u16;
                v136 = ((&mut v42 as u64) >> 8) as u8;
                v26 = &mut v42 as u8;
                v140 = 0x106;
                v139 = 0x2ff84c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v28,0x109434141,&mut v26);
                v27 = v44 as *mut u8;
                v138 = 0xffffffff;
                v137 = 0xffff;
                v136 = 0xff;
                v26 = 0xff;
                v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v28,&mut v26);
                /* kuna: unstructured goto to label_10611d08c */ panic!("kuna: unstructured goto to label_10611d08c");
              }
              v97 = v154;
              v90 = v31._0_8_ as *mut i64;
            }
            else {
              v52 = v153 + -1;
              v90 = 0xfffffffffffffffe as *mut i64;
            }
            if v2 == 1 {
              v51 = v90;
              if v90 == 0xfffffffffffffffe as *mut i64 {
                v51 = 0xffffffffffffffff as *mut i64;
              }
              v52 = __RNCINvXse_NtCs3D23YHuNlAj_7deltadb16repository_storeNtB8_21StoredRepositoryStateNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Ba_();
              if ((v51 as i64 + -1) as *mut u8) <= (0xfffffffffffffffd as *mut u8) {
                if v90 != 0xfffffffffffffffe as *mut i64 {
                  v101 = v98;
                }
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v51,1);
              }
              /* kuna: unstructured goto to label_10611d08c */ panic!("kuna: unstructured goto to label_10611d08c");
            }
            v33[0] = 0;
            __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(v31,&mut v30,v33);
            v9 = v31._0_8_;
            v44 = v31._8_8_;
            if v31._0_8_ == -1 {
              v42 = 0x1091d4224 as *mut u8;
              v156 = 0x30;
              v138 = ((&mut v42 as u64) >> 0x20) as u32;
              v137 = ((&mut v42 as u64) >> 0x10) as u16;
              v136 = ((&mut v42 as u64) >> 8) as u8;
              v26 = &mut v42 as u8;
              v140 = 0x106;
              v139 = 0x2ff84c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v28,0x10943408a,&mut v26);
              v27 = v44 as *mut u8;
              v138 = 0xffffffff;
              v137 = 0xffff;
              v136 = 0xff;
              v26 = 0xff;
              v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v28,&mut v26);
              /* kuna: unstructured goto to label_10611ce80 */ panic!("kuna: unstructured goto to label_10611ce80");
            }
            if 3 <= (v2 as u32) { // branch-flip
              v91 = v31._0_8_;
              v92 = v31._8_8_;
              if v153 == 0 {
                /* kuna: unstructured goto to label_10611d178 */ panic!("kuna: unstructured goto to label_10611d178");
              }
              v43 = (v30 as i64 + 1) as *mut i64;
              if *(v30 as *mut u8) != 0xc0 { // branch-flip
                v38[0] = 0;
                __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb5delta18RemoteRepositoryIdENtB6_9Versioned16decode_versionedRShEB1a_(v31,&mut v30,v38);
                if v31._0_8_ == 2 && v31._8_8_ == 0 {
                  v42 = 0x1091d4224 as *mut u8;
                  v156 = 0x30;
                  v138 = ((&mut v42 as u64) >> 0x20) as u32;
                  v137 = ((&mut v42 as u64) >> 0x10) as u16;
                  v136 = ((&mut v42 as u64) >> 8) as u8;
                  v26 = &mut v42 as u8;
                  v140 = 0x106;
                  v139 = 0x2ff84c;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v28,0x1094340be,&mut v26);
                  v27 = v154 as *mut u8;
                  v138 = 0xffffffff;
                  v137 = 0xffff;
                  v136 = 0xff;
                  v26 = 0xff;
                  v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v28,&mut v26);
                  /* kuna: unstructured goto to label_10611d1b8 */ panic!("kuna: unstructured goto to label_10611d1b8");
                }
              }
              else {
                v84 = 0;
                v73 = 0;
                v52 = v153 + -1;
                v53 = 2;
              }
              if v2 != 3 { // branch-flip
                if v52 == 0 {
                  /* kuna: unstructured goto to label_10611d178 */ panic!("kuna: unstructured goto to label_10611d178");
                }
                v56 = (v43 as i64 + 1) as *mut i64;
                if *(v43 as *mut u8) != 0xc0 { // branch-flip
                  v39[0] = 0;
                  __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&mut v26,&mut v30,v39);
                  v52 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26)));
                  v45 = CONCAT53(v140,v139);
                  if v52 != -2 { // branch-flip
                    if v52 != -1 { // branch-flip
                      __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v26,v45,CONCAT44(v142,v141));
                      if v52 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v52,1);
                      }
                      if v26 & 1 != 0 {
                        v45 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs3D23YHuNlAj_7deltadb(v136 & 1);
                        v142 = ((v45 as u64) >> 0x20) as u32;
                        v141 = v45 as u32;
                        /* kuna: unstructured goto to label_10611c5ac */ panic!("kuna: unstructured goto to label_10611c5ac");
                      }
                      v45 = CONCAT44(v142,v141);
                      v57 = 1;
                    }
                    else {
                      v57 = 0;
                      v143 = 0xffffffffffffffff as *mut i64;
                    }
                    v142 = ((v45 as u64) >> 0x20) as u32;
                    v141 = v45 as u32;
                  }
                  else {
                    v142 = ((v140 as [u8; 5]) >> 8) as u32;
                    v141 = v45 as u32;
// label_10611c5ac:
                    v26 = 2;
                  }
                  v138 = 0;
                  v137 = 0;
                  v136 = 0;
                  v140 = 0;
                  v139 = 0;
                  __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb16repository_store23VersionedOrganizationIdNtB5_5ErrorEINtB5_7ContextB1a_B2h_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXse_B1c_NtB1c_21StoredRepositoryStateNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB1e_(v28,&mut v26);
                  if v28._0_8_ as *mut i64 == 0x2 as *mut i64 && v28._8_8_ == 0 {
                    /* kuna: unstructured goto to label_10611d1b8 */ panic!("kuna: unstructured goto to label_10611d1b8");
                  }
                  v48 = v27;
                  v95 = v125._0_8_;
                  v86 = v28._8_8_;
                  v87 = v28._0_8_ as *mut i64;
                }
                else {
                  v95 = (v52 + -1) as i64;
                  v48 = core::ptr::null_mut__;
                  v86 = 0;
                  v87 = 0x2 as *mut i64;
                }
                if 5 <= (v2 as u32) {
                  v82 = v2 - 4;
                  loop {
                    v52 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&mut v30);
                    if v52 != 0 {
                      /* kuna: unstructured goto to label_10611d1b8 */ panic!("kuna: unstructured goto to label_10611d1b8");
                    }
                    v82 -= 1;
                    if !(v82 != 0) {
                      break;
                    }
                  }
                }
              }
              else {
                v86 = 0;
                v48 = core::ptr::null_mut__;
                v87 = 0x2 as *mut i64;
              }
            }
            else {
              v73 = 0;
              v84 = 0;
              v86 = 0;
              v48 = core::ptr::null_mut__;
              v53 = 2;
              v87 = 0x2 as *mut i64;
            }
            if v90 != 0xfffffffffffffffe as *mut i64 { // branch-flip
              v100 = v97;
            }
            else {
              v90 = 0xffffffffffffffff as *mut i64;
            }
            v52 = 0;
            if v87 != 0x2 as *mut i64 || v86 != 0 {
              v52 = v86;
            }
            v43 = core::ptr::null_mut__;
            if v87 != 0x2 as *mut i64 || v86 != 0 {
              v43 = v87;
            }
            v86 = 0;
            if v53 != 2 || v84 != 0 {
              v86 = v84;
            }
            v1 = 0;
            if v53 != 2 || v84 != 0 {
              v1 = v53;
            }
            v130 = v9;
            v131 = v44;
            v132 = v90;
            v133 = v101;
            v134 = v100;
            if v102 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v102,1);
            }
            v5._4_3_ = v122;
            v5._0_4_ = v35;
            v5._7_8_ = v123;
            v5[0xf] = v124;
            v87 = v47;
            if v47 <= v103 {
              v87 = v103;
            }
            v103 = v87;
            if !v63 {
              v103 = v47;
            }
            v28._8_8_ = v86;
            v28._0_8_ = v1;
            v27 = v73 as *mut u8;
            v125._0_8_ = v96 as [u8; 8];
            v128 = v95 as i64;
            v126 = v43;
            v127 = v52;
            v129 = v48;
            v135 = v47;
            v44 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&mut v34,&mut v35);
            v6._4_3_ = v122;
            v6._0_4_ = v35;
            v6._7_8_ = v123;
            v6[0xf] = v124;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtBO_16repository_store16StoredRepositoryE11insert_fullBO_(&mut v26,v36,v44,v31,v28);
            if CONCAT44(v142,v141) != 2 || v143 != core::ptr::null_mut__ {
              v44 = v150;
              v52 = v149;
              if ((v151 - 1) as u64) <= 0xfffffffffffffffd {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v152,v151,1);
              }
              if v52 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v52,1);
              }
            }
            if v104 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v104,1);
            }
            v52 = *v89;
            *v89 = v52 + -1;
            if v52 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v37);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v29);
            if v51 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,(v51 as i64) << 5,8);
            }
            v63 = 1;
            v87 = v75;
            if !(v75 != v99) {
              break;
            }
          }
          v80 = (v103 as i64 + 1) as *mut u8;
          if v103 == 0xffffffffffffffff as *mut i64 {
            v80 = 0xffffffffffffffff as *mut i64;
          }
        }
        else {
          v80 = core::ptr::null_mut__;
          v36._0_16_ = ZEXT816(0x10) << 0x40;
          v113 = core::ptr::null_mut__;
          v115 = SUB168(dat_1099441e0,8);
          v114 = SUB168(dat_1099441e0,0);
          v116 = dat_1099441f0;
          v117 = dat_1099441f8;
          v34 = v52;
          v118 = v51;
        }
// label_10611cf4c:
        if v78 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v78 as i64 * 0x28,8);
        }
        v83 = v115;
        v78 = v114;
        v81 = v113;
        v75 = v36._0_8_ as *mut i64;
        v79 = v36._8_8_ as *mut i64;
        v3._8_8_ = v117;
        v3._0_8_ = v116 as u64;
        v4._8_8_ = v118 as u64;
        v4._0_8_ = v34;
        v52 = *v40;
        *v40 = v52 + -1;
        if v52 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v40);
        }
        v90 = v88;
        v108 = a0;
        if v75 != 0xffffffffffffffff as *mut i64 {
          v119 = SUB168(v3._0_16_,8);
          v29 = SUB168(v3._0_16_,0);
          v37 = SUB168(v4._0_16_,8);
          v120 = SUB168(v4._0_16_,0);
          v110 = core::ptr::null_mut__;
          v111 = core::ptr::null_mut__;
          v90 = v78;
          if v109 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10611cba8 */ panic!("kuna: unstructured goto to label_10611cba8");
          }
          /* kuna: unstructured goto to label_10611cba0 */ panic!("kuna: unstructured goto to label_10611cba0");
        }
// label_10611cfc4:
        a0 = v108;
      }
      /* kuna: unstructured goto to label_10611cfcc */ panic!("kuna: unstructured goto to label_10611cfcc");
    }
  }
  else {
    v25 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_SQL_access_is_unavailable_for_this_storage_backenda_run_must_contain_batchesinvalid_run_batch_byte_rangerun_batch_IDs_overlaprun_payload_timestamp_underflowempty_run_batchrun_byte_length_mismatchNode_is_already_loadedNode_must_be_loaded_to_serializefailed_to_write_the_buffered_data_,0x32);
    v109 = core::ptr::null_mut__;
  }
  v90 = &mut v25;
  v140 = SUB165(dat_109213990,0xb);
  v139 = SUB163(dat_109213990,8);
  v138 = SUB164(dat_109213990,4);
  v137 = SUB162(dat_109213990,2);
  v136 = SUB161(dat_109213990,1);
  v26 = SUB161(dat_109213990,0);
  v6._0_16_ = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtNtB8_16repository_store13legacy_import19RepositoryStoreDataEB8_(a1,&mut v26);
  v79 = SUB168(v6._0_16_,8);
  if SUB168(v6._0_16_,0) & 1 != 0 {
    /* kuna: unstructured goto to label_10611cfcc */ panic!("kuna: unstructured goto to label_10611cfcc");
  }
  if v79 != core::ptr::null_mut__ { // branch-flip
    v28._0_8_ = v79 as u64;
    if *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_10611d278 */ panic!("kuna: unstructured goto to label_10611d278");
    }
    if (v79[2] as u64) <= 0x7ffffffffffffffe {
      v79[2] = v79[2] + 1;
      v52 = v79[3];
      __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtBO_16repository_store16StoredRepositoryINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB2l_5clone5Clone5cloneBO_(&mut v26,v52);
      v48 = *((v52 + 0x20) as *mut *mut u8);
      v79[2] = v79[2] + -1;
      v53 = *(v28._0_8_ as *mut i64);
      *(v28._0_8_ as *mut i64) = v53 + -1;
      LORelease();
      v52 = v65;
      v88 = v68;
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v28);
        v52 = v66;
        v88 = v69;
      }
      v75 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26))) as *mut i64;
      v53 = CONCAT53(v140,v139);
      v84 = *v75;
      v80 = v144; // branch-flip
      if v53 != 0 {
        v52 = v53 * 0xa1 + 0xa9;
        v88 = &mut v75[v53 * -0x14 + -0x14];
        v57 = 0x10;
      }
      else {
        v57 = 0;
      }
      /* kuna: unstructured goto to label_10611ca94 */ panic!("kuna: unstructured goto to label_10611ca94");
    }
  }
  else {
    v80 = core::ptr::null_mut__;
    v53 = 0;
    v143 = core::ptr::null_mut__;
    v57 = 0;
    v84 = -1;
    v75 = 0x109214228 as *mut i64;
    v52 = v64;
    v88 = v67;
// label_10611ca94:
    v51 = (CONCAT17(-(0 <= v84),CONCAT16(-(b'\0' <= (((v84 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v84 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v84 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v84 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v84 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v84 as u64) >> 8) as u8)),-(b'\0' <= (v84 as u8))))))))) & 0x8080808080808080) as *mut i64;
    v138 = 0;
    v137 = 0;
    v136 = 0;
    v140 = ((v52 as u64) >> 0x18) as [u8; 5];
    v139 = v52 as [u8; 3];
    v79 = &mut v75[1];
    v78 = (v75 as i64 + v53 + 1) as *mut i64;
    v142 = ((v88 as u64) >> 0x20) as u32;
    v141 = v88 as u32;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb16repository_store16StoredRepositoryEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs82bWklYMk3w_3std11collections4hash3map10IntoValuesNtNtB15_5delta17LocalRepositoryIdB11_EE9from_iterB15_(&mut v29,&mut v26);
    v79 = v120;
    v76 = v119;
    v138 = ((v41 as u64) >> 0x20) as u32;
    v137 = ((v41 as u64) >> 0x10) as u16;
    v136 = ((v41 as u64) >> 8) as u8;
    v26 = v41 as u8;
    if (0x2 as *mut i64) <= v120 {
      if (0x15 as *mut i64) <= v120 {
        /* kuna: unstructured goto to label_10611d290 */ panic!("kuna: unstructured goto to label_10611d290");
      }
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb16repository_store16StoredRepositoryNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyyNvMB1o_B1m_5indexE0EB1q_(v119,v120,1,&mut v26);
      /* kuna: unstructured goto to label_10611d114 */ panic!("kuna: unstructured goto to label_10611d114");
    }
    if v120 == core::ptr::null_mut__ {
      v52 = 0;
      v88 = v90;
      /* kuna: unstructured goto to label_10611cb10 */ panic!("kuna: unstructured goto to label_10611cb10");
    }
    v59 = v119[0x10];
    v52 = 0x90;
// label_10611caf8:
    v48 = (v59 + 1) as *mut u8;
    if v59 == 0xffffffffffffffff {
      v48 = 0xffffffffffffffff as *mut u8;
    }
    if v80 <= v48 {
      v80 = v48 as *mut i64;
    }
    v88 = v90;
// label_10611cb10:
    v28._8_8_ = v76 as u64;
    v28._0_8_ = v76 as u64;
    v27 = (v76 as i64 + v52) as *mut u8;
    v125._0_8_ = v29 as [u8; 8];
    __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtBS_16repository_store16StoredRepositoryEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1D_EE9from_iterINtNtNtB2s_8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB1D_ENCNvNtB1F_13legacy_import4loads0_0EEBS_(&mut v26,v28);
    v75 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v75[2] as *mut u8) != 0x1 { // branch-flip
      v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v52 = SUB168(v6._0_16_,0);
      v75[1] = SUB168(v6._0_16_,8);
      *(&mut v75[2] as *mut u8) = 1;
    }
    else {
      v52 = *v75;
    }
    *v75 = v52 + 1;
    v75 = CONCAT44(v138,CONCAT22(v137,CONCAT11(v136,v26))) as *mut i64;
    v79 = CONCAT53(v140,v139) as *mut i64;
    v81 = CONCAT44(v142,v141) as *mut i64;
    v36._8_8_ = v146 as i64;
    v36._0_8_ = v145 as u64;
    v113 = v147;
    v114 = v148;
    v90 = v88;
    if v75 == 0xffffffffffffffff as *mut i64 {
      /* kuna: unstructured goto to label_10611cfc4 */ panic!("kuna: unstructured goto to label_10611cfc4");
    }
    v119 = v146;
    v29 = v145;
    v37 = v148;
    v120 = v147;
    v110 = core::ptr::null_mut__;
    v111 = core::ptr::null_mut__;
    v78 = v143;
    v90 = v143;
    v83 = v144;
    if v109 == core::ptr::null_mut__ {
// label_10611cba0:
      v111 = core::ptr::null_mut__;
      v110 = core::ptr::null_mut__;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v88);
      v90 = v78;
    }
// label_10611cba8:
    v140 = SUB165(dat_106fe7360,0xb);
    v139 = SUB163(dat_106fe7360,8);
    v138 = SUB164(dat_106fe7360,4);
    v137 = SUB162(dat_106fe7360,2);
    v136 = SUB161(dat_106fe7360,1);
    v26 = SUB161(dat_106fe7360,0);
    v6._0_16_ = __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11root_handleNtNtB8_6client11ClientStateEB8_(a1,&mut v26);
    v76 = SUB168(v6._0_16_,8);
    v88 = v76;
    if SUB168(v6._0_16_,0) & 1 != 0 {
      /* kuna: unstructured goto to label_10611cbd0 */ panic!("kuna: unstructured goto to label_10611cbd0");
    }
    if v76 == core::ptr::null_mut__ {
      v88 = core::ptr::null_mut__;
      v36._0_16_ = ZEXT816(0);
      v52 = 0x109214228;
      /* kuna: unstructured goto to label_10611cd44 */ panic!("kuna: unstructured goto to label_10611cd44");
    }
    v31._0_8_ = v76 as u64;
    if *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0) as *mut i64) == 0 {
// label_10611d278:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transactiontoo_many_temporary_files_existunexpected_tagVec_is_sized_conservativelyInvalid_UTF8_,0x1c,0x1099448b8);
// label_10611d290:
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb16repository_store16StoredRepositoryNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyyNvMB11_BZ_5indexE0INtNtB27_3vec3VecBZ_EEB13_(v76,v79,&mut v26);
// label_10611d114:
      v59 = v76[0x10];
      v52 = v79 as i64 * 0x90;
      v50 = (v52 - 0x90) as u64 / 0x90;
      if 0x240 <= ((v52 - 0x90) as u64) {
        /* kuna: unstructured goto to label_10611d1c0 */ panic!("kuna: unstructured goto to label_10611d1c0");
      }
      v60 = 0;
      /* kuna: unstructured goto to label_10611d234 */ panic!("kuna: unstructured goto to label_10611d234");
    }
    a0 = v108;
    if (v76[2] as u64) <= 0x7ffffffffffffffe {
      v76[2] = v76[2] + 1;
      v51 = v76[3] as *mut i64;
      v78 = *v51 as *mut i64;
      v88 = (v78 as i64 + v51[1] + 1) as *mut i64;
      v52 = *v78;
      v59 = CONCAT17(-(0 <= v52),CONCAT16(-(b'\0' <= (((v52 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v52 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v52 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v52 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v52 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v52 as u64) >> 8) as u8)),-(b'\0' <= (v52 as u8))))))))) & 0x8080808080808080;
      v51 = v51[3] as *mut i64;
      v27 = dat_1099441f8 as *mut u8;
      v125._0_8_ = dat_1099441f0 as [u8; 8];
      v28._0_16_ = dat_1099441e0;
      v138 = ((v78 as u64) >> 0x20) as u32;
      v137 = ((v78 as u64) >> 0x10) as u16;
      v136 = ((v78 as u64) >> 8) as u8;
      v26 = v78 as u8;
      v140 = (v59 >> 0x18) as [u8; 5];
      v139 = v59 as [u8; 3];
      v142 = ((&mut v78[1] as u64) >> 0x20) as u32;
      v141 = &mut v78[1] as u32;
      __RINvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_4IterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtBP_6client21PersistedGitCommonDirENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB2i_8adapters10filter_map15filter_map_foldTRBL_RB1A_EBL_uNCNvMB1C_NtB1C_11ClientState28user_checkout_repository_ids0NCINvNtB3k_3map8map_foldBL_TBL_uEuNCINvXs8_NtB8_3setINtB5V_7HashSetBL_INtNtB2k_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB2g_7collect6ExtendBL_E6extendINtB3i_9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterBL_B1A_EB4h_EE0NCINvNvB2c_8for_each4callB5F_NCINvXs1i_B6_INtB6_7HashMapBL_uB6m_EIB7t_B5F_E6extendINtB5j_3MapB81_B5M_EE0E0E0E0EBP_(&mut v26,v28);
      v52 = v28._0_8_;
      v88 = v28._8_8_ as *mut i64;
      v36._0_16_ = v125._0_16_;
      v76[2] = v76[2] + -1;
      v53 = *v76;
      *v76 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v31);
      }
      if v52 == 0 {
// label_10611cbd0:
        *v108 = -1;
        v108[1] = v88 as i64;
        if v83 != core::ptr::null_mut__ {
          v52 = v83 as i64 * 9 + 0x11;
          if v52 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90 as i64 - (v83 as i64 * 8 + 8),v52,8);
          }
        }
        if v81 != core::ptr::null_mut__ {
          v88 = &mut v79[0xe];
          loop {
            v52 = v88[-1];
            if v52 != -1 && v52 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v88,v52,1);
            }
            if v88[-4] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88[-3],v88[-4],1);
            }
            v88 = &mut v88[0x16];
            v81 = (v81 as i64 + -1) as *mut i64;
            if !(v81 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v75 == core::ptr::null_mut__ {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v75 as i64 * 0xb0,0x10);
        return;
      }
// label_10611cd44:
      v108[5] = v29 as i64;
      v108[6] = v119 as i64;
      *v108 = v75 as i64;
      v108[1] = v79 as i64;
      v108[2] = v81 as i64;
      v108[3] = v90 as i64;
      v108[4] = v83 as i64;
      v108[7] = v120 as i64;
      v108[8] = v37 as i64;
      v108[9] = v52;
      v108[10] = v88 as i64;
      v108[0xb] = v36._0_8_;
      v108[0xc] = v36._8_8_;
      v108[0xd] = v80 as i64;
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994d698);
// label_10611d178:
  v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_,0x17);
// label_10611d1b8:
  if v53 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v53,1);
  }
// label_10611ce80:
  if 1 <= (v90 as i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v90,1);
  }
// label_10611d08c:
  v31._8_8_ = 0x30;
  v31._0_8_ = 0x1091d4224;
  v138 = ((v31 as u64) >> 0x20) as u32;
  v137 = ((v31 as u64) >> 0x10) as u16;
  v136 = ((v31 as u64) >> 8) as u8;
  v26 = v31 as u8;
  v140 = 0x106;
  v139 = 0x2ff84c;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v28,0x109434de3,&mut v26);
  v27 = v52 as *mut u8;
  v138 = 0xffffffff;
  v137 = 0xffff;
  v136 = 0xff;
  v26 = 0xff;
  v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v28,&mut v26) as *mut i64;
  if v102 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v102,1);
  }
// label_10611c78c:
  v46 = v47;
  if v104 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,v104,1);
  }
// label_10611c7a0:
  v52 = *v37;
  *v37 = v52 + -1;
  if v52 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v37);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&mut v29);
  if v106 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v119,(v106 as i64) << 5,8);
  }
  if v99 != v75 {
    v59 = v105 / 0x28;
    loop {
      v75 = v81[3] as *mut i64;
      v52 = *v75 + -1;
      *v75 = v52;
      if v52 != 0 { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v81);
        v52 = *v81;
      }
      else {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v81[3]);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v81);
        v52 = *v81;
      }
      if v52 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81[1],v52 << 5,8);
      }
      v81 = &mut v81[5];
      v59 -= 1;
      if !(v59 != 0) {
        break;
      }
    }
  }
  if v78 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v78 as i64 * 0x28,8);
  }
  if v115 != core::ptr::null_mut__ {
    v52 = v115 as i64 * 9 + 0x11;
    if v52 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114 as i64 - (v115 as i64 * 8 + 8),v52,8);
    }
  }
  if v113 != core::ptr::null_mut__ {
    v77 = (v36._8_8_ + 0x70) as *mut u64;
    v75 = v113;
    loop {
      v52 = v77[-1];
      if v52 != -1 && v52 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v77,v52,1);
      }
      if v77[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77[-3],v77[-4],1);
      }
      v77 = &mut v77[0x16];
      v75 = (v75 as i64 + -1) as *mut i64;
      if !(v75 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v36._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36._8_8_,v36._0_8_ * 0xb0,0x10);
  }
  v52 = *v40;
  *v40 = v52 + -1;
  if v52 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v40);
  }
  v79 = v46;
  v90 = v88;
// label_10611cfcc:
  *a0 = -1;
  a0[1] = v79 as i64;
  if v109 != core::ptr::null_mut__ {
    return;
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v90);
  return;
// label_10611d1c0:
  v60 = v50 & 0x1fffffffffffffc;
  v61 = &mut v76[0x34] as *mut u64;
  v72 = v50 & 0x1fffffffffffffc;
  v70 = v59;
  v71 = v59;
  v74 = v59;
  loop {
    if v59 <= v61[-0x12] {
      v59 = v61[-0x12];
    }
    if v74 <= *v61 {
      v74 = *v61;
    }
    if v71 <= v61[0x12] {
      v71 = v61[0x12];
    }
    if v70 <= v61[0x24] {
      v70 = v61[0x24];
    }
    v61 = &mut v61[0x48];
    v72 -= 4;
    if !(v72 != 0) {
      break;
    }
  }
  if v59 <= v74 {
    v59 = v74;
  }
  if v59 <= v71 {
    v59 = v71;
  }
  if v59 <= v70 {
    v59 = v70;
  }
  if v50 != v60 {
// label_10611d234:
    v53 = v50 - v60;
    v61 = &mut v76[v60 * 0x12 + 0x22] as *mut u64;
    loop {
      v62 = &mut v61[0x12];
      if v59 <= *v61 {
        v59 = *v61;
      }
      v53 -= 1;
      v61 = v62;
      if !(v53 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_10611caf8 */ panic!("kuna: unstructured goto to label_10611caf8");
}