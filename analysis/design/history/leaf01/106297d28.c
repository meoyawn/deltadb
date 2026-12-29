// Generated c pseudocode; not original source.
// Address: 0x106297d28; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag26versions_reaching_ancestor(long *a0,void *a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  char v1 [16]; // d0 | q0 | q1 | stack - 0x90 | stack - 0xc8 | stack - 0xd0 | stack - 0xd4 | stack - 0xd8 | w8 | x8
  int v2; // stack - 0xd8 | w8
  long v3; // x8
  unsigned int v4; // stack - 0xd4
  long v5; // stack - 0xd0 | x8
  char v6 [16]; // q0 | stack - 0x90 | stack - 0xc8
  unsigned long v7; // d0 | stack - 0xb8
  unsigned long v8; // q0 | stack - 0xb0
  unsigned long v9; // d1 | stack - 0xa8
  unsigned long v10; // q1 | stack - 0xa0
  unsigned long v11; // stack - 0x98 | x8
  char v12 [16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xc8
  unsigned long v13; // d0 | stack - 0x70 | stack - 0xb8
  unsigned long v14; // q0 | stack - 0x68 | stack - 0xb0
  unsigned long v15; // d1 | stack - 0x60 | stack - 0xa8
  unsigned long v16; // q1 | stack - 0x58 | stack - 0xa0
  unsigned long v17; // stack - 0x50 | stack - 0x98 | x8
  
  if (((unsigned char *)a1)[0xdc] & 1) { // branch-flip
    v3 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!v3) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(unsigned __int128 *)v1 = *(char (*)[16])((long)a1 + 0xdd);
    (**(void **)(*(long *)(v3 + 0x38) + 0x3f0))(&v2,*(unsigned long *)(v3 + 0x30),v1,a2,a3,a4);
    if (v2 == -1) {
      memcpy(&v1,&v6,0x10);
      if (v5 != -1) {
        *a0 = v5;
        *(unsigned long *)v1 = SUB168(*(unsigned __int128 *)v6,0);
        *(unsigned long *)&v1[8] = SUB168(*(unsigned __int128 *)v6,8);
        a0[1] = *(unsigned long *)v1;
        a0[2] = *(unsigned long *)&v1[8];
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48);
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  }
  v13 = v7;
  v14 = v8;
  v15 = v9;
  v16 = v10;
  v17 = v11;
  *(unsigned int *)&v1[4] = v4;
  *(unsigned int *)v1 = v2;
  *(unsigned long *)&v1[8] = v5;
  memcpy(&v12,&v6,0x10);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v1,0x10994d440,0x10994d248);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48);
}
