// Generated c pseudocode; not original source.
// Address: 0x100979f48; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20split_at_fragment_idCs8hsSsqM5tuH_9delta_app(unsigned long a0,unsigned long *a1) // early-return x2, return-dupe x2
{
  unsigned long v1; // stack - 0x1f8 | stack - 0xb0 | x22
  char v2 [16]; // q1 | stack - 0x208 | stack - 0x217 | stack - 0x21f | stack - 0x220 | stack - 0x98 | w8
  char v3 [16]; // q0 | stack - 0x207 | stack - 0x20b | stack - 0x20f | stack - 0x210 | stack - 0x88
  char v4 [16]; // q1 | stack - 0x220 | stack - 0xa0 | stack - 0xa8
  unsigned long v5; // d0 | stack - 0x230 | stack - 0xb8 | x24 | x9
  unsigned long v6; // stack - 0x230 | stack - 0xb8 | x24 | x9
  unsigned long v7; // d0 | stack - 0x1f0
  char v8 [64]; // stack - 0x120
  unsigned long v9; // stack - 0x1f8 | stack - 0xb0 | x22
  unsigned int *v10; // x0
  unsigned long v11; // x23
  unsigned long v12; // q0 | stack - 0x228 | stack - 0xb0 | x8
  char v13; // stack - 0x220 | w8
  long v14; // stack - 0x21f | x8 | x9
  undefined7 v15; // stack - 0x217
  char v16; // stack - 0x210
  int v17; // stack - 0x20f | w12 | w13
  unsigned int v18; // stack - 0x20b
  undefined7 v19; // stack - 0x207
  unsigned long v20; // q0 | stack - 0x1e8
  char v21 [16]; // q1 | stack - 0x1e0
  char v22 [16]; // q0 | stack - 0x1d0
  char v23 [16]; // q0 | stack - 0xe0
  char v24 [16]; // q1 | stack - 0xd0
  unsigned long v25; // stack - 0xc0 | x8
  unsigned long v26; // stack - 0x1f8 | stack - 0x228 | stack - 0xb0 | x22 | x8
  unsigned long v27; // d0 | stack - 0x230 | stack - 0xa8
  unsigned long v28; // q0 | stack - 0x228 | stack - 0xa0
  char v29 [16]; // q0 | stack - 0x78 | stack - 0xe0
  char v30 [16]; // q1 | stack - 0x68 | stack - 0xd0
  unsigned long v31; // stack - 0x58 | stack - 0xc0 | x8
  
  v7 = *a1;
  v20 = a1[1];
  *(unsigned __int128 *)v21 = *(char (*)[16])&a1[2];
  *(unsigned __int128 *)v22 = *(char (*)[16])&a1[4];
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24fragment_id_at_or_beforeCs8hsSsqM5tuH_9delta_app(&v6,a0,&v7);
  if (v2[8] == '\x02')
    return 2;
  *(unsigned long *)&v4[8] = v28;
  *(unsigned long *)v4 = v27;
  v15 = (undefined7)(v28 >> 8);
  v14 = SUB168(*(unsigned __int128 *)v4,1);
  v13 = v27;
  v17 = SUB164(*(unsigned __int128 *)v2,1);
  v16 = SUB161(*(unsigned __int128 *)v2,0);
  v19 = SUB167(*(unsigned __int128 *)v2,9);
  v18 = SUB164(*(unsigned __int128 *)v2,5);
  v5 = v6;
  v12 = v26;
  if (v2[8] != *(char *)&a1[5])
    return 2;
  if (v26 != a1[1])
    return 2;
  if (v13 != *(char *)&a1[2])
    return 2;
  if (v27 & 1) { // branch-flip
    if (CONCAT17(v16,v15) == *(long *)((long)a1 + 0x19) && v14 == *(long *)((long)a1 + 0x11)) goto label_10097a028;
label_10097a044:
    if (CONCAT17(v16,v15) != *(long *)((long)a1 + 0x19) || v14 != *(long *)((long)a1 + 0x11))
      return 2;
  }
  else {
    if ((v14 == *(long *)((long)a1 + 0x11) && CONCAT17(v16,v15) == *(long *)((long)a1 + 0x19)) && v17 == *(int *)((long)a1 + 0x21)) {
label_10097a028:
      if (v6 == *a1)
        return 0;
      if (v27 & 1) goto label_10097a044;
    }
    if ((v14 != *(long *)((long)a1 + 0x11) || CONCAT17(v16,v15) != *(long *)((long)a1 + 0x19)) || v17 != *(int *)((long)a1 + 0x21))
      return 2;
  }
  v11 = *a1;
  v1 = v11 - v6;
  if (v11 < v6)
    return 2;
  v9 = v1;
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB12_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE10cursor_mutNtB10_6LengthECs8hsSsqM5tuH_9delta_app(&v7,a0);
  __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(&v7,&v5);
  v10 = (unsigned int *)__RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4itemCs8hsSsqM5tuH_9delta_app(&v7);
  if (!v10)
    return 2;
  if (v11 == v6)
    return 0;
  if ((!(*v10 & 1)) && (*(unsigned long *)&v10[2] <= v1))
    return 2;
  *(unsigned long *)&v2[1] = v14;
  v2[0] = v13;
  memcpy(&v2[9],&v15,7);
  v27 = v5;
  v28 = v12;
  *(unsigned int *)&v3[1] = v17;
  v3[0] = v16;
  *(unsigned int *)&v3[5] = v18;
  memcpy(&v3[9],&v19,7);
  __RNvXsr_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v8,v10);
  memcpy(&v29,&v23,0x10);
  memcpy(&v30,&v24,0x10);
  v31 = v25;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(&v7,1,a1,&v9);
  v6 = 0;
  v26 = v1;
  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(&v7,&v6,1);
  __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsAINtB6_10FragmentIdB15_Ej1_ECs8hsSsqM5tuH_9delta_app(a0,a1);
  return 1;
}
