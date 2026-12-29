// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10262f16c
// Symbol: __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView22report_for_model_error
// Demangled: <thread_view::ThreadView>::report_for_model_error

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView22report_for_model_error(mut a0: *mut u64, mut a1: i64, mut a2: *mut u64, mut a3: *mut u64, mut a4: u64, mut a5: u64, mut a6: *mut *const ()) // return-dupe
{
  let mut v1: u8; // stack - 0x7d8 | w22 | w8
  let mut v2: [u8; 16]; // q0 | stack - 0x21b8 | stack - 0xac0
  let mut v3: *mut i64; // x8
  let mut v4: [u8; 16]; // q1
  let mut v5: u64; // d0 | q0 | stack - 0x21b8 | stack - 0x21c8 | stack - 0x21d0 | stack - 0x90 | x20 | x8
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x1f00 | stack - 0x21b8 | stack - 0x21d0 | stack - 0x54f | stack - 0x550 | stack - 0x90 | x8
  let mut v7: [u8; 8]; // q0 | ram 0x109635e10 | stack - 0x1f00 | stack - 0x54f | stack - 0x550 | stack - 0x920 | w8 | x21 | x23 | x8
  let mut v8: [u8; 16]; // q1 | stack - 0xad0
  let mut v9: *mut *const (); // stack - 0x1ef0 | stack - 0x1ef8 | stack - 0x1f00 | stack - 0x7c0 | x1 | x10 | x21 | x22 | x8
  let mut v10: *mut *const (); // stack - 0x1ef0 | stack - 0x1ef8 | x23
  let mut v11: *mut *const (); // stack - 0x548 | x21
  let mut v12: *const (); // stack - 0x920
  let mut v13: [u8; 7]; // stack - 0x91f
  let mut v14: u64; // stack - 0x2060 | x21
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x1f00 | stack - 0x550 | stack - 0x7d0 | stack - 0x900 | stack - 0x918 | x8
  let mut v16: i64; // stack - 0xab0 | x8
  let mut v17: i64; // stack - 0x1e50 | x8
  let mut v18: *const (); // stack - 0x550 | stack - 0x920 | w8
  let mut v19: u64; // stack - 0x21b0 | x21
  let mut v20: i64; // stack - 0x2100 | x8
  let mut v21: *const (); // stack - 0x550 | stack - 0x7d0 | stack - 0x920 | w8
  let mut v22: [u8; 24]; // stack - 0x2078
  let mut v23: *mut *const (); // d1 | ram 0x109635e20 | stack - 0x1ef0 | stack - 0x1ef8 | stack - 0x540 | stack - 0x910 | x10 | x20 | x23 | x8
  let mut v24: *const (); // stack - 0x550 | stack - 0x7d0 | stack - 0x920 | w8
  let mut v25: [u8; 24]; // stack - 0x1f30
  let mut v26: i64; // stack - 0x1fb0 | x8
  let mut v27: [u8; 160]; // stack - 0x2050
  let mut v28: *mut *const (); // d0 | stack - 0x938 | x1 | x9
  let mut v29: [*mut i64; 2]; // stack - 0x1dc8 | x8
  let mut v30: [*mut i64; 2]; // stack - 0x1db8 | x8
  let mut v31: *mut *const (); // d0 | q0 | stack - 0x548 | stack - 0x918 | stack - 0x938 | stack - 0xaa8 | x21 | x8 | x9
  let mut v32: *mut *const (); // stack - 0x1ef0 | stack - 0x1ef8 | stack - 0x1f00 | stack - 0x548 | x2 | x20 | x21 | x22 | x23 | x8 | x9
  let mut v33: i64; // stack - 0x4a0 | x8
  let mut v34: [u8; 176]; // stack - 0x420
  let mut v35: i64; // stack - 0x370 | x8
  let mut v36: [u8; 296]; // stack - 0x1c0
  let mut v37: [u8; 176]; // stack - 0x7b0
  let mut v38: i64; // stack - 0x700 | x8
  let mut v39: [u8; 176]; // stack - 0x680
  let mut v40: i64; // stack - 0x5d0 | x8
  let mut v41: *mut *const (); // d1 | stack - 0x1ef0 | stack - 0x538 | stack - 0x540 | stack - 0x548 | stack - 0x7c0 | stack - 0x910 | x8 | x9
  let mut v42: [u8; 24]; // stack - 0x1f18
  let mut v43: i64; // stack - 0xa00 | x8
  let mut v44: *mut *const (); // d1 | q0 | stack - 0x1ef0 | stack - 0x540 | stack - 0x8f0 | stack - 0x910 | stack - 0x930 | stack - 0x940 | stack - 0xaa0 | x20 | x8 | x9
  let mut v45: *mut u64; // d0 | stack - 0x21c0 | stack - 0x21d0 | x2 | x8
  let mut v46: [u8; 296]; // stack - 0x2f0
  let mut v47: bool; // tmpzr | w24 | zr
  let mut v48: i64; // tmp_ldxn | x8
  let mut v49: i64; // tmp_ldxn | x27 | x8 | x9
  let mut v50: i32; // w0
  let mut v51: u32; // w0 | w23
  let mut v52: *mut u64; // x0 | x20 | x22 | x8
  let mut v53: *mut [u8; 16]; // x0 | x20
  let mut v54: *mut u8; // x1 | x8
  let mut v55: u64; // x8 | x9
  let mut v56: *mut u64; // x8
  let mut v57: *mut u64; // d0 | stack - 0x21c0 | stack - 0x21d0 | x1 | x21 | x8
  let mut v58: u64; // x22 | x26 | x8
  let mut v59: *mut *const (); // stack - 0x1ef8 | stack - 0x2058 | stack - 0x21a8 | stack - 0x540 | stack - 0x548 | stack - 0x7c8 | x0 | x20 | x21 | x8 | x9
  let mut v60: [u8; 8]; // stack - 0x1f00 | x21 | x23 | x8
  let mut v61: i64; // tmp_ldxn | x22 | x8
  let mut v62: u64; // x22 | x26 | x9
  let mut v63: [u8; 16]; // d1 | q1
  let mut v64: [u8; 16]; // d1 | q1
  let mut v65: [u8; 16]; // d1 | q1
  let mut v66: [u8; 16]; // d1 | q1
  let mut v67: [u8; 16]; // d1 | q1
  let mut v68: [u8; 16]; // d1 | q0 | q1 | stack - 0x21d0 | stack - 0x90 | x1:x0
  let mut v69: u64; // d0 | stack - 0x21d0
  let mut v70: u64; // q0 | stack - 0x21c8
  let mut v71: u64; // q0 | stack - 0x21b8 | stack - 0x21c8 | x3
  let mut v72: *mut *const (); // stack - 0x21a8 | x20
  let mut v73: i64; // stack - 0x20f8 | x8
  let mut v74: i64; // stack - 0x20f0 | x22 | x8
  let mut v75: u8; // stack - 0x2088
  let mut v76: *mut *const (); // stack - 0x2058 | x20
  let mut v77: i64; // stack - 0x1fa8 | x8
  let mut v78: i64; // stack - 0x1fa0 | x22 | x8
  let mut v79: u8; // stack - 0x1f38
  let mut v80: *mut *const (); // q1 | stack - 0x1ee8 | stack - 0x908 | x2
  let mut v81: i64; // stack - 0x1e48 | x8
  let mut v82: i64; // stack - 0x1e40 | x22 | x23 | x24 | x8
  let mut v83: u8; // stack - 0x1dd8
  let mut v84: i64; // stack - 0x1da8 | stack - 0x920 | x23
  let mut v85: u64; // stack - 0x1060
  let mut v86: u64; // d0 | stack - 0xae0
  let mut v87: *mut *const (); // q0 | stack - 0x548 | stack - 0xad8
  let mut v88: *mut *const (); // stack - 0xaa8
  let mut v89: *mut *const (); // stack - 0xaa0 | x8
  let mut v90: i64; // stack - 0x9f8 | x8
  let mut v91: i64; // stack - 0x9f0 | x22 | x8
  let mut v92: [u8; 16]; // q0 | stack - 0x550 | stack - 0x950
  let mut v93: *mut *const (); // stack - 0x940 | x8
  let mut v94: *mut *const (); // q0 | stack - 0x930
  let mut v95: *mut *const (); // stack - 0x928 | x8
  let mut v96: [u8; 7]; // stack - 0x54f | stack - 0x7cf | stack - 0x91f
  let mut v97: *mut *const (); // q0 | stack - 0x540 | stack - 0x548 | stack - 0x7c8 | stack - 0x918 | x8
  let mut v98: *mut *const (); // q1 | stack - 0x1ee8 | stack - 0x538 | stack - 0x540 | stack - 0x8f0 | stack - 0x908 | x8
  let mut v99: *mut *const (); // stack - 0x1ef0 | stack - 0x540 | stack - 0x8f0 | x8 | x9
  let mut v100: *mut *const (); // stack - 0x8e8
  let mut v101: u8; // stack - 0x7d8 | w8
  let mut v102: [u8; 7]; // stack - 0x54f | stack - 0x7cf | stack - 0x91f
  let mut v103: *mut *const (); // q0 | stack - 0x540 | stack - 0x548 | stack - 0x7c8 | x20 | x8 | x9
  let mut v104: *mut *const (); // stack - 0x538 | stack - 0x540 | stack - 0x7c0 | stack - 0x8f0 | x21 | x8 | x9
  let mut v105: u64; // stack - 0x7b8 | x8
  let mut v106: i64; // stack - 0x6f8 | x8
  let mut v107: i64; // stack - 0x6f0 | x22 | x8
  let mut v108: u8; // stack - 0x688
  let mut v109: i64; // stack - 0x5c8 | x8
  let mut v110: i64; // stack - 0x5c0 | x22 | x8
  let mut v111: u8; // stack - 0x558
  let mut v112: [u8; 7]; // stack - 0x54f | stack - 0x91f
  let mut v113: *mut *const (); // q1 | stack - 0x538 | stack - 0x8e8 | stack - 0x908 | stack - 0x928 | x10 | x8
  let mut v114: i64; // stack - 0x498 | x8
  let mut v115: i64; // stack - 0x490 | x24 | x8
  let mut v116: i64; // stack - 0x368 | x8
  let mut v117: i64; // stack - 0x360 | x22 | x8
  let mut v118: u8; // stack - 0x2f8
  let mut v119: u8; // stack - 0x1c8
  let mut v120: u8; // stack - 0x98
  let mut v121: *mut *const (); // stack - 0x1ef0 | stack - 0x540 | stack - 0x80 | x8 | x9
  
  v85 = 0;
  v14 = 0;
  v62 = *a2;
  v49 = 0;
  if 0x19 <= v62 {
    v49 = v62 - 0x19;
  }
  v58 = v62;
  v45 = a3;
  v71 = a4;
  if 2 < v49 {
    if 2 <= ((v49 - 4) as u64) {
      if v49 == 3 {
        /* kuna: unstructured goto to label_10262f3a8 */ panic!("kuna: unstructured goto to label_10262f3a8");
      }
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v7,0x107e45955,0x30,0x109637ab0);
      v83 = 0;
      v62 = **((a1 + 0x2100) as *mut *mut u64);
      **((a1 + 0x2100) as *mut *mut u64) = v62 + 1;
      if 0xffffffffffffffff <= v62 {
        (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v68._0_16_ = *((a1 + 0x2100) as *mut [u8; 16]);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v16,0x107e45000,7);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v53 != core::ptr::null_mut__ {
        v63._8_8_ = 1;
        v63._0_8_ = 1;
        v69 = SUB168(v68._0_16_,0);
        v70 = SUB168(v68._0_16_,8);
        *v53 = v63._0_16_;
        *(v53[1] as *mut u64) = v69;
        *(&mut v53[1][8] as *mut u64) = v70;
        v31 = v88;
        v112 = ((v16 as u64) >> 8) as [u8; 7];
        v18 = SUB81(v16,0);
        v44 = v89;
        if v82 == v17 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
        }
        v52 = (v81 + v82 * 0x28) as *mut u64;
        *v52 = CONCAT71(v112,v18);
        v52[1] = v31 as u64;
        v52[2] = v44 as u64;
        v52[3] = v53 as u64;
        v52[4] = 0x109643b08;
        v82 += 1;
        memcpy(a0,v7,0x130);
        /* kuna: unstructured goto to label_102630a40 */ panic!("kuna: unstructured goto to label_102630a40");
      }
      /* kuna: unstructured goto to label_102630b24 */ panic!("kuna: unstructured goto to label_102630b24");
    }
    /* kuna: unstructured goto to label_10262f974 */ panic!("kuna: unstructured goto to label_10262f974");
  }
  if v49 != 0 { // branch-flip
    if v49 == 1 {
// label_10262f1d8:
      v58 = *(a2[1] as *mut u64);
// label_10262f1e0:
      if v58 != 2 {
        /* kuna: unstructured goto to label_10262f974 */ panic!("kuna: unstructured goto to label_10262f974");
      }
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread27last_assistant_output_model(v15,a1 + 0x290,a5);
      if v15._0_8_ == 0 {
        /* kuna: unstructured goto to label_10262f974 */ panic!("kuna: unstructured goto to label_10262f974");
      }
      v31 = SUB168(v15._0_16_,8);
      v112 = SUB167(v15._0_16_,1);
      v18 = SUB161(v15._0_16_,0);
      v113 = v100;
      v44 = v99;
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(v7,a1 + 0x290);
      v60 = v7._0_8_;
      if v7._0_8_ != 0 {
        if ((v7._0_8_ == (CONCAT71(v112,v18) as *mut i64) as [u8; 8] && (v32 == v31)) || ((v32 == v31 && (v50 = memcmp((v7._0_8_ as i64 + 0x10) as *mut i64,&mut (CONCAT71(v112,v18) as *mut i64)[2],v32 as u64), v50 == 0)))) {
          if (v23 != v44 && (v80 == v113)) {
            v59 = &mut v23[0x10];
            v9 = &mut v44[0x10];
            if memcmp(v59,v9,v80 as u64) == 0 {
// label_10262f95c:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsd3o7nXBhynO_6thread16LanguageModelKeyEECs8IpwkmZUuEM_11thread_view(v7);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread16LanguageModelKeyECs8IpwkmZUuEM_11thread_view(&mut v18);
              /* kuna: unstructured goto to label_10262f974 */ panic!("kuna: unstructured goto to label_10262f974");
            }
          }
          else if (v23 == v44 && (v80 == v113)) {
            /* kuna: unstructured goto to label_10262f95c */ panic!("kuna: unstructured goto to label_10262f95c");
          }
        }
        v49 = *(v60 as *mut i64);
        *(v60 as *mut i64) = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v7);
        }
        v49 = *(v23 as *mut i64);
        *(v23 as *mut i64) = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v23);
        }
      }
      v32 = __RNvXsr_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKeyNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v7._0_8_ = &mut v18 as [u8; 8];
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v42,0x1093979c9,v7);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v16,v42,0x1096379c0);
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v7,a1 + 0x290);
      v86 = CONCAT71(v112,v18);
      v8._8_8_ = v113 as u64;
      v8._0_8_ = v44 as u64;
      v87 = v31;
      v2._8_8_ = v71;
      v2._0_8_ = v45 as u64;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v24,0x107e457c9,0x15);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1460,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        *v52 = 1;
        v52[1] = 1;
        memcpy(&mut v52[2],v7,0x1450);
        v97 = v103;
        v96 = v102;
        v21 = v24;
        v41 = v104;
        if v91 == v43 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v43);
        }
        v56 = (v90 + v91 * 0x28) as *mut u64;
        *v56 = CONCAT71(v96,v21);
        v56[1] = v97 as u64;
        v56[2] = v41 as u64;
        v56[3] = v52 as u64;
        v56[4] = 0x1096439b8;
        v91 += 1;
        memcpy(a0,&mut v16,0x130);
        return;
      }
