// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x104a5a878
// Symbol: __RNvCse8sEpx4w0MC_14delta_settings15decode_settings
// Demangled: delta_settings::decode_settings

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings15decode_settings(mut a0: *mut u64, mut a1: u64, mut a2: u64) // return-dupe x4
{
  let mut v1: [u8; 16]; // q0 | ram 0x1086b348d | ram 0x1086b348e | ram 0x1086b348f | ram 0x1086b3490 | ram 0x1086b3491 | ram 0x1086b3492 | ram 0x1086b3493 | ram 0x1086b3494 | ram 0x1086b3495 | ram 0x1086b3496 | ram 0x1086b3497 | ram 0x1086b3498 | ram 0x1086b3499 | ram 0x1086b349a | ram 0x1086b349b | ram 0x1086b349c
  let mut v2: [u8; 16]; // q0
  let mut v3: [u8; 16]; // q0 | stack - 0x9f0
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x6f0 | stack - 0x6f8 | stack - 0x980 | stack - 0xa18 | stack - 0xa8
  let mut v5: [u8; 16]; // q1 | stack - 0x207 | stack - 0x208 | stack - 0x210 | stack - 0xa00 | w8
  let mut v6: [u8; 16]; // q1 | stack - 0x178 | x23
  let mut v7: [u8; 16]; // q0 | stack - 0x168
  let mut v8: *mut u8; // tmp
  let mut v9: u64; // stack - 0xc0 | x23
  let mut v10: u8; // stack - 0xb8 | w26
  let mut v11: u8; // stack - 0xb6 | w28
  let mut v12: u8; // q1 | stack - 0xb5 | w24
  let mut v13: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0x728 | stack - 0x730 | stack - 0x9a8 | stack - 0x9b0 | stack - 0x9f8 | stack - 0xa38 | stack - 0xd0 | w8 | x0 | x20 | x23 | x8
  let mut v14: [u8; 16]; // d0 | q0 | ram 0x10774e700 | stack - 0x730 | stack - 0x988 | stack - 0x990 | stack - 0x9a8 | stack - 0x9b0 | stack - 0xa40 | stack - 0xa48 | stack - 0xd0 | x0 | x1 | x20 | x25 | x8
  let mut v15: [u64; 2]; // d0 | q0 | stack - 0x128 | stack - 0x130 | stack - 0x9a8 | stack - 0x9b0 | stack - 0xa40 | stack - 0xa48 | x20
  let mut v16: [i64; 9]; // stack - 0x1c0 | x8
  let mut v17: [u8; 16]; // d0 | q0 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x170 | stack - 0x178 | stack - 0x9a8 | stack - 0xa40 | stack - 0xa48 | stack - 0xc8 | stack - 0xd0 | x0 | x20 | x22 | x8
  let mut v18: u64; // stack - 0x178 | x23
  let mut v19: u8; // stack - 0xe0 | w8
  let mut v20: u64; // d0 | stack - 0x130 | stack - 0xa48 | x20
  let mut v21: *mut *const (); // d0 | d1 | stack - 0x120 | stack - 0x718 | stack - 0x9a0 | stack - 0xa38 | stack - 0xc8 | x0 | x28 | x8
  let mut v22: *mut *const (); // d0 | d1 | q0 | q1 | stack - 0x160 | stack - 0x720 | stack - 0x9a8 | stack - 0xa30 | stack - 0xa38 | stack - 0xc8 | x8
  let mut v23: [u8; 480]; // stack - 0x488
  let mut v24: u64; // stack - 0x210
  let mut v25: i64; // stack - 0x490 | x9
  let mut v26: u64; // d0 | stack - 0x7d0
  let mut v27: [i32; 2]; // stack - 0x738 | w8
  let mut v28: [u8; 24]; // stack - 0x4a8
  let mut v29: [u8; 17]; // stack - 0x81
  let mut v30: bool; // tmpzr | w21 | w25 | w28 | zr
  let mut v31: bool; // tmpzr | w10 | zr
  let mut v32: *mut i64; // x0 | x20
  let mut v33: *mut u64; // x0 | x21
  let mut v34: *mut u64; // x0
  let mut v35: *mut u8; // stack - 0x128 | stack - 0xc8 | x0 | x1
  let mut v36: u64; // stack - 0xd0 | x0 | x2 | x22
  let mut v37: i64; // stack - 0x748 | stack - 0x9b0 | stack - 0xc0 | stack - 0xd8 | x0 | x22 | x25 | x8
  let mut v38: i64; // stack - 0xb8 | x0 | x20
  let mut v39: *mut i64; // x0 | x8
  let mut v40: *mut u64; // x0 | x22
  let mut v41: *mut *const (); // stack - 0x9a0 | x0
  let mut v42: u64; // x2
  let mut v43: i64; // d0 | stack - 0x130 | stack - 0xa48 | x20 | x8
  let mut v44: u64; // d0 | stack - 0x178 | stack - 0x750 | stack - 0x9b0 | stack - 0xa48 | x20 | x23 | x25 | x8 | x9
  let mut v45: *mut [u8; 16]; // stack - 0x758 | x24 | x9
  let mut v46: *mut [u8; 16]; // stack - 0x758 | x10 | x24 | x9
  let mut v47: u8; // stack - 0xb7 | w21 | w27
  let mut v48: u64; // x21 | x25 | x8 | x9
  let mut v49: *mut [u8; 16]; // stack - 0x758 | stack - 0xc8 | x0 | x10 | x11 | x24 | x9
  let mut v50: *mut [u8; 16]; // stack - 0x758 | x10 | x24 | x9
  let mut v51: i32; // s0
  let mut v52: i32; // d0
  let mut v53: [u8; 16]; // d1 | q1 | s1 | stack - 0x730 | stack - 0x9b0 | stack - 0xb5 | w24
  let mut v54: f32; // s0 | s1 | s8 | stack - 0xa60
  let mut v55: *mut *const (); // d0 | d1 | stack - 0x120 | stack - 0x720 | stack - 0xa38
  let mut v56: *mut *const (); // q0 | q1 | stack - 0x718 | stack - 0xa30 | stack - 0xc0 | x8
  let mut v57: [u8; 16]; // d0 | q0 | q1 | stack - 0x708 | stack - 0xa28
  let mut v58: [u8; 16]; // d1 | q0 | q1 | stack - 0x6f8 | stack - 0x700 | stack - 0xa18
  let mut v59: u64; // stack - 0x6f0 | stack - 0xa08 | x8 | x9
  let mut v60: *mut *const (); // d0 | stack - 0x1f0 | stack - 0x710 | stack - 0x9e0
  let mut v61: u64; // q0 | stack - 0x1e8 | stack - 0x708 | stack - 0x9d8
  let mut v62: u64; // d1 | stack - 0x1e0 | stack - 0x700 | stack - 0x9d0 | x8
  let mut v63: u64; // d0 | q1 | stack - 0x1d8 | stack - 0x6f8 | stack - 0x9c8
  let mut v64: u64; // q0 | stack - 0x1d0 | stack - 0x6f0 | stack - 0x9c0 | x8
  let mut v65: *mut *const (); // q0 | q1 | stack - 0x710 | stack - 0x998 | stack - 0x9a8 | stack - 0xa30 | stack - 0xc0 | x8
  let mut v66: [u8; 16]; // d1 | q0 | q1 | stack - 0x700 | stack - 0x708 | stack - 0x988 | stack - 0x990 | stack - 0x9a8 | stack - 0x9b0 | stack - 0xa28 | stack - 0xb8 | x0 | x1
  let mut v67: u64; // stack - 0x6e8 | stack - 0x970 | stack - 0xa08 | x8
  let mut v68: u64; // stack - 0x968
  let mut v69: u64; // q0 | stack - 0x7c8
  let mut v70: u64; // d1 | stack - 0x7c0
  let mut v71: u64; // q1 | stack - 0x7b8
  let mut v72: u64; // d0 | stack - 0x7b0
  let mut v73: u64; // q0 | stack - 0x7a8
  let mut v74: u64; // d1 | stack - 0x7a0
  let mut v75: u64; // q1 | stack - 0x798
  let mut v76: u64; // d0 | stack - 0x790
  let mut v77: u64; // q0 | stack - 0x788
  let mut v78: u64; // d1 | stack - 0x780
  let mut v79: u64; // q1 | stack - 0x778
  let mut v80: u64; // d0 | stack - 0x770
  let mut v81: u64; // q0 | stack - 0x768
  let mut v82: u64; // d1 | stack - 0x760
  let mut v83: *mut [u8; 16]; // q1 | stack - 0x758 | x9
  let mut v84: u64; // d0 | stack - 0x750 | x8
  let mut v85: i64; // q0 | stack - 0x748 | x8
  let mut v86: u64; // stack - 0x740 | x8
  let mut v87: *mut *const (); // d1 | q0 | q1 | stack - 0x718 | stack - 0xa30 | stack - 0xc0 | x8
  let mut v88: *mut *const (); // d0 | q1 | stack - 0x710 | stack - 0xb8
  let mut v89: u64; // q0 | stack - 0x708 | stack - 0xa20
  let mut v90: u64; // d1 | stack - 0x700 | stack - 0xa18 | x8
  let mut v91: u64; // q1 | stack - 0x6f8 | stack - 0xa10
  let mut v92: u64; // stack - 0x138 | stack - 0x6f0 | stack - 0xa08 | x8 | x9
  let mut v93: u64; // stack - 0x6e8 | stack - 0x90 | x8
  let mut v94: u64; // d0 | stack - 0x2a8 | stack - 0x7d0
  let mut v95: u64; // q0 | stack - 0x2a0 | stack - 0x7c8
  let mut v96: u64; // d1 | stack - 0x298 | stack - 0x7c0
  let mut v97: u64; // q1 | stack - 0x290 | stack - 0x7b8
  let mut v98: u64; // d0 | stack - 0x288 | stack - 0x7b0
  let mut v99: u64; // q0 | stack - 0x280 | stack - 0x7a8
  let mut v100: u64; // d1 | stack - 0x278 | stack - 0x7a0
  let mut v101: u64; // q1 | stack - 0x270 | stack - 0x798
  let mut v102: u64; // d0 | stack - 0x268 | stack - 0x790
  let mut v103: u64; // q0 | stack - 0x260 | stack - 0x788
  let mut v104: u64; // d1 | stack - 0x258 | stack - 0x780
  let mut v105: u64; // q1 | stack - 0x250 | stack - 0x778
  let mut v106: u64; // d0 | stack - 0x248 | stack - 0x770
  let mut v107: u64; // q0 | stack - 0x240 | stack - 0x768
  let mut v108: u64; // d1 | stack - 0x238 | stack - 0x760
  let mut v109: *mut [u8; 16]; // q1 | stack - 0x230 | stack - 0x758
  let mut v110: u64; // d0 | stack - 0x228 | stack - 0x750
  let mut v111: i64; // q0 | stack - 0x220 | stack - 0x748
  let mut v112: u64; // stack - 0x218 | stack - 0x740 | x8
  let mut v113: u8; // stack - 0x208 | w8
  let mut v114: [u8; 7]; // stack - 0x207
  let mut v115: *mut *const (); // d1 | q0 | stack - 0x200 | stack - 0x720
  let mut v116: *mut *const (); // q1 | stack - 0x1f8 | stack - 0x718
  let mut v117: *mut *const (); // d0 | stack - 0x1f0 | stack - 0x710
  let mut v118: u64; // q0 | stack - 0x1e8 | stack - 0x708
  let mut v119: u64; // d1 | stack - 0x1e0 | stack - 0x700 | x8
  let mut v120: u64; // d0 | q1 | stack - 0x1d8
  let mut v121: u64; // q0 | stack - 0x1d0 | x8
  let mut v122: *mut u8; // stack - 0x170 | x0
  let mut v123: u64; // stack - 0x168 | stack - 0xc0 | x8
  let mut v124: *mut *const (); // stack - 0x160 | x8
  let mut v125: u64; // d0 | stack - 0x158
  let mut v126: u64; // q0 | stack - 0x150
  let mut v127: u64; // d1 | stack - 0x148
  let mut v128: u64; // q1 | stack - 0x140
  let mut v129: u64; // stack - 0x138 | x8
  let mut v130: [u8; 16]; // q0 | stack - 0x128 | stack - 0x168 | stack - 0xa40
  let mut v131: *mut *const (); // q1 | stack - 0x118 | stack - 0xa30 | stack - 0xc0 | x8
  let mut v132: [u8; 16]; // q0 | stack - 0x110 | stack - 0xa28
  let mut v133: [u8; 16]; // q1 | stack - 0x100 | stack - 0xa18
  let mut v134: u64; // stack - 0xa08 | stack - 0xf0 | x8
  let mut v135: u8; // stack - 0xdf
  let mut v136: i64; // stack - 0x9b0 | stack - 0xd8 | x0 | x25
  let mut v137: u8; // stack - 0xb7 | w27
  let mut v138: u8; // stack - 0xb6 | w28
  let mut v139: u8; // q1 | stack - 0xb5 | w24
  let mut v140: u8; // stack - 0xb4
  let mut v141: u64; // d0 | q1 | stack - 0x708 | stack - 0x988 | stack - 0xa28 | stack - 0xb0
  let mut v142: u64; // q0 | stack - 0x700 | stack - 0xa20 | stack - 0xa8
  let mut v143: u64; // d1 | stack - 0x6f8 | stack - 0xa0 | stack - 0xa18
  let mut v144: u64; // q1 | stack - 0x6f0 | stack - 0x970 | stack - 0x98 | stack - 0xa10
  let mut v145: u64; // stack - 0x6e8 | stack - 0x90 | stack - 0x968 | stack - 0xa08 | x8
  let mut v146: [u8; 9]; // q0 | q1 | stack - 0x168 | stack - 0x710 | stack - 0xa30 | stack - 0xb8 | stack - 0xc0 | w26 | x0 | x23 | x8
  
  v14._8_8_ = a2;
  v14._0_8_ = a1;
  v21 = core::ptr::null_mut__;
  v65 = core::ptr::null_mut__;
  v66._8_8_ = a2;
  v66._0_8_ = a1;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(v13,v14);
  if v13._0_8_ == 0xffffffffffffffff as *mut i64 {
    v35 = _parsing_settings_JSONparsing_versioned_settingsvalidating_custom_providersparsing_legacy_settingsserializing_settingsIBM_Plex_Sanssettings_persistence_is_unavailable_;
    v42 = 0x15;
    v36 = v13._8_8_ as u64;
    /* kuna: unstructured goto to label_104a5b39c */ panic!("kuna: unstructured goto to label_104a5b39c");
  }
  v49 = &mut v13;
  v57._8_8_ = v89;
  v57._0_8_ = v88 as u64;
  v55 = v22;
  v56 = v87;
  v58._8_8_ = v91;
  v58._0_8_ = v90;
  v59 = v92;
  v15[0] = v13._0_8_ as u64;
  v15[1] = v13._8_8_ as u64;
  if __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,7,v15) != 0 { // branch-flip
    v32 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_portable_,8,v15) as *mut i64;
    if (v32 != core::ptr::null_mut__ && (0 <= *v32)) {
      __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeeECse8sEpx4w0MC_14delta_settings(v16,v32,_font_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,9);
      v30 = v16[0] != -1;
      if v30 {
        __RINvXs2_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5ValueNtNtCslyhr8wrNgdB_10serde_core2de12Deserializer16deserialize_enumNtNvXNvCse8sEpx4w0MC_14delta_settingssc_1__NtB24_8FontSizeNtBW_11Deserialize11deserialize9___VisitorEB24_(v13,v16);
        if v13[0] & 1 != 0 {
          v35 = _parsing_legacy_interface_font_sizecode_font_sizeCodeFontSizeparsing_legacy_code_font_sizethe_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_;
          v36 = 0x22;
          v37 = v13._8_8_ as i64;
          /* kuna: unstructured goto to label_104a5b39c */ panic!("kuna: unstructured goto to label_104a5b39c");
        }
        v48 = v13[1] as u64;
        v54 = *((v48 * 4 + 0x1086b4c90) as *mut f32);
      }
      else {
        v54 = 1.0;
        v48 = 2;
      }
      if __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECse8sEpx4w0MC_14delta_settings(v32,_ui_font_sizeprose_font_sizecode_font_size_pxfont_familyui_font_familybuffer_font_familyligaturescursor_after_sendmodel_pickeropen_router_routingmodel_preferencesmcp_enabledmodel_access_organizationsthread_layoutdefault_compaction_methodcollapse_tool_activitychat_modefile_panedefault_diff_baserepository_settingsagent_thread_creationsubagent_delegation_levelsubagent_concurrencysubagent_defaultssubagentsdefault_thread_visibilitydiff_color_schemediff_signspull_request_thread_links_,0xc) != 1 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
        if v35 != core::ptr::null_mut__ {
          v21 = ((((v54 * 16.0) as i32) as u32) as u64) as *mut *const ();
          v35[8] = b's';
          v35[9] = b'i';
          v35[10] = b'z';
          v35[0xb] = b'e';
          *(v35 as *mut u64) = s_1086b3723._52_8_;
          v18 = 0xc;
          v122 = v35;
          v123 = 0xc;
          v14._0_16_ = dat_10774e700;
          v36 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v32[7],&mut v18);
          v17._0_8_ = v18;
          v17._8_8_ = v122;
          v146._0_8_ = v123;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v13,v32,v36,v17,v14);
          v17._8_8_ = v22 as *mut u8;
          v17._0_8_ = v13._8_8_ as u64;
          v146._8_8_ = v88;
          v146._0_8_ = v87 as u64;
          v142 = v90;
          v141 = v89;
          v144 = v92;
          v143 = v91;
          v145 = v93;
          if v13._8_8_ != 0xffffffffffffffff as *mut *const () {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v17);
          }
          v30 = 1;
          /* kuna: unstructured goto to label_104a5ad4c */ panic!("kuna: unstructured goto to label_104a5ad4c");
        }
        /* kuna: unstructured goto to label_104a5b9e4 */ panic!("kuna: unstructured goto to label_104a5b9e4");
      }
