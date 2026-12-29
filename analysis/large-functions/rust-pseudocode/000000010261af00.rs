// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10261af00
// Symbol: __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView32report_unresolved_selected_model
// Demangled: <thread_view::ThreadView>::report_unresolved_selected_model

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView32report_unresolved_selected_model(mut a0: i64, mut a1: u8, mut a2: *mut i64) // return-dupe x9
{
  let mut v1: [u8; 16]; // q0 | ram 0x109635e10 | stack - 0x1bf0 | x1:x0
  let mut v2: [u8; 16]; // stack - 0x1f8 | x1:x0
  let mut v3: u64; // ram 0x109635e20 | stack - 0x17f0 | stack - 0xa8 | x23 | x28
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x17f0 | stack - 0x17f8 | stack - 0x1800 | stack - 0x1970 | stack - 0x200 | x8
  let mut v5: [u8; 16]; // d0 | q0 | ram 0x109635e10 | stack - 0x17f8 | stack - 0x1800 | stack - 0x1970 | stack - 0x1bf0 | stack - 0x200 | w8 | x1 | x8 | x9
  let mut v6: [u8; 8]; // d0 | q0 | stack - 0x1800 | stack - 0x1970 | stack - 0x90 | w8 | x1 | x8
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x1800 | stack - 0x1970 | stack - 0x200 | w8 | x1 | x8
  let mut v8: *mut i64; // q0 | stack - 0x88 | x20 | x8 | x9
  let mut v9: [u8; 176]; // stack - 0x1bd0
  let mut v10: i64; // stack - 0x1b20 | x8
  let mut v11: [u8; 16]; // d1 | q1 | stack - 0x17e8 | stack - 0x17f0 | stack - 0x1958 | stack - 0x1960 | stack - 0x1f0 | x8 | x9
  let mut v12: *mut i64; // d1 | stack - 0x1960 | x8 | x9
  let mut v13: i64; // stack - 0x150 | x8
  let mut v14: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x10776ab20 | ram 0x10776ab28 | ram 0x109635e20 | stack - 0x17e8 | stack - 0x17f0 | stack - 0x1958 | stack - 0x1960 | stack - 0x1f0 | stack - 0x1f8 | x28 | x8
  let mut v15: [u8; 176]; // stack - 0x1930
  let mut v16: i64; // stack - 0x1880 | x8
  let mut v17: [u8; 16]; // q0 | stack - 0x90 | stack - 0xb0 | x1 | x23
  let mut v18: [u8; 17]; // stack - 0x71
  let mut v19: [u8; 176]; // stack - 0x330
  let mut v20: i64; // stack - 0x280 | x8
  let mut v21: [u8; 296]; // stack - 0x1aa0
  let mut v22: [u8; 1752]; // stack - 0x1738
  let mut v23: u8; // stack - 0x17c0 | stack - 0x1bd1 | w1 | w21
  let mut v24: [u64; 16]; // stack - 0x1d0 | x8
  let mut v25: [u8; 16]; // q0 | stack - 0xb0 | stack - 0xd0
  let mut v26: i64; // stack - 0x1800 | stack - 0x1970 | tmp_ldxn | x10 | x8
  let mut v27: *mut *mut i64; // x0
  let mut v28: *mut [u8; 16]; // x0 | x21 | x8
  let mut v29: u64; // x0 | x24
  let mut v30: *mut i64; // stack - 0x1800 | stack - 0x88 | x0 | x20 | x8
  let mut v31: *mut u8; // x1 | x8
  let mut v32: *mut u64; // x0 | x21 | x8
  let mut v33: *mut u64; // x8
  let mut v34: u64; // x0 | x23 | x9
  let mut v35: *mut *const (); // pc | x9
  let mut v36: i64; // stack - 0x1800 | stack - 0x1970 | stack - 0x200 | tmp_ldxn | x22 | x8
  let mut v37: [u8; 16]; // d1 | q1
  let mut v38: [u8; 16]; // d1 | q1
  let mut v39: u64; // d0 | stack - 0x1bf0
  let mut v40: u64; // q0 | stack - 0x1be8
  let mut v41: i64; // stack - 0x1b18 | x8
  let mut v42: i64; // stack - 0x1b10 | x23 | x8
  let mut v43: u8; // stack - 0x1aa8
  let mut v44: u8; // stack - 0x1978
  let mut v45: u64; // q1 | stack - 0x17e8 | stack - 0x1958 | stack - 0x1e8
  let mut v46: i64; // stack - 0x1950 | x1
  let mut v47: u64; // stack - 0x1948
  let mut v48: u64; // stack - 0x1940 | x8
  let mut v49: i64; // stack - 0x1878 | x8
  let mut v50: i64; // stack - 0x1870 | x23 | x8
  let mut v51: u8; // stack - 0x1808
  let mut v52: *mut u8; // stack - 0x17e0
  let mut v53: u64; // d0 | ram 0x10776b560 | stack - 0x17d8 | stack - 0x1948
  let mut v54: u64; // q0 | ram 0x10776b568 | stack - 0x17d0 | stack - 0x1940 | x8
  let mut v55: u64; // stack - 0x17c8 | stack - 0x1d0 | x8
  let mut v56: u64; // stack - 0x17c0
  let mut v57: u64; // d0 | ram 0x107e309f0 | ram 0x107e309f8 | stack - 0x17b8
  let mut v58: u64; // stack - 0x17b0
  let mut v59: *mut u8; // stack - 0x17a8 | x9
  let mut v60: *mut u8; // stack - 0x17a0 | x8
  let mut v61: u64; // stack - 0x1798
  let mut v62: u64; // stack - 0x1060
  let mut v63: i64; // stack - 0x278 | x8
  let mut v64: i64; // stack - 0x270 | x23 | x8
  let mut v65: u8; // stack - 0x208
  let mut v66: [u8; 16]; // q0 | stack - 0x17d8 | stack - 0x1e0
  let mut v67: i64; // stack - 0x148 | x8
  let mut v68: i64; // stack - 0x140 | x23 | x8
  let mut v69: *mut i64; // stack - 0xa0 | stack - 0xc0 | x8
  let mut v70: *mut i64; // stack - 0x80 | stack - 0xa0 | x25 | x8
  let mut v71: *mut i64; // stack - 0x1960 | stack - 0x80 | x8 | x9
  
  v62 = 0;
  v36 = *a2;
  v23 = a1;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(v4,a0 + 0x290);
  if v4._0_8_ != 0 { // branch-flip
    v7._0_16_ = v4._0_16_;
    v12 = v11._0_8_ as *mut i64;
    v45 = v11._8_8_;
    if v4._0_8_ != 0 {
      /* kuna: unstructured goto to label_10261b030 */ panic!("kuna: unstructured goto to label_10261b030");
    }
// label_10261b368:
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(v4,a0 + 0x290);
    if v4._0_8_ as *mut i64 != core::ptr::null_mut__ { // branch-flip
      v7._0_16_ = v4._0_16_;
      v12 = v11._0_8_ as *mut i64;
      v45 = v11._8_8_;
      v30 = v4._0_8_ as *mut i64;
      if v4._0_8_ as *mut i64 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10261b468 */ panic!("kuna: unstructured goto to label_10261b468");
      }
// label_10261b3d8:
      v26 = *v30;
      *v30 = v26 + -1;
      LORelease();
      if v26 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v7);
      }
      v26 = *v12;
      *v12 = v26 + -1;
      LORelease();
      if v26 == 1 {
        DataMemoryBarrier(2,1);
        v27 = &mut v12;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v27); // crossjump-dupe
      }
