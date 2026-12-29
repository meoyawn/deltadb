// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::model_error_report
// Address: 0x1025fb1a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view18model_error_report(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut struct_112) // return-dupe x6
{
  let mut v1: *mut *mut u64; // stack - 0x2a0 | stack - 0x300 | stack - 0x310 | x22 | x8
  let mut v2: *mut *mut u64; // stack - 0x310
  let mut v3: *mut u64; // stack - 0x170 | x1 | x8 | x9
  let mut v4: *mut u64; // stack - 0x170 | stack - 0xc0 | x27 | x8 | x9
  let mut v5: [u8; 16]; // d0 | q0 | q1 | ram 0x109636598 | stack - 0x118 | stack - 0x120 | stack - 0x70 | stack - 0x78 | stack - 0xb8 | stack - 0xc0 | stack - 0xd0 | stack - 0xd8 | w8 | x8
  let mut v6: *mut *mut u64; // d0 | stack - 0x2b0 | stack - 0x310 | x8
  let mut v7: i64; // d1 | stack - 0x138 | stack - 0x2c0 | x0
  let mut v8: *mut u64; // stack - 0x78 | x1
  let mut v9: *mut u64; // stack - 0x178 | x0 | x20 | x27
  let mut v10: *mut u64; // stack - 0xd8
  let mut v11: i64; // tmp_ldxn | x23 | x8
  let mut v12: *mut struct_12; // x0 | x22
  let mut v13: *mut u64; // stack - 0x70 | x0 | x20
  let mut v14: *mut u8; // x0
  let mut v15: *mut u64; // stack - 0xb0 | stack - 0xc0 | x0 | x20 | x23 | x27
  let mut v16: u64; // x1 | x22 | x8
  let mut v17: *mut *const (); // x8
  let mut v18: i64; // x8 | x9
  let mut v19: *mut *const (); // q0 | stack - 0x2a8 | stack - 0x308 | stack - 0x68 | stack - 0xa8 | stack - 0xb8 | x21 | x24 | x9
  let mut v20: u64; // x1 | x22 | x8
  let mut v21: *mut (); // stack - 0xb0 | x0 | x22
  let mut v22: *mut u8; // x22
  let mut v23: u64; // x0 | x23 | x24 | x25
  let mut v24: [u8; 16]; // x1:x0
  let mut v25: *mut *const (); // q0 | stack - 0x2a8 | stack - 0x308 | x0 | x23
  let mut v26: u64; // stack - 0x2f0
  let mut v27: u64; // q0 | stack - 0x160 | stack - 0x2e8
  let mut v28: u64; // d1 | stack - 0x158 | stack - 0x2e0
  let mut v29: u64; // q1 | stack - 0x150 | stack - 0x2d8
  let mut v30: u64; // d0 | stack - 0x148 | stack - 0x2d0
  let mut v31: u64; // q0 | stack - 0x140 | stack - 0x2c8
  let mut v32: i64; // d1 | stack - 0x138 | stack - 0x2c0
  let mut v33: i64; // q1 | stack - 0x130 | stack - 0x2b8
  let mut v34: *mut *const (); // d0 | q0 | stack - 0x120 | stack - 0x2a8 | stack - 0x308 | x24 | x8
  let mut v35: *mut *mut u64; // q0 | stack - 0x118 | stack - 0x2a0 | stack - 0x300 | stack - 0x310 | x22 | x26 | x8
  let mut v36: *mut *const (); // d1 | stack - 0x298
  let mut v37: u64; // q1 | stack - 0x290
  let mut v38: [u8; 16]; // q0 | stack - 0x288
  let mut v39: [u8; 16]; // q1 | stack - 0x278
  let mut v40: u64; // stack - 0x268 | x8
  let mut v41: *mut *const (); // d0 | q0 | stack - 0x168 | stack - 0x2f0 | stack - 0xb0 | x8
  let mut v42: u64; // q0 | stack - 0x160 | stack - 0x2e8
  let mut v43: [u8; 16]; // d1 | q0 | q1 | ram 0x1096305f8 | stack - 0x158 | stack - 0x2d8 | stack - 0x2e0
  let mut v44: [u8; 16]; // d0 | q0 | q1 | ram 0x109630608 | stack - 0x148 | stack - 0x2c8 | stack - 0x2d0
  let mut v45: i64; // q1 | stack - 0x130 | stack - 0x2b8 | x1
  let mut v46: *mut *const (); // d1 | ram 0x1096365a8 | stack - 0x110 | stack - 0x298 | stack - 0x68 | x8
  let mut v47: u64; // q1 | stack - 0x108 | stack - 0x290
  let mut v48: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x288 | stack - 0x98
  let mut v49: [u8; 16]; // d1 | q1 | stack - 0x278 | stack - 0x88 | stack - 0x90 | stack - 0xf0
  let mut v50: u64; // stack - 0x268 | stack - 0x80 | stack - 0xe0 | x8
  let mut v51: *mut u64; // stack - 0xd0 | x0
  let mut v52: u64; // stack - 0xc8 | x8
  let mut v53: *mut *const (); // d0 | stack - 0x168 | stack - 0x2f0 | stack - 0x68 | stack - 0xa8 | stack - 0xb8 | x1 | x21 | x8 | x9
  let mut v54: *mut *const (); // q0 | stack - 0x110 | stack - 0xb0 | x0 | x22 | x8
  let mut v55: *mut *const (); // stack - 0x110 | stack - 0x68 | stack - 0xa8 | stack - 0xb8 | x21 | x8
  let mut v56: u64; // d0 | q1 | stack - 0x100 | stack - 0x150 | stack - 0x2d8 | stack - 0xa0
  let mut v57: [u8; 16]; // d1 | q0 | stack - 0x148 | stack - 0x90 | stack - 0x98 | stack - 0xf0 | stack - 0xf8
  let mut v58: [u8; 16]; // d1 | q1 | stack - 0x130 | stack - 0x138 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x80 | stack - 0x88 | stack - 0xe0 | stack - 0xe8 | x8
  let mut v59: *mut u64; // stack - 0x70 | x0 | x20
  let mut v60: *mut *const (); // stack - 0x68 | x21 | x8
  
  __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(&mut v4,a1);
  v15 = v4;
  if 0xfffffffffffffffe <= ((v4 as i64 - 1) as u64) { // branch-flip
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError7message(&mut v6,a1);
    v1 = v35;
    v25 = v34;
    if v6 == 0xffffffffffffffff as *mut *mut u64 {
      if 0 <= (v35 as i64) {
        /* kuna: unstructured goto to label_1025fb2e0 */ panic!("kuna: unstructured goto to label_1025fb2e0");
      }
      v23 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v1);
// label_1025fb2e0:
        v19 = v34;
        if v1 == core::ptr::null_mut__ {
          v25 = 0x1 as *mut *const ();
          /* kuna: unstructured goto to label_1025fb32c */ panic!("kuna: unstructured goto to label_1025fb32c");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = 1;
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,1) as *mut *const ();
        if !(v25 == core::ptr::null_mut__) {
          break;
        }
      }
      memcpy(v25,v19,v1 as u64);
    }
  }
  else {
    v3 = v53 as *mut u64;
    v41 = v54;
    v42 = v55 as u64;
    v5._0_16_ = dat_109636598;
    v46 = dat_1096365a8;
    v34 = __RNvXsb_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v36 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v6 = v5 as *mut *mut u64;
    v35 = &mut v3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x1093977c0,&mut v6);
    if 0x19 <= v5[0] {
      v11 = *v5._8_8_;
      *v5._8_8_ = v11 + -1;
      LORelease();
      if v11 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5 as u64 | 8);
      }
    }
    v15 = v4;
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v3,1);
      v15 = v4;
    }
  }
