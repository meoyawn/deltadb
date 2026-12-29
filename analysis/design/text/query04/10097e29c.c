// Generated c pseudocode; not original source.
// Address: 0x10097e29c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(void *a0,unsigned long *a1,unsigned int a2,unsigned long *a3,unsigned int a4,unsigned char a5,unsigned long a6)
{
  unsigned long *v1; // x9
  unsigned long v2; // x9
  unsigned char v3; // w0 | w11
  char v4 [16]; // q0 | stack - 0x1b0 | stack - 0x1b8
  char v5 [16]; // q0 | stack - 0x1b0 | stack - 0x1b8
  char v6 [16]; // q0 | stack - 0x1b0 | stack - 0x1b8
  char v7 [16]; // q0 | stack - 0x138 | stack - 0x140
  char v8 [16]; // q0 | q1 | q2 | stack - 0x1c0 | stack - 0x1f0 | stack - 0xb8 | stack - 0xe8 | stack - 0xf0
  char v9 [16]; // stack - 0x170 | stack - 0xd8 | x25
  char v10 [16]; // stack - 0xd8 | x12 | x25 | x6 | x9
  char v11 [16]; // q0 | stack - 0x1d0 | stack - 0x200 | stack - 0x220 | stack - 0xc8 | stack - 0xd8 | x11 | x12 | x21 | x25 | x6 | x9
  char v12 [16]; // stack - 0x170 | stack - 0xd8 | x19
  undefined8 v13; // stack - 0x208 | stack - 0xa0 | x8
  unsigned long v14; // stack - 0x80 | x22 | x27
  char v15 [16]; // d0 | d1 | q0 | q1 | stack - 0x1c0 | stack - 0x1c8 | stack - 0xd8 | stack - 0xe0 | x11 | x19 | x9
  unsigned long v16; // d0 | stack - 0x110 | stack - 0x170 | stack - 0x198 | x9
  unsigned long v17; // d0 | stack - 0x1d8 | stack - 0xa0 | x11 | x19 | x22 | x23 | x9
  char v18 [16]; // d0 | q0 | stack - 0x108 | stack - 0x110 | stack - 0x168 | stack - 0x170 | stack - 0x190 | stack - 0x198 | stack - 0xd8 | x19 | x25
  bool v19; // tmpzr | w21 | zr
  int v20; // w0 | w8
  unsigned int v21; // w19 | w8
  char (*v22)[16]; // x8
  unsigned long *v23; // x11 | x22 | x23 | x24 | x3 | x8
  long *v24; // x1 | x3 | x5 | x6 | x8
  char v25; // w8 | w9
  char (*v26)[16]; // x9
  unsigned long v27; // stack - 0x1b0 | stack - 0x1c8 | stack - 0x1e0 | stack - 0x80 | stack - 0x98 | stack - 0xa8 | x12 | x13 | x19 | x2 | x22 | x27 | x8 | x9
  unsigned long v28; // stack - 0x1d8 | stack - 0x210 | x14 | x19 | x9
  unsigned long v29; // stack - 0x170 | stack - 0x1d0 | stack - 0x220 | stack - 0xd8 | x11 | x12 | x21 | x25 | x6 | x8 | x9
  char (*v30)[16]; // x10
  unsigned long v31; // d1 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d8 | stack - 0xb8 | stack - 0xd0 | stack - 0xe0 | x10 | x11 | x12 | x19 | x2 | x23 | x24 | x8 | x9
  long v32; // x12 | x19 | x22 | x23 | x26 | x28
  long v33; // x13
  unsigned long v34; // x0 | x13
  long v35; // x14 | x28
  long v36; // x15
  unsigned long v37; // stack - 0x1b8 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x220 | stack - 0xb0 | stack - 0xd8 | x11 | x12 | x19 | x21 | x22 | x25 | x6 | x9
  unsigned long v38; // stack - 0xd0 | x19 | x28
  char v39 [16]; // d0 | d1 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x200 | stack - 0x220 | stack - 0x90 | stack - 0x98 | stack - 0xc8 | stack - 0xd8 | stack - 0xe0 | x11 | x12 | x19 | x21 | x25 | x6 | x9
  unsigned long v40; // d0 | q0 | q1 | stack - 0x100 | stack - 0x1c0 | stack - 0x88 | stack - 0xb8 | stack - 0xd8
  unsigned long v41; // q0 | stack - 0x1b8 | stack - 0xb0 | stack - 0xd0 | stack - 0xf8 | x8
  unsigned long v42; // d1 | stack - 0x1b0 | stack - 0x1e0 | stack - 0xa8 | stack - 0xc8 | stack - 0xf0 | x8 | x9
  unsigned long v43; // d1 | q1 | stack - 0x1a8 | stack - 0xc0
  unsigned long v44; // q1 | stack - 0x1a0 | stack - 0xb8 | x8 | x9
  unsigned long v45; // d0 | stack - 0x110 | stack - 0x170 | stack - 0x198
  unsigned long v46; // q0 | stack - 0x108 | stack - 0x168 | stack - 0x190
  unsigned long v47; // d1 | stack - 0x100 | stack - 0x160 | stack - 0x188
  unsigned long v48; // q1 | stack - 0x158 | stack - 0x180 | stack - 0xf8
  unsigned long v49; // stack - 0x178 | stack - 0xf0 | x8 | x9
  char v50 [16]; // d1 | q1 | stack - 0x100 | stack - 0x158 | stack - 0x160 | stack - 0x180 | stack - 0x188 | stack - 0xf8
  unsigned long v51; // stack - 0x150 | stack - 0x178 | stack - 0xf0 | x8 | x9
  unsigned long v52; // d0 | q1 | stack - 0x140 | stack - 0x1c0 | stack - 0xd8
  unsigned long v53; // q0 | stack - 0x138 | stack - 0x1b8 | stack - 0xd0
  unsigned long v54; // d1 | stack - 0x130 | stack - 0x1b0 | stack - 0xc8
  unsigned long v55; // d1 | q1 | stack - 0x128 | stack - 0x1a8 | stack - 0xc0
  unsigned long v56; // q1 | stack - 0x120 | stack - 0x1a0 | stack - 0xb8 | x14 | x8 | x9
  unsigned long v57; // d0 | q0 | q1 | stack - 0x108 | stack - 0x140 | stack - 0x168 | stack - 0x190 | stack - 0x1c0 | stack - 0xd8
  unsigned long v58; // d0 | d1 | q0 | stack - 0x100 | stack - 0x138 | stack - 0x160 | stack - 0x188 | stack - 0x1b8 | stack - 0xd0
  unsigned long v59; // d1 | q0 | q1 | stack - 0x130 | stack - 0x158 | stack - 0x180 | stack - 0x1b0 | stack - 0xc8 | stack - 0xf8
  unsigned long v60; // d1 | q1 | stack - 0x128 | stack - 0x178 | stack - 0x1a8 | stack - 0xc0 | stack - 0xf0 | x8
  unsigned long v61; // q1 | stack - 0x120 | stack - 0x1a0 | stack - 0xb8 | stack - 0xe8 | x8 | x9
  unsigned long v62; // d1 | q0 | stack - 0x1b8 | stack - 0x1c8 | stack - 0xd0 | stack - 0xe0 | x10 | x19 | x28
  unsigned long v63; // d0 | d1 | stack - 0x110 | stack - 0x140 | stack - 0x1b0 | stack - 0xc8
  unsigned long v64; // d1 | q0 | q1 | stack - 0x108 | stack - 0x138 | stack - 0x1a8 | stack - 0xc0
  unsigned long v65; // d0 | d1 | q1 | stack - 0x100 | stack - 0x130 | stack - 0x1a0 | stack - 0x1c0 | stack - 0xb8 | x8
  unsigned long v66; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0xb0 | stack - 0xf8
  unsigned long v67; // stack - 0x120 | stack - 0x1b0 | stack - 0x1e0 | stack - 0xa8 | stack - 0xf0 | x8 | x9
  char v68 [16]; // d0 | q0 | stack - 0x170 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x208 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x13 | x8
  char v69 [16]; // d1 | q0 | q1 | stack - 0x160 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x88 | stack - 0x90 | stack - 0xa0
  unsigned long v70; // stack - 0x150 | stack - 0x1b8 | stack - 0x80 | x22 | x27 | x8
  
  __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E26target_fragment_for_resultCs8hsSsqM5tuH_9delta_app(v15,a0);
  if (*(unsigned long *)v15 != 2) { // branch-flip
    v14 = v70;
    v13 = *(unsigned long *)v68;
    v38 = *(unsigned long *)*(char (*)[16])&a1[2];
    v31 = (v62 + *(unsigned long *)&v15[8]) - v38;
    v29 = v31;
    if (a6 <= v31)
      v29 = a6;
    if (*(unsigned long *)v15)
      v29 = a6;
    if (!(a5 & 1))
      v29 = v31;
    a5 = *(unsigned long *)v15 == 0 | a5;
    v37 = *a1;
    v2 = a1[1];
    v28 = v2 + v38;
    v27 = *(unsigned long *)&v68[8];
    if (v70 <= 1)
      v27 = v70;
    v19 = v27 != 0;
    if (v27) { // branch-flip
      if (!(v37 & 1)) {
        v27 = v2;
        if (v31 <= v2)
          v27 = v31;
        v31 = v2;
        if (!(*(unsigned long *)v15 & 1))
          v31 = v27;
        v32 = ((long *)a0)[0xa4];
        if (v32) {
          v31 += v38;
          v33 = ((long *)a0)[0xa3];
          v35 = v32 * 0x38;
          v22 = (char (*)[16])&a1[3];
          v3 = *(unsigned char *)&a1[4];
          if (v3 & 1) { // branch-flip
            v36 = 0;
            v24 = (long *)(v33 + 0x30);
            do {
              if (((*(char *)&v24[-1] == *(char *)&a1[7]) && (v24[-5] == *(unsigned long *)*v22)) && (((*(unsigned char *)&v24[-4] == v3 && ((*(long *)((long)v24 + -0x17) == *(long *)((long)a1 + 0x29) && *(long *)((long)v24 + -0x1f) == *(long *)((long)a1 + 0x21) && ((unsigned long)v24[-6] < v31)))) && (v38 < (unsigned long)(*v24 + v24[-6]))))) goto label_10097e63c;
              v36 += 1;
              v24 = &v24[7];
              v35 -= 0x38;
            } while (v35);
          }
          else {
            v36 = 0;
            v24 = (long *)(v33 + 0x30);
            do {
              if (((*(char *)&v24[-1] == *(char *)&a1[7]) && (v24[-5] == *(unsigned long *)*v22)) && ((*(unsigned char *)&v24[-4] == v3 && ((((*(long *)((long)v24 + -0x1f) == *(long *)((long)a1 + 0x21) && *(long *)((long)v24 + -0x17) == *(long *)((long)a1 + 0x29)) && *(int *)((long)v24 + -0xf) == *(int *)((long)a1 + 0x31) && ((unsigned long)v24[-6] < v31)) && (v38 < (unsigned long)(*v24 + v24[-6]))))))) goto label_10097e63c;
              v36 += 1;
              v24 = &v24[7];
              v35 -= 0x38;
            } while (v35);
          }
        }
      }
      if (a5 & 1) {
        v21 = v29 < v2;
        if (v37)
          v21 = v37;
        if (v21 & 1) {
          *(unsigned __int128 *)v11 = *(char (*)[16])&a1[3];
          *(unsigned __int128 *)v8 = *(char (*)[16])&a1[5];
          v27 = a1[7];
          v31 = a1[9];
          v23 = (unsigned long *)a1[8];
          if (a1[0xc] <= 1) {
            v31 = a1[0xc];
            v23 = &a1[8];
          }
          v41 = 0;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&v17,v23,&v23[v31 * 4]);
          *(unsigned long *)&v68[8] = *(unsigned long *)v39;
          *(unsigned long *)v68 = v17;
          *(unsigned long *)&v69[8] = v40;
          *(unsigned long *)v69 = *(unsigned long *)&v39[8];
          v70 = v41;
          v41 = SUB168(*(unsigned __int128 *)v8,8);
          v37 = v41;
          v40 = SUB168(*(unsigned __int128 *)v8,0);
          v31 = v40;
          v28 = v29 + v38;
          v17 = v28;
          memcpy(&v39,&v11,0x10);
          v42 = v27;
          v34 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(((unsigned long *)a0)[8]);
          v24 = NULL;
          if (*(long *)((long)a0 + 0x30) != 2)
            v24 = (long *)((long)a0 + 0x30);
          __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(v34,(long)a0 + 0x50,((unsigned int *)a0)[0x12],&v17,v29,1,v24);
          *(unsigned long *)&v10[8] = 0;
          *(unsigned long *)v10 = v29;
          *(unsigned __int128 *)v15 = *(unsigned __int128 *)v10 << 0x40;
          v64 = SUB168(*(unsigned __int128 *)v11,8);
          v63 = SUB168(*(unsigned __int128 *)v11,0);
          v62 = v38;
          v65 = v31;
          v66 = v37;
          v67 = v27;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v15,1);
          v32 = ((long *)a0)[0xa7];
          if (v32 == ((long *)a0)[0xa5])
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
          v23 = (unsigned long *)(((long *)a0)[0xa6] + v32 * 0x30);
          *v23 = v17;
          v23[1] = *(unsigned long *)v39;
          v23[2] = *(unsigned long *)&v39[8];
          v23[3] = v40;
          *(unsigned long *)&v5[8] = v42;
          *(unsigned long *)v5 = v41;
          *(char (*)[16])&v23[4] = *(unsigned __int128 *)v5;
          ((long *)a0)[0xa7] = v32 + 1;
          v21 = ((unsigned int *)a0)[0x3a];
          goto label_10097ee10;
        }
      }
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
      if (((unsigned int *)a0)[0x3a]) {
        v32 = ((unsigned int *)a0)[0x3a] * 0x20UL;
        v24 = *(long **)((long)a0 + v32 + 0xe0);
        if ((*v24 == 1) && (v29 = *(unsigned long *)((long)a0 + v32 + 0xe8), v29 < *(unsigned int *)&v24[0x43])) {
          if (*(unsigned int *)&v24[v29 * 0xd + 0x44] & 1) { // branch-flip
            if (v37) {
label_10097eb00:
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0xd0);
            }
          }
          else if ((v37) || ((unsigned long)(v24[v29 * 0xd + 0x46] + v24[v29 * 0xd + 0x45]) <= v28)) goto label_10097eb00;
        }
      }
    }
    else {
      if (v37 & 1)
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c620); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v23 = &((unsigned long *)a0)[0xd6];
      if (!(a2 & 1))
        v23 = a3;
      v31 = *v23;
      if (v31) {
        v27 = a2 | a4;
        if (v2 <= v31)
          v31 = v2;
        if (v31 <= v29)
          v29 = v31;
        if (!(a5 & 1))
          v29 = v31;
        if (v2 <= v29) { // branch-flip
label_10097e520:
          if (v27 & 1) {
            v31 = a1[9];
            v23 = (unsigned long *)a1[8];
            if (a1[0xc] <= 1) {
              v31 = a1[0xc];
              v23 = &a1[8];
            }
            if (v31) {
              v38 = ((unsigned long *)a0)[0xab];
              if (v31 != 1) { // branch-flip
                v32 = 0;
                v3 = ((unsigned char *)a0)[0x560];
                do {
                  v35 = (v31 >> 1) + v32;
                  v1 = &v23[v35 * 4];
                  v27 = *v1;
                  v21 = v38 < v27;
                  if (v27 < v38)
                    v21 = 0xffffffff;
                  if (v27 == v38) {
                    v21 = (unsigned int)*(unsigned char *)&v1[1] - (unsigned int)v3;
                    if (!v21) {
                      v27 = 0x10;
                      if (!*(unsigned char *)&v1[1])
                        v27 = 0x14;
                      v20 = memcmp((void *)((long)v1 + 9),(void *)((long)a0 + 0x561),v27);
                      v21 = 0 < v20;
                      if (v20 <= -1)
                        v21 = 0xffffffff;
                    }
                  }
                  if ((v21 & 0xff) != 1)
                    v32 = v35;
                  v31 -= v31 >> 1;
                } while (2 <= v31);
              }
              else {
                v32 = 0;
              }
              v23 = &v23[v32 * 4];
              v31 = *v23;
              v25 = v38 < v31;
              if (v31 < v38)
                v25 = '\xff';
              if (v31 == v38) {
                v25 = *(char *)&v23[1] - ((char *)a0)[0x560];
                if (!v25) {
                  v31 = 0x10;
                  if (!*(char *)&v23[1])
                    v31 = 0x14;
                  v20 = memcmp((void *)((long)v23 + 9),(void *)((long)a0 + 0x561),v31);
                  v25 = 0 < v20;
                  if (v20 <= -1)
                    v25 = '\xff';
                }
              }
              if (!v25) goto label_10097ec18;
            }
            v34 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(((unsigned long *)a0)[8]);
            v24 = NULL;
            if (*(long *)((long)a0 + 0x30) != 2)
              v24 = (long *)((long)a0 + 0x30);
            __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMNtB14_14content_spliceINtB14_13FragmentIndexB1R_B2e_E20delete_content_range0ECs8hsSsqM5tuH_9delta_app(v34,(long)a0 + 0x50,((unsigned int *)a0)[0x12],(long)a0 + 0x558,1,v24);
          }
label_10097ec18:
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
          if (((unsigned int *)a0)[0x3a]) {
            v32 = ((unsigned int *)a0)[0x3a] * 0x20UL;
            v24 = *(long **)((long)a0 + v32 + 0xe0);
            if (((*v24 == 1) && (v31 = *(unsigned long *)((long)a0 + v32 + 0xe8), v31 < *(unsigned int *)&v24[0x43])) && (!(*(unsigned int *)&v24[v31 * 0xd + 0x44] & 1))) {
              v31 = v24[v31 * 0xd + 0x46] + v24[v31 * 0xd + 0x45];
label_10097ec70:
              if (v31 <= v28)
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0xd0);
            }
          }
        }
        else {
          *(unsigned __int128 *)v15 = *(char (*)[16])&a1[2];
          v63 = SUB168(*(char (*)[16])&a1[4],8);
          v62 = SUB168(*(char (*)[16])&a1[4],0);
          v65 = SUB168(*(char (*)[16])&a1[6],8);
          v64 = SUB168(*(char (*)[16])&a1[6],0);
          v31 = a1[9];
          v23 = (unsigned long *)a1[8];
          if (a1[0xc] <= 1) {
            v31 = a1[0xc];
            v23 = &a1[8];
          }
          v60 = 0;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&v16,v23,&v23[v31 * 4]);
          a1 = &v17;
          v47 = v58;
          v48 = v59;
          v49 = v60;
          v40 = *(unsigned long *)&v15[8];
          v42 = v63;
          v41 = v62;
          v45 = v16;
          v46 = v57;
          v43 = v64;
          v44 = v65;
          v17 = 0;
          *(unsigned long *)&v39[8] = *(unsigned long *)v15;
          *(unsigned long *)v39 = v29;
          if ((a2 | a4) & 1) { // branch-flip
            *(unsigned __int128 *)v15 = *(char (*)[16])((long)a0 + 0x558);
            v63 = SUB168(*(char (*)[16])((long)a0 + 0x568),8);
            v62 = SUB168(*(char (*)[16])((long)a0 + 0x568),0);
            __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(&v17,v15);
            v27 = *(unsigned long *)&v39[8];
            v52 = v40;
            v53 = v41;
            v54 = v42;
            v55 = v43;
            v56 = v44;
            *(unsigned long *)&v18[8] = v46;
            *(unsigned long *)v18 = v45;
            *(unsigned long *)&v50[8] = v48;
            *(unsigned long *)v50 = v47;
            v51 = v49;
            v31 = *(unsigned long *)&v39[8];
            v37 = *(unsigned long *)v39;
            if (v17 & 1) {
              __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("split prefixes are boundedinternal error: entered unreachable code: empty internal node",0x1a,0x10953c608);
              goto label_10097e520;
            }
          }
          else {
            v52 = *(unsigned long *)&v15[8];
            v53 = v62;
            v54 = v63;
            v55 = v64;
            v56 = v65;
            *(unsigned long *)&v18[8] = v57;
            *(unsigned long *)v18 = v16;
            *(unsigned long *)&v50[8] = v59;
            *(unsigned long *)v50 = v58;
            v51 = v60;
            v31 = *(unsigned long *)v15;
            v37 = v29;
          }
          v58 = v53;
          v57 = v52;
          v60 = v55;
          v59 = v54;
          v16 = v37 + v31;
          v61 = v56;
          v34 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(((unsigned long *)a0)[8]);
          v24 = NULL;
          if (*(long *)((long)a0 + 0x30) != 2)
            v24 = (long *)((long)a0 + 0x30);
          __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B14_INtB14_13FragmentIndexB1R_B2e_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(v34,(long)a0 + 0x50,((unsigned int *)a0)[0x12],&v16,v37,1,v24);
          *(unsigned long *)&v11[8] = 0;
          *(unsigned long *)v11 = v37;
          *(unsigned __int128 *)v15 = *(unsigned __int128 *)v11 << 0x40;
          v63 = v52;
          v64 = v53;
          v65 = v54;
          v66 = v55;
          v67 = v56;
          memcpy(&v68,&v18,0x10);
          memcpy(&v69,&v50,0x10);
          v70 = v51;
          v62 = v31;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v15,1);
          v32 = ((long *)a0)[0xa7];
          if (v32 == ((long *)a0)[0xa5])
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
          v23 = (unsigned long *)(((long *)a0)[0xa6] + v32 * 0x30);
          *v23 = v16;
          v23[1] = v57;
          v23[2] = v58;
          v23[3] = v59;
          *(unsigned long *)&v8[8] = v61;
          *(unsigned long *)v8 = v60;
          *(char (*)[16])&v23[4] = *(unsigned __int128 *)v8;
          ((long *)a0)[0xa7] = v32 + 1;
          if (((unsigned int *)a0)[0x3a]) {
            v32 = ((unsigned int *)a0)[0x3a] * 0x20UL;
            v24 = *(long **)((long)a0 + v32 + 0xe0);
            if (((*v24 == 1) && (v31 = *(unsigned long *)((long)a0 + v32 + 0xe8), v31 < *(unsigned int *)&v24[0x43])) && (!(*(unsigned int *)&v24[v31 * 0xd + 0x44] & 1))) {
              v28 = v29 + v38;
              v31 = v24[v31 * 0xd + 0x46] + v24[v31 * 0xd + 0x45];
              goto label_10097ec70;
            }
          }
        }
        ((long *)a0)[0xd3] = ((long *)a0)[0xd3] + v29;
        if (a2 & 1) // branch-flip
          ((long *)a0)[0xd6] = ((long *)a0)[0xd6] - v29;
        else {
          *a3 = *a3 - v29;
        }
        if (2 <= v14)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v14 << 5,8);
        v19 = 1; // return-dupe
        return v19;
      }
    }
