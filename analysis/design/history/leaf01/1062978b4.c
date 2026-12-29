// Generated c pseudocode; not original source.
// Address: 0x1062978b4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag25nearest_reachable_version(void *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5)
{
  char v1 [16]; // stack - 0xc8 | stack - 0xd0
  int v2 [2]; // stack - 0xd8 | w8
  undefined16 v3 [2]; // q0 | stack - 0x90
  long v4; // x8
  unsigned long v5; // stack - 0xd0
  unsigned long v6; // stack - 0xc8
  unsigned long v7; // d0 | stack - 0xb8
  unsigned long v8; // q0 | stack - 0xb0
  unsigned long v9; // d1 | stack - 0xa8
  unsigned long v10; // q1 | stack - 0xa0
  unsigned long v11; // stack - 0x98 | x8
  unsigned long v12; // d0 | stack - 0x70 | stack - 0xb8
  unsigned long v13; // q0 | stack - 0x68 | stack - 0xb0
  unsigned long v14; // d1 | stack - 0x60 | stack - 0xa8
  unsigned long v15; // q1 | stack - 0x58 | stack - 0xa0
  unsigned long v16; // stack - 0x50 | stack - 0x98 | x8
  
  if (((unsigned char *)a0)[0xdc] & 1) { // branch-flip
    v4 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!v4) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(unsigned __int128 *)v3[0] = *(char (*)[16])((long)a0 + 0xdd);
    (**(void **)(*(long *)(v4 + 0x38) + 1000))(v2,*(unsigned long *)(v4 + 0x30),v3,a1,a2,a3,a4,a5);
    if (v2[0] == -1) {
      *(unsigned long *)&v1[8] = v6;
      *(unsigned long *)v1 = v5;
      return *(unsigned __int128 *)v1;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  }
  v12 = v7;
  v13 = v8;
  v14 = v9;
  v15 = v10;
  v16 = v11;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v3,0x10994d440,0x10994d230);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc18);
}
