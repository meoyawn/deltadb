// Generated c pseudocode; not original source.
// Address: 0x1008503b8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B14_INtB14_20WorktreeFragmentJoinB2e_B2e_B2e_E20join_shared_fragment0ECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1,long a2,char (*a3)[16],unsigned long a4,unsigned long *a5)
{
  unsigned long v1; // x22
  unsigned long v2; // x21
  long v3; // d0 | stack - 0xe0 | x9
  unsigned long v4; // d0 | stack - 0x80
  long v5; // d0 | d1 | q0 | stack - 0x90 | x0 | x25
  unsigned long v6; // d1 | stack - 0xa0 | x1 | x10 | x8
  unsigned long v7; // x1 | x8 | x9
  unsigned long v8; // x1
  unsigned long v9; // x1
  unsigned long v10; // x1
  unsigned int v11; // w1 | w9
  unsigned long v12; // x9
  unsigned long *v13; // x10
  unsigned long *v14; // x10
  unsigned long v15; // x20
  long v16; // d1 | q1
  char v17 [16]; // q0 | q1 | stack - 0xc0 | stack - 0xd0
  long v18; // q1
  long v19; // q0 | stack - 0xd8 | x9
  char v20; // stack - 0xd0 | w9
  long v21; // stack - 0xcf | x10 | x9
  undefined7 v22; // stack - 0xc7
  char v23; // stack - 0xc0
  int v24; // stack - 0xbf | w13
  unsigned int v25; // stack - 0xbb | w9
  undefined7 v26; // stack - 0xb7
  char v27 [16]; // q0 | stack - 0xb0 | x8
  char v28; // stack - 0xa0 | w8
  undefined7 v29; // stack - 0x9f
  char v30; // stack - 0x98
  undefined7 v31; // stack - 0x97
  char v32; // stack - 0x90
  int v33; // stack - 0x8f | w12
  undefined3 v34; // stack - 0x8b
  long v35; // q0 | stack - 0x88 | w8
  unsigned long v36; // q0 | stack - 0x78
  char v37 [16]; // q1 | stack - 0x70
  char v38 [16]; // q0 | stack - 0x60
  
  if (a2) { // branch-flip
    if (*a0 != 1) { // branch-flip
      v6 = *(unsigned int *)&a0[0x43];
      v15 = *a1;
      if (v6 <= v15) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v15,v6,0x109536d50); // return-dupe
        v7 = v10;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v15,v7,0x109536d98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v5 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(&a0[v15 + 0x44]);
      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B14_INtB14_20WorktreeFragmentJoinB2e_B2e_B2e_E20join_shared_fragment0ECs8hsSsqM5tuH_9delta_app(v5,&a1[1],a2 + -1,a3,a4,a5);
      if (*(unsigned int *)(v5 + 0x10)) { // branch-flip
        v11 = 0;
        v6 = 0;
        v13 = (unsigned long *)(v5 + 0x18);
        do {
          v14 = &v13[2];
          v11 |= (unsigned int)*v13;
          v6 = v13[1] + v6;
          v13 = v14;
        } while (v14 != &((unsigned long *)(v5 + 0x18))[*(unsigned int *)(v5 + 0x10) * 2UL]);
        v12 = v11 & 1UL;
        v11 = *(unsigned int *)&a0[2];
      }
      else {
        v6 = 0;
        v12 = 0;
        v11 = *(unsigned int *)&a0[2];
      }
      if (v15 < v11) goto label_100850624;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v15,(unsigned long)v11,0x109536d68);
label_100850588:
      if ((CONCAT17(v30,v29) == v21 && CONCAT17(v32,v31) == CONCAT17(v23,v22)) && v33 == v24) {
label_1008505b0:
        if (*(unsigned long *)v27 == v3) goto label_1008505f8;
      }
label_1008505c0:
      v1 = *a5;
      v2 = a5[1];
      __RNvMsh_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_16ParentTrackerMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1d_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE18remove_item_parentCs8hsSsqM5tuH_9delta_app(v1,v2,&v3);
      v4 = a1[2];
      v36 = a1[3];
      *(unsigned __int128 *)v37 = *(char (*)[16])&a1[4];
      *(unsigned __int128 *)v38 = *(char (*)[16])&a1[6];
      __RNvMsh_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_16ParentTrackerMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1d_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE18insert_item_parentCs8hsSsqM5tuH_9delta_app(v1,v2,&v4,a0[1]);
    }
    else {
      v6 = *(unsigned int *)&a0[0x43];
      v15 = *a1;
      if (v6 <= v15) goto label_100850654;
      a1 = (unsigned long *)&a0[v15 * 0xd + 0x44];
      if (a5) {
        v3 = a0[v15 * 0xd + 0x46];
        v19 = a0[v15 * 0xd + 0x47];
        v17 = *(char (*)[16])&a0[v15 * 0xd + 0x48];
        v22 = SUB167(v17,9);
        v21 = SUB168(v17,1);
        v20 = SUB161(v17,0);
        v17 = *(char (*)[16])&a0[v15 * 0xd + 0x4a];
        v26 = SUB167(v17,9);
        v25 = SUB164(v17,5);
        v24 = SUB164(v17,1);
        v23 = SUB161(v17,0);
        if (2 <= (unsigned long)a0[v15 * 0xd + 0x50])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[v15 * 0xd + 0x4c],a0[v15 * 0xd + 0x50] << 5,8);
        v5 = ((long *)*a3)[1];
        v16 = *(long *)a3[1];
        v18 = *(long *)&a3[1][8];
        a0[v15 * 0xd + 0x4c] = *(long *)*a3;
        a0[v15 * 0xd + 0x4d] = v5;
        a0[v15 * 0xd + 0x4e] = v16;
        a0[v15 * 0xd + 0x4f] = v18;
        a0[v15 * 0xd + 0x50] = *(long *)a3[2];
        v6 = a0[v15 * 0xd + 0x48];
        v5 = a0[v15 * 0xd + 0x4a];
        v35 = a0[v15 * 0xd + 0x4b];
        v29 = (undefined7)(v6 >> 8);
        v28 = v6;
        v31 = (undefined7)((unsigned long)a0[v15 * 0xd + 0x49] >> 8);
        v30 = (char)a0[v15 * 0xd + 0x49];
        v34 = (undefined3)((unsigned long)v5 >> 0x28);
        v33 = (unsigned long)v5 >> 8;
        v32 = (char)v5;
        *(unsigned __int128 *)v27 = *(char (*)[16])&a0[v15 * 0xd + 0x46];
        if ((((char)v35 == ((char *)&v25)[3]) && (*(unsigned long *)&v27[8] == v19)) && (v28 == v20)) {
          if (!(v6 & 1)) goto label_100850588;
          if (CONCAT17(v32,v31) == CONCAT17(v23,v22) && CONCAT17(v30,v29) == v21) goto label_1008505b0;
        }
        goto label_1008505c0;
      }
      if (2 <= (unsigned long)a0[v15 * 0xd + 0x50])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[v15 * 0xd + 0x4c],a0[v15 * 0xd + 0x50] << 5,8);
      v5 = *(long *)a3[1];
      v16 = *(long *)&a3[1][8];
      *(char (*)[16])&a0[v15 * 0xd + 0x4c] = *a3;
      a0[v15 * 0xd + 0x4e] = v5;
      a0[v15 * 0xd + 0x4f] = v16;
      a0[v15 * 0xd + 0x50] = *(long *)a3[2];
    }
label_1008505f8:
    v7 = a1[9];
    if (a1[0xc] <= 1)
      v7 = a1[0xc];
    v12 = *a1;
    v6 = a1[1];
    if (v7) {
      v6 = 0;
      v12 = 0;
    }
    v7 = *(unsigned int *)&a0[2];
    if (v15 < v7) {
label_100850624:
      a0[v15 * 2 + 3] = v12;
      a0[v15 * 2 + 4] = v6;
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109536d38);
    v6 = v8;
label_100850654:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v15,v6,0x109536d80);
    v6 = v9;
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v15,v6,0x109536d50);
    v7 = v10;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v15,v7,0x109536d98);
}