// label_104a5ad4c:
      if __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECse8sEpx4w0MC_14delta_settings(v32,_prose_font_sizecode_font_size_pxfont_familyui_font_familybuffer_font_familyligaturescursor_after_sendmodel_pickeropen_router_routingmodel_preferencesmcp_enabledmodel_access_organizationsthread_layoutdefault_compaction_methodcollapse_tool_activitychat_modefile_panedefault_diff_baserepository_settingsagent_thread_creationsubagent_delegation_levelsubagent_concurrencysubagent_defaultssubagentsdefault_thread_visibilitydiff_color_schemediff_signspull_request_thread_links_,0xf) != 1 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u8;
        if v35 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a5b9c0 */ panic!("kuna: unstructured goto to label_104a5b9c0");
        }
        *(v35 as *mut u64) = CONCAT17(s_1086b3723[0x47],s_1086b3723._64_7_);
        *(&mut v35[7] as *mut u64) = CONCAT71(s_1086b3723._72_7_,s_1086b3723[0x47]);
        v18 = 0xf;
        v122 = v35;
        v123 = 0xf;
        v14._0_16_ = dat_10774e700;
        v21 = ((((v54 * 15.0) as i32) as u32) as u64) as *mut *const ();
        v36 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v32[7],&mut v18);
        v17._0_8_ = v18;
        v17._8_8_ = v122;
        v146._0_8_ = v123;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v13,v32,v36,v17,v14);
        v17._8_8_ = v22 as *mut u8;
        v17._0_8_ = v13._8_8_ as u64;
        v146._8_8_ = v88;
        v146._0_8_ = v87 as u64;
        v142 = v90;
        v141 = v89;
        v144 = v92;
        v143 = v91;
        v145 = v93;
        if v13._8_8_ != 0xffffffffffffffff as *mut *const () {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v17);
        }
        v30 = 1;
      }
      __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeeECse8sEpx4w0MC_14delta_settings(&mut v18,v32,_code_font_sizeCodeFontSizeparsing_legacy_code_font_sizethe_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_,0xe);
      v37 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECse8sEpx4w0MC_14delta_settings(v32,_code_font_size_pxfont_familyui_font_familybuffer_font_familyligaturescursor_after_sendmodel_pickeropen_router_routingmodel_preferencesmcp_enabledmodel_access_organizationsthread_layoutdefault_compaction_methodcollapse_tool_activitychat_modefile_panedefault_diff_baserepository_settingsagent_thread_creationsubagent_delegation_levelsubagent_concurrencysubagent_defaultssubagentsdefault_thread_visibilitydiff_color_schemediff_signspull_request_thread_links_,0x11);
      v44 = v18;
      if v37 == 1 {
        if v18 != 0xffffffffffffffff {
          if v18 != 0x8000000000000002 {
// label_104a5b090:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v18);
          }
// label_104a5b098:
          v30 = 1;
        }
// label_104a5b09c:
        v32 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_portable_,8,v15) as *mut i64;
        if v32 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a5b0b8 */ panic!("kuna: unstructured goto to label_104a5b0b8");
        }
        /* kuna: unstructured goto to label_104a5b0e4 */ panic!("kuna: unstructured goto to label_104a5b0e4");
      }
      if v18 != 0x8000000000000002 {
        if v18 == 0xffffffffffffffff {
          v30 = 0;
          v130._0_16_ = ZEXT416(((v54 * 15.0) as i32) as u32) << 0x40;
          /* kuna: unstructured goto to label_104a5afcc */ panic!("kuna: unstructured goto to label_104a5afcc");
        }
        v43 = v18 ^ 0x8000000000000000;
        if 0 <= (v18 as i64) {
          v43 = 5;
        }
        if v43 == 3 {
          v13._8_8_ = v123 as *mut *const ();
          v13._0_8_ = v122 as *mut i64;
          v22 = v124;
          v87 = 0xffffffffffffffff as *mut *const ();
          __RINvXs3_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB6_16EnumDeserializerNtNtCslyhr8wrNgdB_10serde_core2de10EnumAccess12variant_seedINtNtCs8Mbv00yxnRz_4core6marker11PhantomDataNtNvXNvCse8sEpx4w0MC_14delta_settingsse_1__NtB2S_12CodeFontSizeNtB18_11Deserialize11deserialize7___FieldEEB2S_(v14,v13);
          v53._0_16_ = v14._0_16_;
          v136 = v14._0_8_;
          if v14._8_8_ == -2 {
            /* kuna: unstructured goto to label_104a5b884 */ panic!("kuna: unstructured goto to label_104a5b884");
          }
          v146._8_8_ = v66._0_8_ as *mut *const ();
          v146._0_8_ = v65 as u64;
          v141 = v66._8_8_;
          v143 = SUB168(v4._0_16_,8);
          v142 = SUB168(v4._0_16_,0);
          v145 = v68;
          v144 = v67;
          v17._8_8_ = v21 as *mut u8;
          v17._0_8_ = v14._8_8_;
          v136 = __RNvXs6_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB5_19VariantDeserializerNtNtCslyhr8wrNgdB_10serde_core2de13VariantAccess12unit_variant(v17);
          if v136 == 0 {
            v135 = SUB161(v53._0_16_,0);
            /* kuna: unstructured goto to label_104a5afac */ panic!("kuna: unstructured goto to label_104a5afac");
          }
          /* kuna: unstructured goto to label_104a5b87c */ panic!("kuna: unstructured goto to label_104a5b87c");
        }
        if v43 != 5 { // branch-flip
// label_104a5b95c:
          *(v49[2] as *mut u64) = v125;
          *(&mut v49[2][8] as *mut u64) = v126;
          *(v49[3] as *mut u64) = v127;
          *(&mut v49[3][8] as *mut u64) = v128;
          v92 = v129;
          v7._8_8_ = v124 as u64;
          v7._0_8_ = v123;
          v6._8_8_ = v122 as u64;
          v6._0_8_ = v18;
          *v49 = v6._0_16_;
          v49[1] = v7._0_16_;
          __RNvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB7_5Value10unexpected(v14,v13);
          v136 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error12invalid_type(v14,0x1098752e8,0x1098752f8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v18);
        }
        else {
          __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer16deserialize_enumNtNvXNvCse8sEpx4w0MC_14delta_settingsse_1__NtB2X_12CodeFontSizeNtB1P_11Deserialize11deserialize9___VisitorEB2X_(&mut v19,&mut v18,_CodeFontSizeparsing_legacy_code_font_sizethe_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_,0xc,0x109875298,5);
          if v19 & 1 == 0 {
// label_104a5afac:
            __RNvCse8sEpx4w0MC_14delta_settings17legacy_font_sizes(v13,v48,v135);
            v130._0_16_ = ZEXT416(v13._8_4_ as u32) << 0x40;
            v30 = 1;
            /* kuna: unstructured goto to label_104a5afcc */ panic!("kuna: unstructured goto to label_104a5afcc");
          }
        }
// label_104a5b884:
        v35 = _parsing_legacy_code_font_sizethe_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_;
        v36 = 0x1d;
        v37 = v136;
// label_104a5b39c:
        v36 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v37,v35,v36);
        *a0 = 0xffffffffffffffff;
        a0[1] = v36;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v15);
        return;
      }
      v30 = 0;
      v130._8_8_ = v123;
      v130._0_8_ = v122 as u64;
