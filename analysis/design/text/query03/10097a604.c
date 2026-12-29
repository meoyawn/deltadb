// Generated c pseudocode; not original source.
// Address: 0x10097a604; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(void *a0,long *a1,long *a2) // early-return x2, return-dupe x2
{
  unsigned long v1; // stack - 0x558 | x8
  unsigned long v2; // stack - 0x338 | x8
  unsigned long v3 [24]; // stack - 0x118
  unsigned long v4 [61]; // stack - 0x520
  unsigned long v5 [17]; // stack - 0x300
  bool v6; // cy | tmpcy
  bool v7; // tmpzr | zr
  unsigned int v8; // w0 | w8
  unsigned long *v9; // x9
  unsigned long *v10; // x10 | x9
  unsigned long *v11; // x10
  unsigned long v12; // x11
  unsigned long v13; // x12
  long *v14; // x23 | x9
  long *v15; // stack - 0x330 | x23 | x24 | x9
  long v16; // x25 | x8
  unsigned __int128 v17; // x1:x0
  unsigned __int128 v18; // x1:x0
  long *v19; // stack - 0x550 | x23 | x24 | x9
  void *v20; // stack - 0x328 | stack - 0x548 | x0 | x20 | x23
  unsigned int v21; // stack - 0x540 | w8
  long *v22; // stack - 0x330 | x23 | x24 | x9
  void *v23; // stack - 0x328 | stack - 0x548 | x0 | x20 | x23
  unsigned int v24; // stack - 0x320 | stack - 0x540 | w8 | w9
  unsigned long v25; // stack - 0x278 | x8
  unsigned long v26; // stack - 0x58 | x8
  
  if (((*(char *)&a1[5] == *(char *)&a2[5]) && (a1[1] == a2[1])) && (*(char *)&a1[2] == *(char *)&a2[2])) {
    if (*(char *)&a1[2]) { // branch-flip
      if (*(long *)((long)a1 + 0x19) == *(long *)((long)a2 + 0x19) && *(long *)((long)a1 + 0x11) == *(long *)((long)a2 + 0x11)) {
label_10097a6a8:
        if (*a1 == *a2)
          return 0;
      }
    }
    else if ((*(long *)((long)a1 + 0x11) == *(long *)((long)a2 + 0x11) && *(long *)((long)a1 + 0x19) == *(long *)((long)a2 + 0x19)) && *(int *)((long)a1 + 0x21) == *(int *)((long)a2 + 0x21)) goto label_10097a6a8;
  }
  v14 = &((long *)a0)[1];
  v16 = *v14;
  v15 = ((long **)a0)[4];
  if (v16) { // branch-flip
    if (v15) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = 0;
    v19 = v14;
  }
  else {
    v1 = 1;
    if (!v15)
      v1 = 2;
    v19 = v15;
  }
  v21 = 0;
  v25 = 0;
  v20 = a0;
  v17 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18locate_fragment_idCs8hsSsqM5tuH_9delta_app(a0,a1,&v1,&v2);
  if (5 <= v25)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v25 * 0x30,8);
  if (!(SUB168(v17,0) & 1))
    return 0xfe;
  if (v16) { // branch-flip
    if (v15)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
    v2 = 0;
    v15 = v14;
  }
  else {
    v2 = 1;
    if (!v15)
      v2 = 2;
  }
  v24 = 0;
  v26 = 0;
  v22 = v15;
  v23 = a0;
  v18 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18locate_fragment_idCs8hsSsqM5tuH_9delta_app(a0,a2,&v2,v3);
  if (SUB168(v18,0) != 1) {
    if (v26 > 4) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v26 * 0x30,8);
      return 0xfe;
    }
    return 0xfe;
  }
  if (5 <= v26)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v26 * 0x30,8);
  if (v21 <= v24)
    v24 = v21;
  v16 = v24 + 1UL;
  v9 = v5;
  v10 = v4;
  do {
    v16 -= 1;
    if (!v16) {
      v6 = SUB168(v18,8) <= SUB168(v17,8);
      v7 = SUB168(v17,8) == SUB168(v18,8);
      goto label_10097a824;
    }
    v11 = &v10[4];
    v12 = *v10;
    v10 = &v9[4];
    v13 = *v9;
    v6 = v13 <= v12;
    v9 = v10;
    v10 = v11;
  } while (v12 == v13);
  v7 = 0;
label_10097a824:
  v8 = v6 && !v7;
  if (!v6)
    v8 = 0xffffffff;
  return v8;
}
