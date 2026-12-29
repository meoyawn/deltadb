// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::model_error_report
// Address: 0x1025fb1a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view18model_error_report(void *a0,unsigned long *a1,struct_112 *a2) // return-dupe x6
{
  unsigned long **v1; // stack - 0x2a0 | stack - 0x300 | stack - 0x310 | x22 | x8
  unsigned long **v2; // stack - 0x310
  unsigned long *v3; // stack - 0x170 | x1 | x8 | x9
  unsigned long *v4; // stack - 0x170 | stack - 0xc0 | x27 | x8 | x9
  char v5 [16]; // d0 | q0 | q1 | ram 0x109636598 | stack - 0x118 | stack - 0x120 | stack - 0x70 | stack - 0x78 | stack - 0xb8 | stack - 0xc0 | stack - 0xd0 | stack - 0xd8 | w8 | x8
  unsigned long **v6; // d0 | stack - 0x2b0 | stack - 0x310 | x8
  long v7; // d1 | stack - 0x138 | stack - 0x2c0 | x0
  unsigned long *v8; // stack - 0x78 | x1
  unsigned long *v9; // stack - 0x178 | x0 | x20 | x27
  unsigned long *v10; // stack - 0xd8
  long v11; // tmp_ldxn | x23 | x8
  struct_12 *v12; // x0 | x22
  unsigned long *v13; // stack - 0x70 | x0 | x20
  unsigned char *v14; // x0
  unsigned long *v15; // stack - 0xb0 | stack - 0xc0 | x0 | x20 | x23 | x27
  unsigned long v16; // x1 | x22 | x8
  void *v17; // x8
  long v18; // x8 | x9
  void *v19; // q0 | stack - 0x2a8 | stack - 0x308 | stack - 0x68 | stack - 0xa8 | stack - 0xb8 | x21 | x24 | x9
  unsigned long v20; // x1 | x22 | x8
  void *v21; // stack - 0xb0 | x0 | x22
  char *v22; // x22
  unsigned long v23; // x0 | x23 | x24 | x25
  unsigned __int128 v24; // x1:x0
  void *v25; // q0 | stack - 0x2a8 | stack - 0x308 | x0 | x23
  unsigned long v26; // stack - 0x2f0
  unsigned long v27; // q0 | stack - 0x160 | stack - 0x2e8
  unsigned long v28; // d1 | stack - 0x158 | stack - 0x2e0
  unsigned long v29; // q1 | stack - 0x150 | stack - 0x2d8
  unsigned long v30; // d0 | stack - 0x148 | stack - 0x2d0
  unsigned long v31; // q0 | stack - 0x140 | stack - 0x2c8
  long v32; // d1 | stack - 0x138 | stack - 0x2c0
  long v33; // q1 | stack - 0x130 | stack - 0x2b8
  void *v34; // d0 | q0 | stack - 0x120 | stack - 0x2a8 | stack - 0x308 | x24 | x8
  unsigned long **v35; // q0 | stack - 0x118 | stack - 0x2a0 | stack - 0x300 | stack - 0x310 | x22 | x26 | x8
  void *v36; // d1 | stack - 0x298
  unsigned long v37; // q1 | stack - 0x290
  char v38 [16]; // q0 | stack - 0x288
  char v39 [16]; // q1 | stack - 0x278
  unsigned long v40; // stack - 0x268 | x8
  void *v41; // d0 | q0 | stack - 0x168 | stack - 0x2f0 | stack - 0xb0 | x8
  unsigned long v42; // q0 | stack - 0x160 | stack - 0x2e8
  char v43 [16]; // d1 | q0 | q1 | ram 0x1096305f8 | stack - 0x158 | stack - 0x2d8 | stack - 0x2e0
  char v44 [16]; // d0 | q0 | q1 | ram 0x109630608 | stack - 0x148 | stack - 0x2c8 | stack - 0x2d0
  long v45; // q1 | stack - 0x130 | stack - 0x2b8 | x1
  void *v46; // d1 | ram 0x1096365a8 | stack - 0x110 | stack - 0x298 | stack - 0x68 | x8
  unsigned long v47; // q1 | stack - 0x108 | stack - 0x290
  char v48 [16]; // d0 | q0 | stack - 0x100 | stack - 0x288 | stack - 0x98
  char v49 [16]; // d1 | q1 | stack - 0x278 | stack - 0x88 | stack - 0x90 | stack - 0xf0
  unsigned long v50; // stack - 0x268 | stack - 0x80 | stack - 0xe0 | x8
  unsigned long *v51; // stack - 0xd0 | x0
  unsigned long v52; // stack - 0xc8 | x8
  void *v53; // d0 | stack - 0x168 | stack - 0x2f0 | stack - 0x68 | stack - 0xa8 | stack - 0xb8 | x1 | x21 | x8 | x9
  void *v54; // q0 | stack - 0x110 | stack - 0xb0 | x0 | x22 | x8
  void *v55; // stack - 0x110 | stack - 0x68 | stack - 0xa8 | stack - 0xb8 | x21 | x8
  unsigned long v56; // d0 | q1 | stack - 0x100 | stack - 0x150 | stack - 0x2d8 | stack - 0xa0
  char v57 [16]; // d1 | q0 | stack - 0x148 | stack - 0x90 | stack - 0x98 | stack - 0xf0 | stack - 0xf8
  char v58 [16]; // d1 | q1 | stack - 0x130 | stack - 0x138 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x80 | stack - 0x88 | stack - 0xe0 | stack - 0xe8 | x8
  unsigned long *v59; // stack - 0x70 | x0 | x20
  void *v60; // stack - 0x68 | x21 | x8
  
  __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(&v4,a1);
  v15 = v4;
  if (0xfffffffffffffffe <= (unsigned long)((long)v4 - 1U)) { // branch-flip
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError7message(&v6,a1);
    v1 = v35;
    v25 = v34;
    if (v6 == (unsigned long **)0xffffffffffffffff) {
      if (0 <= (long)v35) goto label_1025fb2e0;
      v23 = 0;
      do {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v1);
label_1025fb2e0:
        v19 = v34;
        if (!v1) {
          v25 = (void *)0x1;
          goto label_1025fb32c;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = 1;
        v25 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,1);
      } while (!v25);
      memcpy(v25,v19,(unsigned long)v1);
    }
  }
  else {
    v3 = (unsigned long *)v53;
    v41 = v54;
    v42 = (unsigned long)v55;
    memcpy(&v5,&dat_109636598,0x10);
    v46 = dat_1096365a8;
    v34 = __RNvXsb_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v36 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v6 = (unsigned long **)v5;
    v35 = &v3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x1093977c0,&v6);
    if (0x19 <= v5[0]) {
      v11 = **(unsigned long *)&v5[8];
      **(unsigned long *)&v5[8] = v11 + -1;
      LORelease();
      if (v11 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((unsigned long)v5 | 8);
      }
    }
    v15 = v4;
    if (v3) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v3,1);
      v15 = v4;
    }
  }
