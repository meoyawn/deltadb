// Generated c pseudocode; not original source.
// Address: 0x1061597d8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1e_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_25HistoryCheckpointMapEntryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // w27
  long v2; // stack - 0x188 | x0 | x25 | x8
  long v3; // stack - 0x1a8 | x0 | x23 | x8 | x9
  long v4; // stack - 0x180 | stack - 0xf0 | x8
  long v5; // stack - 0xf0 | x21
  char v6; // stack - 0xe8 | w26
  long v7; // stack - 0x190 | stack - 0xe0 | x21 | x9
  long v8; // stack - 0x1a0 | stack - 0xe0 | x2 | x22 | x8 | x9
  unsigned int v9; // stack - 0x9c | stack - 0xbc | w22 | w9
  char v10; // stack - 0xa0 | stack - 0xc0 | stack - 0xd0 | w8
  char v11 [16]; // stack - 0x170
  char v12 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x8
  long v13; // stack - 0x180 | stack - 0x198 | stack - 0xf0 | x21 | x24 | x8
  char v14; // stack - 0x171 | tmpzr | w8 | zr
  char v15 [17]; // stack - 0x142
  char *v16; // stack - 0xcc | stack - 0xd0 | w8 | w9
  char v17 [16]; // stack - 0x131
  char v18 [16]; // stack - 0x120
  char v19; // stack - 0x121 | w8
  long v20; // x0
  long v21; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x20
  long v22; // stack - 0x198 | stack - 0xf0 | x0 | x21 | x8
  long v23; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x25
  void *v24; // pc | x8
  int v25; // w22
  unsigned long v26; // d0 | stack - 0x160
  undefined7 v27; // stack - 0x158
  char v28; // stack - 0x151 | stack - 0xd8
  undefined7 v29; // stack - 0x150 | stack - 0xd7
  char v30; // stack - 0x143 | w20
  unsigned long v31; // d0 | stack - 0x110
  undefined7 v32; // stack - 0x108
  char v33; // stack - 0x101 | stack - 0xd8
  undefined7 v34; // stack - 0x100 | stack - 0xd7
  char v35; // stack - 0xe8 | w26 | w27
  undefined7 v36; // stack - 0xe7
  long v37; // stack - 0x190 | stack - 0x1a0 | stack - 0xe0 | x2 | x21 | x22 | x8 | x9
  char v38; // stack - 0xd8
  undefined7 v39; // stack - 0xd7
  long v40; // stack - 0xc8 | x10
  unsigned short v41; // stack - 0x9f | stack - 0xbf | stack - 0xcf | w9
  char v42; // stack - 0x9d | stack - 0xbd | stack - 0xcd | w9
  unsigned int v43; // stack - 0x9c | stack - 0xbc | stack - 0xcc | w22 | w9
  long v44; // stack - 0x98 | stack - 0xb8 | stack - 0xc8 | x10 | x20 | x25
  unsigned long v45; // stack - 0xb0 | x9
  long v46; // stack - 0x198 | stack - 0x98 | stack - 0xa8 | stack - 0xb8 | stack - 0xf0 | x0 | x20 | x21 | x24 | x25 | x8
  char v47 [12]; // stack - 0x9c | stack - 0xbc | w22 | w9
  long v48; // stack - 0x98
  unsigned long v49; // stack - 0x90 | stack - 0xb0 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v10);
  if (v10 != '\xff') {
    v12[3] = v42;
    *(unsigned short *)&v12[1] = v41;
    v47 = SUB1612(*(unsigned __int128 *)v12,4);
    v12[0] = v10;
    v47 = v43;
    v48 = (void *)v44;
    v22 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v12);
    goto label_106159b84;
  }
  v9 = v43;
  if (!v43) {
    v22 = __RNCINvXs1e_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointMapEntryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs6_0Bb_();
    goto label_106159b84;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v12,0);
  }
  v14 = v1 == '\x01';
  __RINvXs1g_NtCs3D23YHuNlAj_7deltadb7historyNtB7_5MapIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v13,a1,&v14);
  v6 = v35;
  v22 = v13;
  if (v35 != '\xff') { // branch-flip
    v27 = (undefined7)((unsigned long)v37 >> 8);
    v26 = CONCAT17((char)v37,v36);
    v29 = v39;
    v28 = v38;
    if (v9 == 1) {
      v22 = __RNCINvXs9_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB8_16CowBTreeMapEntryuNtNtBa_5btree11BTreeNodeIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Cs3D23YHuNlAj_7deltadb();
      goto label_106159b84;
    }
    if (v1) {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v15,v12,1);
    }
    v30 = v1 != '\0';
    __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v16,a1);
    if ((char)v16 != '\xff') { // branch-flip
      v41 = *(unsigned short *)((char *)&v16 + 1);
      v42 = ((char *)&v16)[3];
      v10 = (char)v16;
      v43 = ((unsigned int *)&v16)[1];
      v44 = v40;
      v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v10);
    }
    else {
      __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v10,a1,((unsigned int *)&v16)[1]);
      *(long *)v12 = (long)CONCAT44(v43,CONCAT13(v42,CONCAT21(v41,v10)));
      v21 = v44;
      if (*(long *)v12 != (unsigned long *)0xffffffffffffffff) {
        v48 = (void *)v44;
        v49 = v45;
        __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v13,v12);
        v4 = v13;
        v21 = CONCAT71(v36,v35);
        if (v13) {
          v7 = v37;
          v2 = CONCAT71(v39,v38);
          if (v9 < 3) {
            *a0 = __RNCINvXs9_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB8_16CowBTreeMapEntryuNtNtBa_5btree11BTreeNodeIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs3D23YHuNlAj_7deltadb();
            *(char *)&a0[1] = 2;
            v24 = *(void **)(v13 + 0x20);
            (*v24)(v2,v21,v7); // return-dupe
            return;
          }
          if (v1) {
            *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v17,v12,2);
          }
          __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v16,a1);
          if ((char)v16 != '\xff') { // branch-flip
            v41 = *(unsigned short *)((char *)&v16 + 1);
            v42 = ((char *)&v16)[3];
            v10 = (char)v16;
            v43 = ((unsigned int *)&v16)[1];
            v44 = v40;
            v23 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v10);
