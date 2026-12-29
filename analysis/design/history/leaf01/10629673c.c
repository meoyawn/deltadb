// Generated c pseudocode; not original source.
// Address: 0x10629673c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22version_reached_by_all(void *a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  undefined16 v1 [2]; // q0 | q1 | stack - 0x80 | stack - 0xc0 | stack - 0xc4 | stack - 0xc8 | w8 | x1
  int v2; // stack - 0xc8 | w8
  long v3; // x8
  long v4; // x20 | x8
  unsigned int v5; // stack - 0xc4
  long v6; // stack - 0xc0 | x1
  long v7; // stack - 0xb8 | x0
  long v8; // stack - 0xb0 | x19
  unsigned long v9; // d0 | stack - 0xa8
  unsigned long v10; // q0 | stack - 0xa0
  unsigned long v11; // d1 | stack - 0x98
  unsigned long v12; // q1 | stack - 0x90
  unsigned long v13; // stack - 0x88 | x8
  unsigned long v14; // d0 | stack - 0x60 | stack - 0xa8
  unsigned long v15; // q0 | stack - 0x58 | stack - 0xa0
  unsigned long v16; // d1 | stack - 0x50 | stack - 0x98
  unsigned long v17; // q1 | stack - 0x48 | stack - 0x90
  unsigned long v18; // stack - 0x40 | stack - 0x88 | x8
  
  if (((unsigned char *)a0)[0xdc] & 1) { // branch-flip
    v3 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!v3) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(unsigned __int128 *)v1[0] = *(char (*)[16])((long)a0 + 0xdd);
    (**(void **)(*(long *)(v3 + 0x38) + 0x3f0))(&v2,*(unsigned long *)(v3 + 0x30),v1,a1,a2,a3);
    if (v2 == -1) {
      if (v6 != -1) {
        v3 = 0;
        do {
          v4 = v3;
          if (v8 == v4) break;
          v3 = v4 + 1;
        } while (*(unsigned char *)(v7 + v4) & 1);
        if (v6)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
        return v8 == v4;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48);
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  }
  v14 = v9;
  v15 = v10;
  v16 = v11;
  v17 = v12;
  v18 = v13;
  *(unsigned int *)&v1[0][4] = v5;
  *(unsigned int *)v1[0] = v2;
  *(unsigned long *)&v1[0][8] = v6;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v1,0x10994d440,0x10994d248);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48);
}
