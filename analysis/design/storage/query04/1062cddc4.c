// Generated c pseudocode; not original source.
// Address: 0x1062cddc4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RINvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB6_25StorageTransactionContext11alloc_boxedINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtB8_14fragment_index10FragmentIdNtNtB8_5delta7DeltaIdENtNtB1q_5btree11BTreeNodeIdNtB6_16StorageAllocatorEEB8_(void *a0,long a1)
{
  long *v1; // x0 | x21
  unsigned long v2; // ram 0x1099f7578 | tmp_stxn | x0
  unsigned long v3; // x8
  unsigned short v4; // w0 | w20
  long v5; // tmp_ldxn | x21 | x8
  long v6; // x22
  long v7; // x23
  
  if (((unsigned char *)a0)[0x139] & 1) { // branch-flip
    if (((long *)a0)[4]) // branch-flip
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994cb68);
    else {
      v7 = -1;
      ((unsigned long *)a0)[4] = 0xffffffffffffffff;
      v5 = ((long *)a0)[5];
      v6 = *(long *)(v5 + 0x50);
      *(long *)(v5 + 0x50) = v6 + 1;
      v1 = (long *)__RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState18insert_node_handle(v5,v6,a1,1,1,__RINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB3_19PersistenceRegistry7type_idINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtB7_14fragment_index10FragmentIdNtNtB7_5delta7DeltaIdENtNtB1n_5btree11BTreeNodeIdNtB5_16StorageAllocatorEEB7_());
      ((long *)a0)[4] = ((long *)a0)[4] + 1;
      if (!((long *)a0)[8]) {
        ((unsigned long *)a0)[8] = 0xffffffffffffffff;
        v5 = *v1;
        *v1 = v5 + 1;
        if (0 <= v5) {
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcNodeHandleNtBR_9DirtyKindINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBT_((long)a0 + 0x48,v1,0);
          ((long *)a0)[8] = ((long *)a0)[8] + 1;
          return v1;
        }
        v1 = (long *)(*(void *)SoftwareBreakpoint(1,0x1062cdfd4))(); // jump-as-call, return-dupe
        return v1;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994cb50);
label_1062cdf8c:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("read transaction exhausted transient node idsCalled outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x2d,0x10994cb38);
label_1062cdfa4:
    v4 = SUB82(a0,0);
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
  }
  else {
    v6 = ((long *)a0)[0x17];
    if (!v6) goto label_1062cdf8c;
    ((long *)a0)[0x17] = v6 + -1;
    a0 = (void *)__RINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB3_19PersistenceRegistry7type_idINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtB7_14fragment_index10FragmentIdNtNtB7_5delta7DeltaIdENtNtB1n_5btree11BTreeNodeIdNtB5_16StorageAllocatorEEB7_();
    v4 = SUB82(a0,0);
    if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0);
    else {
      dat_1099f7578 += 0x10;
    }
    v2 = (unsigned long)a0 & 0xffff;
    if (dat_1099f7590 <= v2)
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v2,dat_1099f7590,0x10994d548); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v7 = *(long *)(dat_1099f7588 + v2 * 0x60 + 0x50);
    v2 = dat_1099f7578 - 0x10;
    LORelease();
    v3 = dat_1099f7578 & 0xfffffffffffffff2;
    dat_1099f7578 = v2;
    if (v3 == 0x12) goto label_1062cdfa4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
  }
  if (v1) {
    *v1 = 1;
    v1[1] = 1;
    v1[2] = 0;
    *(unsigned int *)&v1[3] = 0;
    v1[4] = v6;
    v1[5] = a1;
    v1[7] = 0;
    v1[8] = 0;
    v1[6] = v7;
    *(unsigned short *)&v1[9] = v4;
    ((unsigned short *)v1)[0x25] = 1;
    return v1;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
  v1 = (long *)(*(void *)SoftwareBreakpoint(1,0x1062cdfd4))();
  return v1;
}
