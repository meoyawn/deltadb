// Generated c pseudocode; not original source.
// Address: 0x102fc102c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsC_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_7ActorIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(char *a0,unsigned long a1,char *a2) // return-dupe
{
  char v1; // w8
  char v2 [20]; // q0 | stack - 0x78 | stack - 0x80 | x8
  char v3 [16]; // q0 | stack - 0xa0
  char *v4; // stack - 0xc8 | w8
  unsigned long v5; // stack - 0xf8
  char *v6; // stack - 0xb0
  char v7; // stack - 0x6c | stack - 0xf9 | w9
  char v8 [24]; // stack - 0xe0
  unsigned long v9; // stack - 0xc0 | x0 | x20 | x8
  unsigned long v10; // stack - 0xf0
  unsigned long v11; // stack - 0xc0 | x20 | x8
  unsigned int v12; // stack - 0xb8 | w9
  char v13; // stack - 0xb4 | w10
  unsigned long v14; // stack - 0xa8
  unsigned long v15; // stack - 0x88 | stack - 0xc0 | x0 | x20 | x8
  char v16; // stack - 0x6c | w9
  unsigned char v17; // stack - 0x6b | w8
  
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs22YO9kUvf1T_14worktree_mount(v2);
  if (v17 == 2) {
    *(char ***)&a0[8] = *(unsigned long *)v2;
    goto label_102fc1070;
  }
  v7 = v16;
  if (v16) { // branch-flip
    if ((v16 == '\x01') && (!(v17 & 1))) {
      if (*a2 == '\x01') {
        *(unsigned __int128 *)v3 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v2[1],v3,1);
      }
      __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&v4,a1);
      if ((char)v4 != '\x01') {
        *(unsigned int *)&a0[2] = *(unsigned int *)((char *)&v4 + 1);
        *(unsigned int *)&a0[5] = ((unsigned int *)&v4)[1];
        a0[1] = 1;
        *(unsigned long *)&a0[9] = v11;
        a0[0x11] = (char)v12;
label_102fc1188:
        *a0 = 0;
        return;
      }
      v9 = v11;
      v5 = "deltadb::delta::ActorIdworktree_mount::WorktreeMountRecordworktree_mount::ManagedMountRootworktree_mount::StoredWorktreeMountRecordworktree_mount::MountNamespaceworktree_mount::MountRecordKey directory-mount";
      v10 = 0x17;
      *(unsigned long **)v2 = (unsigned long *)&v5;
      *(void **)&v2[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x1093a3546,v2);
      v15 = v9;
      goto label_102fc127c;
    }
label_102fc1290:
    *(unsigned long *)&v2[8] = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
    *(unsigned long *)v2 = (char **)&v7;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10935f570,v2);
    v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs22YO9kUvf1T_14worktree_mount(v8);
  }
  else {
    if (v17 & 1) goto label_102fc1290;
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v5 + 1,v2,0);
    }
    v5 = (char *)CONCAT71(SUB87(v5,1),v1 == '\x01');
    __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&v4,a1);
    if ((char)v4 != '\x01') {
      *(unsigned int *)&a0[2] = *(unsigned int *)((char *)&v4 + 1);
      *(unsigned int *)&a0[5] = ((unsigned int *)&v4)[1];
      a0[1] = 0;
      *(unsigned long *)&a0[9] = v11;
      a0[0x15] = v13;
      *(unsigned int *)&a0[0x11] = v12;
      goto label_102fc1188;
    }
    v6 = "deltadb::git::CommitOidworktree_mount::directory_mount::DirectoryMountRecordmissing required field: pathmissing required field: activemissing required field: createdmissing required field: ingestion_actordeltadb::delta::ActorIdworktree_mount::WorktreeMountRecordworktree_mount::ManagedMountRootworktree_mount::StoredWorktreeMountRecordworktree_mount::MountNamespaceworktree_mount::MountRecordKey directory-mount";
    v14 = 0x17;
    *(char ***)v2 = &v6;
    *(void **)&v2[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x1093a331f,v2);
    v15 = v11;
    *(unsigned long *)v2 = (char **)0xffffffffffffffff;
    v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs22YO9kUvf1T_14worktree_mount(v3,v2);
    v4 = "deltadb::delta::ActorIdworktree_mount::WorktreeMountRecordworktree_mount::ManagedMountRootworktree_mount::StoredWorktreeMountRecordworktree_mount::MountNamespaceworktree_mount::MountRecordKey directory-mount";
    v11 = 0x17;
    *(void **)&v2[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
    *(unsigned long **)v2 = (char **)&v4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x1093a358a,v2);
    v15 = v9;
label_102fc127c:
    *(unsigned long *)v2 = (char **)0xffffffffffffffff;
    v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs22YO9kUvf1T_14worktree_mount(v3,v2);
  }
  *(unsigned long *)&a0[8] = v9;
label_102fc1070:
  *a0 = 1;
  return;
}
