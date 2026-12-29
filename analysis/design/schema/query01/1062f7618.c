// Generated c pseudocode; not original source.
// Address: 0x1062f7618; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(void *a0,unsigned long a1,void *a2,unsigned long a3,char (*a4)[16])
{
  char (*v1)[16]; // x8
  void *v2; // x0
  long v3; // ram 0x1099f75a8 | x24
  long v4; // ram 0x1099f75b0 | x26
  long v5; // x27
  unsigned long *v6; // x28
  unsigned long v7; // xzr
  unsigned long v8; // d1
  unsigned long v9; // q1
  
  if (dat_1099f7598) { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(0x1099f7598,a1,0xffffffff);
    v3 = dat_1099f75a8;
    v4 = dat_1099f75b0;
  }
  else {
    dat_1099f7598 = 8;
    v3 = dat_1099f75a8;
    v4 = dat_1099f75b0;
  }
  dat_1099f75a8 = v3;
  dat_1099f75b0 = v4;
  if (v4) {
    v3 = dat_1099f75a8;
    v4 = dat_1099f75b0;
    v5 = v4 << 6;
    v6 = (unsigned long *)(v3 + 0x38);
    do {
      if ((((v6[-2] == a1) && (v2 = (void *)v6[-3], !memcmp(v2,a0,a1))) && (*v6 == a3)) && (v2 = (void *)v6[-1], !memcmp(v2,a2,a3))) goto label_1062f7730;
      v6 = &v6[8];
      v5 -= 0x40;
    } while (v5);
  }
  if (v4 == dat_1099f75a0) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f75a0);
    v3 = dat_1099f75a8;
  }
  v1 = (char (*)[16])(v3 + v4 * 0x40);
  v8 = *(unsigned long *)a4[1];
  v9 = *(unsigned long *)&a4[1][8];
  *v1 = *a4;
  *(unsigned long *)v1[1] = v8;
  *(unsigned long *)&v1[1][8] = v9;
  *(void **)v1[2] = a0;
  *(unsigned long *)&v1[2][8] = a1;
  *(void **)v1[3] = a2;
  *(unsigned long *)&v1[3][8] = a3;
  dat_1099f75b0 = v4 + 1;
label_1062f7730:
  if (dat_1099f7598 != 8) {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(0x1099f7598,0); // tail-call
    return;
  }
  dat_1099f7598 = v7;
  return;
}
