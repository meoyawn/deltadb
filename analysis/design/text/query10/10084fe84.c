// Generated c pseudocode; not original source.
// Address: 0x10084fe84; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMNtB14_14content_spliceINtB14_13FragmentIndexB1R_B2e_E20delete_content_range0ECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1,long a2,unsigned long a3,unsigned long a4,unsigned long *a5)
{
  unsigned long v1; // x23
  unsigned long v2; // x21
  char v3 [16]; // q1 | stack - 0x70 | stack - 0x97 | stack - 0x98 | stack - 0x9f | stack - 0xa0
  char v4 [16]; // q0 | stack - 0x60 | stack - 0x87 | stack - 0x8b | stack - 0x8f | stack - 0x90
  long v5; // d0 | stack - 0xe0 | x9
  unsigned long v6; // d0 | stack - 0x80 | stack - 0xb0
  long v7; // d0 | stack - 0x90 | x0 | x25
  unsigned long v8; // d1 | stack - 0xa0 | x1 | x10 | x8
  unsigned long v9; // x1 | x8 | x9
  unsigned long v10; // x1
  unsigned long v11; // x1
  unsigned long v12; // x1
  unsigned int v13; // w1 | w9
  unsigned long v14; // x9
  unsigned long *v15; // x10
  unsigned long *v16; // x10
  unsigned long v17; // x20
  char v18 [16]; // q0 | q1 | stack - 0xc0 | stack - 0xd0
  long v19; // q0 | stack - 0xd8 | x9
  char v20; // stack - 0xd0 | w9
  long v21; // stack - 0xcf | x10 | x9
  undefined7 v22; // stack - 0xc7
  char v23; // stack - 0xc0
  int v24; // stack - 0xbf | w13
  unsigned int v25; // stack - 0xbb | w9
  undefined7 v26; // stack - 0xb7
  char v27 [16]; // d0 | q0 | stack - 0xb0 | x8
  char v28; // stack - 0xa0 | w8
  undefined7 v29; // stack - 0x9f
  char v30; // stack - 0x98
  undefined7 v31; // stack - 0x97
  char v32; // stack - 0x90
  int v33; // stack - 0x8f | w12
  unsigned int v34; // stack - 0x88 | stack - 0x8b | w8
  undefined7 v35; // stack - 0x87
  unsigned long v36; // q0 | stack - 0x78 | stack - 0xa8
  
  if (a2) { // branch-flip
    if (*a0 != 1) { // branch-flip
      v8 = *(unsigned int *)&a0[0x43];
      v17 = *a1;
      if (v8 <= v17) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v8,0x109536d50); // return-dupe
        v9 = v12;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v9,0x109536d98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v7 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(&a0[v17 + 0x44]);
      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMNtB14_14content_spliceINtB14_13FragmentIndexB1R_B2e_E20delete_content_range0ECs8hsSsqM5tuH_9delta_app(v7,&a1[1],a2 + -1,a3,a4,a5);
      if (*(unsigned int *)(v7 + 0x10)) { // branch-flip
        v13 = 0;
        v8 = 0;
        v15 = (unsigned long *)(v7 + 0x18);
        do {
          v16 = &v15[2];
          v13 |= (unsigned int)*v15;
          v8 = v15[1] + v8;
          v15 = v16;
        } while (v16 != &((unsigned long *)(v7 + 0x18))[*(unsigned int *)(v7 + 0x10) * 2UL]);
        v14 = v13 & 1UL;
        v13 = *(unsigned int *)&a0[2];
      }
      else {
        v8 = 0;
        v14 = 0;
        v13 = *(unsigned int *)&a0[2];
      }
      if (v17 < v13) goto label_1008500b0;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,(unsigned long)v13,0x109536d68);
label_100850014:
      if ((CONCAT17(v30,v29) == v21 && CONCAT17(v32,v31) == CONCAT17(v23,v22)) && v33 == v24) {
label_10085003c:
        if (*(unsigned long *)v27 == v5) goto label_100850084;
      }
label_10085004c:
      v1 = *a5;
      v2 = a5[1];
      __RNvMsh_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_16ParentTrackerMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1d_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE18remove_item_parentCs8hsSsqM5tuH_9delta_app(v1,v2,&v5);
      memcpy(&v3[1],&v29,7);
      v3[0] = v28;
      v3[8] = v30;
      memcpy(&v3[9],&v31,7);
      v6 = *(unsigned long *)v27;
      v36 = *(unsigned long *)&v27[8];
      *(unsigned int *)&v4[1] = v33;
      v4[0] = v32;
      *(unsigned int *)&v4[5] = v34;
      memcpy(&v4[9],&v35,7);
      __RNvMsh_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_16ParentTrackerMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1d_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE18insert_item_parentCs8hsSsqM5tuH_9delta_app(v1,v2,&v6,a0[1]);
    }
    else {
      v8 = *(unsigned int *)&a0[0x43];
      v17 = *a1;
      if (v8 <= v17) goto label_1008500e0;
      a1 = (unsigned long *)&a0[v17 * 0xd + 0x44];
      if (a5) {
        v5 = a0[v17 * 0xd + 0x46];
        v19 = a0[v17 * 0xd + 0x47];
        v18 = *(char (*)[16])&a0[v17 * 0xd + 0x48];
        v22 = SUB167(v18,9);
        v21 = SUB168(v18,1);
        v20 = SUB161(v18,0);
        v18 = *(char (*)[16])&a0[v17 * 0xd + 0x4a];
        v26 = SUB167(v18,9);
        v25 = SUB164(v18,5);
        v24 = SUB164(v18,1);
        v23 = SUB161(v18,0);
        __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(a1,a3);
        v8 = a0[v17 * 0xd + 0x48];
        v7 = a0[v17 * 0xd + 0x4a];
        v29 = (undefined7)(v8 >> 8);
        v28 = v8;
        v31 = (undefined7)((unsigned long)a0[v17 * 0xd + 0x49] >> 8);
        v30 = (char)a0[v17 * 0xd + 0x49];
        v34._0_3_ = (undefined3)((unsigned long)v7 >> 0x28);
        v33 = (unsigned long)v7 >> 8;
        v32 = (char)v7;
        v35 = (undefined7)((unsigned long)a0[v17 * 0xd + 0x4b] >> 8);
        ((char *)&v34)[3] = (char)a0[v17 * 0xd + 0x4b];
        *(unsigned __int128 *)v27 = *(char (*)[16])&a0[v17 * 0xd + 0x46];
        if (((((char *)&v34)[3] == ((char *)&v25)[3]) && (*(unsigned long *)&v27[8] == v19)) && (v28 == v20)) {
          if (!(v8 & 1)) goto label_100850014;
          if (CONCAT17(v32,v31) == CONCAT17(v23,v22) && CONCAT17(v30,v29) == v21) goto label_10085003c;
        }
        goto label_10085004c;
      }
      __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(a1,a3);
    }
label_100850084:
    v9 = a1[9];
    if (a1[0xc] <= 1)
      v9 = a1[0xc];
    v14 = *a1;
    v8 = a1[1];
    if (v9) {
      v8 = 0;
      v14 = 0;
    }
    v9 = *(unsigned int *)&a0[2];
    if (v17 < v9) {
label_1008500b0:
      a0[v17 * 2 + 3] = v14;
      a0[v17 * 2 + 4] = v8;
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109536d38);
    v8 = v10;
label_1008500e0:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v8,0x109536d80);
    v8 = v11;
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v8,0x109536d50);
    v9 = v12;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v9,0x109536d98);
}
