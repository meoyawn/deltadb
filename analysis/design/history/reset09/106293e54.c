// Generated c pseudocode; not original source.
// Address: 0x106293e54; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(void *a0,unsigned long a1) // return-dupe
{
  long v1; // d0 | tmp_ldxn | x1 | x23 | x8 | x9
  long *v2; // x0 | x21 | x22 | x24
  long *v3; // x0 | x22 | x24
  long *v4; // x21 | x22 | x8
  unsigned long *v5; // x20
  long v6; // xzr
  long v7; // q0
  char v8 [16]; // q1
  long v9; // d1 | q1
  long v10; // d2 | q1
  char v11 [16]; // q2
  long v12; // q2
  char v13 [16]; // q0 | q3 | x1:x0
  
  v5 = &((unsigned long *)a0)[0x12];
  v4 = (long *)*v5;
  if (!v4)
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
  if (a1 <= (unsigned long)v4[0x16])
    return;
  ((char *)a0)[0xd0] = 1;
  v1 = *v4;
  if (v1 == 1)
    *v4 = v6;
  v4 = ((long **)a0)[0x12];
  if (v1 != 1) { // branch-flip
    v2 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7history3dag22HistoryDagRuntimeCacheE17clone_from_ref_inBM_(&v4[2]);
    v1 = *v4;
    *v4 = v1 + -1;
    LORelease();
    if (v1 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7history3dag22HistoryDagRuntimeCacheE9drop_slowBM_(v5);
    }
    *v5 = (unsigned long)v2;
  }
  else if (v4[1] != 1) { // branch-flip
    v13 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0xa8);
    v1 = SUB168(v13,8);
    v3 = SUB168(v13,0);
    v2 = v3;
    if (v1) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,v3);
    }
    if (!v2) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v3,v1);
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
    }
    *v2 = 1;
    v2[1] = 1;
    v1 = v4[2];
    v7 = v4[3];
    v9 = v4[5];
    v10 = v4[6];
    v12 = v4[7];
    v2[4] = v4[4];
    v2[5] = v9;
    v2[6] = v10;
    v2[7] = v12;
    v2[2] = v1;
    v2[3] = v7;
    v1 = v4[8];
    v7 = v4[9];
    v9 = v4[10];
    v10 = v4[0xb];
    v12 = v4[0xd];
    v13 = *(char (*)[16])&v4[0xe];
    v2[0xc] = v4[0xc];
    v2[0xd] = v12;
    *(char (*)[16])&v2[0xe] = v13;
    v2[8] = v1;
    v2[9] = v7;
    v2[10] = v9;
    v2[0xb] = v10;
    v13 = *(char (*)[16])&v4[0x10];
    v8 = *(char (*)[16])&v4[0x12];
    v11 = *(char (*)[16])&v4[0x14];
    v2[0x16] = v4[0x16];
    *(char (*)[16])&v2[0x12] = v8;
    *(char (*)[16])&v2[0x14] = v11;
    *(char (*)[16])&v2[0x10] = v13;
    *v5 = (unsigned long)v2;
    if (v4 != (long *)0xffffffffffffffff) {
      v1 = v4[1];
      v4[1] = v1 + -1;
      LORelease();
      if (v1 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,0xb8,8);
      }
    }
  }
  else {
    *v4 = 1;
    v2 = v4;
  }
  v2[0x16] = a1;
  return;
}
