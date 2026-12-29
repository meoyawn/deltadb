// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::actor_identity::register_types
// Address: 0x103b5189c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common14actor_identity14register_types(unsigned long a0,unsigned long a1)
{
  long *v1; // tmp
  long *v2; // tmp
  long v3; // ram 0x1099f7590 | x20
  unsigned long *v4; // x8
  long v5; // x9
  long v6; // ram 0x1099f7588 | x10 | x8
  unsigned long v7; // xzr
  
  if (dat_1099f7578) // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(NODE_TYPES,a1,0xffffffff);
  else {
    dat_1099f7578 = 8;
  }
  v3 = dat_1099f7590;
  v5 = dat_1099f7590 * 0x60;
  v6 = dat_1099f7588;
  do {
    if (!v5) {
      if (dat_1099f7590 == dat_1099f7580)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f7580);
      v4 = (unsigned long *)(dat_1099f7588 + v3 * 0x60);
      *v4 = (unsigned long)0x1082a1f3c;
      v4[1] = 0xe;
      v4[2] = (unsigned long)0x1082915b9;
      v4[3] = 0x2b;
      v4[4] = (unsigned long)__RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2G_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceB1y_;
      v4[5] = (unsigned long)__RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceB1y_;
      v4[6] = (unsigned long)__RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2H_3ptr8non_null7NonNulluEEE9call_onceB1y_;
      v4[7] = (unsigned long)__RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs2_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1y_;
      v4[8] = 0x59a8fcc3bcee0156;
      v4[9] = 0xe59326680210e703;
      v4[10] = 0x30;
      v4[0xb] = 0;
      dat_1099f7590 = v3 + 1;
      break;
    }
    v1 = (long *)(v6 + 0x40);
    v2 = (long *)(v6 + 0x48);
    v6 += 0x60;
    v5 -= 0x60;
  } while (*v2 != -0x1a6cd997fdef18fd || *v1 != 0x59a8fcc3bcee0156);
  if (dat_1099f7578 != 8) {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(NODE_TYPES,0); // tail-call
    return;
  }
  dat_1099f7578 = v7;
  return;
}
