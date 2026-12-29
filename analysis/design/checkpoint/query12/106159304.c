// Generated c pseudocode; not original source.
// Address: 0x106159304; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long *a1,char *a2) // return-dupe x4
{
  char v1; // w26
  char v2 [16]; // q0 | stack - 0x190 | stack - 0x1d0 | stack - 0xab | stack - 0xb0 | stack - 0xb7
  unsigned int v3; // stack - 0x18c | stack - 0x28c | w25 | w9
  long v4; // tmp
  void *v5; // stack - 0x188 | stack - 0x288 | stack - 0xa8 | x27
  char v6; // stack - 0xb8 | w24
  unsigned long v7; // stack - 0x18c | stack - 0x190 | stack - 0x28c | stack - 0x290 | w25 | w8 | w9 | x22
  char v8 [16]; // stack - 0x1e0
  char v9 [4]; // q0 | stack - 0x190 | stack - 0x290 | w8 | x22 | x8
  long v10; // stack - 0x1a8 | stack - 0x298 | stack - 0xc0 | w8 | x11 | x28
  char v11; // stack - 0x1e1 | tmpzr | w8 | zr
  char v12 [16]; // stack - 0x1b8
  char v13; // stack - 0x1b9 | w22
  char v14 [16]; // stack - 0x1a0
  char v15; // stack - 0x1a1 | w8
  char v16 [16]; // stack - 0xe0
  char v17; // stack - 0xe1 | w8
  unsigned long v18; // stack - 0xa0 | w21 | w8 | x8
  char *v19; // stack - 0xd0
  unsigned long v20; // x0 | x20
  long v21; // x0
  unsigned long *v22; // x1
  unsigned char v23; // stack - 0x9f | w21
  int v24; // w25
  long v25; // stack - 0x188 | stack - 0x288 | stack - 0xa8 | x10 | x27
  char v26 [16]; // d0 | q0 | stack - 0x180 | stack - 0x280
  char v27 [16]; // d1 | q1 | stack - 0x170 | stack - 0x270
  long v28; // d0 | stack - 0x160 | stack - 0x260
  long v29; // q0 | stack - 0x158 | stack - 0x258
  long v30; // d1 | stack - 0x150 | stack - 0x250
  long v31; // q1 | stack - 0x148 | stack - 0x248
  long v32; // d0 | stack - 0x140 | stack - 0x240
  long v33; // q0 | stack - 0x138 | stack - 0x238
  long v34; // d1 | stack - 0x130 | stack - 0x230
  long v35; // q1 | stack - 0x128 | stack - 0x228
  long v36; // d0 | stack - 0x120 | stack - 0x220
  long v37; // q0 | stack - 0x118 | stack - 0x218
  long v38; // d1 | stack - 0x110 | stack - 0x210
  long v39; // q1 | stack - 0x108 | stack - 0x208
  long v40; // d0 | stack - 0x100 | stack - 0x200
  long v41; // q0 | stack - 0x1f8 | stack - 0xf8
  long v42; // stack - 0x1f0 | stack - 0xf0 | x10 | x8
  unsigned long v43; // d0 | stack - 0x1d0
  undefined7 v44; // stack - 0x1c8
  char v45; // stack - 0x1c1 | stack - 0xa8
  undefined7 v46; // stack - 0x1c0 | stack - 0xa7
  unsigned int v47; // stack - 0x1a8 | stack - 0xbf | w8
  undefined3 v48; // stack - 0x1a4
  char v49 [12]; // stack - 0x18c | stack - 0x28c | w25 | w9
  void *v50; // stack - 0x188 | stack - 0x288 | stack - 0xa8 | x10 | x27
  char v51 [16]; // q0 | stack - 0x180 | stack - 0x280
  char v52 [16]; // q1 | stack - 0x170 | stack - 0x270
  long v53; // d0 | stack - 0x160 | stack - 0x260
  long v54; // q0 | stack - 0x158 | stack - 0x258
  long v55; // d1 | stack - 0x150 | stack - 0x250
  long v56; // q1 | stack - 0x148 | stack - 0x248
  long v57; // d0 | stack - 0x140 | stack - 0x240
  long v58; // q0 | stack - 0x138 | stack - 0x238
  long v59; // d1 | stack - 0x130 | stack - 0x230
  long v60; // q1 | stack - 0x128 | stack - 0x228
  long v61; // d0 | stack - 0x120 | stack - 0x220
  long v62; // q0 | stack - 0x118 | stack - 0x218
  long v63; // d1 | stack - 0x110 | stack - 0x210
  long v64; // q1 | stack - 0x108 | stack - 0x208
  long v65; // d0 | stack - 0x100 | stack - 0x200
  long v66; // q0 | stack - 0x1f8 | stack - 0xf8
  long v67; // stack - 0x1f0 | stack - 0xf0 | x8
  unsigned long v68; // stack - 0xc8
  char v69; // stack - 0xb8 | w24
  undefined7 v70; // stack - 0xb7
  undefined5 v71; // stack - 0xb0 | x9
  unsigned int v72; // stack - 0xab
  undefined7 v73; // stack - 0xa7
  void *v74; // stack - 0x98 | x0
  long v75; // stack - 0x88 | x0 | x20
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v7);
  v3 = ((unsigned int *)&v7)[1];
  if ((char)v7 != '\xff') { // branch-flip
    v49 = SUB1612(*(unsigned __int128 *)v9,4);
    v9._1_3_ = (undefined3)((unsigned long)v7 >> 8);
    v9[0] = (char)v7;
    v49 = ((unsigned int *)&v7)[1];
    v50 = v25;
    v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v9);
  }
  else {
    v7 = 0xffffffffffffffff;
    if (v3) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v9 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v9,0);
      }
      v11 = v1 == '\x01';
      __RINvXs2F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15ScratchBufferIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v10,a1,&v11);
      v6 = v69;
      v21 = v10;
      if (v69 == '\xff') {
        v19 = "deltadb::history_checkpoint::HistoryCheckpointScratchBufferRefdeltadb::fragment_index::LiteralOrigindeltadb::history_checkpoint::HistoryCheckpointWorktreeFileContentdeltadb::file_tree::EntryPathdeltadb::history_checkpoint::HistoryCheckpointWorktreeFiledelta_collections::log_vec::LogVec<deltadb::history::HistoryVersion>deltadb::storage::run_headers::StoredBatchHeaderdeltadb::worktree_text::WorktreeTextFileSnapshotdeltadb::file_tree::FileContentsdeltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
        v68 = 0x3e;
        *(char ***)v9 = &v19;
        v50 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v18,0x10942ed73,v9);
        v75 = v10;
        *(unsigned long *)v9 = (char **)0xffffffffffffffff;
        v21 = -0x90;
        v22 = (unsigned long *)v9;
