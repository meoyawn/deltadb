// Generated c pseudocode; not original source.
// Address: 0x106159d20; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1k_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_34HistoryCheckpointRegisterObjectRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe
{
  char v1; // w26
  char v2 [16]; // q0 | stack - 0x120 | stack - 0xeb | stack - 0xf0 | stack - 0xf7
  char v3; // stack - 0xf8 | w25
  char v4; // stack - 0x90 | stack - 0xb0 | w8
  char v5 [16]; // stack - 0x130
  char v6 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xad | stack - 0xaf | stack - 0xb0 | w8 | w9 | x8
  char *v7; // stack - 0x100 | stack - 0xc8 | w8 | x23
  char v8; // stack - 0x131 | tmpzr | w8 | zr
  char v9 [16]; // stack - 0xd8
  char v10; // stack - 0xd9 | w21
  char *v11; // stack - 0xc0
  long v12; // x0
  char *v13; // stack - 0x100 | x0 | x20 | x23
  int v14; // w24
  unsigned long v15; // d0 | stack - 0x120
  undefined7 v16; // stack - 0x118
  char v17; // stack - 0x111 | stack - 0xe8
  undefined7 v18; // stack - 0x110 | stack - 0xe7
  char v19; // stack - 0xf8 | w25
  undefined7 v20; // stack - 0xf7
  undefined5 v21; // stack - 0xf0 | x8
  unsigned int v22; // stack - 0xeb
  undefined7 v23; // stack - 0xe7
  unsigned int v24; // stack - 0xc8 | stack - 0xff | w8
  undefined3 v25; // stack - 0xc4
  unsigned long v26; // stack - 0xb8
  unsigned short v27; // stack - 0x8f | stack - 0xaf | w9
  char v28; // stack - 0x8d | stack - 0xad | w9
  unsigned int v29; // stack - 0x8c | stack - 0xac | w24 | w9
  unsigned long v30; // stack - 0x88 | stack - 0xa8 | x10
  char *v31; // stack - 0x100 | stack - 0x98 | x0 | x20 | x23
  char v32 [12]; // stack - 0x8c | stack - 0xac | w24 | w9
  unsigned long v33; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v4);
  if (v4 != '\xff') { // branch-flip
    v6[3] = v28;
    *(unsigned short *)&v6[1] = v27;
    v32 = SUB1612(*(unsigned __int128 *)v6,4);
    v6[0] = v4;
    v32 = v29;
    v33 = (void *)v30;
    v12 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v6);
  }
  else if (v29) { // branch-flip
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v5,v6,0);
    }
    v8 = v1 == '\x01';
    __RINvXs2u_NtCs3D23YHuNlAj_7deltadb7historyNtB7_10RegisterIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v7,a1,&v8);
    v3 = v19;
    v13 = v7;
    if (v19 != '\xff') { // branch-flip
      memcpy(&v2[7],&v21,5);
      memcpy(&v2,&v20,7);
      *(unsigned int *)&v2[0xc] = v22;
      v16 = SUB167(*(unsigned __int128 *)v2,8);
      v15 = CONCAT17((char)v21,v20);
      v18 = v23;
      v17 = ((char *)&v22)[3];
      if (v29 == 1) {
        v12 = __RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs7_0Bb_();
        goto label_106159fb0;
      }
      if (v1) {
        *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v6,1);
      }
      v10 = v1 != '\0';
      __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v7,a1,&v10);
      if ((char)v7 != '\x01') {
        v25 = (undefined3)((unsigned long)v7 >> 0x28);
        v24 = *(unsigned int *)((char *)&v7 + 1);
        if (3 <= v29) {
          v14 = v29 - 2;
          do {
            v12 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (v12) goto label_106159fb0;
            v14 -= 1;
          } while (v14);
        }
        *(unsigned int *)&a0[4] = v24;
        *(unsigned int *)((long)a0 + 0x23) = CONCAT31(v25,((char *)&v24)[3]);
        *(unsigned long *)((long)a0 + 9) = v15;
        *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v17,v16);
        a0[3] = CONCAT71(v18,v17);
        *a0 = (long)v13;
        *(char *)&a0[1] = v3;
        *(unsigned long *)((long)a0 + 0x27) = CONCAT71(v20,v19);
        *(int *)((long)a0 + 0x2f) = (int)v21;
        ((char *)a0)[0x33] = (char)((undefined5)v21 >> 0x20);
        return;
      }
      v11 = (char *)0x1091c5ed3;
      v26 = 0x15;
      *(char ***)v6 = &v11;
      v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942dccd,v6);
      *(unsigned long *)v6 = (char **)0xffffffffffffffff;
      v13 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v4,v6);
      v7 = "deltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
      v20 = 0;
      v19 = '?';
      v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(unsigned long **)v6 = (char **)&v7;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942ecc7,v6);
      v31 = v13;
    }
    else {
      v11 = "deltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
      v26 = 0x3f;
      *(char ***)v6 = &v11;
      v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942f6e5,v6);
      v31 = v13;
    }
    *(unsigned long *)v6 = (char **)0xffffffffffffffff;
    v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v4,v6);
  }
  else {
    v12 = __RNCINvXs1k_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_34HistoryCheckpointRegisterObjectRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs2_0Bb_();
  }
label_106159fb0:
  *a0 = v12;
  *(char *)&a0[1] = 0xff;
  return;
}
