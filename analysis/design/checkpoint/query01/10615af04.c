// Generated c pseudocode; not original source.
// Address: 0x10615af04; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x6
{
  char v1; // w21
  char v2 [16]; // q0 | stack - 0x147 | stack - 0x148 | stack - 0x14f | stack - 0x150 | stack - 0x200 | stack - 0x2e0
  long v3; // stack - 0x150 | stack - 0x1d0 | stack - 0x2f0 | stack - 0xf0 | x10 | x11 | x8
  char *v4; // stack - 0x160 | stack - 0x330 | x10 | x20 | x9
  char v5; // stack - 0x158 | w20
  char v6; // stack - 0x150 | stack - 0x324 | w10 | w9
  unsigned int v7; // stack - 0x10c | w28 | w9
  unsigned int v8; // stack - 0x10c | w24 | w9
  char *v9; // stack - 0x108 | stack - 0x318 | x0 | x10 | x9
  char *v10; // stack - 0x108 | stack - 0x338 | stack - 0x98 | x10 | x25 | x9
  char *v11; // q0 | stack - 0x2b8 | stack - 0xf8
  unsigned long v12; // stack - 0x308 | stack - 0xe8 | x10 | x19 | x8 | x9
  unsigned long v13; // stack - 0x10c | stack - 0x110 | w24 | w28 | w8 | w9 | x8 | x9
  char v14 [16]; // q0 | stack - 0x2a0 | stack - 0xa0
  char v15; // stack - 0x110 | stack - 0xa0 | w8
  char v16 [16]; // stack - 0x1b8
  char *v17; // stack - 0x160 | stack - 0x1a8 | stack - 0x330 | w8 | x10 | x20 | x9
  char v18; // stack - 0x1b9 | w8
  char v19 [16]; // stack - 0x1a0
  char v20; // stack - 0x1a1 | w20
  char v21 [16]; // stack - 0x170
  char v22; // stack - 0x171 | w8
  char v23; // stack - 0x158 | w20
  char *v24; // stack - 0x108 | stack - 0xe0 | x8
  char v25 [16]; // stack - 0x120
  char v26; // stack - 0x121 | w8
  char v27 [16]; // stack - 0x265
  char v28 [16]; // stack - 0x254
  char v29 [16]; // stack - 0x243
  char v30; // stack - 0x244
  char v31 [16]; // stack - 0x232
  char v32; // stack - 0x233
  char v33 [16]; // stack - 0x221
  char v34; // stack - 0x222 | w8
  char *v35; // stack - 0xb8
  char v36 [16]; // stack - 0x210
  char v37; // stack - 0x211 | w8
  char *v38; // stack - 0x108 | stack - 0x318 | stack - 0x348 | stack - 0x98 | stack - 0xf8 | x0 | x10 | x11 | x20 | x21 | x24 | x9
  unsigned long v39; // x0
  long v40; // stack - 0x310 | stack - 0xf8 | x0 | x10 | x20 | x8
  unsigned long v41; // stack - 0x320 | x0 | x10 | x8
  long v42; // stack - 0x100 | stack - 0x1f0 | stack - 0x2d0 | x0 | x10 | x8
  long v43; // x0 | x1 | x23
  char *v44; // x1 | x25 | x8
  char *v45; // stack - 0x340 | x1 | x24 | x9
  long v46; // x1 | x23
  int v47; // w21 | w24
  char v48 [16]; // q0 | stack - 0xa0 | x1:x0
  long v49; // d0 | stack - 0x110 | stack - 0x2e0
  long v50; // q0 | stack - 0x108 | stack - 0x2d8
  unsigned long v51; // d0 | stack - 0x190 | stack - 0x290 | stack - 0xa0
  undefined6 v52; // stack - 0x288 | stack - 0x98
  char v53; // stack - 0x282
  char v54; // stack - 0x181 | stack - 0x281
  undefined6 v55; // stack - 0x280 | stack - 0x90
  unsigned int v56; // stack - 0x27a
  unsigned int v57; // stack - 0x276 | w8
  char v58; // stack - 0x266 | w24
  char v59; // stack - 0x255 | w8
  long v60; // stack - 0x100 | stack - 0x140 | stack - 0x1f0 | stack - 0x2d0 | x10 | x8
  long v61; // d0 | stack - 0x100 | stack - 0x160 | stack - 0x1e0 | stack - 0x300
  long v62; // q0 | stack - 0x158 | stack - 0x1d8 | stack - 0x2f8
  long v63; // stack - 0x150 | stack - 0x1d0 | stack - 0x2f0 | stack - 0xf0 | x10 | x11 | x8
  unsigned int v64; // stack - 0x15f | stack - 0x1a8 | stack - 0x279 | w8
  undefined3 v65; // stack - 0x1a4
  unsigned long v66; // d0 | stack - 0x190
  undefined7 v67; // stack - 0x14f | stack - 0x188
  char v68; // stack - 0x148 | stack - 0x181
  undefined7 v69; // stack - 0x147 | stack - 0x180
  undefined7 v70; // stack - 0x157
  char v71; // stack - 0x150 | stack - 0x324 | w10 | w9
  undefined7 v72; // stack - 0x14f
  char v73; // stack - 0x148
  undefined7 v74; // stack - 0x147
  long v75; // stack - 0x140 | x8
  unsigned long v76; // stack - 0x138 | x26
  char *v77; // stack - 0x108 | stack - 0x318 | stack - 0x338 | stack - 0x340 | stack - 0x348 | stack - 0x98 | x0 | x1 | x10 | x11 | x24 | x25 | x8 | x9
  long v78; // d0 | stack - 0x100 | stack - 0x2c0
  char *v79; // q0 | stack - 0x108 | stack - 0x160 | stack - 0x2b8 | stack - 0x318 | stack - 0x330 | stack - 0xf8 | x0 | x10 | x20 | x21 | x22 | x9
  long v80; // stack - 0x2b0 | stack - 0xf0 | x10 | x8
  unsigned long v81; // stack - 0x308 | stack - 0x350 | stack - 0xe8 | x10 | x11 | x19 | x8 | x9
  char v82 [16]; // q0 | stack - 0x100 | stack - 0xd8
  unsigned long v83; // stack - 0xb0
  char *v84; // stack - 0x108 | stack - 0xa8 | x8
  unsigned char v85; // stack - 0x9f | w8
  char v86; // stack - 0x9e
  char v87; // stack - 0x10d | stack - 0x9d | w9
  unsigned int v88; // stack - 0x10c | stack - 0x9c | w24 | w28 | w9
  undefined6 v89; // stack - 0x98
  unsigned short v90; // stack - 0x92
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v13,a1);
  v7 = ((unsigned int *)&v13)[1];
  if ((char)v13 != '\xff') {
    v86 = (char)(v13 >> 0x10);
    v85 = v13 >> 8;
    v87 = ((char *)&v13)[3];
    v15 = v13;
    v88 = ((unsigned int *)&v13)[1];
    v90 = (unsigned short)((unsigned long)v77 >> 0x30);
    v89 = SUB86(v77,0);
    v40 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v15);
    goto label_10615b6b0;
  }
  if (!((unsigned int *)&v13)[1]) {
    v40 = __RNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsc_0Bb_();
    goto label_10615b6b0;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    v48 = *(char (*)[16])&a2[1];
    v90 = SUB162(v48,0xe);
    v89 = SUB166(v48,8);
    v88 = SUB164(v48,4);
    v87 = SUB161(v48,3);
    v86 = SUB161(v48,2);
    v85 = SUB161(v48,1);
    v15 = SUB161(v48,0);
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v14,&v15,0);
  }
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v13,a1);
  v8 = ((unsigned int *)&v13)[1];
  if ((char)v13 != '\xff') { // branch-flip
    v86 = (char)(v13 >> 0x10);
    v85 = v13 >> 8;
    v87 = ((char *)&v13)[3];
    v15 = v13;
    v88 = ((unsigned int *)&v13)[1];
    v90 = (unsigned short)((unsigned long)v77 >> 0x30);
    v89 = SUB86(v77,0);
    v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v15);
  }
  else if (((unsigned int *)&v13)[1]) { // branch-flip
    if (v1) {
      v90 = SUB162(*(unsigned __int128 *)v14,0xe);
      v89 = SUB166(*(unsigned __int128 *)v14,8);
      v88 = SUB164(*(unsigned __int128 *)v14,4);
      v87 = SUB161(*(unsigned __int128 *)v14,3);
      v86 = SUB161(*(unsigned __int128 *)v14,2);
      v85 = SUB161(*(unsigned __int128 *)v14,1);
      v15 = SUB161(*(unsigned __int128 *)v14,0);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v16,&v15,0);
    }
    v18 = v1 != '\0';
    __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v17,a1,&v18);
    if ((char)v17 != '\x01') { // branch-flip
      v6 = v71;
      v65 = (undefined3)((unsigned long)v17 >> 0x28);
      v64 = *(unsigned int *)((char *)&v17 + 1);
      if (v8 != 1) { // branch-flip
        v41 = CONCAT71(v70,v23);
        if (v1) {
          v90 = SUB162(*(unsigned __int128 *)v14,0xe);
          v89 = SUB166(*(unsigned __int128 *)v14,8);
          v88 = SUB164(*(unsigned __int128 *)v14,4);
          v87 = SUB161(*(unsigned __int128 *)v14,3);
          v86 = SUB161(*(unsigned __int128 *)v14,2);
          v85 = SUB161(*(unsigned __int128 *)v14,1);
          v15 = SUB161(*(unsigned __int128 *)v14,0);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v19,&v15,1);
        }
        v20 = v1 != '\0';
        __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v17,a1,&v20);
        v5 = v23;
        v4 = v17;
        if (v23 == '\x02') {
          v24 = (char *)0x1091c4e1c;
          *(unsigned long *)v82 = 0x1a;
          v88 = (unsigned long)&v24 >> 0x20;
          v87 = (char)((unsigned long)&v24 >> 0x18);
          v86 = (char)((unsigned long)&v24 >> 0x10);
          v85 = (unsigned long)&v24 >> 8;
          v15 = (char)&v24;
          v90 = 0;
          v89 = 0x1062ff84c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10942dccd,&v15);
          v79 = v17;
          v88 = 0xffffffff;
          v87 = 0xff;
          v86 = 0xff;
          v85 = 0xff;
          v15 = '\xff';
          v40 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v13,&v15);
          v88 = (unsigned long)&v17 >> 0x20;
          v87 = (char)((unsigned long)&v17 >> 0x18);
          v86 = (char)((unsigned long)&v17 >> 0x10);
          v85 = (unsigned long)&v17 >> 8;
          v15 = (char)&v17;
          v41 = 0x10942fe46;
          goto label_10615b538;
        }
        v66 = CONCAT17(v71,v70);
        v67 = v72;
        v69 = v74;
        v68 = v73;
        if (v8 < 3) {
          v38 = (char *)__RNCINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsj_0Bb_();
          goto label_10615b664;
        }
        if (v1) {
          v90 = SUB162(*(unsigned __int128 *)v14,0xe);
          v89 = SUB166(*(unsigned __int128 *)v14,8);
          v88 = SUB164(*(unsigned __int128 *)v14,4);
          v87 = SUB161(*(unsigned __int128 *)v14,3);
          v86 = SUB161(*(unsigned __int128 *)v14,2);
          v85 = SUB161(*(unsigned __int128 *)v14,1);
          v15 = SUB161(*(unsigned __int128 *)v14,0);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v21,&v15,2);
        }
        v22 = v1 != '\0';
        __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v13,a1,&v22);
        if (v13 == 1) {
          v35 = "failed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
          v83 = 0x24;
          v84 = v77;
          v88 = 0xffffffff;
          v87 = 0xff;
          v86 = 0xff;
          v85 = 0xff;
          v15 = '\xff';
          v40 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v35,&v15);
          v24 = "deltadb::history_checkpoint::CheckpointBuildIdentitydeltadb::merge_base_records::PublishedBasedeltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>deltadb::file_tree_state::InodeLocationdeltadb::worktree_text::MergeInsertionChunkdeltadb::seal::IndexedSealedInterval<deltadb::delta::LocalDeltaId>deltadb::seal::IndexedSealedInterval<deltadb::delta::DeltaId>deltadb::repository::dag::RepositoryDeltaVersiondeltadb::history::dag::HistoryDagNodedeltadb::history_checkpoint::CachedCheckpointBasedeltadb::rope::ChunkSummarydeltadb::seal::SealedIntervalSummary<deltadb::delta::LocalDeltaId>deltadb::seal::SealedIntervalSummary<deltadb::delta::DeltaId>deltadb::file_tree::SetLineEndingsDeltadeltadb::history::dag::EpochVersiondeltadb::fragment_index::FragmentIndexSnapshot<deltadb::delta::DeltaId>";
          *(unsigned long *)v82 = 0x34;
          v88 = (unsigned long)&v24 >> 0x20;
          v87 = (char)((unsigned long)&v24 >> 0x18);
          v86 = (char)((unsigned long)&v24 >> 0x10);
          v85 = (unsigned long)&v24 >> 8;
          v15 = (char)&v24;
          v90 = 0;
          v89 = 0x1062ff84c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x109432c9a,&v15);
          v79 = (char *)v40;
          goto label_10615b654;
        }
        *(unsigned long *)&v82[8] = (unsigned long)v79;
        *(unsigned long *)v82 = v78;
        v24 = v77;
        __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&v23,&v24);
        v40 = CONCAT71(v70,v23);
        memcpy(&v2[1],&v72,7);
        v2[0] = v71;
        v2[8] = v73;
        memcpy(&v2[9],&v74,7);
        v60 = v75;
        if (v8 != 3) { // branch-flip
          if (v1) {
            v90 = SUB162(*(unsigned __int128 *)v14,0xe);
            v89 = SUB166(*(unsigned __int128 *)v14,8);
            v88 = SUB164(*(unsigned __int128 *)v14,4);
            v87 = SUB161(*(unsigned __int128 *)v14,3);
            v86 = SUB161(*(unsigned __int128 *)v14,2);
            v85 = SUB161(*(unsigned __int128 *)v14,1);
            v15 = SUB161(*(unsigned __int128 *)v14,0);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v25,&v15,3);
          }
          v26 = v1 != '\0';
          __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v15,a1,&v26);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsL_NtB1e_18history_checkpointNtB3w_23CheckpointBuildIdentityNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB1e_(&v13,&v15);
          v9 = v77;
          if (!(v13 & 1)) {
            v12 = v81;
            v61 = v78;
            v62 = (long)v79;
            v63 = v80;
            if (5 <= v8) {
              v47 = v8 - 4;
              do {
                v38 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                if (v38) {
                  if (2 <= v12)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12 << 5,8);
                  goto label_10615b6e8;
                }
                v47 -= 1;
              } while (v47);
            }
            v3 = v63;
            v42 = v60;
            v57 = CONCAT31(v65,((char *)&v64)[3]);
            v51 = v66;
            v53 = (char)((undefined7)v67 >> 0x30);
            v52 = (undefined6)v67;
            *(char *)&v56 = (char)((undefined7)v69 >> 0x30);
            v56 = CONCAT31((undefined3)v64,(char)v56);
            v55 = (undefined6)v69;
            v54 = v68;
            if (v7 == 1) {
              *a0 = __RNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0Bb_();
              *(char *)&a0[1] = 2;
label_10615b71c:
              if (2 <= v76)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v76 << 5,8);
              if (v12 <= 1)
                return;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12 << 5,8); // return-dupe
              return;
            }
            if (v1) {
              v48 = *(char (*)[16])&a2[1];
              v90 = SUB162(v48,0xe);
              v89 = SUB166(v48,8);
              v88 = SUB164(v48,4);
              v87 = SUB161(v48,3);
              v86 = SUB161(v48,2);
              v85 = SUB161(v48,1);
              v15 = SUB161(v48,0);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v27,&v15,1);
            }
            v58 = v1 != '\0';
            __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECs3D23YHuNlAj_7deltadb(&v13,a1);
            if ((char)v13 != '\xff') { // branch-flip
              v87 = (char)(v13 >> 0x18);
              v86 = (char)(v13 >> 0x10);
              v85 = v13 >> 8;
              v88 = ((unsigned int *)&v13)[1];
              v15 = v13;
              v90 = (unsigned short)((unsigned long)v77 >> 0x30);
              v89 = SUB86(v77,0);
              v79 = (long)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v15);
              v88 = (unsigned long)&v17 >> 0x20;
              v87 = (char)((unsigned long)&v17 >> 0x18);
              v86 = (char)((unsigned long)&v17 >> 0x10);
              v85 = (unsigned long)&v17 >> 8;
              v15 = (char)&v17;
              v41 = 0x1094304a9;