// label_1025fb32c:
  if v15 == core::ptr::null_mut__ {
    if (v53 != 0xffffffffffffffff as *mut *const () && (v53 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v53,1);
    }
  }
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(a0,&mut v2,0x1096365b0);
  if __RNvCs8IpwkmZUuEM_11thread_view31should_report_model_error_issue(a1) & 1 != 0 { // branch-flip
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError30compaction_diagnostic_metadata(v5,a1);
    if v5._0_8_ != 0xffffffffffffffff as *mut u64 { // branch-flip
// label_1025fb3c8:
      v56 = v48._0_8_;
      v57._8_8_ = v49._0_8_;
      v57._0_8_ = v48._8_8_;
      v58._8_8_ = v50;
      v58._0_8_ = v49._8_8_;
      v53 = SUB168(v5._0_16_,8);
      v4 = SUB168(v5._0_16_,0);
      v55 = v47 as *mut *const ();
      v54 = v46;
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v6,a0,_open_ai_compaction_staterequest_item_sizeissue_codeprovider_rejectionSend_MessagemessageresponsescommentfilesLocal_changes_to_this_threadLocal_edits__marked_above___invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x18,&mut v4);
      memcpy(a0,&mut v6,0x130);
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(v5,a1);
    }
    else {
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(v5,a1);
    }
    if v5._0_8_ != 0xffffffffffffffff as *mut u64 {
      /* kuna: unstructured goto to label_1025fb440 */ panic!("kuna: unstructured goto to label_1025fb440");
    }
    if *((a0 as i64 + 0x128) as *mut u8) != 0x1 {
      return;
    }
  }
  else {
    *((a0 as i64 + 0x128) as *mut u8) = 0;
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError30compaction_diagnostic_metadata(v5,a1);
    if v5._0_8_ != 0xffffffffffffffff as *mut u64 {
      /* kuna: unstructured goto to label_1025fb3c8 */ panic!("kuna: unstructured goto to label_1025fb3c8");
    }
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(v5,a1);
    if v5._0_8_ == 0xffffffffffffffff as *mut u64 {
      return;
    }
// label_1025fb440:
    v56 = v48._0_8_;
    v57._8_8_ = v49._0_8_;
    v57._0_8_ = v48._8_8_;
    v58._8_8_ = v50;
    v58._0_8_ = v49._8_8_;
    v53 = SUB168(v5._0_16_,8);
    v4 = SUB168(v5._0_16_,0);
    v55 = v47 as *mut *const ();
    v54 = v46;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v6,a0,_request_item_sizeissue_codeprovider_rejectionSend_MessagemessageresponsescommentfilesLocal_changes_to_this_threadLocal_edits__marked_above___invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x11,&mut v4);
    memcpy(a0,&mut v6,0x130);
    if *((a0 as i64 + 0x128) as *mut u8) != 0x1 {
      return;
    }
  }
  v20 = *a1;
  v11 = 0;
  if 0x19 <= v20 {
    v11 = v20 - 0x19;
  }
  if 5 <= ((v11 - 2) as u64) { // branch-flip
    v16 = v20;
    v15 = a1;
    if v11 != 0 {
      v15 = a1[1] as *mut u64;
      v16 = *v15;
    }
    if 0xe < v16 {
      /* kuna: unstructured goto to label_1025fb4b0 */ panic!("kuna: unstructured goto to label_1025fb4b0");
    }
    if a2 != core::ptr::null_mut__ { // branch-flip
      v16 = (*a2).field_0x0 as u64;
      v18 = v16 - 0x17;
      if (*a2).field_0x0 <= 0x17 {
        v18 = 0;
      }
      if v18 != 0 { // branch-flip
        if v18 != 1 { // branch-flip
          v16 = (*a2).field_0x10;
          v14 = &mut (*a2).field_0x8[0x10];
        }
        else {
          v14 = (*a2).field_0x8;
          v16 = (*a2).field_0x10;
        }
      }
      else {
        v14 = (*a2).field_0x1;
      }
      if __RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id(v14,v16) & 1 != 0 { // branch-flip
        v3 = 0x107e34d3c as *mut u64;
        v41 = 0x6 as *mut *const ();
      }
      else {
        v41 = (*(&mut v15[10] as *mut u8) as u64) as *mut *const ();
        v19 = &mut v41[-0x17];
        if *(&mut v15[10] as *mut u8) <= 0x17 {
          v19 = core::ptr::null_mut__;
        }
        if v19 != 0x2 as *mut *const () { // branch-flip
          if v19 != 0x1 as *mut *const () { // branch-flip
            v3 = (v15 as i64 + 0x51) as *mut u64;
          }
          else {
            v3 = v15[0xb] as *mut u64;
            v41 = v15[0xc] as *mut *const ();
          }
        }
        else {
          v41 = v15[0xc] as *mut *const ();
          v3 = (v15[0xb] + 0x10) as *mut u64;
        }
      }
    }
    else {
      v3 = 0x107e34d35 as *mut u64;
      v41 = 0x7 as *mut *const ();
    }
    v18 = *v15 - (*v15 != 0) as u64;
    v4 = *((v18 * 8 + 0x109638998) as *mut *mut u64);
    v53 = *((v18 * 8 + 0x107e467d0) as *mut *mut *const ());
    v6 = &mut v3;
    v35 = &mut v4;
    v36 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
    v23 = 0x10939783a;
  }
  else {
// label_1025fb4b0:
    if 3 <= v11 { // branch-flip
      if 5 <= v11 { // branch-flip
        if v11 != 5 { // branch-flip
          v4 = 0x107e34c8a as *mut u64;
          v53 = 0xe as *mut *const ();
        }
        else {
          v4 = 0x107d9c470 as *mut u64;
          v53 = 0x10 as *mut *const ();
        }
      }
      else if v11 != 3 { // branch-flip
        v4 = 0x107e34d2e as *mut u64;
        v53 = 0x7 as *mut *const ();
      }
      else {
// label_1025fb5d0:
        v4 = 0x107e34d16 as *mut u64;
        v53 = 0x9 as *mut *const ();
      }
    }
    else if v11 != 0 { // branch-flip
      if v11 != 1 { // branch-flip
        v4 = 0x107d9c460 as *mut u64;
        v53 = 0x10 as *mut *const ();
      }
      else {
        v4 = 0x107e34d00 as *mut u64;
        v53 = 0x16 as *mut *const ();
      }
    }
    else {
      v16 = v20 - 0xf;
      if v20 <= 0xe {
        v16 = 2;
      }
      if 0xb <= v16 { // branch-flip
// label_1025fbc8c:
        if v16 != 0 { // branch-flip
          v4 = 0x107e34d1f as *mut u64;
          v53 = 0xf as *mut *const ();
        }
        else {
          v4 = 0x107e34c98 as *mut u64;
          v53 = 0xa as *mut *const ();
        }
      }
      else if 1 << (v16 & 0x3f) & 0x6b0 != 0 { // branch-flip
        v4 = 0x107e34cfb as *mut u64;
        v53 = 0x5 as *mut *const ();
      }
      else {
        if 1 << (v16 & 0x3f) & 0x148 != 0 {
          /* kuna: unstructured goto to label_1025fb5d0 */ panic!("kuna: unstructured goto to label_1025fb5d0");
        }
        if v16 != 2 {
          /* kuna: unstructured goto to label_1025fbc8c */ panic!("kuna: unstructured goto to label_1025fbc8c");
        }
        v18 = v20 - (v20 != 0);
        v4 = *((v18 * 8 + 0x109638a08) as *mut *mut u64);
        v53 = *((v18 * 8 + 0x107e46840) as *mut *mut *const ());
      }
    }
    v6 = &mut v4;
    v23 = 0x109397859;
  }
  v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,v23,&mut v6);
  v54 = SUB168(v5._0_16_,8);
  v53 = SUB168(v5._0_16_,0);
  v55 = v46;
  v4 = 0x8000000000000003 as *mut u64;
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v6,a0,_issue_codeprovider_rejectionSend_MessagemessageresponsescommentfilesLocal_changes_to_this_threadLocal_edits__marked_above___invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,10,&mut v4);
  memcpy(a0,&mut v6,0x130);
  if ((v11 - 2) as u64) <= 4 {
    return;
  }
  if v11 != 0 {
    a1 = a1[1] as *mut u64;
    v20 = *a1;
  }
  if 0xe < v20 {
    return;
  }
  v9 = a1;
  v12 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v12).field_0x10 != 0x1 { // branch-flip
    v24 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v45 = SUB168(v24,8);
    v7 = SUB168(v24,0);
    (*v12).field_0x8 = v45;
    (*v12).field_0x10 = 1;
  }
  else {
    v7 = (*v12).field_0x0;
    v45 = (*v12).field_0x8;
  }
  (*v12).field_0x0 = v7 + 1;
  v3 = core::ptr::null_mut__;
  v41 = 0x8 as *mut *const ();
  v43._0_16_ = dat_1096305f8;
  v44._0_16_ = dat_109630608;
  v42 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
  if v13 != core::ptr::null_mut__ { // branch-flip
    *v13 = 0x72656469766f7270;
    v8 = 0x8 as *mut u64;
    v59 = v13;
    v60 = 0x8 as *mut *const ();
    if a2 != core::ptr::null_mut__ { // branch-flip
      v20 = (*a2).field_0x0 as u64;
      v11 = v20 - 0x17;
      if (*a2).field_0x0 <= 0x17 {
        v11 = 0;
      }
      if v11 != 0 { // branch-flip
        if v11 != 1 { // branch-flip
          v20 = (*a2).field_0x10;
          v14 = &mut (*a2).field_0x8[0x10];
        }
        else {
          v14 = (*a2).field_0x8;
          v20 = (*a2).field_0x10;
        }
      }
      else {
        v14 = (*a2).field_0x1;
      }
      if __RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id(v14,v20) & 1 == 0 {
        v19 = (*(&mut a1[10] as *mut u8) as u64) as *mut *const ();
        v17 = &mut v19[-0x17];
        if *(&mut a1[10] as *mut u8) <= 0x17 {
          v17 = core::ptr::null_mut__;
        }
        if v17 != 0x2 as *mut *const () { // branch-flip
          if v17 != 0x1 as *mut *const () {
            /* kuna: unstructured goto to label_1025fba34 */ panic!("kuna: unstructured goto to label_1025fba34");
          }
          v22 = a1[0xb] as *mut u8;
        }
        else {
          v22 = (a1[0xb] + 0x10) as *mut u8;
        }
        v19 = a1[0xc] as *mut *const ();
        if 0 <= (v19 as i64) {
          /* kuna: unstructured goto to label_1025fba38 */ panic!("kuna: unstructured goto to label_1025fba38");
        }
        v23 = 0;
        /* kuna: unstructured goto to label_1025fba28 */ panic!("kuna: unstructured goto to label_1025fba28");
      }
      v22 = _customSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
      v19 = 0x6 as *mut *const ();
    }
    else {
      v22 = _unknowncustomSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
      v19 = 0x7 as *mut *const ();
    }
    loop {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = 1;
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1) as *mut u64;
      if v15 != core::ptr::null_mut__ {
        memcpy(v15,v22,v19 as u64);
        /* kuna: unstructured goto to label_1025fb7d8 */ panic!("kuna: unstructured goto to label_1025fb7d8");
      }
// label_1025fba28:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v19);
// label_1025fba34:
      v22 = (a1 as i64 + 0x51) as *mut u8;
// label_1025fba38:
      if !(v19 != core::ptr::null_mut__) {
        break;
      }
    }
    v15 = 0x1 as *mut u64;
