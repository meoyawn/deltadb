// Generated c pseudocode; not original source.
// Address: 0x1062a1890; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtBW_10HistoryDag15minimal_version0INtB7_5FnMutTRNtBY_12DeltaBatchIdEE8call_mutB10_(unsigned long *a0,char (*a1)[16]) // return-dupe, return-dupe x2
{
  unsigned char v1; // w24
  char v2 [16]; // q0 | q1 | stack - 0x103 | stack - 0x104 | stack - 0x108 | stack - 0xc0 | w8
  long v3; // d0 | stack - 0x160
  int v4; // stack - 0x108 | w8
  char v5 [16]; // q0 | stack - 0x130
  long v6; // x23 | x8
  long *v7; // x25 | x28 | x8
  long v8; // x8
  unsigned long v9; // x22 | x9
  long v10; // x21
  long v11; // x25 | x8
  long v12; // x26
  long *v13; // x28 | x8
  long *v14; // x28 | x8
  long v15; // q0 | stack - 0x158
  long v16; // d1 | stack - 0x150
  long v17; // q1 | stack - 0x148
  unsigned long v18; // stack - 0x140
  char v19 [16]; // q1 | stack - 0x120
  unsigned long v20; // stack - 0x110
  unsigned char v21; // stack - 0x104 | w8
  char v22 [11]; // stack - 0x103
  char v23 [16]; // q0 | stack - 0xf8
  unsigned long v24; // d0 | stack - 0xe8
  unsigned long v25; // q0 | stack - 0xe0
  unsigned long v26; // d1 | stack - 0xd8
  unsigned long v27; // q1 | stack - 0xd0
  unsigned long v28; // stack - 0xc8 | x8
  char v29 [16]; // q0 | stack - 0xb0 | stack - 0xf8
  unsigned long v30; // d0 | stack - 0xa0 | stack - 0xe8
  unsigned long v31; // q0 | stack - 0x98 | stack - 0xe0
  unsigned long v32; // d1 | stack - 0x90 | stack - 0xd8
  unsigned long v33; // q1 | stack - 0x88 | stack - 0xd0
  unsigned long v34; // stack - 0x80 | stack - 0xc8 | x8
  
  v6 = *(long *)*a0;
  v9 = *(long *)(v6 + 0x10);
  if (!v9)
    return 1;
  v10 = ((long *)*a0)[1];
  v7 = *(long **)(v6 + 8);
  v9 <<= 5;
  v6 = *(long *)*a1;
  v1 = ((unsigned char *)*a1)[8];
  if (!(v1 & 1)) {
    v7 = (long *)((long)v7 + 9);
    while( true ) {
      if (((v6 != *(long *)((long)v7 + -9)) || (((unsigned char *)v7)[-1] != v1)) || ((*(long *)((long)*a1 + 9) != *v7 || *(long *)&a1[1][1] != v7[1]) || *(int *)&a1[1][9] != *(int *)&v7[2])) {
        v3 = *(long *)((long)v7 + -9);
        v15 = *(long *)((long)v7 + -1);
        v16 = *(long *)((long)v7 + 7);
        v17 = *(long *)((long)v7 + 0xf);
        v18 = 1;
        *(unsigned __int128 *)v5 = *a1;
        *(unsigned __int128 *)v19 = a1[1];
        v20 = 1;
        if (!(*(unsigned char *)(v10 + 0xdc) & 1)) goto label_1062a1a7c;
        v11 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
        if (!v11) {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(unsigned __int128 *)v2 = *(char (*)[16])(v10 + 0xdd);
        (**(void **)(*(long *)(v11 + 0x38) + 0x3e0))(&v4,*(unsigned long *)(v11 + 0x30),v2,&v3,v5);
        if (v4 != -1) {
          v30 = v24; // return-dupe
          v31 = v25;
          v32 = v26;
          v33 = v27;
          v34 = v28;
          v2[4] = v21;
          *(unsigned int *)v2 = v4;
          memcpy(&v2[5],&v22,0xb);
          memcpy(&v29,&v23,0x10);
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v2,0x10994d440,0x10994d1e8);
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
        }
        if (v21 & 1)
          return 0;
      }
      v7 = &v7[4];
      v9 -= 0x20;
      if (!v9)
        return 1;
    }
  }
  v11 = *(long *)&a1[1][1];
  v12 = *(long *)((long)*a1 + 9);
  v13 = v7;
  while( true ) {
    v14 = &v13[4];
    if (((v6 != *v13) || (*(unsigned char *)&v7[1] != v1)) || (v11 != *(long *)((long)v7 + 0x11) || v12 != *(long *)((long)v7 + 9))) {
      v3 = *v7;
      v15 = v7[1];
      v16 = v7[2];
      v17 = v7[3];
      v18 = 1;
      *(unsigned __int128 *)v5 = *a1;
      *(unsigned __int128 *)v19 = a1[1];
      v20 = 1;
      if (!(*(unsigned char *)(v10 + 0xdc) & 1)) {
label_1062a1a7c:
        v20 = 1;
        v18 = 1;
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
        v30 = v24;
        v31 = v25;
        v32 = v26;
        v33 = v27;
        v34 = v28;
        v2[4] = v21;
        *(unsigned int *)v2 = v4;
        memcpy(&v2[5],&v22,0xb);
        memcpy(&v29,&v23,0x10);
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v2,0x10994d440,0x10994d1e8);
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
      }
      v8 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
      if (!v8) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
      }
      *(unsigned __int128 *)v2 = *(char (*)[16])(v10 + 0xdd);
      (**(void **)(*(long *)(v8 + 0x38) + 0x3e0))(&v4,*(unsigned long *)(v8 + 0x30),v2,&v3,v5);
      if (v4 != -1) {
        v30 = v24;
        v31 = v25;
        v32 = v26;
        v33 = v27;
        v34 = v28;
        v2[4] = v21;
        *(unsigned int *)v2 = v4;
        memcpy(&v2[5],&v22,0xb);
        memcpy(&v29,&v23,0x10);
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v2,0x10994d440,0x10994d1e8);
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
      }
      if (v21 & 1)
        return 0;
    }
    v9 -= 0x20;
    v7 = v14;
    v13 = v14;
    if (!v9)
      return 1;
  }
}