label_10615b7ec:
              v90 = 0;
              v89 = 0x1062ff84c;
              v70 = 0;
              v23 = '5';
              v17 = "deltadb::history_checkpoint::CheckpointReplayProgressdeltadb::fragment_index::AliasSourceKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasSourceKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointInodeKind";
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,v41,&v15);
              v88 = 0xffffffff;
              v87 = 0xff;
              v86 = 0xff;
              v85 = 0xff;
              v15 = '\xff';
              v77 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v13,&v15);
label_10615b38c:
              *a0 = (long)v77;
              *(char *)&a0[1] = 2;
            }
            else {
              v38 = v77;
              if (v7 < 3) {
                v42 = __RNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEse_0Bb_();
label_10615b914:
                *a0 = v42;
                *(char *)&a0[1] = 2;
                if (2 <= v76)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v76 << 5,8);
                if (v12 < 2)
                  return;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12 << 5,8);
                return;
              }
              if (v1) {
                v48 = *(char (*)[16])&a2[1];
                v90 = SUB162(v48,0xe);
                v89 = SUB166(v48,8);
                v88 = SUB164(v48,4);
                v87 = SUB161(v48,3);
                v86 = SUB161(v48,2);
                v85 = SUB161(v48,1);
                v15 = SUB161(v48,0);
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v28,&v15,2);
              }
              v59 = v1 != '\0';
              __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECs3D23YHuNlAj_7deltadb(&v13,a1);
              if ((char)v13 != '\xff') {
                v87 = (char)(v13 >> 0x18);
                v86 = (char)(v13 >> 0x10);
                v85 = v13 >> 8;
                v88 = ((unsigned int *)&v13)[1];
                v15 = v13;
                v90 = (unsigned short)((unsigned long)v77 >> 0x30);
                v89 = SUB86(v77,0);
                v79 = (long)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v15);
                v88 = (unsigned long)&v17 >> 0x20;
                v87 = (char)((unsigned long)&v17 >> 0x18);
                v86 = (char)((unsigned long)&v17 >> 0x10);
                v85 = (unsigned long)&v17 >> 8;
                v15 = (char)&v17;
                v41 = 0x1094304ea;
                goto label_10615b7ec;
              }
              v10 = v77;
              if (v7 == 3) {
                v42 = __RNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0Bb_();
                goto label_10615b914;
              }
              if (!v1) {
                v30 = 0;
                v48 = __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(a1,&v30);
                v48 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultyNtB5_5ErrorEINtB5_7ContextyB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB2J_(SUB168(v48,0),SUB168(v48,8));
                v45 = SUB168(v48,8);
                v44 = v45;
                if (!(SUB168(v48,0) & 1)) goto label_10615b2ec;
label_10615b388:
                v77 = v45;
                goto label_10615b38c;
              }
              v48 = *(char (*)[16])&a2[1];
              v90 = SUB162(v48,0xe);
              v89 = SUB166(v48,8);
              v88 = SUB164(v48,4);
              v87 = SUB161(v48,3);
              v86 = SUB161(v48,2);
              v85 = SUB161(v48,1);
              v15 = SUB161(v48,0);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v29,&v15,3);
              v30 = 1;
              v48 = __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(a1,&v30);
              v48 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultyNtB5_5ErrorEINtB5_7ContextyB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB2J_(SUB168(v48,0),SUB168(v48,8));
              v45 = SUB168(v48,8);
              v44 = v45;
              if (SUB168(v48,0) & 1) goto label_10615b388;
