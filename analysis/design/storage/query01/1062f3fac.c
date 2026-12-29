// Generated c pseudocode; not original source.
// Address: 0x1062f3fac; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs3_NtCs3D23YHuNlAj_7deltadb7storageNtB5_26StorageInvalidationJournal7publish(unsigned long *a0,void *a1) // return-dupe x2
{
  unsigned long v1; // x12 | x9
  unsigned long v2; // x10
  long *v3; // stack - 0x38 | x9
  long v4; // tmp_ldxn | x8
  unsigned long v5; // x11 | x8 | x9
  unsigned long v6; // x8 | x9
  
  v5 = ((unsigned long *)a1)[6];
  v6 = a0[8] + 1;
  if (a0[8] == 0xffffffffffffffff)
    v6 = 0xffffffffffffffff;
  if (v5 != v6) { // branch-flip
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeINtNtB9_4sync3ArcNtNtCs3D23YHuNlAj_7deltadb7storage19StorageInvalidationEE8truncateB1q_(a0,0);
    v6 = 0;
    a0[2] = 0;
    v5 = ((unsigned long *)a1)[6];
    a0[9] = v5;
  }
  else {
    v6 = a0[10];
  }
  a0[8] = v5;
  a0[10] = ((long *)a1)[3] + v6 + ((long *)a1)[5];
  v6 = a0[3];
  v5 = *a0;
  if (v6 == v5) {
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeINtNtB9_4sync3ArcNtNtCs3D23YHuNlAj_7deltadb7storage19StorageInvalidationEE4growB1q_(a0);
    v6 = a0[3];
    v5 = *a0;
  }
  a0[3] = v6 + 1;
  v1 = 0;
  if (v5 <= a0[2] + v6)
    v1 = v5;
  *(void **)(a0[1] + ((a0[2] + v6) - v1) * 8) = a1;
  __RNvMs3_NtCs3D23YHuNlAj_7deltadb7storageNtB5_26StorageInvalidationJournal15reclaim_entries(a0);
  v6 = a0[10];
  if (v6 <= 100000)
    return;
  do {
    if (!a0[3])
      return;
    v2 = a0[2];
    v5 = v2 + 1;
    v1 = 0;
    if (*a0 <= v5)
      v1 = *a0;
    a0[2] = v5 - v1;
    a0[3] = a0[3] - 1;
    v3 = *(long **)(a0[1] + v2 * 8);
    a0[10] = v6 - (v3[5] + v3[3]);
    v6 = v3[6] + 1;
    if (v3[6] == -1)
      v6 = 0xffffffffffffffff;
    a0[9] = v6;
    v4 = *v3;
    *v3 = v4 + -1;
    LORelease();
    if (v4 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb7storage19StorageInvalidationE9drop_slowBK_(&v3);
    }
    v6 = a0[10];
  } while (0x186a1 <= v6);
  return;
}
