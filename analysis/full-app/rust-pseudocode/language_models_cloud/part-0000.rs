// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101e50cf4; symbol: __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE14refresh_modelsB19_
// Demangled: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::refresh_models
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE14refresh_modelsB19_(mut a0: u64, mut a1: *mut (), mut a2: *mut i64)
{
  let mut v1: u64; // x23
  let mut v2: [u8; 16]; // q1 | stack - 0xc8
  let mut v3: i64; // tmp_ldxn | x25 | x8
  let mut v4: i64; // tmp_ldxn | x20 | x8
  let mut v5: *mut u64; // x0 | x22
  let mut v6: *mut i64; // x0
  let mut v7: u64; // x24
  let mut v8: [u8; 16]; // q0
  let mut v9: i64; // d8
  let mut v10: [u8; 16]; // q2 | stack - 0xb8
  let mut v11: [u8; 16]; // q4 | stack - 0xa8
  let mut v12: [u8; 16]; // q3 | stack - 0x98
  let mut v13: u64; // d1 | stack - 0x88
  let mut v14: u64; // q1 | stack - 0x80
  let mut v15: u64; // d2 | stack - 0x78
  let mut v16: u64; // q2 | stack - 0x70
  let mut v17: u64; // stack - 0x68 | x8
  
  v3 = **((a1 as i64 + 0x38) as *mut *mut i64);
  **((a1 as i64 + 0x38) as *mut *mut i64) = v3 + 1;
  if 0 <= v3 {
    v1 = *((a1 as i64 + 0x38) as *mut u64);
    v3 = **((a1 as i64 + 0x30) as *mut *mut i64);
    **((a1 as i64 + 0x30) as *mut *mut i64) = v3 + 1;
    if 0 <= v3 {
      v7 = *((a1 as i64 + 0x30) as *mut u64);
      v9 = a2[1];
      v3 = a2[2];
      if (v3 == -1 || (v4 = *((v3 + 8) as *mut i64), *((v3 + 8) as *mut i64) = v4 + 1, 0 <= v4)) {
        v4 = *a2;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v2,v4,s_1095f9390);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x390,8) as *mut u64;
        if v5 != core::ptr::null_mut__ { // branch-flip
          v5[2] = v9;
          v8 = *(&mut a2[3] as *mut [u8; 16]);
          *(&mut v5[0xc] as *mut [u8; 16]) = v12._0_16_;
          v5[0xe] = v13;
          v5[0xf] = v14;
          v5[0x10] = v15;
          v5[0x11] = v16;
          *(&mut v5[4] as *mut [u8; 16]) = v8;
          *(&mut v5[6] as *mut [u8; 16]) = v2._0_16_;
          *v5 = v7;
          v5[1] = v1;
          v5[3] = v3;
          v5[0x12] = v17;
          *(&mut v5[8] as *mut [u8; 16]) = v10._0_16_;
          *(&mut v5[10] as *mut [u8; 16]) = v11._0_16_;
          *(&mut v5[0x71] as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
          if v6 != core::ptr::null_mut__ {
            *v6 = v5 as i64;
            v6[1] = 0x1095f8500;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECsf6Ugp14WWaS_9delta_app(a0,v4 + 0x298,v6,0x1095f8520,s_1095f9390);
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x390);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x101e50e50) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101e50e50; symbol: __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE17stream_completionB19_
// Demangled: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::stream_completion
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE17stream_completionB19_(mut a0: *mut (), mut a1: i64, mut a2: *mut [u8; 16], mut a3: *mut (), mut a4: u64, mut a5: u64, mut a6: u64) -> [u8; 16]
{
  let mut v1: *mut i64; // q0 | ram 0x1095f93b0 | ram 0x1095f93e0 | stack - 0x8e8 | stack - 0x968 | stack - 0xc0 | x21 | x9
  let mut v2: u8; // w23
  let mut v3: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0x7d8
  let mut v4: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0x7d8
  let mut v5: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0x7d8
  let mut v6: [u8; 16]; // q0 | stack - 0x7d0 | stack - 0x7d8 | stack - 0x970
  let mut v7: [u8; 16]; // q0 | stack - 0x90 | stack - 0xb0
  let mut v8: *mut i64; // ram 0x1095f8cb8 | ram 0x1095f93d0 | stack - 0x8e8 | x19 | x21 | x23 | x8
  let mut v9: *mut *const (); // pc
  let mut v10: i64; // d0 | stack - 0x958 | x8
  let mut v11: [u8; 16]; // q0 | stack - 0x8e0
  let mut v12: *mut i64; // d0 | q0 | stack - 0x808 | stack - 0x878 | x1 | x8
  let mut v13: *mut i64; // q0 | stack - 0x808 | stack - 0x878 | x8
  let mut v14: *mut i64; // d0 | q1 | stack - 0x7f0 | stack - 0x848 | x1 | x8
  let mut v15: *mut i64; // q1 | stack - 0x7f0 | stack - 0x848 | x8
  let mut v16: i64; // d0 | stack - 0x388 | stack - 0x530 | stack - 0x790 | x8
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x380 | stack - 0x388 | stack - 0x528 | stack - 0x530 | stack - 0x788 | stack - 0x790 | stack - 0x8e0 | x20 | x8
  let mut v18: *mut i64; // stack - 0x98 | x21 | x8
  let mut v19: *mut *mut i64; // stack - 0x80 | x20 | x9
  let mut v20: [u8; 352]; // stack - 0x690
  let mut v21: [u8; 288]; // stack - 0x1e0
  let mut v22: *mut i64; // stack - 0xb8 | x20
  let mut v23: *mut i64; // stack - 0xc0 | x21 | x8
  let mut v24: *mut i64; // d0 | ram 0x1095f8ca8 | ram 0x1095f93a8 | ram 0x1095f93c0 | ram 0x1095f93d8 | stack - 0x7b0 | stack - 0x970 | w8
  let mut v25: i64; // stack - 0x7d8 | x0 | x21 | x8
  let mut v26: u64; // stack - 0x7d0 | x0
  let mut v27: *mut i64; // stack - 0x8e8 | x0 | x21 | x23 | x8 | x9
  let mut v28: *mut i64; // stack - 0x950 | stack - 0x960 | x23 | x8 | x9
  let mut v29: u8; // stack - 0x61
  let mut v30: *mut i64; // d0 | ram 0x1095f8ca8 | ram 0x1095f93c0 | stack - 0x970 | stack - 0x98 | tmp_ldxn | x21 | x8
  let mut v31: *mut i64; // d0 | ram 0x1095f93a8 | ram 0x1095f93d8 | stack - 0x970 | x0 | x19
  let mut v32: [u8; 16]; // x1:x0 | x20
  let mut v33: i64; // stack - 0x7d8 | tmp_ldxn | x0 | x2 | x21 | x23 | x8
  let mut v34: u8; // w8
  let mut v35: u32; // w2 | w8
  let mut v36: i64; // q0 | stack - 0x978 | x20
  let mut v37: *mut *mut i64; // stack - 0x80 | x20
  let mut v38: i64; // d0 | stack - 0x7b8 | stack - 0x980 | tmp_ldxn | x23 | x8
  let mut v39: *mut i64; // ram 0x1095f93b8 | ram 0x1095f93e8 | stack - 0xb8 | x20 | x23 | x24
  let mut v40: *mut i64; // q0 | ram 0x1095f8cb0 | ram 0x1095f93c8 | stack - 0x968 | x24
  let mut v41: i64; // x25
  let mut v42: *mut i64; // stack - 0x8e8 | x23 | x26 | x8
  let mut v43: i64; // x27
  let mut v44: u64; // stack - 0x990 | x1 | x20
  let mut v45: i64; // d0 | stack - 0x970
  let mut v46: i64; // q0 | stack - 0x968
  let mut v47: *mut i64; // q0 | stack - 0x950 | x23
  let mut v48: i64; // d1 | stack - 0x948
  let mut v49: i64; // q1 | stack - 0x940
  let mut v50: [u8; 16]; // q1 | stack - 0x938
  let mut v51: [u8; 16]; // q0 | stack - 0x928
  let mut v52: i64; // d0 | stack - 0x918
  let mut v53: i64; // q0 | stack - 0x910
  let mut v54: i64; // d1 | stack - 0x908
  let mut v55: i64; // q1 | stack - 0x900
  let mut v56: i64; // d0 | stack - 0x8f8
  let mut v57: i64; // q0 | stack - 0x8f0
  let mut v58: [u8; 16]; // q1 | stack - 0x8d0 | x1:x0 | x8
  let mut v59: u64; // d0 | stack - 0x8c0
  let mut v60: u64; // q0 | stack - 0x8b8
  let mut v61: u64; // d1 | stack - 0x8b0
  let mut v62: u64; // q1 | stack - 0x8a8
  let mut v63: u64; // d0 | stack - 0x8a0
  let mut v64: u64; // q0 | stack - 0x898
  let mut v65: u64; // d1 | stack - 0x890
  let mut v66: u64; // q1 | stack - 0x888
  let mut v67: u64; // d0 | stack - 0x880
  let mut v68: u64; // d1 | stack - 0x870
  let mut v69: u64; // q1 | stack - 0x868
  let mut v70: u64; // d0 | stack - 0x860
  let mut v71: u64; // q0 | stack - 0x858
  let mut v72: u64; // d1 | stack - 0x850
  let mut v73: u64; // d0 | stack - 0x840
  let mut v74: u64; // q0 | stack - 0x838
  let mut v75: u64; // d1 | stack - 0x830
  let mut v76: u64; // q1 | stack - 0x828
  let mut v77: u64; // d0 | stack - 0x820
  let mut v78: u64; // q0 | stack - 0x818
  let mut v79: u64; // stack - 0x810 | x8 | x9
  let mut v80: *mut i64; // q0 | stack - 0x800
  let mut v81: *mut i64; // stack - 0x7f8 | x8
  let mut v82: *mut i64; // q0 | stack - 0x7e8
  let mut v83: *mut i64; // stack - 0x7e0 | x8 | x9
  let mut v84: i64; // d0 | d1 | stack - 0x7c8 | stack - 0x970
  let mut v85: i64; // q0 | q1 | stack - 0x7c0 | stack - 0x968
  let mut v86: i64; // stack - 0x7b8 | x23 | x8
  let mut v87: *mut i64; // q0 | ram 0x1095f8cb0 | ram 0x1095f93b0 | ram 0x1095f93c8 | ram 0x1095f93e0 | stack - 0x7a8 | stack - 0x968 | x8
  let mut v88: *mut i64; // ram 0x1095f8cb8 | ram 0x1095f93b8 | ram 0x1095f93d0 | ram 0x1095f93e8 | stack - 0x7a0 | x19 | x21 | x23
  let mut v89: i64; // d0 | stack - 0x388 | stack - 0x530 | stack - 0x790 | x8
  let mut v90: i64; // q0 | stack - 0x380 | stack - 0x528 | stack - 0x788 | x20
  let mut v91: u64; // d1 | stack - 0x378 | stack - 0x520 | stack - 0x780
  let mut v92: u64; // q1 | stack - 0x370 | stack - 0x518 | stack - 0x778
  let mut v93: u64; // d0 | stack - 0x368 | stack - 0x770
  let mut v94: u64; // q0 | stack - 0x360 | stack - 0x768
  let mut v95: u64; // d1 | stack - 0x358 | stack - 0x760
  let mut v96: u64; // q1 | stack - 0x350 | stack - 0x758
  let mut v97: u64; // d0 | stack - 0x348 | stack - 0x750
  let mut v98: u64; // q0 | stack - 0x340 | stack - 0x748
  let mut v99: u64; // d1 | stack - 0x338 | stack - 0x740
  let mut v100: u64; // q1 | stack - 0x330 | stack - 0x738
  let mut v101: u64; // d0 | stack - 0x328 | stack - 0x730
  let mut v102: *mut i64; // q0 | stack - 0x320 | stack - 0x728
  let mut v103: u64; // d1 | stack - 0x318 | stack - 0x720
  let mut v104: u64; // q1 | stack - 0x310 | stack - 0x718
  let mut v105: u64; // d0 | stack - 0x308 | stack - 0x710
  let mut v106: u64; // q0 | stack - 0x300 | stack - 0x708
  let mut v107: u64; // d1 | stack - 0x2f8 | stack - 0x700
  let mut v108: *mut i64; // q1 | stack - 0x2f0 | stack - 0x6f8
  let mut v109: u64; // d0 | stack - 0x2e8 | stack - 0x6f0
  let mut v110: u64; // q0 | stack - 0x2e0 | stack - 0x6e8
  let mut v111: u64; // d1 | stack - 0x2d8 | stack - 0x6e0
  let mut v112: u64; // q1 | stack - 0x2d0 | stack - 0x6d8
  let mut v113: u64; // d0 | stack - 0x2c8 | stack - 0x6d0
  let mut v114: u64; // q0 | stack - 0x2c0 | stack - 0x6c8
  let mut v115: u64; // d1 | stack - 0x2b8 | stack - 0x6c0
  let mut v116: u64; // q1 | stack - 0x2b0 | stack - 0x6b8
  let mut v117: u64; // d0 | stack - 0x2a8 | stack - 0x6b0
  let mut v118: u64; // q0 | stack - 0x2a0 | stack - 0x6a8
  let mut v119: u64; // stack - 0x298 | stack - 0x6a0 | x8
  let mut v120: [u8; 16]; // d1 | q1 | stack - 0x370 | stack - 0x378 | stack - 0x518 | stack - 0x520 | stack - 0x778 | stack - 0x780 | stack - 0x8d0 | x1:x0
  let mut v121: u64; // d0 | stack - 0x368 | stack - 0x510 | stack - 0x770 | stack - 0x8c0
  let mut v122: u64; // q0 | stack - 0x360 | stack - 0x508 | stack - 0x768 | stack - 0x8b8
  let mut v123: u64; // d1 | stack - 0x358 | stack - 0x500 | stack - 0x760 | stack - 0x8b0
  let mut v124: u64; // q1 | stack - 0x350 | stack - 0x4f8 | stack - 0x758 | stack - 0x8a8
  let mut v125: u64; // d0 | stack - 0x348 | stack - 0x4f0 | stack - 0x750 | stack - 0x8a0
  let mut v126: u64; // q0 | stack - 0x340 | stack - 0x4e8 | stack - 0x748 | stack - 0x898
  let mut v127: u64; // d1 | stack - 0x338 | stack - 0x4e0 | stack - 0x740 | stack - 0x890
  let mut v128: u64; // q1 | stack - 0x330 | stack - 0x4d8 | stack - 0x738 | stack - 0x888
  let mut v129: u64; // d0 | stack - 0x328 | stack - 0x4d0 | stack - 0x730 | stack - 0x880
  let mut v130: *mut i64; // q0 | stack - 0x320 | stack - 0x4c8 | stack - 0x728 | stack - 0x808 | stack - 0x878 | x8
  let mut v131: u64; // d1 | stack - 0x318 | stack - 0x4c0 | stack - 0x720 | stack - 0x870
  let mut v132: u64; // q1 | stack - 0x310 | stack - 0x4b8 | stack - 0x718 | stack - 0x868
  let mut v133: u64; // d0 | stack - 0x308 | stack - 0x4b0 | stack - 0x710 | stack - 0x860
  let mut v134: u64; // q0 | stack - 0x300 | stack - 0x4a8 | stack - 0x708 | stack - 0x858
  let mut v135: u64; // d1 | stack - 0x2f8 | stack - 0x4a0 | stack - 0x700 | stack - 0x850
  let mut v136: *mut i64; // q1 | stack - 0x2f0 | stack - 0x498 | stack - 0x6f8 | stack - 0x7f0 | stack - 0x848 | x8
  let mut v137: u64; // d0 | stack - 0x2e8 | stack - 0x490 | stack - 0x6f0 | stack - 0x840
  let mut v138: u64; // q0 | stack - 0x2e0 | stack - 0x488 | stack - 0x6e8 | stack - 0x838
  let mut v139: u64; // d1 | stack - 0x2d8 | stack - 0x480 | stack - 0x6e0 | stack - 0x830
  let mut v140: u64; // q1 | stack - 0x2d0 | stack - 0x478 | stack - 0x6d8 | stack - 0x828
  let mut v141: u64; // d0 | stack - 0x2c8 | stack - 0x470 | stack - 0x6d0 | stack - 0x820
  let mut v142: u64; // q0 | stack - 0x2c0 | stack - 0x468 | stack - 0x6c8 | stack - 0x818
  let mut v143: u64; // d1 | stack - 0x2b8 | stack - 0x460 | stack - 0x6c0 | stack - 0x810 | x8 | x9
  let mut v144: u64; // q1 | stack - 0x2b0 | stack - 0x458 | stack - 0x6b8
  let mut v145: u64; // d0 | stack - 0x2a8 | stack - 0x450 | stack - 0x6b0
  let mut v146: u64; // q0 | stack - 0x2a0 | stack - 0x448 | stack - 0x6a8
  let mut v147: u64; // stack - 0x298 | stack - 0x440 | stack - 0x6a0 | x8
  let mut v148: *mut i64; // d0 | stack - 0x438 | stack - 0x808
  let mut v149: *mut i64; // q0 | stack - 0x430 | stack - 0x800
  let mut v150: *mut i64; // stack - 0x428 | stack - 0x7f8 | x8
  let mut v151: *mut i64; // d0 | stack - 0x420 | stack - 0x7f0 | stack - 0x808
  let mut v152: *mut i64; // q0 | stack - 0x418 | stack - 0x7e8 | stack - 0x800
  let mut v153: *mut i64; // d0 | stack - 0x410 | stack - 0x7e0 | stack - 0x7f8 | stack - 0x808 | x8
  let mut v154: *mut i64; // d0 | q0 | ram 0x1095f8ca8 | stack - 0x408 | stack - 0x7f0 | stack - 0x800 | stack - 0x970
  let mut v155: *mut i64; // q0 | ram 0x1095f8cb0 | stack - 0x400 | stack - 0x7e8 | stack - 0x7f8 | stack - 0x968 | x8
  let mut v156: *mut i64; // d0 | ram 0x1095f8cb8 | stack - 0x3f8 | stack - 0x7e0 | stack - 0x7f0 | x21 | x9
  let mut v157: *mut i64; // d0 | q0 | ram 0x1095f93c0 | stack - 0x3f0 | stack - 0x7e8 | stack - 0x970
  let mut v158: *mut i64; // q0 | ram 0x1095f93c8 | stack - 0x3e8 | stack - 0x7e0 | stack - 0x968 | x9
  let mut v159: *mut i64; // d0 | ram 0x1095f93d0 | ram 0x1095f93d8 | stack - 0x3e0 | stack - 0x970 | x19
  let mut v160: *mut i64; // q0 | ram 0x1095f93e0 | stack - 0x3d8 | stack - 0x968
  let mut v161: *mut i64; // d0 | ram 0x1095f93e8 | stack - 0x3d0 | stack - 0x808 | x23
  let mut v162: *mut i64; // q0 | stack - 0x3c8 | stack - 0x800
  let mut v163: *mut i64; // stack - 0x3c0 | stack - 0x7f8 | x8
  let mut v164: *mut i64; // d0 | stack - 0x3b8 | stack - 0x7f0
  let mut v165: *mut i64; // q0 | stack - 0x3b0 | stack - 0x7e8
  let mut v166: *mut i64; // stack - 0x3a8 | stack - 0x7e0 | x9
  let mut v167: *mut i64; // d0 | ram 0x1095f93a8 | stack - 0x3a0 | stack - 0x970
  let mut v168: *mut i64; // q0 | ram 0x1095f93b0 | stack - 0x398 | stack - 0x968
  let mut v169: *mut i64; // ram 0x1095f93b8 | stack - 0x390 | x23
  let mut v170: i64; // q0 | stack - 0x380 | stack - 0x528 | stack - 0x788 | x20 | x21
  let mut v171: u64; // d1 | stack - 0x378 | stack - 0x520 | stack - 0x780
  let mut v172: u64; // q1 | stack - 0x370 | stack - 0x518 | stack - 0x778
  let mut v173: u64; // d0 | stack - 0x368 | stack - 0x770
  let mut v174: u64; // q0 | stack - 0x360 | stack - 0x768
  let mut v175: u64; // d1 | stack - 0x358 | stack - 0x760
  let mut v176: u64; // q1 | stack - 0x350 | stack - 0x758
  let mut v177: u64; // d0 | stack - 0x348 | stack - 0x750
  let mut v178: u64; // q0 | stack - 0x340 | stack - 0x748
  let mut v179: u64; // d1 | stack - 0x338 | stack - 0x740
  let mut v180: u64; // q1 | stack - 0x330 | stack - 0x738
  let mut v181: u64; // d0 | stack - 0x328 | stack - 0x730
  let mut v182: *mut i64; // q0 | stack - 0x320 | stack - 0x728
  let mut v183: u64; // d1 | stack - 0x318 | stack - 0x720
  let mut v184: u64; // q1 | stack - 0x310 | stack - 0x718
  let mut v185: u64; // d0 | stack - 0x308 | stack - 0x710
  let mut v186: u64; // q0 | stack - 0x300 | stack - 0x708
  let mut v187: u64; // d1 | stack - 0x2f8 | stack - 0x700
  let mut v188: *mut i64; // q1 | stack - 0x2f0 | stack - 0x6f8
  let mut v189: u64; // d0 | stack - 0x2e8 | stack - 0x6f0
  let mut v190: u64; // q0 | stack - 0x2e0 | stack - 0x6e8
  let mut v191: u64; // d1 | stack - 0x2d8 | stack - 0x6e0
  let mut v192: u64; // q1 | stack - 0x2d0 | stack - 0x6d8
  let mut v193: u64; // d0 | stack - 0x2c8 | stack - 0x6d0
  let mut v194: u64; // q0 | stack - 0x2c0 | stack - 0x6c8
  let mut v195: u64; // d1 | stack - 0x2b8 | stack - 0x6c0
  let mut v196: u64; // q1 | stack - 0x2b0 | stack - 0x6b8
  let mut v197: u64; // d0 | stack - 0x2a8 | stack - 0x6b0
  let mut v198: u64; // q0 | stack - 0x2a0 | stack - 0x6a8
  let mut v199: u64; // stack - 0x298 | stack - 0x6a0 | x8
  let mut v200: u64; // stack - 0x88 | stack - 0xa0 | x8
  let mut v201: u64; // stack - 0x90
  let mut v202: u64; // stack - 0x88 | x8
  let mut v203: u64; // stack - 0x78
  let mut v204: u64; // stack - 0x70
  
  v44 = 0;
  __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_(&mut v10,*((a0 as i64 + 8) as *mut u64),*((a0 as i64 + 0x10) as *mut u64),a1);
  if v10 != -1 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut i64;
    if v31 != core::ptr::null_mut__ {
      v31[8] = v52;
      v31[9] = v53;
      v31[10] = v54;
      v31[0xb] = v55;
      v31[0xc] = v56;
      v31[0xd] = v57;
      *v31 = v10;
      v31[1] = v47 as i64;
      v31[2] = v48;
      v31[3] = v49;
      *(&mut v31[4] as *mut [u8; 16]) = v50._0_16_;
      *(&mut v31[6] as *mut [u8; 16]) = v51._0_16_;
      *(&mut v31[0xe] as *mut u8) = 0;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request20LanguageModelRequestECsf6Ugp14WWaS_9delta_app(a2);
      v44 = 0x1095f9570;
      v32._8_8_ = v44; // return-dupe
      v32._0_8_ = v31 as u64;
      return v32._0_16_;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
// label_101e51a8c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_101e51a98:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107de0073,0x37,&mut v29,0x1095f9300,0x1095f9ba0);
// label_101e51abc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1cc8);
// label_101e51ac8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1ca8);
// label_101e51ad4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1e68);
  }
  else {
    v28 = v47;
    v27 = __RNvMNtCs275vtTs9oZI_19language_model_core12rate_limiterNtB2_17ModelRateLimiters9for_model(a0 as i64 + 0x78,a1 + 0x38) as *mut i64;
    __RNvCsdzX1M7stki_21language_models_cloud23requires_data_retention(&mut v47[2]);
    v73 = *(a2[10] as *mut u64);
    v74 = *(&mut a2[10][8] as *mut u64);
    v75 = *(a2[0xb] as *mut u64);
    v76 = *(&mut a2[0xb][8] as *mut u64);
    v77 = *(a2[0xc] as *mut u64);
    v78 = *(&mut a2[0xc][8] as *mut u64);
    v79 = *(a2[0xd] as *mut u64);
    v67 = *(a2[6] as *mut u64);
    v13 = *(&mut a2[6][8] as *mut *mut i64);
    v68 = *(a2[7] as *mut u64);
    v69 = *(&mut a2[7][8] as *mut u64);
    v70 = *(a2[8] as *mut u64);
    v71 = *(&mut a2[8][8] as *mut u64);
    v72 = *(a2[9] as *mut u64);
    v15 = *(&mut a2[9][8] as *mut *mut i64);
    v59 = *(a2[2] as *mut u64);
    v60 = *(&mut a2[2][8] as *mut u64);
    v61 = *(a2[3] as *mut u64);
    v62 = *(&mut a2[3][8] as *mut u64);
    v63 = *(a2[4] as *mut u64);
    v64 = *(&mut a2[4][8] as *mut u64);
    v65 = *(a2[5] as *mut u64);
    v66 = *(&mut a2[5][8] as *mut u64);
    v11._0_16_ = *a2;
    v58._0_16_ = a2[1];
    if v58._0_8_ != 0 {
      v33 = v47[0x10];
      v58._0_16_ = __RNvMsd_NtCs275vtTs9oZI_19language_model_core7requestNtB5_20LanguageModelRequest27effective_max_output_tokens(v11,1,v33);
    }
    if v13 == 0xffffffffffffffff as *mut i64 {
      v12 = v13;
      if v15 == 0xffffffffffffffff as *mut i64 {
        /* kuna: unstructured goto to label_101e51270 */ panic!("kuna: unstructured goto to label_101e51270");
      }
// label_101e50fa0:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v15);
      if *((a0 as i64 + 0x40) as *mut i64) != 0 {
        /* kuna: unstructured goto to label_101e50fc0 */ panic!("kuna: unstructured goto to label_101e50fc0");
      }
// label_101e51284:
      v25 = 0;
      v34 = *((v28 as i64 + 0x92) as *mut u8);
      if 2 <= v34 {
        /* kuna: unstructured goto to label_101e5129c */ panic!("kuna: unstructured goto to label_101e5129c");
      }
// label_101e50ffc:
      v39 = dat_1095f93b8;
      v1 = dat_1095f93b0;
      v31 = dat_1095f93a8;
      v8 = dat_1095f8cb8;
      v40 = dat_1095f8cb0;
      v30 = dat_1095f8ca8;
      if v34 == 0 {
        v24 = dat_1095f8ca8;
        v87 = dat_1095f8cb0;
        v88 = dat_1095f8cb8;
        v137 = v73;
        v138 = v74;
        v139 = v75;
        v140 = v76;
        v141 = v77;
        v142 = v78;
        v143 = v79;
        v129 = v67;
        v130 = v13;
        v131 = v68;
        v132 = v69;
        v133 = v70;
        v134 = v71;
        v135 = v72;
        v136 = v15;
        v121 = v59;
        v122 = v60;
        v123 = v61;
        v124 = v62;
        v125 = v63;
        v126 = v64;
        v127 = v65;
        v128 = v66;
        v17._0_16_ = v11._0_16_;
        v120._0_16_ = v58._0_16_;
        __RNvCsdzX1M7stki_21language_models_cloud17anthropic_request(&mut v16,&mut v28[2],v17);
        if v16 == -1 {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
          if v31 != core::ptr::null_mut__ {
            *v31 = v170;
            *(&mut v31[1] as *mut u8) = 0;
            v44 = 0x1095f9490;
// label_101e51998:
            if 0x19 <= (v24 as u8) {
              v33 = *v87;
              *v87 = v33 + -1;
              LORelease();
              if v33 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v24 as u64 | 8);
              }
            }
            if v25 != 0 {
              __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v25);
              __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v26);
            }
            if (v14 != 0xffffffffffffffff as *mut i64 && (v14 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v14,1);
            }
            if (v12 != 0xffffffffffffffff as *mut i64 && (v12 != core::ptr::null_mut__)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v12,1);
            }
// label_101e51a1c:
            v33 = *v27;
            *v27 = v33 + -1;
            LORelease();
            if v33 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCskT9NhmSTls3_10async_lock9semaphore9SemaphoreE9drop_slowBK_(&mut v27);
            }
            v33 = *v28;
            *v28 = v33 + -1;
            LORelease();
            if v33 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6RTsA9wDec9_16cloud_llm_client13LanguageModelE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v28);
            }
            v32._8_8_ = v44;
            v32._0_8_ = v31 as u64;
            return v32._0_16_;
          }
          /* kuna: unstructured goto to label_101e51a8c */ panic!("kuna: unstructured goto to label_101e51a8c");
        }
        v1 = v27;
        v113 = v193;
        v114 = v194;
        v115 = v195;
        v116 = v196;
        v117 = v197;
        v118 = v198;
        v119 = v199;
        v105 = v185;
        v106 = v186;
        v107 = v187;
        v108 = v188;
        v109 = v189;
        v110 = v190;
        v111 = v191;
        v112 = v192;
        v97 = v177;
        v98 = v178;
        v99 = v179;
        v100 = v180;
        v101 = v181;
        v102 = v182;
        v103 = v183;
        v104 = v184;
        v89 = v16;
        v90 = v170;
        v91 = v171;
        v92 = v172;
        v93 = v173;
        v94 = v174;
        v95 = v175;
        v96 = v176;
        v33 = **((a0 as i64 + 0x38) as *mut *mut i64);
        **((a0 as i64 + 0x38) as *mut *mut i64) = v33 + 1;
        if v33 < 0 {
          v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const (); // jump-as-call, return-dupe
          return (*v9)();
        }
        v33 = *((a0 as i64 + 0x38) as *mut i64);
        v38 = **((a0 as i64 + 0x30) as *mut *mut i64);
        **((a0 as i64 + 0x30) as *mut *mut i64) = v38 + 1;
        if v38 < 0 {
          v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
          return (*v9)();
        }
        v36 = *((a0 as i64 + 0x30) as *mut i64);
        v39 = *((a3 as i64 + 0x278) as *mut *mut i64);
        v38 = *v39;
        *v39 = v38 + 1;
        if v38 < 0 {
          v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
          return (*v9)();
        }
        v41 = *((a3 as i64 + 0x280) as *mut i64);
        v42 = *((a3 as i64 + 0x288) as *mut *mut i64);
        v38 = *v42;
        *v42 = v38 + 1;
        if v38 < 0 {
          v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
          return (*v9)();
        }
        v43 = *((a3 as i64 + 0x290) as *mut i64);
        v148 = v12;
        v149 = v80;
        v150 = v81;
        v151 = v14;
        v152 = v82;
        v147 = v199;
        v154 = v30;
        v155 = v40;
        v141 = v193;
        v142 = v194;
        v143 = v195;
        v144 = v196;
        v145 = v197;
        v146 = v198;
        v133 = v185;
        v134 = v186;
        v135 = v187;
        v136 = v188;
        v137 = v189;
        v138 = v190;
        v139 = v191;
        v140 = v192;
        v125 = v177;
        v126 = v178;
        v127 = v179;
        v128 = v180;
        v129 = v181;
        v130 = v182;
        v131 = v183;
        v132 = v184;
        v17._8_8_ = v170;
        v17._0_8_ = v16;
        v120._8_8_ = v172;
        v120._0_8_ = v171;
        v121 = v173;
        v122 = v174;
        v123 = v175;
        v124 = v176;
        v153 = v83;
        v156 = v8;
        v38 = *v27;
        *v27 = v38 + 1;
        if v38 < 0 {
          v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
          return (*v9)();
        }
        memcpy(&mut v16,v17,0x140);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1cc8,8) as *mut i64;
        if v31 != core::ptr::null_mut__ {
          memcpy(v31,&mut v16,0x140);
          v31[0x28] = v33;
          v31[0x29] = v36;
          v31[0x2a] = v39 as i64;
          v31[0x2b] = v41;
          v31[0x2c] = v42 as i64;
          v31[0x2d] = v43;
          v3._8_8_ = v26;
          v3._0_8_ = v25;
          *(&mut v31[0x2e] as *mut [u8; 16]) = v3._0_16_;
          v31[0x30] = v84;
          v31[0x31] = v85;
          v31[0x32] = v86;
          *(&mut v31[0xe3] as *mut u8) = 0;
          v31[0xe4] = v1 as i64;
          v31[0xe5] = 0;
          v33 = 0x1cc0;
          v44 = 0x1095f9470;
          *((v31 as i64 + 0x739) as *mut u8) = 0;
// label_101e518fc:
          *((v31 as i64 + v33) as *mut u8) = 0;
          /* kuna: unstructured goto to label_101e51a1c */ panic!("kuna: unstructured goto to label_101e51a1c");
        }
        /* kuna: unstructured goto to label_101e51abc */ panic!("kuna: unstructured goto to label_101e51abc");
      }
      v24 = dat_1095f93a8;
      v87 = dat_1095f93b0;
      v88 = dat_1095f93b8;
      v33 = **((a0 as i64 + 0x38) as *mut *mut i64);
      **((a0 as i64 + 0x38) as *mut *mut i64) = v33 + 1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      v30 = *((a0 as i64 + 0x38) as *mut *mut i64);
      v33 = **((a0 as i64 + 0x30) as *mut *mut i64);
      **((a0 as i64 + 0x30) as *mut *mut i64) = v33 + 1;
      v18 = v30;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      v37 = *((a0 as i64 + 0x30) as *mut *mut *mut i64);
      v137 = v73;
      v138 = v74;
      v139 = v75;
      v140 = v76;
      v141 = v77;
      v142 = v78;
      v143 = v79;
      v129 = v67;
      v130 = v13;
      v131 = v68;
      v132 = v69;
      v133 = v70;
      v134 = v71;
      v135 = v72;
      v136 = v15;
      v121 = v59;
      v122 = v60;
      v123 = v61;
      v124 = v62;
      v125 = v63;
      v126 = v64;
      v127 = v65;
      v128 = v66;
      v17._0_16_ = v11._0_16_;
      v120._0_16_ = v58._0_16_;
      v19 = v37;
      __RNvCsdzX1M7stki_21language_models_cloud15open_ai_request(&mut v16,&mut v28[2],v17);
      if v16 == 2 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
        if v31 != core::ptr::null_mut__ {
          *v31 = v170;
          *(&mut v31[1] as *mut u8) = 0;
          v30 = *v37;
          *v37 = (v30 as i64 + -1) as *mut i64;
          LORelease();
          if v30 == 0x1 as *mut i64 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE9drop_slowBK_(&mut v19);
          }
          v33 = *v18;
          *v18 = v33 + -1;
          LORelease();
          if v33 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCscl3pExGUeai_11http_client17HttpClientWithUrlE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v18);
          }
          v44 = 0x1095f94d0;
          /* kuna: unstructured goto to label_101e51998 */ panic!("kuna: unstructured goto to label_101e51998");
        }
        /* kuna: unstructured goto to label_101e51a8c */ panic!("kuna: unstructured goto to label_101e51a8c");
      }
      memcpy(v20,&mut v16,0x160);
      v40 = *((a3 as i64 + 0x278) as *mut *mut i64);
      v33 = *v40;
      *v40 = v33 + 1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      v38 = *((a3 as i64 + 0x280) as *mut i64);
      v36 = *((a3 as i64 + 0x288) as *mut i64);
      v33 = **((a3 as i64 + 0x288) as *mut *mut i64);
      **((a3 as i64 + 0x288) as *mut *mut i64) = v33 + 1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      v41 = *((a3 as i64 + 0x290) as *mut i64);
      v161 = v12;
      v162 = v80;
      v164 = v14;
      v165 = v82;
      v163 = v81;
      v166 = v83;
      memcpy(v17,v20,0x160);
      v8 = v27;
      v167 = v31;
      v168 = v1;
      v169 = v39;
      v33 = *v27;
      *v27 = v33 + 1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      memcpy(&mut v16,v17,0x1a8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e68,8) as *mut i64;
      if v31 != core::ptr::null_mut__ {
        *v31 = v8 as i64;
        v31[1] = 0;
        memcpy(&mut v31[2],&mut v16,0x1a8);
        v31[0x37] = v30 as i64;
        v31[0x38] = v37 as i64;
        v31[0x39] = v40 as i64;
        v31[0x3a] = v38;
        v31[0x3b] = v36;
        v31[0x3c] = v41;
        v5._8_8_ = v26;
        v5._0_8_ = v25;
        *(&mut v31[0x3d] as *mut [u8; 16]) = v5._0_16_;
        v31[0x3f] = v84;
        v31[0x40] = v85;
        v31[0x41] = v86;
        *(&mut v31[0xf2] as *mut u8) = 0;
        v33 = 0x1e60;
        v44 = 0x1095f94b0;
        *((v31 as i64 + 0x7a1) as *mut u8) = 0;
        /* kuna: unstructured goto to label_101e518fc */ panic!("kuna: unstructured goto to label_101e518fc");
      }
      /* kuna: unstructured goto to label_101e51ad4 */ panic!("kuna: unstructured goto to label_101e51ad4");
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,&mut v13);
    if v15 != 0xffffffffffffffff as *mut i64 {
      /* kuna: unstructured goto to label_101e50fa0 */ panic!("kuna: unstructured goto to label_101e50fa0");
    }
