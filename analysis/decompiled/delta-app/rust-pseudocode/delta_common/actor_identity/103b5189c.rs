// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::actor_identity::register_types
// Address: 0x103b5189c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common14actor_identity14register_types(mut a0: u64, mut a1: u64)
{
  let mut v1: *mut i64; // tmp
  let mut v2: *mut i64; // tmp
  let mut v3: i64; // ram 0x1099f7590 | x20
  let mut v4: *mut u64; // x8
  let mut v5: i64; // x9
  let mut v6: i64; // ram 0x1099f7588 | x10 | x8
  let mut v7: u64; // xzr
  
  if dat_1099f7578 != 0 { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(NODE_TYPES,a1,0xffffffff);
  }
  else {
    dat_1099f7578 = 8;
  }
  v3 = dat_1099f7590;
  v5 = dat_1099f7590 * 0x60;
  v6 = dat_1099f7588;
  loop {
    if v5 == 0 {
      if dat_1099f7590 == dat_1099f7580 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(0x1099f7580);
      }
      v4 = (dat_1099f7588 + v3 * 0x60) as *mut u64;
      *v4 = 0x1082a1f3c as u64;
      v4[1] = 0xe;
      v4[2] = 0x1082915b9 as u64;
      v4[3] = 0x2b;
      v4[4] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2G_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceB1y_ as u64;
      v4[5] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceB1y_ as u64;
      v4[6] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2H_3ptr8non_null7NonNulluEEE9call_onceB1y_ as u64;
      v4[7] = __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs5yj3heXl1W2_12delta_common14actor_identity13ActorIdentityEs2_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1y_ as u64;
      v4[8] = 0x59a8fcc3bcee0156;
      v4[9] = 0xe59326680210e703;
      v4[10] = 0x30;
      v4[0xb] = 0;
      dat_1099f7590 = v3 + 1;
      break;
    }
    v1 = (v6 + 0x40) as *mut i64;
    v2 = (v6 + 0x48) as *mut i64;
    v6 += 0x60;
    v5 -= 0x60;
    if !(*v2 != -0x1a6cd997fdef18fd || *v1 != 0x59a8fcc3bcee0156) {
      break;
    }
  }
  if dat_1099f7578 != 8 {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(NODE_TYPES,0); // tail-call
    return;
  }
  dat_1099f7578 = v7;
  return;
}
