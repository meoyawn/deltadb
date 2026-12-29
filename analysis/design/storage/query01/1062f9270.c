// Generated c pseudocode; not original source.
// Address: 0x1062f9270; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext9ensure_rc(unsigned int *a0,void *a1,long *a2)
{
  long *v1; // x10
  unsigned int v2; // w8
  int v3; // stack - 0xc0 | w10
  int v4; // stack - 0x78 | stack - 0xc0 | w10
  unsigned long v5; // x0 | x21
  long v6; // x22
  int v7; // stack - 0xbc | w9
  unsigned int v8; // stack - 0xb8 | w8
  unsigned long v9; // d0 | stack - 0xb4
  unsigned long v10; // q0 | stack - 0xac
  unsigned long v11; // d0 | stack - 0xa4
  unsigned long v12; // q0 | stack - 0x9c
  unsigned long v13; // d0 | stack - 0x94
  unsigned int v14; // stack - 0x8c
  unsigned int v15; // stack - 0x88
  char v16 [12]; // stack - 0x84
  int v17; // stack - 0x74 | stack - 0xbc | w9
  unsigned int v18; // stack - 0x70 | stack - 0xb8 | w8
  unsigned long v19; // d0 | stack - 0x6c | stack - 0xb4
  unsigned long v20; // q0 | stack - 0x64 | stack - 0xac
  unsigned long v21; // d0 | stack - 0x5c | stack - 0xa4
  unsigned long v22; // q0 | stack - 0x54 | stack - 0x9c
  unsigned long v23; // d0 | stack - 0x4c | stack - 0x94
  unsigned int v24; // stack - 0x44 | stack - 0x8c
  unsigned int v25; // stack - 0x40 | stack - 0x88
  char v26 [12]; // stack - 0x3c | stack - 0x84
  
  v6 = *a2;
  if (0x7fffffffffffffff <= *(unsigned long *)(v6 + 0x10)) {
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e148); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
  }
  if (*(int *)(v6 + 0x18) == 1) {
    v2 = *(unsigned int *)(v6 + 0x1c);
    *a0 = 0;
    a0[1] = v2;
    return;
  }
  v5 = *(unsigned long *)(v6 + 0x20);
  (**(void **)(((long *)a1)[7] + 0x148))(&v3,((unsigned long *)a1)[6],v5);
  if (v3 != -1) { // branch-flip
    v19 = v9;
    v20 = v10;
    v21 = v11;
    v22 = v12;
    v23 = v13;
    v24 = v14;
    memcpy(&v26,&v16,0xc);
    v25 = v15;
    v4 = v3;
    v17 = v7;
    v18 = v8;
    v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v4);
  }
  else {
    if (v7 == 1) {
      v1 = (long *)(((long *)a1)[0x23] + 0x28);
      *v1 = *v1 + 1;
      if (!*(long *)(v6 + 0x10)) {
        *(unsigned int *)(v6 + 0x18) = 1;
        *(unsigned int *)(v6 + 0x1c) = v8;
        *a0 = 0;
        a0[1] = v8;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e148);
    }
    v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb7storage14MissingNodeRowE4fromB1n_(v5);
  }
  *(unsigned long *)&a0[2] = v5;
  *a0 = 1;
  return;
}
