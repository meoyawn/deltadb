// Generated c pseudocode; not original source.
// Address: 0x100866660; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E6retainNCINvMs11_BL_INtBL_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBL_12WorktreeFileE16apply_map_insertB2b_B3a_INtNtBN_4text4TextNtNtBN_5delta7DeltaIdB2b_EE0ECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1) // return-dupe
{
  char (*v1)[16]; // x16
  char (*v2)[16]; // x9
  unsigned long v3; // x13 | x8 | x9
  unsigned char v4; // w2
  long *v5; // x22 | x3 | x5
  unsigned long *v6; // x1 | x5
  unsigned long v7; // x20 | x8
  unsigned long v8; // x9
  unsigned long v9; // x10 | x9
  unsigned long v10; // x10
  long v11; // x10
  unsigned long v12; // x10
  unsigned long *v13; // x11 | x12
  unsigned long *v14; // x11 | x12 | x19
  unsigned long v15; // x14
  long *v16; // x0 | x11 | x15 | x22 | x8 | x9
  char v17 [16]; // q0
  char v18 [16]; // q1
  char v19 [16]; // q2
  char v20 [16]; // q3
  char v21 [16]; // q5
  char v22 [16]; // q6
  char v23 [16]; // q7
  
  v13 = (unsigned long *)&a0[8];
  v7 = *v13;
  v14 = (unsigned long *)&a0[1];
  v15 = 0;
  v3 = *v14;
  if (v7 <= 1)
    v3 = v7;
  if (v3) {
    v7 = 0;
label_1008666ac:
    v10 = *v13;
    v9 = *v14;
    if (v10 <= 1)
      v9 = v10;
    if (v9 <= v7) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v7,v9,0x109536db0);
      v9 = v8;
      v10 = v12;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v9,0x109536dc8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v16 = (long *)*a0;
    if (v10 <= 1)
      v16 = a0;
    v10 = a1[8];
    v6 = a1;
    if (2 <= v10) {
      v6 = (unsigned long *)*a1;
      v10 = a1[1];
    }
    v1 = (char (*)[16])&v16[v7 * 8];
    if (v10) {
      v11 = v10 << 6;
      v4 = (*v1)[8];
      if (v4 & 1) { // branch-flip
        v5 = (long *)((long)v6 + 9);
        do {
          if (((*(long *)((long)v5 + -9) == *(long *)*v1) && (((unsigned char *)v5)[-1] == v4)) && (v5[1] == *(long *)&v1[1][1] && *v5 == *(long *)&(*v1)[9])) goto label_10086669c;
          v5 = &v5[8];
          v11 -= 0x40;
        } while (v11);
      }
      else {
        v5 = (long *)((long)v6 + 9);
        do {
          if (((*(long *)((long)v5 + -9) == *(long *)*v1) && (((unsigned char *)v5)[-1] == v4)) && ((*v5 == *(long *)&(*v1)[9] && v5[1] == *(long *)&v1[1][1]) && *(int *)&v5[2] == *(int *)&v1[1][9])) goto label_10086669c;
          v5 = &v5[8];
          v11 -= 0x40;
        } while (v11);
      }
    }
    if (v15) {
      v10 = v7 - v15;
      if (v9 <= v10) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v9,0x109536dc8);
      }
      v2 = (char (*)[16])&v16[v10 * 8];
      v18 = v2[2];
      v17 = v2[3];
      v20 = *v2;
      v19 = v2[1];
      v21 = v1[3];
      v23 = *v1;
      v22 = v1[1];
      v2[2] = v1[2];
      v2[3] = v21;
      *v2 = v23;
      v2[1] = v22;
      *v1 = v20;
      v1[1] = v19;
      v1[2] = v18;
      v1[3] = v17;
    }
    goto label_1008666a0;
  }
label_1008667d4:
  v16 = (long *)*a0;
  if (v7 <= 1)
    v16 = a0;
  v11 = 8;
  if (v7 <= 1) {
    v11 = 0x40;
    v14 = v13;
  }
  v7 = *(unsigned long *)((long)a0 + v11);
  if (v3 - v15 < v7) {
    v16 = &v16[v7 * 8 + -2];
    do {
      v7 -= 1;
      *v14 = v7;
      v5 = &v16[-8];
      (**(void **)(v16[-2] + 0x20))(v16[1],v16[-1],*v16);
      v16 = v5;
    } while (v3 - v15 < v7);
    return;
  }
  return;
label_10086669c:
  v15 += 1;
label_1008666a0:
  v7 += 1;
  if (v7 == v3) goto label_1008667d0;
  goto label_1008666ac;
label_1008667d0:
  v7 = *v13;
  goto label_1008667d4;
}