label_1025fb32c:
  if (!v15) {
    if ((v53 != (void *)0xffffffffffffffff) && (v53))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v53,1);
  }
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(a0,&v2,0x1096365b0);
  if (__RNvCs8IpwkmZUuEM_11thread_view31should_report_model_error_issue(a1) & 1) { // branch-flip
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError30compaction_diagnostic_metadata(v5,a1);
    if (*(unsigned long *)v5 != (unsigned long *)0xffffffffffffffff) { // branch-flip
label_1025fb3c8:
      v56 = *(unsigned long *)v48;
      *(unsigned long *)&v57[8] = *(unsigned long *)v49;
      *(unsigned long *)v57 = *(unsigned long *)&v48[8];
      *(unsigned long *)&v58[8] = v50;
      *(unsigned long *)v58 = *(unsigned long *)&v49[8];
      v53 = SUB168(*(unsigned __int128 *)v5,8);
      v4 = SUB168(*(unsigned __int128 *)v5,0);
      v55 = (void *)v47;
      v54 = v46;
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v6,a0,"open_ai_compaction_staterequest_item_sizeissue_codeprovider_rejectionSend MessagemessageresponsescommentfilesLocal changes to this threadLocal edits (marked above), invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0x18,&v4);
      memcpy(a0,&v6,0x130);
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(v5,a1);
    }
    else {
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(v5,a1);
    }
    if (*(unsigned long **)v5 != (unsigned long *)0xffffffffffffffff) goto label_1025fb440;
    if (((char *)a0)[0x128] != '\x01')
      return;
  }
  else {
    ((char *)a0)[0x128] = 0;
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError30compaction_diagnostic_metadata(v5,a1);
    if (*(unsigned long *)v5 != (unsigned long *)0xffffffffffffffff) goto label_1025fb3c8;
    __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(v5,a1);
    if (*(unsigned long *)v5 == (unsigned long *)0xffffffffffffffff)
      return;
label_1025fb440:
    v56 = *(unsigned long *)v48;
    *(unsigned long *)&v57[8] = *(unsigned long *)v49;
    *(unsigned long *)v57 = *(unsigned long *)&v48[8];
    *(unsigned long *)&v58[8] = v50;
    *(unsigned long *)v58 = *(unsigned long *)&v49[8];
    v53 = SUB168(*(unsigned __int128 *)v5,8);
    v4 = SUB168(*(unsigned __int128 *)v5,0);
    v55 = (void *)v47;
    v54 = v46;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v6,a0,"request_item_sizeissue_codeprovider_rejectionSend MessagemessageresponsescommentfilesLocal changes to this threadLocal edits (marked above), invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0x11,&v4);
    memcpy(a0,&v6,0x130);
    if (((char *)a0)[0x128] != '\x01')
      return;
  }
  v20 = *a1;
  v11 = 0;
  if (0x19 <= v20)
    v11 = v20 - 0x19;
  if (5 <= (unsigned long)(v11 - 2U)) { // branch-flip
    v16 = v20;
    v15 = a1;
    if (v11) {
      v15 = (unsigned long *)a1[1];
      v16 = *v15;
    }
    if (0xe < v16) goto label_1025fb4b0;
    if (a2) { // branch-flip
      v16 = a2->field_0x0;
      v18 = v16 - 0x17;
      if (a2->field_0x0 <= 0x17)
        v18 = 0;
      if (v18) { // branch-flip
        if (v18 != 1) { // branch-flip
          v16 = a2->field_0x10;
          v14 = &a2->field_0x8[0x10];
        }
        else {
          v14 = a2->field_0x8;
          v16 = a2->field_0x10;
        }
      }
      else {
        v14 = a2->field_0x1;
      }
      if (__RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id(v14,v16) & 1) { // branch-flip
        v3 = (unsigned long *)0x107e34d3c;
        v41 = (void *)0x6;
      }
      else {
        v41 = (void *)(unsigned long)*(unsigned char *)&v15[10];
        v19 = &v41[-0x17];
        if (*(unsigned char *)&v15[10] <= 0x17)
          v19 = NULL;
        if (v19 != (void *)0x2) { // branch-flip
          if (v19 != (void *)0x1) // branch-flip
            v3 = (unsigned long *)((long)v15 + 0x51);
          else {
            v3 = (unsigned long *)v15[0xb];
            v41 = (void *)v15[0xc];
          }
        }
        else {
          v41 = (void *)v15[0xc];
          v3 = (unsigned long *)(v15[0xb] + 0x10);
        }
      }
    }
    else {
      v3 = (unsigned long *)0x107e34d35;
      v41 = (void *)0x7;
    }
    v18 = *v15 - (unsigned long)(*v15 != 0);
    v4 = *(unsigned long **)(v18 * 8 + 0x109638998);
    v53 = *(void **)(v18 * 8 + 0x107e467d0);
    v6 = &v3;
    v35 = &v4;
    v36 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
    v23 = 0x10939783a;
  }
  else {
label_1025fb4b0:
    if (3 <= v11) { // branch-flip
      if (5 <= v11) { // branch-flip
        if (v11 != 5) { // branch-flip
          v4 = (unsigned long *)0x107e34c8a;
          v53 = (void *)0xe;
        }
        else {
          v4 = &dat_107d9c470;
          v53 = (void *)0x10;
        }
      }
      else if (v11 != 3) { // branch-flip
        v4 = (unsigned long *)0x107e34d2e;
        v53 = (void *)0x7;
      }
      else {
label_1025fb5d0:
        v4 = (unsigned long *)0x107e34d16;
        v53 = (void *)0x9;
      }
    }
    else if (v11) { // branch-flip
      if (v11 != 1) { // branch-flip
        v4 = &dat_107d9c460;
        v53 = (void *)0x10;
      }
      else {
        v4 = (unsigned long *)0x107e34d00;
        v53 = (void *)0x16;
      }
    }
    else {
      v16 = v20 - 0xf;
      if (v20 <= 0xe)
        v16 = 2;
      if (0xb <= v16) { // branch-flip
label_1025fbc8c:
        if (v16) { // branch-flip
          v4 = (unsigned long *)0x107e34d1f;
          v53 = (void *)0xf;
        }
        else {
          v4 = (unsigned long *)0x107e34c98;
          v53 = (void *)0xa;
        }
      }
      else if (1L << (v16 & 0x3f) & 0x6b0U) { // branch-flip
        v4 = (unsigned long *)0x107e34cfb;
        v53 = (void *)0x5;
      }
      else {
        if (1L << (v16 & 0x3f) & 0x148U) goto label_1025fb5d0;
        if (v16 != 2) goto label_1025fbc8c;
        v18 = v20 - (v20 != 0);
        v4 = *(unsigned long **)(v18 * 8 + 0x109638a08);
        v53 = *(void **)(v18 * 8 + 0x107e46840);
      }
    }
    v6 = &v4;
    v23 = 0x109397859;
  }
  v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,v23,&v6);
  v54 = SUB168(*(unsigned __int128 *)v5,8);
  v53 = SUB168(*(unsigned __int128 *)v5,0);
  v55 = v46;
  v4 = (unsigned long *)0x8000000000000003;
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v6,a0,"issue_codeprovider_rejectionSend MessagemessageresponsescommentfilesLocal changes to this threadLocal edits (marked above), invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",10,&v4);
  memcpy(a0,&v6,0x130);
  if ((unsigned long)(v11 - 2U) <= 4)
    return;
  if (v11) {
    a1 = (unsigned long *)a1[1];
    v20 = *a1;
  }
  if (0xe < v20)
    return;
  v9 = a1;
  v12 = (struct_12 *)(*dat_1099fcff8)();
  if (v12->field_0x10 != '\x01') { // branch-flip
    v24 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v45 = SUB168(v24,8);
    v7 = SUB168(v24,0);
    v12->field_0x8 = v45;
    v12->field_0x10 = 1;
  }
  else {
    v7 = v12->field_0x0;
    v45 = v12->field_0x8;
  }
  v12->field_0x0 = v7 + 1;
  v3 = NULL;
  v41 = (void *)0x8;
  memcpy(&v43,&dat_1096305f8,0x10);
  memcpy(&v44,&dat_109630608,0x10);
  v42 = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1);
  if (v13) { // branch-flip
    *v13 = 0x72656469766f7270;
    v8 = (unsigned long *)0x8;
    v59 = v13;
    v60 = (void *)0x8;
    if (a2) { // branch-flip
      v20 = a2->field_0x0;
      v11 = v20 - 0x17;
      if (a2->field_0x0 <= 0x17)
        v11 = 0;
      if (v11) { // branch-flip
        if (v11 != 1) { // branch-flip
          v20 = a2->field_0x10;
          v14 = &a2->field_0x8[0x10];
        }
        else {
          v14 = a2->field_0x8;
          v20 = a2->field_0x10;
        }
      }
      else {
        v14 = a2->field_0x1;
      }
      if (!(__RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id(v14,v20) & 1)) {
        v19 = (void *)(unsigned long)*(unsigned char *)&a1[10];
        v17 = &v19[-0x17];
        if (*(unsigned char *)&a1[10] <= 0x17)
          v17 = NULL;
        if (v17 != (void *)0x2) { // branch-flip
          if (v17 != (void *)0x1) goto label_1025fba34;
          v22 = (char *)a1[0xb];
        }
        else {
          v22 = (char *)(a1[0xb] + 0x10);
        }
        v19 = (void *)a1[0xc];
        if (0 <= (long)v19) goto label_1025fba38;
        v23 = 0;
        goto label_1025fba28;
      }
      v22 = "customSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
      v19 = (void *)0x6;
    }
    else {
      v22 = "unknowncustomSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
      v19 = (void *)0x7;
    }
    do {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = 1;
      v15 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1);
      if (v15) {
        memcpy(v15,v22,(unsigned long)v19);
        goto label_1025fb7d8;
      }
label_1025fba28:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v19);
label_1025fba34:
      v22 = &((char *)a1)[0x51];
