// Generated c pseudocode; not original source.
// Address: 0x105cec288; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB7_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB7_12WorktreeFileE16apply_map_insertB10_B1Z_INtNtB9_4text4TextNtNtB9_5delta7DeltaIdB10_EEB9_(long a0,char (*a1)[16],char (*a2)[16],void *a3) // return-dupe x4
{
  unsigned long *v1; // x9
  char v2 [16]; // q0 | stack - 0x80 | stack - 0xf0
  unsigned long v3; // d0 | stack - 0x110 | x8
  char v4 [32]; // stack - 0xc0
  unsigned long v5; // d0 | stack - 0xf0
  unsigned long v6; // d1 | stack - 0xa0
  unsigned long v7; // x0 | x22
  long *v8; // x0 | x21 | x8 | x9
  unsigned long *v9; // x0 | x22 | x24
  long v10; // x0 | x9
  unsigned long *v11; // x22 | x8
  long *v12; // x0 | x21 | x8 | x9
  unsigned long v13; // stack - 0x108 | x10 | x12 | x19 | x23 | x8
  unsigned long v14; // stack - 0x100 | x10 | x21
  unsigned long *v15; // x24
  unsigned long v16; // q0 | stack - 0x108 | x19
  unsigned long v17; // d1 | stack - 0x100 | x21
  unsigned long v18; // q1 | stack - 0xf8
  unsigned long *v19; // q0 | stack - 0xe8 | x21 | x8
  unsigned long v20; // d1 | stack - 0xe0 | x1
  unsigned long v21; // q1 | stack - 0xd8 | x2
  unsigned long v22; // stack - 0xd0 | x0
  unsigned long v23; // stack - 0xc8 | x20
  unsigned long v24; // q1 | stack - 0x98
  unsigned long v25; // d0 | stack - 0x90
  unsigned long v26; // q0 | stack - 0x88
  unsigned long v27; // stack - 0x60
  
  v7 = *(unsigned long *)(a0 + 0x10);
  v3 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_EB1f_(v7,a2) == 0;
  v17 = SUB168(*a2,8);
  v16 = SUB168(*a2,0);
  v5 = SUB168(a2[1],8);
  v18 = SUB168(a2[1],0);
  v19 = (unsigned long *)(a0 + 0x10);
  v7 = __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_5EntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB17_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2R_E14or_insert_withNvMsk_B6_B1J_3newEB19_(&v3);
  v8 = (long *)__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_EB1P_(v7,&a2[2]);
  if (v8) {
    if (a3) { // branch-flip
      v9 = (unsigned long *)__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_EB1f_(((unsigned long *)a3)[2],a2);
      if ((v9) && (v10 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB8_9allocator12ArcAllocatorE3getB1b_EB1P_(*v9,&a2[2]), v10))
        __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E6retainNCINvMs11_BL_INtBL_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBL_12WorktreeFileE16apply_map_removeB2b_B3a_INtNtBN_4text4TextNtNtBN_5delta7DeltaIdB2b_EE0EBN_(v8,v10);
    }
    else {
      v13 = v8[8];
      v12 = (long *)*v8;
      if (v13 <= 1)
        v12 = v8;
      v10 = 8;
      v11 = (unsigned long *)&v8[1];
      if (v13 <= 1) {
        v10 = 0x40;
        v11 = (unsigned long *)&v8[8];
      }
      v10 = *(long *)((long)v8 + v10);
      if (v10) {
        v13 = v10 - 1;
        v9 = &v12[v10 * 8 + -2];
        do {
          *v11 = v13;
          v15 = &v9[-8];
          (**(void **)(v9[-2] + 0x20))(v9[1],v9[-1],*v9);
          v13 -= 1;
          v9 = v15;
        } while (v13 != 0xffffffffffffffff);
      }
    }
    (*(void *)**(unsigned long **)a2[4])(&v5,&a2[5][8],*(unsigned long *)&a2[4][8],*(unsigned long *)a2[5]);
    v16 = SUB168(*a1,8);
    v3 = SUB168(*a1,0);
    v18 = SUB168(a1[1],8);
    v17 = SUB168(a1[1],0);
    v13 = v8[8];
    v12 = (long *)*v8;
    if (v13 <= 1)
      v12 = v8;
    v10 = 8;
    v11 = (unsigned long *)&v8[1];
    if (v13 <= 1) {
      v10 = 0x40;
      v13 = 1;
      v11 = (unsigned long *)&v8[8];
    }
    v14 = *(unsigned long *)((long)v8 + v10);
    if (v14 == v13) {
      __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E21reserve_one_uncheckedBM_(v8);
      v12 = (long *)*v8;
      v14 = v8[1];
      v11 = (unsigned long *)&v8[1];
    }
    v1 = (unsigned long *)&v12[v14 * 8];
    *v1 = v3;
    v1[1] = v16;
    v1[2] = v17;
    v1[3] = v18;
    v1[4] = v5;
    v1[5] = (unsigned long)v19;
    v1[6] = v20;
    v1[7] = v21;
    *v11 = *v11 + 1;
    return;
  }
  (*(void *)**(unsigned long **)a2[2])(v4,&a2[3][8],*(unsigned long *)&a2[2][8],*(unsigned long *)a2[3]);
  (*(void *)**(unsigned long **)a2[4])(&v5,&a2[5][8],*(unsigned long *)&a2[4][8],*(unsigned long *)a2[5]);
  v6 = *(unsigned long *)*a1;
  v24 = ((unsigned long *)*a1)[1];
  v25 = *(unsigned long *)a1[1];
  v26 = *(unsigned long *)&a1[1][8];
  *(unsigned long *)&v2[8] = (unsigned long)v19;
  *(unsigned long *)v2 = v5;
  v27 = 1;
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB7_9allocator12ArcAllocatorE6insertB1O_(&v3,v7,v4,&v6);
  if (!v3)
    return;
  v13 = v16;
  if (2 <= v23) {
    if (v17) {
      v9 = (unsigned long *)(v16 + 0x38);
      v14 = v17;
      do {
        (**(void **)(v9[-3] + 0x20))(*v9,v9[-2],v9[-1]);
        v9 = &v9[8];
        v14 -= 1;
      } while (v14);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v23 << 6,8);
    return;
  }
  if (!v23)
    return;
  (*(void *)v19[4])(v22,v20,v21);
  return;
}
