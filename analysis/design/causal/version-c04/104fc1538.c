// Generated c pseudocode; not original source.
// Address: 0x104fc1538; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1E_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_10TimelineIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(unsigned long *a0,void *a1,char *a2)
{
  unsigned long v1; // x12
  unsigned long v2; // x11 | x12 | x8
  unsigned long v3; // x9
  char v4; // w22 | w24
  unsigned short v5; // w22
  char v6 [16]; // stack - 0x8c | stack - 0x90
  bool v7; // tmp
  undefined4 v8; // stack - 0x8c | stack - 0xac | w23 | w9
  char v9 [16]; // stack - 0x90
  char v10 [16]; // q0 | stack - 0x130
  char v11 [24]; // q0 | stack - 0x130 | stack - 0x88 | stack - 0x8c | stack - 0x8f | stack - 0x90 | stack - 0xa8 | stack - 0xac | stack - 0xb0 | w22 | w23 | w8 | w9 | x10 | x20 | x21 | x8 | x9
  char v12 [4]; // q0 | stack - 0x130 | stack - 0x90 | stack - 0xb0 | w8 | x8
  unsigned long v13; // stack - 0x108
  unsigned long v14; // stack - 0x10c | stack - 0x110 | stack - 0x120 | stack - 0xd4 | stack - 0xd7 | stack - 0xd8 | w8
  char *v15; // stack - 0xc0
  unsigned char v16; // stack - 0x109 | stack - 0x8c | stack - 0xaf | w13 | w22
  char v17 [24]; // stack - 0xf0
  undefined8 v18; // stack - 0x98 | x0 | x20 | x26
  undefined8 v19; // stack - 0x11f | stack - 0xd0 | x0 | x20 | x21 | x24
  long v20; // stack - 0x98 | x0 | x10 | x20
  unsigned int v21; // w11 | w2 | w22
  unsigned char v22; // stack - 0x109 | stack - 0x8c | stack - 0xd7 | w13 | w22
  char v23; // w22
  unsigned int v24; // stack - 0xd8 | w22 | w8
  int v25; // w23
  unsigned long v26; // x25 | x8
  char v27; // stack - 0x120 | stack - 0xd1 | w8
  undefined7 v28; // stack - 0x11f
  char v29; // stack - 0x118
  unsigned int v30; // stack - 0x110 | stack - 0xd7 | w8 | w9
  unsigned short v31; // stack - 0x10c | stack - 0xd3 | w8 | w9
  unsigned long v32; // stack - 0x100
  unsigned long v33; // stack - 0x11f | stack - 0xd0 | x20 | x24
  unsigned char v34; // stack - 0xc8
  unsigned int v35; // stack - 0xc7
  unsigned long v36; // stack - 0xb8
  long v37; // stack - 0x11f | stack - 0x98 | stack - 0xd0 | x0 | x20 | x24
  char v38 [4]; // stack - 0x109 | stack - 0x8c | stack - 0xac | w13 | w23 | w9
  undefined8 v39; // stack - 0x88 | stack - 0xa8 | x10 | x21 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(v11);
  v8 = *(unsigned int *)&v11[4];
  if (v11[0] != 0xff) { // branch-flip
    v38._0_12_ = SUB1612(*(unsigned __int128 *)v12,4);
    v12._1_3_ = SUB163(*(unsigned __int128 *)v11,1);
    v12[0] = v11[0];
    *(unsigned int *)v38 = *(unsigned int *)&v11[4];
    v39 = *(unsigned long *)&v11[8];
    v20 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCsd3o7nXBhynO_6thread(v12);
  }
  else if (*(unsigned int *)&v11[4]) { // branch-flip
    v4 = *a2;
    if (v4 == '\x01') {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v12,0);
    }
    __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(v11,a1);
    memcpy(&v6,&v12,0x10);
    v19 = (unsigned long)*(unsigned long *)&v11[8];
    if (v11[0] != 0xff) { // branch-flip
      *(unsigned int *)v12 = (char[4])(*(unsigned int *)&v11[1] << 8);
      *(unsigned int *)v38 = *(unsigned int *)&v11[4];
      v39 = (void *)SUB168(*(unsigned __int128 *)v6,8);
      v12[0] = v11[0];
      v39 = *(unsigned long *)&v11[8];
      v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCsd3o7nXBhynO_6thread(v12);
      v19 = 0x109407b6f;
    }
    else {
      if (v8 == 1) {
label_104fc19c4:
        v20 = __RNCINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB9_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtCs4z3ic4TTpvl_5bytes3buf6reader6ReaderNtNtB1P_5bytes5BytesEEs3_0Csd3o7nXBhynO_6thread();
        goto label_104fc1ac8;
      }
      if (v4) {
        *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v10,v12,1);
      }
      memcpy(&v9,&v12,0x10);
      *(unsigned int *)&v6[0xc] = 0;
      memcpy(&v6,&v38,0xc);
      *(unsigned __int128 *)v12 = *(unsigned __int128 *)v6 << 0x20;
      v26 = ((unsigned long *)a1)[2];
      v3 = ((unsigned long *)a1)[3];
      if (v26 <= v3) goto label_104fc19cc;
      v20 = ((long *)a1)[1];
      v22 = *(unsigned char *)(v20 + v3);
      v24 = v22;
      v1 = v3 + 1;
      ((unsigned long *)a1)[3] = v1;
      v38._1_11_ = SUB1611(v9,5);
      v38[0] = v22;
      v7 = 1;
      *(unsigned int *)v12 = 1;
      if ('\0' <= (char)v22) { // branch-flip
        v16 = v22;
        if (v24 != 1) { // branch-flip
label_104fc1628:
          if ((!v24) && (!v7)) {
            if (v4) {
              memcpy(&v12,&v10,0x10);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v13 + 1,v12,0);
            }
            v13 = CONCAT71(SUB87(v13,1),v4 != '\0');
            __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(&v14,a1);
            if ((char)v14 != '\x01') {
              v26 = CONCAT41(v35,v34);
              v29 = (char)((unsigned long)v33 >> 0x38);
              v28 = (undefined7)v33;
              v18 = CONCAT71(v28,((char *)&v14)[7]);
              v4 = '\0';
              v23 = '\0';
              v30 = *(unsigned int *)((char *)&v14 + 1);
              v31 = *(unsigned short *)((char *)&v14 + 5);
              v27 = ((char *)&v14)[7];
label_104fc1978:
              if (3 <= (unsigned int)v8) {
                v25 = v8 - 2;
                do {
                  v20 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEENCINvB2_10skip_valueBJ_E0ECsd3o7nXBhynO_6thread(a1);
                  if (v20) goto label_104fc1ac8;
                  v25 -= 1;
                } while (v25);
                v23 = v4;
                if (v4 == '\x02') goto label_104fc19c4;
              }
              *(unsigned int *)((long)a0 + 9) = v30;
              *(unsigned short *)((long)a0 + 0xd) = v31;
              *(unsigned long *)((long)a0 + 0xf) = v18;
              *(short *)((long)a0 + 0x1b) = v26 >> 0x18;
              *(unsigned int *)((long)a0 + 0x17) = (unsigned int)(unsigned char)((unsigned long)v33 >> 0x38) | (unsigned int)(v26 << 8);
              goto label_104fc1b20;
            }
            v15 = "deltadb::git::CommitOidthread::message_segment::RunnerActivityStubthread::message_segment::RunnerActivityKindStubthread::message_segment::ThinkingStubthread::TokenUsageStubthread::ImageViewportStubthread::HistoryActorLocationthread::LanguageModelKeyStubthread::ThreadSearchSummaryStubthread::DiffCursorContextStubdeltadb::git::BlobOidStubdeltadb::git::BlobOidthread::FollowedBranchBaseStubthread::ActorLocationStubthread::SeenDiffScopeStubthread::DraftAuthorClaimStubthread::SeenDiffRevisionStubthread::SeenDiffSideRevisionStubthread::SeenDiffKeyStubthread::SeenDiffUserIdStub";
            v36 = 0x17;
            *(char ***)v12 = &v15;
            v39 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x109406849,v12);
            v37 = v33;
            *(unsigned long *)v12 = (char **)0xffffffffffffffff;
            v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsd3o7nXBhynO_6thread(v11,v12);
            v14 = &dat_1090f4906;
            v33 = 0x17;
            v39 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
            *(unsigned long **)v12 = (char **)&v14;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x10940a641,v12);
            v37 = v19;
label_104fc1a24:
            *(unsigned long *)v12 = (char **)0xffffffffffffffff;
            v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsd3o7nXBhynO_6thread(v11,v12);
            goto label_104fc1a78;
          }
        }
        else {
label_104fc1910:
          v23 = '\x01';
          if (!v7) {
            if (v4) {
              memcpy(&v11,&v10,0x10);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v12[1],v11,1);
            }
            __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(&v14,a1);
            if ((char)v14 != '\x01') {
              v26 = v34;
              v29 = (char)((unsigned long)v33 >> 0x38);
              v28 = (undefined7)v33;
              v18 = CONCAT71(v28,((char *)&v14)[7]);
              v30 = *(unsigned int *)((char *)&v14 + 1);
              v31 = *(unsigned short *)((char *)&v14 + 5);
              v27 = ((char *)&v14)[7];
              v4 = v23;
              goto label_104fc1978;
            }
            v19 = v33;
            v13 = 0x1090f4906;
            v32 = 0x17;
            *(unsigned long **)v12 = (unsigned long *)&v13;
            v39 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x10940a5fd,v12);
            v37 = v19;
            goto label_104fc1a24;
          }
        }
        v39 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
        *(unsigned char **)v12 = (char **)&v16;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v17,0x10935f570,v12);
        v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v17);