// label_101e51270:
    v14 = v15;
    if *((a0 as i64 + 0x40) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_101e51284 */ panic!("kuna: unstructured goto to label_101e51284");
    }
// label_101e50fc0:
    v6._0_16_ = *((a0 as i64 + 0x50) as *mut [u8; 16]);
    v38 = *((a0 as i64 + 0x60) as *mut i64);
    v33 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0 as i64 + 0x40);
    v26 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0 as i64 + 0x48);
    v45 = SUB168(v6._0_16_,0);
    v46 = SUB168(v6._0_16_,8);
    v84 = v45;
    v85 = v46;
    v25 = v33;
    v34 = *((v28 as i64 + 0x92) as *mut u8);
    v86 = v38;
    if v34 <= 1 {
      /* kuna: unstructured goto to label_101e50ffc */ panic!("kuna: unstructured goto to label_101e50ffc");
    }
// label_101e5129c:
    v39 = dat_1095f93e8;
    v1 = dat_1095f93e0;
    v31 = dat_1095f93d8;
    v8 = dat_1095f93d0;
    v40 = dat_1095f93c8;
    v30 = dat_1095f93c0;
    if v34 == 2 {
      v24 = dat_1095f93c0;
      v87 = dat_1095f93c8;
      v88 = dat_1095f93d0;
      v33 = **((a0 as i64 + 0x38) as *mut *mut i64);
      **((a0 as i64 + 0x38) as *mut *mut i64) = v33 + 1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      v1 = *((a0 as i64 + 0x38) as *mut *mut i64);
      v33 = **((a0 as i64 + 0x30) as *mut *mut i64);
      **((a0 as i64 + 0x30) as *mut *mut i64) = v33 + 1;
      v23 = v1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      v39 = *((a0 as i64 + 0x30) as *mut *mut i64);
      v2 = *((v28 as i64 + 0x8b) as *mut u8);
      v137 = v73;
      v138 = v74;
      v139 = v75;
      v140 = v76;
      v141 = v77;
      v142 = v78;
      v143 = v79;
      v129 = v67;
      v130 = v13;
      v131 = v68;
      v132 = v69;
      v133 = v70;
      v134 = v71;
      v135 = v72;
      v136 = v15;
      v121 = v59;
      v122 = v60;
      v123 = v61;
      v124 = v62;
      v125 = v63;
      v126 = v64;
      v127 = v65;
      v128 = v66;
      v17._0_16_ = v11._0_16_;
      v120._0_16_ = v58._0_16_;
      v18 = core::ptr::null_mut__;
      v201 = 1;
      v204 = 0x60000020;
      v19 = &mut v18;
      v202 = 0;
      v203 = 0x1095f9b70;
      v31 = &mut v28[0xd];
      v22 = v39;
      if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v31,&mut v19) != 0 {
        /* kuna: unstructured goto to label_101e51a98 */ panic!("kuna: unstructured goto to label_101e51a98");
      }
      v35 = 0;
      if v2 == b'\0' {
        v35 = 2;
      }
      v7._8_8_ = v201;
      v7._0_8_ = v18 as u64;
      v200 = v202;
      __RNvNtCsjE2xHDBRdFN_9google_ai10completion11into_google(&mut v16,v17,v7,v35);
      if v16 == -1 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
        if v31 != core::ptr::null_mut__ {
          *v31 = v170;
          *(&mut v31[1] as *mut u8) = 0;
          v33 = *v39;
          *v39 = v33 + -1;
          LORelease();
          if v33 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE9drop_slowBK_(&mut v22);
          }
          v33 = *v23;
          *v23 = v33 + -1;
          LORelease();
          if v33 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCscl3pExGUeai_11http_client17HttpClientWithUrlE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v23);
          }
          v44 = 0x1095f9510;
          /* kuna: unstructured goto to label_101e51998 */ panic!("kuna: unstructured goto to label_101e51998");
        }
        /* kuna: unstructured goto to label_101e51a8c */ panic!("kuna: unstructured goto to label_101e51a8c");
      }
      memcpy(v17,&mut v16,0x110);
      v42 = v27;
      v151 = v12;
      v152 = v80;
      v154 = v14;
      v155 = v82;
      v153 = v81;
      v156 = v83;
      v157 = v30;
      v158 = v40;
      v159 = v8;
      v33 = *v27;
      *v27 = v33 + 1;
      if v33 < 0 {
        v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
        return (*v9)();
      }
      memcpy(&mut v16,v17,0x158);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1ca8,8) as *mut i64;
      if v31 != core::ptr::null_mut__ {
        *v31 = v42 as i64;
        v31[1] = 0;
        memcpy(&mut v31[2],&mut v16,0x158);
        v31[0x2d] = v1 as i64;
        v31[0x2e] = v39 as i64;
        v4._8_8_ = v26;
        v4._0_8_ = v25;
        *(&mut v31[0x2f] as *mut [u8; 16]) = v4._0_16_;
        v31[0x31] = v84;
        v31[0x32] = v85;
        v31[0x33] = v86;
        *(&mut v31[0xe4] as *mut u8) = 0;
        *((v31 as i64 + 0x731) as *mut u8) = 0;
        v33 = 0x1ca0;
        v44 = 0x1095f94f0;
        /* kuna: unstructured goto to label_101e518fc */ panic!("kuna: unstructured goto to label_101e518fc");
      }
      /* kuna: unstructured goto to label_101e51ac8 */ panic!("kuna: unstructured goto to label_101e51ac8");
    }
    v24 = dat_1095f93d8;
    v87 = dat_1095f93e0;
    v88 = dat_1095f93e8;
    v33 = **((a0 as i64 + 0x38) as *mut *mut i64);
    **((a0 as i64 + 0x38) as *mut *mut i64) = v33 + 1;
    if v33 < 0 {
      v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
      return (*v9)();
    }
    v30 = *((a0 as i64 + 0x38) as *mut *mut i64);
    v33 = **((a0 as i64 + 0x30) as *mut *mut i64);
    **((a0 as i64 + 0x30) as *mut *mut i64) = v33 + 1;
    v18 = v30;
    if v33 < 0 {
      v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
      return (*v9)();
    }
    v37 = *((a0 as i64 + 0x30) as *mut *mut *mut i64);
    v137 = v73;
    v138 = v74;
    v139 = v75;
    v140 = v76;
    v141 = v77;
    v142 = v78;
    v143 = v79;
    v129 = v67;
    v130 = v13;
    v131 = v68;
    v132 = v69;
    v133 = v70;
    v134 = v71;
    v135 = v72;
    v136 = v15;
    v121 = v59;
    v122 = v60;
    v123 = v61;
    v124 = v62;
    v125 = v63;
    v126 = v64;
    v127 = v65;
    v128 = v66;
    v17._0_16_ = v11._0_16_;
    v120._0_16_ = v58._0_16_;
    v19 = v37;
    __RNvNtCs6bkl8SmslFi_7open_ai10completion12into_open_ai(&mut v16,v17,v28[0xd] + 0x10,v28[0xe],*(&mut v28[0x12] as *mut u8),0,0,a6,0,CONCAT62(((v44 as u64) >> 0x10) as [u8; 6],0xff));
    if v16 == 2 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v31 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101e51a8c */ panic!("kuna: unstructured goto to label_101e51a8c");
      }
      *v31 = v170;
      *(&mut v31[1] as *mut u8) = 0;
      v30 = *v37;
      *v37 = (v30 as i64 + -1) as *mut i64;
      LORelease();
      if v30 == 0x1 as *mut i64 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE9drop_slowBK_(&mut v19);
      }
      v33 = *v18;
      *v18 = v33 + -1;
      LORelease();
      if v33 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCscl3pExGUeai_11http_client17HttpClientWithUrlE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v18);
      }
      v44 = 0x1095f9550;
      /* kuna: unstructured goto to label_101e51998 */ panic!("kuna: unstructured goto to label_101e51998");
    }
    memcpy(v21,&mut v16,0x120);
    v40 = *((a3 as i64 + 0x278) as *mut *mut i64);
    v33 = *v40;
    *v40 = v33 + 1;
    if v33 < 0 {
      v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
      return (*v9)();
    }
    v38 = *((a3 as i64 + 0x280) as *mut i64);
    v36 = *((a3 as i64 + 0x288) as *mut i64);
    v33 = **((a3 as i64 + 0x288) as *mut *mut i64);
    **((a3 as i64 + 0x288) as *mut *mut i64) = v33 + 1;
    if v33 < 0 {
      v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
      return (*v9)();
    }
    v41 = *((a3 as i64 + 0x290) as *mut i64);
    v153 = v12;
    v154 = v80;
    v156 = v14;
    v157 = v82;
    v155 = v81;
    v158 = v83;
    memcpy(v17,v21,0x120);
    v8 = v27;
    v159 = v31;
    v160 = v1;
    v161 = v39;
    v33 = *v27;
    *v27 = v33 + 1;
    if v33 < 0 {
      v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
      return (*v9)();
    }
    memcpy(&mut v16,v17,0x168);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1d68,8) as *mut i64;
    if v31 != core::ptr::null_mut__ {
      *v31 = v8 as i64;
      v31[1] = 0;
      memcpy(&mut v31[2],&mut v16,0x168);
      v31[0x2f] = v30 as i64;
      v31[0x30] = v37 as i64;
      v31[0x31] = v40 as i64;
      v31[0x32] = v38;
      v31[0x33] = v36;
      v31[0x34] = v41;
      v6._8_8_ = v26;
      v6._0_8_ = v25;
      *(&mut v31[0x35] as *mut [u8; 16]) = v6._0_16_;
      v31[0x37] = v84;
      v31[0x38] = v85;
      v31[0x39] = v86;
      *(&mut v31[0xea] as *mut u8) = 0;
      v33 = 0x1d60;
      v44 = 0x1095f9530;
      *((v31 as i64 + 0x761) as *mut u8) = 0;
      /* kuna: unstructured goto to label_101e518fc */ panic!("kuna: unstructured goto to label_101e518fc");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1d68);
  v9 = SoftwareBreakpoint(1,0x101e51af0) as *mut *const ();
  return (*v9)();
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101e51af0; symbol: __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE18count_input_tokensB19_
// Demangled: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::count_input_tokens
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE18count_input_tokensB19_(mut a0: *mut (), mut a1: i64, mut a2: *mut [u8; 16]) -> [u8; 16]
{
  let mut v1: u8; // w27
  let mut v2: [u8; 16]; // q1 | stack - 0x3c8 | stack - 0x3d0
  let mut v3: *mut *const (); // pc
  let mut v4: i64; // d0 | stack - 0x458 | x8
  let mut v5: i64; // stack - 0x228 | x23
  let mut v6: i64; // d0 | stack - 0x1e0 | stack - 0x3a0 | x8
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x398 | stack - 0x3a0 | x8
  let mut v8: *mut i64; // stack - 0x3e8 | x0 | x21 | x24 | x8
  let mut v9: *mut i64; // stack - 0x450 | stack - 0x460 | x23 | x8
  let mut v10: [u8; 17]; // stack - 0x71
  let mut v11: i64; // q0 | stack - 0x1d8 | stack - 0x220 | stack - 0x398 | tmp_ldxn | x0 | x20 | x25 | x8
  let mut v12: i64; // tmp_ldxn | x26 | x8
  let mut v13: i64; // tmp_ldxn | x8
  let mut v14: *mut i64; // x0 | x19
  let mut v15: [u8; 16]; // x1:x0 | x21
  let mut v16: *mut i64; // stack - 0x3e8 | x0 | x21 | x24 | x8
  let mut v17: i64; // x0 | x21
  let mut v18: *mut i64; // x0 | x22
  let mut v19: u64; // x1 | x21
  let mut v20: i64; // stack - 0x478 | x8
  let mut v21: i64; // stack - 0x470 | x8
  let mut v22: i64; // stack - 0x468 | x9
  let mut v23: *mut i64; // q0 | stack - 0x450 | x23
  let mut v24: i64; // d1 | stack - 0x448
  let mut v25: i64; // q1 | stack - 0x440
  let mut v26: i64; // d1 | stack - 0x438
  let mut v27: i64; // q1 | stack - 0x430
  let mut v28: [u8; 16]; // q0 | stack - 0x428
  let mut v29: i64; // d0 | stack - 0x418
  let mut v30: i64; // q0 | stack - 0x410
  let mut v31: i64; // d1 | stack - 0x408
  let mut v32: i64; // q1 | stack - 0x400
  let mut v33: i64; // d0 | stack - 0x3f8
  let mut v34: i64; // q0 | stack - 0x3f0
  let mut v35: i64; // d0 | stack - 0x218 | stack - 0x3e0
  let mut v36: i64; // q0 | stack - 0x210 | stack - 0x3d8
  let mut v37: u64; // d1 | stack - 0x208 | stack - 0x3d0
  let mut v38: u64; // q1 | stack - 0x200 | stack - 0x3c8
  let mut v39: [u8; 16]; // q0 | stack - 0x1f8 | stack - 0x3c0
  let mut v40: i64; // stack - 0x1e8 | stack - 0x3b0 | x8
  let mut v41: i64; // q0 | stack - 0x1d8 | stack - 0x398 | x20
  let mut v42: i64; // d1 | stack - 0x1d0 | stack - 0x230 | stack - 0x390 | x8
  let mut v43: u64; // q1 | stack - 0x1c8 | stack - 0x388
  let mut v44: [u8; 16]; // q0 | stack - 0x380
  let mut v45: [u8; 16]; // q1 | stack - 0x370
  let mut v46: u64; // d0 | stack - 0x360
  let mut v47: u64; // q0 | stack - 0x358
  let mut v48: u64; // d1 | stack - 0x350
  let mut v49: u64; // q1 | stack - 0x348
  let mut v50: u64; // d0 | stack - 0x340
  let mut v51: u64; // q0 | stack - 0x338
  let mut v52: u64; // d1 | stack - 0x330
  let mut v53: u64; // q1 | stack - 0x328
  let mut v54: u64; // d0 | stack - 0x320
  let mut v55: u64; // q0 | stack - 0x318
  let mut v56: u64; // d1 | stack - 0x310
  let mut v57: u64; // q1 | stack - 0x308
  let mut v58: u64; // d0 | stack - 0x300
  let mut v59: u64; // q0 | stack - 0x2f8
  let mut v60: u64; // d1 | stack - 0x2f0
  let mut v61: u64; // q1 | stack - 0x2e8
  let mut v62: u64; // d0 | stack - 0x2e0
  let mut v63: u64; // q0 | stack - 0x2d8
  let mut v64: u64; // d1 | stack - 0x2d0
  let mut v65: u64; // q1 | stack - 0x2c8
  let mut v66: u64; // d0 | stack - 0x2c0
  let mut v67: u64; // q0 | stack - 0x2b8
  let mut v68: u64; // stack - 0x2b0 | x8
  let mut v69: [u8; 16]; // d0 | q0 | stack - 0x240 | stack - 0x398 | stack - 0x3a0
  let mut v70: i64; // stack - 0x230 | stack - 0x390 | x8
  let mut v71: i64; // stack - 0x220 | x20
  let mut v72: i64; // d0 | stack - 0x218 | stack - 0x3e0
  let mut v73: i64; // q0 | stack - 0x210 | stack - 0x3d8
  let mut v74: u64; // d1 | stack - 0x208 | stack - 0x3d0
  let mut v75: u64; // q1 | stack - 0x200 | stack - 0x3c8
  let mut v76: [u8; 16]; // q0 | stack - 0x1f8 | stack - 0x3c0
  let mut v77: i64; // stack - 0x1e8 | stack - 0x3b0 | x8
  let mut v78: [u8; 16]; // d1 | q1 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x388 | stack - 0x390
  let mut v79: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x380
  let mut v80: [u8; 16]; // q1 | stack - 0x1b0 | stack - 0x370
  let mut v81: u64; // d0 | stack - 0x1a0 | stack - 0x360
  let mut v82: u64; // q0 | stack - 0x198 | stack - 0x358
  let mut v83: u64; // d1 | stack - 0x190 | stack - 0x350
  let mut v84: u64; // q1 | stack - 0x188 | stack - 0x348
  let mut v85: u64; // d0 | stack - 0x180 | stack - 0x340
  let mut v86: u64; // q0 | stack - 0x178 | stack - 0x338
  let mut v87: u64; // d1 | stack - 0x170 | stack - 0x330
  let mut v88: u64; // q1 | stack - 0x168 | stack - 0x328
  let mut v89: u64; // d0 | stack - 0x160 | stack - 0x320
  let mut v90: u64; // q0 | stack - 0x158 | stack - 0x318
  let mut v91: u64; // d1 | stack - 0x150 | stack - 0x310
  let mut v92: u64; // q1 | stack - 0x148 | stack - 0x308
  let mut v93: u64; // d0 | stack - 0x140 | stack - 0x300
  let mut v94: u64; // q0 | stack - 0x138 | stack - 0x2f8
  let mut v95: u64; // d1 | stack - 0x130 | stack - 0x2f0
  let mut v96: u64; // q1 | stack - 0x128 | stack - 0x2e8
  let mut v97: u64; // d0 | stack - 0x120 | stack - 0x2e0
  let mut v98: u64; // q0 | stack - 0x118 | stack - 0x2d8
  let mut v99: u64; // d1 | stack - 0x110 | stack - 0x2d0 | x8
  let mut v100: u64; // q1 | stack - 0x108 | stack - 0x2c8
  let mut v101: u64; // d0 | stack - 0x100 | stack - 0x2c0
  let mut v102: u64; // q0 | stack - 0x2b8 | stack - 0xf8
  let mut v103: u64; // stack - 0x2b0 | stack - 0xf0 | x8
  
  __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_(&mut v4,*((a0 as i64 + 8) as *mut u64),*((a0 as i64 + 0x10) as *mut u64),a1);
  if v4 != -1 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut i64;
    if v14 != core::ptr::null_mut__ {
      v14[8] = v29;
      v14[9] = v30;
      v14[10] = v31;
      v14[0xb] = v32;
      v14[0xc] = v33;
      v14[0xd] = v34;
      *v14 = v4;
      v14[1] = v23 as i64;
      v14[2] = v24;
      v14[3] = v25;
      v14[4] = v26;
      v14[5] = v27;
      *(&mut v14[6] as *mut [u8; 16]) = v28._0_16_;
      v19 = 0x1095f95f0;
      *(&mut v14[0xe] as *mut u8) = 0;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request20LanguageModelRequestECsf6Ugp14WWaS_9delta_app(a2); // return-dupe
      v15._8_8_ = v19; // return-dupe
      v15._0_8_ = v14 as u64;
      return v15._0_16_;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
// label_101e51fe4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_101e51ff0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,1);
  }
  else {
    v18 = &mut v5;
    v9 = v23;
    v16 = __RNvMNtCs275vtTs9oZI_19language_model_core12rate_limiterNtB2_17ModelRateLimiters9for_model(a0 as i64 + 0x78,a1 + 0x38) as *mut i64;
    v8 = v16;
    __RNvCsdzX1M7stki_21language_models_cloud23requires_data_retention(&mut v23[2]);
    if *((v23 as i64 + 0x92) as *mut u8) == b'\0' {
      v93 = *(a2[10] as *mut u64);
      v94 = *(&mut a2[10][8] as *mut u64);
      v95 = *(a2[0xb] as *mut u64);
      v96 = *(&mut a2[0xb][8] as *mut u64);
      v97 = *(a2[0xc] as *mut u64);
      v98 = *(&mut a2[0xc][8] as *mut u64);
      v99 = *(a2[0xd] as *mut u64);
      v85 = *(a2[6] as *mut u64);
      v86 = *(&mut a2[6][8] as *mut u64);
      v87 = *(a2[7] as *mut u64);
      v88 = *(&mut a2[7][8] as *mut u64);
      v89 = *(a2[8] as *mut u64);
      v90 = *(&mut a2[8][8] as *mut u64);
      v91 = *(a2[9] as *mut u64);
      v92 = *(&mut a2[9][8] as *mut u64);
      v79._0_16_ = a2[2];
      v80._0_16_ = a2[3];
      v81 = *(a2[4] as *mut u64);
      v82 = *(&mut a2[4][8] as *mut u64);
      v83 = *(a2[5] as *mut u64);
      v84 = *(&mut a2[5][8] as *mut u64);
      v7._0_16_ = *a2;
      v78._0_16_ = a2[1];
      __RNvCsdzX1M7stki_21language_models_cloud17anthropic_request(&mut v6,&mut v23[2],v7);
      if v6 != -1 {
        v97 = v62;
        v98 = v63;
        v99 = v64;
        v100 = v65;
        v101 = v66;
        v102 = v67;
        v103 = v68;
        v89 = v54;
        v90 = v55;
        v91 = v56;
        v92 = v57;
        v93 = v58;
        v94 = v59;
        v95 = v60;
        v96 = v61;
        v81 = v46;
        v82 = v47;
        v83 = v48;
        v84 = v49;
        v85 = v50;
        v86 = v51;
        v87 = v52;
        v88 = v53;
        v7._8_8_ = v41;
        v7._0_8_ = v6;
        v78._8_8_ = v43;
        v78._0_8_ = v42;
        v79._0_16_ = v44._0_16_;
        v80._0_16_ = v45._0_16_;
        __RINvXNvCs7j3tK6xlNDT_9anthropicsR_1__NtB5_7RequestNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerECsf6Ugp14WWaS_9delta_app(&mut v5,v7);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs7j3tK6xlNDT_9anthropic7RequestECsf6Ugp14WWaS_9delta_app(&mut v6);
        /* kuna: unstructured goto to label_101e51d30 */ panic!("kuna: unstructured goto to label_101e51d30");
      }
// label_101e51f3c:
      v11 = v41;
      /* kuna: unstructured goto to label_101e51f40 */ panic!("kuna: unstructured goto to label_101e51f40");
    }
    if *((v23 as i64 + 0x92) as *mut u8) != 0x1 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1) as *mut i64;
      if v14 != core::ptr::null_mut__ {
        *(v14 as *mut u8) = 0;
        v11 = *v16;
        *v16 = v11 + -1;
        LORelease();
        if v11 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCskT9NhmSTls3_10async_lock9semaphore9SemaphoreE9drop_slowBK_(&mut v8);
        }
        v11 = *v9;
        *v9 = v11 + -1;
        LORelease();
        if v11 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6RTsA9wDec9_16cloud_llm_client13LanguageModelE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v9);
        }
        v19 = 0x1095f95d0;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request20LanguageModelRequestECsf6Ugp14WWaS_9delta_app(a2);
        v15._8_8_ = v19;
        v15._0_8_ = v14 as u64;
        return v15._0_16_;
      }
      /* kuna: unstructured goto to label_101e51ff0 */ panic!("kuna: unstructured goto to label_101e51ff0");
    }
    v93 = *(a2[10] as *mut u64);
    v94 = *(&mut a2[10][8] as *mut u64);
    v95 = *(a2[0xb] as *mut u64);
    v96 = *(&mut a2[0xb][8] as *mut u64);
    v97 = *(a2[0xc] as *mut u64);
    v98 = *(&mut a2[0xc][8] as *mut u64);
    v99 = *(a2[0xd] as *mut u64);
    v85 = *(a2[6] as *mut u64);
    v86 = *(&mut a2[6][8] as *mut u64);
    v87 = *(a2[7] as *mut u64);
    v88 = *(&mut a2[7][8] as *mut u64);
    v89 = *(a2[8] as *mut u64);
    v90 = *(&mut a2[8][8] as *mut u64);
    v91 = *(a2[9] as *mut u64);
    v92 = *(&mut a2[9][8] as *mut u64);
    v79._0_16_ = a2[2];
    v80._0_16_ = a2[3];
    v81 = *(a2[4] as *mut u64);
    v82 = *(&mut a2[4][8] as *mut u64);
    v83 = *(a2[5] as *mut u64);
    v84 = *(&mut a2[5][8] as *mut u64);
    v7._0_16_ = *a2;
    v78._0_16_ = a2[1];
    __RNvCsdzX1M7stki_21language_models_cloud15open_ai_request(&mut v6,&mut v23[2],v7);
    if v6 == 2 {
      /* kuna: unstructured goto to label_101e51f3c */ panic!("kuna: unstructured goto to label_101e51f3c");
    }
    memcpy(v7,&mut v6,0x160);
    __RINvXNvNtCs6bkl8SmslFi_7open_ai9responses1__NtB5_7RequestNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerECsf6Ugp14WWaS_9delta_app(&mut v5,v7);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs6bkl8SmslFi_7open_ai9responses7RequestECsf6Ugp14WWaS_9delta_app(&mut v6);
