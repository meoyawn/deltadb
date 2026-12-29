// Generated c pseudocode; not original source.
// Address: 0x1062f1784; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry13decoded_bytes(unsigned short a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // ram 0x1099f7578 | tmp_ldxn | x8 | x9
  unsigned long v2; // x0 | x19
  unsigned long v3; // x0 | x19
  
  v2 = a0;
  if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
  else {
    dat_1099f7578 += 0x10;
  }
  v1 = dat_1099f7578;
  if (dat_1099f7590 <= v2)
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v2,dat_1099f7590,0x10994d548); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v3 = *(unsigned long *)(dat_1099f7588 + v2 * 0x60 + 0x50);
  dat_1099f7578 -= 0x10;
  LORelease();
  if ((v1 & 0xfffffffffffffff2) != 0x12)
    return v3;
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
  return v3;
}
