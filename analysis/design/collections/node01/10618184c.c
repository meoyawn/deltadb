// Generated c pseudocode; not original source.
// Address: 0x10618184c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvMs6_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB5_11CowBTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE6insertB1g_(long *a0,char (*a1)[16],unsigned long a2)
{
  char v1 [16]; // x1
  char v2 [16]; // q1 | x1:x0
  unsigned long v3; // stack - 0x188 | x9
  char (*v4 [4])[16]; // stack - 0x68 | stack - 0x70 | x1 | x20
  unsigned long v5 [16]; // stack - 0xf0
  unsigned long v6; // x1
  unsigned long v7; // x1
  unsigned long v8; // x1
  long *v9; // stack - 0x100 | stack - 0x180 | x0 | x10 | x8
  unsigned long v10; // x8
  unsigned long v11; // x8
  unsigned long v12; // x8
  char (*v13)[16]; // x9
  char (*v14)[16]; // x9
  long v15; // x10
  unsigned long *v16; // x11 | x22
  unsigned long *v17; // x11
  long v18; // x12 | x8
  long v19; // x12
  unsigned long v20; // x21
  unsigned long *v21; // x11 | x22
  long *v22; // stack - 0x180 | x10 | x8
  char v23; // stack - 0x170
  unsigned long v24; // stack - 0x158
  char v25; // stack - 0x148
  unsigned long v26; // stack - 0x130
  char v27; // stack - 0x120
  long *v28; // stack - 0x100 | x0 | x10 | x8
  unsigned int v29; // stack - 0xf8 | w21
  unsigned long v30; // stack - 0x50 | x19 | x2
  
  v9 = (long *)a0[4];
  if (a0[1]) { // branch-flip
    if (v9) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt((char *)0x1091c1f18,0x5b,0x10992c5c0);
      v6 = v8;
      v10 = v12;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v6,0x1099301d0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v3 = 0;
    v9 = &a0[1];
  }
  else {
    v3 = 1;
    if (!v9)
      v3 = 2;
  }
  v29 = 0;
  v23 = 2;
  v24 = 0;
  v25 = 2;
  v26 = 0;
  v27 = 0xff;
  v21 = &v3;
  v22 = v9;
  v28 = a0;
  v4[0] = a1;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtB8_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB6_11BTreeNodeIdEINtB1a_18CowBTreeMapSummaryB1M_ENtNtB8_9allocator12ArcAllocatorE4seekINtB1a_15CowBTreeMapSeekB1M_EEB1Q_(&v3,v4,0);
  v20 = v29;
  if (v29) {
    v14 = (char (*)[16])v4;
    v21 = v5;
    v15 = v20 << 3;
    v9 = v28;
    v16 = v21;
    do {
      v18 = *v9;
      v17 = &v16[1];
      v10 = *v16;
      v6 = *(unsigned int *)(v18 + 0x528);
      v9 = v28;
      if (*(unsigned int *)(v18 + 0x10) & 1) goto label_10618193c;
      if (v6 <= v10) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v6,0x1099301d0);
      }
      v9 = (long *)(v18 + v10 * 8 + 0x530);
      v15 -= 8;
      v16 = v17;
    } while (v15);
  }
  *(unsigned __int128 *)v2 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic((char *)0x1091c1ef0,0x28,0x1099301e8);
  v6 = SUB168(*(unsigned __int128 *)v2,8);
  v9 = SUB168(*(unsigned __int128 *)v2,0);
  v10 = v11;
  v14 = v13;
  v18 = v19;
label_10618193c:
  if (((v10 < v6) && (v18 = v18 + v10 * 0x28, *(long *)(v18 + 0x530) == *(long *)*a1)) && (*(char *)(v18 + 0x538) == ((char *)*a1)[8])) {
    if (*(char *)(v18 + 0x538)) { // branch-flip
      if (*(long *)(v18 + 0x541) == *(long *)&a1[1][1] && *(long *)(v18 + 0x539) == *(long *)((long)*a1 + 9)) {
        v4[0] = NULL; // return-dupe
        __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB6_11BTreeNodeIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B14_INtB14_11CowBTreeMapB1G_B2k_B2D_E6inserts_0EB1K_(__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB15_11BTreeNodeIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB29_(v9),v21,v20,v4,a2);
        *(unsigned long *)&v2[8] = (unsigned long)v4[1];
        *(unsigned long *)v2 = (unsigned long)v4[0];
        return *(unsigned __int128 *)v2;
      }
    }
    else if ((*(long *)(v18 + 0x539) == *(long *)((long)*a1 + 9) && *(long *)(v18 + 0x541) == *(long *)&a1[1][1]) && *(int *)(v18 + 0x549) == *(int *)&a1[1][9]) {
      v4[0] = NULL;
      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB6_11BTreeNodeIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B14_INtB14_11CowBTreeMapB1G_B2k_B2D_E6inserts_0EB1K_(__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB15_11BTreeNodeIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB29_(v9),v21,v20,v4,a2);
      *(unsigned long *)&v2[8] = (unsigned long)v4[1];
      *(unsigned long *)v2 = (unsigned long)v4[0];
      return *(unsigned __int128 *)v2;
    }
  }
  *(unsigned __int128 *)v2 = a1[1];
  *v14 = *a1;
  v14[1] = *(unsigned __int128 *)v2;
  v30 = a2;
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_11BTreeNodeIdEINtB19_18CowBTreeMapSummaryB1L_ENtNtB7_9allocator12ArcAllocatorE6insertB1P_(&v3,v4);
  *(unsigned long *)&v1[8] = 0;
  *(unsigned long *)v1 = v7;
  return *(unsigned __int128 *)v1 << 0x40;
}
