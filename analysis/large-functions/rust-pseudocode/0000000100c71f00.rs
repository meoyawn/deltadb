// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c71f00
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow17render_top_toasts
// Demangled: <delta_app::DeltaWindow>::render_top_toasts

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow17render_top_toasts(mut a0: *mut u64, mut a1: *mut (), mut a2: i64, mut a3: *mut i64) // return-dupe x2
{
  let mut v1: u8; // w21
  let mut v2: [u8; 16]; // q0 | stack - 0x1080 | stack - 0x1088 | x8
  let mut v3: [u8; 16]; // q0 | stack - 0x1034 | stack - 0x1038 | stack - 0x1040 | stack - 0x9d8 | stack - 0x9e0 | x23
  let mut v4: [u8; 16]; // q0 | stack - 0x1098 | stack - 0x908 | stack - 0x90c | stack - 0x910 | stack - 0xa0c | stack - 0xa10 | stack - 0xa64 | stack - 0xa68 | stack - 0xa70 | w8 | x0 | x1 | x23 | x8 | x9
  let mut v5: [u8; 16]; // q0 | stack - 0xa0c | stack - 0xa10 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0xa0c | stack - 0xa10
  let mut v7: [u8; 16]; // q0 | stack - 0xa0c | stack - 0xa10
  let mut v8: [u8; 16]; // q0 | stack - 0xa0c | stack - 0xa10
  let mut v9: [u8; 16]; // q0 | stack - 0xa0c | stack - 0xa10
  let mut v10: [u8; 16]; // stack - 0x9b8
  let mut v11: u64; // stack - 0x908 | x23
  let mut v12: *mut u64; // stack - 0x2d8 | x27
  let mut v13: i64; // stack - 0x10a0 | stack - 0x900 | x8
  let mut v14: [i32; 2]; // stack - 0x90c | stack - 0x910 | stack - 0xa0c | stack - 0xa10 | w8
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x970 | stack - 0x990 | w8
  let mut v16: i64; // stack - 0xad8 | x8
  let mut v17: [u8; 8]; // stack - 0xad0 | w8
  let mut v18: [u8; 16]; // stack - 0xab8
  let mut v19: [u8; 16]; // stack - 0x108
  let mut v20: *mut i64; // stack - 0xac8 | x8
  let mut v21: i64; // stack - 0xa70 | x8 | x9
  let mut v22: [u64; 3]; // stack - 0x9f0 | stack - 0xa88 | x9
  let mut v23: i64; // d0 | stack - 0xa0
  let mut v24: [u8; 16]; // q0 | stack - 0x950
  let mut v25: [i32; 2]; // stack - 0x930 | stack - 0x970 | w8
  let mut v26: [u8; 16]; // q0 | stack - 0x1014 | stack - 0x1018 | stack - 0x101c | stack - 0x1020 | stack - 0x970 | stack - 0x9c0 | x8
  let mut v27: i64; // stack - 0x1088 | x8
  let mut v28: [u8; 1016]; // stack - 0x1008
  let mut v29: [u8; 104]; // stack - 0xb40
  let mut v30: u64; // d0 | stack - 0x1070 | stack - 0xa10
  let mut v31: i64; // tmp_ldxn | x8
  let mut v32: *mut [u8; 16]; // stack - 0x300 | x0 | x24 | x27
  let mut v33: *mut [u8; 16]; // x0 | x24
  let mut v34: *mut [u8; 16]; // stack - 0x2f8 | x26 | x8
  let mut v35: *mut [u8; 16]; // stack - 0x2e0 | stack - 0x300 | x23
  let mut v36: i64; // stack - 0x1090 | stack - 0x98 | stack - 0x9d8 | tmp_ldxn | x22 | x23 | x8 | x9
  let mut v37: *mut [u8; 16]; // stack - 0x2e0 | stack - 0x300 | x0 | x23 | x24
  let mut v38: *mut u64; // stack - 0x2d8 | x25
  let mut v39: f32; // s0
  let mut v40: i64; // d0 | q0 | stack - 0xa0 | tmp_ldxn | x0 | x21 | x8
  let mut v41: f32; // s8
  let mut v42: i64; // stack - 0x1098 | stack - 0x908 | stack - 0x910 | x8 | x9
  let mut v43: i64; // stack - 0x1090 | x10 | x23 | x8
  let mut v44: u64; // stack - 0x1080
  let mut v45: u64; // stack - 0x1078 | x9
  let mut v46: u64; // q0 | stack - 0x1068
  let mut v47: u64; // d1 | stack - 0x1060
  let mut v48: u64; // q1 | stack - 0x1058
  let mut v49: u64; // stack - 0x1050
  let mut v50: u64; // stack - 0x1048
  let mut v51: u64; // stack - 0x1040
  let mut v52: u32; // stack - 0x1038
  let mut v53: u32; // stack - 0x1034
  let mut v54: u64; // d0 | stack - 0x1030 | stack - 0x9d0
  let mut v55: u32; // stack - 0x1028
  let mut v56: u32; // stack - 0x1024
  let mut v57: f32; // s9 | stack - 0x1020
  let mut v58: f32; // s0 | stack - 0x101c
  let mut v59: u32; // stack - 0x1018
  let mut v60: u32; // stack - 0x1014
  let mut v61: u32; // stack - 0x1010
  let mut v62: u16; // stack - 0x100c
  let mut v63: u16; // stack - 0x100a
  let mut v64: i64; // stack - 0xc10 | x8
  let mut v65: u64; // stack - 0xac0 | x9
  let mut v66: u64; // stack - 0xaa8 | x8
  let mut v67: [u8; 16]; // q0 | stack - 0xaa0
  let mut v68: u32; // stack - 0xa68
  let mut v69: u32; // stack - 0xa64 | w8
  let mut v70: [u8; 16]; // q1 | stack - 0xa60
  let mut v71: u32; // stack - 0xa50
  let mut v72: u32; // stack - 0xa4c
  let mut v73: u64; // q0 | stack - 0xa48
  let mut v74: u64; // d1 | stack - 0xa40
  let mut v75: u64; // q1 | stack - 0xa38
  let mut v76: u64; // d0 | stack - 0xa30
  let mut v77: u32; // stack - 0xa28
  let mut v78: u32; // stack - 0xa24
  let mut v79: u64; // d1 | stack - 0xa20
  let mut v80: u64; // q1 | stack - 0xa18
  let mut v81: *mut *const (); // q0 | stack - 0xa08
  let mut v82: u64; // d1 | stack - 0x1060 | stack - 0xa00 | x8 | x9
  let mut v83: u64; // q1 | stack - 0x1058 | stack - 0x9f8 | stack - 0xaa8 | x8
  let mut v84: [u8; 16]; // d0 | q0 | q1 | stack - 0x1048 | stack - 0x1050 | stack - 0x9f0 | stack - 0xa88 | x9
  let mut v85: [u8; 16]; // d0 | q0 | stack - 0x1024 | stack - 0x1028 | stack - 0x1030 | stack - 0x9d0 | stack - 0xaa0
  let mut v86: u64; // stack - 0x960 | stack - 0x9b0 | x8
  let mut v87: u32; // stack - 0x9a8
  let mut v88: [u8; 16]; // q0 | stack - 0x990
  let mut v89: [u8; 16]; // q1 | stack - 0x980
  let mut v90: [u8; 16]; // d1 | q0 | q1 | stack - 0x960 | stack - 0x980 | x8
  let mut v91: [u8; 16]; // q1 | stack - 0x940
  let mut v92: i64; // stack - 0x928 | x0
  let mut v93: [u8; 16]; // q0 | stack - 0x920 | stack - 0x960
  let mut v94: [u8; 16]; // q1 | stack - 0x10a0 | stack - 0x8f8 | stack - 0x900 | stack - 0x9f8 | stack - 0xa00 | stack - 0xa60 | x10 | x8
  let mut v95: u64; // d0 | stack - 0x8f0
  let mut v96: u64; // q0 | stack - 0x8e8 | stack - 0xa48
  let mut v97: u64; // d1 | stack - 0x8e0 | stack - 0xa40
  let mut v98: u64; // q1 | stack - 0x8d8 | stack - 0xa38
  let mut v99: u64; // d0 | stack - 0x8d0 | stack - 0xa30
  let mut v100: u64; // q0 | stack - 0x8c8
  let mut v101: u64; // d1 | stack - 0x8c0 | stack - 0xa20
  let mut v102: u64; // q1 | stack - 0x8b8 | stack - 0xa18
  let mut v103: u8; // stack - 0x8b0
  let mut v104: u8; // stack - 0x8a8
  let mut v105: u64; // stack - 0x8a0
  let mut v106: u64; // stack - 0x898
  let mut v107: u64; // stack - 0x888
  let mut v108: u64; // stack - 0x880
  let mut v109: u64; // stack - 0x848
  let mut v110: u64; // stack - 0x3e0
  let mut v111: u64; // stack - 0x3d0
  let mut v112: u64; // stack - 0x3c8
  let mut v113: u64; // stack - 0x3c0
  let mut v114: u32; // stack - 0x3b8
  let mut v115: u32; // stack - 0x3b0
  let mut v116: u8; // stack - 0x390
  let mut v117: u8; // stack - 0x388
  let mut v118: u8; // stack - 0x380
  let mut v119: u64; // stack - 0x378
  let mut v120: u64; // stack - 0x370
  let mut v121: u8; // stack - 0x360
  let mut v122: u8; // stack - 0x348
  let mut v123: u8; // stack - 0x330
  let mut v124: u8; // stack - 0x318
  let mut v125: *mut [u8; 16]; // stack - 0x300 | x0 | x23 | x24
  let mut v126: *mut [u8; 16]; // stack - 0x2f8 | x26
  let mut v127: u64; // stack - 0x2f0
  let mut v128: *mut [u8; 16]; // stack - 0x2e0 | x0 | x23 | x24
  let mut v129: *mut u64; // stack - 0x2d8 | x25 | x27
  let mut v130: u64; // stack - 0x2d0
  let mut v131: [u8; 16]; // q0 | stack - 0x2a0 | stack - 0x2b0 | stack - 0x2c0
  let mut v132: [u8; 16]; // q0 | stack - 0x2a0 | stack - 0x2b0 | stack - 0x2c0
  let mut v133: [u8; 16]; // q0 | stack - 0x2a0 | stack - 0x2b0 | stack - 0x2c0
  let mut v134: u64; // stack - 0x290
  let mut v135: u32; // stack - 0x288
  let mut v136: u32; // stack - 0x274
  let mut v137: u32; // stack - 0x260
  let mut v138: u8; // stack - 0x25c
  let mut v139: u8; // stack - 0x248
  let mut v140: u64; // d0 | ram 0x106fee0c0 | stack - 0x234
  let mut v141: u64; // stack - 0x228
  let mut v142: u64; // stack - 0x1c8
  let mut v143: u32; // stack - 0x168
  let mut v144: u32; // stack - 0x160
  let mut v145: u32; // stack - 0x130
  let mut v146: u32; // stack - 0x128
  let mut v147: u32; // stack - 0x120
  let mut v148: u32; // stack - 0x110
  let mut v149: u32; // stack - 0x10c
  let mut v150: u32; // stack - 0xf8
  let mut v151: u32; // stack - 0xe4
  let mut v152: u32; // stack - 0xd8
  let mut v153: u32; // stack - 0xc4
  let mut v154: u32; // stack - 0xbc
  let mut v155: u16; // stack - 0xaf
  let mut v156: i64; // stack - 0x98 | x23
  let mut v157: [u8; 16]; // q1 | stack - 0x90
  
  v30 = 0;
  v13 = 0;
  v42 = 8;
  v43 = 0;
  if *((a1 as i64 + 0xbd8) as *mut i32) != 0 {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 as i64 + 0xbd8);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs5yj3heXl1W2_12delta_common12error_banner11ErrorBannerENtNtB7_7element11IntoElement16into_any_elementCs8hsSsqM5tuH_9delta_app(v14,v4);
    v36 = v43;
    if v43 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v13);
    }
    v34 = (v42 + v36 * 0x18) as *mut [u8; 16];
    v5._4_4_ = v14[1];
    v5._0_4_ = v14[0];
    v5._8_8_ = v81 as u64;
    *v34 = v5._0_16_;
    *(v34[1] as *mut u64) = v82;
    v43 = v36 + 1;
  }
  if *((a1 as i64 + 0x130) as *mut i64) != 2 {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 as i64 + 0x148);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs5yj3heXl1W2_12delta_common12error_banner11ErrorBannerENtNtB7_7element11IntoElement16into_any_elementCs8hsSsqM5tuH_9delta_app(v14,v4);
    v36 = v43;
    if v43 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v13);
    }
    v34 = (v42 + v36 * 0x18) as *mut [u8; 16];
    v6._4_4_ = v14[1];
    v6._0_4_ = v14[0];
    v6._8_8_ = v81 as u64;
    *v34 = v6._0_16_;
    *(v34[1] as *mut u64) = v82;
    v43 = v36 + 1;
  }
  if *((a1 as i64 + 0x348) as *mut i64) != -1 {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 as i64 + 0x360);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs5yj3heXl1W2_12delta_common11info_banner10InfoBannerENtNtB7_7element11IntoElement16into_any_elementCs8hsSsqM5tuH_9delta_app(v14,v4);
    v36 = v43;
    if v43 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v13);
    }
    v34 = (v42 + v36 * 0x18) as *mut [u8; 16];
    v7._4_4_ = v14[1];
    v7._0_4_ = v14[0];
    v7._8_8_ = v81 as u64;
    *v34 = v7._0_16_;
    *(v34[1] as *mut u64) = v82;
    v43 = v36 + 1;
  }
  if *((a1 as i64 + 3000) as *mut i32) != 0 {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 as i64 + 3000);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs5yj3heXl1W2_12delta_common12error_banner11ErrorBannerENtNtB7_7element11IntoElement16into_any_elementCs8hsSsqM5tuH_9delta_app(v14,v4);
    v36 = v43;
    if v43 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v13);
    }
    v34 = (v42 + v36 * 0x18) as *mut [u8; 16];
    v8._4_4_ = v14[1];
    v8._0_4_ = v14[0];
    v8._8_8_ = v81 as u64;
    *v34 = v8._0_16_;
    *(v34[1] as *mut u64) = v82;
    v43 = v36 + 1;
  }
  v37 = &mut v4;
  v38 = v15 as *mut u64;
  v34 = &mut v16 as *mut [u8; 16];
  v35 = *((a1 as i64 + 0x1d8) as *mut *mut [u8; 16]);
  if 2 <= (v35 as i64) {
    if (0x2 as *mut u8) <= &mut v35[-1][0xe] {
      if v35 == 0x4 as *mut [u8; 16] {
        if *((a1 as i64 + 0x1e0) as *mut u8) == 0x19 {
          /* kuna: unstructured goto to label_100c72e7c */ panic!("kuna: unstructured goto to label_100c72e7c");
        }
        v4._0_16_ = *((a1 as i64 + 0x1e0) as *mut [u8; 16]);
        v94._0_8_ = *((a1 as i64 + 0x1f0) as *mut u64);
        /* kuna: unstructured goto to label_100c72108 */ panic!("kuna: unstructured goto to label_100c72108");
      }
      if *((a1 as i64 + 0x1e0) as *mut u8) != 0x19 { // branch-flip
        v14[1] = ((*((a1 as i64 + 0x1e0) as *mut u64) as u64) >> 0x20) as i32;
        v14[0] = *((a1 as i64 + 0x1e0) as *mut u64) as i32;
        v81 = *((a1 as i64 + 0x1e8) as *mut *mut *const ());
        v82 = *((a1 as i64 + 0x1f0) as *mut u64);
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v14,a1 as i64 + 0x1e0);
      }
      v32 = v14 as *mut [u8; 16];
      v16 = 2;
      /* kuna: unstructured goto to label_100c72154 */ panic!("kuna: unstructured goto to label_100c72154");
    }
