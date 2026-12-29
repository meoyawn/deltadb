// Generated c pseudocode; not original source.
// Address: 0x100850684; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B14_INtB14_20WorktreeFragmentJoinB2e_B2e_B2e_E23apply_deferred_undeletes0_0ECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1,long a2,unsigned long *a3,unsigned long *a4)
{
  unsigned long *v1; // x8
  unsigned long v2; // x21
  unsigned long v3; // x22
  long v4; // d0 | stack - 0xe0 | x9
  unsigned long v5; // d0 | stack - 0x80
  long v6; // d0 | stack - 0x90 | stack - 0xc0 | x0 | x24
  unsigned long v7; // d1 | stack - 0xa0 | x1 | x10 | x8
  unsigned long v8; // x1 | x8 | x9
  unsigned long v9; // x1
  unsigned long v10; // x1
  unsigned long v11; // x1
  unsigned int v12; // w1 | w9
  unsigned long v13; // x9
  unsigned long *v14; // x10
  unsigned long *v15; // x10
  unsigned long v16; // x20
  long v17; // q0 | stack - 0xd8 | x9
  char v18; // stack - 0xd0 | w9
  undefined7 v19; // stack - 0xcf
  char v20; // stack - 0xc8
  undefined7 v21; // stack - 0xc7
  char v22; // stack - 0xc0
  int v23; // stack - 0xbf | w13
  undefined3 v24; // stack - 0xbb
  long v25; // q0 | stack - 0xb8 | w9
  char v26 [16]; // q0 | stack - 0xb0 | x8
  char v27; // stack - 0xa0 | w8
  undefined7 v28; // stack - 0x9f
  char v29; // stack - 0x98
  undefined7 v30; // stack - 0x97
  char v31; // stack - 0x90
  int v32; // stack - 0x8f | w12
  undefined3 v33; // stack - 0x8b
  long v34; // q0 | stack - 0x88 | w8
  unsigned long v35; // q0 | stack - 0x78
  char v36 [16]; // q1 | stack - 0x70
  char v37 [16]; // q0 | stack - 0x60
  
  if (a2) { // branch-flip
    if (*a0 != 1) { // branch-flip
      v7 = *(unsigned int *)&a0[0x43];
      v16 = *a1;
      if (v7 <= v16) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v7,0x109536d50); // return-dupe
        v8 = v11;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v8,0x109536d98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v6 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(&a0[v16 + 0x44]);
      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B14_INtB14_20WorktreeFragmentJoinB2e_B2e_B2e_E23apply_deferred_undeletes0_0ECs8hsSsqM5tuH_9delta_app(v6,&a1[1],a2 + -1,a3,a4);
      if (*(unsigned int *)(v6 + 0x10)) { // branch-flip
        v12 = 0;
        v7 = 0;
        v14 = (unsigned long *)(v6 + 0x18);
        do {
          v15 = &v14[2];
          v12 |= (unsigned int)*v14;
          v7 = v14[1] + v7;
          v14 = v15;
        } while (v15 != &((unsigned long *)(v6 + 0x18))[*(unsigned int *)(v6 + 0x10) * 2UL]);
        v13 = v12 & 1UL;
        v12 = *(unsigned int *)&a0[2];
      }
      else {
        v7 = 0;
        v13 = 0;
        v12 = *(unsigned int *)&a0[2];
      }
      if (v16 < v12) goto label_1008508e8;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,(unsigned long)v12,0x109536d68);
label_10085084c:
      if ((CONCAT17(v29,v28) == CONCAT17(v20,v19) && CONCAT17(v31,v30) == CONCAT17(v22,v21)) && v32 == v23) {
label_100850874:
        if (*(unsigned long *)v26 == v4) goto label_1008508bc;
      }
label_100850884:
      v2 = *a4;
      v3 = a4[1];
      __RNvMsh_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_16ParentTrackerMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1d_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE18remove_item_parentCs8hsSsqM5tuH_9delta_app(v2,v3,&v4);
      v5 = a3[2];
      v35 = a3[3];
      *(unsigned __int128 *)v36 = *(char (*)[16])&a3[4];
      *(unsigned __int128 *)v37 = *(char (*)[16])&a3[6];
      __RNvMsh_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_16ParentTrackerMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1d_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE18insert_item_parentCs8hsSsqM5tuH_9delta_app(v2,v3,&v5,a0[1]);
    }
    else {
      v7 = *(unsigned int *)&a0[0x43];
      v16 = *a1;
      if (v7 <= v16) goto label_100850918;
      a3 = (unsigned long *)&a0[v16 * 0xd + 0x44];
      if (a4) {
        v4 = a0[v16 * 0xd + 0x46];
        v17 = a0[v16 * 0xd + 0x47];
        v19 = (undefined7)((unsigned long)a0[v16 * 0xd + 0x48] >> 8);
        v18 = a0[v16 * 0xd + 0x48];
        v21 = (undefined7)((unsigned long)a0[v16 * 0xd + 0x49] >> 8);
        v20 = (char)a0[v16 * 0xd + 0x49];
        v6 = a0[v16 * 0xd + 0x4a];
        v25 = a0[v16 * 0xd + 0x4b];
        v24 = (undefined3)((unsigned long)v6 >> 0x28);
        v23 = (unsigned long)v6 >> 8;
        v22 = (char)v6;
        v6 = 0x48;
        v1 = (unsigned long *)&a0[v16 * 0xd + 0x4d];
        if ((unsigned long)a0[v16 * 0xd + 0x50] <= 1) {
          v6 = 0x60;
          v1 = (unsigned long *)&a0[v16 * 0xd + 0x50];
        }
        if (*(long *)((long)a3 + v6))
          *v1 = 0;
        v7 = a0[v16 * 0xd + 0x48];
        v6 = a0[v16 * 0xd + 0x4a];
        v34 = a0[v16 * 0xd + 0x4b];
        v28 = (undefined7)(v7 >> 8);
        v27 = v7;
        v30 = (undefined7)((unsigned long)a0[v16 * 0xd + 0x49] >> 8);
        v29 = (char)a0[v16 * 0xd + 0x49];
        v33 = (undefined3)((unsigned long)v6 >> 0x28);
        v32 = (unsigned long)v6 >> 8;
        v31 = (char)v6;
        *(unsigned __int128 *)v26 = *(char (*)[16])&a0[v16 * 0xd + 0x46];
        if ((((char)v34 == (char)v25) && (*(unsigned long *)&v26[8] == v17)) && (v27 == v18)) {
          if (!(v7 & 1)) goto label_10085084c;
          if (CONCAT17(v31,v30) == CONCAT17(v22,v21) && CONCAT17(v29,v28) == CONCAT17(v20,v19)) goto label_100850874;
        }
        goto label_100850884;
      }
      v6 = 0x48;
      v1 = (unsigned long *)&a0[v16 * 0xd + 0x4d];
      if ((unsigned long)a0[v16 * 0xd + 0x50] <= 1) {
        v6 = 0x60;
        v1 = (unsigned long *)&a0[v16 * 0xd + 0x50];
      }
      if (*(long *)((long)a3 + v6))
        *v1 = 0;
    }
label_1008508bc:
    v8 = a3[9];
    if (a3[0xc] <= 1)
      v8 = a3[0xc];
    v13 = *a3;
    v7 = a3[1];
    if (v8) {
      v7 = 0;
      v13 = 0;
    }
    v8 = *(unsigned int *)&a0[2];
    if (v16 < v8) {
label_1008508e8:
      a0[v16 * 2 + 3] = v13;
      a0[v16 * 2 + 4] = v7;
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109536d38);
    v7 = v9;
label_100850918:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v7,0x109536d80);
    v7 = v10;
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v7,0x109536d50);
    v8 = v11;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v8,0x109536d98);
}