// label_101e51d30:
    if v5 == -1 {
      v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCsf6Ugp14WWaS_9delta_app(v71);
// label_101e51f40:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v14 != core::ptr::null_mut__ {
        *v14 = v11;
        *(&mut v14[1] as *mut u8) = 0;
        v11 = *v8;
        *v8 = v11 + -1;
        LORelease();
        if v11 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCskT9NhmSTls3_10async_lock9semaphore9SemaphoreE9drop_slowBK_(&mut v8);
        }
        v11 = *v9;
        *v9 = v11 + -1;
        LORelease();
        if v11 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6RTsA9wDec9_16cloud_llm_client13LanguageModelE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v9);
        }
        v19 = 0x1095f95b0;
        v15._8_8_ = v19;
        v15._0_8_ = v14 as u64;
        return v15._0_16_;
      }
      /* kuna: unstructured goto to label_101e51fe4 */ panic!("kuna: unstructured goto to label_101e51fe4");
    }
    v35 = v72;
    v36 = v73;
    v37 = v74;
    v38 = v75;
    v39._0_16_ = v76._0_16_;
    v40 = v77;
    v11 = v71;
    if v5 == -1 {
      /* kuna: unstructured goto to label_101e51f40 */ panic!("kuna: unstructured goto to label_101e51f40");
    }
    v1 = *((v9 as i64 + 0x92) as *mut u8);
    v6 = 0;
    v41 = 1;
    v42 = 0;
    v78._0_8_ = 0x60000020;
    v7._8_8_ = 0x1095f9b70;
    v7._0_8_ = &mut v6 as u64;
    v16 = &mut v9[0xd];
    if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v16,v7) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107de0073,0x37,v10,0x1095f9300,0x1095f9ba0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v69._8_8_ = v41;
    v69._0_8_ = v6;
    v70 = v42;
    v11 = **((a0 as i64 + 0x38) as *mut *mut i64);
    **((a0 as i64 + 0x38) as *mut *mut i64) = v11 + 1;
    if v11 < 0 {
      v3 = SoftwareBreakpoint(1,0x101e51fc0) as *mut *const (); // jump-as-call, return-dupe
      return (*v3)();
    }
    v11 = *((a0 as i64 + 0x38) as *mut i64);
    v12 = **((a0 as i64 + 0x30) as *mut *mut i64);
    **((a0 as i64 + 0x30) as *mut *mut i64) = v12 + 1;
    if v12 < 0 {
      v3 = SoftwareBreakpoint(1,0x101e51fc0) as *mut *const ();
      return (*v3)();
    }
    v12 = *((a0 as i64 + 0x30) as *mut i64);
    if *((a0 as i64 + 0x40) as *mut i64) != 0 { // branch-flip
      v22 = *((a0 as i64 + 0x50) as *mut i64);
      v21 = *((a0 as i64 + 0x58) as *mut i64);
      v20 = *((a0 as i64 + 0x60) as *mut i64);
      v17 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((a0 as i64 + 0x40) as *mut i64);
      v18 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0 as i64 + 0x48) as *mut i64;
      v13 = *v8;
      *v8 = v13 + 1;
      v16 = v8;
    }
    else {
      v17 = 0;
      v13 = *v8;
      *v8 = v13 + 1;
      v16 = v8;
    }
    v8 = v16;
    if v13 <= -1 {
      v3 = SoftwareBreakpoint(1,0x101e51fc0) as *mut *const ();
      return (*v3)();
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa40,8) as *mut i64;
    if v14 != core::ptr::null_mut__ {
      *v14 = v69._0_8_;
      v14[1] = v69._8_8_;
      v2._8_8_ = v38;
      v2._0_8_ = v37;
      v14[0xb] = v35;
      v14[0xc] = v36;
      v14[2] = v70;
      v14[3] = -1;
      v14[6] = -1;
      v14[9] = v5;
      v14[10] = v71;
      *(&mut v14[0xd] as *mut [u8; 16]) = v2._0_16_;
      *(&mut v14[0xf] as *mut [u8; 16]) = v39._0_16_;
      v14[0x11] = v40;
      *(&mut v14[0x12] as *mut u8) = v1;
      v14[0x13] = v11;
      v14[0x14] = v12;
      v14[0x15] = v17;
      v14[0x16] = v18 as i64;
      v14[0x17] = v22;
      v14[0x18] = v21;
      v14[0x19] = v20;
      *(&mut v14[0x1a] as *mut u8) = 0;
      v14[0xa2] = v16 as i64;
      v14[0xa3] = 0;
      *((v14 as i64 + 0x529) as *mut u8) = 0;
      v11 = *v8;
      *v8 = v11 + -1;
      LORelease();
      if v11 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCskT9NhmSTls3_10async_lock9semaphore9SemaphoreE9drop_slowBK_(&mut v8);
      }
      v11 = *v9;
      *v9 = v11 + -1;
      LORelease();
      if v11 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6RTsA9wDec9_16cloud_llm_client13LanguageModelE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v9);
      }
      v19 = 0x1095f9590;
      v15._8_8_ = v19;
      v15._0_8_ = v14 as u64;
      return v15._0_16_;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa40);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107de0073,0x37,v10,0x1095f9300,0x1095f9ba0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101e5202c; symbol: __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_
