// Generated c pseudocode; not original source.
// Address: 0x105d42928; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs4V_NtCs3D23YHuNlAj_7deltadb7historyNtB7_26SetWorktreeGitVersionDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x3
{
  char v1; // w27
  unsigned int v2; // stack - 0x8c | stack - 0xe4 | w23 | w9
  char v3; // stack - 0x90 | stack - 0xe8 | w8
  char v4 [16]; // stack - 0x120
  char v5 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xe5 | stack - 0xe7 | stack - 0xe8 | w8 | w9 | x22 | x26 | x8
  char *v6; // stack - 0xb0 | x22
  char v7; // stack - 0x121 | tmpzr | w8 | zr
  char v8 [16]; // stack - 0xf8
  char v9; // stack - 0xf9 | w21
  char *v10; // stack - 0xc0
  long v11; // x0
  unsigned long v12; // x0 | x20
  int v13; // w23
  unsigned long v14; // d0 | stack - 0x110
  undefined7 v15; // stack - 0x108
  char v16; // stack - 0x101 | stack - 0x98
  undefined7 v17; // stack - 0x100 | stack - 0x97
  unsigned short v18; // stack - 0x8f | stack - 0xe7 | w9
  char v19; // stack - 0x8d | stack - 0xe5 | w9
  unsigned int v20; // stack - 0x8c | stack - 0xe4 | w23 | w9
  unsigned long v21; // stack - 0x88 | stack - 0x98 | stack - 0xe0 | x10 | x25
  long v22; // stack - 0xd8 | x21
  char *v23; // d0 | stack - 0x140 | stack - 0xb0 | stack - 0xd0 | x22
  long v24; // q0 | stack - 0x138 | stack - 0xc8
  unsigned long v25; // stack - 0xb8
  char v26; // stack - 0xa8 | w24
  undefined7 v27; // stack - 0xa7
  unsigned long v28; // stack - 0xa0
  char v29; // stack - 0x98
  undefined7 v30; // stack - 0x97
  char v31 [12]; // stack - 0x8c | stack - 0xe4 | w23 | w9
  unsigned long v32; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v3,a1);
  if (v3 != '\xff') { // branch-flip
    v5[3] = v19;
    *(unsigned short *)&v5[1] = v18;
    v31 = SUB1612(*(unsigned __int128 *)v5,4);
    v5[0] = v3;
    v31 = v20;
    v32 = (void *)v21;
    v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v5);
  }
  else {
    v2 = v20;
    if (v20) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v4,v5,0);
      }
      v7 = v1 == '\x01';
      __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v6,a1,&v7);
      if (v26 != '\x02') { // branch-flip
        v15 = (undefined7)((unsigned long)v28 >> 8);
        v14 = CONCAT17((char)v28,v27);
        v17 = v30;
        v16 = v29;
        if (v2 == 1) {
          v11 = __RNCINvXs3L_NtCs3D23YHuNlAj_7deltadb7historyNtB9_25SetSerializedVersionDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
          goto label_105d42c0c;
        }
        if (v1) {
          *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v5,1);
        }
        v9 = v1 != '\0';
        __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb3git9CommitOidj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v3,a1,&v9);
        if (CONCAT44(v20,CONCAT13(v19,CONCAT21(v18,v3))) != 1) {
          if (3 <= v2) {
            v13 = v2 - 2;
            do {
              v11 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
              if (v11) {
                *a0 = v11;
                *(char *)&a0[1] = 2;
                if (v21 <= 1)
                  return;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v21 * 0x14,1);
                return;
              }
              v13 -= 1;
            } while (v13);
          }
          a0[4] = v21;
          a0[5] = v22;
          a0[6] = (long)v23;
          a0[7] = v24;
          *(unsigned long *)((long)a0 + 9) = v14;
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v16,v15);
          *a0 = (long)v6;
          *(char *)&a0[1] = v26;
          a0[3] = CONCAT71(v17,v16);
          return;
        }
        v10 = "deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
        v25 = 0x18;
        *(char ***)v5 = &v10;
        v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942dccd,v5);
        v30 = (undefined7)(v21 >> 8);
        v29 = (char)v21;
        *(unsigned long *)v5 = (char **)0xffffffffffffffff;
        v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v5);
        v6 = (char *)0x1091c5e16;
        v27 = 0;
        v26 = 0x2c;
        v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(char ***)v5 = &v6;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10942ef6f,v5);
        v23 = (char *)v12;
      }
      else {
        v10 = "deltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
        v25 = 0x1c;
        *(char ***)v5 = &v10;
        v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10942dccd,v5);
        v23 = v6;
        *(unsigned long *)v5 = (char **)0xffffffffffffffff;
        v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v3,v5);
        v6 = (char *)0x1091c5e16;
        v27 = 0;
        v26 = 0x2c;
        v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(char ***)v5 = &v6;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x109430877,v5);
        v23 = (char *)v12;
      }
      *(unsigned long *)v5 = (char **)0xffffffffffffffff;
      v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v3,v5);
    }
    else {
      v11 = __RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    }
  }
label_105d42c0c:
  *a0 = v11;
  *(char *)&a0[1] = 2;
  return;
}
