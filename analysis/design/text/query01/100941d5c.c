// Generated c pseudocode; not original source.
// Address: 0x100941d5c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan13visible_spansNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(long *a0,void *a1,long *a2,long *a3) // return-dupe x2
{
  long *v1; // stack - 0x2e8 | x2 | x21 | x25 | x28
  long *v2; // stack - 0x2e0 | x20 | x3 | x8
  long *v3; // stack - 0x2e0 | x20 | x3 | x8
  long v4; // x27
  long v5; // stack - 0x2c8 | x22
  unsigned long v6; // stack - 0x2c0 | x9
  long *v7; // stack - 0x2e8 | x2 | x21
  long v8; // d0 | stack - 0x2d8 | x8
  unsigned long v9 [65]; // stack - 0x2a8 | w8
  long *v10; // stack - 0x2b8 | x10 | x8
  unsigned long v11; // x11 | x12 | x8
  long *v12; // x8 | x9
  unsigned long v13; // x10
  long v14; // x23
  long v15; // x26
  long *v16; // x28
  long *v17; // stack - 0x2e0 | x20 | x3
  long v18; // q0 | stack - 0x2d0 | x9
  long v19; // stack - 0x2c8 | x22 | x8
  void *v20; // stack - 0x2b0 | x1 | x10
  char v21 [16]; // q0 | stack - 0xa0
  char v22 [16]; // d1 | q1 | stack - 0x90
  long v23; // stack - 0x80 | x8
  
  v8 = 0;
  v18 = 8;
  v19 = 0;
  if (a2 < a3) {
    v10 = ((long **)a1)[4];
    v7 = a2; // branch-flip
    v17 = a3;
    if (*(long *)((long)a1 + 8)) {
      if (v10)
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v6 = 0;
      v10 = (long *)((long)a1 + 8);
    }
    else {
      v6 = 1;
      if (!v10)
        v6 = 2;
    }
    *(unsigned int *)&v9[0] = 0;
    v20 = a1;
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(&v6,&v7,1);
    if ((unsigned int)v9[0]) { // branch-flip
      v14 = 0;
      do {
        v5 = v19;
        v11 = (unsigned long)(unsigned int)v9[0];
        v12 = *(long **)((long)v9 + (v11 * 4 + -1) * 2 * 4);
        if ((*v12 != 1) || (v13 = *(unsigned long *)((long)v9 + v11 * 8 * 4), *(unsigned int *)&v12[0x43] <= v13)) break;
        if (*(unsigned int *)&(&v6)[v11 * 4] & 1) goto label_100941f54;
        v16 = (&v10)[v11 * 4];
        if (a3 <= v16) break;
        v11 = v12[v13 * 0xd + 0x4d];
        if ((unsigned long)v12[v13 * 0xd + 0x50] <= 1)
          v11 = v12[v13 * 0xd + 0x50];
        if (!v11) {
          v1 = v16;
          if (v16 <= a2)
            v1 = a2;
          if (v13 < *(unsigned int *)&v12[2]) {
            v2 = a3;
            if ((long *)(v12[v13 * 2 + 4] + (long)v16) <= a3)
              v2 = (long *)(v12[v13 * 2 + 4] + (long)v16);
            v3 = a3;
            if (!(v12[v13 * 2 + 3] & 1U))
              v3 = v2;
            v4 = (long)v3 - (long)v1;
            if (v1 <= v3 && v4) {
              *(unsigned __int128 *)v21 = *(char (*)[16])&v12[v13 * 0xd + 0x47];
              *(unsigned __int128 *)v22 = *(char (*)[16])&v12[v13 * 0xd + 0x49];
              v23 = v12[v13 * 0xd + 0x4b];
              v15 = v12[v13 * 0xd + 0x46];
              if (v19 == v8)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v8);
              v12 = (long *)(v18 + v5 * 0x38);
              *v12 = v4;
              v12[1] = (long)v1 + (v15 - (long)v16);
              *(char (*)[16])&v12[2] = *(unsigned __int128 *)v21;
              v12[4] = *(unsigned long *)v22;
              v12[5] = *(unsigned long *)&v22[8];
              v12[6] = v23;
              v19 = v5 + 1;
              v14 = v4 + v14;
            }
          }
        }
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v6);
      } while ((unsigned int)v9[0]);
    }
    else {
      v14 = 0;
    }
    if (v14 != (long)a3 - (long)a2) {
label_100941f54:
      *(char *)&a0[1] = 0;
      *a0 = -1;
      if (v8) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v8 * 0x38,8);
        return;
      }
      return;
    }
  }
  *a0 = v8;
  a0[1] = v18;
  a0[2] = v19;
  return;
}