label_10615b2ec:
              if (v7 < 5) {
                v42 = __RNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsg_0Bb_();
                goto label_10615b914;
              }
              if (v1) { // branch-flip
                v48 = *(char (*)[16])&a2[1];
                v90 = SUB162(v48,0xe);
                v89 = SUB166(v48,8);
                v88 = SUB164(v48,4);
                v87 = SUB161(v48,3);
                v86 = SUB161(v48,2);
                v85 = SUB161(v48,1);
                v15 = SUB161(v48,0);
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v31,&v15,4);
                v32 = 1;
                v48 = __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(a1,&v32);
                v48 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultyNtB5_5ErrorEINtB5_7ContextyB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB2J_(SUB168(v48,0),SUB168(v48,8));
                v45 = SUB168(v48,8);
                v39 = SUB168(v48,0);
              }
              else {
                v32 = 0;
                v48 = __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(a1,&v32);
                v48 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultyNtB5_5ErrorEINtB5_7ContextyB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB2J_(SUB168(v48,0),SUB168(v48,8));
                v45 = SUB168(v48,8);
                v39 = SUB168(v48,0);
              }
              if (v39 & 1) goto label_10615b388;
              if (v7 == 5) {
                *a0 = __RNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsh_0Bb_();
                *(char *)&a0[1] = 2;
                goto label_10615b71c;
              }
              if (v1) {
                v48 = *(char (*)[16])&a2[1];
                v90 = SUB162(v48,0xe);
                v89 = SUB166(v48,8);
                v88 = SUB164(v48,4);
                v87 = SUB161(v48,3);
                v86 = SUB161(v48,2);
                v85 = SUB161(v48,1);
                v15 = SUB161(v48,0);
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v33,&v15,5);
              }
              v34 = v1 != '\0';
              __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v15,a1,&v34);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2W_NtB1e_18history_checkpointNtB3x_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0EB1e_(&v13,&v15);
              v11 = v79;
              if (v13 == 1) goto label_10615b38c;
              if (v7 < 7) {
                v46 = 0;
                goto label_10615b6bc;
              }
              __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(&v15,a1);
              if (v15 != '\x01') {
                if (v85 & 1) // branch-flip
                  v46 = 0;
                else {
                  if (v1) {
                    v48 = *(char (*)[16])&a2[1];
                    v90 = SUB162(v48,0xe);
                    v89 = SUB166(v48,8);
                    v88 = SUB164(v48,4);
                    v87 = SUB161(v48,3);
                    v86 = SUB161(v48,2);
                    v85 = SUB161(v48,1);
                    v15 = SUB161(v48,0);
                    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v36,&v15,6);
                  }
                  v37 = v1 != '\0';
                  v48 = __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(a1,&v37);
                  v48 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultyNtB5_5ErrorEINtB5_7ContextyB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0EB2J_(SUB168(v48,0),SUB168(v48,8));
                  v43 = SUB168(v48,8);
                  v46 = v43;
                  if (SUB168(v48,0) & 1) goto label_10615b5b8;
                }
                for (v47 = v7 - 7; v47; v47 = v47 + -1) {
                  v43 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                  if (v43) goto label_10615b5b8;
                }
