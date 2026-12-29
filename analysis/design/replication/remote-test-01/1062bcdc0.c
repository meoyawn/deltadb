// Generated c pseudocode; not original source.
// Address: 0x1062bcdc0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvXsf_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_21TestDeltaRemoteClientNtB5_11DeltaRemote14update_history(void *a0,unsigned long *a1,unsigned long *a2,unsigned long *a3,char (*a4)[16])
{
  char v1 [16]; // q0 | stack - 0x50 | x1:x0
  unsigned long v2; // d0 | q0 | stack - 0x70 | x8
  unsigned long v3; // q0 | stack - 0x58 | x8
  unsigned long v4; // stack - 0x40 | x8
  unsigned long v5; // x21
  unsigned long v6; // d0 | d1 | stack - 0x80
  unsigned long v7; // d0 | q0 | stack - 0x68
  unsigned long v8; // q0 | q1 | stack - 0x78
  unsigned long v9; // d0 | q0 | stack - 0x60
  unsigned long v10; // d1 | stack - 0x50
  unsigned long v11; // q1 | stack - 0x48
  
  v5 = ((unsigned long *)a0)[2];
  v6 = *a2;
  v8 = a2[1];
  v2 = a2[2];
  v7 = *a3;
  v9 = a3[1];
  v3 = a3[2];
  *(unsigned __int128 *)v1 = *a4;
  v4 = *(unsigned long *)a4[1];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  *(unsigned long **)v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x108,8);
  if (*(unsigned long **)v1) {
    v10 = SUB168(*(unsigned __int128 *)v1,0);
    v11 = SUB168(*(unsigned __int128 *)v1,8);
    (*(unsigned long **)v1)[4] = v9;
    (*(unsigned long **)v1)[5] = v3;
    (*(unsigned long **)v1)[6] = v10;
    (*(unsigned long **)v1)[7] = v11;
    **(unsigned long **)v1 = v6;
    (*(unsigned long **)v1)[1] = v8;
    (*(unsigned long **)v1)[2] = v2;
    (*(unsigned long **)v1)[3] = v7;
    (*(unsigned long **)v1)[8] = v4;
    (*(unsigned long **)v1)[9] = (unsigned long)a0;
    v2 = a1[1];
    (*(unsigned long **)v1)[10] = *a1;
    (*(unsigned long **)v1)[0xb] = v2;
    (*(unsigned long **)v1)[0xc] = v5;
    *(char *)&(*(unsigned long **)v1)[0xd] = 0;
    *(unsigned long *)&v1[8] = 0x10994c598;
    return *(unsigned __int128 *)v1;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x108); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