// label_104a5afcc:
      v20 = 0x8000000000000002;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut u8;
      if v35 != core::ptr::null_mut__ {
        v35[0x10] = b'x';
        *(v35 as *mut [u8; 16]) = s_1086b3723._79_16_;
        v17._8_8_ = v35;
        v17._0_8_ = 0x11;
        v146._0_8_ = 0x11;
        v36 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v32[7],v17);
        v14._0_16_ = v17._0_16_;
        v21 = v146._0_8_ as *mut *const ();
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v13,v32,v36,v14,&mut v20);
        v14._8_8_ = v22 as u64;
        v14._0_8_ = v13._8_8_ as u64;
        v21 = v87;
        v65 = v88;
        v66._8_8_ = v90;
        v66._0_8_ = v89;
        v4._8_8_ = v92;
        v4._0_8_ = v91;
        v67 = v93;
        if v13._8_8_ != 0xffffffffffffffff as *mut *const () {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v14);
        }
        if v30 {
          /* kuna: unstructured goto to label_104a5b098 */ panic!("kuna: unstructured goto to label_104a5b098");
        }
        v30 = 1;
        if (v44 != 0x8000000000000002 && (v44 != 0xffffffffffffffff)) {
          /* kuna: unstructured goto to label_104a5b090 */ panic!("kuna: unstructured goto to label_104a5b090");
        }
        /* kuna: unstructured goto to label_104a5b09c */ panic!("kuna: unstructured goto to label_104a5b09c");
      }
      /* kuna: unstructured goto to label_104a5b9f0 */ panic!("kuna: unstructured goto to label_104a5b9f0");
    }
    v30 = 0;
    v32 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_portable_,8,v15) as *mut i64;
    if v32 == core::ptr::null_mut__ {
// label_104a5b0e4:
      v48 = 0x8000000000000002;
      v32 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_nativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,6,v15) as *mut i64;
      if ((v32 != core::ptr::null_mut__ && (0 <= *v32)) && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECse8sEpx4w0MC_14delta_settings(v32,_mention_notificationsdismissed_notification_alerts_cardplay_sound_when_agent_doneprevent_system_sleepautomatic_update_restartsync_threads_across_devicesdefault_shellnode_pathproxycustom_providersmodel_providersrunnersAppIcondefaultdevtrunknightlymidnightvermillionwhite_,0x15) != 1)) {
        v40 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECse8sEpx4w0MC_14delta_settings(v32,_os_notificationsmention_notificationsdismissed_notification_alerts_cardplay_sound_when_agent_doneprevent_system_sleepautomatic_update_restartsync_threads_across_devicesdefault_shellnode_pathproxycustom_providersmodel_providersrunnersAppIcondefaultdevtrunknightlymidnightvermillionwhite_,0x10) as *mut u64;
        if v40 != core::ptr::null_mut__ { // branch-flip
          v44 = *v40 ^ 0x8000000000000000;
          if 0 <= (*v40 as i64) {
            v44 = 5;
          }
          if 3 <= (v44 as i64) { // branch-flip
            if v44 != 3 { // branch-flip
              if v44 != 4 { // branch-flip
                v88 = SUB168(dat_109879d10,8);
                v87 = SUB168(dat_109879d10,0);
                v90 = SUB168(dat_109879d20,8);
                v89 = SUB168(dat_109879d20,0);
                v13._0_16_ = ZEXT816(8) << 0x40;
                v22 = core::ptr::null_mut__;
                __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(v13,v40);
                v24 = v13._0_8_ as u64;
                v114 = SUB167(v13._0_16_,9);
                v113 = SUB161(v13._0_16_,8);
                v115 = v22;
                v116 = v87;
                v117 = v88;
                v118 = v89;
                v119 = v90;
                v120 = v40[7];
                v121 = v40[8];
              }
              else {
                __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v24 as u64 | 8,v40[2],v40[3]);
                v24 = 0x8000000000000004;
              }
            }
            else {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24 as u64 | 8,&mut v40[1]);
              v24 = 0x8000000000000003;
            }
          }
          else if v44 != 0 { // branch-flip
            if v44 != 1 { // branch-flip
              v115 = v40[2] as *mut *const ();
              v114 = (v40[1] >> 8) as [u8; 7];
              v113 = v40[1] as u8;
              v24 = 0x8000000000000002;
            }
            else {
              v113 = *(&mut v40[1] as *mut u8);
              v24 = 0x8000000000000001;
            }
          }
          else {
            v24 = 0x8000000000000000;
          }
          v13[8] = 1;
          v13._0_8_ = 0x8000000000000001 as *mut i64;
          v60 = v117;
          v61 = v118;
          v62 = v119;
          v63 = v120;
          v64 = v121;
          v5[8] = v113;
          v5._0_8_ = v24;
          v5._9_7_ = v114;
          v3._8_8_ = v116 as u64;
          v3._0_8_ = v115 as u64;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v13);
        }
        else {
          v13[8] = 1;
          v13._0_8_ = 0x8000000000000001 as *mut i64;
          v60 = v88;
          v61 = v89;
          v62 = v90;
          v63 = v91;
          v64 = v92;
          v3._8_8_ = v87 as u64;
          v3._0_8_ = v22 as u64;
          v5._8_8_ = v13._8_8_ as u64;
          v5._0_8_ = 0x8000000000000001;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
        if v49 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a5b9d8 */ panic!("kuna: unstructured goto to label_104a5b9d8");
        }
        v1[0xd] = s_1086b347d[0x1d];
        v1[0xe] = s_1086b347d[0x1e];
        v1[0xf] = s_1086b347d[0x1f];
        v1[0] = s_1086b347d[0x10];
        v1[1] = s_1086b347d[0x11];
        v1[2] = s_1086b347d[0x12];
        v1[3] = s_1086b347d[0x13];
        v1[4] = s_1086b347d[0x14];
        v1[5] = s_1086b347d[0x15];
        v1[6] = s_1086b347d[0x16];
        v1[7] = s_1086b347d[0x17];
        v1[8] = s_1086b347d[0x18];
        v1[9] = s_1086b347d[0x19];
        v1[10] = s_1086b347d[0x1a];
        v1[0xb] = s_1086b347d[0x1b];
        v1[0xc] = s_1086b347d[0x1c];
        *v49 = v1._0_16_;
        *(&mut (*v49)[0xd] as *mut u64) = CONCAT53(s_1086b347d._32_5_,s_1086b347d._29_3_);
        v17._8_8_ = v49 as *mut u8;
        v17._0_8_ = 0x15;
        v146._0_8_ = 0x15;
        v36 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v32[7],v17);
        v14._0_16_ = v17._0_16_;
        v21 = v146._0_8_ as *mut *const ();
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v13,v32,v36,v14,v5);
        v14._8_8_ = v22 as u64;
        v14._0_8_ = v13._8_8_ as u64;
        v21 = v87;
        v65 = v88;
        v66._8_8_ = v90;
        v66._0_8_ = v89;
        v4._8_8_ = v92;
        v4._0_8_ = v91;
        v67 = v93;
        if v13._8_8_ != 0xffffffffffffffff as *mut *const () {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v14);
        }
        v47 = 1;
      }
      else {
        v47 = 0;
      }
      v43 = v15[0];
      v20 = v15[0];
      v130._8_8_ = v55 as u64;
      v130._0_8_ = v15[1];
      v131 = v56;
      v132._0_16_ = v57._0_16_;
      v133._0_16_ = v58._0_16_;
      v134 = v59;
      v44 = v15[0] ^ 0x8000000000000000;
      if 0 <= (v15[0] as i64) {
        v44 = 5;
      }
      if v44 != 4 { // branch-flip
        if v44 != 5 {
          /* kuna: unstructured goto to label_104a5b8fc */ panic!("kuna: unstructured goto to label_104a5b8fc");
        }
        v141 = v57._0_8_;
        v142 = v57._8_8_;
        v143 = v58._0_8_;
        v144 = v58._8_8_;
        v145 = v59;
        v146._8_8_ = v56;
        v146._0_8_ = v55 as u64;
        v17._8_8_ = v15[1] as *mut u8;
        v17._0_8_ = v15[0];
        __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvCse8sEpx4w0MC_14delta_settingss1i_1__NtB2W_14StoredSettingsNtB1P_11Deserialize11deserialize9___VisitorEB2W_(v13,v17);
      }
      else {
        v17._8_8_ = v55 as *mut u8;
        v17._0_8_ = v15[1];
        v146._0_8_ = v56 as u64;
        __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvCse8sEpx4w0MC_14delta_settingss1i_1__NtBZ_14StoredSettingsNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorEBZ_(v13,v17);
      }
      loop {
        if v43 <= -1 {
          if v43 != v48 + 2 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v20);
          }
        }
        v53._0_16_ = v13._0_16_;
        if v13._0_8_ == 0xffffffffffffffff as *mut i64 {
          break;
        }
        memcpy(&mut v21,&mut v22,0x270);
        v14._0_16_ = v53._0_16_;
        if v27[0] != 1 {
          v13._8_8_ = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v13._0_8_ = v27 as *mut i64;
          v22 = 0x107dc86c0 as *mut *const ();
          v87 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v28,0x1093edcf9,v13);
          v36 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(v28);
