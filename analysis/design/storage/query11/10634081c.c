// Generated c pseudocode; not original source.
// Address: 0x10634081c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBc_14fragment_index8FragmentNtNtBc_5delta12LocalDeltaIdENtBa_16StorageAllocatorEEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB3V_3ptr8non_null7NonNulluEEE9call_onceBc_(long *a0)
{
  long v1; // tmp_ldxn | x8
  unsigned long v2; // x20 | x21
  long *v3; // x20
  unsigned long *v4; // x21
  
  if (*(int *)&a0[2])
    *(unsigned int *)&a0[2] = 0;
  if (*a0) { // branch-flip
    v2 = *(unsigned int *)&a0[0x43];
    if (*(unsigned int *)&a0[0x43]) {
      v4 = (unsigned long *)&a0[0x51];
      do {
        if (2 <= *v4)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[-4],*v4 << 5,8);
        v4 = &v4[0xe];
        v2 -= 1;
      } while (v2);
    }
  }
  else {
    v2 = *(unsigned int *)&a0[0x43];
    if (*(unsigned int *)&a0[0x43]) {
      *(unsigned int *)&a0[0x43] = 0;
      v3 = &a0[0x44];
      do {
        __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_14fragment_index8FragmentNtNtB7_5delta12LocalDeltaIdENtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(v3);
        v1 = *(long *)*v3;
        *(long *)*v3 = v1 + -1;
        LORelease();
        if (v1 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(v3);
        }
        v3 = &v3[1];
        v2 -= 1;
      } while (v2);
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,0x1020,8); // tail-call
  return;
}