// Demangled: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_(mut a0: *mut u64, mut a1: *mut u64, mut a2: i64, mut a3: *mut ())
{
  let mut v1: *mut (); // x22
  let mut v2: u64; // x23
  let mut v3: u8; // w22
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: u64; // x8
  let mut v6: *mut u64; // x1 | x21 | x23 | x26
  let mut v7: *mut i64; // x25
  let mut v8: *mut u64; // x21 | x23 | x26
  
  if a2 != 0 {
    a2 <<= 3;
    v3 = *((a3 as i64 + 0x38) as *mut u8);
    v4 = v3 as u64 - 0x17;
    if v3 <= 0x17 {
      v4 = 0;
    }
    if v4 != 0 { // branch-flip
      v1 = *((a3 as i64 + 0x40) as *mut *mut ());
      v2 = *((a3 as i64 + 0x48) as *mut u64);
      v6 = a1;
      if v4 != 1 { // branch-flip
        loop {
          v8 = &mut v6[1];
          v7 = *v6 as *mut i64;
          if (v7[0xe] == v2 && (v4 = v7[0xd], memcmp((v4 + 0x10) as *mut (),(v1 as i64 + 0x10) as *mut (),v2) == 0)) {
// label_101e5212c:
            v4 = *v7;
            *v7 = v4 + 1;
            if v4 <= -1 {
              (*(SoftwareBreakpoint(1,0x101e52180) as *mut *const ()))(); // jump-as-call
              return;
            }
            v5 = *a1;
            *a0 = 0xffffffffffffffff;
            a0[1] = v5;
            return;
          }
          a2 -= 8;
          a1 = v8;
          v6 = v8;
          if !(a2 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v8 = &mut v6[1];
          v7 = *v6 as *mut i64;
          if (v7[0xe] == v2 && (v4 = v7[0xd], memcmp((v4 + 0x10) as *mut (),v1,v2) == 0)) {
            /* kuna: unstructured goto to label_101e5212c */ panic!("kuna: unstructured goto to label_101e5212c");
          }
          a2 -= 8;
          a1 = v8;
          v6 = v8;
          if !(a2 != 0) {
            break;
          }
        }
      }
    }
    else {
      v6 = a1;
      loop {
        v8 = &mut v6[1];
        v7 = *v6 as *mut i64;
        if (v7[0xe] == v3 as u64 && (v4 = v7[0xd], memcmp((v4 + 0x10) as *mut (),(a3 as i64 + 0x39) as *mut (),v3 as u64) == 0)) {
          /* kuna: unstructured goto to label_101e5212c */ panic!("kuna: unstructured goto to label_101e5212c");
        }
        a2 -= 8;
        a1 = v8;
        v6 = v8;
        if !(a2 != 0) {
          break;
        }
      }
    }
  }
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a3); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101e52180; symbol: __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE7compactB19_
// Demangled: <language_models_cloud::CloudModelProvider<delta_app::cloud_session::LlmTokenProvider>>::compact
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE7compactB19_(mut a0: *mut (), mut a1: i64, mut a2: *mut [u8; 16], mut a3: *mut ()) -> [u8; 16]
{
  let mut v1: [u8; 16]; // q0 | stack - 0x3ef | stack - 0x3f0 | stack - 0x690 | stack - 0xc8
  let mut v2: [u8; 16]; // q0 | stack - 0x220 | stack - 0x378 | stack - 0x380 | stack - 0x4f8 | stack - 0x500
  let mut v3: [u8; 16]; // q0 | stack - 0xd0 | stack - 0xd8
  let mut v4: *mut *const (); // pc
  let mut v5: i64; // d0 | stack - 0x678 | x8
  let mut v6: i64; // d0 | d1 | stack - 0x320 | stack - 0x420 | x1
  let mut v7: i64; // q0 | stack - 0x420 | stack - 0x4b8 | x8
  let mut v8: i64; // d0 | q0 | q1 | stack - 0x308 | stack - 0x408 | stack - 0x488 | stack - 0x568 | x1 | x8
  let mut v9: i64; // q1 | stack - 0x488 | x8
  let mut v10: *mut i64; // stack - 0x608 | x0 | x21 | x25 | x8
  let mut v11: *mut i64; // stack - 0x670 | stack - 0x680 | x24 | x8
  let mut v12: i64; // q0 | stack - 0x338 | stack - 0x420 | stack - 0x598 | stack - 0x70 | x8
  let mut v13: i64; // d0 | stack - 0x240 | stack - 0x3a0 | stack - 0xd8 | x8
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x238 | stack - 0x240 | stack - 0x398 | stack - 0x3a0 | stack - 0x520 | x20 | x8
  let mut v15: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x1095f8e18 | ram 0x1095f8e20 | stack - 0x398 | stack - 0x3a0 | stack - 0x5f8 | stack - 0x600 | stack - 0xd0 | stack - 0xd8 | w8 | x8
  let mut v16: u8; // stack - 0x3c0 | stack - 0x3f0 | w8
  let mut v17: u8; // stack - 0x3f0 | w8
  let mut v18: *mut i64; // q0 | ram 0x1095f8e80 | stack - 0x3e8 | x0 | x8
  let mut v19: i64; // d0 | stack - 0x3a0 | stack - 0xd8 | x0 | x21 | x8
  let mut v20: i64; // d0 | q0 | q1 | stack - 0x308 | stack - 0x408 | stack - 0x568 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0x520
  let mut v22: i64; // q0 | stack - 0x398 | stack - 0xd0 | x0
  let mut v23: u8; // stack - 0x51
  let mut v24: i64; // stack - 0x420 | stack - 0xb8 | tmp_ldxn | x25 | x8
  let mut v25: *mut i64; // x0 | x19 | x9
  let mut v26: *mut i64; // stack - 0x608 | x0 | x21 | x25
  let mut v27: u64; // stack - 0x3f0 | x0 | x1 | x21 | x22
  let mut v28: [u8; 16]; // x1:x0 | x21
  let mut v29: *mut u64; // x8
  let mut v30: u8; // w22
  let mut v31: i64; // x22
  let mut v32: i64; // x21 | x24
  let mut v33: *mut i64; // x24
  let mut v34: i64; // q0 | q1 | stack - 0x238 | stack - 0x398 | stack - 0x3d0 | stack - 0x408 | stack - 0x488 | stack - 0xd8 | tmp_ldxn | x0 | x20 | x21 | x25 | x8
  let mut v35: i64; // d0 | stack - 0x690
  let mut v36: i64; // q0 | stack - 0x688
  let mut v37: *mut i64; // q0 | stack - 0x670 | x24
  let mut v38: i64; // d1 | stack - 0x668
  let mut v39: i64; // q1 | stack - 0x660
  let mut v40: i64; // d1 | stack - 0x658
  let mut v41: i64; // q1 | stack - 0x650
  let mut v42: [u8; 16]; // q0 | stack - 0x648
  let mut v43: i64; // d0 | stack - 0x638
  let mut v44: i64; // q0 | stack - 0x630
  let mut v45: i64; // d1 | stack - 0x628
  let mut v46: i64; // q1 | stack - 0x620
  let mut v47: i64; // d0 | stack - 0x618
  let mut v48: i64; // q0 | stack - 0x610
  let mut v49: [u8; 16]; // d0 | q0 | q1 | ram 0x1095f8e28 | stack - 0x5f0 | stack - 0xc8 | x10
  let mut v50: i64; // d0 | stack - 0x380 | stack - 0x5e0 | stack - 0xb8
  let mut v51: i64; // q0 | stack - 0x378 | stack - 0x5d8 | stack - 0xb0
  let mut v52: i64; // d1 | stack - 0x370 | stack - 0x5d0 | stack - 0xa8
  let mut v53: i64; // q1 | stack - 0x368 | stack - 0x5c8 | stack - 0xa0
  let mut v54: i64; // d0 | d1 | stack - 0x360 | stack - 0x5c0 | stack - 0x98
  let mut v55: i64; // q0 | q1 | stack - 0x358 | stack - 0x5b8 | stack - 0x90
  let mut v56: i64; // d0 | d1 | stack - 0x350 | stack - 0x5b0 | stack - 0x88
  let mut v57: i64; // q0 | q1 | stack - 0x348 | stack - 0x5a8 | stack - 0x80
  let mut v58: i64; // d0 | stack - 0x340 | stack - 0x5a0 | stack - 0x78
  let mut v59: i64; // d1 | stack - 0x330 | stack - 0x590 | stack - 0x68
  let mut v60: i64; // q1 | stack - 0x328 | stack - 0x588 | stack - 0x60
  let mut v61: i64; // d0 | d1 | stack - 0x320 | stack - 0x420 | stack - 0x580
  let mut v62: i64; // q0 | q1 | stack - 0x318 | stack - 0x418 | stack - 0x578
  let mut v63: i64; // d0 | d1 | stack - 0x310 | stack - 0x410 | stack - 0x570 | x8
  let mut v64: i64; // d0 | q0 | stack - 0x300 | stack - 0x400 | stack - 0x560
  let mut v65: i64; // q0 | stack - 0x2f8 | stack - 0x3f8 | stack - 0x558 | x8
  let mut v66: i64; // d1 | stack - 0x2f0 | stack - 0x550
  let mut v67: *mut i64; // q1 | stack - 0x2e8 | stack - 0x3b8 | stack - 0x548
  let mut v68: i64; // d0 | stack - 0x2e0 | stack - 0x3b0 | stack - 0x540 | x8
  let mut v69: u64; // q0 | stack - 0x538
  let mut v70: u64; // stack - 0x530 | x8
  let mut v71: [u8; 16]; // q1 | stack - 0x510
  let mut v72: u64; // d0 | stack - 0x500
  let mut v73: u64; // q0 | stack - 0x4f8
  let mut v74: u64; // d1 | stack - 0x210 | stack - 0x4f0
  let mut v75: u64; // q1 | stack - 0x208 | stack - 0x4e8
  let mut v76: i64; // d0 | stack - 0x4e0
  let mut v77: i64; // q0 | stack - 0x4d8
  let mut v78: i64; // d1 | stack - 0x4d0
  let mut v79: i64; // q1 | stack - 0x4c8
  let mut v80: i64; // d0 | stack - 0x4c0
  let mut v81: i64; // d1 | stack - 0x4b0
  let mut v82: i64; // q1 | stack - 0x4a8
  let mut v83: u64; // d0 | stack - 0x4a0
  let mut v84: u64; // q0 | stack - 0x498
  let mut v85: i64; // d1 | stack - 0x490
  let mut v86: i64; // d0 | stack - 0x480
  let mut v87: i64; // q0 | stack - 0x478
  let mut v88: u64; // d1 | stack - 0x470
  let mut v89: u64; // q1 | stack - 0x468
  let mut v90: i64; // d0 | stack - 0x460
  let mut v91: u64; // q0 | stack - 0x458
  let mut v92: u64; // d1 | stack - 0x450 | x8
  let mut v93: u64; // q1 | stack - 0x448
  let mut v94: u64; // d0 | stack - 0x440
  let mut v95: u64; // q0 | stack - 0x438
  let mut v96: u8; // stack - 0x430
  let mut v97: [u8; 7]; // stack - 0x42f
  let mut v98: i64; // q0 | q1 | stack - 0x318 | stack - 0x418
  let mut v99: i64; // d0 | stack - 0x310 | stack - 0x410 | x8
  let mut v100: i64; // d0 | q0 | stack - 0x300 | stack - 0x400
  let mut v101: i64; // q0 | stack - 0x2f8 | stack - 0x3f8 | x8
  let mut v102: [u8; 7]; // stack - 0x3ef
  let mut v103: i64; // d0 | d1 | ram 0x1095f8e88 | stack - 0x3e0 | stack - 0x690 | x8
  let mut v104: i64; // q0 | q1 | stack - 0x3d8 | stack - 0x688
  let mut v105: i64; // stack - 0x3d0 | x25 | x8
  let mut v106: [u8; 7]; // stack - 0x3bf | stack - 0x3ef
  let mut v107: *mut i64; // q0 | q1 | stack - 0x2e8 | stack - 0x3b8 | stack - 0x3e8 | x8
  let mut v108: i64; // stack - 0x2e0 | stack - 0x3b0 | stack - 0x3e0 | x8
  let mut v109: i64; // q0 | stack - 0x238 | stack - 0x398 | stack - 0xd0 | x20
  let mut v110: u64; // d1 | stack - 0x230 | stack - 0x390 | stack - 0xc8
  let mut v111: u64; // q1 | stack - 0x228 | stack - 0x388 | stack - 0xc0
  let mut v112: i64; // d0 | stack - 0x380 | stack - 0xb8
  let mut v113: i64; // q0 | stack - 0x378 | stack - 0xb0
  let mut v114: i64; // d1 | stack - 0x370 | stack - 0xa8
  let mut v115: i64; // q1 | stack - 0x368 | stack - 0xa0
  let mut v116: i64; // d0 | d1 | stack - 0x360 | stack - 0x98
  let mut v117: i64; // q0 | q1 | stack - 0x358 | stack - 0x90
  let mut v118: i64; // d0 | d1 | stack - 0x350 | stack - 0x88
  let mut v119: i64; // q0 | q1 | stack - 0x348 | stack - 0x80
  let mut v120: i64; // d0 | stack - 0x340 | stack - 0x78
  let mut v121: i64; // q0 | stack - 0x338 | stack - 0x70
  let mut v122: i64; // d1 | stack - 0x330 | stack - 0x68
  let mut v123: i64; // q1 | stack - 0x328 | stack - 0x60
  let mut v124: [u8; 16]; // d0 | d1 | q0 | q1 | q2 | stack - 0x318 | stack - 0x320 | stack - 0x418 | stack - 0x420
  let mut v125: i64; // d0 | d1 | stack - 0x310 | stack - 0x410 | x8
  let mut v126: i64; // d0 | q0 | q1 | stack - 0x308 | stack - 0x408
  let mut v127: i64; // d0 | q0 | stack - 0x300 | stack - 0x400
  let mut v128: i64; // q0 | stack - 0x2f8 | stack - 0x3f8 | x8
  let mut v129: [u8; 16]; // d1 | q0 | q1 | stack - 0x2f0 | stack - 0x550
  let mut v130: i64; // d0 | stack - 0x2e0 | stack - 0x3b0 | x8
  let mut v131: u64; // q0 | stack - 0x2d8
  let mut v132: u64; // d1 | stack - 0x2d0
  let mut v133: u64; // q1 | stack - 0x2c8
  let mut v134: u64; // d0 | stack - 0x2c0
  let mut v135: u64; // q0 | stack - 0x2b8
  let mut v136: u64; // stack - 0x2b0 | x8
  let mut v137: [u8; 16]; // d1 | q1 | stack - 0x228 | stack - 0x230 | stack - 0x388 | stack - 0x390 | stack - 0x510
  let mut v138: [u8; 16]; // d1 | q1 | stack - 0x208 | stack - 0x210 | stack - 0x368 | stack - 0x370 | stack - 0x4e8 | stack - 0x4f0
  let mut v139: i64; // d0 | stack - 0x200 | stack - 0x360 | stack - 0x4e0
  let mut v140: i64; // q0 | stack - 0x1f8 | stack - 0x358 | stack - 0x4d8
  let mut v141: i64; // d1 | stack - 0x1f0 | stack - 0x350 | stack - 0x4d0
  let mut v142: i64; // q1 | stack - 0x1e8 | stack - 0x348 | stack - 0x4c8
  let mut v143: i64; // d0 | stack - 0x1e0 | stack - 0x340 | stack - 0x4c0
  let mut v144: i64; // q0 | stack - 0x1d8 | stack - 0x338 | stack - 0x4b8
  let mut v145: i64; // d1 | stack - 0x1d0 | stack - 0x330 | stack - 0x4b0
  let mut v146: i64; // q1 | stack - 0x1c8 | stack - 0x328 | stack - 0x4a8
  let mut v147: u64; // d0 | stack - 0x1c0 | stack - 0x320 | stack - 0x4a0
  let mut v148: u64; // q0 | stack - 0x1b8 | stack - 0x318 | stack - 0x498
  let mut v149: i64; // d1 | stack - 0x1b0 | stack - 0x310 | stack - 0x490
  let mut v150: i64; // q1 | stack - 0x1a8 | stack - 0x308 | stack - 0x488
  let mut v151: i64; // d0 | stack - 0x1a0 | stack - 0x300 | stack - 0x480
  let mut v152: i64; // q0 | stack - 0x198 | stack - 0x2f8 | stack - 0x478
  let mut v153: u64; // d1 | stack - 0x190 | stack - 0x2f0 | stack - 0x470
  let mut v154: u64; // q1 | stack - 0x188 | stack - 0x2e8 | stack - 0x468
  let mut v155: i64; // d0 | stack - 0x180 | stack - 0x2e0 | stack - 0x460
  let mut v156: u64; // q0 | stack - 0x178 | stack - 0x2d8 | stack - 0x458
  let mut v157: u64; // d1 | stack - 0x170 | stack - 0x2d0 | stack - 0x450 | x10 | x8
  let mut v158: u64; // q1 | stack - 0x168 | stack - 0x2c8 | stack - 0x448
  let mut v159: u64; // d0 | stack - 0x160 | stack - 0x2c0 | stack - 0x440
  let mut v160: u64; // q0 | stack - 0x158 | stack - 0x2b8 | stack - 0x438
  let mut v161: u64; // stack - 0x150 | stack - 0x2b0 | x8
  let mut v162: i64; // d0 | stack - 0x148 | stack - 0x420
  let mut v163: i64; // q0 | stack - 0x140 | stack - 0x418
  let mut v164: i64; // stack - 0x138 | stack - 0x410 | x8
  let mut v165: i64; // d0 | stack - 0x130 | stack - 0x408
  let mut v166: i64; // q0 | stack - 0x128 | stack - 0x400
  let mut v167: i64; // stack - 0x120 | stack - 0x3f8 | x8
  let mut v168: [u8; 16]; // d1 | q0 | q1 | stack - 0x388 | stack - 0x390 | stack - 0x690 | stack - 0xc8
  let mut v169: i64; // d0 | stack - 0x380 | stack - 0xb8 | x25 | x8
  let mut v170: i64; // q0 | stack - 0x378 | stack - 0xb0
  let mut v171: i64; // d1 | stack - 0x370 | stack - 0xa8
  let mut v172: i64; // q1 | stack - 0x368 | stack - 0xa0
  let mut v173: i64; // d0 | d1 | stack - 0x360 | stack - 0x98
  let mut v174: i64; // q0 | q1 | stack - 0x358 | stack - 0x90
  let mut v175: i64; // d0 | d1 | stack - 0x350 | stack - 0x88
  let mut v176: i64; // q0 | q1 | stack - 0x348 | stack - 0x80
  let mut v177: i64; // d0 | stack - 0x340 | stack - 0x78
  let mut v178: i64; // q0 | stack - 0x338 | stack - 0x70
  let mut v179: i64; // d1 | stack - 0x330 | stack - 0x68
  let mut v180: i64; // q1 | stack - 0x328 | stack - 0x60
  
  __RNvMs2_CsdzX1M7stki_21language_models_cloudINtB5_18CloudModelProviderNtNtCsf6Ugp14WWaS_9delta_app13cloud_session16LlmTokenProviderE6configB19_(&mut v5,*((a0 as i64 + 8) as *mut u64),*((a0 as i64 + 0x10) as *mut u64),a1);
  if v5 != -1 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut i64;
    if v25 != core::ptr::null_mut__ {
      v25[8] = v43;
      v25[9] = v44;
      v25[10] = v45;
      v25[0xb] = v46;
      v25[0xc] = v47;
      v25[0xd] = v48;
      *v25 = v5;
      v25[1] = v37 as i64;
      v25[2] = v38;
      v25[3] = v39;
      v25[4] = v40;
      v25[5] = v41;
      *(&mut v25[6] as *mut [u8; 16]) = v42._0_16_;
      v27 = 0x1095f9630;
      *(&mut v25[0xe] as *mut u8) = 0;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request20LanguageModelRequestECsf6Ugp14WWaS_9delta_app(a2); // return-dupe
      v28._8_8_ = v27; // return-dupe
      v28._0_8_ = v25 as u64;
      return v28._0_16_;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
// label_101e52c24:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,1);
// label_101e52c30:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_101e52c3c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd30);
// label_101e52c48:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107de0073,0x37,&mut v23,0x1095f9300,0x1095f9ba0);
  }
  else {
    v11 = v37;
    v26 = __RNvMNtCs275vtTs9oZI_19language_model_core12rate_limiterNtB2_17ModelRateLimiters9for_model(a0 as i64 + 0x78,a1 + 0x38) as *mut i64;
    v10 = v26;
    __RNvCsdzX1M7stki_21language_models_cloud23requires_data_retention(&mut v37[2]);
    if (2 <= *((v37 as i64 + 0x92) as *mut u8) || (*((v37 as i64 + 0x8e) as *mut u8) & 1 == 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1) as *mut i64;
      if v25 != core::ptr::null_mut__ {
        *(v25 as *mut u8) = 0;
        v34 = *v26;
        *v26 = v34 + -1;
        LORelease();
        if v34 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCskT9NhmSTls3_10async_lock9semaphore9SemaphoreE9drop_slowBK_(&mut v10);
        }
        v34 = *v11;
        *v11 = v34 + -1;
        LORelease();
        if v34 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6RTsA9wDec9_16cloud_llm_client13LanguageModelE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v11);
        }
        v27 = 0x1095f9610;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request20LanguageModelRequestECsf6Ugp14WWaS_9delta_app(a2);
        v28._8_8_ = v27;
        v28._0_8_ = v25 as u64;
        return v28._0_16_;
      }
      /* kuna: unstructured goto to label_101e52c24 */ panic!("kuna: unstructured goto to label_101e52c24");
    }
    if *((v37 as i64 + 0x92) as *mut u8) != 0 {
      v86 = *(a2[10] as *mut i64);
      v87 = *(&mut a2[10][8] as *mut i64);
      v88 = *(a2[0xb] as *mut u64);
      v89 = *(&mut a2[0xb][8] as *mut u64);
      v90 = *(a2[0xc] as *mut i64);
      v91 = *(&mut a2[0xc][8] as *mut u64);
      v92 = *(a2[0xd] as *mut u64);
      v80 = *(a2[6] as *mut i64);
      v7 = *(&mut a2[6][8] as *mut i64);
      v81 = *(a2[7] as *mut i64);
      v82 = *(&mut a2[7][8] as *mut i64);
      v83 = *(a2[8] as *mut u64);
      v84 = *(&mut a2[8][8] as *mut u64);
      v85 = *(a2[9] as *mut i64);
      v34 = *(&mut a2[9][8] as *mut i64);
      v72 = *(a2[2] as *mut u64);
      v73 = *(&mut a2[2][8] as *mut u64);
      v74 = *(a2[3] as *mut u64);
      v75 = *(&mut a2[3][8] as *mut u64);
      v76 = *(a2[4] as *mut i64);
      v77 = *(&mut a2[4][8] as *mut i64);
      v78 = *(a2[5] as *mut i64);
      v79 = *(&mut a2[5][8] as *mut i64);
      v21._0_16_ = *a2;
      v71._0_16_ = a2[1];
      v9 = v34;
      if v7 != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,&mut v7);
        v34 = v9;
        v24 = v6;
        if v9 == -1 {
          /* kuna: unstructured goto to label_101e52428 */ panic!("kuna: unstructured goto to label_101e52428");
        }
