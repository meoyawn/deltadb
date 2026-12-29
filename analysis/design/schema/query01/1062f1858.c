// Generated c pseudocode; not original source.
// Address: 0x1062f1858; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry17node_type_by_name(void *a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // ram 0x1099f7578 | tmp_ldxn | x8 | x9
  void *v2; // x0
  unsigned long v3; // x0 | x19
  char v4 [16]; // x19 | x1:x0 | x21
  char v5 [16]; // x19 | x1:x0 | x21
  long v6; // x1 | x21
  long v7; // x23
  unsigned long *v8; // x24
  
  if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
  else {
    dat_1099f7578 += 0x10;
  }
  if (dat_1099f7590) {
    v6 = 0;
    v7 = dat_1099f7590 * 0x60;
    v8 = (unsigned long *)(dat_1099f7588 + 8);
    do {
      if ((*v8 == a1) && (v2 = (void *)v8[-1], !memcmp(v2,a0,a1))) {
        v3 = 1;
        goto label_1062f1924;
      }
      v6 += 1;
      v8 = &v8[0xc];
      v7 -= 0x60;
    } while (v7);
  }
  v3 = 0;
label_1062f1924:
  v1 = dat_1099f7578;
  dat_1099f7578 -= 0x10;
  LORelease();
  if ((v1 & 0xfffffffffffffff2) != 0x12) {
    *(unsigned long *)&v4[8] = v6;
    *(unsigned long *)v4 = v3;
    return *(unsigned __int128 *)v4;
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
  *(unsigned long *)&v5[8] = v6;
  *(unsigned long *)v5 = v3;
  return *(unsigned __int128 *)v5;
}
