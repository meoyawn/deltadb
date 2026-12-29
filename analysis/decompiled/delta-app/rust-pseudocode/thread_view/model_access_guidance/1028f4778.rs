// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::model_access_guidance::ModelAccessGuidance>::new
// Address: 0x1028f4778; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8IpwkmZUuEM_11thread_view21model_access_guidanceNtB4_19ModelAccessGuidance3new(mut a0: *mut struct_109, mut a1: *mut struct_110, mut a2: i32, mut a3: u64, mut a4: u64, mut a5: *mut (), mut a6: u64)
{
  let mut v1: i64; // x24 | x25
  let mut v2: u8; // w27 | w28
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0xd0 | w8 | x8
  let mut v4: u8; // stack - 0xe9 | w8
  let mut v5: i64; // stack - 0xe8 | x20
  let mut v6: *mut u8; // d0 | stack - 0xb0 | x28 | x9
  let mut v7: [u8; 16]; // q1 | stack - 0x80
  let mut v8: u64; // d0 | stack - 0x90
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: *mut u8; // x0 | x8 | x9
  let mut v11: *mut u64; // x0 | x22
  let mut v12: *mut (); // x0 | x23
  let mut v13: u64; // x1
  let mut v14: u64; // x1 | x24 | x25 | x8
  let mut v15: u64; // x26
  let mut v16: u8; // w27
  let mut v17: u64; // stack - 0xe0 | x21
  let mut v18: u64; // stack - 0xd8
  let mut v19: u64; // stack - 0xc0 | x8
  let mut v20: *mut *const (); // q0 | stack - 0xa8
  let mut v21: *mut u8; // stack - 0xa0 | x8
  let mut v22: *mut *const (); // stack - 0x98
  let mut v23: u64; // q0 | stack - 0x88
  let mut v24: [u8; 16]; // q0 | stack - 0x70
  
  v4 = a2 as u8;
  v16 = (*a1).field_0x0;
  if 2 <= v16 { // branch-flip
    if v16 != 2 { // branch-flip
      if v16 != 3 { // branch-flip
        v14 = (*a1).field_0x28;
        v15 = (*a1).field_0x30;
        v3._0_16_ = *(&mut (*a1).field_0x2[6] as *mut [u8; 16]);
        v19 = (*a1).field_0x18;
        v1 = (*a1).field_0x20;
        v6 = v3;
        v20 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v21 = &mut v4;
        v22 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10939b51e,&mut v6);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7[8],_Manage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_,0x14);
        __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access29organization_data_privacy_url(&mut v8,a3,a4,v14,v15);
      }
      else {
        v14 = (*a1).field_0x28;
        v15 = (*a1).field_0x30;
        v3._0_16_ = *(&mut (*a1).field_0x2[6] as *mut [u8; 16]);
        v19 = (*a1).field_0x18;
        v1 = (*a1).field_0x20;
        v6 = v3;
        v20 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v21 = &mut v4;
        v22 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10939b4b2,&mut v6);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7[8],_Manage_MembersManage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_,0xe);
        __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access24organization_members_url(&mut v8,a3,a4,v14,v15);
      }
    }
    else {
      v14 = (*a1).field_0x28;
      v15 = (*a1).field_0x30;
      v3._0_16_ = *(&mut (*a1).field_0x2[6] as *mut [u8; 16]);
      v19 = (*a1).field_0x18;
      v1 = (*a1).field_0x20;
      v6 = v3;
      v20 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v21 = &mut v4;
      v22 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10939b44e,&mut v6);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7[8],_Manage_SubscriptionManage_MembersManage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_,0x13);
      __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access24organization_billing_url(&mut v8,a3,a4,v14,v15);
    }
    if 0x19 <= v3[0] {
      v9 = *(v3._8_8_ as *mut i64);
      *(v3._8_8_ as *mut i64) = v9 + -1;
      LORelease();
      if v9 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v3 as u64 | 8);
      }
    }
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v1,1);
    }
