// Generated c pseudocode; not original source.
// Address: 0x105cec76c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB7_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB7_12WorktreeFileE16apply_map_removeB10_B1Z_INtNtB9_4text4TextNtNtB9_5delta7DeltaIdB10_EEB9_(void *a0,char (*a1)[16],void *a2) // return-dupe
{
  unsigned long v1; // stack - 0x80 | x8
  unsigned long v2; // x0 | x20
  long v3; // stack - 0x78 | x0 | x19 | x21
  unsigned long *v4; // x0 | x22
  long v5; // stack - 0x70 | x0 | x21
  unsigned long v6; // x8
  char v7 [16]; // q0 | stack - 0x78 | x19 | x21
  char v8 [16]; // q1 | stack - 0x68
  unsigned long *v9; // stack - 0x58 | x20 | x8
  unsigned long v10; // stack - 0x50 | x1
  unsigned long v11; // stack - 0x48 | x2
  unsigned long v12; // stack - 0x40 | x0
  unsigned long v13; // stack - 0x38 | x20
  
  v2 = *(unsigned long *)((long)a0 + 0x10);
  v1 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_EB1f_(v2) == 0;
  *(unsigned __int128 *)v7 = *a1;
  *(unsigned __int128 *)v8 = a1[1];
  v9 = (unsigned long *)((long)a0 + 0x10);
  v2 = __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_5EntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB17_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2R_E14or_insert_withNvMsk_B6_B1J_3newEB19_(&v1);
  v3 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_EB1P_(v2,&a1[2]);
  if (!v3)
    return;
  if (a2) { // branch-flip
    v4 = (unsigned long *)__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_EB1f_(((unsigned long *)a2)[2],a1);
    if ((v4) && (v5 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB8_9allocator12ArcAllocatorE3getB1b_EB1P_(*v4,&a1[2]), v5))
      __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E6retainNCINvMs11_BL_INtBL_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBL_12WorktreeFileE16apply_map_removeB2b_B3a_INtNtBN_4text4TextNtNtBN_5delta7DeltaIdB2b_EE0EBN_(v3,v5);
    v6 = *(unsigned long *)(v3 + 0x40);
    if (2 <= v6)
      v6 = *(unsigned long *)(v3 + 8);
    if (v6)
      return;
    __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB7_9allocator12ArcAllocatorE6removeB1O_(&v1,v2,&a1[2]);
    if (!v1)
      return;
    if (2 <= v13) {
      v3 = *(unsigned long *)v7;
      if (*(unsigned long *)&v7[8]) {
        v4 = (unsigned long *)(*(unsigned long *)v7 + 0x38);
        v5 = *(unsigned long *)&v7[8];
        do {
          (**(void **)(v4[-3] + 0x20))(*v4,v4[-2],v4[-1]);
          v4 = &v4[8];
          v5 -= 1;
        } while (v5);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v13 << 6,8); // return-dupe
      return;
    }
  }
  else {
    __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB7_9allocator12ArcAllocatorE6removeB1O_(&v1,v2,&a1[2]);
    if (!v1)
      return;
    if (2 <= v13) {
      v3 = *(unsigned long *)v7;
      if (*(unsigned long *)&v7[8]) {
        v4 = (unsigned long *)(*(unsigned long *)v7 + 0x38);
        v5 = *(unsigned long *)&v7[8];
        do {
          (**(void **)(v4[-3] + 0x20))(*v4,v4[-2],v4[-1]);
          v4 = &v4[8];
          v5 -= 1;
        } while (v5);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v13 << 6,8);
      return;
    }
  }
  if (!v13)
    return;
  (*(void *)v9[4])(v12,v10,v11);
  return;
}