label_1025fba38:
      ;
    } while (v19);
    v15 = (unsigned long *)0x1;
label_1025fb7d8:
    v4 = (unsigned long *)0x8000000000000003;
    v53 = v19;
    v54 = (void *)v15;
    v55 = v19;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v7,&v8);
    *(unsigned long **)v5 = v8;
    *(unsigned long **)&v5[8] = v59;
    v46 = v60;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&v6,&v3,v23,v5,&v4);
    *(unsigned long *)&v5[8] = (unsigned long *)v35;
    *(unsigned long *)v5 = (unsigned long *)v34;
    v46 = v36;
    v47 = v37;
    memcpy(&v48,&v38,0x10);
    memcpy(&v49,&v39,0x10);
    v50 = v40;
    if (v34 != (void *)0xffffffffffffffff)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1);
    if (v13) {
      ((unsigned short *)v13)[2] = 0x7375;
      *(unsigned int *)v13 = 0x74617473;
      v8 = (unsigned long *)0x6;
      v59 = v13;
      v60 = (void *)0x6;
      v54 = (unsigned long *)(unsigned long)*(unsigned short *)&a1[0xd];
      v4 = (unsigned long *)0x8000000000000000;
      if (*(unsigned short *)&a1[0xd])
        v4 = (unsigned long *)0x8000000000000002;
      v53 = NULL;
      v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v7,&v8);
      *(unsigned long **)v5 = v8;
      *(unsigned long **)&v5[8] = v59;
      v46 = v60;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&v6,&v3,v23,v5,&v4);
      *(unsigned long *)&v5[8] = (unsigned long *)v35;
      *(unsigned long *)v5 = (unsigned long *)v34;
      v46 = v36;
      v47 = v37;
      memcpy(&v48,&v38,0x10);
      memcpy(&v49,&v39,0x10);
      v50 = v40;
      if (v34 != (void *)0xffffffffffffffff)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1);
      if (!v13) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(unsigned int *)v13 = 0x65646f63;
      v8 = (unsigned long *)0x4;
      v59 = v13;
      v60 = (void *)0x4;
      if (a1[5] != 0xffffffffffffffff) { // branch-flip
        v19 = (void *)a1[7];
        if (0 <= (long)v19) {
          if (v19) { // branch-flip
            v21 = (void *)a1[6];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v23 = 1;
            a1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1);
            if (!a1) goto label_1025fbb20;
            memcpy(a1,v21,(unsigned long)v19);
            v4 = (unsigned long *)0x8000000000000003;
          }
          else {
            v4 = (unsigned long *)0x8000000000000003;
            a1 = (unsigned long *)0x1;
          }
          goto label_1025fba4c;
        }
      }
      else {
        v4 = (unsigned long *)0x8000000000000000;
label_1025fba4c:
        v53 = v19;
        v54 = (void *)a1;
        v55 = v19;
        v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v7,&v8);
        *(unsigned long **)v5 = v8;
        *(unsigned long **)&v5[8] = v59;
        v46 = v60;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&v6,&v3,v23,v5,&v4);
        *(unsigned long *)&v5[8] = (unsigned long *)v35;
        *(unsigned long *)v5 = (unsigned long *)v34;
        v46 = v36;
        v47 = v37;
        memcpy(&v48,&v38,0x10);
        memcpy(&v49,&v39,0x10);
        v50 = v40;
        if (v34 != (void *)0xffffffffffffffff)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v51 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1);
        if (!v51) goto label_1025fbcc4;
        *v51 = 0x79726f6765746163;
        v10 = (unsigned long *)0x8;
        v52 = 8;
        v6 = &v9;
        v34 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtCs275vtTs9oZI_19language_model_core21ProviderErrorCategoryNtB6_5Debug3fmtCs8IpwkmZUuEM_11thread_view;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x109457e24,&v6);
        v19 = v60;
        if (0 <= (long)v60) goto label_1025fbb2c;
      }
      v23 = 0;