// label_104a5b39c:
          *a0 = 0xffffffffffffffff;
          a0[1] = v36;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v14);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(&mut v26);
          return;
        }
        v37 = __RNvCse8sEpx4w0MC_14delta_settings25validate_custom_providers(v69,v70);
        if v37 != 0 {
          v17._8_8_ = 0x1b as *mut u8;
          v17._0_8_ = 0x1086b3ba9;
          v146._0_8_ = v37;
          v13._0_8_ = 0xffffffffffffffff as *mut i64;
          v36 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECse8sEpx4w0MC_14delta_settings(v17,v13);
          /* kuna: unstructured goto to label_104a5b39c */ panic!("kuna: unstructured goto to label_104a5b39c");
        }
        v49 = core::ptr::null_mut__;
        v31 = v83 != core::ptr::null_mut__;
        v37 = v85;
        if !v31 {
          v37 = 0;
        }
        v44 = v84;
        v45 = v83;
// label_104a5b27c:
        if v37 == 0 {
          memcpy(v23,v14,0x1e0);
          v106 = v80;
          v107 = v81;
          v108 = v82;
          v109 = v83;
          v110 = v84;
          v111 = v85;
          v112 = v86;
          v98 = v72;
          v99 = v73;
          v100 = v74;
          v101 = v75;
          v102 = v76;
          v103 = v77;
          v104 = v78;
          v105 = v79;
          v94 = v26;
          v95 = v69;
          v96 = v70;
          v97 = v71;
          memcpy(a0,v23,0x278);
          *(&mut a0[0x4f] as *mut u8) = 0xff;
          *(&mut a0[0x52] as *mut u8) = v30 | v47;
          *((a0 as i64 + 0x291) as *mut u8) = 0;
          return;
        }
        if !v31 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109876170);
          /* kuna: unstructured goto to label_104a5b95c */ panic!("kuna: unstructured goto to label_104a5b95c");
        }
        v50 = v45;
        if v49 == core::ptr::null_mut__ {
          while v44 != 0 {
            v44 -= 1;
            v50 = *(v50[0x22] as *mut *mut [u8; 16]);
          }
          v45 = core::ptr::null_mut__;
          v44 = 0;
          v46 = v50;
          if *(&mut v50[0x21][10] as *mut i16) == 0 {
            /* kuna: unstructured goto to label_104a5b2c0 */ panic!("kuna: unstructured goto to label_104a5b2c0");
          }
// label_104a5b2e0:
          if v45 != core::ptr::null_mut__ { // branch-flip
            v49 = &mut v46[0x22][v44 * 8 + 8] as *mut [u8; 16];
            loop {
              v8 = *v49;
              v49 = &mut (*(v8 as *mut *mut [u8; 16]))[0x22];
              v45 = &mut v45[-1][0xf] as *mut [u8; 16];
              if !(v45 != core::ptr::null_mut__) {
                break;
              }
            }
            v48 = 0;
            v49 = *(v8 as *mut *mut [u8; 16]);
          }
          else {
            v48 = v44 + 1;
            v49 = v46;
          }
          v37 -= 1;
          v25 = v46 as i64 + v44 * 0x18 + 8;
          v38 = __RNvCse8sEpx4w0MC_14delta_settings36validate_runner_environment_variable(*((v46 as i64 + v44 * 0x18 + 0x10) as *mut u64),*((v46 as i64 + v44 * 0x18 + 0x18) as *mut u64),*((v46 as i64 + v44 * 0x18 + 0x118) as *mut u64),*((v46 as i64 + v44 * 0x18 + 0x120) as *mut u64));
          v45 = core::ptr::null_mut__;
          v31 = 1;
          v44 = v48;
          if v38 != 0 {
            v13._0_8_ = &mut v25;
            v13._8_8_ = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_5Debug3fmtCse8sEpx4w0MC_14delta_settings;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v17,0x1093ee563,v13);
            v146._8_8_ = v38 as *mut *const ();
            v13._0_8_ = 0xffffffffffffffff as *mut i64;
            v36 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECse8sEpx4w0MC_14delta_settings(v17,v13);
            /* kuna: unstructured goto to label_104a5b39c */ panic!("kuna: unstructured goto to label_104a5b39c");
          }
          /* kuna: unstructured goto to label_104a5b27c */ panic!("kuna: unstructured goto to label_104a5b27c");
        }
        v50 = v49;
        v46 = v49;
        if v44 < *(&mut v49[0x21][10] as *mut u16) {
          /* kuna: unstructured goto to label_104a5b2e0 */ panic!("kuna: unstructured goto to label_104a5b2e0");
        }
