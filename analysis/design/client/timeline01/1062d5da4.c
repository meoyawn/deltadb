// Generated c pseudocode; not original source.
// Address: 0x1062d5da4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsl_NtCs3D23YHuNlAj_7deltadb7storageINtB6_14StorageRootMutNtNtB8_7history13StoredHistoryE6updateINtNtCs8Mbv00yxnRz_4core6result6ResultTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbENtCs6SvTSpOxgPN_6anyhow5ErrorENCNCNCNvMsY_B2O_NtB2O_6Client11save_deltas0s_00EB8_(long *a0,unsigned long *a1,unsigned long *a2)
{
  char (*v1)[16]; // x8
  char v2 [16]; // q1 | q2 | stack - 0x100 | stack - 0xb0 | stack - 0xf8 | stack - 0xfc | w8
  char v3 [16]; // q0 | stack - 0xa0 | stack - 0xe8 | stack - 0xf0
  long v4; // stack - 0x158 | x25
  unsigned long v5; // d0 | stack - 0x110
  int v6; // stack - 0x100 | w8
  char v7 [16]; // q3 | stack - 0x140
  unsigned long v8; // d0 | stack - 0x130
  long v9; // tmp_ldxn | x8
  char (*v10)[16]; // x10
  long *v11; // x19
  unsigned long *v12; // x20
  long v13; // stack - 0x148 | x0 | x21 | x24 | x26
  long *v14; // x23
  long v15; // stack - 0x150 | x21
  long v16; // stack - 0x148 | x26
  unsigned long v17; // q0 | stack - 0x128
  char v18 [16]; // q1 | stack - 0x120
  unsigned long v19; // q0 | stack - 0x108
  unsigned int v20; // stack - 0xfc
  unsigned long v21; // q0 | stack - 0xf8
  unsigned long v22; // stack - 0xf0 | x9
  unsigned long v23; // stack - 0xe8
  char v24 [16]; // q2 | stack - 0xe0
  unsigned long v25; // d1 | stack - 0xd0
  unsigned long v26; // q1 | stack - 0xc8
  unsigned long v27; // stack - 0xc0 | x8
  char v28 [16]; // q2 | stack - 0x90 | stack - 0xe0
  unsigned long v29; // d1 | stack - 0x80 | stack - 0xd0
  unsigned long v30; // q1 | stack - 0x78 | stack - 0xc8
  unsigned long v31; // stack - 0x70 | stack - 0xc0 | x8
  
  v14 = (long *)a1[1];
  v13 = *v14;
  if (*(long *)(v13 + 0x68)) // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994cb98);
  else {
    *(unsigned long *)(v13 + 0x68) = 0xffffffffffffffff;
    v11 = (long *)*a1;
    v9 = *v11;
    *v11 = v9 + 1;
    if (v9 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1062d5fe8))(); // jump-as-call, return-dupe
      return;
    }
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBT_(v13 + 0x70,v11);
    *(long *)(v13 + 0x68) = *(long *)(v13 + 0x68) + 1;
    if (!v11[2]) {
      v11[2] = -1;
      v13 = v11[3];
      v22 = a2[2];
      v1 = (char (*)[16])a2[3];
      *(unsigned __int128 *)v7 = *v1;
      v10 = (char (*)[16])a2[4];
      v8 = *(unsigned long *)*v10;
      v17 = *(unsigned long *)&(*v10)[8];
      *(unsigned __int128 *)v18 = v10[1];
      v21 = a2[1];
      v20 = (unsigned int)((unsigned long)*a2 >> 0x20);
      v6 = (int)*a2;
      v5 = *(unsigned long *)*v1;
      v19 = *(unsigned long *)&(*v1)[8];
      *(unsigned __int128 *)v2 = *v10;
      *(unsigned __int128 *)v3 = v10[1];
      __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21insert_history_deltas(&v4,v14,&v5,v2,0x109219ad0,0x10,v13,&v6);
      if (v4 != -1) { // branch-flip
        (**(void **)(*(long *)(*v14 + 0x38) + 0x1c8))(&v6,*(unsigned long *)(*v14 + 0x30),v7,*(unsigned long *)(a2[5] + 8),*(unsigned long *)(a2[5] + 0x10));
        if (v6 != -1) { // branch-flip
          *(unsigned long *)&v3[8] = v23;
          *(unsigned long *)v3 = v22;
          memcpy(&v28,&v24,0x10);
          v29 = v25;
          v30 = v26;
          v31 = v27;
          *(unsigned int *)&v2[4] = v20;
          *(unsigned int *)v2 = v6;
          *(unsigned long *)&v2[8] = v21;
          v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v2);
          *a0 = -1;
          a0[1] = v13;
          if (v16) {
            v12 = (unsigned long *)(v15 + 0x60);
            v13 = v16;
            do {
              if ((*(char *)&v12[3] != '\x02') && (2 <= v12[10]))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[6],v12[10] << 5,8);
              if (*(char *)&v12[-0xb] != '\x02') {
                if (2 <= *v12)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[-4],*v12 << 5,8);
                (**(void **)(v12[-8] + 0x20))(v12[-5],v12[-7],v12[-6]);
              }
              v12 = &v12[0x1c];
              v13 -= 1;
            } while (v13);
          }
          if (v4)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v4 * 0xe0,8);
        }
        else {
          *a0 = v4;
          a0[1] = v15;
          a0[2] = v16;
          *(char *)&a0[3] = __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory23local_checkpoint_is_due(v13,&v8,0x200);
        }
      }
      else {
        *a0 = -1;
        a0[1] = v15;
      }
      v11[2] = v11[2] + 1;
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994d680);
  (*(void *)SoftwareBreakpoint(1,0x1062d5fe8))();
  return;
}
