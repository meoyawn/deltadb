// Generated c pseudocode; not original source.
// Address: 0x100924ea4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30join_distinct_merge_insertionsB1q_ECs8hsSsqM5tuH_9delta_app(void *a0,void *a1)
{
  char v1; // w9
  char v2 [24]; // stack - 0x2f0
  unsigned long v3; // stack - 0x170 | x9
  char v4 [16]; // q1 | stack - 0x1a0 | stack - 0x1d0
  unsigned long v5 [33]; // stack - 0x2d8 | w8
  long v6; // stack - 0x1a0 | x9
  long *v7; // x0 | x8
  unsigned long v8; // x9
  char v9 [16]; // q0 | stack - 0x190 | stack - 0x1c0
  long v10; // stack - 0x180 | stack - 0x1b0 | x8
  char v11; // stack - 0x198 | w9
  undefined7 v12; // stack - 0x197
  char v13; // stack - 0x190
  long v14; // stack - 0x18f | x11
  int v15; // stack - 0x187 | w13
  undefined3 v16; // stack - 0x183
  long v17; // stack - 0x180 | stack - 0x1b0 | w8 | x8
  long *v18; // stack - 0x168 | x1 | x8
  long v19; // stack - 0x160 | x10
  unsigned int v20; // stack - 0x158
  char v21; // stack - 0x140
  
  v18 = ((long **)a1)[0x22];
  if (*(long *)((long)a1 + 0xf8)) { // branch-flip
    if (v18)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v3 = 0;
    v18 = (long *)((long)a1 + 0xf8);
  }
  else {
    v3 = 1;
    if (!v18)
      v3 = 2;
  }
  v19 = (long)a1 + 0xf0;
  v20 = 0;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v3);
  memcpy(v2,&v3,0x120);
label_100924f1c:
  if (((!(unsigned int)v5[0]) || (v7 = *(long **)((long)v5 + ((unsigned long)(unsigned int)v5[0] * 2 + -1) * 2 * 4), *v7 != 1)) || (v8 = *(unsigned long *)((long)v5 + (unsigned long)(unsigned int)v5[0] * 4 * 4), *(unsigned int *)&v7[0xa3] <= v8))
    return;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v2);
  v10 = v7[v8 * 5 + 0xa8];
  *(unsigned __int128 *)v9 = *(char (*)[16])&v7[v8 * 5 + 0xa6];
  *(unsigned __int128 *)v4 = *(char (*)[16])&v7[v8 * 5 + 0xa4];
  v12 = SUB167(*(unsigned __int128 *)v4,9);
  v11 = SUB161(*(unsigned __int128 *)v4,8);
  v6 = SUB168(*(unsigned __int128 *)v4,0);
  v16 = SUB163(*(unsigned __int128 *)v9,0xd);
  v15 = SUB164(*(unsigned __int128 *)v9,9);
  v14 = SUB168(*(unsigned __int128 *)v9,1);
  v13 = SUB161(*(unsigned __int128 *)v9,0);
  v18 = (long *)(((long *)a0)[0x1e] + 0x10);
  v3 = 0;
  v21 = 2;
  v17 = v10;
  v7 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE12find_iterateKb0_NCNvB2_8contains0EB12_(0,&v3,&v6);
  if (!v7) goto label_100924f5c;
  v1 = *(char *)&v7[4];
  if ((v1 == '\x02') || ((char)v17 == '\x02')) goto label_100925048;
  if (((v1 == (char)v17) && (*v7 == v6)) && (*(char *)&v7[1] == v11)) {
    if (!*(char *)&v7[1]) {
      if (!((*(long *)((long)v7 + 9) == CONCAT17(v13,v12) && *(long *)((long)v7 + 0x11) == v14) && *(int *)((long)v7 + 0x19) == v15)) goto label_100924f5c;
      goto label_100924f1c;
    }
    if (!(*(long *)((long)v7 + 0x11) != v14 || *(long *)((long)v7 + 9) != CONCAT17(v13,v12))) goto label_100924f1c;
  }
label_100924f5c:
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE11insert_withCs8hsSsqM5tuH_9delta_app((long)a0 + 0xf0,v4,1);
  goto label_100924f1c;
label_100925048:
  if ((v1 == '\x02') && ((char)v17 == '\x02')) goto label_100924f1c;
  goto label_100924f5c;
}
