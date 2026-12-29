// Generated c pseudocode; not original source.
// Address: 0x10097cc1c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE32visible_fragment_ranges_in_rangeCs8hsSsqM5tuH_9delta_app(long *a0,long a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1; // x20 | x27 | x3 | x9
  long v2; // stack - 0x2b8 | x22
  long v3; // d0 | stack - 0x190 | x9
  char v4 [24]; // stack - 0x2b0
  unsigned long v5 [33]; // stack - 0x298 | w8
  long v6; // d0 | stack - 0x2c8 | x8
  long *v7; // x8 | x9
  unsigned long v8; // x9
  long v9; // stack - 0x2d0 | x9
  unsigned long v10; // x2 | x21 | x25 | x27 | x8 | x9
  unsigned long v11; // x27 | x9
  unsigned long v12; // x27 | x9
  long v13; // x28
  long v14; // q0 | stack - 0x2c0 | x9
  long v15; // stack - 0x2b8 | x22 | x8
  long *v16; // q0 | stack - 0x188 | x10 | x8
  char v17 [16]; // d0 | q0 | stack - 0x180 | x1 | x10
  long v18; // stack - 0x170 | x8 | x9
  
  v6 = 0;
  v14 = 8;
  v15 = 0;
  v16 = *(long **)(a1 + 0x20);
  if (*(long *)(a1 + 8)) { // branch-flip
    if (v16)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v3 = 0;
    v16 = (long *)(a1 + 8);
  }
  else {
    v3 = 1;
    if (!v16)
      v3 = 2;
  }
  *(unsigned int *)&v17[8] = 0;
  *(unsigned long *)v17 = a1;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v3);
  memcpy(v4,&v3,0x120);
  v11 = 0;
  do {
    while( true ) {
      do {
        if (((!(unsigned int)v5[0]) || (v7 = *(long **)((long)v5 + ((unsigned long)(unsigned int)v5[0] * 2 + -1) * 2 * 4), *v7 != 1)) || (v8 = *(unsigned long *)((long)v5 + (unsigned long)(unsigned int)v5[0] * 4 * 4), *(unsigned int *)&v7[0x43] <= v8)) goto label_10097cde0;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v4);
        v2 = v15;
        v10 = v7[v8 * 0xd + 0x4d];
        if ((unsigned long)v7[v8 * 0xd + 0x50] <= 1)
          v10 = v7[v8 * 0xd + 0x50];
      } while (v10);
      v10 = a2;
      if (*(unsigned int *)&v7[v8 * 0xd + 0x44] & 1) break;
      v12 = v11 + v7[v8 * 0xd + 0x45];
      if (CARRY8(v11,v7[v8 * 0xd + 0x45]))
        v12 = 0xffffffffffffffff;
      if (a2 <= v11)
        v10 = v11;
      v1 = a3;
      if (v12 <= a3)
        v1 = v12;
      v13 = v1 - v10;
      if (!(v1 < v10 || !v13)) goto label_10097cd5c;
label_10097cd2c:
      v11 = v12;
      if (a3 <= v12) goto label_10097cde0;
    }
    v12 = 0xffffffffffffffff;
    if (a2 <= v11)
      v10 = v11;
    v1 = a3;
    if (a3 == 0xffffffffffffffff)
      v1 = 0xffffffffffffffff;
    v13 = v1 - v10;
    if (!(v10 <= v1 && v13)) goto label_10097cd2c;
label_10097cd5c:
    v3 = v7[v8 * 0xd + 0x47];
    v16 = (long *)v7[v8 * 0xd + 0x48];
    *(unsigned __int128 *)v17 = *(char (*)[16])&v7[v8 * 0xd + 0x49];
    v18 = v7[v8 * 0xd + 0x4b];
    v9 = v7[v8 * 0xd + 0x46];
    if (v15 == v6)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v6);
    v7 = (long *)(v14 + v2 * 0x38);
    *v7 = v13;
    v7[1] = (v10 - v11) + v9;
    v7[2] = v3;
    v7[3] = (long)v16;
    v7[4] = *(unsigned long *)v17;
    v7[5] = *(unsigned long *)&v17[8];
    v7[6] = v18;
    v15 = v2 + 1;
    v11 = v12;
  } while (v12 < a3);
label_10097cde0:
  *a0 = v6;
  a0[1] = v14;
  a0[2] = v15;
  return;
}
