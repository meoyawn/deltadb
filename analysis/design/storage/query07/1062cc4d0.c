// Generated c pseudocode; not original source.
// Address: 0x1062cc4d0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMse_NtCs3D23YHuNlAj_7deltadb7storageNtB6_25StorageTransactionContext30with_deferred_node_reclamationuNCINvMsf_B6_NtB6_18StorageTransaction30with_deferred_node_reclamationuNCNvMsD_NtB8_7historyNtB2V_13StoredHistory31cache_local_checkpoint_snapshot0E0EB8_(void *a0,unsigned long *a1)
{
  unsigned long v1; // stack - 0x70 | x10 | x27 | x9
  unsigned long *v2; // x8
  char v3; // w25
  char (*v4)[16]; // x26 | x8
  unsigned long v5; // d0 | stack - 0xb0
  unsigned long v6 [2]; // stack - 0x70 | x10 | x27 | x8 | x9
  char v7 [16]; // q0 | stack - 0x90
  void *v8; // stack - 0x90 | x0 | x24
  unsigned long v9; // x20
  unsigned long v10; // x22
  char (*v11)[16]; // x26
  unsigned long *v12; // x28
  unsigned long v13; // q0 | stack - 0xa8
  unsigned long v14; // d1 | stack - 0xa0
  unsigned long v15; // q1 | stack - 0x98
  char v16 [16]; // q1 | stack - 0x80
  
  v3 = ((char *)a0)[0x138];
  ((char *)a0)[0x138] = 1;
  v9 = *a1;
  v11 = (char (*)[16])&a1[0xd];
  v1 = a1[0xe];
  v4 = *(char (**)[16])*v11;
  if ((unsigned long)a1[0x11] <= 1) {
    v1 = a1[0x11];
    v4 = v11;
  }
  v10 = v1 << 5;
  if (2 <= v1) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,8);
    if (!v8)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v12 = (unsigned long *)&v7[8];
    memcpy(v8,v4,v10);
    *(unsigned long *)v7 = (unsigned long)v8;
    v6[0] = v1;
  }
  else {
    v12 = v6;
    memcpy(v7,v4,v10);
  }
  *v12 = v1;
  __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory15insert_snapshot(v9,v7,&a1[1]);
  v2 = (unsigned long *)a1[0xb];
  v5 = *v2;
  v13 = v2[1];
  v14 = v2[2];
  v15 = v2[3];
  *(unsigned __int128 *)v7 = *v11;
  *(unsigned __int128 *)v16 = *(char (*)[16])&a1[0xf];
  v6[0] = a1[0x11];
  __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory23update_local_checkpoint(v9,&v5,v7,*(unsigned long *)a1[0xc]);
  ((char *)a0)[0x138] = v3;
  return;
}
