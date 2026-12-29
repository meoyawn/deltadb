// Generated c pseudocode; not original source.
// Address: 0x106202940; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe
{
  char v1; // w25
  undefined4 v2; // stack - 0x8c | stack - 0xac | w23 | w9
  char v3 [16]; // stack - 0x90
  char *v4; // stack - 0xc0
  char v5 [16]; // q0 | stack - 0x130 | stack - 0x88 | stack - 0x8c | stack - 0x8f | stack - 0x90 | stack - 0xa8 | stack - 0xac | stack - 0xb0 | w23 | w8 | w9 | x10 | x24 | x9
  char v6 [16]; // stack - 0x140
  char v7 [4]; // q0 | stack - 0x130 | stack - 0x90 | stack - 0xb0 | w25 | w8 | x0 | x20 | x22 | x8
  char v8 [16]; // q0 | stack - 0x130
  char *v9; // stack - 0x10c | stack - 0x110 | stack - 0x120 | stack - 0xd8 | w8
  char *v10; // stack - 0x108
  char v11; // stack - 0x109 | stack - 0x7c | w21
  char v12 [24]; // stack - 0xf0
  long v13; // x0
  unsigned long v14; // stack - 0x98 | x0 | x20 | x26
  undefined8 v15; // stack - 0x11f | stack - 0x88 | stack - 0xa8 | stack - 0xd0 | x0 | x20 | x22 | x24 | x9
  int v16; // w23
  unsigned long v17; // x25
  char v18; // stack - 0x120 | stack - 0xd1 | w8
  undefined7 v19; // stack - 0x11f
  char v20; // stack - 0x118
  unsigned int v21; // stack - 0x110 | stack - 0xd7 | w8 | w9
  unsigned short v22; // stack - 0x10c | stack - 0xd3 | w8 | w9
  unsigned long v23; // stack - 0x100
  unsigned long v24; // stack - 0x11f | stack - 0xd0 | x20 | x22
  unsigned char v25; // stack - 0xc8
  unsigned int v26; // stack - 0xc7
  unsigned long v27; // stack - 0xb8
  unsigned long v28; // stack - 0x11f | stack - 0x98 | stack - 0xd0 | x0 | x20 | x22
  char v29 [12]; // stack - 0x8c | stack - 0xac | w23 | w9
  undefined8 v30; // stack - 0x88
  char v31; // stack - 0x7c | w21
  unsigned char v32; // stack - 0x7b | w8
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(v5);
  v2 = *(unsigned int *)&v5[4];
  if (v5[0] != '\xff') {
    v29 = SUB1612(*(unsigned __int128 *)v7,4);
    v7._1_3_ = SUB163(*(unsigned __int128 *)v5,1);
    v7[0] = v5[0];
    v29 = *(unsigned int *)&v5[4];
    v30 = (void *)*(unsigned long *)&v5[8];
    v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v7);
    goto label_106202d2c;
  }
  if (!*(unsigned int *)&v5[4]) {
    v13 = __RNCINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB9_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtNtBb_18history_checkpoint23CheckpointHashingReaderEEs2_0Bb_();
    goto label_106202d2c;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v7 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v6,v7,0);
  }
  __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECs3D23YHuNlAj_7deltadb(v5,a1);
  memcpy(&v3,&v7,0x10);
  v15 = *(unsigned long *)&v5[8];
  if (v5[0] != '\xff') { // branch-flip
    *(unsigned int *)v7 = (char[4])(*(unsigned int *)&v5[1] << 8);
    v29 = *(unsigned int *)&v5[4];
    v30 = (void *)SUB168(v3,8);
    v7[0] = v5[0];
    v30 = (void *)*(unsigned long *)&v5[8];
    v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v7);
    v15 = 0x10942f6ac;
  }
  else {
    if (v2 == 1) {
      v13 = __RNCINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB9_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtNtBb_18history_checkpoint23CheckpointHashingReaderEEs3_0Bb_();
      goto label_106202d2c;
    }
    if (v1) {
      *(unsigned __int128 *)v7 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v7,1);
    }
    __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(v7,a1);
    if (v32 != 2) { // branch-flip
      v11 = v31;
      if (v31) { // branch-flip
        if ((v31 != '\x01') || (v32 & 1)) {
label_106202d58:
          v30 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
          *(char **)v7 = (char **)&v11;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10935f570,v7);
          *(unsigned long *)v7 = (unsigned long)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v12);
          goto label_106202ce4;
        }
        if (v1) {
          memcpy(&v5,&v8,0x10);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v7[1],v5,1);
        }
        v7[0] = v1 != '\0';
        __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v9,a1,v7);
        if ((char)v9 != '\x01') {
          v17 = v25;
          v20 = (char)((unsigned long)v24 >> 0x38);
          v19 = (undefined7)v24;
          v14 = CONCAT71(v19,((char *)&v9)[7]);
          v21 = *(unsigned int *)((char *)&v9 + 1);
          v22 = *(unsigned short *)((char *)&v9 + 5);
          v18 = ((char *)&v9)[7];
label_106202b34:
          if (3 <= (unsigned int)v2) {
            v16 = v2 - 2;
            do {
              v13 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
              if (v13) goto label_106202d2c;
              v16 -= 1;
            } while (v16);
          }
          *(unsigned int *)((long)a0 + 9) = v21;
          *(unsigned short *)((long)a0 + 0xd) = v22;
          *a0 = v15;
          *(char *)&a0[1] = v31;
          *(unsigned long *)((long)a0 + 0xf) = v14;
          *(unsigned int *)((long)a0 + 0x17) = (unsigned int)(unsigned char)((unsigned long)v24 >> 0x38) | (unsigned int)(v17 << 8);
          *(short *)((long)a0 + 0x1b) = v17 >> 0x18;
          return;
        }
        v15 = v24;
        v10 = (char *)0x1091c914c;
        v23 = 0x17;
        *(unsigned long **)v7 = (unsigned long *)&v10;
        v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x109432722,v7);
        v28 = v15;
      }
      else {
        if (v32 & 1) goto label_106202d58;
        if (v1) {
          memcpy(&v7,&v8,0x10);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v10 + 1,v7,0);
        }
        v10 = (char *)CONCAT71(SUB87(v10,1),v1 != '\0');
        __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v9,a1,&v10);
        if ((char)v9 != '\x01') {
          v17 = CONCAT41(v26,v25);
          v20 = (char)((unsigned long)v24 >> 0x38);
          v19 = (undefined7)v24;
          v14 = CONCAT71(v19,((char *)&v9)[7]);
          v21 = *(unsigned int *)((char *)&v9 + 1);
          v22 = *(unsigned short *)((char *)&v9 + 5);
          v18 = ((char *)&v9)[7];
          goto label_106202b34;
        }
        v4 = "deltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
        v27 = 0x17;
        v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(char ***)v7 = &v4;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x10942dccd,v7);
        v28 = v24;
        *(unsigned long *)v7 = (char **)0xffffffffffffffff;
        v15 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v5,v7);
        v9 = (char *)0x1091c914c;
        v24 = 0x17;
        v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long **)v7 = (char **)&v9;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x109432766,v7);
        v28 = v15;
      }
      *(unsigned long *)v7 = (char **)0xffffffffffffffff;
      *(unsigned long *)v7 = (unsigned long)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v5,v7);
    }
    else {
    }
label_106202ce4:
    v15 = 0x10942f674;
    v14 = (unsigned long)*(unsigned long *)v7;
  }
  *(unsigned long **)v7 = (unsigned long *)&v9;
  v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  v24 = 0x17;
  v9 = "deltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,v15,v7);
  *(unsigned long *)v7 = (char **)0xffffffffffffffff;
  v28 = v14;
  v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v5,v7);
label_106202d2c:
  *a0 = v13;
  *(char *)&a0[1] = 2;
  return;
}
