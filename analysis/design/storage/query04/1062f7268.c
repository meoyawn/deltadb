// Generated c pseudocode; not original source.
// Address: 0x1062f7268; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle6unload(void *a0,unsigned long a1,unsigned long a2)
{
  unsigned short v1; // w20
  long v2; // ram 0x1099f7578 | tmp_stxn
  void *v3; // pc | stack - 0x38 | x1
  long v4; // x19
  
  v4 = ((long *)a0)[2];
  ((unsigned long *)a0)[2] = 0;
  if (!v4)
    return;
  v1 = ((unsigned short *)a0)[0x18];
  if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
  else {
    dat_1099f7578 += 0x10;
  }
  if (dat_1099f7590 <= v1)
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v1,dat_1099f7590,0x10994d578); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v3 = *(void **)(dat_1099f7588 + v1 * 0x60UL + 0x30);
  v2 = dat_1099f7578 - 0x10;
  LORelease();
  if ((dat_1099f7578 & 0xfffffffffffffff2) != 0x12) {
    dat_1099f7578 = v2;
    (*v3)(v4); // jump-as-call
    return;
  }
  dat_1099f7578 = v2;
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
  (*v3)(v4); // jump-as-call
  return;
}