label_10097eb04:
    if (2 <= v14)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v14 << 5,8);
  }
  else {
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
    v19 = 1;
  }
  return v19;
label_10097e63c:
  v30 = (char (*)[16])(v33 + v36 * 0x38);
  v56 = *(unsigned long *)&v30[2][8];
  v27 = *(unsigned long *)v30[3];
  v37 = *(unsigned long *)*v30;
  v52 = *(unsigned long *)&(*v30)[8];
  v53 = *(unsigned long *)v30[1];
  v54 = *(unsigned long *)&v30[1][8];
  v55 = *(unsigned long *)v30[2];
  v26 = (char (*)[16])(v33 + (v32 + -1) * 0x38);
  v34 = *(unsigned long *)v26[3];
  *(unsigned __int128 *)v11 = *v26;
  *(unsigned __int128 *)v8 = v26[2];
  v30[1] = v26[1];
  v30[2] = *(unsigned __int128 *)v8;
  *(unsigned long *)v30[3] = v34;
  *v30 = *(unsigned __int128 *)v11;
  ((long *)a0)[0xa4] = v32 + -1;
  v29 = v27 + v37;
  if (v29 <= v31)
    v31 = v29;
  v29 = v37 - v38;
  if (v38 <= v37 && v29) { // branch-flip
    v57 = SUB168(*v22,8);
    v16 = SUB168(*v22,0);
    v59 = SUB168(*(char (*)[16])&a1[5],8);
    v58 = SUB168(*(char (*)[16])&a1[5],0);
    v60 = a1[7];
    v31 = a1[9];
    v23 = (unsigned long *)a1[8];
    if (a1[0xc] <= 1) {
      v31 = a1[0xc];
      v23 = &a1[8];
    }
    v41 = 0;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&v17,v23,&v23[v31 * 4]);
    *(unsigned long *)&v68[8] = *(unsigned long *)v39;
    *(unsigned long *)v68 = v17;
    *(unsigned long *)&v69[8] = v40;
    *(unsigned long *)v69 = *(unsigned long *)&v39[8];
    v70 = v41;
    *(unsigned long *)v18 = v29;
    *(unsigned long *)&v39[8] = v57;
    *(unsigned long *)v39 = v16;
    v41 = v59;
    v40 = v58;
    v42 = v60;
    v17 = v37;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(a0,1,&v17,v18);
    *(unsigned long *)&v9[8] = 0;
    *(unsigned long *)v9 = v29;
    *(unsigned __int128 *)v15 = *(unsigned __int128 *)v9 << 0x40;
    v64 = v57;
    v63 = v16;
    v66 = v59;
    v65 = v58;
    v67 = v60;
    v62 = v38;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v15,1);
    v32 = ((long *)a0)[0xa7];
    if (v32 == ((long *)a0)[0xa5])
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
    v23 = (unsigned long *)(((long *)a0)[0xa6] + v32 * 0x30);
    *v23 = v17;
    v23[1] = *(unsigned long *)v39;
    v23[2] = *(unsigned long *)&v39[8];
    v23[3] = v40;
    *(unsigned long *)&v4[8] = v42;
    *(unsigned long *)v4 = v41;
    *(char (*)[16])&v23[4] = *(unsigned __int128 *)v4;
    ((long *)a0)[0xa7] = v32 + 1;
    v32 = ((long *)a0)[0xa4];
    if (v32 == ((long *)a0)[0xa2])
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_((long)a0 + 0x510);
    v23 = (unsigned long *)(((long *)a0)[0xa3] + v32 * 0x38);
    *v23 = v37;
    *(unsigned long *)&v7[8] = v53;
    *(unsigned long *)v7 = v52;
    *(char (*)[16])&v23[1] = *(unsigned __int128 *)v7;
    v23[3] = v54;
    v23[4] = v55;
    v23[5] = v56;
    v23[6] = v27;
    ((long *)a0)[0xa4] = v32 + 1;
  }
  else if (v28 <= v31) { // branch-flip
    v29 = a1[9];
    if (a1[0xc] <= 1)
      v29 = a1[0xc];
    if (v29)
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E23apply_deferred_undeletes0_0ECs8hsSsqM5tuH_9delta_app(a0,1);
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
    v21 = ((unsigned int *)a0)[0x3a];
label_10097ee10:
    if (v21) {
      v24 = *(long **)((long)a0 + v21 * 0x20UL + 0xe0);
      if (((*v24 == 1) && (v29 = *(unsigned long *)((long)a0 + v21 * 0x20UL + 0xe8), v29 < *(unsigned int *)&v24[0x43])) && ((!(*(unsigned int *)&v24[v29 * 0xd + 0x44] & 1) && ((unsigned long)(v24[v29 * 0xd + 0x46] + v24[v29 * 0xd + 0x45]) <= v28)))) goto label_10097eb00;
    }
  }
  else {
    v63 = *(unsigned long *)*v22;
    v64 = a1[4];
    v65 = a1[5];
    v66 = a1[6];
    v67 = a1[7];
    *(unsigned long *)v18 = v31 - v38;
    *(unsigned __int128 *)v39 = *v22;
    v41 = SUB168(*(char (*)[16])&a1[5],8);
    v40 = SUB168(*(char (*)[16])&a1[5],0);
    v42 = a1[7];
    v17 = v31;
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(a0,1,&v17,v18);
    *(unsigned long *)&v12[8] = 0;
    *(unsigned long *)v12 = v31 - v38;
    *(unsigned __int128 *)v15 = *(unsigned __int128 *)v12 << 0x40;
    *(unsigned __int128 *)v68 = ZEXT816(0);
    v70 = 0;
    v62 = v38;
    memcpy(&v69,&v68,0x10);
    __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v15,1);
    v32 = ((long *)a0)[0xa7];
    if (v32 == ((long *)a0)[0xa5])
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
    v23 = (unsigned long *)(((long *)a0)[0xa6] + v32 * 0x30);
    *v23 = v17;
    v23[1] = *(unsigned long *)v39;
    v23[2] = *(unsigned long *)&v39[8];
    v23[3] = v40;
    *(unsigned long *)&v6[8] = v42;
    *(unsigned long *)v6 = v41;
    *(char (*)[16])&v23[4] = *(unsigned __int128 *)v6;
    ((long *)a0)[0xa7] = v32 + 1;
    if (((unsigned int *)a0)[0x3a]) {
      v32 = ((unsigned int *)a0)[0x3a] * 0x20UL;
      v24 = *(long **)((long)a0 + v32 + 0xe0);
      if ((((*v24 == 1) && (v29 = *(unsigned long *)((long)a0 + v32 + 0xe8), v29 < *(unsigned int *)&v24[0x43])) && (!(*(unsigned int *)&v24[v29 * 0xd + 0x44] & 1))) && ((unsigned long)(v24[v29 * 0xd + 0x46] + v24[v29 * 0xd + 0x45]) <= v31)) goto label_10097eb00;
    }
  }
  goto label_10097eb04;
}