// label_100c72114:
    v16 = -1;
    /* kuna: unstructured goto to label_100c72188 */ panic!("kuna: unstructured goto to label_100c72188");
  }
  if v35 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_100c72114 */ panic!("kuna: unstructured goto to label_100c72114");
  }
  v16 = 0;
  if *((a1 as i64 + 0x1b8) as *mut i64) != 0 {
// label_100c7219c:
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,0x10780a8f7,0x30);
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v4,0x109536c60);
    v117 = 2;
    v118 = 0x18;
    v119 = 0x10780a927;
    v120 = 0x1f;
    v138 = 5;
    v139 = 0xff;
    v135 = 0;
    v136 = 0;
    v114 = 0xffffffff;
    v115 = 0xffffffff;
    v110 = 0;
    v137 = 0x1010101;
    v121 = 0xff;
    v122 = 0xff;
    v123 = 0xff;
    v124 = 0xff;
    v125 = core::ptr::null_mut__;
    v127 = 0;
    v140 = dat_106fee0c0;
    v128 = core::ptr::null_mut__;
    v130 = 0;
    v111 = 0;
    v112 = 8;
    v113 = 0;
    v131._0_16_ = ZEXT816(0);
    v134 = 0;
    v116 = 2;
    v132._0_16_ = v131._0_16_;
    v133._0_16_ = v131._0_16_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v19,0x10780a946,7);
    v12 = v129;
    v37 = v128;
    v152 = 0xffffffff;
    *(&mut v38[0x110] as *mut u8) = 0xff;
    v153 = 0xffffffff;
    v141 = 0xffffffffffffffff;
    v142 = 0xffffffffffffffff;
    v144 = 0xffffffff;
    *(&mut v38[0x118] as *mut u8) = 1;
    v143 = 0;
    v155 = 0;
    v138 = 2;
    v140._0_5_ = CONCAT14(3,v140 as u32);
    v148 = 2;
    if v128 != core::ptr::null_mut__ {
      if *v129 as *mut *const () != core::ptr::null_mut__ {
        (*(*v129 as *mut *const ()))(v128);
      }
      if v12[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v12[1],v12[2]);
      }
    }
    v128 = 0x1 as *mut [u8; 16];
    v129 = 0x109546790 as *mut u64;
    __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v14,v4,0x109546748);
    v36 = CONCAT44(v14[1],v14[0]);
    v67._0_16_ = v34[0xd];
    v37 = &mut v4;