// label_104a5b2c0:
        while  {
          v46 = *(*v50 as *mut *mut [u8; 16]);
          v46 != core::ptr::null_mut__
        } {
          v45 = &mut (*v45)[1] as *mut [u8; 16];
          v49 = &mut v50[0x21];
          v44 = *(&mut (*v49)[8] as *mut u16) as u64;
          v50 = v46;
          if *(&mut (*v49)[8] as *mut u16) < *(&mut v46[0x21][10] as *mut u16) {
            /* kuna: unstructured goto to label_104a5b2e0 */ panic!("kuna: unstructured goto to label_104a5b2e0");
          }
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098760f0);
// label_104a5b8fc:
        v13._8_8_ = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECse8sEpx4w0MC_14delta_settings(&mut v20,v29,0x109879ab0) as *mut *const ();
        v13._0_8_ = 0xffffffffffffffff as *mut i64;
        v43 = v20;
      }
      v35 = _parsing_versioned_settingsvalidating_custom_providersparsing_legacy_settingsserializing_settingsIBM_Plex_Sanssettings_persistence_is_unavailable_;
      v42 = 0x1a;
      v36 = v13._8_8_ as u64;
// label_104a5b39c:
      v36 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v36,v35,v42);
      *a0 = 0xffffffffffffffff;
      a0[1] = v36;
      return;
    }
