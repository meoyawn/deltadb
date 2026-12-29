// Generated c pseudocode; not original source.
// Address: 0x10093fe14; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span17receiver_coverageNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(void *a0,unsigned long *a1,unsigned long *a2)
{
  char v1; // w23
  unsigned long v2; // stack - 0x750 | x9
  char v3 [16]; // stack - 0x70
  unsigned long v4; // d0 | stack - 0x510 | x8
  unsigned long v5; // q0 | stack - 0x508
  unsigned long v6 [64]; // stack - 0x738 | w8
  char v7 [16]; // d0 | q0 | stack - 0x530 | stack - 0x68 | x9
  char v8 [16]; // q1 | stack - 0x520
  char v9 [16]; // x1:x0 | x2
  unsigned long v10; // x1
  unsigned long v11; // x0 | x2
  long *v12; // x8
  unsigned long v13; // x0 | x8 | x9
  unsigned long v14; // x1 | x21
  long *v15; // stack - 0x748 | x10 | x8
  void *v16; // stack - 0x740 | x0 | x10 | x21
  char v17 [16]; // q1 | stack - 0x500 | w8
  char v18 [16]; // q0 | stack - 0x4f0 | w8
  char v19; // stack - 0x60 | w9
  undefined7 v20; // stack - 0x5f
  char v21; // stack - 0x58
  int v22; // stack - 0x4f | w8
  char v23; // stack - 0x48 | w8
  
  v2 = 0;
  v15 = ((long **)a0)[4];
  if (*(long *)((long)a0 + 8)) {
    if (!v15) {
      v2 = 0;
      v15 = (long *)((long)a0 + 8);
      goto label_10093fe68;
    }
    v11 = 0x10953aab0;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
    v10 = 6; // return-dupe
    *(unsigned long *)&v9[8] = v10; // return-dupe
    *(unsigned long *)v9 = v11;
    return *(unsigned __int128 *)v9;
  }
  v2 = 1;
  if (!v15)
    v2 = 2;
label_10093fe68:
  *(unsigned int *)&v6[0] = 0;
  v4 = *a1;
  v5 = a1[1];
  *(unsigned __int128 *)v17 = *(char (*)[16])&a1[2];
  *(unsigned __int128 *)v18 = *(char (*)[16])&a1[4];
  v16 = a0;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeCs8hsSsqM5tuH_9delta_app(v3,a0,&v2,&v4);
  if ((((v23 != '\x02') && ((unsigned int)v6[0])) && (v12 = *(long **)((long)v6 + ((unsigned long)(unsigned int)v6[0] * 4 + -1) * 2 * 4), *v12 == 1)) && (((v13 = *(unsigned long *)((long)v6 + (unsigned long)(unsigned int)v6[0] * 8 * 4), v13 < *(unsigned int *)&v12[0x43] && (*(char *)&v12[v13 * 0xd + 0x4b] == *(char *)&a1[5])) && ((v12[v13 * 0xd + 0x47] == a1[1] && (*(char *)&v12[v13 * 0xd + 0x48] == *(char *)&a1[2])))))) {
    if (*(char *)&v12[v13 * 0xd + 0x48]) { // branch-flip
      if (*(long *)((long)v12 + v13 * 0x68 + 0x249) == *(long *)((long)a1 + 0x19) && *(long *)((long)v12 + v13 * 0x68 + 0x241) == *(long *)((long)a1 + 0x11)) {
label_10093ff5c:
        v14 = v12[v13 * 0xd + 0x46];
        if (*(unsigned int *)&v12[v13 * 0xd + 0x44] & 1) // branch-flip
          v11 = 0;
        else {
          v11 = 1;
          if (CARRY8(v12[v13 * 0xd + 0x45],v14)) {
            v10 = 6;
            *(unsigned long *)&v9[8] = v10;
            *(unsigned long *)v9 = v11;
            return *(unsigned __int128 *)v9;
          }
        }
        v13 = *a1;
        if (__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v13,v14,v11) & 1) {
          v11 = 0;
          v10 = 1;
          *(unsigned long *)&v9[8] = v10;
          *(unsigned long *)v9 = v11;
          return *(unsigned __int128 *)v9;
        }
      }
    }
    else if ((*(long *)((long)v12 + v13 * 0x68 + 0x241) == *(long *)((long)a1 + 0x11) && *(long *)((long)v12 + v13 * 0x68 + 0x249) == *(long *)((long)a1 + 0x19)) && *(int *)((long)v12 + v13 * 0x68 + 0x251) == *(int *)((long)a1 + 0x21)) goto label_10093ff5c;
  }
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17fragment_ids_fromCs8hsSsqM5tuH_9delta_app(&v4,a0,a1);
  if (v4 != 0xffffffffffffffff) { // branch-flip
    if (*(unsigned int *)&v17[8]) {
      v12 = *(long **)&v7[(unsigned int)*(unsigned int *)&v17[8] * 0x48UL];
      if ((*v12 == 1) && (v13 = *(unsigned long *)&v7[(unsigned int)*(unsigned int *)&v17[8] * 0x48UL + -8], v13 < *(unsigned int *)&v12[0xe3])) {
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtB7_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1N_5delta7DeltaIdENtB5_11BTreeNodeIdEINtB16_18CowBTreeMapSummaryB1I_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v4);
        *(unsigned __int128 *)v7 = *(char (*)[16])&v12[v13 * 7 + 0xe6];
        v8._0_13_ = SUB1613(*(char (*)[16])&v12[v13 * 7 + 0xe8],0);
        v1 = *(char *)&v12[v13 * 7 + 0xea];
        v14 = v12[v13 * 7 + 0xe5];
label_100940080:
        v20 = SUB167(*(unsigned __int128 *)v7,9);
        v19 = SUB161(*(unsigned __int128 *)v7,8);
        v21 = (char)v8._0_13_;
        v22 = SUB134(v8._0_13_,9);
        if (((v1 == *(char *)&a1[5]) && (*(unsigned long *)v7 == a1[1])) && (v19 == *(char *)&a1[2])) {
          if (v19) { // branch-flip
            if (SUB138(v8._0_13_,1) == *(long *)((long)a1 + 0x19) && CONCAT17(v21,v20) == *(long *)((long)a1 + 0x11)) {
label_100940108:
              v13 = v14 - *a1;
              if (*a1 <= v14 && v13) {
                if (*a2 <= v13)
                  v13 = *a2;
                *a2 = v13;
              }
            }
          }
          else if ((CONCAT17(v21,v20) == *(long *)((long)a1 + 0x11) && SUB138(v8._0_13_,1) == *(long *)((long)a1 + 0x19)) && v22 == *(int *)((long)a1 + 0x21)) goto label_100940108;
        }
      }
    }
  }
  else if (*(unsigned int *)v18) {
    v12 = *(long **)&v8[(unsigned int)*(unsigned int *)v18 * 0x40UL];
    if ((*v12 == 1) && (v13 = *(unsigned long *)&v7[(unsigned int)*(unsigned int *)v18 * 0x40UL + 8], v13 < *(unsigned int *)&v12[0xc3])) {
      v14 = v12[v13 * 6 + 0xc4];
      *(unsigned __int128 *)v7 = *(char (*)[16])&v12[v13 * 6 + 0xc5];
      *(unsigned __int128 *)v8 = *(char (*)[16])&v12[v13 * 6 + 199];
      v1 = *(char *)&v12[v13 * 6 + 0xc9];
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionB13_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v5);
      if (v1 != '\x02') goto label_100940080;
    }
  }
  v10 = 0;
  v11 = 0;
  *(unsigned long *)&v9[8] = v10;
  *(unsigned long *)v9 = v11;
  return *(unsigned __int128 *)v9;
}