// label_100c726bc:
    __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v21,0x11c);
    v77 = 0x3f600000;
    v71 = 0x18;
    __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v22,&mut v21,0x1095527d8);
    loop {
      v40 = *((v34[2] as i64 + 8) as *mut i64);
      *(v34[0xd] as *mut i64) = *(v34[2] as *mut i64);
      *((v34[0xd] as i64 + 8) as *mut i64) = v40;
      v34[0xf] = *((v34[5] as i64 + 8) as *mut [u8; 16]);
      v83 = v66;
      v14[1] = 0;
      v14[0] = 0;
      v84._0_8_ = v22[0];
      v3._8_8_ = 0;
      v10._8_8_ = 0;
      v10._0_8_ = v26._8_8_;
      v26._0_16_ = v10._0_16_ << 0x40;
      v87 = 0;
      if v36 != 0 {
        v85._0_16_ = v67._0_16_;
        v3._8_8_ = v36;
      }
      if v16 == -1 {
// label_100c72a4c:
        __RNvXs3_NtCs5yj3heXl1W2_12delta_common5toastNtB5_12ToastSurfaceNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v27,v14,0x109552850);
        /* kuna: unstructured goto to label_100c72a60 */ panic!("kuna: unstructured goto to label_100c72a60");
      }
      v88._0_16_ = *v34;
      v89._0_16_ = v34[1];
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v4,0x109536c60);
      v117 = 2;
      v118 = 0x18;
      v119 = 0x10780a9a3;
      v120 = 0x1f;
      v138 = 5;
      v139 = 0xff;
      v135 = 0;
      v136 = 0;
      v114 = 0xffffffff;
      v115 = 0xffffffff;
      v110 = 0;
      v137 = 0x1010101;
      v121 = 0xff;
      v122 = 0xff;
      v123 = 0xff;
      v124 = 0xff;
      v125 = core::ptr::null_mut__;
      v127 = 0;
      v140 = dat_106fee0c0;
      v128 = core::ptr::null_mut__;
      v130 = 0;
      v111 = 0;
      v112 = 8;
      v113 = 0;
      v131._0_16_ = ZEXT816(0);
      v134 = 0;
      v116 = 2;
      v37[0x85][8] = 1;
      v154 = 0xffff003f;
      v149 = 0;
      v150 = 0xffffffff;
      v151 = 0xffffffff;
      v37[0x84][0] = 0xff;
      v141 = 0xfffffffffffffffd;
      v147 = 0;
      v145 = 0;
      v146 = 2;
      v132._0_16_ = v131._0_16_;
      v133._0_16_ = v131._0_16_;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v15,0x10780a9c2,7);
      v34 = v126;
      v35 = v125;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v32 != core::ptr::null_mut__ { // branch-flip
        *v32 = v15._0_16_;
        *(v32[1] as *mut u64) = v90._0_8_;
        if v35 != core::ptr::null_mut__ {
          if *(*v34 as *mut *mut *const ()) != core::ptr::null_mut__ {
            (**(*v34 as *mut *mut *const ()))(v35);
          }
          if *((*v34 as i64 + 8) as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,*((*v34 as i64 + 8) as *mut i64),*(v34[1] as *mut i64));
          }
        }
        v125 = v32;
        v126 = 0x1095527f0 as *mut [u8; 16];
        v40 = a3[1];
        v36 = a3[2];
        if (v36 != -1 && (v31 = *((v36 + 8) as *mut i64), *((v36 + 8) as *mut i64) = v31 + 1, v31 < 0)) {
          (*(SoftwareBreakpoint(1,0x100c72f08) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v157._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
        v23 = v40;
        v156 = v36;
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v15,&mut v23);
        if v15._0_4_ == 0 {
          /* kuna: unstructured goto to label_100c72eec */ panic!("kuna: unstructured goto to label_100c72eec");
        }
        *((v38 as i64 + 0x44) as *mut u64) = *((v38 as i64 + 4) as *mut u64);
        *((v38 as i64 + 0x4c) as *mut u64) = *((v38 as i64 + 0xc) as *mut u64);
        v93._0_16_ = v90._0_16_;
        v25[0] = v15._0_4_;
        if v36 != -1 {
          v40 = *((v36 + 8) as *mut i64);
          *((v36 + 8) as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,0x50,8);
          }
        }
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v24,v25);
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v25);
        if v92 != -1 {
          v36 = *((v92 + 8) as *mut i64);
          *((v92 + 8) as *mut i64) = v36 + -1;
          LORelease();
          if v36 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,0x50,8);
          }
        }
        v38 = v129;
        v35 = v128;
        v15._0_16_ = v88._0_16_;
        v90._0_16_ = v89._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
        v37 = v32;
        if v33 != core::ptr::null_mut__ {
          *(*v33 as *mut u64) = v15._0_8_;
          *(&mut (*v33)[8] as *mut u64) = v15._8_8_;
          *(v33[1] as *mut u64) = v90._0_8_;
          *(&mut v33[1][8] as *mut u64) = v90._8_8_;
          v33[2] = v24._0_16_;
          v33[3] = v91._0_16_;
          if v35 != core::ptr::null_mut__ {
            if *v38 as *mut *const () != core::ptr::null_mut__ {
              (*(*v38 as *mut *const ()))(v35);
            }
            if v38[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v38[1],v38[2]);
            }
          }
          v128 = v33;
          v129 = 0x109552820 as *mut u64;
          __RNvXsi_NtNtNtCsEUXNfmgVVH_2ui10components6button11icon_buttonNtB5_10IconButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v15,v4,0x1095062b8);
          if (v26._0_8_ as *mut i64 != core::ptr::null_mut__ && (v36 = *(v26._0_8_ as *mut i64), *(v26._0_8_ as *mut i64) = v36 + -1, v36 + -1 == 0)) {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellNtNtCsknDSj2gI8Pz_4gpui8platform17TextRenderingModeEE9drop_slowB1f_(v26);
          }
          v26._0_16_ = v15._0_16_;
          v86 = v90._0_8_;
          /* kuna: unstructured goto to label_100c72a4c */ panic!("kuna: unstructured goto to label_100c72a4c");
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
// label_100c72e7c:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v4,a1 as i64 + 0x1e0);
// label_100c72108:
      v32 = &mut v4;
      v16 = 1;
