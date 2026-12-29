// Generated c pseudocode; not original source.
// Address: 0x1062f7fec; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction29queued_node_reclamation_count(long *a0)
{
  char v1 [16]; // stack - 0x98 | x1 | x10
  int v2; // stack - 0xa0 | w8
  int v3; // stack - 0x58 | stack - 0xa0 | w8
  char v4 [16]; // x1:x0
  unsigned int v5; // stack - 0x9c | w9
  unsigned long v6; // stack - 0x98 | x1 | x10
  unsigned long v7; // d0 | stack - 0x90
  unsigned long v8; // q0 | stack - 0x88
  char v9 [16]; // q1 | stack - 0x80
  char v10 [16]; // q0 | stack - 0x70
  unsigned long v11; // stack - 0x60 | x11
  unsigned int v12; // stack - 0x54 | stack - 0x9c | w9
  unsigned long v13; // stack - 0x50 | stack - 0x98 | x1 | x10
  unsigned long v14; // d0 | stack - 0x48 | stack - 0x90
  unsigned long v15; // q0 | stack - 0x40 | stack - 0x88
  char v16 [16]; // q1 | stack - 0x38 | stack - 0x80
  char v17 [16]; // q0 | stack - 0x28 | stack - 0x70
  unsigned long v18; // stack - 0x18 | stack - 0x60 | x11
  
  (**(void **)(*(long *)(*a0 + 0x38) + 0x158))(&v2,*(unsigned long *)(*a0 + 0x30));
  if (v2 == -1) {
    *(unsigned long *)&v1[8] = 0;
    *(unsigned long *)v1 = v6;
    return *(unsigned __int128 *)v1 << 0x40;
  }
  v14 = v7;
  v15 = v8;
  memcpy(&v16,&v9,0x10);
  memcpy(&v17,&v10,0x10);
  v18 = v11;
  v3 = v2;
  v12 = v5;
  v13 = v6;
  *(unsigned long *)&v4[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v3);
  *(unsigned long *)v4 = 1;
  return *(unsigned __int128 *)v4;
}