// label_1025fb7d8:
    v4 = 0x8000000000000003 as *mut u64;
    v53 = v19;
    v54 = v15 as *mut *const ();
    v55 = v19;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v7,&mut v8);
    v5._0_8_ = v8;
    v5._8_8_ = v59;
    v46 = v60;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&mut v6,&mut v3,v23,v5,&mut v4);
    v5._8_8_ = v35 as *mut u64;
    v5._0_8_ = v34 as *mut u64;
    v46 = v36;
    v47 = v37;
    v48._0_16_ = v38._0_16_;
    v49._0_16_ = v39._0_16_;
    v50 = v40;
    if v34 != 0xffffffffffffffff as *mut *const () {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u64;
    if v13 != core::ptr::null_mut__ {
      *((v13 as i64 + 4) as *mut u16) = 0x7375;
      *(v13 as *mut u32) = 0x74617473;
      v8 = 0x6 as *mut u64;
      v59 = v13;
      v60 = 0x6 as *mut *const ();
      v54 = (*(&mut a1[0xd] as *mut u16) as u64) as *mut u64;
      v4 = 0x8000000000000000 as *mut u64;
      if *(&mut a1[0xd] as *mut u16) != 0 {
        v4 = 0x8000000000000002 as *mut u64;
      }
      v53 = core::ptr::null_mut__;
      v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v7,&mut v8);
      v5._0_8_ = v8;
      v5._8_8_ = v59;
      v46 = v60;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&mut v6,&mut v3,v23,v5,&mut v4);
      v5._8_8_ = v35 as *mut u64;
      v5._0_8_ = v34 as *mut u64;
      v46 = v36;
      v47 = v37;
      v48._0_16_ = v38._0_16_;
      v49._0_16_ = v39._0_16_;
      v50 = v40;
      if v34 != 0xffffffffffffffff as *mut *const () {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u64;
      if v13 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(v13 as *mut u32) = 0x65646f63;
      v8 = 0x4 as *mut u64;
      v59 = v13;
      v60 = 0x4 as *mut *const ();
      if a1[5] != 0xffffffffffffffff { // branch-flip
        v19 = a1[7] as *mut *const ();
        if 0 <= (v19 as i64) {
          if v19 != core::ptr::null_mut__ { // branch-flip
            v21 = a1[6] as *mut ();
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v23 = 1;
            a1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1) as *mut u64;
            if a1 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1025fbb20 */ panic!("kuna: unstructured goto to label_1025fbb20");
            }
            memcpy(a1,v21,v19 as u64);
            v4 = 0x8000000000000003 as *mut u64;
          }
          else {
            v4 = 0x8000000000000003 as *mut u64;
            a1 = 0x1 as *mut u64;
          }
          /* kuna: unstructured goto to label_1025fba4c */ panic!("kuna: unstructured goto to label_1025fba4c");
        }
      }
      else {
        v4 = 0x8000000000000000 as *mut u64;
// label_1025fba4c:
        v53 = v19;
        v54 = a1 as *mut *const ();
        v55 = v19;
        v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v7,&mut v8);
        v5._0_8_ = v8;
        v5._8_8_ = v59;
        v46 = v60;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&mut v6,&mut v3,v23,v5,&mut v4);
        v5._8_8_ = v35 as *mut u64;
        v5._0_8_ = v34 as *mut u64;
        v46 = v36;
        v47 = v37;
        v48._0_16_ = v38._0_16_;
        v49._0_16_ = v39._0_16_;
        v50 = v40;
        if v34 != 0xffffffffffffffff as *mut *const () {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
        if v51 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1025fbcc4 */ panic!("kuna: unstructured goto to label_1025fbcc4");
        }
        *v51 = 0x79726f6765746163;
        v10 = 0x8 as *mut u64;
        v52 = 8;
        v6 = &mut v9;
        v34 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtCs275vtTs9oZI_19language_model_core21ProviderErrorCategoryNtB6_5Debug3fmtCs8IpwkmZUuEM_11thread_view;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x109457e24,&mut v6);
        v19 = v60;
        if 0 <= (v60 as i64) {
          /* kuna: unstructured goto to label_1025fbb2c */ panic!("kuna: unstructured goto to label_1025fbb2c");
        }
      }
      v23 = 0;
