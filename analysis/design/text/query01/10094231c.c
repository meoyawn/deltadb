// Generated c pseudocode; not original source.
// Address: 0x10094231c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan15parent_observedNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(void *a0,char (*a1)[16]) // return-dupe, return-dupe x3
{
  unsigned int v1; // stack - 0x477 | w11 | w12
  unsigned char v2; // w21
  unsigned long v3; // stack - 0x490
  unsigned long v4; // stack - 0x370 | x10 | x9
  char v5; // stack - 0x480
  unsigned long v6 [97]; // stack - 0x358 | w8
  unsigned int v7; // stack - 0x478 | w8
  unsigned long v8; // stack - 0x487 | x22 | x8
  long *v9; // stack - 0x368 | x20 | x8 | x9
  unsigned long v10; // x8 | x9
  unsigned long v11; // stack - 0x47f | x10 | x19 | x9
  long v12; // x21
  char v13 [16]; // q0 | stack - 0x490
  char v14 [16]; // q1 | stack - 0x480
  char v15; // stack - 0x488
  undefined7 v16; // stack - 0x487
  undefined7 v17; // stack - 0x47f
  unsigned int v18; // stack - 0x474
  long *v19; // stack - 0x368 | x20 | x8 | x9
  long *v20; // stack - 0x360 | x10 | x22
  
  v3 = 0;
  v2 = ((unsigned char *)*a1)[8];
  if (v2 == 2)
    return 1;
  v9 = ((long **)a0)[0x18];
  if (*(long *)((long)a0 + 0xa8)) { // branch-flip
    if (v9) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v4 = 0;
    v9 = (long *)((long)a0 + 0xa8);
  }
  else {
    v4 = 1;
    if (!v9)
      v4 = 2;
  }
  *(unsigned int *)&v6[0] = 0;
  v13 = *a1;
  v14 = a1[1];
  v16 = SUB167(v13,9);
  v15 = SUB161(v13,8);
  v3 = SUB168(v13,0);
  v18 = SUB164(v14,0xc);
  v7 = SUB164(v14,8);
  v17 = SUB167(v14,1);
  v5 = SUB161(v14,0);
  v19 = v9;
  v20 = (long *)((long)a0 + 0xa0);
  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB18_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE12seek_forwardB1P_ECs8hsSsqM5tuH_9delta_app(&v4,&v3,0);
  if ((unsigned int)v6[0]) {
    v9 = *(long **)((long)v6 + ((unsigned long)(unsigned int)v6[0] * 6 + -1) * 2 * 4);
    if ((*v9 == 1) && (v10 = *(unsigned long *)((long)v6 + (unsigned long)(unsigned int)v6[0] * 0xc * 4), v10 < *(unsigned int *)&v9[0x83])) {
      v8 = *(long *)((long)v9 + v10 * 0x20 + 0x429);
      v11 = *(long *)((long)v9 + v10 * 0x20 + 0x431);
      v1 = *(int *)((long)v9 + v10 * 0x20 + 0x439);
      v18._1_3_ = (undefined3)((unsigned int)*(unsigned int *)((long)v9 + v10 * 0x20 + 0x43c) >> 8);
      *(char *)&v18 = (char)(v1 >> 0x18);
      *(char *)&v7 = (char)(v11 >> 0x38);
      v7 = CONCAT31((undefined3)v1,(char)v7);
      v17 = (undefined7)v11;
      v5 = (char)(v8 >> 0x38);
      v16 = (undefined7)v8;
      if (v9[v10 * 4 + 0x84] == *(long *)*a1 && (*(unsigned char *)&v9[v10 * 4 + 0x85] & 1) == v2) {
        if (*(unsigned char *)&v9[v10 * 4 + 0x85] & 1) { // branch-flip
          if (v11 == *(long *)&a1[1][1] && v8 == *(long *)((long)*a1 + 9))
            return 1;
        }
        else if ((v8 == *(long *)((long)*a1 + 9) && v11 == *(long *)&a1[1][1]) && v1 == *(int *)&a1[1][9])
          return 1;
      }
    }
  }
  if (*(int *)(*(long *)((long)a0 + 0xa0) + 0x428))
    return 0;
  v9 = ((long **)a0)[0x13];
  if (*(long *)((long)a0 + 0x80)) { // branch-flip
    if (v9)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
    v4 = 0;
    v9 = (long *)((long)a0 + 0x80);
  }
  else {
    v4 = 1;
    if (!v9)
      v4 = 2;
  }
  v20 = &((long *)a0)[0xf];
  *(unsigned int *)&v6[0] = 0;
  v19 = v9;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v4);
  memcpy(&v3,&v4,0x120);
  v10 = v7;
  if (!v7)
    return 0;
  v8 = *(long *)*a1;
  if (!(v2 & 1)) {
    while( true ) {
      v9 = *(long **)&(&v5)[v10 * 0x10];
      if (*v9 != 1)
        return 0;
      v10 = *(unsigned long *)&(&v7)[v10 * 4];
      if (*(unsigned int *)&v9[0x263] <= v10) break;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v3);
      if (((v9[v10 * 0x13 + 0x264] == v8) && (!(*(unsigned char *)&v9[v10 * 0x13 + 0x265] & 1))) && ((*(long *)((long)v9 + v10 * 0x98 + 0x1329) == *(long *)((long)*a1 + 9) && *(long *)((long)v9 + v10 * 0x98 + 0x1331) == *(long *)&a1[1][1]) && *(int *)((long)v9 + v10 * 0x98 + 0x1339) == *(int *)&a1[1][9]))
        return 1;
      v10 = v7;
      if (!v7)
        return 0;
    }
    return 0;
  }
  v12 = *(long *)&a1[1][1];
  v11 = *(long *)((long)*a1 + 9);
  while( true ) {
    v9 = *(long **)&(&v5)[v10 * 0x10];
    if (*v9 != 1)
      return 0;
    v10 = *(unsigned long *)&(&v7)[v10 * 4];
    if (*(unsigned int *)&v9[0x263] <= v10) break;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v3);
    if (((v9[v10 * 0x13 + 0x264] == v8) && (*(char *)&v9[v10 * 0x13 + 0x265])) && (*(long *)((long)v9 + v10 * 0x98 + 0x1331) == v12 && *(long *)((long)v9 + v10 * 0x98 + 0x1329) == v11))
      return 1;
    v10 = v7;
    if (!v7)
      return 0;
  }
  return 0;
}