// label_100c72154:
      *((*v34 as i64 + 8) as *mut [u8; 16]) = *v32;
      v65 = *(v32[1] as *mut u64);
      if (v16 == *((a1 as i64 + 0x1b8) as *mut i64) && (__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v17,a1 as i64 + 0x1c0) != 0)) {
        /* kuna: unstructured goto to label_100c72338 */ panic!("kuna: unstructured goto to label_100c72338");
      }
// label_100c72188:
      if (v35 as i64) <= 2 {
        if (v35 == core::ptr::null_mut__ || (v35 != 0x1 as *mut [u8; 16])) {
          /* kuna: unstructured goto to label_100c72338 */ panic!("kuna: unstructured goto to label_100c72338");
        }
        /* kuna: unstructured goto to label_100c7219c */ panic!("kuna: unstructured goto to label_100c7219c");
      }
      if v35 != 0x3 as *mut [u8; 16] {
        /* kuna: unstructured goto to label_100c7238c */ panic!("kuna: unstructured goto to label_100c7238c");
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,0x10780a94d,0xd);
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v21,0xb4);
      v77 = 0x3f600000;
      v71 = 0xe;
      __RNvMNtNtCsknDSj2gI8Pz_4gpui8elements9animationNtB2_9Animation3new(v14,2,0);
      v84._8_2_ = 0x100;
      v38[0x1f] = CONCAT44(v14[1],v14[0]);
      v38[0x20] = v81 as u64;
      *(&mut v37[10][8] as *mut u64) = v82;
      *(v37[0xb] as *mut u64) = v83;
      *(&mut v37[0xb][8] as *mut u64) = v84._0_8_;
      *(v37[0xc] as *mut u64) = v84._8_8_;
      v103 = 2;
      v104 = 0x18;
      v105 = 0x10780a984;
      v106 = 0x1f;
      v95 = CONCAT44(v72,v71);
      v96 = v73;
      v97 = v74;
      v98 = v75;
      v100 = CONCAT44(v78,v77);
      v99 = v76;
      v101 = v79;
      v102 = v80;
      v4._8_4_ = v68;
      v4._0_8_ = v21;
      v4._12_4_ = v69;
      v94._0_16_ = v70._0_16_;
      v109 = 1;
      v107 = 1;
      v108 = 0x109537ed0;
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements9animation16AnimationElementNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconEECs8hsSsqM5tuH_9delta_app(v22,v4);
      v36 = 0;
    }
  }