// label_104a5b0b8:
    if (*v32 < 0 || (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECse8sEpx4w0MC_14delta_settings(v32,_subagent_delegation_levelsubagent_concurrencysubagent_defaultssubagentsdefault_thread_visibilitydiff_color_schemediff_signspull_request_thread_links_,0x19) == 1)) {
      /* kuna: unstructured goto to label_104a5b0e4 */ panic!("kuna: unstructured goto to label_104a5b0e4");
    }
    v40 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECse8sEpx4w0MC_14delta_settings(v32,_subagent_delegationsubagents_enabledparsing_legacy_interface_font_sizecode_font_sizeCodeFontSizeparsing_legacy_code_font_sizethe_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_,0x13) as *mut u64;
    v39 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECse8sEpx4w0MC_14delta_settings(v32,_subagents_enabledparsing_legacy_interface_font_sizecode_font_sizeCodeFontSizeparsing_legacy_code_font_sizethe_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_,0x11) as *mut i64;
    if v40 != core::ptr::null_mut__ {
      v48 = *v40 ^ 0x8000000000000000;
      if 0 <= (*v40 as i64) {
        v48 = 5;
      }
      if v48 != 1 { // branch-flip
        if v48 == 3 {
          v39 = v40[2] as *mut i64;
          if v40[3] != 10 { // branch-flip
            if (v40[3] == 8 && (*v39 == 0x64656c6261736964)) {
              /* kuna: unstructured goto to label_104a5b5d0 */ panic!("kuna: unstructured goto to label_104a5b5d0");
            }
          }
          else if *v39 == 0x65757165725f6e6f && *(&mut v39[1] as *mut i16) == 0x7473 {
            v31 = 0;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut u8;
            /* kuna: unstructured goto to label_104a5b86c */ panic!("kuna: unstructured goto to label_104a5b86c");
          }
        }
      }
      else if *(&mut v40[1] as *mut u8) & 1 == 0 {
        /* kuna: unstructured goto to label_104a5b5d0 */ panic!("kuna: unstructured goto to label_104a5b5d0");
      }
      /* kuna: unstructured goto to label_104a5b0e4 */ panic!("kuna: unstructured goto to label_104a5b0e4");
    }
    if (v39 == core::ptr::null_mut__ || ((*v39 != -0x7fffffffffffffff || (*(&mut v39[1] as *mut u8) & 1 != 0)))) {
      /* kuna: unstructured goto to label_104a5b0e4 */ panic!("kuna: unstructured goto to label_104a5b0e4");
    }