// label_102630b40:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1460);
// label_102630b4c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a6,v23);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
// label_10262f974:
    v61 = *(a6 as *mut i64);
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView25selected_model_resolution(&mut v16,a1,v61);
    if v16 != 2 { // branch-flip
      __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel12telemetry_id(&mut v28,&mut v16);
      memcpy(v7,&mut v16,0x178);
      v31 = SUB168(v92._0_16_,8);
      v112 = SUB167(v92._0_16_,1);
      v18 = SUB161(v92._0_16_,0);
      v44 = v93;
      v48 = *v29[0];
      *v29[0] = v48 + -1;
      LORelease();
      if v48 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v29);
      }
      v48 = *v30[0];
      *v30[0] = v48 + -1;
      LORelease();
      if v48 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v30);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECs8IpwkmZUuEM_11thread_view(v7);
      v15._8_8_ = v31 as u64;
      v15._0_8_ = (CONCAT71(v112,v18) as *mut *const ()) as u64;
      v99 = v44;
      if v84 == 0 {
        /* kuna: unstructured goto to label_10262fa64 */ panic!("kuna: unstructured goto to label_10262fa64");
      }
      v41 = v31;
      v96 = ((v84 as u64) >> 8) as [u8; 7];
      v21 = SUB81(v84,0);
      v98 = v44;
      v97 = CONCAT71(v112,v18) as *mut *const ();
