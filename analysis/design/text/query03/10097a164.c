// Generated c pseudocode; not original source.
// Address: 0x10097a164; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansCs8hsSsqM5tuH_9delta_app(long *a0,void *a1,long *a2,unsigned long a3,unsigned long a4) // return-dupe x5
{
  unsigned long v1; // x11 | x9
  long v2; // stack - 0xa8 | x24
  long *v3; // stack - 0x2e0 | x2 | x21
  long v4; // stack - 0x2d8 | x9
  long v5; // d0 | stack - 0xb8 | x8
  unsigned long v6 [65]; // stack - 0x2c0 | w8
  long *v7; // stack - 0x2d0 | x10 | x8
  bool v8; // cy | tmpcy
  unsigned long v9; // x10 | x11 | x20 | x26 | x4 | x8
  long *v10; // x8 | x9
  unsigned long v11; // x10
  unsigned long v12; // x10
  unsigned long v13; // x27
  void *v14; // stack - 0x2c8 | x1 | x10
  long v15; // q0 | stack - 0xb0 | x8
  long v16; // stack - 0xa8 | x24 | x8
  char v17 [16]; // q0 | stack - 0xa0
  char v18 [16]; // d1 | q1 | stack - 0x90
  long v19; // stack - 0x80 | x8 | x9
  
  if (!a3 && !a4) {
    *a0 = 0;
    a0[1] = 8;
    a0[2] = 0;
    return;
  }
  v7 = ((long **)a1)[4];
  v3 = a2; // branch-flip
  if (*(long *)((long)a1 + 8)) {
    if (v7)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v4 = 0;
    v7 = (long *)((long)a1 + 8);
  }
  else {
    v4 = 1;
    if (!v7)
      v4 = 2;
  }
  *(unsigned int *)&v6[0] = 0;
  v14 = a1;
  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(&v4,&v3,1);
  v5 = 0;
  v15 = 8;
  v16 = 0;
  if (!(unsigned int)v6[0]) {
    *a0 = -1;
    return;
  }
  do {
    v2 = v16;
    v9 = (unsigned long)(unsigned int)v6[0];
    v10 = *(long **)((long)v6 + (v9 * 4 + -1) * 2 * 4);
    if ((*v10 != 1) || (v11 = *(unsigned long *)((long)v6 + v9 * 8 * 4), *(unsigned int *)&v10[0x43] <= v11)) break;
    v1 = v10[v11 * 0xd + 0x4d];
    if ((unsigned long)v10[v11 * 0xd + 0x50] <= 1)
      v1 = v10[v11 * 0xd + 0x50];
    if (v1) goto label_10097a21c;
    if (((&v4)[v9 * 4] == 1) || (v1 = (long)a2 - (long)(&v7)[v9 * 4], a2 < (&v7)[v9 * 4])) {
label_10097a374:
      *a0 = -1;
      if (!v5)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v5 << 6,8); // return-dupe
      return;
    }
    v9 = a4; // branch-flip
    if (*(unsigned int *)&v10[v11 * 0xd + 0x44] & 1) {
      v13 = a3 != 0;
      if (v13 || a4) {
label_10097a2cc:
        v12 = v10[v11 * 0xd + 0x46];
        if (CARRY8(v12,v1)) goto label_10097a374;
        *(unsigned __int128 *)v17 = *(char (*)[16])&v10[v11 * 0xd + 0x47];
        *(unsigned __int128 *)v18 = *(char (*)[16])&v10[v11 * 0xd + 0x49];
        v19 = v10[v11 * 0xd + 0x4b];
        if (v16 == v5)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v5);
        v10 = (long *)(v15 + v2 * 0x40);
        *v10 = v12 + v1;
        *(char (*)[16])&v10[1] = *(unsigned __int128 *)v17;
        v10[3] = *(unsigned long *)v18;
        v10[4] = *(unsigned long *)&v18[8];
        v10[5] = v19;
        v10[6] = v13;
        v10[7] = v9;
        v16 = v2 + 1;
        if ((int)v13) goto label_10097a394;
      }
    }
    else {
      v12 = v10[v11 * 0xd + 0x45] - v1;
      if ((unsigned long)v10[v11 * 0xd + 0x45] < v1) goto label_10097a374;
      v13 = 0;
      v9 = v12;
      if (a4 <= v12)
        v9 = a4;
      if (a3)
        v9 = v12;
      if (v9) goto label_10097a2cc;
    }
    v8 = CARRY8(v9,(unsigned long)a2);
    a2 = (long *)(v9 + (long)a2);
    if (v8) goto label_10097a374;
    if (a3 & 1) // branch-flip
      a3 = 1;
    else {
      v8 = a4 < v9;
      a4 -= v9;
      if (v8) goto label_10097a374;
      if (!a4) {
label_10097a394:
        *a0 = v5;
        a0[1] = v15;
        a0[2] = v16;
        return;
      }
      a3 = 0;
    }
label_10097a21c:
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v4);
  } while ((unsigned int)v6[0]);
  *a0 = -1;
  if (!v5)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v5 << 6,8);
  return;
}
