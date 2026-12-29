// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1010ad010
// Symbol: __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView16render_statusbar
// Demangled: <delta_app::subagent_view::SubagentView>::render_statusbar

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView16render_statusbar(mut a0: u128, mut a1: [u8; 16], mut a2: *mut (), mut a3: i64, mut a4: *mut i64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | q1 | q8 | q9 | stack - 0x974 | stack - 0x978 | stack - 0x97c | stack - 0x980 | x1:x0
  let mut v2: [u8; 16]; // q0 | stack - 0x974 | stack - 0x978 | stack - 0x97c | stack - 0x980
  let mut v3: [u8; 16]; // q0 | stack - 0x910 | stack - 0x968 | stack - 0x96c | stack - 0x970 | x1:x0
  let mut v4: [u8; 16]; // q1 | stack - 0x968 | stack - 0x96c | stack - 0x970
  let mut v5: *mut [u8; 16]; // stack - 0x2d0 | stack - 0x2f0 | x20 | x21
  let mut v6: *mut u64; // stack - 0x2e8 | x19
  let mut v7: [u8; 16]; // d0 | q0 | s0 | stack - 0x4170 | stack - 0x8f8 | stack - 0x900 | x8 | x9
  let mut v8: u32; // stack - 0x46d8 | w1
  let mut v9: [u8; 8]; // stack - 0x588 | w8
  let mut v10: [u8; 16]; // d0 | q0 | q1 | stack - 0x1ed0 | stack - 0x4188 | stack - 0x8f0
  let mut v11: [u8; 7]; // stack - 0x2490
  let mut v12: [u8; 200]; // stack - 0x500
  let mut v13: [u8; 1344]; // stack - 0x2a50
  let mut v14: [u8; 1016]; // stack - 0x46b8
  let mut v15: [u8; 200]; // stack - 0x42b8
  let mut v16: [u8; 16]; // q0 | stack - 0x4170
  let mut v17: [u8; 16]; // q0 | stack - 0x4188
  let mut v18: [i64; 7]; // stack - 0x4110 | x8
  let mut v19: [u64; 2]; // stack - 0x3fd8
  let mut v20: [u8; 112]; // stack - 0x3fc0
  let mut v21: [u8; 1016]; // stack - 0x39e0
  let mut v22: [u8; 1016]; // stack - 0x2f80
  let mut v23: [u8; 1016]; // stack - 0x34b0
  let mut v24: [u8; 104]; // stack - 0x2fe8
  let mut v25: [u8; 24]; // stack - 0x24b0
  let mut v26: [u8; 120]; // stack - 0x1a08
  let mut v27: u64; // d0 | stack - 0xeb0
  let mut v28: [u8; 24]; // stack - 0x1ef0
  let mut v29: [u8; 104]; // stack - 0x9e8
  let mut v30: [u8; 880]; // stack - 0x13e0
  let mut v31: [u8; 24]; // stack - 0x1930
  let mut v32: [u8; 104]; // stack - 0xf18
  let mut v33: [u8; 104]; // stack - 0x3518
  let mut v34: [u8; 1224]; // stack - 0x3f10
  let mut v35: [u8; 1328]; // stack - 0x1910
  let mut v36: [u8; 104]; // stack - 0x438
  let mut v37: i32; // stack - 0x980 | w8
  let mut v38: i64; // d0 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x948
  let mut v40: i32; // stack - 0x920 | stack - 0x980 | w8
  let mut v41: [u8; 104]; // stack - 0x3a48
  let mut v42: [*mut i64; 2]; // stack - 0x40d0 | x8
  let mut v43: [*mut i64; 2]; // stack - 0x40b8 | x8
  let mut v44: [*mut i64; 2]; // stack - 0x40a0 | x8
  let mut v45: [*mut i64; 2]; // stack - 0x4088 | x8
  let mut v46: [*mut i64; 2]; // stack - 0x4058 | x8
  let mut v47: [*mut i64; 2]; // stack - 0x4040 | x8
  let mut v48: [*mut i64; 2]; // stack - 0x4070 | x8
  let mut v49: [*mut i64; 2]; // stack - 0x4028 | x8
  let mut v50: [*mut i64; 6]; // stack - 0x4018 | x8
  let mut v51: [u8; 104]; // stack - 0x41f0
  let mut v52: [u8; 16]; // q1 | stack - 0x1ed0 | stack - 0x4160 | stack - 0x8f0 | x8
  let mut v53: i64; // tmp_ldxn | x8 | x9
  let mut v54: u32; // w0 | w8
  let mut v55: *mut [u8; 16]; // stack - 0x2f0 | x0 | x21 | x22
  let mut v56: u64; // x1
  let mut v57: u64; // x1
  let mut v58: i64; // d0 | stack - 0x900 | stack - 0x98 | tmp_ldxn | x0 | x21 | x22 | x23 | x8
  let mut v59: u64; // d0 | stack - 0x1ed0 | x22
  let mut v60: i64; // d0 | stack - 0x8f8 | stack - 0xa0 | tmp_ldxn | x24 | x8
  let mut v61: *mut u8; // x24
  let mut v62: f32; // s0 | s8 | s9
  let mut v63: u64; // q0 | stack - 0x1ec8 | x0 | x19 | x2 | x25
  let mut v64: f32; // s0 | s8 | w8
  let mut v65: u32; // stack - 0x46d4 | w2
  let mut v66: i64; // stack - 0x46d0 | x0
  let mut v67: i64; // stack - 0x42c0 | stack - 0x508 | x19
  let mut v68: u64; // stack - 0x4178 | x8
  let mut v69: [u8; 16]; // q1 | stack - 0x4160
  let mut v70: u32; // stack - 0x4150
  let mut v71: u32; // stack - 0x414c
  let mut v72: u64; // q0 | stack - 0x4148
  let mut v73: u64; // d1 | stack - 0x4140
  let mut v74: u64; // q1 | stack - 0x4138
  let mut v75: u64; // d0 | stack - 0x4130
  let mut v76: u32; // stack - 0x4128
  let mut v77: u32; // stack - 0x4124
  let mut v78: u64; // d1 | stack - 0x4120
  let mut v79: u64; // q1 | stack - 0x4118
  let mut v80: u8; // stack - 0x40d8 | w8
  let mut v81: u8; // stack - 0x40c0 | w8
  let mut v82: u8; // stack - 0x40a8 | w8
  let mut v83: u8; // stack - 0x4090 | w8
  let mut v84: u8; // stack - 0x4078 | w8
  let mut v85: u8; // stack - 0x4060 | w8
  let mut v86: u8; // stack - 0x4048 | w8
  let mut v87: u8; // stack - 0x4030 | w8
  let mut v88: u8; // stack - 0x3fe4 | w10
  let mut v89: u8; // stack - 0x3fe3 | w8
  let mut v90: u8; // stack - 0x3fe2 | w8
  let mut v91: u64; // stack - 0x3fc8
  let mut v92: u64; // d0 | stack - 0x3f50 | stack - 0x980
  let mut v93: u64; // q0 | stack - 0x3f48 | stack - 0x978
  let mut v94: [u8; 16]; // q1 | stack - 0x3f40 | stack - 0x970
  let mut v95: [u8; 16]; // q0 | stack - 0x3f30
  let mut v96: u64; // stack - 0x3f20 | x8
  let mut v97: i64; // stack - 0x35e8 | x8
  let mut v98: i64; // stack - 0x30b8 | x8
  let mut v99: u64; // stack - 0x3070
  let mut v100: i64; // stack - 0x2b88 | x8
  let mut v101: u32; // stack - 0x2510
  let mut v102: u8; // stack - 0x2498
  let mut v103: u8; // stack - 0x2489
  let mut v104: [u8; 7]; // stack - 0x2488
  let mut v105: u8; // stack - 0x2481
  let mut v106: [u8; 7]; // stack - 0x2480
  let mut v107: u64; // q0 | ram 0x10957c208 | stack - 0x2479 | x8
  let mut v108: u64; // stack - 0x2070
  let mut v109: u64; // stack - 0x1f58
  let mut v110: u32; // stack - 0x1f50
  let mut v111: u32; // stack - 0x1f10
  let mut v112: u8; // stack - 0x1ed8
  let mut v113: u64; // d0 | stack - 0x1ec0 | stack - 0x4178 | x8
  let mut v114: u64; // q0 | stack - 0x1eb8
  let mut v115: u64; // d0 | stack - 0x1eb0
  let mut v116: u16; // stack - 0x1ea8
  let mut v117: [u8; 6]; // stack - 0x1ea6
  let mut v118: u32; // stack - 0x1990
  let mut v119: u32; // stack - 0x1950
  let mut v120: u8; // stack - 0x1937
  let mut v121: u8; // stack - 0x1918
  let mut v122: u64; // stack - 0x1070
  let mut v123: i64; // stack - 0xfe8 | x8
  let mut v124: u64; // q0 | stack - 0xea8
  let mut v125: u32; // stack - 0x97c
  let mut v126: u32; // stack - 0x978
  let mut v127: u32; // stack - 0x974
  let mut v128: u32; // stack - 0x970
  let mut v129: u32; // stack - 0x96c
  let mut v130: u64; // stack - 0x968
  let mut v131: [u8; 16]; // d0 | q0 | stack - 0x3f30 | stack - 0x960
  let mut v132: u64; // d1 | stack - 0x3f20 | stack - 0x950 | x8
  let mut v133: u64; // d0 | stack - 0x940
  let mut v134: u64; // q0 | stack - 0x938
  let mut v135: u64; // stack - 0x930 | x8
  let mut v136: u32; // stack - 0x91c | stack - 0x97c
  let mut v137: u32; // stack - 0x918 | stack - 0x978
  let mut v138: u32; // stack - 0x914 | stack - 0x974
  let mut v139: u32; // stack - 0x910 | stack - 0x970
  let mut v140: [u8; 12]; // stack - 0x90c
  let mut v141: u64; // d0 | stack - 0x8e0
  let mut v142: u64; // q0 | stack - 0x4148 | stack - 0x8d8
  let mut v143: u64; // d1 | stack - 0x4140 | stack - 0x8d0
  let mut v144: u64; // q1 | stack - 0x4138 | stack - 0x8c8
  let mut v145: u64; // d0 | stack - 0x4130 | stack - 0x8c0
  let mut v146: u64; // q0 | stack - 0x8b8
  let mut v147: u64; // d1 | stack - 0x4120 | stack - 0x8b0
  let mut v148: u64; // q1 | stack - 0x4118 | stack - 0x8a8
  let mut v149: u8; // stack - 0x8a0
  let mut v150: u64; // d0 | stack - 0x89f
  let mut v151: [u8; 7]; // stack - 0x2488 | stack - 0x897
  let mut v152: u8; // stack - 0x2481 | stack - 0x890
  let mut v153: [u8; 7]; // stack - 0x2480 | stack - 0x88f
  let mut v154: u64; // q0 | stack - 0x2479 | stack - 0x888
  let mut v155: u64; // stack - 0x878
  let mut v156: u64; // stack - 0x870
  let mut v157: u64; // d0 | stack - 0x1ed0 | stack - 0x868
  let mut v158: u64; // q0 | stack - 0x1ec8 | stack - 0x860
  let mut v159: u64; // d0 | stack - 0x1ec0 | stack - 0x858
  let mut v160: u64; // q0 | stack - 0x1eb8 | stack - 0x850
  let mut v161: u64; // d0 | stack - 0x1eb0 | stack - 0x848
  let mut v162: u64; // q0 | stack - 0x840
  let mut v163: u64; // stack - 0x838
  let mut v164: u8; // stack - 0x580
  let mut v165: u64; // stack - 0x578
  let mut v166: u64; // stack - 0x570
  let mut v167: i64; // stack - 0x508 | x19
  let mut v168: u64; // stack - 0x3d0
  let mut v169: u64; // stack - 0x3c0
  let mut v170: u64; // stack - 0x3b8
  let mut v171: [u8; 16]; // q0 | ram 0x107bba700 | stack - 0x3b0
  let mut v172: u32; // stack - 0x3a0
  let mut v173: u8; // stack - 0x380
  let mut v174: u8; // stack - 0x378
  let mut v175: u8; // stack - 0x370
  let mut v176: u64; // stack - 0x368
  let mut v177: u64; // stack - 0x360
  let mut v178: u8; // stack - 0x350
  let mut v179: u8; // stack - 0x338
  let mut v180: u8; // stack - 0x320
  let mut v181: u8; // stack - 0x308
  let mut v182: *mut [u8; 16]; // stack - 0x2f0 | x0 | x21 | x22
  let mut v183: *mut u64; // stack - 0x2e8 | x19
  let mut v184: u64; // stack - 0x2e0
  let mut v185: *mut [u8; 16]; // stack - 0x2d0 | x0 | x20 | x21
  let mut v186: *mut u64; // stack - 0x2c8 | x19
  let mut v187: u64; // stack - 0x2c0
  let mut v188: u64; // stack - 0x2b0
  let mut v189: u64; // stack - 0x2a8
  let mut v190: u64; // stack - 0x2a0
  let mut v191: u64; // stack - 0x298
  let mut v192: u64; // stack - 0x290
  let mut v193: u64; // stack - 0x288
  let mut v194: u64; // stack - 0x280
  let mut v195: u32; // stack - 0x278
  let mut v196: u32; // stack - 0x264
  let mut v197: u32; // stack - 0x250
  let mut v198: u16; // stack - 0x24c
  let mut v199: u8; // stack - 0x238
  let mut v200: u64; // d0 | ram 0x106fee0c0 | stack - 0x224
  let mut v201: u64; // stack - 0x218
  let mut v202: u32; // stack - 0x120
  let mut v203: u32; // stack - 0x118
  let mut v204: u32; // stack - 0x110
  let mut v205: u32; // stack - 0xfc
  let mut v206: u32; // stack - 0xe8
  let mut v207: u32; // stack - 0xd4
  let mut v208: u8; // stack - 0xc0
  let mut v209: u32; // stack - 0xac
  let mut v210: u8; // stack - 0xa8
  let mut v211: i64; // stack - 0x98 | x21
  let mut v212: [u8; 16]; // q1 | stack - 0x90
  
  v122 = 0;
  v108 = 0;
  v99 = 0;
  v48[0] = core::ptr::null_mut__;
  v58 = *a4;
  v60 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v58) as *mut i64);
  v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v58 + 0x28,*((a3 + 0x1488) as *mut u32),*((a3 + 0x148c) as *mut u32));
  if SUB168(v1._0_16_,0) != 0 { // branch-flip
    (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v7);
    if v7._8_8_ != 0x882ba23dc1d0bb || v7._0_8_ != 0x3c1063ddb4a9fd19 {
      /* kuna: unstructured goto to label_1010ae298 */ panic!("kuna: unstructured goto to label_1010ae298");
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,SUB168(v1._0_16_,0) + 0x1460);
    v62 = __RNvCse8sEpx4w0MC_14delta_settings22prose_line_height_rems(v58) as f32;
    v1._0_16_ = __RNvCsNfHbTgLyfQ_16buffer_font_size24adjusted_buffer_rem_size(v58);
    v3._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v58 + 0x28,v8,v65);
    v58 = SUB168(v3._0_16_,0);
    if v58 != 0 {
      (**((SUB168(v3._0_16_,8) + 0x18) as *mut *mut *const ()))(v7);
      if v7._8_8_ == -0xc1040e2e837e64d && v7._0_8_ == 0x752fbe3d67108bf1 {
        v62 = v62 * SUB164(v1._0_16_,0);
        __RNvXse_CsjU9zNRQX3kr_7editor6NtB5_18EditorScrollHandleNtNtNtCsEUXNfmgVVH_2ui10components9scrollbar16ScrollableHandle10max_offset(v58 + 0x1378);
        v1._0_16_ = a1._0_16_;
        __RNvXse_CsjU9zNRQX3kr_7editor6NtB5_18EditorScrollHandleNtNtNtCsEUXNfmgVVH_2ui10components9scrollbar16ScrollableHandle6offset(v58 + 0x1378);
        v64 = SUB164(v1._0_16_,0) + SUB164(a1._0_16_,0);
        __RNvXse_CsjU9zNRQX3kr_7editor6NtB5_18EditorScrollHandleNtNtNtCsEUXNfmgVVH_2ui10components9scrollbar16ScrollableHandle8viewport(v7,v58 + 0x1378);
        v64 = v7._12_4_ as f32 - v64;
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v7,0x10957c1b0);
        if v9[0] != 0xff {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8hsSsqM5tuH_9delta_app(v9);
        }
        v9[0] = 0x2;
        v164 = 0x18;
        v165 = 0x107bbde40;
        v166 = 0x17;
        memcpy(v10,v7,0x3f8);
        memcpy(&mut v11,v12,0x130);
        *((v167 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v167 + 0x200) as *mut u64) = 0x4010000000000001;
        *((v167 + 0x27c) as *mut u8) = 4;
        *((v167 + 0x198) as *mut u64) = 0x3ec0000000000001;
        *((v167 + 0x1b0) as *mut u64) = 0x3ec0000000000001;
        *((v167 + 0x1a0) as *mut u64) = 0x3ec0000000000001;
        *((v167 + 0x1a8) as *mut u64) = 0x3ec0000000000001;
        *((v167 + 0x110) as *mut u64) = 0x3f80000000000000;
        *((v167 + 0x250) as *mut u32) = 1;
        *((v167 + 0x254) as *mut u64) = 0;
        *((v167 + 0x25c) as *mut u64) = 0;
        if (((v64).to_bits() ^ ((((v64).to_bits() as i32) >> 0x1f) as u32) >> 1) as i32) < (((v62 + v62).to_bits() ^ ((((v62 + v62).to_bits() as i32) >> 0x1f) as u32) >> 1) as i32) {
          v27 = *((v60 + 0x35c) as *mut u64);
          v124 = *((v60 + 0x364) as *mut u64);
          *((v167 + 0x250) as *mut u32) = 1;
          *((v167 + 0x254) as *mut u64) = v27;
          *((v167 + 0x25c) as *mut u64) = v124;
        }
        memcpy(v7,v10,0x3f8);
        memcpy(v13,&mut v11,0x130);
        v59 = *(*((v60 + 0x84c) as *mut [u8; 16]) as *mut u64);
        v63 = *((v60 + 0x854) as *mut u64);
        v10._0_16_ = *((v60 + 0x84c) as *mut [u8; 16]);
        *((v167 + 0x150) as *mut u64) = 0;
        *((v167 + 0x158) as *mut u64) = v59;
        *((v167 + 0x160) as *mut u64) = v63;
        *((v167 + 0x168) as *mut u64) = 0;
        *((v167 + 0x170) as *mut u64) = 0;
        *((v167 + 0x178) as *mut u64) = 0;
        *((v167 + 0x180) as *mut u64) = 0;
        *((v167 + 0x188) as *mut u64) = 0;
        *((v167 + 400) as *mut u64) = 0;
        memcpy(v14,v7,0x3f8);
        v67 = v167;
        memcpy(v15,v13,0x130);
        v58 = *a4;
        v54 = __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView6status(a3,v58) & 0xff;
        if 4 <= v54 { // branch-flip
          if 6 <= v54 { // branch-flip
            if v54 != 6 { // branch-flip
              __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v16,0x3c);
              v59 = 7;
              v76 = 0x3f600000;
              v70 = 7;
              __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c270);
              v61 = _UnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
            }
            else {
              __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v16,0xf3);
              v76 = 0x3f600000;
              v70 = 0xe;
              __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c258);
              v61 = _StoppedUnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
              v59 = 7;
            }
          }
          else if v54 != 4 { // branch-flip
            __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v16,0x11c);
            v76 = 0x3f600000;
            v70 = 8;
            __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c240);
            v61 = _FailedStoppedUnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
            v59 = 6;
          }
          else {
            __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v16,0x34);
            v76 = 0x3f600000;
            v70 = 0x12;
            __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c228);
            v61 = _CompletedFailedStoppedUnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
            v59 = 9;
          }
        }
        else if 2 <= v54 { // branch-flip
          if v54 != 2 { // branch-flip
            __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(v16,0x2f);
            v76 = 0x3f600000;
            v70 = 0xe;
            __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c210);
            v61 = _Waiting_to_syncCompletedFailedStoppedUnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
            v59 = 0xf;
          }
          else {
            __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v16,0xb4);
            v76 = 0x3f600000;
            v70 = 1;
            v106 = SUB167(dat_10957c1f8,9);
            v105 = SUB161(dat_10957c1f8,8);
            v104 = SUB167(dat_10957c1f8,1);
            v103 = SUB161(dat_10957c1f8,0);
            v107 = dat_10957c208;
            __RNvMNtNtCsknDSj2gI8Pz_4gpui8elements9animationNtB2_9Animation3new(v10,2,0);
            v116 = 0x100;
            v157 = v10._0_8_;
            v158 = v10._8_8_;
            v159 = v113;
            v160 = v114;
            v162 = CONCAT62(v117,0x100);
            v161 = v115;
            v59 = 7;
            v149 = 7;
            v150 = CONCAT17(v103,v11);
            v151 = v104;
            v153 = v106;
            v152 = v105;
            v154 = v107;
            v141 = CONCAT44(v71,v70);
            v142 = v72;
            v143 = v73;
            v144 = v74;
            v146 = CONCAT44(v77,v76);
            v145 = v75;
            v147 = v78;
            v148 = v79;
            v7._0_16_ = v16._0_16_;
            v52._0_16_ = v69._0_16_;
            v163 = 1;
            v155 = 1;
            v156 = 0x109537ea0;
            __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements9animation16AnimationElementNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconEECs8hsSsqM5tuH_9delta_app(v17,v7);
            v61 = _RunningWaiting_to_syncCompletedFailedStoppedUnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
          }
        }
        else if v54 != 0 { // branch-flip
          __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(v16,0x2f);
          v76 = 0x3f600000;
          v70 = 0xe;
          __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c1e0);
          v61 = _QueuedRunningWaiting_to_syncCompletedFailedStoppedUnknownControlled_by_parent_threadDeleteskill_rowskill_failure_rowGlobalskills_scope_selectorProjectSkill_ScopeDelta_couldn_t_find_your_home_directory_Delta_couldn_t_find_this_project_s_local_checkout_directory_Malformed_messagestderr____;
          v59 = 6;
        }
        else {
          __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v16,0x3c);
          v76 = 0x3f600000;
          v70 = 0xe;
          __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v17,v16,0x10957c1c8);
          v61 = _InactiveSignedInfailuresConflictFinishedSwitched_;
          v59 = 8;
        }
        __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView14selected_model(v18,a3,v58);
        if v18[0] != 2 { // branch-flip
          __RNvMsn_Cs8IpwkmZUuEM_11thread_viewNtB5_18ModelContextWindow9for_model(v19,v18);
          if v18[0] == 2 {
// label_1010ad688:
            v58 = a4[1];
            v10._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
            v60 = a4[2];
            /* kuna: unstructured goto to label_1010ad650 */ panic!("kuna: unstructured goto to label_1010ad650");
          }
          if (v89 & 1 == 0 && (v90 & 1 == 0)) {
            /* kuna: unstructured goto to label_1010ad688 */ panic!("kuna: unstructured goto to label_1010ad688");
          }
          v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v58 + 0x28,*((a3 + 0x14c8) as *mut u32),*((a3 + 0x14cc) as *mut u32));
          if SUB168(v1._0_16_,0) == 0 {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x1f,0x10956fe30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v7);
          if v7._8_8_ != 0xc9d60661509f9b0 || v7._0_8_ != -0x7d03343d044ebdfb {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x1f,0x10956fe30);
          }
          __RNvXsq_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKeyINtNtCs8Mbv00yxnRz_4core7convert4FromRNtCseVDtDuS7p7U_14language_model13LanguageModelE4from(v7,v18);
          v1._0_16_ = __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace23auto_compaction_enabled(SUB168(v1._0_16_,0),v7);
          v56 = SUB168(v1._0_16_,8);
          v63 = SUB168(v1._0_16_,0);
          v58 = *(v7._0_8_ as *mut i64);
          *(v7._0_8_ as *mut i64) = v58 + -1;
          LORelease();
          if v58 != 1 { // branch-flip
            v58 = *(v52._0_8_ as *mut i64);
            *(v52._0_8_ as *mut i64) = v58 + -1;
            LORelease();
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v7,v56,v63);
            v58 = *(v52._0_8_ as *mut i64);
            *(v52._0_8_ as *mut i64) = v58 + -1;
            LORelease();
            v56 = v57;
          }
          if v58 != 1 { // branch-flip
            v58 = a4[1];
            v10._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
            v60 = a4[2];
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v52,v56,v63);
            v58 = a4[1];
            v10._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
            v60 = a4[2];
          }
        }
        else {
          v91 = 0;
          v19[0] = 0;
          v58 = a4[1];
          v10._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
          v60 = a4[2];
// label_1010ad650:
          v63 = 0;
        }
        if v60 != -1 {
          v53 = *((v60 + 8) as *mut i64);
          *((v60 + 8) as *mut i64) = v53 + 1;
          if v53 < 0 {
            (*(SoftwareBreakpoint(1,0x1010ae2e4) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
        }
        v7._8_8_ = v60;
        v7._0_8_ = v58;
        v52._0_16_ = v10._0_16_;
        __RINvCs8IpwkmZUuEM_11thread_view21context_usage_popoverNCNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtBV_12SubagentView20render_statusbar_rows_0EBX_(v20,a3,v19,v63,*a4,v7);
        __RINvCs8IpwkmZUuEM_11thread_view16fast_mode_toggleNtNtCs8hsSsqM5tuH_9delta_app13subagent_view12SubagentViewNCNvMBN_BL_20render_statusbar_rows1_0EBP_(v7,a3,(v18[0] != 2) & v88,0,a4);
        v54 = __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView6status(a3,*a4);
        v92 = *((a3 + 0x1450) as *mut u64);
        v93 = *((a3 + 0x1458) as *mut u64);
        v94._0_16_ = *((a3 + 0x1460) as *mut [u8; 16]);
        v95._0_16_ = *((a3 + 0x1470) as *mut [u8; 16]);
        v96 = *((a3 + 0x1480) as *mut u64);
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v21,0x10957c288);
        *((v97 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v97 + 0x276) as *mut u8) = 1;
        *((v97 + 0x27c) as *mut u8) = 6;
        *((v97 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
        *((v97 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v22,0x10957c2a0);
        *((v100 + 0x1f8) as *mut u64) = 0;
        *((v100 + 0xf0) as *mut u64) = 0x3f80000000000001;
        *((v100 + 0xf8) as *mut u64) = 0x3f80000000000001;
        *((v100 + 0x238) as *mut u64) = 2;
        memcpy(v23,v22,0x530);
        *((v98 + 0x1b8) as *mut u64) = 0x3e80000000000001;
        *((v98 + 0x1c0) as *mut u64) = 0x3e80000000000001;
        v10._0_16_ = v17._0_16_;
        v113 = v68;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v24,v10);
        memcpy(v10,v23,0x530);
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v13);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v25,v61,v59);
        v102 = 0;
        v101 = 2;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v11,v13,0x1095112a8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v26,&mut v11);
        memcpy(&mut v27,v10,0x530);
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v11);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v28,0x107bbd85b,1);
        v112 = 0;
        v110 = 2;
        v111 = 0xe;
        v109 = 0x3e4ccccd00000001;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v10,&mut v11,0x1095112a8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v29,v10);
        memcpy(v30,&mut v27,0x530);
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v10);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v31,0x107bbde90,0x1b);
        v121 = 0;
        v118 = 2;
        v119 = 0xe;
        v120 = 1;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v27,v10,0x1095112a8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v32,&mut v27);
        memcpy(&mut v27,v30,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v30,&mut v27);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v33,v30);
        memcpy(v34,v21,0x530);
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v30,0x10957c2b8);
        *((v123 + 0x1f8) as *mut u64) = 0x4100000000000001;
        *((v123 + 0xf8) as *mut u64) = 1;
        *((v123 + 0x27c) as *mut u8) = 1;
        *((v123 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
        *((v123 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtBZ_12context_menu11ContextMenuEECs8hsSsqM5tuH_9delta_app(&mut v27,v20);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v32,&mut v27);
        memcpy(&mut v27,v30,0x530);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterNtNtNtNtCsEUXNfmgVVH_2ui10components6button11icon_button10IconButtonENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB46_INtB3K_6OptionB46_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v29,v7);
        memcpy(v7,&mut v27,0x530);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v35,a3 + 0x1550);
        __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector16ThinkingSelectorENtNtB7_7element11IntoElement16into_any_elementCs8IpwkmZUuEM_11thread_view(&mut v27,v35);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v36,&mut v27);
        memcpy(&mut v27,v7,0x530);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v7,a3 + 0x1530);
        __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view14model_selector13ModelSelectorENtNtB7_7element11IntoElement16into_any_elementB16_(v35,v7);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v29,v35);
        memcpy(v35,&mut v27,0x530);
        if 2 < (v54 & 0xff) - 1 {
// label_1010adfa4:
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v7,v35);
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v41,v7);
          memcpy(v7,v34,0x530);
          if v18[0] != 2 {
            if 0x19 <= v80 {
              v58 = *v42[0];
              *v42[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v42);
              }
            }
            if 0x19 <= v81 {
              v58 = *v43[0];
              *v43[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v43);
              }
            }
            if 0x19 <= v82 {
              v58 = *v44[0];
              *v44[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v44);
              }
            }
            if 0x19 <= v83 {
              v58 = *v45[0];
              *v45[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v45);
              }
            }
            if (v85 != 0xff && (0x19 <= v85)) {
              v58 = *v46[0];
              *v46[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v46);
              }
            }
            if (v86 != 0xff && (0x19 <= v86)) {
              v58 = *v47[0];
              *v47[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v47);
              }
            }
            if 0x19 <= v84 {
              v58 = *v48[0];
              *v48[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v48);
              }
            }
            if (v87 != 0xff && (0x19 <= v87)) {
              v58 = *v49[0];
              *v49[0] = v58 + -1;
              LORelease();
              if v58 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v49);
              }
            }
            v58 = *v50[0];
            *v50[0] = v58 + -1;
            LORelease();
            if v58 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(v50);
            }
          }
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v10,v7);
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v51,v10);
          memcpy(a2,v14,0x530);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v8);
          if v66 == -1 {
            return;
          }
          v58 = *((v66 + 8) as *mut i64);
          *((v66 + 8) as *mut i64) = v58 + -1;
          LORelease();
          if v58 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
          return;
        }
        memcpy(&mut v27,v35,0x530);
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v7,0x109536c60);
        v174 = 2;
        v175 = 0x18;
        v176 = 0x107bbd0b6;
        v177 = 0xd;
        v199 = 0xff;
        v195 = 0;
        v196 = 0;
        v172 = 0xffffffff;
        v168 = 0;
        v197 = 0x1010101;
        v178 = 0xff;
        v179 = 0xff;
        v180 = 0xff;
        v181 = 0xff;
        v182 = core::ptr::null_mut__;
        v184 = 0;
        v200 = dat_106fee0c0;
        v185 = core::ptr::null_mut__;
        v187 = 0;
        v169 = 0;
        v170 = 8;
        v188 = 0;
        v189 = 0;
        v190 = 0;
        v191 = 0;
        v192 = 0;
        v193 = 0;
        v194 = 0;
        v173 = 2;
        v210 = 1;
        v209 = 0xffff00f3;
        v206 = 0xffffffff;
        v207 = 0xffffffff;
        v208 = 0xff;
        v201 = 0xfffffffffffffffd;
        v204 = 0;
        v202 = 0;
        v171._0_16_ = dat_107bba700;
        v198 = 0x101;
        v205 = 8;
        v203 = 2;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v37,0x107bbd0c3,0xd);
        v6 = v183;
        v5 = v182;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v55 != core::ptr::null_mut__ { // branch-flip
          v1._4_4_ = v125;
          v1._0_4_ = v37;
          v1._8_4_ = v126;
          v1._12_4_ = v127;
          *v55 = v1._0_16_;
          *(v55[1] as *mut u64) = CONCAT44(v129,v128);
          if v5 != core::ptr::null_mut__ {
            if *v6 as *mut *const () != core::ptr::null_mut__ {
              (*(*v6 as *mut *const ()))(v5);
            }
            if v6[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v6[1],v6[2]);
            }
          }
          v182 = v55;
          v183 = 0x10957a8a0 as *mut u64;
          v60 = a4[1];
          v58 = a4[2];
          if (v58 != -1 && (v53 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v53 + 1, v53 < 0)) {
            (*(SoftwareBreakpoint(1,0x1010ae2e4) as *mut *const ()))();
            return;
          }
          v212._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
          v38 = v60;
          v211 = v58;
          __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v37,&mut v38);
          if v37 == 0 {
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0);
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x1f,0x10956fe30);
          }
          v137 = v126;
          v136 = v125;
          v138 = v127;
          v3._4_4_ = v129;
          v3._0_4_ = v128;
          v3._8_8_ = v130;
          v140._0_12_ = SUB1612(v3._0_16_,4);
          v139 = v128;
          v40 = v37;
          if v58 != -1 {
            v60 = *((v58 + 8) as *mut i64);
            *((v58 + 8) as *mut i64) = v60 + -1;
            LORelease();
            if v60 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v39,&mut v40);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v40);
          v58 = CONCAT44(v138,v137);
          if v58 != -1 {
            v60 = *((v58 + 8) as *mut i64);
            *((v58 + 8) as *mut i64) = v60 + -1;
            LORelease();
            if v60 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
            }
          }
          v5 = v185;
          v125 = ((v92 as u64) >> 0x20) as u32;
          v37 = v92 as i32;
          v127 = ((v93 as u64) >> 0x20) as u32;
          v126 = v93 as u32;
          v130 = SUB168(v94._0_16_,8);
          v129 = SUB164(v94._0_16_,4);
          v128 = SUB164(v94._0_16_,0);
          v131._0_16_ = v95._0_16_;
          v132 = v96;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut [u8; 16];
          if v55 != core::ptr::null_mut__ {
            *(v55[2] as *mut u64) = v131._0_8_;
            *(&mut v55[2][8] as *mut u64) = v131._8_8_;
            *(v55[3] as *mut u64) = v132;
            *(&mut v55[3][8] as *mut u64) = v39;
            *(v55[4] as *mut u64) = v133;
            *(&mut v55[4][8] as *mut u64) = v134;
            *(v55[5] as *mut u64) = v135;
            v2._4_4_ = v125;
            v2._0_4_ = v37;
            v2._8_4_ = v126;
            v2._12_4_ = v127;
            v4._4_4_ = v129;
            v4._0_4_ = v128;
            v4._8_8_ = v130;
            *v55 = v2._0_16_;
            v55[1] = v4._0_16_;
            if v5 != core::ptr::null_mut__ {
              if *v186 as *mut *const () != core::ptr::null_mut__ {
                (*(*v186 as *mut *const ()))(v5);
              }
              if v186[1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v186[1],v186[2]);
              }
            }
            v185 = v55;
            v186 = 0x10957a8d0 as *mut u64;
            __RNvXsi_NtNtNtCsEUXNfmgVVH_2ui10components6button11icon_buttonNtB5_10IconButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v37,v7,0x1095112a8);
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v29,&mut v37);
            memcpy(v35,&mut v27,0x530);
            /* kuna: unstructured goto to label_1010adfa4 */ panic!("kuna: unstructured goto to label_1010adfa4");
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x2b,0x10956fe30); // crossjump-dupe
      }
    }
  }
  else {
// label_1010ae298:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x2b,0x10956fe30);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_editor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0xf,0x10956fe30);
  (*(SoftwareBreakpoint(1,0x1010ae2e4) as *mut *const ()))();
  return;
}