label_104fc1a78:
        ;
      }
      else {
        if (v24 <= 0x8f) {
          v22 &= 0xf;
          v21 = 0x80;
label_104fc1a50:
          *(unsigned short *)&v14 = CONCAT11(v22,(char)v21);
          *(unsigned long *)&v11[8] = __RNvXs4_NtCs4XOKGQdHBC6_3rmp6markerNtB5_6MarkerNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v11 = (unsigned long)&v14;
          v19 = 0x1093b96b8;
label_104fc1a70:
          v18 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v19,v11);
          goto label_104fc1a78;
        }
        if (0xa0 <= v24) {
          if (v24 < 0xc0) {
            v22 &= 0x1f;
            v21 = 0xa0;
            goto label_104fc1a50;
          }
          v21 = v24;
          if (0xe0 <= v24)
            v21 = 0xe0;
          if (v21 - 0xcc <= 3) {
            __RINvCscrEF41KkH36_9versioned22read_recorded_unsignedINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(v11,a1,v21,v24,v12);
            if (!(v11[0] & 1)) {
              v7 = 1;
              v16 = v11[1];
              goto label_104fc1740;
            }
            goto label_104fc1a40;
          }
          if (2 <= v21 - 0xdc) goto label_104fc1a50;
          v2 = v26;
          if (v1 <= v26)
            v2 = v1;
          if (v24 != 0xdc) { // branch-flip
            if (4 <= v26 - v2) {
              v24 = *(unsigned int *)(v20 + v2);
              ((long *)a1)[3] = v3 + 5;
              __RINvMsn_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB6_8ArrayVechKje_E16extend_from_iterAhj4_Kb1_ECsd3o7nXBhynO_6thread(v12,v24,s_1098a6c88);
              v24 = (v24 & 0xff00ff00) >> 8 | (v24 & 0xff00ff) << 8;
              v24 = v24 >> 0x10 | v24 << 0x10;
label_104fc18d8:
              v14 = (unsigned long)CONCAT44(((unsigned int *)&v14)[1],v24);
              if (v24 != 2) {
                *(void **)&v11[8] = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
                goto label_104fc1b8c;
              }
              __RINvCscrEF41KkH36_9versioned24read_recorded_variant_idINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(v11,a1,v12);
              goto label_104fc18f8;
            }
          }
          else if (2 <= v26 - v2) {
            ((long *)a1)[3] = v3 + 3;
            v5 = *(unsigned short *)(v20 + v2);
            __RINvMsn_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB6_8ArrayVechKje_E16extend_from_iterAhj2_Kb1_ECsd3o7nXBhynO_6thread(v12,v5,s_1098a6c88);
            v24 = (unsigned int)(v5 >> 8) | (v5 & 0xff00ff) << 8;
            goto label_104fc18d8;
          }
label_104fc19cc:
          ((unsigned long *)a1)[3] = v26;
          v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCsd3o7nXBhynO_6thread(0x1098a97d0);
          goto label_104fc1a78;
        }
        v14 = (unsigned long)CONCAT71(SUB87(v14,1),(char)(v24 & 0xf));
        if ((v24 & 0xf) != 2) {
          *(void **)&v11[8] = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
label_104fc1b8c:
          *(unsigned long *)v11 = (unsigned long)&v14;
          v19 = 0x1093b968e;
          goto label_104fc1a70;
        }
        __RINvCscrEF41KkH36_9versioned24read_recorded_variant_idINtNtNtCs8Mbv00yxnRz_4core2io6cursor6CursorINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsd3o7nXBhynO_6thread(v11,a1,v12);