// label_104a5b5d0:
    v31 = 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut u8;
// label_104a5b86c:
    if v35 == core::ptr::null_mut__ {
      v136 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19);
// label_104a5b87c:
      /* kuna: unstructured goto to label_104a5b884 */ panic!("kuna: unstructured goto to label_104a5b884");
    }
    *(v35 as *mut u64) = s_1086b3723._385_8_;
    *(&mut v35[8] as *mut u64) = CONCAT71(s_1086b3723._394_7_,s_1086b3723[0x189]);
    v2[7] = s_1086b3723._401_9_ as u8;
    v2[8] = SUB91(s_1086b3723._401_9_,1);
    v2[9] = SUB91(s_1086b3723._401_9_,2);
    v2[10] = SUB91(s_1086b3723._401_9_,3);
    v2[0xb] = SUB91(s_1086b3723._401_9_,4);
    v2[0xc] = SUB91(s_1086b3723._401_9_,5);
    v2[0xd] = SUB91(s_1086b3723._401_9_,6);
    v2[0xe] = SUB91(s_1086b3723._401_9_,7);
    v2[0xf] = SUB91(s_1086b3723._401_9_,8);
    v2[0] = s_1086b3723._394_7_ as u8;
    v2[1] = SUB71(s_1086b3723._394_7_,1);
    v2[2] = SUB71(s_1086b3723._394_7_,2);
    v2[3] = SUB71(s_1086b3723._394_7_,3);
    v2[4] = SUB71(s_1086b3723._394_7_,4);
    v2[5] = SUB71(s_1086b3723._394_7_,5);
    v2[6] = SUB71(s_1086b3723._394_7_,6);
    *(&mut v35[9] as *mut [u8; 16]) = v2._0_16_;
    v20 = 0x19;
    v130._8_8_ = 0x19;
    v130._0_8_ = v35 as u64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    if !v31 {
      v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut *const ();
      if v41 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(&mut v41[8] as *mut u16) = 0x7473;
      *(v41 as *mut u64) = s_1086b393e._78_8_;
      v65 = 0xa as *mut *const ();
// label_104a5b668:
      v14._8_8_ = v65 as u64;
      v14._0_8_ = 0x8000000000000003;
      v21 = v41;
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v13,v32,&mut v20,v14);
      v17._8_8_ = v22 as *mut u8;
      v17._0_8_ = v13._8_8_ as u64;
      v146._8_8_ = v88;
      v146._0_8_ = v87 as u64;
      v142 = v90;
      v141 = v89;
      v144 = v92;
      v143 = v91;
      v145 = v93;
      if v13._8_8_ != 0xffffffffffffffff as *mut *const () {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v17);
      }
      /* kuna: unstructured goto to label_104a5b0e4 */ panic!("kuna: unstructured goto to label_104a5b0e4");
    }
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut *const ();
    if v41 != core::ptr::null_mut__ {
      *(v41 as *mut u64) = 0x64656c6261736964;
      v65 = 0x8 as *mut *const ();
      /* kuna: unstructured goto to label_104a5b668 */ panic!("kuna: unstructured goto to label_104a5b668");
    }
  }
  else {
    v44 = v15[0];
    v14._8_8_ = v15[1];
    v14._0_8_ = v15[0];
    v21 = v55;
    v65 = v56;
    v66._0_16_ = v57._0_16_;
    v4._0_16_ = v58._0_16_;
    v67 = v59;
    v48 = v15[0] ^ 0x8000000000000000;
    if 0 <= (v15[0] as i64) {
      v48 = 5;
    }
    if v48 != 4 { // branch-flip
      if v48 != 5 { // branch-flip
        v17._8_8_ = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECse8sEpx4w0MC_14delta_settings(v14,v29,0x109879ad0) as *mut u8;
        v17._0_8_ = 0xfffffffffffffffe;
        v44 = v14._0_8_;
      }
      else {
        v88 = v57._0_8_ as *mut *const ();
        v89 = v57._8_8_;
        v90 = v58._0_8_;
        v91 = v58._8_8_;
        v92 = v59;
        v13._8_8_ = v15[1] as *mut *const ();
        v13._0_8_ = v15[0] as *mut i64;
        v87 = v56;
        v22 = v55;
        __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvCse8sEpx4w0MC_14delta_settingss1k_1__NtB2W_14LegacySettingsNtB1P_11Deserialize11deserialize9___VisitorEB2W_(v17,v13);
      }
    }
    else {
      v13._8_8_ = v55;
      v13._0_8_ = v15[1] as *mut i64;
      v22 = v56;
      __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvCse8sEpx4w0MC_14delta_settingss1k_1__NtBZ_14LegacySettingsNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorEBZ_(v17,v13);
    }
    if (v44 as i64) < 0 {
      if v44 != 0x8000000000000004 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v14);
      }
    }
    v36 = v17._0_8_;
    v42 = v17._8_8_ as u64;
    if v17._0_8_ == -2 {
      v35 = _parsing_legacy_settingsserializing_settingsIBM_Plex_Sanssettings_persistence_is_unavailable_;
      v42 = 0x17;
      v36 = v17._8_8_ as u64;
      /* kuna: unstructured goto to label_104a5b39c */ panic!("kuna: unstructured goto to label_104a5b39c");
    }
    v9 = v146._0_8_;
    v10 = v146[8];
    v47 = v137;
    v11 = v138;
    v12 = v139;
    v54 = *((v140 as u64 * 4 + 0x1086b4c90) as *mut f32);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut u64;
    if v33 != core::ptr::null_mut__ { // branch-flip
      *v33 = CONCAT17(s_1086b43d6[0x620],s_1086b43d6._1561_7_);
      *((v33 as i64 + 7) as *mut u64) = CONCAT71(s_1086b43d6._1569_7_,s_1086b43d6[0x620]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
      if v34 != core::ptr::null_mut__ {
        v51 = (dat_1086b32a0 as f32 * v54) as i32;
        v52 = (((dat_1086b32a0 as u64) >> 0x20) as f32 * v54) as i32;
        *v34 = CONCAT26(s_1086b4be3._67_2_,s_1086b4be3._61_6_);
        *((v34 as i64 + 6) as *mut u64) = CONCAT62(s_1086b4be3._69_6_,s_1086b4be3._67_2_);
        a0[8] = 0;
        a0[9] = 0;
        a0[0xb] = 0;
        a0[0xc] = 0;
        *a0 = 0xf;
        a0[1] = v33 as u64;
        a0[2] = dat_1085f5420;
        a0[3] = dat_1085f5428;
        a0[4] = v34 as u64;
        a0[5] = dat_106fe70a0;
        a0[6] = dat_106fe70a8;
        a0[7] = 8;
        a0[10] = 8;
        a0[0xd] = 8;
        a0[0xe] = 0;
        a0[0xf] = 0;
        a0[0x10] = 8;
        a0[0x11] = 0;
        *(&mut a0[0x12] as *mut u8) = 0;
        a0[0x13] = 0;
        a0[0x14] = 8;
        a0[0x15] = 0;
        a0[0x16] = 0;
        a0[0x18] = dat_106fe71c0;
        a0[0x19] = dat_106fe71c8;
        a0[0x1c] = 0xffffffffffffffff;
        a0[0x1f] = 0xffffffffffffffff;
        a0[0x22] = 0xffffffffffffffff;
        a0[0x28] = 0xffffffffffffffff;
        *(&mut a0[0x2b] as *mut u8) = 1;
        a0[0x2c] = 0;
        a0[0x31] = 0;
        a0[0x2e] = 0;
        a0[0x2f] = 0;
        a0[0x32] = dat_1086b32a8;
        a0[0x33] = 0;
        a0[0x35] = 0;
        *(&mut a0[0x36] as *mut u32) = 0;
        *(&mut a0[0x37] as *mut u16) = 0;
        *((a0 as i64 + 0x1ba) as *mut u8) = 0;
        *((a0 as i64 + 0x1bc) as *mut u64) = CONCAT44(f32::from_bits(v52 as u32) as i32,f32::from_bits(v51 as u32) as i32);
        *((a0 as i64 + 0x1c4) as *mut i32) = f32::from_bits(v52 as u32) as i32;
        v53._0_4_ = CONCAT13(v10,0x10001) & 0x1ffffff;
        v53[4] = 0;
        v53[5] = 1;
        v53._6_3_ = 0;
        v53[9] = 1;
        v53._10_3_ = 0;
        v53[0xd] = 1;
        v53[0xe] = v12;
        v53[0xf] = 0;
        *(&mut a0[0x39] as *mut [u8; 16]) = v53._0_16_;
        *(&mut a0[0x3b] as *mut u16) = 1;
        a0[0x3c] = 0;
        a0[0x3d] = 8;
        a0[0x3e] = dat_106fe71c0;
        a0[0x3f] = dat_106fe71c8;
        a0[0x42] = 0xffffffffffffffff;
        a0[0x45] = v36;
        a0[0x46] = v42;
        a0[0x47] = v9;
        a0[0x48] = 0;
        a0[0x4d] = 0;
        a0[0x4a] = 0;
        a0[0x4b] = 0;
        *(&mut a0[0x4e] as *mut u8) = v47 & 1;
        *((a0 as i64 + 0x271) as *mut u8) = v47 & 1;
        *((a0 as i64 + 0x272) as *mut u16) = 0;
        *((a0 as i64 + 0x274) as *mut u8) = v11 & 1;
        *((a0 as i64 + 0x275) as *mut u16) = 1;
        *(&mut a0[0x4f] as *mut u8) = 0xff;
        *(&mut a0[0x52] as *mut u16) = 0x101;
        return;
      }
    }
    else {
// label_104a5b9c0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
// label_104a5b9d8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
// label_104a5b9e4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
// label_104a5b9f0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
}