// label_100c72338:
  v27 = 0;
  if ((v16 != -1 && (v16 != 0)) && (0x19 <= v17[0])) {
    v36 = *v20;
    *v20 = v36 + -1;
    LORelease();
    if v36 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v20);
    }
  }
// label_100c72a60:
  v36 = v43;
  if v27 != 0 {
    if v43 == v13 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v13);
    }
    v34 = (v42 + v36 * 0x18) as *mut [u8; 16];
    v2._8_8_ = v44;
    v2._0_8_ = v27;
    *v34 = v2._0_16_;
    *(v34[1] as *mut u64) = v45;
    v43 = v36 + 1;
  }
  if *((a1 as i64 + 0xbf8) as *mut i32) != 0 {
    v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a3 + 0x28,*((a1 as i64 + 0xbf8) as *mut i32),*((a1 as i64 + 0xbfc) as *mut u32));
    if SUB168(v5._0_16_,0) != 0 {
      (**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(v4);
      if v4._8_8_ == -0x3943efaed778af25 && v4._0_8_ == 0x22eb8a2bae7b39b6 {
        if *((SUB168(v5._0_16_,0) + 0xa1) as *mut u8) & 1 != 0 {
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 as i64 + 0xbf8);
          __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs5yj3heXl1W2_12delta_common5toast11StatusToastENtNtB7_7element11IntoElement16into_any_elementCs8hsSsqM5tuH_9delta_app(v14,v4);
          v36 = v43;
          if v43 == v13 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v13);
          }
          v34 = (v42 + v36 * 0x18) as *mut [u8; 16];
          v9._4_4_ = v14[1];
          v9._0_4_ = v14[0];
          v9._8_8_ = v81 as u64;
          *v34 = v9._0_16_;
          *(v34[1] as *mut u64) = v82;
          v43 = v36 + 1;
        }
        /* kuna: unstructured goto to label_100c72b60 */ panic!("kuna: unstructured goto to label_100c72b60");
      }
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x20,0x1095468c0);
// label_100c72ec8:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
// label_100c72eec:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0);
    (*(SoftwareBreakpoint(1,0x100c72f08) as *mut *const ()))();
    return;
  }
