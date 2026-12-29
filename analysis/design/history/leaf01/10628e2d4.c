// Generated c pseudocode; not original source.
// Address: 0x10628e2d4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
char __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15version_reaches(void *a0,unsigned long a1,unsigned long a2)
{
  int v1; // stack - 0xc8 | w8
  char v2 [16]; // q0 | stack - 0x80
  long v3; // x8
  char v4; // stack - 0xc4 | w0
  char v5 [16]; // q0 | stack - 0xb8
  unsigned long v6; // d0 | stack - 0xa8
  unsigned long v7; // q0 | stack - 0xa0
  unsigned long v8; // d1 | stack - 0x98
  unsigned long v9; // q1 | stack - 0x90
  unsigned long v10; // stack - 0x88 | x8
  char v11 [16]; // q0 | stack - 0x70 | stack - 0xb8
  unsigned long v12; // d0 | stack - 0x60 | stack - 0xa8
  unsigned long v13; // q0 | stack - 0x58 | stack - 0xa0
  unsigned long v14; // d1 | stack - 0x50 | stack - 0x98
  unsigned long v15; // q1 | stack - 0x48 | stack - 0x90
  unsigned long v16; // stack - 0x40 | stack - 0x88 | x8
  
  if (((unsigned char *)a0)[0xdc] & 1) { // branch-flip
    v3 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!v3) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(unsigned __int128 *)v2 = *(char (*)[16])((long)a0 + 0xdd);
    (**(void **)(*(long *)(v3 + 0x38) + 0x3e0))(&v1,*(unsigned long *)(v3 + 0x30),v2,a1,a2);
    if (v1 == -1)
      return v4;
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  }
  v12 = v6;
  v13 = v7;
  v14 = v8;
  v15 = v9;
  v16 = v10;
  memcpy(&v11,&v5,0x10);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v2,0x10994d440,0x10994d1e8);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
}