// label_10261b5b8:
      v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
      if SUB168(v1._0_16_,0) != 0 {
        (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v5);
        if v5._8_8_ == -0x4bf75b26fbd50ca1 && v5._0_8_ == 0x7e7e69e1564a67fc {
          v34 = __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry18model_availability(SUB168(v1._0_16_,0),v36);
          if v34 & 0xff == 0 {
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(v4,a0 + 0x290);
            if v4._0_8_ != 0 { // branch-flip
              v7._0_16_ = v4._0_16_;
              v12 = v11._0_8_ as *mut i64;
              v45 = v11._8_8_;
              v36 = v4._0_8_;
            }
            else {
              (**((*((a0 + 0x2138) as *mut i64) + 0x80) as *mut *mut *const ()))(v5,*((a0 + 0x2130) as *mut i64) + (*((*((a0 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
              if v5._0_8_ != 0 { // branch-flip
                v7._0_16_ = v5._0_16_;
                v12 = v14._0_8_ as *mut i64;
                v45 = v14._8_8_;
                v36 = v5._0_8_;
              }
              else {
                v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
                if SUB168(v1._0_16_,0) == 0 {
                  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v6);
                if v8 != 0xb408a4d9042af35f as *mut i64 || v6._0_8_ != 0x7e7e69e1564a67fc {
                  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
                }
                __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13default_model(v7,SUB168(v1._0_16_,0),v36);
                v36 = v7._0_8_;
              }
            }
            if v36 != 0 {
              v11._8_8_ = v45;
              v11._0_8_ = v12 as u64;
              v4._0_16_ = v7._0_16_;
              if dat_109a3e0f8 != 0 {
                v17._8_8_ = __RNvXsr_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKeyNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
                v17._0_8_ = v4 as u64;
                v1._8_8_ = 0;
                v1._0_8_ = v8 as u64;
                v6._0_16_ = v1._0_16_ << 0x40;
                v55 = 0x107e30ede;
                v56 = 0x15;
                v58 = 0x109397927;
                v59 = v17;
                v5._0_16_ = ZEXT816(0x107e30ede) << 0x40;
                v14._8_8_ = dat_10776ab28;
                v14._0_8_ = dat_10776ab20;
                v52 = _crates_thread_view_src_composer_rs_;
                v60 = v6;
                v61 = 0x10964a4d8;
                v53 = dat_10776b560;
                v54 = dat_10776b568;
                v57 = dat_107e309f0;
                __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v18,v5);
              }
              __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector18describe_model_key(v5,v4);
              v17._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
              v17._0_8_ = v5 as u64;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x10939b89f,v17);
              if v5._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,v5._0_8_,1);
              }
              __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(v19,v6,s_109637420);
              v65 = 0;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,0x107e45021,0xc);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
              if v32 != core::ptr::null_mut__ {
                *v32 = 1;
                v32[1] = 1;
                v6._0_16_ = v5._0_16_;
                v71 = v14._0_8_ as *mut i64;
                if v64 == v20 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v20);
                }
                v33 = (v63 + v64 * 0x28) as *mut u64;
                *v33 = v6._0_8_;
                v33[1] = v8 as u64;
                v33[2] = v71 as u64;
                v33[3] = v32 as u64;
                v33[4] = 0x109643838;
                v64 += 1;
                memcpy(v5,v19,0x130);
                __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v5,a2);
                v30 = *((a0 + 0x2260) as *mut *mut i64);
                if v30 != core::ptr::null_mut__ {
                  v36 = *v30;
                  *v30 = v36 + -1;
                  LORelease();
                  if v36 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((a0 + 0x2260) as *mut u64);
                  }
                  v36 = **((a0 + 0x2270) as *mut *mut i64);
                  **((a0 + 0x2270) as *mut *mut i64) = v36 + -1;
                  LORelease();
                  if v36 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x2270);
                  }
                }
                *((a0 + 0x2260) as *mut u64) = v7._0_8_;
                *((a0 + 0x2268) as *mut u64) = v7._8_8_;
                *((a0 + 0x2270) as *mut *mut i64) = v12;
                *((a0 + 0x2278) as *mut u64) = v45;
                return;
              }
              /* kuna: unstructured goto to label_10261c03c */ panic!("kuna: unstructured goto to label_10261c03c");
            }
            if dat_109a3e0f8 != 0 {
              v2._8_8_ = 0;
              v2._0_8_ = v4._8_8_;
              v4._0_16_ = v2._0_16_ << 0x40;
              v55 = 0x107e30ede;
              v56 = 0x15;
              v58 = 0x107e4502d;
              v59 = 0x35 as *mut u8;
              v5._0_16_ = ZEXT816(0x107e30ede) << 0x40;
              v14._8_8_ = dat_10776ab28;
              v14._0_8_ = dat_10776ab20;
              v52 = _crates_thread_view_src_composer_rs_;
              v60 = v4;
              v61 = 0x10964a4d8;
              v53 = dat_10776b560;
              v54 = dat_10776b568;
              v57 = dat_107e309f8;
              __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v18,v5);
            }
            __RNvNtCs8IpwkmZUuEM_11thread_view8composer25select_model_error_report(v4);
            memcpy(v5,v4,0x130);
            if v5._0_8_ != 2 || v5._8_8_ != 0 { // branch-flip
              v6._0_16_ = ZEXT816(1) << 0x40;
              v71 = core::ptr::null_mut__;
              v12 = 0x60000020 as *mut i64;
              v7._8_8_ = 0x109638740;
              v7._0_8_ = v6 as u64;
              if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v22,v7) != 0 {
                /* kuna: unstructured goto to label_10261c04c */ panic!("kuna: unstructured goto to label_10261c04c");
              }
              v17._0_16_ = v6._0_16_;
              v70 = v71;
            }
            else {
              v17._0_8_ = 0xffffffffffffffff;
            }
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17set_error_message(a0 + 0x290,v17);
            v31 = v4;
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v31,a2); // return-dupe
            return;
          }
          if v34 as u32 & 0xff == 1 {
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5 as u64 | 8,0x107e45047,0x30);
            v5._0_8_ = 0x1d;
            __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a2,v5); // return-dupe
            return;
          }
          (**((*((a0 + 0x2108) as *mut i64) + 0x18) as *mut *mut *const ()))(v5,*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
          if v5._0_8_ == 0 {
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v21,0x107e450b8,0x11,s_109637450);
            v44 = 0;
            memcpy(v5,v21,0x130);
            if v5._0_8_ != 2 || v5._8_8_ != 0 { // branch-flip
              v7._0_16_ = ZEXT816(1) << 0x40;
              v12 = core::ptr::null_mut__;
              v11._0_8_ = 0x60000020;
              v4._8_8_ = 0x109638740;
              v4._0_8_ = v7 as u64;
              if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v22,v4) != 0 {
                /* kuna: unstructured goto to label_10261c04c */ panic!("kuna: unstructured goto to label_10261c04c");
              }
              v6._0_16_ = v7._0_16_;
              v71 = v12;
            }
            else {
              v6._0_8_ = 0xffffffffffffffff;
            }
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17set_error_message(a0 + 0x290,v6);
            v31 = v21;
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v31,a2);
            return;
          }
          if (4 <= ((v5._0_8_ - 1) as u64) && (0x19 <= v5[8])) {
            v26 = *(v14._0_8_ as *mut i64);
            *(v14._0_8_ as *mut i64) = v26 + -1;
            LORelease();
            if v26 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
            }
          }
          (**((*((a0 + 0x2108) as *mut i64) + 0xa0) as *mut *mut *const ()))(v7,*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
          v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
          if SUB168(v1._0_16_,0) != 0 {
            (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v5);
            if v5._8_8_ == -0x4bf75b26fbd50ca1 && v5._0_8_ == 0x7e7e69e1564a67fc {
              if __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry25has_model_catalog_failure(SUB168(v1._0_16_,0),v7,v36) & 1 == 0 {
                v14._8_8_ = v45;
                v14._0_8_ = v12 as u64;
                v5._0_16_ = v7._0_16_;
                v53 = v47;
                v52 = v46 as *mut u8;
                v54 = v48;
                v29 = (**((*((a0 + 0x2108) as *mut i64) + 0xb0) as *mut *mut *const ()))(*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
                (**((*((a0 + 0x2108) as *mut i64) + 0xa8) as *mut *mut *const ()))(v17,*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
                v3 = v17._8_8_;
                (**((*((a0 + 0x2108) as *mut i64) + 0xc0) as *mut *mut *const ()))(v6,*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
                v30 = v8;
                __RNvMs_NtCs8IpwkmZUuEM_11thread_view21model_access_guidanceNtB4_19ModelAccessGuidance3new(v4,v5,v29,v3,v70,v8,v71);
                if v6._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v6._0_8_,1);
                }
                if v17._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v17._0_8_,1);
                }
                v30 = __RNvCscGBhQFTJiu4_15delta_telemetry17installed_ingress() as *mut i64;
                if v30 != core::ptr::null_mut__ {
                  v5._0_8_ = v30 as u64;
                  __RINvMNtCscGBhQFTJiu4_15delta_telemetry8pipelineNtB3_16TelemetryIngress13enqueue_eventNtB3_13OutgoingEventNCINvB5_10emit_eventNtNtNtB5_6events12model_access29UserBlockedByModelAccessEventNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB37_10ThreadView32report_unresolved_selected_models2_0E0EB37_(v5,&mut v23,v24);
                  v36 = *v30;
                  *v30 = v36 + -1;
                  LORelease();
                  if v36 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCscGBhQFTJiu4_15delta_telemetry8pipeline9TelemetryE9drop_slowBK_(v5);
                  }
                }
                v56 = CONCAT71(v56._1_7_,a1);
                v14._8_8_ = v11._0_8_;
                v14._0_8_ = v4._8_8_;
                v52 = v11._8_8_ as *mut u8;
                v54 = SUB168(v66._0_16_,8);
                v53 = SUB168(v66._0_16_,0);
                v55 = v24[0];
                v5._8_8_ = v4._0_8_;
                v5._0_8_ = 0x1e;
                __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a2,v5);
                return;
              }
              __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v15,0x107e45077,0x2b,s_109637438);
              v51 = 0;
              v36 = *((a0 + 0x2100) as *mut i64);
              v26 = *((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64);
              v35 = *((*((a0 + 0x2108) as *mut i64) + 0xb0) as *mut *mut *const ());
              if (*v35)(v36 + (v26 - 1 & 0xfffffffffffffff0) + 0x10) & 1 == 0 {
                __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,0x107e450a2,0x16);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                if v32 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_10261c03c */ panic!("kuna: unstructured goto to label_10261c03c");
                }
                *v32 = 1;
                v32[1] = 1;
                v4._0_16_ = v5._0_16_;
                v11._0_8_ = v14._0_8_;
                if v50 == v16 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v16);
                }
                v28 = (v49 + v50 * 0x28) as *mut [u8; 16];
                *v28 = v4._0_16_;
                *(v28[1] as *mut u64) = v11._0_8_;
                *(&mut v28[1][8] as *mut *mut u64) = v32;
                *(v28[2] as *mut u64) = 0x109643808;
                v50 += 1;
              }
              __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v15,a2);
              if v7[0] <= 1 {
                if v7[0] == 0 {
                  return;
                }
                if v7[0] == 1 {
                  if v7._8_8_ == 0 {
                    return;
                  }
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v7._8_8_,1);
                  return;
                }
              }
              if v46 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v46,1);
              }
              if v7[8] <= 0x18 {
                return;
              }
              v36 = *v12;
              *v12 = v36 + -1;
              LORelease();
              if v36 != 1 {
                return;
              }
              v31 = v7;
              DataMemoryBarrier(2,1); // return-dupe
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v31[0x10]);
              return;
            }
          }
        }
      }
    }
    else {
      (**((*((a0 + 0x2138) as *mut i64) + 0x80) as *mut *mut *const ()))(v5,*((a0 + 0x2130) as *mut i64) + (*((*((a0 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
      if v5._0_8_ as *mut i64 != core::ptr::null_mut__ { // branch-flip
        v30 = v5._0_8_ as *mut i64;
        v7._0_16_ = v5._0_16_;
        v12 = v14._0_8_ as *mut i64;
        v45 = v14._8_8_;
      }
      else {
        v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
        if SUB168(v1._0_16_,0) == 0 {
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
        }
        (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v6);
        if v8 != 0xb408a4d9042af35f as *mut i64 || v6._0_8_ != 0x7e7e69e1564a67fc {
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
        }
        __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13default_model(v7,SUB168(v1._0_16_,0),v36);
        v30 = v7._0_8_ as *mut i64;
      }
      if v30 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10261b3d8 */ panic!("kuna: unstructured goto to label_10261b3d8");
      }
// label_10261b468:
      (**((*((a0 + 0x2108) as *mut i64) + 0x18) as *mut *mut *const ()))(v5,*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
      if 2 <= ((v5._0_8_ - 1) as u64) {
        if (5 <= (v5._0_8_ as u64) && (0x19 <= v5[8])) {
          v26 = *(v14._0_8_ as *mut i64);
          *(v14._0_8_ as *mut i64) = v26 + -1;
          LORelease();
          if v26 == 1 {
            v27 = v14 as *mut *mut i64;
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v27);
          }
        }
        /* kuna: unstructured goto to label_10261b5b8 */ panic!("kuna: unstructured goto to label_10261b5b8");
      }
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v4,0x107e45007,0x1a,s_109637408);
      v34 = **((a0 + 0x2100) as *mut *mut u64);
      **((a0 + 0x2100) as *mut *mut u64) = v34 + 1;
      if 0xffffffffffffffff <= v34 {
        (*(SoftwareBreakpoint(1,0x10261c04c) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v1._0_16_ = *((a0 + 0x2100) as *mut [u8; 16]);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,0x107e45000,7);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v28 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10261c030 */ panic!("kuna: unstructured goto to label_10261c030");
      }
      v38._8_8_ = 1;
      v38._0_8_ = 1;
      v39 = SUB168(v1._0_16_,0);
      v40 = SUB168(v1._0_16_,8);
      *v28 = v38._0_16_;
      *(v28[1] as *mut u64) = v39;
      *(&mut v28[1][8] as *mut u64) = v40;
      v7._0_16_ = v5._0_16_;
      v12 = v14._0_8_ as *mut i64;
      if v68 == v13 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v13);
      }
      v32 = (v67 + v68 * 0x28) as *mut u64;
      *v32 = v7._0_8_;
      v32[1] = v7._8_8_;
      v32[2] = v12 as u64;
      v32[3] = v28 as u64;
      v32[4] = 0x1096437d8;
      v68 += 1;
      memcpy(v5,v4,0x130);
      if v5._0_8_ == 2 && v5._8_8_ == 0 {
        v6._0_8_ = 0xffffffffffffffff;
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17set_error_message(a0 + 0x290,v6); // return-dupe
        v31 = v5;
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v31,a2);
        return;
      }
      v7._0_16_ = ZEXT816(1) << 0x40;
      v12 = core::ptr::null_mut__;
      v11._0_8_ = 0x60000020;
      v4._8_8_ = 0x109638740;
      v4._0_8_ = v7 as u64;
      if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v22,v4) == 0 {
        v6._0_16_ = v7._0_16_;
        v71 = v12;
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17set_error_message(a0 + 0x290,v6);
        v31 = v5;
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v31,a2);
        return;
      }
// label_10261c04c:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlythread_view::RevertToCursor_,0x37,v18,0x1096369d8,0x109638770);
    }
  }
  else {
    (**((*((a0 + 0x2138) as *mut i64) + 0x80) as *mut *mut *const ()))(v5,*((a0 + 0x2130) as *mut i64) + (*((*((a0 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
    if v5._0_8_ != 0 { // branch-flip
      v7._0_16_ = v5._0_16_;
      v12 = v14._0_8_ as *mut i64;
      v45 = v14._8_8_;
      v26 = v5._0_8_;
    }
    else {
      v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
      if SUB168(v1._0_16_,0) == 0 {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
      }
      (**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(v6);
      if v8 != 0xb408a4d9042af35f as *mut i64 || v6._0_8_ != 0x7e7e69e1564a67fc {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
      }
      __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13default_model(v7,SUB168(v1._0_16_,0),v36);
      v26 = v7._0_8_;
    }
    if v26 == 0 {
      /* kuna: unstructured goto to label_10261b368 */ panic!("kuna: unstructured goto to label_10261b368");
    }
// label_10261b030:
    v11._8_8_ = v45;
    v11._0_8_ = v12 as u64;
    v4._0_16_ = v7._0_16_;
    __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(v6,v4);
    v3 = dat_109635e20;
    v1._0_16_ = dat_109635e10;
    v5._0_16_ = dat_109635e10;
    v14._0_8_ = dat_109635e20;
    v34 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v6,v5);
    if v34 & 1 == 0 {
      if 0x19 <= v5[0] {
        v26 = *(v5._8_8_ as *mut i64);
        *(v5._8_8_ as *mut i64) = v26 + -1;
        LORelease();
        if v26 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5 as u64 | 8);
        }
      }
      if 0x19 <= v6[0] {
        v26 = *v8;
        *v8 = v26 + -1;
        LORelease();
        if v26 == 1 {
          DataMemoryBarrier(2,1);
          v27 = &mut v8;
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v27); // crossjump-dupe
        }
      }
      /* kuna: unstructured goto to label_10261b320 */ panic!("kuna: unstructured goto to label_10261b320");
    }
    if 0x19 <= v5[0] {
      v26 = *(v5._8_8_ as *mut i64);
      *(v5._8_8_ as *mut i64) = v26 + -1;
      LORelease();
      if v26 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5 as u64 | 8);
      }
    }
    if 0x19 <= v6[0] {
      v26 = *v8;
      *v8 = v26 + -1;
      LORelease();
      if v26 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v8);
      }
    }
    v2._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v36 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
    if SUB168(v2._0_16_,0) != 0 {
      (**((SUB168(v2._0_16_,8) + 0x18) as *mut *mut *const ()))(v5);
      if v5._8_8_ != -0x4bf75b26fbd50ca1 || v5._0_8_ != 0x7e7e69e1564a67fc {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32810,0x33,0x10962ffc0); // return-dupe
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
      }
      v5._0_16_ = v1._0_16_;
      v14._0_8_ = v3;
      v30 = __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry8provider(SUB168(v2._0_16_,0),v5) as *mut i64;
      if v30 == core::ptr::null_mut__ {
        if 0x19 <= v5[0] {
          v26 = *(v5._8_8_ as *mut i64);
          *(v5._8_8_ as *mut i64) = v26 + -1;
          LORelease();
          if v26 == 1 {
            DataMemoryBarrier(2,1);
            v27 = (v5 as u64 | 8) as *mut *mut i64;
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v27);
          }
        }