// label_100c72b60:
  if v43 == 0 {
    *a0 = 0;
    if v13 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v13 * 0x18,8);
    return;
  }
  if *((a1 as i64 + 0x3b0) as *mut u8) == 0x2 {
    v36 = *a3;
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27selected_native_thread_view(v14,a1,v36);
    if v14[0] != 0 {
      v4._4_4_ = v14[1];
      v4._0_4_ = v14[0];
      v4._8_8_ = v81 as u64;
      v94._8_8_ = v83;
      v94._0_8_ = v82;
      v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,v14[0],v14[1]);
      v40 = SUB168(v5._0_16_,0);
      if (v40 == 0 || ((**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v21), CONCAT44(v69,v68) != 0x622b2340d1d71ebf || v21 != -0x5a1f0f1fd87d22d2)) {
        /* kuna: unstructured goto to label_100c72ec8 */ panic!("kuna: unstructured goto to label_100c72ec8");
      }
      __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView21right_side_visibility(&mut v21,v40,a2,v36);
      if v69 as u8 == 0x1 {
        if *((v40 + 0x3050) as *mut u8) != 0x2 { // branch-flip
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
          if v4._8_8_ != -1 {
            v36 = *((v4._8_8_ + 8) as *mut i64);
            *((v4._8_8_ + 8) as *mut i64) = v36 + -1;
            LORelease();
            if v36 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._8_8_,0x50,8);
            }
          }
        }
        else {
          v1 = *((v40 + 0x3018) as *mut u8);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
          if v4._8_8_ != -1 {
            v36 = *((v4._8_8_ + 8) as *mut i64);
            *((v4._8_8_ + 8) as *mut i64) = v36 + -1;
            LORelease();
            if v36 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._8_8_,0x50,8);
            }
          }
          v41 = 0.0;
          if v1 == 0x2 {
            /* kuna: unstructured goto to label_100c72cd8 */ panic!("kuna: unstructured goto to label_100c72cd8");
          }
        }
        v41 = __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size(a2) as f32 * 2.375;
        /* kuna: unstructured goto to label_100c72cd8 */ panic!("kuna: unstructured goto to label_100c72cd8");
      }
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4);
      if v4._8_8_ != -1 {
        v36 = *((v4._8_8_ + 8) as *mut i64);
        *((v4._8_8_ + 8) as *mut i64) = v36 + -1;
        LORelease();
        if v36 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._8_8_,0x50,8);
        }
      }
    }
  }
  v41 = 0.0;
