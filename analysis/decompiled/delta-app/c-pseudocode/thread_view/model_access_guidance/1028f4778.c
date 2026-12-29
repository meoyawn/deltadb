// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::model_access_guidance::ModelAccessGuidance>::new
// Address: 0x1028f4778; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8IpwkmZUuEM_11thread_view21model_access_guidanceNtB4_19ModelAccessGuidance3new(struct_109 *a0,struct_110 *a1,int a2,unsigned long a3,unsigned long a4,void *a5,unsigned long a6)
{
  long v1; // x24 | x25
  unsigned char v2; // w27 | w28
  char v3 [16]; // d0 | q0 | stack - 0xd0 | w8 | x8
  char v4; // stack - 0xe9 | w8
  long v5; // stack - 0xe8 | x20
  char *v6; // d0 | stack - 0xb0 | x28 | x9
  char v7 [16]; // q1 | stack - 0x80
  unsigned long v8; // d0 | stack - 0x90
  long v9; // tmp_ldxn | x8
  char *v10; // x0 | x8 | x9
  unsigned long *v11; // x0 | x22
  void *v12; // x0 | x23
  unsigned long v13; // x1
  unsigned long v14; // x1 | x24 | x25 | x8
  unsigned long v15; // x26
  unsigned char v16; // w27
  unsigned long v17; // stack - 0xe0 | x21
  unsigned long v18; // stack - 0xd8
  unsigned long v19; // stack - 0xc0 | x8
  void *v20; // q0 | stack - 0xa8
  char *v21; // stack - 0xa0 | x8
  void *v22; // stack - 0x98
  unsigned long v23; // q0 | stack - 0x88
  char v24 [16]; // q0 | stack - 0x70
  
  v4 = a2;
  v16 = a1->field_0x0;
  if (2 <= v16) { // branch-flip
    if (v16 != 2) { // branch-flip
      if (v16 != 3) { // branch-flip
        v14 = a1->field_0x28;
        v15 = a1->field_0x30;
        *(unsigned __int128 *)v3 = *(char (*)[16])&a1->field_0x2[6];
        v19 = a1->field_0x18;
        v1 = a1->field_0x20;
        v6 = v3;
        v20 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v21 = &v4;
        v22 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10939b51e,&v6);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v7[8],"Manage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId",0x14);
        __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access29organization_data_privacy_url(&v8,a3,a4,v14,v15);
      }
      else {
        v14 = a1->field_0x28;
        v15 = a1->field_0x30;
        *(unsigned __int128 *)v3 = *(char (*)[16])&a1->field_0x2[6];
        v19 = a1->field_0x18;
        v1 = a1->field_0x20;
        v6 = v3;
        v20 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v21 = &v4;
        v22 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10939b4b2,&v6);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v7[8],"Manage MembersManage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId",0xe);
        __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access24organization_members_url(&v8,a3,a4,v14,v15);
      }
    }
    else {
      v14 = a1->field_0x28;
      v15 = a1->field_0x30;
      *(unsigned __int128 *)v3 = *(char (*)[16])&a1->field_0x2[6];
      v19 = a1->field_0x18;
      v1 = a1->field_0x20;
      v6 = v3;
      v20 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v21 = &v4;
      v22 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10939b44e,&v6);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v7[8],"Manage SubscriptionManage MembersManage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId",0x13);
      __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access24organization_billing_url(&v8,a3,a4,v14,v15);
    }
    if (0x19 <= v3[0]) {
      v9 = *(long *)*(unsigned long *)&v3[8];
      *(long *)*(unsigned long *)&v3[8] = v9 + -1;
      LORelease();
      if (v9 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((unsigned long)v3 | 8);
      }
    }
    if (v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v1,1);