label_10615979c:
        v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&(&Stackfffffffffffffff0)[v21],v22);
        *a0 = -1;
        a0[1] = v21;
        return;
      }
      memcpy(&v2[7],&v71,5);
      memcpy(&v2,&v70,7);
      *(unsigned int *)&v2[0xc] = v72;
      v44 = SUB167(*(unsigned __int128 *)v2,8);
      v43 = CONCAT17((char)v71,v70);
      v46 = v73;
      v45 = ((char *)&v72)[3];
      if (v3 != 1) { // branch-flip
        if (v1) {
          *(unsigned __int128 *)v9 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v12,v9,1);
        }
        v13 = v1 != '\0';
        __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v10,a1,&v13);
        if ((char)v10 == '\x01') {
          v19 = (char *)0x1091c5ed3;
          v68 = 0x15;
          *(char ***)v9 = &v19;
          v50 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v18,0x10942dccd,v9);
          *(unsigned long *)v9 = (char **)0xffffffffffffffff;
          v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v18,v9);
          v10 = "deltadb::history_checkpoint::HistoryCheckpointScratchBufferRefdeltadb::fragment_index::LiteralOrigindeltadb::history_checkpoint::HistoryCheckpointWorktreeFileContentdeltadb::file_tree::EntryPathdeltadb::history_checkpoint::HistoryCheckpointWorktreeFiledelta_collections::log_vec::LogVec<deltadb::history::HistoryVersion>deltadb::storage::run_headers::StoredBatchHeaderdeltadb::worktree_text::WorktreeTextFileSnapshotdeltadb::file_tree::FileContentsdeltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
          v70 = 0;
          v69 = 0x3e;
          v50 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          *(unsigned long **)v9 = (char **)&v10;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v18,0x10942ecc7,v9);
          v75 = v20;
          *(unsigned long *)v9 = (char **)0xffffffffffffffff;
          v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v18,v9);
          *a0 = -1;
          a0[1] = v21;
          return;
        }
        v48 = (undefined3)((unsigned long)v10 >> 0x28);
        v47 = *(unsigned int *)((char *)&v10 + 1);
        if (3 <= v3) {
          if (v1) {
            *(unsigned __int128 *)v9 = *(char (*)[16])&a2[1];
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v14,v9,2);
          }
          v15 = v1 != '\0';
          __RINvXsS_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_21FragmentIndexSnapshotNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(v9,a1,&v15);
          memcpy(&v2,&v9,0x10);
          v4 = (long)*(long *)v9;
          v5 = v50;
          if (*(long *)v9 == (char **)0xffffffffffffffff) {
            v19 = "deltadb::history_checkpoint::HistoryCheckpointScratchBufferRefdeltadb::fragment_index::LiteralOrigindeltadb::history_checkpoint::HistoryCheckpointWorktreeFileContentdeltadb::file_tree::EntryPathdeltadb::history_checkpoint::HistoryCheckpointWorktreeFiledelta_collections::log_vec::LogVec<deltadb::history::HistoryVersion>deltadb::storage::run_headers::StoredBatchHeaderdeltadb::worktree_text::WorktreeTextFileSnapshotdeltadb::file_tree::FileContentsdeltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
            v68 = 0x3e;
            v18 = &v19;
            v74 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10942ecfa,&v18);
            v73 = SUB167(*(unsigned __int128 *)v2,9);
            ((char *)&v72)[3] = SUB161(*(unsigned __int128 *)v2,8);
            v18 = (char **)0xffffffffffffffff;
            v21 = -0xb0;
            v22 = &v18;
            goto label_10615979c;
          }
          v36 = v61;
          v37 = v62;
          v38 = v63;
          v39 = v64;
          v40 = v65;
          v41 = v66;
          v42 = v67;
          v28 = v53;
          v29 = v54;
          v30 = v55;
          v31 = v56;
          v32 = v57;
          v33 = v58;
          v34 = v59;
          v35 = v60;
          memcpy(&v26,&v51,0x10);
          memcpy(&v27,&v52,0x10);
          v7 = (long)*(long *)v9;
          v25 = v50;
          if (v3 != 3) { // branch-flip
            if (!a1[1]) {
              v74 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_106159564:
              *a0 = -1;
              a0[1] = (long)v74;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(&v7);
              return;
            }
            if (*(char *)*a1 != '\xc0') { // branch-flip
              if (v1) {
                *(unsigned __int128 *)v9 = *(char (*)[16])&a2[1];
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v16,v9,3);
              }
              v17 = v1 != '\0';
              __RINvXs5_CscrEF41KkH36_9versionedbNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(v9,a1,&v17);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultbNtB5_5ErrorEINtB5_7ContextbB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB2H_23CheckpointHashingReaderEEs5_0EB2J_(&v18,v9);
              if ((char)v18 == '\x01') goto label_106159564;
              v23 = ((unsigned char *)&v18)[1];
            }
            else {
              v23 = 0;
              *a1 = (unsigned long)&((char *)*a1)[1];
              a1[1] = a1[1] + -1;
            }
            if (5 <= v3) {
              v24 = v3 - 4;
              do {
                v74 = (void *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                if (v74) goto label_106159564;
                v24 -= 1;
              } while (v24);
            }
          }
          else {
            v23 = 0;
          }
          a0[0xe] = v36;
          a0[0xf] = v37;
          a0[0x10] = v38;
          a0[0x11] = v39;
          a0[0x12] = v40;
          a0[0x13] = v41;
          a0[6] = v28;
          a0[7] = v29;
          a0[8] = v30;
          a0[9] = v31;
          a0[10] = v32;
          a0[0xb] = v33;
          a0[0xc] = v34;
          a0[0xd] = v35;
          a0[2] = *(unsigned long *)v26;
          a0[3] = *(unsigned long *)&v26[8];
          a0[4] = *(unsigned long *)v27;
          a0[5] = *(unsigned long *)&v27[8];
          *(unsigned long *)((long)a0 + 0xb1) = v43;
          *(unsigned long *)((long)a0 + 0xb9) = CONCAT17(v45,v44);
          a0[0x18] = CONCAT71(v46,v45);
          *(unsigned int *)&a0[0x19] = v47;
          *(unsigned int *)((long)a0 + 0xcb) = CONCAT31(v48,((char *)&v47)[3]);
          *a0 = v4;
          a0[1] = (long)v5;
          a0[0x14] = v42;
          a0[0x15] = v21;
          *(char *)&a0[0x16] = v6;
          *(unsigned long *)((long)a0 + 0xcf) = CONCAT71(v70,v69);
          ((char *)a0)[0xdb] = (char)((undefined5)v71 >> 0x20);
          *(int *)((long)a0 + 0xd7) = (int)v71;
          ((unsigned char *)a0)[0xdc] = v23 & 1;
          return;
        }
        v21 = __RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs8_0Bb_();
      }
      else {
        v21 = __RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs7_0Bb_();
      }
    }
    else {
      v21 = __RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs6_0Bb_();
    }
  }
  *a0 = -1;
  a0[1] = v21;
  return;
}