// label_101e522c8:
        v6 = v24;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut v9);
        if *((a0 as i64 + 0x40) as *mut i64) == 0 {
          /* kuna: unstructured goto to label_101e52438 */ panic!("kuna: unstructured goto to label_101e52438");
        }
// label_101e522e4:
        v1._0_16_ = *((a0 as i64 + 0x50) as *mut [u8; 16]);
        v34 = *((a0 as i64 + 0x60) as *mut i64);
        v27 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0 as i64 + 0x40);
        v18 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0 as i64 + 0x48) as *mut i64;
        v35 = SUB168(v1._0_16_,0);
        v36 = SUB168(v1._0_16_,8);
        v103 = v35;
        v104 = v36;
        v102 = ((v27 as u64) >> 8) as [u8; 7];
        v17 = v27 as u8;
        v30 = *((v37 as i64 + 0x92) as *mut u8);
        v105 = v34;
        if 2 <= v30 {
          /* kuna: unstructured goto to label_101e5244c */ panic!("kuna: unstructured goto to label_101e5244c");
        }
// label_101e52320:
        if v30 != 0 { // branch-flip
          v29 = 0x1095f93a8 as *mut u64;
        }
        else {
          v29 = 0x1095f8ca8 as *mut u64;
        }
      }
      else {
        v6 = -1;
        v24 = -1;
        if v34 != -1 {
          /* kuna: unstructured goto to label_101e522c8 */ panic!("kuna: unstructured goto to label_101e522c8");
        }
// label_101e52428:
        v8 = v34;
        if *((a0 as i64 + 0x40) as *mut i64) != 0 {
          /* kuna: unstructured goto to label_101e522e4 */ panic!("kuna: unstructured goto to label_101e522e4");
        }
// label_101e52438:
        v102 = 0;
        v17 = 0;
        v30 = *((v37 as i64 + 0x92) as *mut u8);
        if v30 <= 1 {
          /* kuna: unstructured goto to label_101e52320 */ panic!("kuna: unstructured goto to label_101e52320");
        }
// label_101e5244c:
        if v30 != 2 { // branch-flip
          v29 = 0x1095f93d8 as *mut u64;
        }
        else {
          v29 = 0x1095f93c0 as *mut u64;
        }
      }
      v107 = v29[1] as *mut i64;
      v106 = ((*v29 as u64) >> 8) as [u8; 7];
      v16 = *v29 as u8;
      v108 = v29[2];
      if v37[9] != 0 {
        v34 = v37[9] * 0x28;
        v25 = (v37[8] + 0x18) as *mut i64;
        loop {
          if (*v25 == 4 && (*((v25[-1] + 0x10) as *mut i32) == 0x656e6f6e)) {
            break;
          }
          v25 = &mut v25[5];
          v34 -= 0x28;
          if !(v34 != 0) {
            break;
          }
        }
      }
      v15._8_8_ = dat_1095f8e20;
      v15._0_8_ = dat_1095f8e18;
      v49._0_8_ = dat_1095f8e28;
      v151 = *(a2[10] as *mut i64);
      v152 = *(&mut a2[10][8] as *mut i64);
      v153 = *(a2[0xb] as *mut u64);
      v154 = *(&mut a2[0xb][8] as *mut u64);
      v155 = *(a2[0xc] as *mut i64);
      v156 = *(&mut a2[0xc][8] as *mut u64);
      v157 = *(a2[0xd] as *mut u64);
      v143 = *(a2[6] as *mut i64);
      v144 = *(&mut a2[6][8] as *mut i64);
      v145 = *(a2[7] as *mut i64);
      v146 = *(&mut a2[7][8] as *mut i64);
      v147 = *(a2[8] as *mut u64);
      v148 = *(&mut a2[8][8] as *mut u64);
      v149 = *(a2[9] as *mut i64);
      v150 = *(&mut a2[9][8] as *mut i64);
      v2._0_16_ = a2[2];
      v138._0_16_ = a2[3];
      v139 = *(a2[4] as *mut i64);
      v140 = *(&mut a2[4][8] as *mut i64);
      v141 = *(a2[5] as *mut i64);
      v142 = *(&mut a2[5][8] as *mut i64);
      v14._0_16_ = *a2;
      v137._0_16_ = a2[1];
      __RNvNtCs6bkl8SmslFi_7open_ai10completion21into_open_ai_response(&mut v13,v14,v37[0xd] + 0x10,v37[0xe],*(&mut v37[0x12] as *mut u8),1,0);
      if v13 == 2 {
        v34 = v109;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
        if v25 != core::ptr::null_mut__ {
          *v25 = v34;
          *(&mut v25[1] as *mut u8) = 0;
          if 0x19 <= v15[0] {
            v34 = *(v15._8_8_ as *mut i64);
            *(v15._8_8_ as *mut i64) = v34 + -1;
            LORelease();
            if v34 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15 as u64 | 8);
            }
          }
          if 0x19 <= v16 {
            v34 = *v107;
            *v107 = v34 + -1;
            LORelease();
            if v34 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v16 as u64 | 8);
            }
          }
          if CONCAT71(v102,v17) != 0 {
            __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v17);
            __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v18);
          }
          if (v8 != -1 && (v8 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,v8,1);
          }
          if (v6 != -1 && (v6 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v6,1);
          }
          v27 = 0x1095f9410;