// label_1028f4b50:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if v11 == core::ptr::null_mut__ {
// label_1028f4d74:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    if v4 != 0x1 { // branch-flip
// label_1028f4b9c:
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11[3],_Connect_a_ProviderDownload_Deltacalled__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0x12);
      *(&mut v11[6] as *mut u8) = 5;
      *v11 = 0xffffffffffffffff;
    }
    else {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v6,_Download_Deltacalled__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0xe);
      if (a6 as i64) <= -1 {
// label_1028f4b8c:
        v14 = 0;
// label_1028f4b90:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,a6);
        /* kuna: unstructured goto to label_1028f4b9c */ panic!("kuna: unstructured goto to label_1028f4b9c");
      }
      if a6 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = 1;
        v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
        if v12 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1028f4b90 */ panic!("kuna: unstructured goto to label_1028f4b90");
        }
        memcpy(v12,a5,a6);
      }
      else {
        v12 = 0x1 as *mut ();
      }
      *(&mut v11[6] as *mut u8) = 6;
      v11[3] = v6 as u64;
      v11[4] = v20 as u64;
      v11[5] = v21 as u64;
      *v11 = a6;
      v11[1] = v12 as u64;
      v11[2] = a6;
    }
    v11[7] = v8;
    v11[8] = v23;
    *(&mut v11[9] as *mut [u8; 16]) = v7._0_16_;
    *(&mut v11[0xb] as *mut [u8; 16]) = v24._0_16_;
    *(&mut v11[0xd] as *mut u8) = v16;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut (*a0).field_0x18,v17,v18);
    v2 = v16;
  }
  else {
    if v16 == 0 {
      v14 = 0x68;
      if a2 == 0 {
        v14 = 0x3f;
      }
      v10 = _Hosted_models_aren_t_available_for_this_account__Use_the_Delta_desktop_app_to_connect_your_own_provider_View_PlansManage_SubscriptionManage_MembersManage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_;
      if a2 == 0 {
        v10 = _No_model_provider_is_connected__Connect_a_provider_to_continue_Hosted_models_aren_t_available_for_this_account__Use_the_Delta_desktop_app_to_connect_your_own_provider_View_PlansManage_SubscriptionManage_MembersManage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v3,v10,v14);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
      if v11 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
      }
      if v4 != 0x1 { // branch-flip
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11[3],_Connect_a_ProviderDownload_Deltacalled__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0x12);
        *(&mut v11[6] as *mut u8) = 5;
        *v11 = 0xffffffffffffffff;
      }
      else {
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v6,_Download_Deltacalled__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0xe);
        if (a6 as i64) < 0 {
          /* kuna: unstructured goto to label_1028f4b8c */ panic!("kuna: unstructured goto to label_1028f4b8c");
        }
        if a6 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v14 = 1;
          v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
          if v12 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1028f4b90 */ panic!("kuna: unstructured goto to label_1028f4b90");
          }
          memcpy(v12,a5,a6);
        }
        else {
          v12 = 0x1 as *mut ();
        }
        *(&mut v11[6] as *mut u8) = 6;
        v11[3] = v6 as u64;
        v11[4] = v20 as u64;
        v11[5] = v21 as u64;
        *v11 = a6;
        v11[1] = v12 as u64;
        v11[2] = a6;
      }
      (*a0).field_0x30 = 5;
      (*a0).field_0x18 = v3._0_8_;
      (*a0).field_0x20 = v3._8_8_;
      (*a0).field_0x28 = v19;
      v14 = 1;
      /* kuna: unstructured goto to label_1028f4c88 */ panic!("kuna: unstructured goto to label_1028f4c88");
    }
    v1 = *(&mut (*a1).field_0x2[6] as *mut i64);
    v14 = (*a1).field_0x10;
    v15 = (*a1).field_0x18;
    v2 = (*a1).field_0x1;
    if v2 & 1 != 0 { // branch-flip
      v6 = &mut v4;
      v20 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10939b428,&mut v6);
      v10 = _Start_Free_Trialassertion_failed__match_track_edge_idx___n____LeftOrRight::Left_idx_____idx____old_left_len__n____LeftOrRight::Right_idx_____idx____right_len__n_assertion_failed__new_left_len____CAPACITYauthored_edit_ranges_must_fit_the_text_they_editassertion_failed__edge_height____self_node_height___1range_start_is_greater_than_range_end_in_BTreeSetassertion_failed__self_height___0assertion_failed__src_len______dst_len__internal_error__entered_unreachable_codemid___lenassertion_failed__len___0assertion_failed__old_right_len___count____CAPACITYassertion_failed__old_left_len____countassertion_failed__old_left_len___count____CAPACITYassertion_failed__old_right_len____countinternal_error__entered_unreachable_code__empty_internal_nodeNo_model_provider_is_connected__Connect_a_provider_to_continue_Hosted_models_aren_t_available_for_this_account__Use_the_Delta_desktop_app_to_connect_your_own_provider_View_PlansManage_SubscriptionManage_MembersManage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_;
      v13 = 0x10;
    }
    else {
      v6 = &mut v4;
      v20 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10939b411,&mut v6);
      v10 = _View_PlansManage_SubscriptionManage_MembersManage_Hosted_Modelsassertion_failed__idx___CAPACITYassertion_failed__edge_height____self_height___1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId_;
      v13 = 10;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7[8],v10,v13);
    __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access24organization_billing_url(&mut v8,a3,a4,v14,v15);
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v1,1);
    }
    if v2 & 1 == 0 {
      /* kuna: unstructured goto to label_1028f4b50 */ panic!("kuna: unstructured goto to label_1028f4b50");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if v11 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1028f4d74 */ panic!("kuna: unstructured goto to label_1028f4d74");
    }
    if v4 != 0x1 { // branch-flip
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11[10],_Connect_a_ProviderDownload_Deltacalled__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0x12);
      *(&mut v11[0xd] as *mut u8) = 5;
      v11[7] = 0xffffffffffffffff;
    }
    else {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v6,_Download_Deltacalled__Result::unwrap____on_an__Err__valuethread_view::thread_connectivity::ThreadConnectivityDetails_,0xe);
      if (a6 as i64) < 0 {
        /* kuna: unstructured goto to label_1028f4b8c */ panic!("kuna: unstructured goto to label_1028f4b8c");
      }
      if a6 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = 1;
        v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1) as *mut ();
        if v12 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1028f4b90 */ panic!("kuna: unstructured goto to label_1028f4b90");
        }
        memcpy(v12,a5,a6);
      }
      else {
        v12 = 0x1 as *mut ();
      }
      *(&mut v11[0xd] as *mut u8) = 6;
      v11[10] = v6 as u64;
      v11[0xb] = v20 as u64;
      v11[0xc] = v21 as u64;
      v11[7] = a6;
      v11[8] = v12 as u64;
      v11[9] = a6;
    }
    v16 = 0;
    *v11 = v8;
    v11[1] = v23;
    *(&mut v11[2] as *mut [u8; 16]) = v7._0_16_;
    *(&mut v11[4] as *mut [u8; 16]) = v24._0_16_;
    *(&mut v11[6] as *mut u8) = 0;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut (*a0).field_0x18,v17,v18);
    v2 = 0;
  }
  if v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v5,1);
    v16 = v2;
  }
  (*a0).field_0x30 = v16;
  v14 = 2;
// label_1028f4c88:
  (*a0).field_0x0 = v14;
  (*a0).field_0x8 = v11;
  (*a0).field_0x10 = v14;
  return;
}
