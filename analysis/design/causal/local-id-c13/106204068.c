// Generated c pseudocode; not original source.
// Address: 0x106204068; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1t_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_12LocalDeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe
{
  char v1; // w25
  unsigned int v2; // stack - 0x7c | stack - 0x9c | w23 | w9
  char v3 [16]; // stack - 0x80
  char v4; // stack - 0x80 | stack - 0xa0 | w8
  char v5 [16]; // stack - 0x111
  char v6 [4]; // q0 | stack - 0x7d | stack - 0x7f | stack - 0x80 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | w8 | w9 | x8
  char v7 [16]; // stack - 0x100
  char *v8; // stack - 0xd0 | x21
  char v9; // stack - 0x101 | w21
  char *v10; // stack - 0xb0
  long v11; // x0
  char *v12; // stack - 0xd0 | x0 | x20 | x21
  int v13; // w22
  unsigned long v14; // d0 | stack - 0xf0
  undefined7 v15; // stack - 0xe8
  char v16; // stack - 0xb8 | stack - 0xe1
  undefined7 v17; // stack - 0xb7 | stack - 0xe0
  char v18; // stack - 0xc8 | w25
  undefined7 v19; // stack - 0xc7
  unsigned long v20; // stack - 0xc0
  char v21; // stack - 0xb8
  undefined7 v22; // stack - 0xb7
  unsigned long v23; // stack - 0xa8
  unsigned short v24; // stack - 0x7f | stack - 0x9f | w9
  char v25; // stack - 0x7d | stack - 0x9d | w9
  unsigned int v26; // stack - 0x7c | stack - 0x9c | w23 | w9
  long v27; // stack - 0x78 | stack - 0x98 | x10 | x24 | x9
  char *v28; // stack - 0x88 | stack - 0xd0 | x0 | x20 | x21
  char v29 [12]; // stack - 0x7c | stack - 0x9c | w23 | w9
  long v30; // stack - 0x78
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v4);
  if (v4 != '\xff') { // branch-flip
    v6[3] = v25;
    *(unsigned short *)&v6[1] = v24;
    v6[0] = v4;
    v29 = v26;
    v30 = (void *)v27;
    v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v6);
  }
  else {
    v2 = v26;
    if (v26) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v5,v6,0);
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECs3D23YHuNlAj_7deltadb(&v4,a1);
      memcpy(&v3,&v6,0x10);
      if (v4 != '\xff') { // branch-flip
        v6[3] = v25;
        *(unsigned short *)&v6[1] = v24;
        v29 = v26;
        v30 = (void *)SUB168(v3,8);
        v6[0] = v4;
        v12 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v6);
        v8 = "deltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
        v19 = 0;
        v18 = '\x1c';
        v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(char ***)v6 = &v8;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942fae1,v6);
        v28 = v12;
      }
      else {
        if (v2 == 1) {
          v11 = __RNCINvXs1t_NtCs3D23YHuNlAj_7deltadb5deltaNtB9_12LocalDeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Bb_();
          goto label_10620428c;
        }
        if (v1) {
          *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v6,1);
        }
        v9 = v1 != '\0';
        __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v8,a1,&v9);
        v12 = v8;
        if (v18 != '\x02') {
          v15 = (undefined7)((unsigned long)v20 >> 8);
          v14 = CONCAT17((char)v20,v19);
          v17 = v22;
          v16 = v21;
          if (3 <= v2) {
            v13 = v2 - 2;
            do {
              v11 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
              if (v11) goto label_10620428c;
              v13 -= 1;
            } while (v13);
          }
          *(unsigned long *)((long)a0 + 9) = v14;
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v16,v15);
          *a0 = (long)v8;
          *(char *)&a0[1] = v18;
          a0[3] = CONCAT71(v17,v16);
          a0[4] = v27;
          return;
        }
        v10 = "deltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
        v23 = 0x1c;
        v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(char ***)v6 = &v10;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942faaf,v6);
        v28 = v12;
      }
      *(unsigned long *)v6 = (char **)0xffffffffffffffff;
      v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v4,v6);
    }
    else {
      v11 = __RNCINvXs1t_NtCs3D23YHuNlAj_7deltadb5deltaNtB9_12LocalDeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    }
  }
label_10620428c:
  *a0 = v11;
  *(char *)&a0[1] = 2;
  return;
}