label_10615b6bc:
                v49 = SUB168(*(unsigned __int128 *)v2,0);
                v50 = SUB168(*(unsigned __int128 *)v2,8);
                a0[0x15] = v78;
                a0[0x16] = (long)v11;
                a0[0x17] = v80;
                a0[0x18] = v81;
                *a0 = (long)v4;
                *(char *)&a0[1] = v5;
                *(unsigned long *)((long)a0 + 0x17) = CONCAT62(v55,CONCAT11(v54,v53));
                *(unsigned long *)((long)a0 + 0x1f) = CONCAT44(v57,v56);
                *(unsigned long *)((long)a0 + 9) = v51;
                *(unsigned long *)((long)a0 + 0x11) = CONCAT26(CONCAT11(v54,v53),v52);
                *(unsigned long *)((long)a0 + 0x27) = v41;
                ((char *)a0)[0x2f] = v6;
                a0[6] = v40;
                a0[7] = v49;
                a0[8] = v50;
                a0[9] = v42;
                a0[10] = v76;
                a0[0xb] = (long)v9;
                a0[0xc] = v61;
                a0[0xd] = v62;
                a0[0xe] = v3;
                a0[0xf] = v12;
                a0[0x10] = (long)v38;
                a0[0x11] = (long)v10;
                a0[0x12] = (long)v44;
                a0[0x13] = (long)v45;
                a0[0x14] = (long)v77;
                a0[0x19] = v46;
                return;
              }
              v43 = CONCAT26(v90,v89);