label_104fc18f8:
        if (!(v11[0] & 1)) {
          v7 = 0;
          v16 = v11[1];
label_104fc1740:
          v24 = v16;
          if (v16 == 1) goto label_104fc1910;
          goto label_104fc1628;
        }
label_104fc1a40:
        v18 = (unsigned long)*(unsigned long *)&v11[8];
      }
      v19 = 0x109407b37;
    }
    *(unsigned long **)v12 = (unsigned long *)&v14;
    v39 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
    v33 = 0x17;
    v14 = "deltadb::delta::DeltaIdselection::CommentAnchorStubthread::message_segment::ChangeGuideHighlightLineStub";
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,v19,v12);
    *(unsigned long *)v12 = (char **)0xffffffffffffffff;
    v37 = v18;
    v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsd3o7nXBhynO_6thread(v11,v12);
  }
  else {
    v20 = __RNCINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB9_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtCs4z3ic4TTpvl_5bytes3buf6reader6ReaderNtNtB1P_5bytes5BytesEEs2_0Csd3o7nXBhynO_6thread();
  }
label_104fc1ac8:
  v14 = "deltadb::delta::TimelineIdselection::EditorCursorSelectionStubthread::message_segment::ThinkingSettingsStubthread::subthreads::SavedSubthreadResponseStubthread::subagents::PendingWorktreeMergeStubcomment_set::TargetMetaStubselection::EditorCursorLocationStubthread::subagents::SubthreadMergePlanStubselection::DiffCursorSelectionStubthread::message_segment::ModelChangedStubthread::subthreads::CompletionReportingStubcomment_set::TargetRegionStubselection::DiffCursorAnchorStubthread::message_segment::WorktreesUpdatedStubselection::BufferSelectionStubthread::message_segment::ChangeGuideHighlightBlockStubthread::subagents::AgentMessageAuthorStubthread::worktrees::ExternalChangesHeadKeyStubcomment_set::CommentSourceReferenceStubthread::ThreadIddeltadb::history::MapIddeltadb::delta::DeltaIdselection::CommentAnchorStubthread::message_segment::ChangeGuideHighlightLineStub";
  v33 = 0x1a;
  *(unsigned long **)v12 = (unsigned long *)&v14;
  v39 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x109406849,v12);
  *(unsigned long *)v12 = (char **)0xffffffffffffffff;
  v37 = v20;
  v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsd3o7nXBhynO_6thread(v11,v12);
  v23 = '\x02';
label_104fc1b20:
  *a0 = v19;
  *(char *)&a0[1] = v23;
  return;
}
