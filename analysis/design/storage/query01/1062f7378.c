// Generated c pseudocode; not original source.
// Address: 0x1062f7378; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle9serialize(unsigned long a0,void *a1,unsigned long a2)
{
  unsigned short v1; // w22
  unsigned long v2; // ram 0x1099f7578 | tmp_stxn
  void *v3; // pc | stack - 0x48 | x2
  unsigned long v4; // x8
  unsigned long v5; // x19 | x2
  long v6; // x20
  unsigned long v7; // x0 | x21
  
  v6 = ((long *)a1)[2];
  if (v6) { // branch-flip
    v1 = ((unsigned short *)a1)[0x18];
    if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0,a2,0xffffffff);
    else {
      dat_1099f7578 += 0x10;
    }
    if (dat_1099f7590 <= v1)
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v1,dat_1099f7590,0x10994d590); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v3 = *(void **)(dat_1099f7588 + v1 * 0x60UL + 0x20);
    v2 = dat_1099f7578 - 0x10;
    LORelease();
    v4 = dat_1099f7578 & 0xfffffffffffffff2;
    v5 = a2;
    v7 = a0;
    dat_1099f7578 = v2;
    if (v4 != 0x12) {
      (*v3)(v7,v6,v5); // return-dupe, jump-as-call
      return;
    }
  }
  else {
    v3 = (void *)0x10994e1c0;
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Node must be loaded to serializefailed to write the buffered data",0x20);
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
  (*v3)(v7,v6,v5);
  return;
}