label_10615b5b8:
              *a0 = v43;
              *(char *)&a0[1] = 2;
              if (2 <= v81)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v81 << 5,8);
            }
            if (2 <= v76) { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v76 << 5,8);
              if (v12 <= 1)
                return;
            }
            else if (v12 <= 1)
              return;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12 << 5,8);
            return;
          }
          v38 = v77;
        }
        else {
          v38 = (char *)__RNCINvXsL_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB8_23CheckpointBuildIdentityNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0Ba_();
        }
label_10615b6e8:
        if (2 <= v76)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v76 << 5,8);
      }
      else {
        v38 = (char *)__RNCINvXsL_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB8_23CheckpointBuildIdentityNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Ba_();
      }
    }
    else {
      v24 = "deltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
      *(unsigned long *)v82 = 0x1b;
      v88 = (unsigned long)&v24 >> 0x20;
      v87 = (char)((unsigned long)&v24 >> 0x18);
      v86 = (char)((unsigned long)&v24 >> 0x10);
      v85 = (unsigned long)&v24 >> 8;
      v15 = (char)&v24;
      v90 = 0;
      v89 = 0x1062ff84c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10942dccd,&v15);
      v88 = 0xffffffff;
      v87 = 0xff;
      v86 = 0xff;
      v85 = 0xff;
      v15 = '\xff';
      v79 = (char *)CONCAT71(v70,v23);
      v40 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v13,&v15);
      v88 = (unsigned long)&v17 >> 0x20;
      v87 = (char)((unsigned long)&v17 >> 0x18);
      v86 = (char)((unsigned long)&v17 >> 0x10);
      v85 = (unsigned long)&v17 >> 8;
      v15 = (char)&v17;
      v41 = 0x109432d14;
