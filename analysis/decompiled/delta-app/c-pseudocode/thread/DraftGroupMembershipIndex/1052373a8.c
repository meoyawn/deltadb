// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::DraftGroupMembershipIndex>::remove_reverse_membership
// Address: 0x1052373a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsu_Csd3o7nXBhynO_6threadNtB5_25DraftGroupMembershipIndex25remove_reverse_membership(void *a0,unsigned long a1,unsigned long a2) // return-dupe x3
{
  long *v1; // x11
  unsigned long v2; // x10
  unsigned long v3; // x11 | x12
  long *v4; // stack - 0x38 | x21 | x8
  long *v5; // stack - 0x50 | x8
  long *v6; // stack - 0x48 | x0 | x8
  long v7; // tmp_ldxn | x22 | x8
  unsigned long *v8; // x0
  long **v9; // sp | x0
  long *v10; // stack - 0x38 | x8
  unsigned long *v11; // x20
  long *v12; // stack - 0x40 | x0 | x9
  long *v13; // stack - 0x38 | x21 | x8
  
  v9 = &v5;
  v11 = &((unsigned long *)a0)[1];
  v8 = (unsigned long *)__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBU_B1b_uNtNtB8_9allocator12ArcAllocatorEB2d_E3getB1b_ECsd3o7nXBhynO_6thread(*v11,a2);
  if (v8) { // branch-flip
    v7 = *(long *)*v8;
    *(long *)*v8 = v7 + 1;
    if (v7 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1052375e8))(); // jump-as-call, return-dupe
      return;
    }
    v5 = (long *)*v8;
    if (!(__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtB7_9allocator12ArcAllocatorE6removeCsd3o7nXBhynO_6thread(&v5,a1) & 1)) goto label_1052375c0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v12) {
      *v12 = (long)&v5[2];
      v12[1] = 0;
      v10 = (long *)0x1;
      v6 = (long *)0x1;
      v13 = (long *)0x1;
      while( true ) {
        v4 = v13;
        v1 = (long *)v12[(long)v10 * 2 + -2];
        v2 = v12[(long)v10 * 2 + -1];
        if (*v1) { // branch-flip
          if (*v1 != 1) // branch-flip
            v3 = v1[3];
          else {
            v3 = v1[2];
            if ((unsigned long)v1[0x45] <= 4)
              v3 = v1[0x45];
          }
          if (v2 < v3) {
            v12[(long)v10 * 2 + -1] = v2 + 1;
            if (v6)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,(long)v6 << 4,8);
            v6 = (long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBT_B1a_uNtNtB7_9allocator12ArcAllocatorEB2c_E6insertCsd3o7nXBhynO_6thread(v11,a2,v5);
            if (!v6)
              return;
            v7 = *v6;
            *v6 = v7 + -1;
            LORelease();
            if (v7 != 1)
              return;
            DataMemoryBarrier(2,1);
            v9 = &v6;
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(v9); // return-dupe
            return;
          }
label_1052374cc:
          v10 = (long *)((long)v10 + -1);
        }
        else {
          if (*(unsigned int *)&v1[1] <= v2) goto label_1052374cc;
          v12[(long)v10 * 2 + -1] = v2 + 1;
          v7 = v1[v2 + 2];
          if (v13 == v6)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArceEE8grow_oneCsd3o7nXBhynO_6thread(&v6);
          v12[(long)v4 * 2] = v7 + 0x10;
          (&v12[(long)v4 * 2])[1] = 0;
          v10 = (long *)((long)v4 + 1);
        }
        v13 = v10;
        if (!v10) {
          if (v6)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,(long)v6 << 4,8);
          v6 = (long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBT_B1a_uNtNtB7_9allocator12ArcAllocatorEB2c_E6removeCsd3o7nXBhynO_6thread(v11,a2);
          if (v6) {
            v7 = *v6;
            *v6 = v7 + -1;
            LORelease();
            if (v7 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&v6);
            }
          }
          v7 = *v5;
          *v5 = v7 + -1;
          LORelease();
          if (v7 != 1)
            return;
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(v9);
          return;
        }
      }
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("forward draft membership must have a reverse bucketforward draft membership must have a reverse member",0x33,0x1098adbe8);
label_1052375c0:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("forward draft membership must have a reverse member",0x33,0x1098adc00);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(void *)SoftwareBreakpoint(1,0x1052375e8))();
  return;
}
