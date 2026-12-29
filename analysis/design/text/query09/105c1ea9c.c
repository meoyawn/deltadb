// Generated c pseudocode; not original source.
// Address: 0x105c1ea9c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1u_NtCs3D23YHuNlAj_7deltadb14fragment_indexNtB7_6LengthNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *a2)
{
  char v1 [16]; // stack - 0x80
  unsigned long v2; // stack - 0x60 | x8 | x9
  char v3 [16]; // q0 | stack - 0x78 | stack - 0x7c | stack - 0x80 | stack - 0x88 | stack - 0x8c | stack - 0x90 | w8 | w9 | x8 | x9
  unsigned long v4; // stack - 0x7c | stack - 0x7f | stack - 0x80 | stack - 0x90 | w8 | w9
  char v5; // stack - 0x4c | stack - 0xa9 | w9
  char v6 [24]; // stack - 0xa8
  unsigned long v7; // x0 | x20
  unsigned long v8; // stack - 0x78 | stack - 0x88 | x8 | x9
  unsigned long v9; // stack - 0x68 | x0 | x20
  void *v10; // stack - 0x58
  char v11; // stack - 0x4c | w9
  unsigned char v12; // stack - 0x4b | w8
  
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(&v2);
  if (v12 == 2) {
    *a0 = 2;
    a0[1] = (unsigned long)v2;
    return;
  }
  v5 = v11;
  if (v11) { // branch-flip
    if ((v11 == '\x01') && (v12 & 1)) {
      *a0 = 1;
      return;
    }
  }
  else if (!(v12 & 1)) {
    if (*a2 == '\x01') {
      *(unsigned __int128 *)v3 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v2 + 1,v3,0);
    }
    __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECs3D23YHuNlAj_7deltadb(&v4,a1);
    memcpy(&v1,&v3,0x10);
    if ((char)v4 == '\xff') {
      *a0 = 0;
      a0[1] = v8;
      return;
    }
    *(unsigned int *)v3 = *(int *)((char *)&v4 + 1) << 8;
    *(unsigned int *)&v3[4] = ((unsigned int *)&v4)[1];
    *(unsigned long *)&v3[8] = SUB168(v1,8);
    v3[0] = (char)v4;
    *(unsigned long *)&v3[8] = v8;
    v7 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v3);
    v4 = "deltadb::fragment_index::Lengthdeltadb::repository::dag::MaterializedMetadatadeltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
    v8 = 0x1f;
    v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v2 = (char *)&v4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x10942fb1b,&v2);
    v9 = v7;
    v2 = (char *)0xffffffffffffffff;
    v7 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v3,&v2);
    *a0 = 2;
    a0[1] = v7;
    return;
  }
  v2 = &v5;
  v10 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x10942da4b,&v2);
  v7 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v6);
  *a0 = 2;
  a0[1] = v7;
  return;
}