// label_101e52bd8:
          v34 = *v10;
          *v10 = v34 + -1;
          LORelease();
          if v34 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCskT9NhmSTls3_10async_lock9semaphore9SemaphoreE9drop_slowBK_(&mut v10);
          }
          v34 = *v11;
          *v11 = v34 + -1;
          LORelease();
          if v34 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6RTsA9wDec9_16cloud_llm_client13LanguageModelE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v11);
          }
          v28._8_8_ = v27;
          v28._0_8_ = v25 as u64;
          return v28._0_16_;
        }
        /* kuna: unstructured goto to label_101e52c30 */ panic!("kuna: unstructured goto to label_101e52c30");
      }
      memcpy(v14,&mut v13,0x160);
      __RNvMNtCs6bkl8SmslFi_7open_ai9responsesNtB2_7Request20into_compact_request(&mut v19,v14);
      v34 = **((a0 as i64 + 0x38) as *mut *mut i64);
      **((a0 as i64 + 0x38) as *mut *mut i64) = v34 + 1;
      if v34 < 0 {
        v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const (); // jump-as-call, return-dupe
        return (*v4)();
      }
      v34 = *((a0 as i64 + 0x38) as *mut i64);
      v24 = **((a0 as i64 + 0x30) as *mut *mut i64);
      **((a0 as i64 + 0x30) as *mut *mut i64) = v24 + 1;
      if v24 < 0 {
        v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
        return (*v4)();
      }
      v32 = *((a0 as i64 + 0x30) as *mut i64);
      v124._8_8_ = v98;
      v124._0_8_ = v6;
      v125 = v99;
      v126 = v8;
      v127 = v100;
      v128 = v101;
      v116 = v173;
      v117 = v174;
      v118 = v175;
      v119 = v176;
      v120 = v177;
      v121 = v178;
      v122 = v179;
      v123 = v180;
      v13 = v19;
      v109 = v22;
      v110 = v168._0_8_;
      v111 = v168._8_8_;
      v112 = v169;
      v113 = v170;
      v114 = v171;
      v115 = v172;
      v130 = v108;
      v129._8_8_ = v107 as u64;
      v129._0_8_ = CONCAT71(v106,v16);
      v24 = *v26;
      *v26 = v24 + 1;
      if v24 < 0 {
        v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
        return (*v4)();
      }
      v64 = v100;
      v65 = v101;
      v67 = v107;
      v68 = v108;
      v58 = v177;
      v12 = v178;
      v59 = v179;
      v60 = v180;
      v61 = v6;
      v62 = v98;
      v63 = v99;
      v20 = v8;
      v50 = v169;
      v51 = v170;
      v52 = v171;
      v53 = v172;
      v54 = v173;
      v55 = v174;
      v56 = v175;
      v57 = v176;
      v15._8_8_ = v22;
      v15._0_8_ = v19;
      v49._0_16_ = v168._0_16_;
      v66 = CONCAT71(v106,v16);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd30,8) as *mut i64;
      if v25 != core::ptr::null_mut__ {
        v25[0x16] = v64;
        v25[0x17] = v65;
        v25[0x18] = v66;
        v25[0x19] = v67 as i64;
        v25[0xe] = v58;
        v25[0xf] = v12;
        v25[0x10] = v59;
        v25[0x11] = v60;
        v25[0x12] = v61;
        v25[0x13] = v62;
        v25[0x14] = v63;
        v25[0x15] = v20;
        v25[6] = v50;
        v25[7] = v51;
        v25[8] = v52;
        v25[9] = v53;
        v25[10] = v54;
        v25[0xb] = v55;
        v25[0xc] = v56;
        v25[0xd] = v57;
        v25[2] = v15._0_8_;
        v25[3] = v15._8_8_;
        v25[4] = v49._0_8_;
        v25[5] = v49._8_8_;
        v1._1_7_ = v102;
        v1[0] = v17;
        v1._8_8_ = v18 as u64;
        *(&mut v25[0x1d] as *mut [u8; 16]) = v1._0_16_;
        *v25 = v26 as i64;
        v25[1] = 0;
        v25[0x1a] = v68;
        v25[0x1b] = v34;
        v25[0x1c] = v32;
        v25[0x1f] = v103;
        v25[0x20] = v104;
        v25[0x21] = v105;
        *(&mut v25[0x22] as *mut u8) = v30;
        *((v25 as i64 + 0x111) as *mut u8) = 0;
        v27 = 0x1095f93f0;
        *((v25 as i64 + 0x6a1) as *mut u8) = 0;
        /* kuna: unstructured goto to label_101e52bd8 */ panic!("kuna: unstructured goto to label_101e52bd8");
      }
      /* kuna: unstructured goto to label_101e52c3c */ panic!("kuna: unstructured goto to label_101e52c3c");
    }
    v64 = *(a2[10] as *mut i64);
    v65 = *(&mut a2[10][8] as *mut i64);
    v66 = *(a2[0xb] as *mut i64);
    v67 = *(&mut a2[0xb][8] as *mut *mut i64);
    v68 = *(a2[0xc] as *mut i64);
    v69 = *(&mut a2[0xc][8] as *mut u64);
    v70 = *(a2[0xd] as *mut u64);
    v58 = *(a2[6] as *mut i64);
    v12 = *(&mut a2[6][8] as *mut i64);
    v59 = *(a2[7] as *mut i64);
    v60 = *(&mut a2[7][8] as *mut i64);
    v61 = *(a2[8] as *mut i64);
    v62 = *(&mut a2[8][8] as *mut i64);
    v63 = *(a2[9] as *mut i64);
    v20 = *(&mut a2[9][8] as *mut i64);
    v50 = *(a2[2] as *mut i64);
    v51 = *(&mut a2[2][8] as *mut i64);
    v52 = *(a2[3] as *mut i64);
    v53 = *(&mut a2[3][8] as *mut i64);
    v54 = *(a2[4] as *mut i64);
    v55 = *(&mut a2[4][8] as *mut i64);
    v56 = *(a2[5] as *mut i64);
    v57 = *(&mut a2[5][8] as *mut i64);
    v15._0_16_ = *a2;
    v49._0_16_ = a2[1];
    if v12 != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,&mut v12);
    }
    else {
      v6 = -1;
    }
    if v20 != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut v20);
    }
    else {
      v8 = v20;
    }
    if *((a0 as i64 + 0x40) as *mut i64) != 0 { // branch-flip
      v1._0_16_ = *((a0 as i64 + 0x50) as *mut [u8; 16]);
      v24 = *((a0 as i64 + 0x60) as *mut i64);
      v34 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((a0 as i64 + 0x40) as *mut i64);
      v22 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0 as i64 + 0x48);
      v168._0_16_ = v1._0_16_;
      v169 = v24;
    }
    else {
      v34 = 0;
    }
    v102 = 0;
    v17 = 0;
    v18 = 0x1 as *mut i64;
    v103 = 0;
    v137._0_8_ = 0x60000020;
    v14._8_8_ = 0x1095f9b70;
    v14._0_8_ = &mut v17 as u64;
    v19 = v34;
    if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v37[0xd],v14) != 0 {
      /* kuna: unstructured goto to label_101e52c48 */ panic!("kuna: unstructured goto to label_101e52c48");
    }
    v106 = v102;
    v16 = v17;
    v107 = v18;
    v108 = v103;
    v102 = ((dat_1095f8e78 as u64) >> 8) as [u8; 7];
    v17 = dat_1095f8e78 as u8;
    v18 = dat_1095f8e80;
    v103 = dat_1095f8e88;
    v151 = *(a2[10] as *mut i64);
    v152 = *(&mut a2[10][8] as *mut i64);
    v153 = *(a2[0xb] as *mut u64);
    v154 = *(&mut a2[0xb][8] as *mut u64);
    v155 = *(a2[0xc] as *mut i64);
    v156 = *(&mut a2[0xc][8] as *mut u64);
    v157 = *(a2[0xd] as *mut u64);
    v143 = *(a2[6] as *mut i64);
    v144 = *(&mut a2[6][8] as *mut i64);
    v145 = *(a2[7] as *mut i64);
    v146 = *(&mut a2[7][8] as *mut i64);
    v147 = *(a2[8] as *mut u64);
    v148 = *(&mut a2[8][8] as *mut u64);
    v149 = *(a2[9] as *mut i64);
    v150 = *(&mut a2[9][8] as *mut i64);
    v2._0_16_ = a2[2];
    v138._0_16_ = a2[3];
    v139 = *(a2[4] as *mut i64);
    v140 = *(&mut a2[4][8] as *mut i64);
    v141 = *(a2[5] as *mut i64);
    v142 = *(&mut a2[5][8] as *mut i64);
    v14._0_16_ = *a2;
    v137._0_16_ = a2[1];
    __RNvNtCs7j3tK6xlNDT_9anthropic10completion14into_anthropic(&mut v13,v14,&mut v16,v37[0x10],2);
    if v13 == -1 {
      v34 = v109;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v25 != core::ptr::null_mut__ {
        *v25 = v34;
        *(&mut v25[1] as *mut u8) = 0;
        if 0x19 <= v17 {
          v34 = *v18;
          *v18 = v34 + -1;
          LORelease();
          if v34 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v17 as u64 | 8);
          }
        }
        if v19 != 0 {
          __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v19);
          __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v22);
        }
        if (v8 != -1 && (v8 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,v8,1);
        }
        if (v6 != -1 && (v6 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v6,1);
        }
        v27 = 0x1095f9450;
        /* kuna: unstructured goto to label_101e52bd8 */ panic!("kuna: unstructured goto to label_101e52bd8");
      }
      /* kuna: unstructured goto to label_101e52c30 */ panic!("kuna: unstructured goto to label_101e52c30");
    }
    v155 = v130;
    v156 = v131;
    v157 = v132;
    v158 = v133;
    v159 = v134;
    v160 = v135;
    v161 = v136;
    v147 = v124._0_8_;
    v148 = v124._8_8_;
    v149 = v125;
    v150 = v126;
    v151 = v127;
    v152 = v128;
    v153 = v129._0_8_;
    v154 = v129._8_8_;
    v139 = v116;
    v140 = v117;
    v141 = v118;
    v142 = v119;
    v143 = v120;
    v144 = v121;
    v145 = v122;
    v146 = v123;
    v14._8_8_ = v109;
    v14._0_8_ = v13;
    v137._8_8_ = v111;
    v137._0_8_ = v110;
    v2._8_8_ = v113;
    v2._0_8_ = v112;
    v138._8_8_ = v115;
    v138._0_8_ = v114;
    __RNvMs2_Cs7j3tK6xlNDT_9anthropicNtB5_7Request20into_compact_request(v21,v14);
    if 0x19 <= v17 {
      v34 = *v18;
      *v18 = v34 + -1;
      LORelease();
      if v34 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v17 as u64 | 8);
      }
    }
    v26 = v10;
    if *((v37 as i64 + 0x8d) as *mut u8) & 1 == 0 {
      v96 = 2;
    }
    v34 = **((a0 as i64 + 0x38) as *mut *mut i64);
    **((a0 as i64 + 0x38) as *mut *mut i64) = v34 + 1;
    if v34 < 0 {
      v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
      return (*v4)();
    }
    v34 = *((a0 as i64 + 0x38) as *mut i64);
    v24 = **((a0 as i64 + 0x30) as *mut *mut i64);
    **((a0 as i64 + 0x30) as *mut *mut i64) = v24 + 1;
    if v24 < 0 {
      v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
      return (*v4)();
    }
    v32 = *((a0 as i64 + 0x30) as *mut i64);
    v33 = *((a3 as i64 + 0x278) as *mut *mut i64);
    v24 = *v33;
    *v33 = v24 + 1;
    if v24 < 0 {
      v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
      return (*v4)();
    }
    v1._0_16_ = *((a3 as i64 + 0x280) as *mut [u8; 16]);
    v24 = **((a3 as i64 + 0x288) as *mut *mut i64);
    **((a3 as i64 + 0x288) as *mut *mut i64) = v24 + 1;
    if v24 < 0 {
      v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
      return (*v4)();
    }
    v31 = *((a3 as i64 + 0x290) as *mut i64);
    v162 = v6;
    v163 = v98;
    v164 = v99;
    v165 = v8;
    v166 = v100;
    v167 = v101;
    v155 = v90;
    v156 = v91;
    v157 = v92;
    v158 = v93;
    v159 = v94;
    v160 = v95;
    v161 = CONCAT71(v97,v96);
    v147 = v83;
    v148 = v84;
    v149 = v85;
    v150 = v9;
    v151 = v86;
    v152 = v87;
    v153 = v88;
    v154 = v89;
    v139 = v76;
    v140 = v77;
    v141 = v78;
    v142 = v79;
    v143 = v80;
    v144 = v7;
    v145 = v81;
    v146 = v82;
    v14._0_16_ = v21._0_16_;
    v137._0_16_ = v71._0_16_;
    v2._8_8_ = v73;
    v2._0_8_ = v72;
    v138._8_8_ = v75;
    v138._0_8_ = v74;
    v24 = *v10;
    *v10 = v24 + 1;
    if v24 < 0 {
      v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
      return (*v4)();
    }
    memcpy(&mut v13,v14,0x128);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe30,8) as *mut i64;
    if v25 != core::ptr::null_mut__ {
      *v25 = v26 as i64;
      v25[1] = 0;
      memcpy(&mut v25[2],&mut v13,0x128);
      v25[0x27] = v34;
      v25[0x28] = v32;
      v25[0x29] = v33 as i64;
      v35 = SUB168(v1._0_16_,0);
      v36 = SUB168(v1._0_16_,8);
      v25[0x2a] = v35;
      v25[0x2b] = v36;
      v25[0x2c] = v31;
      v3._8_8_ = v22;
      v3._0_8_ = v19;
      *(&mut v25[0x2d] as *mut [u8; 16]) = v3._0_16_;
      v25[0x2f] = v168._0_8_;
      v25[0x30] = v168._8_8_;
      v25[0x31] = v169;
      *(&mut v25[0x32] as *mut u8) = 0;
      v27 = 0x1095f9430;
      *((v25 as i64 + 0x721) as *mut u8) = 0;
      /* kuna: unstructured goto to label_101e52bd8 */ panic!("kuna: unstructured goto to label_101e52bd8");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe30);
  v4 = SoftwareBreakpoint(1,0x101e52c7c) as *mut *const ();
  return (*v4)();
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e97ae4; symbol: __RNvCsdzX1M7stki_21language_models_cloud14language_model
// Demangled: language_models_cloud::language_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud14language_model(mut a0: *mut u64, mut a1: *mut ()) // return-dupe
{
  let mut v1: u8; // w27
  let mut v2: u8; // w26 | w9
  let mut v3: u8; // stack - 0x274 | w14 | w8
  let mut v4: u8; // stack - 0x28c | w9
  let mut v5: u8; // stack - 0x290 | w11 | w8
  let mut v6: u8; // stack - 0x298 | w14 | w9
  let mut v7: u8; // stack - 0x29c | w15 | w8
  let mut v8: u8; // stack - 0x2a0 | w14 | w8
  let mut v9: u8; // w28
  let mut v10: u8; // w11
  let mut v11: u8; // stack - 0x210 | stack - 0x278 | w13 | w8
  let mut v12: u64; // d0 | d2 | stack - 0x178 | stack - 0x90 | x1
  let mut v13: u8; // stack - 0x210 | stack - 0x278 | w8
  let mut v14: u64; // d2 | stack - 0x1d8 | stack - 0xd8
  let mut v15: [u8; 16]; // d2 | q0 | q2 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x88 | stack - 0x90 | stack - 0xc0
  let mut v16: i64; // stack - 0xa8 | x1
  let mut v17: *mut *const (); // stack - 0x118 | x8
  let mut v18: [u8; 17]; // stack - 0x71
  let mut v19: bool; // stack - 0x2b4 | tmpzr | w8 | w9 | zr
  let mut v20: bool; // stack - 0x294 | tmpzr | w13 | w8 | zr
  let mut v21: i32; // w8
  let mut v22: i32; // w8
  let mut v23: *mut [u8; 16]; // x8
  let mut v24: u64; // stack - 0x240 | x13 | x8
  let mut v25: u64; // x8
  let mut v26: u64; // stack - 0xf0 | stack - 0xf8 | x21 | x23
  let mut v27: i64; // ram 0x1099fcbc0 | tmp_ldxn | x24 | x8 | x9
  let mut v28: u64; // x25 | x9
  let mut v29: [u8; 16]; // q0 | stack - 0x250
  let mut v30: [u8; 16]; // x1:x0
  let mut v31: *mut u8; // stack - 0x288 | x14 | x8
  let mut v32: u64; // d0 | ram 0x109781308 | ram 0x109781320 | ram 0x109781338 | ram 0x109781350 | stack - 0x270
  let mut v33: u64; // q0 | ram 0x109781310 | ram 0x109781328 | ram 0x109781340 | ram 0x109781358 | stack - 0x268
  let mut v34: u64; // ram 0x109781318 | ram 0x109781330 | ram 0x109781348 | ram 0x109781360 | stack - 0x260 | x13 | x8
  let mut v35: u64; // d0 | stack - 0x250
  let mut v36: u64; // q0 | stack - 0x248
  let mut v37: u64; // d0 | stack - 0x230
  let mut v38: [u8; 7]; // stack - 0x228
  let mut v39: u8; // stack - 0x200 | stack - 0x221
  let mut v40: [u8; 7]; // stack - 0x1ff | stack - 0x220
  let mut v41: [u8; 7]; // stack - 0x20f
  let mut v42: *mut *const (); // stack - 0x208
  let mut v43: u8; // stack - 0x200
  let mut v44: [u8; 7]; // stack - 0x1ff
  let mut v45: u64; // stack - 0x1f0
  let mut v46: u64; // q0 | stack - 0x1e8
  let mut v47: u64; // stack - 0x1e0 | x17
  let mut v48: u64; // d2 | stack - 0x1c0 | stack - 0xc0
  let mut v49: u64; // q2 | stack - 0x1b8 | stack - 0xb8
  let mut v50: u64; // stack - 0x1b0 | stack - 0xb0 | x15 | x16
  let mut v51: u64; // d0 | ram 0x1097813c8 | stack - 0x1a8
  let mut v52: u64; // q0 | ram 0x1097813d0 | stack - 0x1a0
  let mut v53: u64; // ram 0x1097813d8 | stack - 0x198 | x14
  let mut v54: [u8; 16]; // q1 | ram 0x1097813e0 | stack - 0x190
  let mut v55: u64; // ram 0x1097813f0 | stack - 0x180 | x15
  let mut v56: u64; // d0 | d2 | stack - 0x178 | stack - 0x90
  let mut v57: u64; // q0 | q2 | stack - 0x170 | stack - 0x88
  let mut v58: u64; // stack - 0x168 | stack - 0x80 | x0
  let mut v59: u8; // stack - 0x160
  let mut v60: u8; // stack - 0x148
  let mut v61: u8; // stack - 0x130
  let mut v62: u64; // stack - 0x110
  let mut v63: u64; // stack - 0x108
  let mut v64: u64; // stack - 0xf0 | stack - 0xf8 | x21
  let mut v65: u64; // stack - 0xf0 | stack - 0xf8 | x21
  let mut v66: u32; // stack - 0xe8
  let mut v67: u8; // stack - 0xe4
  let mut v68: u64; // stack - 0xe3
  let mut v69: u16; // stack - 0xdb
  let mut v70: u64; // q2 | stack - 0x1d0 | stack - 0xd0
  let mut v71: u64; // stack - 0x1c8 | stack - 0xc8 | x16
  let mut v72: u64; // stack - 0x1b0 | stack - 0x80 | stack - 0xb0 | x15 | x16 | x8
  let mut v73: u64; // stack - 0xa0 | x20
  let mut v74: u64; // stack - 0x98 | x1
  let mut v75: u64; // q0 | q2 | stack - 0x170 | stack - 0x88 | x21
  let mut v76: u64; // stack - 0x168 | stack - 0x80 | x0 | x1 | x8
  
  v1 = *((a1 as i64 + 0x82) as *mut u8);
  if 2 <= v1 { // branch-flip
    if v1 != 2 { // branch-flip
      v32 = dat_109781350;
      v33 = dat_109781358;
      v34 = dat_109781360;
      v23 = 0x1097813b0 as *mut [u8; 16];
    }
    else {
      v32 = dat_109781338;
      v33 = dat_109781340;
      v34 = dat_109781348;
      v23 = 0x109781398 as *mut [u8; 16];
    }
  }
  else if v1 != 0 { // branch-flip
    v32 = dat_109781320;
    v33 = dat_109781328;
    v34 = dat_109781330;
    v23 = 0x109781380 as *mut [u8; 16];
  }
  else {
    v32 = dat_109781308;
    v33 = dat_109781310;
    v34 = dat_109781318;
    v23 = 0x109781368 as *mut [u8; 16];
  }
  v29 = *v23;
  v24 = *(v23[1] as *mut u64);
  v2 = *((a1 as i64 + 0x7e) as *mut u8);
  v3 = *((a1 as i64 + 0x78) as *mut u8);
  if (*((a1 as i64 + 0x81) as *mut u8) != 0x1 || (*((a1 as i64 + 0x40) as *mut i64) == -1)) {
    v13 = 0xff;
    v27 = *((a1 as i64 + 0x58) as *mut i64);
    v26 = *((a1 as i64 + 0x60) as *mut u64);
    if v26 > 0xd {
      /* kuna: unstructured goto to label_103e97c6c */ panic!("kuna: unstructured goto to label_103e97c6c");
    }
// label_103e97c48:
    v20 = 0;
    v31 = core::ptr::null_mut__;
    v11 = v13;
  }
  else {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(a1 as i64 + 0x40) as *mut i64);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,v75,v76);
    v38 = ((v42 as u64) >> 8) as [u8; 7];
    v37 = CONCAT17(v42 as u8,v41);
    v40 = v44;
    v39 = v43;
    if v12 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v12,1);
    }
    v27 = *((a1 as i64 + 0x58) as *mut i64);
    v26 = *((a1 as i64 + 0x60) as *mut u64);
    if 0xe > v26 {
      /* kuna: unstructured goto to label_103e97c48 */ panic!("kuna: unstructured goto to label_103e97c48");
    }