label_106159bec:
            v16 = "deltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
            v40 = 0x36;
            *(unsigned long **)v12 = &v16;
            v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10942f413,v12);
            *(unsigned long *)v12 = (unsigned long *)0xffffffffffffffff;
            v46 = v23;
            *a0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v10,v12);
            *(char *)&a0[1] = 2;
          }
          else {
            __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v10,a1,((unsigned int *)&v16)[1]);
            *(long *)v12 = (long)CONCAT44(v43,CONCAT13(v42,CONCAT21(v41,v10)));
            v23 = v44;
            if (*(long *)v12 == (unsigned long *)0xffffffffffffffff) goto label_106159bec;
            v48 = (void *)v44;
            v49 = v45;
            __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v13,v12);
            v5 = v13;
            v23 = CONCAT71(v36,v35);
            if (!v13) goto label_106159bec;
            v8 = v37;
            v3 = CONCAT71(v39,v38);
            if (v9 == 3) {
              *a0 = __RNCINvXs18_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointRegisterNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs6_0Bb_();
              *(char *)&a0[1] = 2;
              (**(void **)(v13 + 0x20))(v3,v23,v37);
              v24 = *(void **)(v4 + 0x20);
              (*v24)(v2,v21,v7);
              return;
            }
            if (v1) {
              *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v18,v12,3);
            }
            v19 = v1 != '\0';
            __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v13,a1,&v19);
            if (v35 != '\x02') {
              v32 = (undefined7)((unsigned long)v37 >> 8);
              v31 = CONCAT17((char)v37,v36);
              v34 = v39;
              v33 = v38;
              if (5 <= v9) {
                v25 = v9 - 4;
                do {
                  v20 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                  if (v20) goto label_106159ccc;
                  v25 -= 1;
                } while (v25);
              }
              *(unsigned long *)((long)a0 + 9) = v31;
              *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v33,v32);
              *(unsigned long *)((long)a0 + 0x29) = v26;
              *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v28,v27);
              *a0 = v13;
              *(char *)&a0[1] = v35;
              a0[3] = CONCAT71(v34,v33);
              a0[4] = v22;
              *(char *)&a0[5] = v6;
              a0[7] = CONCAT71(v29,v28);
              a0[8] = v4;
              a0[9] = v21;
              a0[10] = v7;
              a0[0xb] = v2;
              a0[0xc] = v5;
              a0[0xd] = v23;
              a0[0xe] = v8;
              a0[0xf] = v3;
              return;
            }
            v16 = "deltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
            v40 = 0x36;
            *(unsigned long **)v12 = &v16;
            v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10942f448,v12);
            v46 = v13;
            *(unsigned long *)v12 = (unsigned long *)0xffffffffffffffff;
            v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v10,v12);
label_106159ccc:
            *a0 = v20;
            *(char *)&a0[1] = 2;
            (**(void **)(v5 + 0x20))(v3,v23,v8);
          }
          v24 = *(void **)(v4 + 0x20);
          (*v24)(v2,v21,v7);
          return;
        }
      }
    }
    v16 = "deltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
    v40 = 0x36;
    v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(unsigned long **)v12 = &v16;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10942f3e0,v12);
    v46 = v21;
  }
  else {
    v16 = "deltadb::history_checkpoint::HistoryCheckpointMapEntrydeltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>deltadb::file_tree_state::FileTree<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
    v40 = 0x36;
    v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(unsigned long **)v12 = &v16;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10942f481,v12);
    v46 = v13;
  }
  *(unsigned long *)v12 = (unsigned long *)0xffffffffffffffff;
  v22 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v10,v12);
label_106159b84:
  *a0 = v22;
  *(char *)&a0[1] = 2;
  return;
}