label_10615b538:
      v90 = 0;
      v89 = 0x1062ff84c;
      v70 = 0;
      v23 = '4';
      v17 = "deltadb::history_checkpoint::CheckpointBuildIdentitydeltadb::merge_base_records::PublishedBasedeltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>deltadb::file_tree_state::InodeLocationdeltadb::worktree_text::MergeInsertionChunkdeltadb::seal::IndexedSealedInterval<deltadb::delta::LocalDeltaId>deltadb::seal::IndexedSealedInterval<deltadb::delta::DeltaId>deltadb::repository::dag::RepositoryDeltaVersiondeltadb::history::dag::HistoryDagNodedeltadb::history_checkpoint::CachedCheckpointBasedeltadb::rope::ChunkSummarydeltadb::seal::SealedIntervalSummary<deltadb::delta::LocalDeltaId>deltadb::seal::SealedIntervalSummary<deltadb::delta::DeltaId>deltadb::file_tree::SetLineEndingsDeltadeltadb::history::dag::EpochVersiondeltadb::fragment_index::FragmentIndexSnapshot<deltadb::delta::DeltaId>";
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,v41,&v15);
      v79 = (char *)v40;
label_10615b654:
      v88 = 0xffffffff;
      v87 = 0xff;
      v86 = 0xff;
      v85 = 0xff;
      v15 = '\xff';
      v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v13,&v15);
    }
  }
  else {
    v38 = (char *)__RNCINvXsL_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB8_23CheckpointBuildIdentityNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Ba_();
  }
label_10615b664:
  v17 = "deltadb::history_checkpoint::CheckpointReplayProgressdeltadb::fragment_index::AliasSourceKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasSourceKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointInodeKind";
  v70 = 0;
  v23 = '5';
  v88 = (unsigned long)&v17 >> 0x20;
  v87 = (char)((unsigned long)&v17 >> 0x18);
  v86 = (char)((unsigned long)&v17 >> 0x10);
  v85 = (unsigned long)&v17 >> 8;
  v15 = (char)&v17;
  v90 = 0;
  v89 = 0x1062ff84c;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x1094305f2,&v15);
  v88 = 0xffffffff;
  v87 = 0xff;
  v86 = 0xff;
  v85 = 0xff;
  v15 = '\xff';
  v79 = v38;
  v40 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v13,&v15);
label_10615b6b0:
  *a0 = v40;
  *(char *)&a0[1] = 2;
  return;
}
