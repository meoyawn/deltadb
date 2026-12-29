// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::registry::RegistryClient>::begin_refresh
// Address: 0x10364ae74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCslNuI3ivjBNK_10acp_client8registryNtB5_14RegistryClient13begin_refresh(struct_145 *a0,void *a1)
{
  long v1; // stack - 0x38 | x8
  long v2; // stack - 0x38 | tmp_ldxn | x8
  long v3; // x9
  char v4 [16]; // q0 | stack - 0x60
  char v5 [16]; // q1 | stack - 0x70
  char v6 [12]; // w1:x0
  long v7; // d0 | stack - 0x30 | stack - 0x50
  long v8; // q0 | stack - 0x28 | stack - 0x48
  long v9; // d0 | stack - 0x30
  long v10; // q0 | stack - 0x28
  
  v6 = __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor3now((long)a1 + 0xa0);
  ((unsigned long *)a1)[0xe] = SUB128(v6,0);
  ((unsigned int *)a1)[0x1e] = SUB124(v6,8);
  v2 = *((long **)a1)[0x10];
  *((long **)a1)[0x10] = v2 + 1;
  if (0 <= v2) {
    v4 = *(char (*)[16])((long)a1 + 0x80);
    v2 = *((long **)a1)[0x14];
    *((long **)a1)[0x14] = v2 + 1;
    if (0 <= v2) {
      v5 = *(char (*)[16])((long)a1 + 0xa0);
      v2 = ((long *)a1)[3];
      if (((long *)a1)[3] != -1) {
        v2 = *(long *)((long)a1 + 0x48);
        if (v2 != -1) {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v1,(long *)((long)a1 + 0x48));
          v7 = v9;
          v8 = v10;
          v2 = v1;
        }
      }
      v3 = ((long *)a1)[0x16];
      *(char (*)[16])a0->field_0x18 = v4;
      *(char (*)[16])&a0->field_0x18[0x10] = v5;
      a0->field_0x0 = v2;
      a0->field_0x8 = v7;
      a0->field_0x10 = v8;
      a0->field_0x38 = v3;
      return;
    }
  }
  (*(void *)SoftwareBreakpoint(1,0x10364af2c))(); // jump-as-call
  return;
}