// label_1025fbb20:
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v19);
// label_1025fbb2c:
        v13 = v59;
        if v19 == core::ptr::null_mut__ {
          break;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = 1;
        v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1) as *mut ();
        if v21 != core::ptr::null_mut__ {
          memcpy(v21,v13,v19 as u64);
// label_1025fbb64:
          v4 = 0x8000000000000003 as *mut u64;
          v53 = v19;
          v54 = v21;
          v55 = v19;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v7,&mut v10);
          v5._0_8_ = v10;
          v5._8_8_ = v51;
          v46 = v52 as *mut *const ();
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&mut v6,&mut v3,v23,v5,&mut v4);
          v5._8_8_ = v35 as *mut u64;
          v5._0_8_ = v34 as *mut u64;
          v46 = v36;
          v47 = v37;
          v48._0_16_ = v38._0_16_;
          v49._0_16_ = v39._0_16_;
          v50 = v40;
          if v34 != 0xffffffffffffffff as *mut *const () {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
          }
          if v8 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v8,1);
          }
          v26 = v41 as u64;
          v27 = v42;
          v28 = v43._0_8_;
          v29 = v43._8_8_;
          v30 = v44._0_8_;
          v31 = v44._8_8_;
          v32 = v7;
          v33 = v45;
          if v3 != 0xffffffffffffffff as *mut u64 {
            v4 = v3;
            v53 = v41;
            v54 = v42 as *mut *const ();
            v55 = v43._0_8_ as *mut *const ();
            v56 = v43._8_8_;
            v57._0_16_ = v44._0_16_;
            v58._8_8_ = v45;
            v58._0_8_ = v7;
            __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v6,a0,_provider_rejectionSend_MessagemessageresponsescommentfilesLocal_changes_to_this_threadLocal_edits__marked_above___invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x12,&mut v4);
            memcpy(a0,&mut v6,0x130);
            return;
          }
          return;
        }
      }
      v21 = 0x1 as *mut ();
      /* kuna: unstructured goto to label_1025fbb64 */ panic!("kuna: unstructured goto to label_1025fbb64");
    }
  }
  else {
// label_1025fbcc4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
}
