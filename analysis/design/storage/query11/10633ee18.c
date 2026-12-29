// Generated c pseudocode; not original source.
// Address: 0x10633ee18; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB1z_13cow_btree_map16CowBTreeMapEntryNtB1x_11BTreeNodeIdB32_ENtBa_16StorageAllocatorEEs1_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB40_3ptr8non_null7NonNulluEEE9call_onceBc_(long *a0)
{
  long v1; // tmp_ldxn | x8
  long *v2; // x20
  unsigned long v3; // x21
  
  if (*(int *)&a0[2])
    *(unsigned int *)&a0[2] = 0;
  if ((!*a0) && (v3 = *(unsigned int *)&a0[99], *(unsigned int *)&a0[99])) {
    *(unsigned int *)&a0[99] = 0;
    v2 = &a0[100];
    do {
      __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBZ_13cow_btree_map16CowBTreeMapEntryNtBX_11BTreeNodeIdB2r_ENtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(v2);
      v1 = *(long *)*v2;
      *(long *)*v2 = v1 + -1;
      LORelease();
      if (v1 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(v2);
      }
      v2 = &v2[1];
      v3 -= 1;
    } while (v3);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,0x520,8); // tail-call
  return;
}
