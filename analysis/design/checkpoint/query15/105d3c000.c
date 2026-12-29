// Generated c pseudocode; not original source.
// Address: 0x105d3c000; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1g_NtCs3D23YHuNlAj_7deltadb7historyNtB7_5MapIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *a2)
{
  char v1; // w8
  unsigned long v2; // stack - 0x60 | x8 | x9
  undefined16 v3 [2]; // q0 | stack - 0x80
  unsigned int v4; // stack - 0xc8 | w8
  char *v5; // stack - 0x90
  char v6; // stack - 0x4c | stack - 0xc9 | w9
  char v7 [24]; // stack - 0xa8
  unsigned long v8; // x0
  unsigned int v9; // stack - 0xc4 | w8
  char v10; // stack - 0xc0 | w8
  undefined7 v11; // stack - 0xbf
  char v12; // stack - 0xb8 | w9
  undefined7 v13; // stack - 0xb7
  char v14; // stack - 0xb0
  undefined7 v15; // stack - 0xaf
  unsigned long v16; // stack - 0x88
  void *v17; // stack - 0x58
  char v18; // stack - 0x4c | w9
  unsigned char v19; // stack - 0x4b | w8
  
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(&v2);
  if (v19 == 2) {
    *a0 = (unsigned long)v2;
    goto label_105d3c03c;
  }
  v6 = v18;
  if (v18) { // branch-flip
    if ((v18 != '\x01') || (v19 & 1)) {
label_105d3c214:
      v2 = (char *)&v6;
      v17 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10935f570,&v2);
      *a0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v7);
      v10 = '\xff';
label_105d3c110:
      *(char *)&a0[1] = v10;
      return;
    }
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v3[0] = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v2 + 1,v3,1);
    }
    v2 = (unsigned long)CONCAT71(SUB87(v2,1),v1 == '\x01');
    __RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v4,a1,&v2);
    if ((char)v4 != '\x01') {
      *(unsigned int *)((long)a0 + 9) = CONCAT13((char)v9,SUB43(v4,1));
      ((unsigned int *)a0)[3] = v9;
      *(char *)&a0[1] = 2;
      a0[2] = CONCAT71(v11,v10);
      *(char *)&a0[3] = v12;
      return;
    }
    v8 = 0x10942f575;
  }
  else {
    if (v19 & 1) goto label_105d3c214;
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v3[0] = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v2 + 1,v3,0);
    }
    v2 = (unsigned long)CONCAT71(SUB87(v2,1),v1 == '\x01');
    __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v4,a1,&v2);
    if (v10 != '\x02') {
      *(unsigned long *)((long)a0 + 9) = CONCAT17(v12,v11);
      *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v14,v13);
      a0[3] = CONCAT71(v15,v14);
      *a0 = CONCAT44(v9,v4);
      goto label_105d3c110;
    }
    v8 = 0x10942f5ba;
  }
  v2 = &v5;
  v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  v16 = 0x17;
  v5 = "deltadb::history::MapIddeltadb::repository::dag::RepositoryMetadatadeltadb::client::ClientStatedeltadb::delta::DeltaIddeltadb::history_checkpoint::HistoryCheckpointRegisterObjectRefdeltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>deltadb::file_tree_state::FileTreeEntryKinddeltadb::history::dag::HistoryDagdeltadb::client::PersistedGitCommonDirdeltadb::repository::dag::UpdateMetadataDeltadeltadb::history_checkpoint::HistoryCheckpointMapObjectRefdeltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>deltadb::git::GitVersiondeltadb::file_tree::CreateDirDeltadeltadb::delta::LocalDeltaIddeltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,v8,&v2);
  v2 = (char **)0xffffffffffffffff;
  *a0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v3,&v2);
label_105d3c03c:
  *(char *)&a0[1] = 0xff;
  return;
}