// label_10261b320:
        v26 = *(v4._0_8_ as *mut i64);
        *(v4._0_8_ as *mut i64) = v26 + -1;
        LORelease();
        if v26 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v4);
        }
        v26 = *(v11._0_8_ as *mut i64);
        *(v11._0_8_ as *mut i64) = v26 + -1;
        LORelease();
        if v26 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v11);
        }
        /* kuna: unstructured goto to label_10261b368 */ panic!("kuna: unstructured goto to label_10261b368");
      }
      v34 = (**((v30[1] + 0x30) as *mut *mut *const ()))(*v30 + (*((v30[1] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v36);
      if 0x19 <= v5[0] {
        v26 = *(v5._8_8_ as *mut i64);
        *(v5._8_8_ as *mut i64) = v26 + -1;
        LORelease();
        if v26 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5 as u64 | 8);
        }
      }
      if v34 & 1 != 0 {
        /* kuna: unstructured goto to label_10261b320 */ panic!("kuna: unstructured goto to label_10261b320");
      }
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v9,0x107e44fe6,0x1a,s_1096373f0);
      v43 = 0;
      v34 = **((a0 + 0x2100) as *mut *mut u64);
      **((a0 + 0x2100) as *mut *mut u64) = v34 + 1;
      if 0xffffffffffffffff <= v34 {
        (*(SoftwareBreakpoint(1,0x10261c04c) as *mut *const ()))();
        return;
      }
      v1._0_16_ = *((a0 + 0x2100) as *mut [u8; 16]);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,0x107e45000,7);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      if v28 != core::ptr::null_mut__ {
        v37._8_8_ = 1;
        v37._0_8_ = 1;
        v39 = SUB168(v1._0_16_,0);
        v40 = SUB168(v1._0_16_,8);
        *v28 = v37._0_16_;
        *(v28[1] as *mut u64) = v39;
        *(&mut v28[1][8] as *mut u64) = v40;
        v6._0_16_ = v5._0_16_;
        v71 = v14._0_8_ as *mut i64;
        if v42 == v10 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v10);
        }
        v32 = (v41 + v42 * 0x28) as *mut u64;
        *v32 = v6._0_8_;
        v32[1] = v8 as u64;
        v32[2] = v71 as u64;
        v32[3] = v28 as u64;
        v32[4] = 0x109643868;
        v42 += 1;
        memcpy(v5,v9,0x130);
        if v5._0_8_ == 2 && v5._8_8_ == 0 {
          v25._0_8_ = 0xffffffffffffffff;
// label_10261bd40:
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17set_error_message(a0 + 0x290,v25);
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,v5,a2);
          v36 = *(v4._0_8_ as *mut i64);
          *(v4._0_8_ as *mut i64) = v36 + -1;
          LORelease();
          if v36 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v4);
          }
          v36 = *(v11._0_8_ as *mut i64);
          *(v11._0_8_ as *mut i64) = v36 + -1;
          LORelease();
          if v36 != 1 {
            return;
          }
          v31 = v4;
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v31[0x10]);
          return;
        }
        v17._0_16_ = ZEXT816(1) << 0x40;
        v70 = core::ptr::null_mut__;
        v71 = 0x60000020 as *mut i64;
        v8 = 0x109638740 as *mut i64;
        v6._0_8_ = v17 as [u8; 8];
        if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v22,v6) == 0 {
          v25._0_16_ = v17._0_16_;
          v69 = v70;
          /* kuna: unstructured goto to label_10261bd40 */ panic!("kuna: unstructured goto to label_10261bd40");
        }
        /* kuna: unstructured goto to label_10261c04c */ panic!("kuna: unstructured goto to label_10261c04c");
      }
// label_10261c030:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_10261c03c:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      (*(SoftwareBreakpoint(1,0x10261c04c) as *mut *const ()))();
      return;
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32810,0x33,0x10962ffc0);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60);
}