label_1028f4b50:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v11) {
label_1028f4d74:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    if (v4 != '\x01') { // branch-flip
label_1028f4b9c:
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v11[3],"Connect a ProviderDownload Deltacalled `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0x12);
      *(char *)&v11[6] = 5;
      *v11 = 0xffffffffffffffff;
    }
    else {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v6,"Download Deltacalled `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0xe);
      if ((long)a6 <= -1) {
label_1028f4b8c:
        v14 = 0;
label_1028f4b90:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,a6);
        goto label_1028f4b9c;
      }
      if (a6) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = 1;
        v12 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1);
        if (!v12) goto label_1028f4b90;
        memcpy(v12,a5,a6);
      }
      else {
        v12 = (void *)0x1;
      }
      *(char *)&v11[6] = 6;
      v11[3] = (unsigned long)v6;
      v11[4] = (unsigned long)v20;
      v11[5] = (unsigned long)v21;
      *v11 = a6;
      v11[1] = (unsigned long)v12;
      v11[2] = a6;
    }
    v11[7] = v8;
    v11[8] = v23;
    *(char (*)[16])&v11[9] = *(unsigned __int128 *)v7;
    *(char (*)[16])&v11[0xb] = *(unsigned __int128 *)v24;
    *(unsigned char *)&v11[0xd] = v16;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0->field_0x18,v17,v18);
    v2 = v16;
  }
  else {
    if (!v16) {
      v14 = 0x68;
      if (!a2)
        v14 = 0x3f;
      v10 = "Hosted models aren\'t available for this account. Use the Delta desktop app to connect your own provider.View PlansManage SubscriptionManage MembersManage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId";
      if (!a2)
        v10 = "No model provider is connected. Connect a provider to continue.Hosted models aren\'t available for this account. Use the Delta desktop app to connect your own provider.View PlansManage SubscriptionManage MembersManage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId";
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v3,v10,v14);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
      if (!v11) {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
      }
      if (v4 != '\x01') { // branch-flip
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v11[3],"Connect a ProviderDownload Deltacalled `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0x12);
        *(char *)&v11[6] = 5;
        *v11 = 0xffffffffffffffff;
      }
      else {
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v6,"Download Deltacalled `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0xe);
        if ((long)a6 < 0) goto label_1028f4b8c;
        if (a6) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v14 = 1;
          v12 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1);
          if (!v12) goto label_1028f4b90;
          memcpy(v12,a5,a6);
        }
        else {
          v12 = (void *)0x1;
        }
        *(char *)&v11[6] = 6;
        v11[3] = (unsigned long)v6;
        v11[4] = (unsigned long)v20;
        v11[5] = (unsigned long)v21;
        *v11 = a6;
        v11[1] = (unsigned long)v12;
        v11[2] = a6;
      }
      a0->field_0x30 = 5;
      a0->field_0x18 = *(unsigned long *)v3;
      a0->field_0x20 = *(unsigned long *)&v3[8];
      a0->field_0x28 = v19;
      v14 = 1;
      goto label_1028f4c88;
    }
    v1 = *(long *)&a1->field_0x2[6];
    v14 = a1->field_0x10;
    v15 = a1->field_0x18;
    v2 = a1->field_0x1;
    if (v2 & 1) { // branch-flip
      v6 = &v4;
      v20 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10939b428,&v6);
      v10 = "Start Free Trialassertion failed: match track_edge_idx {\n    LeftOrRight::Left(idx) => idx <= old_left_len,\n    LeftOrRight::Right(idx) => idx <= right_len,\n}assertion failed: new_left_len <= CAPACITYauthored edit ranges must fit the text they editassertion failed: edge.height == self.node.height - 1range start is greater than range end in BTreeSetassertion failed: self.height > 0assertion failed: src.len() == dst.len()internal error: entered unreachable codemid > lenassertion failed: len > 0assertion failed: old_right_len + count <= CAPACITYassertion failed: old_left_len >= countassertion failed: old_left_len + count <= CAPACITYassertion failed: old_right_len >= countinternal error: entered unreachable code: empty internal nodeNo model provider is connected. Connect a provider to continue.Hosted models aren\'t available for this account. Use the Delta desktop app to connect your own provider.View PlansManage SubscriptionManage MembersManage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId";
      v13 = 0x10;
    }
    else {
      v6 = &v4;
      v20 = __RNvXs13_Cs8IpwkmZUuEM_11thread_viewNtB6_19HostedModelFallbackNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10939b411,&v6);
      v10 = "View PlansManage SubscriptionManage MembersManage Hosted Modelsassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1EditRangeOutsideParentEditRangeOutsideReceiverMissingAnchorMissingDeletedTextInvalidContentProjectionAmbiguousAliasMappingInvalidAliasMappingInvalidEditMappingTimelineIdInvalidFragmentLineagefailurecontextHistoryId";
      v13 = 10;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v7[8],v10,v13);
    __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access24organization_billing_url(&v8,a3,a4,v14,v15);
    if (v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v1,1);
    if (!(v2 & 1)) goto label_1028f4b50;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v11) goto label_1028f4d74;
    if (v4 != '\x01') { // branch-flip
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v11[10],"Connect a ProviderDownload Deltacalled `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0x12);
      *(char *)&v11[0xd] = 5;
      v11[7] = 0xffffffffffffffff;
    }
    else {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v6,"Download Deltacalled `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0xe);
      if ((long)a6 < 0) goto label_1028f4b8c;
      if (a6) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = 1;
        v12 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a6,1);
        if (!v12) goto label_1028f4b90;
        memcpy(v12,a5,a6);
      }
      else {
        v12 = (void *)0x1;
      }
      *(char *)&v11[0xd] = 6;
      v11[10] = (unsigned long)v6;
      v11[0xb] = (unsigned long)v20;
      v11[0xc] = (unsigned long)v21;
      v11[7] = a6;
      v11[8] = (unsigned long)v12;
      v11[9] = a6;
    }
    v16 = 0;
    *v11 = v8;
    v11[1] = v23;
    *(char (*)[16])&v11[2] = *(unsigned __int128 *)v7;
    *(char (*)[16])&v11[4] = *(unsigned __int128 *)v24;
    *(char *)&v11[6] = 0;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0->field_0x18,v17,v18);
    v2 = 0;
  }
  if (v5) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v5,1);
    v16 = v2;
  }
  a0->field_0x30 = v16;
  v14 = 2;
label_1028f4c88:
  a0->field_0x0 = v14;
  a0->field_0x8 = v11;
  a0->field_0x10 = v14;
  return;
}