// label_10262fae0:
      __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(&mut v18,&mut v21);
      v7._0_16_ = dat_109635e10;
      v23 = dat_109635e20;
      v51 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v18,v7);
      if 0x19 <= (v18 as u8) {
        v61 = *(v31 as *mut i64);
        *(v31 as *mut i64) = v61 + -1;
        LORelease();
        if v61 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v31);
        }
      }
      v51 ^= 1;
      if CONCAT71(v96,v21) == 0 {
        /* kuna: unstructured goto to label_10262fd04 */ panic!("kuna: unstructured goto to label_10262fd04");
      }
      __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(v7,&mut v21);
      v59 = &mut ((v7[0] as u64) as *mut *const ())[-0x17];
      if v7[0] <= 0x17 {
        v59 = core::ptr::null_mut__;
      }
      if v59 != core::ptr::null_mut__ { // branch-flip
        if v59 != 0x1 as *mut *const () {
          v59 = &mut v32[0x10];
          v9 = v23;
          /* kuna: unstructured goto to label_10262fbd0 */ panic!("kuna: unstructured goto to label_10262fbd0");
        }
        v59 = v32;
        if v23 != 0x8 as *mut *const () {
          /* kuna: unstructured goto to label_10262fc18 */ panic!("kuna: unstructured goto to label_10262fc18");
        }
// label_10262fbd4:
        v47 = *(v59 as *mut i64) == 0x65646f636e65706f;
      }
      else {
        v59 = (v7 as u64 | 1) as *mut *const ();
        v9 = (v7[0] as u64) as *mut *const ();
// label_10262fbd0:
        if v9 == 0x8 as *mut *const () {
          /* kuna: unstructured goto to label_10262fbd4 */ panic!("kuna: unstructured goto to label_10262fbd4");
        }
// label_10262fc18:
        v47 = 0;
      }
      if 0x19 <= v7[0] {
        v61 = *(v32 as *mut i64);
        *(v32 as *mut i64) = v61 + -1;
        LORelease();
        if v61 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v32);
        }
      }
      if CONCAT71(v96,v21) == 0 {
        /* kuna: unstructured goto to label_10262fd10 */ panic!("kuna: unstructured goto to label_10262fd10");
      }
      __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(v7,&mut v21);
      v31 = SUB168(v7._0_16_,8);
      v112 = SUB167(v7._0_16_,1);
      v18 = SUB161(v7._0_16_,0);
      v44 = v23;
      v54 = core::ptr::null_mut__;
      if v18 != 0xff {
        v54 = &mut v18;
      }
    }
    else {
      v28 = 0xffffffffffffffff as *mut *const ();
// label_10262fa64:
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(&mut v18,a1 + 0x290);
      if CONCAT71(v112,v18) != 0 { // branch-flip
        v21 = v18;
        v96 = v112;
        v97 = v31;
        v41 = v44;
        v98 = v113;
        v60 = CONCAT71(v112,v18) as [u8; 8];
      }
      else {
        (**((*((a1 + 0x2138) as *mut i64) + 0x80) as *mut *mut *const ()))(v7,*((a1 + 0x2130) as *mut i64) + (*((*((a1 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v61);
        if v7._0_8_ != 0 { // branch-flip
          v97 = SUB168(v7._0_16_,8);
          v96 = SUB167(v7._0_16_,1);
          v21 = SUB161(v7._0_16_,0);
          v41 = v23;
          v98 = v80;
          v60 = v7._0_8_;
        }
        else {
          v68._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v61 + 0x28,*((a1 + 0x2110) as *mut u32),*((a1 + 0x2114) as *mut u32));
          if (SUB168(v68._0_16_,0) == 0 || ((**((SUB168(v68._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v24), v103 != 0xb408a4d9042af35f as *mut *const () || CONCAT71(v102,v24) != 0x7e7e69e1564a67fc)) {
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
          }
          __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13default_model(&mut v21,SUB168(v68._0_16_,0),v61);
          v60 = CONCAT71(v96,v21) as [u8; 8];
        }
      }
      if v60 != 0 {
        /* kuna: unstructured goto to label_10262fae0 */ panic!("kuna: unstructured goto to label_10262fae0");
      }
      v51 = 0;
// label_10262fd04:
      v47 = 0;
// label_10262fd10:
      v54 = core::ptr::null_mut__;
      v18 = 0xff;
    }
    __RNvCs8IpwkmZUuEM_11thread_view18model_error_report(v15,a2,v54);
    if (v18 != 0xff && (0x19 <= (v18 as u8))) {
      v61 = *(v31 as *mut i64);
      *(v31 as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v18 as u64 | 8);
      }
    }
    a6 = &mut v24 as *mut *const ();
    __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(&mut v24,a2);
    v61 = CONCAT71(v102,v24);
    if v61 == -1 {
      if 4 <= ((v49 - 2) as u64) {
        v57 = a2;
        if v49 != 0 {
          v57 = a2[1] as *mut u64;
        }
        if *v57 == 3 {
          if v47 {
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v34,0x107e45863,0x1a,0x109637a20);
            v118 = 0;
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v7,0x107e45d38,0x12);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
            if v52 != core::ptr::null_mut__ {
              *v52 = 1;
              v52[1] = 1;
              v31 = SUB168(v7._0_16_,8);
              v112 = SUB167(v7._0_16_,1);
              v18 = SUB161(v7._0_16_,0);
              v44 = v23;
              if v117 == v35 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v35);
              }
              v56 = (v116 + v117 * 0x28) as *mut u64;
              *v56 = CONCAT71(v112,v18);
              v56[1] = v31 as u64;
              v56[2] = v44 as u64;
              v56[3] = v52 as u64;
              v56[4] = 0x109643b38;
              v117 += 1;
              v54 = v34;
              /* kuna: unstructured goto to label_1026303cc */ panic!("kuna: unstructured goto to label_1026303cc");
            }
            /* kuna: unstructured goto to label_102630b18 */ panic!("kuna: unstructured goto to label_102630b18");
          }
          if v51 & 1 != 0 { // branch-flip
            __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError7message(&mut v18,a2);
            v59 = v44;
            if CONCAT71(v112,v18) != -1 { // branch-flip
              v7._1_7_ = v112;
              v7[0] = v18 as u8;
              v32 = v31;
            }
            else {
              v11 = v31;
              __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(v7,v44,0,1,1);
              v9 = v32;
              a6 = v32;
              if v7._0_8_ == 1 {
                /* kuna: unstructured goto to label_102630b4c */ panic!("kuna: unstructured goto to label_102630b4c");
              }
              v10 = v23;
              if v59 != core::ptr::null_mut__ {
                memcpy(v23,v11,v59 as u64);
              }
              v32 = v10;
              v7._0_8_ = v9 as [u8; 8];
            }
            v23 = v59;
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(v46,v7,0x109637a08);
            v119 = 0;
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView29configure_provider_suggestion0EB19_(a0,v46,0x107e45d38,0x12);
          }
          else {
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView22session_expired_report(a0,a1);
          }
// label_1026303d8:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8IpwkmZUuEM_11thread_view(v15);
          v3 = CONCAT71(v96,v21) as *mut i64;
          /* kuna: unstructured goto to label_1026303e8 */ panic!("kuna: unstructured goto to label_1026303e8");
        }
      }
      v1 = 0;
      if v28 != 0xffffffffffffffff as *mut *const () {
        v1 = v101;
      }
      if v1 & 1 != 0 {
        v31 = v28;
        v44 = v94;
        v113 = v95;
        memcpy(v7,v15,0x130);
        v112 = 0x80000000000000;
        v18 = 3;
        __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(v15,v7,0x107e4587d,5,&mut v18);
      }
      if 3 <= v49 { // branch-flip
        if ((v49 - 3) as u64) <= 1 {
          /* kuna: unstructured goto to label_1026302dc */ panic!("kuna: unstructured goto to label_1026302dc");
        }
// label_10263088c:
        v101 = 0;
        if v51 & 1 != 0 { // branch-flip
          if (CONCAT71(v96,v21) != 0 && (__RNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB7_10ThreadView22report_for_model_errorse_0B7_(&mut v18,&mut v21), v44 != 0xffffffffffffffff as *mut *const ())) {
            v59 = v31;
            v5 = CONCAT71(v112,v18);
            memcpy(v7,v15,0x130);
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView22report_for_model_errorsf_0EB19_(v15,v7,v5,v59,&mut v44);
          }
        }
        else if (CONCAT71(v96,v21) != 0 && (__RNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB7_10ThreadView22report_for_model_errorsb_0B7_(&mut v21) & 1 != 0)) {
          memcpy(v7,v15,0x130);
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView22report_for_model_errorsh_0EB19_(v15,v7,0x107e45882,0xd);
          /* kuna: unstructured goto to label_1026309cc */ panic!("kuna: unstructured goto to label_1026309cc");
        }
// label_10263099c:
        memcpy(v7,v15,0x130);
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView29configure_provider_suggestion0EB19_(v15,v7,0x107e45d38,0x12);
      }
      else {
        v57 = a2; // branch-flip
        if v49 != 0 {
          if v49 == 1 {
            v57 = a2[1] as *mut u64;
            /* kuna: unstructured goto to label_102630090 */ panic!("kuna: unstructured goto to label_102630090");
          }
// label_1026305c4:
          memcpy(v7,v15,0x130);
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v18,0x107e458ba,0xc);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v52 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102630b18 */ panic!("kuna: unstructured goto to label_102630b18");
          }
          *v52 = 1;
          v52[1] = 1;
          v103 = v31;
          v102 = v112;
          v24 = v18;
          v104 = v44;
          if v82 == v17 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
          }
          v56 = (v81 + v82 * 0x28) as *mut u64;
          *v56 = CONCAT71(v102,v24);
          v56[1] = v103 as u64;
          v56[2] = v104 as u64;
          v56[3] = v52 as u64;
          v56[4] = 0x109643a48;
          v82 += 1;
// label_102630670:
          memcpy(v15,v7,0x130);
        }
        else {
// label_102630090:
          v58 = *v57;
          v49 = v58 - 0xf;
          if v58 <= 0xe {
            v49 = 2;
          }
          if v49 != 1 { // branch-flip
            if (v49 != 2 || (v58 != 4)) {
              if v62 <= 0x19 {
                if v62 <= 1 {
                  /* kuna: unstructured goto to label_1026305c4 */ panic!("kuna: unstructured goto to label_1026305c4");
                }
                if v62 == 7 {
                  /* kuna: unstructured goto to label_10263088c */ panic!("kuna: unstructured goto to label_10263088c");
                }
              }
// label_1026302dc:
              __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError5retry(v7,a2);
              if 1 <= (v7._0_8_ as i64) { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,(v7._0_8_ as i64) << 4,8);
              }
              else if v7._0_8_ == 0xfffffffffffffffe {
                /* kuna: unstructured goto to label_1026309cc */ panic!("kuna: unstructured goto to label_1026309cc");
              }
              memcpy(v7,v15,0x130);
              v5 = v71;
              v57 = v45;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v18,0x107e345c8,5);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
              if v53 != core::ptr::null_mut__ {
                v68._8_8_ = 1;
                v68._0_8_ = 1;
                *v53 = v68._0_16_;
                *(v53[1] as *mut *mut u64) = v57;
                *(&mut v53[1][8] as *mut u64) = v5;
                v103 = v31;
                v102 = v112;
                v24 = v18;
                v104 = v44;
                if v82 == v17 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
                }
                v52 = (v81 + v82 * 0x28) as *mut u64;
                *v52 = CONCAT71(v102,v24);
                v52[1] = v103 as u64;
                v52[2] = v104 as u64;
                v52[3] = v53 as u64;
                v52[4] = 0x109643ad8;
                v82 += 1;
                memcpy(v15,v7,0x130);
                memcpy(a0,v15,0x130);
                v3 = CONCAT71(v96,v21) as *mut i64;
                if v3 != core::ptr::null_mut__ {
                  v49 = *v3;
                  *v3 = v49 + -1;
                  LORelease();
                  if v49 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v21);
                  }
                  v49 = *(v41 as *mut i64);
                  *(v41 as *mut i64) = v49 + -1;
                  LORelease();
                  if v49 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v41);
                  }
                }
                if (v28 != 0xffffffffffffffff as *mut *const ()) & (v1 ^ 0xff) != 0 {
                  if v28 != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v28,1);
                    return;
                  }
                  return;
                }
                return;
              }
              /* kuna: unstructured goto to label_102630b24 */ panic!("kuna: unstructured goto to label_102630b24");
            }
            if v47 {
              __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v36,0x107e4588f,0x2b,0x109637a38);
              v120 = 0;
              __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView22report_for_model_errorsa_0EB19_(v7,v36,0x107e45021,0xc);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8IpwkmZUuEM_11thread_view(v15);
              /* kuna: unstructured goto to label_102630670 */ panic!("kuna: unstructured goto to label_102630670");
            }
            if ((v51 & 1 != 0 || (CONCAT71(v96,v21) == 0)) || (__RNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB7_10ThreadView22report_for_model_errorsb_0B7_(&mut v21) & 1 == 0)) {
              /* kuna: unstructured goto to label_10263099c */ panic!("kuna: unstructured goto to label_10263099c");
            }
            memcpy(v7,v15,0x130);
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView22report_for_model_errorsc_0EB19_(v15,v7,0x107e45882,0xd);
          }
          else {
            if v51 & 1 != 0 {
              /* kuna: unstructured goto to label_10263099c */ panic!("kuna: unstructured goto to label_10263099c");
            }
            memcpy(v7,v15,0x130);
            v62 = **((a1 + 0x2100) as *mut *mut u64);
            **((a1 + 0x2100) as *mut *mut u64) = v62 + 1;
            if 0xffffffffffffffff <= v62 {
              (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
              return;
            }
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport10suggestionReNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB19_10ThreadView22report_for_model_errors9_0EB19_(v15,v7,0x107e45000,7,*((a1 + 0x2100) as *mut u64),*((a1 + 0x2108) as *mut u64));
          }
        }
      }