// label_103e97c6c:
    v25 = 0x636c617564652d66;
    v28 = (*((v27 + 0x10) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 + 0x10) as *mut u64) & 0xff00ff00ff00ff) << 8;
    v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
    v28 = v28 >> 0x20 | v28 << 0x20;
    if v28 != 0x636c617564652d66 { // branch-flip
// label_103e97cb4:
      v21 = -1;
      v22 = 1;
      if v25 < v28 {
        v22 = v21;
      }
    }
    else {
      v25 = 0x2d6661626c652d35;
      v28 = (*((v27 + 0x16) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 + 0x16) as *mut u64) & 0xff00ff00ff00ff) << 8;
      v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
      v28 = v28 >> 0x20 | v28 << 0x20;
      if v28 != 0x2d6661626c652d35 {
        /* kuna: unstructured goto to label_103e97cb4 */ panic!("kuna: unstructured goto to label_103e97cb4");
      }
      v22 = 0;
    }
    v20 = v22 == 0;
    v31 = _claude_opus_4_8zed_devZedpayment_required_to_use_this_language_model__please_upgrade_your_accountx_zed_expired_tokenx_zed_outdated_tokenZed_rejected_the_credentials_for_this_request_Not_signed_in_to_Zed_struct_CloudApiErrorstruct_CountResponseUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedfailed_to_acquire_an_LLM_tokenfailed_to_build_the_LLM_requestfailed_to_send_the_LLM_requesta_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_;
    if !v20 {
      v31 = core::ptr::null_mut__;
    }
    v11 = v13;
  }
  v4 = *((a1 as i64 + 0x79) as *mut u8);
  v5 = *((a1 as i64 + 0x7a) as *mut u8);
  v6 = *((a1 as i64 + 0x7b) as *mut u8);
  v7 = *((a1 as i64 + 0x7c) as *mut u8);
  v8 = *((a1 as i64 + 0x7d) as *mut u8);
  v30 = __RINvMsq_NtCshxvaOLs88l5_5alloc4syncINtB6_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE15from_iter_exactINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2a_5slice4iter4IterNtCs6RTsA9wDec9_16cloud_llm_client20SupportedEffortLevelENCNvCsdzX1M7stki_21language_models_cloud14language_model0EEB4f_(*((a1 as i64 + 0x30) as *mut i64),*((a1 as i64 + 0x30) as *mut i64) + *((a1 as i64 + 0x38) as *mut i64) * 0x28,*((a1 as i64 + 0x38) as *mut i64));
  if v1 != 0 { // branch-flip
// label_103e97d1c:
    v19 = 1;
  }
  else {
    if v26 != 0x11 { // branch-flip
      if v26 != 0x10 { // branch-flip
        if v26 != 0xf {
          /* kuna: unstructured goto to label_103e97d1c */ panic!("kuna: unstructured goto to label_103e97d1c");
        }
        v19 = *((v27 + 0x10) as *mut i64) == 0x6f2d656475616c63 && *((v27 + 0x17) as *mut i64) == 0x352d352d7375706f;
      }
      else {
        v19 = *((v27 + 0x10) as *mut i64) == 0x662d656475616c63 && *((v27 + 0x18) as *mut i64) == 0x312d352d656c6261;
      }
    }
    else {
      if (*((v27 + 0x10) as *mut i64) == 0x6d2d656475616c63 && *((v27 + 0x18) as *mut i64) == 0x2d352d736f687479) && *((v27 + 0x20) as *mut u8) == b'1' {
        v19 = 0;
        /* kuna: unstructured goto to label_103e97e1c */ panic!("kuna: unstructured goto to label_103e97e1c");
      }
      v19 = 0;
      if *((v27 + 0x10) as *mut i64) == 0x732d656475616c63 && *((v27 + 0x18) as *mut i64) == 0x2d352d74656e6e6f {
        v19 = *((v27 + 0x20) as *mut u8) == b'5';
      }
    }
    v19 = !v19;
  }
// label_103e97e1c:
  v9 = *((a1 as i64 + 0x7f) as *mut u8);
  v28 = *((a1 as i64 + 0x70) as *mut u64);
  v12 = 0;
  v75 = 1;
  v76 = 0;
  v44 = 0x600000;
  v43 = 0x20;
  v41 = ((&mut v12 as u64) >> 8) as [u8; 7];
  v13 = SUB81(&mut v12,0);
  v42 = 0x109781510 as *mut *const ();
  if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v27 + 0x10,v26,&mut v13) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x37,v18,0x1097813f8,0x109781540);
  }
  else {
    v15._8_8_ = v75;
    v15._0_8_ = v12;
    v72 = v76;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v14,v15);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,a1 as i64 + 0x10);
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v15,&mut v13);
    v41 = (((a1 as i64 + 0x58) as u64) >> 8) as [u8; 7];
    v13 = (a1 as i64 + 0x58) as u8;
    v42 = __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x1093bf39a,&mut v13);
    v26 = *((a1 as i64 + 0x68) as *mut u64);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,v73,v74);
    if v16 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v16,1);
    }
    v27 = dat_1099fcbc0;
    v55 = dat_1097813f0;
    v54._0_16_ = dat_1097813e0;
    v53 = dat_1097813d8;
    v52 = dat_1097813d0;
    v51 = dat_1097813c8;
    dat_1099fcbc0 += 1;
    if 0 <= v27 {
      v10 = (v1 == 0) & v2;
      a0[9] = v71;
      a0[0xc] = v72;
      a0[7] = v14;
      a0[8] = v70;
      *(&mut a0[10] as *mut [u8; 16]) = v15._0_16_;
      a0[0xd] = v51;
      a0[0xe] = v52;
      a0[0xf] = v53;
      *(&mut a0[0x10] as *mut [u8; 16]) = v54._0_16_;
      a0[0x12] = v55;
      a0[0x18] = v34;
      a0[0x16] = v32;
      a0[0x17] = v33;
      v35 = SUB168(v29,0);
      v36 = SUB168(v29,8);
      a0[0x1b] = v24;
      a0[0x19] = v35;
      a0[0x1a] = v36;
      a0[0x15] = v76;
      a0[0x13] = v12;
      a0[0x14] = v75;
      *(&mut a0[0x25] as *mut u8) = v3;
      *(&mut a0[0x1c] as *mut u8) = v11;
      a0[0x1e] = CONCAT71(v40,v39);
      *((a0 as i64 + 0xe1) as *mut u64) = v37;
      *((a0 as i64 + 0xe9) as *mut u64) = CONCAT17(v39,v38);
      *((a0 as i64 + 0x129) as *mut bool) = v20;
      a0[6] = v47;
      a0[4] = 2;
      a0[5] = v46;
      *((a0 as i64 + 0x12a) as *mut u8) = v6;
      *((a0 as i64 + 299) as *mut u8) = v7;
      *((a0 as i64 + 300) as *mut u8) = v8;
      a0[0x21] = v31 as u64;
      a0[0x22] = 0xf;
      a0[0x1f] = SUB168(v30,0);
      a0[0x20] = SUB168(v30,8);
      *((a0 as i64 + 0x12d) as *mut u8) = v2;
      *((a0 as i64 + 0x12e) as *mut u8) = (v1 <= 1) & v2;
      *((a0 as i64 + 0x12f) as *mut u8) = v10;
      *a0 = v10 as u64;
      *(&mut a0[0x26] as *mut u8) = v5;
      *((a0 as i64 + 0x131) as *mut u8) = v4;
      *((a0 as i64 + 0x132) as *mut u8) = 1;
      *((a0 as i64 + 0x133) as *mut bool) = v19;
      *((a0 as i64 + 0x134) as *mut u8) = 1;
      *((a0 as i64 + 0x135) as *mut u8) = v9;
      *((a0 as i64 + 0x136) as *mut u8) = v1 & 1;
      a0[0x23] = v26;
      a0[0x24] = v26;
      *(&mut a0[1] as *mut [u8; 16]) = dat_107e5d560;
      a0[3] = v28;
      v27 = dat_1099fcbc0;
      v69 = 0;
      v68 = 0;
      v67 = 0;
      v66 = 0x1000000;
      v63 = 0;
      v62 = 0;
      v17 = STATIC_INNER_SLICE;
      v61 = 0xff;
      v60 = 0xff;
      v59 = 0xff;
      v58 = v76;
      v57 = v75;
      v56 = v12;
      v50 = v72;
      v49 = v15._8_8_;
      v48 = v15._0_8_;
      v45 = 2;
      v44 = 0;
      v43 = 0;
      v41 = 0;
      v13 = 0;
      dat_1099fcbc0 -= 1;
      LORelease();
      if v27 == 1 {
        DataMemoryBarrier(2,1);
        v64 = v26;
        v65 = v26;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(&mut v17);
        return;
      }
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x103e9818c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e9818c; symbol: __RNvCsdzX1M7stki_21language_models_cloud15open_ai_request
// Demangled: language_models_cloud::open_ai_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud15open_ai_request(mut a0: *mut i64, mut a1: *mut (), mut a2: *mut [u8; 16], mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64)
{
  let mut v1: i64; // x25 | x8 | x9
  let mut v2: u8; // stack - 0x157 | w22 | w9
  let mut v3: i64; // x9
  let mut v4: u64; // x1
  let mut v5: u8; // w23
  let mut v6: u8; // w24
  let mut v7: u8; // stack - 0x158 | w8
  let mut v8: u64; // d0 | ram 0x109781320 | stack - 0x150
  let mut v9: i64; // stack - 0x2b0 | x20
  let mut v10: [u8; 16]; // q0 | stack - 0x130
  let mut v11: [u8; 328]; // stack - 0x2a0
  let mut v12: u32; // w0 | w22
  let mut v13: u64; // x0
  let mut v14: i64; // x25 | x8
  let mut v15: i64; // x24 | x9
  let mut v16: i64; // stack - 0x2a8 | x24
  let mut v17: u8; // stack - 0x158 | w8
  let mut v18: u8; // stack - 0x157 | w9
  let mut v19: u32; // stack - 0x156 | w10
  let mut v20: u16; // stack - 0x152 | w10
  let mut v21: u64; // q0 | ram 0x109781328 | stack - 0x148
  let mut v22: u64; // ram 0x109781330 | stack - 0x140 | x10
  let mut v23: [u8; 16]; // q1 | stack - 0x120
  let mut v24: u64; // d0 | stack - 0x110
  let mut v25: u64; // q0 | stack - 0x108
  let mut v26: u64; // d1 | stack - 0x100
  let mut v27: u64; // q1 | stack - 0xf8
  let mut v28: u64; // d0 | stack - 0xf0
  let mut v29: u64; // q0 | stack - 0xe8
  let mut v30: u64; // d1 | stack - 0xe0
  let mut v31: u64; // q1 | stack - 0xd8
  let mut v32: u64; // d0 | stack - 0xd0
  let mut v33: u64; // q0 | stack - 0xc8
  let mut v34: u64; // d1 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x98
  let mut v40: u64; // d0 | stack - 0x90
  let mut v41: u64; // q0 | stack - 0x88
  let mut v42: u64; // d1 | stack - 0x80
  let mut v43: u64; // q1 | stack - 0x78
  let mut v44: u64; // d0 | stack - 0x70
  let mut v45: u64; // q0 | stack - 0x68
  let mut v46: u64; // stack - 0x60 | x10
  
  v5 = a2[0xd][0];
  v6 = *((a1 as i64 + 0x7b) as *mut u8);
  if *(a2[0xb] as *mut i64) != -1 { // branch-flip
    v13 = __RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(*(&mut a2[0xb][8] as *mut u64),*(a2[0xc] as *mut u64));
    v12 = v13 as u32;
    if v13 & 0xff == 0 {
      v12 = 0xffffffff;
    }
  }
  else {
    v12 = 0xff;
  }
  v14 = *((a1 as i64 + 0x30) as *mut i64);
  v1 = *((a1 as i64 + 0x38) as *mut i64) * 0x28;
  loop {
    v15 = v1;
    if v15 == 0 {
      break;
    }
    v1 = v14 + 0x28;
    v3 = *((v14 + 0x10) as *mut i64);
    v4 = *((v14 + 0x18) as *mut u64);
    v14 = v1;
    v1 = v15 + -0x28;
    if !(__RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(v3 + 0x10,v4) & 0xff != 0) {
      break;
    }
  }
  v8 = dat_109781320;
  v21 = dat_109781328;
  v22 = dat_109781330;
  v40 = *(a2[10] as *mut u64);
  v41 = *(&mut a2[10][8] as *mut u64);
  v42 = *(a2[0xb] as *mut u64);
  v43 = *(&mut a2[0xb][8] as *mut u64);
  v44 = *(a2[0xc] as *mut u64);
  v45 = *(&mut a2[0xc][8] as *mut u64);
  v46 = *(a2[0xd] as *mut u64);
  v32 = *(a2[6] as *mut u64);
  v33 = *(&mut a2[6][8] as *mut u64);
  v34 = *(a2[7] as *mut u64);
  v35 = *(&mut a2[7][8] as *mut u64);
  v36 = *(a2[8] as *mut u64);
  v37 = *(&mut a2[8][8] as *mut u64);
  v38 = *(a2[9] as *mut u64);
  v39 = *(&mut a2[9][8] as *mut u64);
  v24 = *(a2[2] as *mut u64);
  v25 = *(&mut a2[2][8] as *mut u64);
  v26 = *(a2[3] as *mut u64);
  v27 = *(&mut a2[3][8] as *mut u64);
  v28 = *(a2[4] as *mut u64);
  v29 = *(&mut a2[4][8] as *mut u64);
  v30 = *(a2[5] as *mut u64);
  v31 = *(&mut a2[5][8] as *mut u64);
  v10._0_16_ = *a2;
  v23._0_16_ = a2[1];
  __RNvNtCs6bkl8SmslFi_7open_ai10completion21into_open_ai_response(&mut v9,v10,*((a1 as i64 + 0x58) as *mut i64) + 0x10,*((a1 as i64 + 0x60) as *mut u64),*((a1 as i64 + 0x80) as *mut u8),1,0,a7,0xff,v15 != 0,&mut v8);
  if v9 != 2 {
    memcpy(&mut a0[2],v11,0x148);
    *((a0 as i64 + 0x15a) as *mut u32) = v19;
    *((a0 as i64 + 0x15e) as *mut u16) = v20;
    v7 = 0;
    v2 = v12 as u8;
    if v5 & v6 & ((v12 ^ 0xffffffff) & 0xff != 0) == 0 {
      v7 = v17;
      v2 = v18;
    }
    *(&mut a0[0x2b] as *mut u8) = v7;
    *((a0 as i64 + 0x159) as *mut u8) = v2;
  }
  *a0 = v9;
  a0[1] = v16;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e98328; symbol: __RNvCsdzX1M7stki_21language_models_cloud17anthropic_request
// Demangled: language_models_cloud::anthropic_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud17anthropic_request(mut a0: *mut i64, mut a1: *mut (), mut a2: *mut u64)
{
  let mut v1: *mut i32; // x8
  let mut v2: i64; // x9
  let mut v3: u8; // w24
  let mut v4: u64; // d0 | ram 0x109781308 | stack - 0x70
  let mut v5: *mut u64; // d0 | stack - 0x150 | x8
  let mut v6: i64; // stack - 0x268 | x8
  let mut v7: u64; // d0 | stack - 0x170 | stack - 0x70
  let mut v8: u8; // stack - 0x51
  let mut v9: u64; // x2
  let mut v10: u32; // w3 | w8
  let mut v11: i64; // stack - 0x260 | x9
  let mut v12: i64; // d0 | stack - 0x258
  let mut v13: i64; // q0 | stack - 0x250
  let mut v14: i64; // d1 | stack - 0x248
  let mut v15: i64; // q1 | stack - 0x240
  let mut v16: i64; // d0 | stack - 0x238
  let mut v17: i64; // q0 | stack - 0x230
  let mut v18: i64; // d1 | stack - 0x228
  let mut v19: i64; // q1 | stack - 0x220
  let mut v20: i64; // d0 | stack - 0x218
  let mut v21: i64; // q0 | stack - 0x210
  let mut v22: i64; // d1 | stack - 0x208
  let mut v23: i64; // q1 | stack - 0x200
  let mut v24: i64; // d0 | stack - 0x1f8
  let mut v25: i64; // q0 | stack - 0x1f0
  let mut v26: i64; // d1 | stack - 0x1e8
  let mut v27: i64; // q1 | stack - 0x1e0
  let mut v28: i64; // d0 | stack - 0x1d8
  let mut v29: i64; // q0 | stack - 0x1d0
  let mut v30: i64; // d1 | stack - 0x1c8
  let mut v31: i64; // q1 | stack - 0x1c0
  let mut v32: i64; // d0 | stack - 0x1b8
  let mut v33: i64; // q0 | stack - 0x1b0
  let mut v34: i64; // d1 | stack - 0x1a8
  let mut v35: i64; // q1 | stack - 0x1a0
  let mut v36: i64; // d0 | stack - 0x198
  let mut v37: i64; // q0 | stack - 0x190
  let mut v38: i64; // d1 | stack - 0x188
  let mut v39: i64; // q1 | stack - 0x180
  let mut v40: u8; // stack - 0x178 | w10 | w21
  let mut v41: u32; // stack - 0x177 | w11
  let mut v42: [u8; 3]; // stack - 0x173
  let mut v43: u64; // q0 | stack - 0x168 | stack - 0x68
  let mut v44: u64; // stack - 0x160 | stack - 0x60 | x8
  let mut v45: u64; // q0 | stack - 0x148
  let mut v46: [u8; 16]; // q1 | stack - 0x138 | stack - 0x140
  let mut v47: u64; // d0 | stack - 0x130
  let mut v48: u64; // q0 | stack - 0x128
  let mut v49: u64; // d1 | stack - 0x120
  let mut v50: u64; // q1 | stack - 0x118
  let mut v51: u64; // d0 | stack - 0x110
  let mut v52: u64; // q0 | stack - 0x108
  let mut v53: u64; // d1 | stack - 0x100
  let mut v54: u64; // q1 | stack - 0xf8
  let mut v55: u64; // d0 | stack - 0xf0
  let mut v56: u64; // q0 | stack - 0xe8
  let mut v57: u64; // d1 | stack - 0xe0
  let mut v58: u64; // q1 | stack - 0xd8
  let mut v59: u64; // d0 | stack - 0xd0
  let mut v60: u64; // q0 | stack - 0xc8
  let mut v61: u64; // d1 | stack - 0xc0
  let mut v62: u64; // q1 | stack - 0xb8
  let mut v63: u64; // d0 | stack - 0xb0
  let mut v64: u64; // q0 | stack - 0xa8
  let mut v65: u64; // d1 | stack - 0xa0
  let mut v66: u64; // q1 | stack - 0x98
  let mut v67: u64; // d0 | stack - 0x90
  let mut v68: u64; // q0 | stack - 0x88
  let mut v69: u64; // stack - 0x80 | x8
  let mut v70: u64; // q0 | ram 0x109781310 | stack - 0x68
  let mut v71: u64; // ram 0x109781318 | stack - 0x60 | x8
  
  v3 = *(&mut a2[0x1a] as *mut u8) & *((a1 as i64 + 0x7b) as *mut u8);
  if a2[0x16] == -1 {
    /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
  }
  v1 = a2[0x17] as *mut i32;
  v2 = a2[0x18];
  if 5 <= v2 { // branch-flip
    if v2 == 5 {
      if *v1 != 0x67696878 || *(&mut v1[1] as *mut u8) != b'h' {
        /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
      }
      /* kuna: unstructured goto to label_103e98410 */ panic!("kuna: unstructured goto to label_103e98410");
    }
    if (v2 == 6 && (!(*v1 != 0x6964656d || *(&mut v1[1] as *mut i16) != 0x6d75))) {
      /* kuna: unstructured goto to label_103e98410 */ panic!("kuna: unstructured goto to label_103e98410");
    }
// label_103e98488:
    v4 = 0;
    v70 = 1;
    v71 = 0;
    v46._0_8_ = 0x60000020;
    v5 = &mut v4;
    v45 = 0x109781510;
    if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1 as i64 + 0x58,&mut v5) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x37,&mut v8,0x1097813f8,0x109781540); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v7 = v4;
    v43 = v70;
    v44 = v71;
    v9 = *((a1 as i64 + 0x70) as *mut u64);
  }
  else {
    if v2 != 3 { // branch-flip
      if (v2 != 4 || (*v1 != 0x68676968)) {
        /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
      }
    }
    else if (*(v1 as *mut i16) != 0x6f6c || *((v1 as i64 + 2) as *mut u8) != b'w' && (*(v1 as *mut i16) != 0x616d || *((v1 as i64 + 2) as *mut u8) != b'x')) {
      /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
    }
// label_103e98410:
    v4 = 0;
    v70 = 1;
    v71 = 0;
    v46._0_8_ = 0x60000020;
    v5 = &mut v4;
    v45 = 0x109781510;
    if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1 as i64 + 0x58,&mut v5) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x37,&mut v8,0x1097813f8,0x109781540);
    }
    v7 = v4;
    v43 = v70;
    v44 = v71;
    v9 = *((a1 as i64 + 0x70) as *mut u64);
    if v3 & 1 != 0 {
      v10 = 4;
      /* kuna: unstructured goto to label_103e984e0 */ panic!("kuna: unstructured goto to label_103e984e0");
    }
  }
  v10 = 1;
  if v3 & 1 == 0 {
    v10 = 2;
  }