// label_100c72cd8:
  v30 = 0;
  v46 = 0;
  v47 = 0;
  v48 = 0;
  v49 = 0;
  v50 = 0;
  v51 = 0;
  v59 = 0;
  v62 = 1;
  v39 = *((a2 + 0x1b38) as *mut f32);
  v58 = v41 + __RNvCs5yj3heXl1W2_12delta_common15titlebar_height(a2) as f32 + 12.0;
  v56 = 1;
  v52 = 1;
  v55 = 0x41000000;
  v54 = 0x4100000041000000;
  v53 = 0x41000000;
  v57 = v39 + -12.0;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v28,0x109551c30);
  *((v64 + 0x1b8) as *mut u64) = 0x3e80000000000001;
  *((v64 + 0x1c0) as *mut u64) = 0x3e80000000000001;
  *((v64 + 0x279) as *mut u8) = 3;
  v4._8_8_ = v42;
  v4._0_8_ = v42;
  v94._8_8_ = v42 + v43 * 0x18;
  v94._0_8_ = v13;
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB1k_ENCINvYINtNtNtB1o_8elements3div8StatefulNtB4J_3DivENtB1m_13ParentElement8childrenB1k_INtB3M_3VecB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v29,v4);
  memcpy(v4,v28,0x530);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v14,v4);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8hsSsqM5tuH_9delta_app(&mut v30,v14);
  v85._12_4_ = v56;
  v85._8_4_ = v55;
  v26._4_4_ = v58;
  v26._0_4_ = v57;
  v26._12_4_ = v60;
  v26._8_4_ = v59;
  v85._0_8_ = v54;
  v86 = CONCAT26(v63,CONCAT24(v62,v61));
  v14[1] = ((v30 as u64) >> 0x20) as i32;
  v14[0] = v30 as i32;
  v81 = v46 as *mut *const ();
  v82 = v47;
  v83 = v48;
  v84._8_8_ = v50;
  v84._0_8_ = v49;
  v3._8_4_ = v52;
  v3._0_8_ = v51;
  v3._12_4_ = v53;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements8anchored8AnchoredECs8hsSsqM5tuH_9delta_app(v4,v14);
  v94._8_8_ = 0;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements8deferred8DeferredECs8hsSsqM5tuH_9delta_app(a0,v4);
  return;
