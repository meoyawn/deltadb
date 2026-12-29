// Generated c pseudocode; not original source.
// Address: 0x100945adc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan18insertion_overlapsNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(void *a0,long *a1,long a2)
{
  char v1; // w23
  unsigned long v2; // stack - 0x750 | x9
  char v3 [16]; // stack - 0x70
  long v4; // d0 | stack - 0x510 | x8
  long v5; // q0 | stack - 0x508
  unsigned long v6 [64]; // stack - 0x738 | w8
  char v7 [16]; // d0 | q0 | stack - 0x530 | stack - 0x68 | x9
  char v8 [16]; // q1 | stack - 0x520
  long *v9; // x8
  unsigned long v10; // x9
  unsigned long v11; // x21
  long *v12; // stack - 0x748 | x10 | x8
  void *v13; // stack - 0x740 | x0 | x10 | x21
  char v14 [16]; // q1 | stack - 0x500 | w8
  char v15 [16]; // q0 | stack - 0x4f0 | w8
  char v16; // stack - 0x60 | w9
  undefined7 v17; // stack - 0x5f
  char v18; // stack - 0x58
  int v19; // stack - 0x4f | w8
  char v20; // stack - 0x48 | w8
  
  v2 = 0;
  v12 = ((long **)a0)[4];
  if (*(long *)((long)a0 + 8)) { // branch-flip
    if (v12)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v2 = 0;
    v12 = (long *)((long)a0 + 8);
  }
  else {
    v2 = 1;
    if (!v12)
      v2 = 2;
  }
  *(unsigned int *)&v6[0] = 0;
  v4 = *a1;
  v5 = a1[1];
  *(unsigned __int128 *)v14 = *(char (*)[16])&a1[2];
  *(unsigned __int128 *)v15 = *(char (*)[16])&a1[4];
  v13 = a0;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeCs8hsSsqM5tuH_9delta_app(v3,a0,&v2,&v4);
  if ((((v20 != '\x02') && ((unsigned int)v6[0])) && (v9 = *(long **)((long)v6 + ((unsigned long)(unsigned int)v6[0] * 4 + -1) * 2 * 4), *v9 == 1)) && (((v10 = *(unsigned long *)((long)v6 + (unsigned long)(unsigned int)v6[0] * 8 * 4), v10 < *(unsigned int *)&v9[0x43] && (*(char *)&v9[v10 * 0xd + 0x4b] == *(char *)&a1[5])) && ((v9[v10 * 0xd + 0x47] == a1[1] && (*(char *)&v9[v10 * 0xd + 0x48] == *(char *)&a1[2])))))) {
    if (*(char *)&v9[v10 * 0xd + 0x48]) { // branch-flip
      if (*(long *)((long)v9 + v10 * 0x68 + 0x249) == *(long *)((long)a1 + 0x19) && *(long *)((long)v9 + v10 * 0x68 + 0x241) == *(long *)((long)a1 + 0x11)) {
label_100945c24:
        if ((*(unsigned int *)&v9[v10 * 0xd + 0x44] & 1) || ((unsigned long)(*a1 - v9[v10 * 0xd + 0x46]) < (unsigned long)v9[v10 * 0xd + 0x45]))
          return 1;
      }
    }
    else if ((*(long *)((long)v9 + v10 * 0x68 + 0x241) == *(long *)((long)a1 + 0x11) && *(long *)((long)v9 + v10 * 0x68 + 0x249) == *(long *)((long)a1 + 0x19)) && *(int *)((long)v9 + v10 * 0x68 + 0x251) == *(int *)((long)a1 + 0x21)) goto label_100945c24;
  }
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17fragment_ids_fromCs8hsSsqM5tuH_9delta_app(&v4,a0,a1);
  if (v4 != -1) { // branch-flip
    if (!*(unsigned int *)&v14[8])
      return 0;
    v9 = *(long **)&v7[(unsigned int)*(unsigned int *)&v14[8] * 0x48UL];
    if (*v9 != 1)
      return 0;
    v10 = *(unsigned long *)&v7[(unsigned int)*(unsigned int *)&v14[8] * 0x48UL + -8];
    if (*(unsigned int *)&v9[0xe3] <= v10)
      return 0;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtB7_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1N_5delta7DeltaIdENtB5_11BTreeNodeIdEINtB16_18CowBTreeMapSummaryB1I_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v4);
    *(unsigned __int128 *)v7 = *(char (*)[16])&v9[v10 * 7 + 0xe6];
    v8._0_13_ = SUB1613(*(char (*)[16])&v9[v10 * 7 + 0xe8],0);
    v1 = *(char *)&v9[v10 * 7 + 0xea];
    v11 = v9[v10 * 7 + 0xe5];
  }
  else {
    if (!*(unsigned int *)v15)
      return 0;
    v9 = *(long **)&v8[(unsigned int)*(unsigned int *)v15 * 0x40UL];
    if (*v9 != 1)
      return 0;
    v10 = *(unsigned long *)&v7[(unsigned int)*(unsigned int *)v15 * 0x40UL + 8];
    if (*(unsigned int *)&v9[0xc3] <= v10)
      return 0;
    v11 = v9[v10 * 6 + 0xc4];
    *(unsigned __int128 *)v7 = *(char (*)[16])&v9[v10 * 6 + 0xc5];
    *(unsigned __int128 *)v8 = *(char (*)[16])&v9[v10 * 6 + 199];
    v1 = *(char *)&v9[v10 * 6 + 0xc9];
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionB13_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v5);
    if (v1 == '\x02')
      return 0;
  }
  v17 = SUB167(*(unsigned __int128 *)v7,9);
  v16 = SUB161(*(unsigned __int128 *)v7,8);
  v18 = (char)v8._0_13_;
  v19 = SUB134(v8._0_13_,9);
  if (((v1 == *(char *)&a1[5]) && (*(unsigned long *)v7 == a1[1])) && (v16 == *(char *)&a1[2])) {
    if (v16) { // branch-flip
      if (SUB138(v8._0_13_,1) == *(long *)((long)a1 + 0x19) && CONCAT17(v18,v17) == *(long *)((long)a1 + 0x11))
        return v11 < (unsigned long)(*a1 + a2);
    }
    else if ((CONCAT17(v18,v17) == *(long *)((long)a1 + 0x11) && SUB138(v8._0_13_,1) == *(long *)((long)a1 + 0x19)) && v19 == *(int *)((long)a1 + 0x21)) {
      return v11 < (unsigned long)(*a1 + a2);
    }
  }
  return 0;
}