// label_1026309cc:
      memcpy(a0,v15,0x130);
      v3 = CONCAT71(v96,v21) as *mut i64;
      if v3 != core::ptr::null_mut__ {
        v49 = *v3;
        *v3 = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v21);
        }
        v49 = *(v41 as *mut i64);
        *(v41 as *mut i64) = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v41);
        }
      }
      if v28 == 0xffffffffffffffff as *mut *const () {
        v1 = 1;
      }
      if v1 & 1 != 0 {
        /* kuna: unstructured goto to label_102630a40 */ panic!("kuna: unstructured goto to label_102630a40");
      }
// label_102630a3c:
      if v28 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v28,1);
      }
// label_102630a40:
      v62 = *v45;
      *v45 = v62 - 1;
      if v62 - 1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v45);
        return;
      }
      return;
    }
    v9 = v104;
    v59 = v103;
    if v61 != 0 { // branch-flip
      if v61 != 1 {
        memcpy(a0,v15,0x130);
// label_1026302b0:
        if v59 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v59,1);
        }
        v3 = CONCAT71(v96,v21) as *mut i64;
// label_1026303e8:
        if v3 != core::ptr::null_mut__ {
          v49 = *v3;
          *v3 = v49 + -1;
          LORelease();
          if v49 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v21);
          }
          v49 = *(v41 as *mut i64);
          *(v41 as *mut i64) = v49 + -1;
          LORelease();
          if v49 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v41);
          }
        }
        if v28 == 0xffffffffffffffff as *mut *const () {
          /* kuna: unstructured goto to label_102630a40 */ panic!("kuna: unstructured goto to label_102630a40");
        }
        /* kuna: unstructured goto to label_102630a3c */ panic!("kuna: unstructured goto to label_102630a3c");
      }
      memcpy(v7,v15,0x130);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v18,0x107e45021,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        *v52 = 1;
        v52[1] = 1;
        v6._1_7_ = v112;
        v6[0] = v18;
        v6._8_8_ = v31 as u64;
        v121 = v44;
        if v82 == v17 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
        }
        v56 = (v81 + v82 * 0x28) as *mut u64;
        *v56 = v6._0_8_;
        v56[1] = v6._8_8_;
        v56[2] = v121 as u64;
        v56[3] = v52 as u64;
        v56[4] = 0x109643958;
        v82 += 1;
        memcpy(&mut v18,v7,0x130);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v7,0x107e45d38,0x12);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v52 != core::ptr::null_mut__ {
          *v52 = 1;
          v52[1] = 1;
          v6._0_16_ = v7._0_16_;
          v121 = v23;
          if v115 == v33 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v33);
          }
          v56 = (v114 + v115 * 0x28) as *mut u64;
          *v56 = v6._0_8_;
          v56[1] = v6._8_8_;
          v56[2] = v121 as u64;
          v56[3] = v52 as u64;
          v56[4] = 0x109643b38;
          v115 += 1;
          memcpy(a0,&mut v18,0x130);
          /* kuna: unstructured goto to label_1026302b0 */ panic!("kuna: unstructured goto to label_1026302b0");
        }
      }
    }
    else if v103 != 0xffffffffffffffff as *mut *const () { // branch-flip
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v37,0x107e4580e,0x42,0x1096379f0);
      v108 = 0;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v7,0x107e45850,0x13);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
      if v52 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
        /* kuna: unstructured goto to label_102630b40 */ panic!("kuna: unstructured goto to label_102630b40");
      }
      v4._8_8_ = v104 as u64;
      v4._0_8_ = v103 as u64;
      *v52 = 1;
      v52[1] = 1;
      *(&mut v52[2] as *mut [u8; 16]) = v4._0_16_;
      v52[4] = v105;
      v31 = SUB168(v7._0_16_,8);
      v112 = SUB167(v7._0_16_,1);
      v18 = SUB161(v7._0_16_,0);
      v44 = v23;
      if v107 == v38 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v38);
      }
      v56 = (v106 + v107 * 0x28) as *mut u64;
      *v56 = CONCAT71(v112,v18);
      v56[1] = v31 as u64;
      v56[2] = v44 as u64;
      v56[3] = v52 as u64;
      v56[4] = 0x1096438f8;
      v107 += 1;
      memcpy(v7,v37,0x130);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v18,0x107e45d38,0x12);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        *v52 = 1;
        v52[1] = 1;
        v6._1_7_ = v112;
        v6[0] = v18;
        v6._8_8_ = v31 as u64;
        v121 = v44;
        if v82 == v17 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
        }
        v56 = (v81 + v82 * 0x28) as *mut u64;
        *v56 = v6._0_8_;
        v56[1] = v6._8_8_;
        v56[2] = v121 as u64;
        v56[3] = v52 as u64;
        v56[4] = 0x109643b38;
        v82 += 1;
        v54 = v7;
        /* kuna: unstructured goto to label_1026303cc */ panic!("kuna: unstructured goto to label_1026303cc");
      }
    }
    else {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v39,0x107e457de,0x30,0x1096379d8);
      v111 = 0;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v7,0x107e346d3,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v52 != core::ptr::null_mut__ {
        *v52 = 1;
        v52[1] = 1;
        v31 = SUB168(v7._0_16_,8);
        v112 = SUB167(v7._0_16_,1);
        v18 = SUB161(v7._0_16_,0);
        v44 = v23;
        if v110 == v40 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v40);
        }
        v56 = (v109 + v110 * 0x28) as *mut u64;
        *v56 = CONCAT71(v112,v18);
        v56[1] = v31 as u64;
        v56[2] = v44 as u64;
        v56[3] = v52 as u64;
        v56[4] = 0x109643928;
        v110 += 1;
        v54 = v39;