// label_100c7238c:
  if v35 != 0x4 as *mut [u8; 16] { // branch-flip
    v21 = a1 as i64 + 0x1e0;
    v14[1] = ((&mut v21 as u64) >> 0x20) as i32;
    v14[0] = &mut v21 as i32;
    v81 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x1093631dd,v14);
    v11 = v4._8_8_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,v4._8_8_,v94._0_8_);
    if v4._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v4._0_8_,1);
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 as i64 + 0xae8);
    __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtCs8hsSsqM5tuH_9delta_app33ConnectionStatusToastUpdateActionENtNtB7_7element11IntoElement16into_any_elementB14_(v14,v4);
  }
  else {
    v21 = a1 as i64 + 0x1e0;
    v14[1] = ((&mut v21 as u64) >> 0x20) as i32;
    v14[0] = &mut v21 as i32;
    v81 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x1093631c3,v14);
    v11 = v4._8_8_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,v4._8_8_,v94._0_8_);
    if v4._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v4._0_8_,1);
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v4,0x109536c60);
    v117 = 2;
    v118 = 0x18;
    v119 = 0x10780a95a;
    v120 = 0x21;
    v138 = 5;
    v139 = 0xff;
    v135 = 0;
    v136 = 0;
    v114 = 0xffffffff;
    v115 = 0xffffffff;
    v110 = 0;
    v137 = 0x1010101;
    v121 = 0xff;
    v122 = 0xff;
    v123 = 0xff;
    v124 = 0xff;
    v125 = core::ptr::null_mut__;
    v127 = 0;
    v140 = dat_106fee0c0;
    v128 = core::ptr::null_mut__;
    v130 = 0;
    v111 = 0;
    v112 = 8;
    v113 = 0;
    v131._0_16_ = ZEXT816(0);
    v134 = 0;
    v116 = 2;
    v132._0_16_ = v131._0_16_;
    v133._0_16_ = v131._0_16_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v19,0x10780a97b,9);
    v12 = v129;
    v35 = v128;
    v152 = 0xffffffff;
    *(&mut v38[0x110] as *mut u8) = 0xff;
    v153 = 0xffffffff;
    v141 = 0xffffffffffffffff;
    v142 = 0xffffffffffffffff;
    v144 = 0xffffffff;
    *(&mut v38[0x118] as *mut u8) = 1;
    v143 = 0;
    v155 = 0;
    v138 = 2;
    v140._0_5_ = CONCAT14(3,v140 as u32);
    v148 = 2;
    v37 = &mut v4;
    if v128 != core::ptr::null_mut__ {
      if *v129 as *mut *const () != core::ptr::null_mut__ {
        (*(*v129 as *mut *const ()))(v128);
      }
      if v12[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v12[1],v12[2]);
      }
    }
    v128 = 0x1 as *mut [u8; 16];
    v129 = 0x1095467c0 as *mut u64;
    __RNvXs7_NtNtNtCsEUXNfmgVVH_2ui10components6button6buttonNtB5_6ButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v14,v4,0x109546748);
  }
  v36 = CONCAT44(v14[1],v14[0]);
  v67._0_16_ = v34[0xd];
  /* kuna: unstructured goto to label_100c726bc */ panic!("kuna: unstructured goto to label_100c726bc");
}