label_1025fbb20:
      while( true ) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v19);
label_1025fbb2c:
        v13 = v59;
        if (!v19) break;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = 1;
        v21 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1);
        if (v21) {
          memcpy(v21,v13,(unsigned long)v19);
label_1025fbb64:
          v4 = (unsigned long *)0x8000000000000003;
          v53 = v19;
          v54 = v21;
          v55 = v19;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v7,&v10);
          *(unsigned long **)v5 = v10;
          *(unsigned long **)&v5[8] = v51;
          v46 = (void *)v52;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(&v6,&v3,v23,v5,&v4);
          *(unsigned long *)&v5[8] = (unsigned long *)v35;
          *(unsigned long *)v5 = (unsigned long *)v34;
          v46 = v36;
          v47 = v37;
          memcpy(&v48,&v38,0x10);
          memcpy(&v49,&v39,0x10);
          v50 = v40;
          if (v34 != (void *)0xffffffffffffffff)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v5);
          if (v8)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v8,1);
          v26 = (unsigned long)v41;
          v27 = v42;
          v28 = *(unsigned long *)v43;
          v29 = *(unsigned long *)&v43[8];
          v30 = *(unsigned long *)v44;
          v31 = *(unsigned long *)&v44[8];
          v32 = v7;
          v33 = v45;
          if (v3 != (unsigned long *)0xffffffffffffffff) {
            v4 = v3;
            v53 = v41;
            v54 = (void *)v42;
            v55 = (void *)*(unsigned long *)v43;
            v56 = *(unsigned long *)&v43[8];
            memcpy(&v57,&v44,0x10);
            *(unsigned long *)&v58[8] = v45;
            *(unsigned long *)v58 = v7;
            __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v6,a0,"provider_rejectionSend MessagemessageresponsescommentfilesLocal changes to this threadLocal edits (marked above), invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0x12,&v4);
            memcpy(a0,&v6,0x130);
            return;
          }
          return;
        }
      }
      v21 = (void *)0x1;
      goto label_1025fbb64;
    }
  }
  else {
label_1025fbcc4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
}