// label_1026303cc:
        memcpy(a0,v54,0x130);
        /* kuna: unstructured goto to label_1026303d8 */ panic!("kuna: unstructured goto to label_1026303d8");
      }
    }
// label_102630b18:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  else {
    v55 = v62 - 0xf;
    if v62 <= 0xe {
      v55 = 2;
    }
    if 9 <= v55 || 1 << (v55 & 0x3f) & 0x148 == 0 {
      /* kuna: unstructured goto to label_10262f1e0 */ panic!("kuna: unstructured goto to label_10262f1e0");
    }
// label_10262f3a8:
    (**((*((a1 + 0x2108) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v18,*((a1 + 0x2100) as *mut i64) + (*((*((a1 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*(a6 as *mut i64));
    v13 = v96;
    v12 = v21;
    v55 = *v45;
    *v45 = v55 + 1;
    if 0xffffffffffffffff <= v55 {
      (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
      return;
    }
    v6._8_8_ = v71;
    v6._0_8_ = v45 as u64;
    v61 = CONCAT71(v112,v18);
    if 2 <= v61 { // branch-flip
      if ((v61 - 2) as u64) <= 2 {
        v55 = *v45;
        *v45 = v55 - 1;
        if v55 - 1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(v6);
        }
        if ((v49 - 2) as u64) <= 1 {
          /* kuna: unstructured goto to label_10262f974 */ panic!("kuna: unstructured goto to label_10262f974");
        }
        if v49 != 0 {
          /* kuna: unstructured goto to label_10262f1d8 */ panic!("kuna: unstructured goto to label_10262f1d8");
        }
        /* kuna: unstructured goto to label_10262f1e0 */ panic!("kuna: unstructured goto to label_10262f1e0");
      }
      v21 = SUB81(v31,0);
      v96 = ((v31 as u64) >> 8) as [u8; 7];
      if v61 != 5 { // branch-flip
        v103 = v44;
        v104 = v113;
        v32 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v7._0_8_ = &mut v24 as [u8; 8];
        v24 = v21;
        v102 = v96;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x1093631dd,v7);
        v96 = v13;
        v21 = v12;
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v14,v25,0x1096379a8);
        v68._0_16_ = v6._0_16_;
        v79 = 0;
        v5 = v6._0_8_;
        v62 = *(v6._0_8_ as *mut u64);
        *(v6._0_8_ as *mut u64) = v62 + 1;
        if 0xffffffffffffffff <= v62 {
          (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
          return;
        }
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v7,0x107e345c8,5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
        if v53 != core::ptr::null_mut__ {
          v67._8_8_ = 1;
          v67._0_8_ = 1;
          v70 = SUB168(v68._0_16_,8);
          *v53 = v67._0_16_;
          *(v53[1] as *mut u64) = v5;
          *(&mut v53[1][8] as *mut u64) = v70;
          v15._0_16_ = v7._0_16_;
          v99 = v23;
          if v78 == v26 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v26);
          }
          v60 = v14 as [u8; 8];
          v52 = (v77 + v78 * 0x28) as *mut u64;
          *v52 = v15._0_8_;
          v52[1] = v15._8_8_;
          v52[2] = v99 as u64;
          v52[3] = v53 as u64;
          v52[4] = 0x1096438c8;
          v78 += 1;
          memcpy(&mut v16,v27,0x120);
          v59 = v76;
          if 0x19 <= (v24 as u8) {
            v49 = *(v103 as *mut i64);
            *(v103 as *mut i64) = v49 + -1;
            LORelease();
            if v49 == 1 {
              v54 = &mut v24;
// label_10262f920:
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v54 as u64 | 8);
            }
          }
          /* kuna: unstructured goto to label_10262f794 */ panic!("kuna: unstructured goto to label_10262f794");
        }
      }
      else {
        v97 = v44;
        v41 = v113;
        v32 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v7._0_8_ = &mut v21 as [u8; 8];
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v22,0x1093631c3,v7);
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(v7,v22,0x109637990);
        v68._0_16_ = v6._0_16_;
        v5 = v6._0_8_;
        v62 = *(v6._0_8_ as *mut u64);
        *(v6._0_8_ as *mut u64) = v62 + 1;
        if 0xffffffffffffffff <= v62 {
          (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
          return;
        }
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v15,0x107e345c8,5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
        if v53 != core::ptr::null_mut__ {
          v65._8_8_ = 1;
          v65._0_8_ = 1;
          v70 = SUB168(v68._0_16_,8);
          *v53 = v65._0_16_;
          *(v53[1] as *mut u64) = v5;
          *(&mut v53[1][8] as *mut u64) = v70;
          v103 = SUB168(v15._0_16_,8);
          v102 = SUB167(v15._0_16_,1);
          v24 = SUB161(v15._0_16_,0);
          v104 = v99;
          if v82 == v17 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
          }
          v52 = (v81 + v82 * 0x28) as *mut u64;
          *v52 = CONCAT71(v102,v24);
          v52[1] = v103 as u64;
          v52[2] = v104 as u64;
          v52[3] = v53 as u64;
          v52[4] = 0x1096438c8;
          v82 += 1;
          v59 = v32;
          v60 = v7._0_8_;
          memcpy(&mut v16,&mut v23,0x120);
          if 0x19 <= (v21 as u8) {
            v49 = *(v97 as *mut i64);
            *(v97 as *mut i64) = v49 + -1;
            LORelease();
            if v49 == 1 {
              v54 = &mut v21;
              /* kuna: unstructured goto to label_10262f920 */ panic!("kuna: unstructured goto to label_10262f920");
            }
          }
          /* kuna: unstructured goto to label_10262f794 */ panic!("kuna: unstructured goto to label_10262f794");
        }
      }
    }
    else if v61 != 0 { // branch-flip
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v7,0x107e45955,0x30,0x109637ab0);
      v83 = 0;
      v62 = **((a1 + 0x2100) as *mut *mut u64);
      **((a1 + 0x2100) as *mut *mut u64) = v62 + 1;
      if 0xffffffffffffffff <= v62 {
        (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
        return;
      }
      v68._0_16_ = *((a1 + 0x2100) as *mut [u8; 16]);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v15,0x107e45000,7);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v53 != core::ptr::null_mut__ {
        v66._8_8_ = 1;
        v66._0_8_ = 1;
        v69 = SUB168(v68._0_16_,0);
        v70 = SUB168(v68._0_16_,8);
        *v53 = v66._0_16_;
        *(v53[1] as *mut u64) = v69;
        *(&mut v53[1][8] as *mut u64) = v70;
        v103 = SUB168(v15._0_16_,8);
        v102 = SUB167(v15._0_16_,1);
        v24 = SUB161(v15._0_16_,0);
        v104 = v99;
        if v82 == v17 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v17);
        }
        v52 = (v81 + v82 * 0x28) as *mut u64;
        *v52 = CONCAT71(v102,v24);
        v52[1] = v103 as u64;
        v52[2] = v104 as u64;
        v52[3] = v53 as u64;
        v52[4] = 0x109643b08;
        v82 += 1;
        v52 = v7 as *mut u64;
        v59 = v32;
        v60 = v7._0_8_;
// label_10262f780:
        memcpy(&mut v16,&mut v52[2],0x120);
// label_10262f794:
        *a0 = v60;
        a0[1] = v59 as u64;
        memcpy(&mut a0[2],&mut v16,0x120);
        v49 = *(v6._0_8_ as *mut i64);
        *(v6._0_8_ as *mut i64) = v49 + -1;
        if v49 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(v6);
        }
        /* kuna: unstructured goto to label_102630a40 */ panic!("kuna: unstructured goto to label_102630a40");
      }
    }
    else {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(&mut v19,0x107e450b8,0x11,0x109637978);
      v68._0_16_ = v6._0_16_;
      v75 = 0;
      v5 = v6._0_8_;
      v62 = *(v6._0_8_ as *mut u64);
      *(v6._0_8_ as *mut u64) = v62 + 1;
      if 0xffffffffffffffff <= v62 {
        (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
        return;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v7,0x107e345c8,5);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v53 != core::ptr::null_mut__ {
        v64._8_8_ = 1;
        v64._0_8_ = 1;
        v70 = SUB168(v68._0_16_,8);
        *v53 = v64._0_16_;
        *(v53[1] as *mut u64) = v5;
        *(&mut v53[1][8] as *mut u64) = v70;
        v15._0_16_ = v7._0_16_;
        v99 = v23;
        if v74 == v20 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v20);
        }
        v52 = (v73 + v74 * 0x28) as *mut u64;
        *v52 = v15._0_8_;
        v52[1] = v15._8_8_;
        v52[2] = v99 as u64;
        v52[3] = v53 as u64;
        v52[4] = 0x1096438c8;
        v74 += 1;
        v52 = &mut v19;
        v59 = v72;
        v60 = v19 as [u8; 8];
        /* kuna: unstructured goto to label_10262f780 */ panic!("kuna: unstructured goto to label_10262f780");
      }
    }
  }
// label_102630b24:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
  (*(SoftwareBreakpoint(1,0x102630b34) as *mut *const ()))();
  return;
}