// label_103e984e0:
  v4 = dat_109781308;
  v70 = dat_109781310;
  v71 = dat_109781318;
  v63 = a2[0x14];
  v64 = a2[0x15];
  v65 = a2[0x16];
  v66 = a2[0x17];
  v67 = a2[0x18];
  v68 = a2[0x19];
  v69 = a2[0x1a];
  v55 = a2[0xc];
  v56 = a2[0xd];
  v57 = a2[0xe];
  v58 = a2[0xf];
  v59 = a2[0x10];
  v60 = a2[0x11];
  v61 = a2[0x12];
  v62 = a2[0x13];
  v47 = a2[4];
  v48 = a2[5];
  v49 = a2[6];
  v50 = a2[7];
  v51 = a2[8];
  v52 = a2[9];
  v53 = a2[10];
  v54 = a2[0xb];
  v5 = *a2 as *mut u64;
  v45 = a2[1];
  v46._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
  __RNvNtCs7j3tK6xlNDT_9anthropic10completion14into_anthropic(&mut v6,&mut v5,&mut v7,v9,v10,0x1000,2,&mut v4);
  if v6 != -1 {
    a0[0x16] = v32;
    a0[0x17] = v33;
    a0[0x18] = v34;
    a0[0x19] = v35;
    a0[0x1a] = v36;
    a0[0x1b] = v37;
    a0[0x1c] = v38;
    a0[0x1d] = v39;
    a0[0xe] = v24;
    a0[0xf] = v25;
    a0[0x10] = v26;
    a0[0x11] = v27;
    a0[0x12] = v28;
    a0[0x13] = v29;
    a0[0x14] = v30;
    a0[0x15] = v31;
    a0[6] = v16;
    a0[7] = v17;
    a0[8] = v18;
    a0[9] = v19;
    a0[10] = v20;
    a0[0xb] = v21;
    a0[0xc] = v22;
    a0[0xd] = v23;
    a0[2] = v12;
    a0[3] = v13;
    a0[4] = v14;
    a0[5] = v15;
    *((a0 as i64 + 0xf1) as *mut u32) = v41;
    *((a0 as i64 + 0xf4) as *mut u32) = CONCAT31(v42,v41._3_1_);
    if *((a1 as i64 + 0x7d) as *mut u8) == b'\0' {
      v40 = 2;
    }
    *(&mut a0[0x1e] as *mut u8) = v40;
  }
  *a0 = v6;
  a0[1] = v11;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e98624; symbol: __RNvCsdzX1M7stki_21language_models_cloud22payment_required_error
// Demangled: language_models_cloud::payment_required_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud22payment_required_error(mut a0: *mut u64, mut a1: u16)
{
  let mut v1: u64; // q0 | ram 0x1097813e8
  let mut v2: *mut u8; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,1) as *mut u8;
  if v2 != core::ptr::null_mut__ {
    *(&mut v2[0x20] as *mut u64) = s_1082c3220._105_8_;
    *(&mut v2[0x28] as *mut u64) = s_1082c3220._113_8_;
    *(&mut v2[0x30] as *mut u64) = s_1082c3220._121_8_;
    *(&mut v2[0x38] as *mut u64) = s_1082c3220._129_8_;
    *(&mut v2[0x40] as *mut u64) = s_1082c3220._137_8_;
    *(v2 as *mut u64) = s_1082c3220._73_8_;
    *(&mut v2[8] as *mut u64) = s_1082c3220._81_8_;
    *(&mut v2[0x10] as *mut u64) = s_1082c3220._89_8_;
    *(&mut v2[0x18] as *mut u64) = s_1082c3220._97_8_;
    v1 = dat_1097813e8;
    a0[10] = dat_1097813e0;
    a0[0xb] = v1;
    a0[0xc] = dat_1097813f0;
    *(&mut a0[0xd] as *mut u16) = a1;
    a0[2] = 0x48;
    a0[3] = v2 as u64;
    a0[4] = dat_1082c31f0;
    a0[5] = dat_1082c31f8;
    *(&mut a0[9] as *mut u32) = 0xffffffff;
    *a0 = 7;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e986c4; symbol: __RNvCsdzX1M7stki_21language_models_cloud23needs_llm_token_refresh
// Demangled: language_models_cloud::needs_llm_token_refresh
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud23needs_llm_token_refresh(mut a0: *mut ()) -> u64
{
  let mut v1: [i64; 2]; // stack - 0x38 | x8
  let mut v2: u64; // stack - 0x28 | x0
  
  __RINvMsq_NtNtCsfEQ4U5E6tFz_4http6header4nameNtB6_7HdrName10from_bytesNCINvXs4_NtNtB8_3map14as_header_nameReNtB1d_6Sealed4findNtNtB8_5value11HeaderValueE0INtNtCs8Mbv00yxnRz_4core6option6OptionTjjEEECsdzX1M7stki_21language_models_cloud(v1,_x_zed_expired_tokenx_zed_outdated_tokenZed_rejected_the_credentials_for_this_request_Not_signed_in_to_Zed_struct_CloudApiErrorstruct_CountResponseUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedfailed_to_acquire_an_LLM_tokenfailed_to_build_the_LLM_requestfailed_to_send_the_LLM_requesta_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x13,a0);
  if (v1[0] == 2 || (v1[0] != 1)) {
    __RINvMsq_NtNtCsfEQ4U5E6tFz_4http6header4nameNtB6_7HdrName10from_bytesNCINvXs4_NtNtB8_3map14as_header_nameReNtB1d_6Sealed4findNtNtB8_5value11HeaderValueE0INtNtCs8Mbv00yxnRz_4core6option6OptionTjjEEECsdzX1M7stki_21language_models_cloud(v1,_x_zed_outdated_tokenZed_rejected_the_credentials_for_this_request_Not_signed_in_to_Zed_struct_CloudApiErrorstruct_CountResponseUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedfailed_to_acquire_an_LLM_tokenfailed_to_build_the_LLM_requestfailed_to_send_the_LLM_requesta_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x14,a0);
    if (v1[0] == 2 || (v1[0] != 1)) {
      return 0;
    }
  }
  if v2 < *((a0 as i64 + 0x28) as *mut u64) {
    return 1;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v2,*((a0 as i64 + 0x28) as *mut u64),0x109781210); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e98774; symbol: __RNvCsdzX1M7stki_21language_models_cloud23requires_data_retention
// Demangled: language_models_cloud::requires_data_retention
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud23requires_data_retention(mut a0: *mut ()) -> bool
{
  if *((a0 as i64 + 0x60) as *mut u64) <= 0xd {
    return 0;
  }
  return *((*((a0 as i64 + 0x58) as *mut i64) + 0x10) as *mut i64) == 0x662d656475616c63 && *((*((a0 as i64 + 0x58) as *mut i64) + 0x16) as *mut i64) == 0x352d656c6261662d;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103e987c4; symbol: __RNvMCsdzX1M7stki_21language_models_cloudNtB2_15LlmRequestError21into_completion_error
// Demangled: <language_models_cloud::LlmRequestError>::into_completion_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsdzX1M7stki_21language_models_cloudNtB2_15LlmRequestError21into_completion_error(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: u64, mut a4: u64)
{
  let mut v1: *mut u8; // x0
  let mut v2: u64; // q0 | ram 0x1097813e8 | x0
  let mut v3: u64; // x0
  let mut v4: i64; // x1 | x8
  let mut v5: u64; // x8
  let mut v6: u64; // x22 | x8
  let mut v7: bool; // w23
  let mut v8: [u8; 16]; // q0 | ram 0x1082c3200 | ram 0x1082c3210
  
  v6 = *a1;
  v4 = 0;
  if 0x8000000000000005 <= v6 {
    v4 = v6 + 0x7ffffffffffffffb;
  }
  if v4 != 0 { // branch-flip
    if v4 != 2 {
// label_103e98a64:
      v2 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsdzX1M7stki_21language_models_cloud15LlmRequestErrorE4fromB1l_(a1);
      *a0 = 0x19;
      a0[1] = v2;
      if *(*a2 as *mut i64) == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),*(*a2 as *mut i64),1); // tail-call
      return;
    }
    v6 = a1[1];
    v2 = *((*a2 as i64 + 8) as *mut u64);
    a0[1] = *(*a2 as *mut u64);
    a0[2] = v2;
    a0[3] = *(a2[1] as *mut u64);
    v2 = dat_1097813e8;
    a0[4] = dat_1097813e0;
    a0[5] = v2;
    a0[6] = dat_1097813f0;
    a0[7] = v6;
// label_103e98830:
    *a0 = 0x15;
  }
  else {
    v5 = v6 ^ 0x8000000000000000;
    if 0 <= (v6 as i64) {
      v5 = 3;
    }
    if 2 <= (v5 as i64) { // branch-flip
      if v5 != 3 {
        if v5 - 4 <= 1 {
          /* kuna: unstructured goto to label_103e98a64 */ panic!("kuna: unstructured goto to label_103e98a64");
        }
        *(&mut a0[1] as *mut [u8; 16]) = *a2;
        a0[3] = *(a2[1] as *mut u64);
        v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorE4fromCsdzX1M7stki_21language_models_cloud(a1);
        v2 = dat_1097813e8;
        a0[4] = dat_1097813e0;
        a0[5] = v2;
        a0[6] = dat_1097813f0;
        a0[7] = v3;
        /* kuna: unstructured goto to label_103e98830 */ panic!("kuna: unstructured goto to label_103e98830");
      }
      if *(&mut a1[6] as *mut i16) != 0x192 { // branch-flip
        __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError16from_http_status(a0,0x1097813e0,*(&mut a1[6] as *mut i16),&mut a1[3],a4,0xffffffff);
        v7 = 0;
        v4 = *(*a2 as *mut i64);
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,1) as *mut u8;
        if v1 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(&mut v1[0x20] as *mut u64) = s_1082c3220._105_8_;
        *(&mut v1[0x28] as *mut u64) = s_1082c3220._113_8_;
        *(&mut v1[0x30] as *mut u64) = s_1082c3220._121_8_;
        *(&mut v1[0x38] as *mut u64) = s_1082c3220._129_8_;
        *(&mut v1[0x40] as *mut u64) = s_1082c3220._137_8_;
        *(v1 as *mut u64) = s_1082c3220._73_8_;
        *(&mut v1[8] as *mut u64) = s_1082c3220._81_8_;
        *(&mut v1[0x10] as *mut u64) = s_1082c3220._89_8_;
        *(&mut v1[0x18] as *mut u64) = s_1082c3220._97_8_;
        v2 = dat_1097813e8;
        a0[10] = dat_1097813e0;
        a0[0xb] = v2;
        a0[0xc] = dat_1097813f0;
        *(&mut a0[0xd] as *mut u16) = 0x192;
        a0[2] = 0x48;
        a0[3] = v1 as u64;
        *(&mut a0[4] as *mut [u8; 16]) = dat_1082c31f0;
        *(&mut a0[9] as *mut u32) = 0xffffffff;
        v7 = 1;
        *a0 = 7;
        v4 = *(*a2 as *mut i64);
      }
    }
    else {
      if v5 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut u8;
        if v1 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103e98aec */ panic!("kuna: unstructured goto to label_103e98aec");
        }
        *(v1 as *mut u64) = s_1082c3220._230_8_;
        *(&mut v1[8] as *mut u64) = CONCAT35(s_1082c3220._243_3_,s_1082c3220._238_5_);
        *(&mut v1[0xd] as *mut u64) = CONCAT53(s_1082c3220._246_5_,s_1082c3220._243_3_);
        v2 = dat_1097813e8;
        a0[10] = dat_1097813e0;
        a0[0xb] = v2;
        a0[0xc] = dat_1097813f0;
        *(&mut a0[0xd] as *mut u16) = 0;
        a0[2] = 0x15;
        a0[3] = v1 as u64;
        v8 = dat_1082c3200;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e,1) as *mut u8;
        if v1 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2e);
// label_103e98aec:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48);
        }
        *(v1 as *mut u64) = s_1082c3220._184_8_;
        *(&mut v1[8] as *mut u64) = s_1082c3220._192_8_;
        *(&mut v1[0x10] as *mut u64) = s_1082c3220._200_8_;
        *(&mut v1[0x18] as *mut u64) = CONCAT26(s_1082c3220._214_2_,s_1082c3220._208_6_);
        *(&mut v1[0x1e] as *mut u64) = CONCAT62(s_1082c3220._216_6_,s_1082c3220._214_2_);
        *(&mut v1[0x26] as *mut u64) = s_1082c3220._222_8_;
        v2 = dat_1097813e8;
        a0[10] = dat_1097813e0;
        a0[0xb] = v2;
        a0[0xc] = dat_1097813f0;
        *(&mut a0[0xd] as *mut u16) = 0x191;
        a0[2] = 0x2e;
        a0[3] = v1 as u64;
        v8 = dat_1082c3210;
      }
      *(&mut a0[4] as *mut [u8; 16]) = v8;
      *(&mut a0[9] as *mut u32) = 0xffffffff;
      v7 = 1;
      *a0 = 3;
      v4 = *(*a2 as *mut i64);
    }
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),v4,1);
    }
    if (v6 as i64) < 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorECsdzX1M7stki_21language_models_cloud(a1); // tail-call
      return;
    }
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v6,1);
    }
    if (v7 && (a1[3] != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[4],a1[3],1); // tail-call
      return;
    }
  }
  return;
}

