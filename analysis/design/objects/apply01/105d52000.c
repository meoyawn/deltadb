// Generated c pseudocode; not original source.
// Address: 0x105d52000; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB6_12WorktreeFileE18apply_register_setB8_(void *a0,unsigned long *a1,char (*a2)[16]) // return-dupe x2
{
  unsigned int v1; // w11 | w12 | w13
  unsigned char v2; // w16
  unsigned int v3; // s0 | w13
  unsigned long v4; // d0 | stack - 0x80 | x10 | x9
  long v5; // d0 | stack - 0x50 | w12 | w13 | x12
  int v6; // w0 | w8
  unsigned long *v7; // x0 | x21
  unsigned int v8; // w11 | w12 | w13 | w8
  long v9; // x10
  unsigned long v10; // d1 | x11
  long v11; // x10 | x12 | x13 | x9
  long v12; // x14
  long v13; // x15
  long *v14; // x15
  char v15; // h0
  char v16; // s0
  char v17; // s0
  unsigned long v18; // q0 | stack - 0x48 | x2
  unsigned long v19; // d1 | stack - 0x40
  unsigned long v20; // q1 | stack - 0x38
  unsigned long v21; // q1
  char v22 [16]; // d1 | q0 | stack - 0x70 | stack - 0x78 | w8
  char v23 [16]; // q1 | stack - 0x68
  long *v24; // stack - 0x58 | x0
  unsigned char v25; // stack - 0x48 | w8
  unsigned int v26; // stack - 0x47 | w11 | w13
  unsigned int v27; // stack - 0x43 | w12 | w13
  unsigned int v28; // stack - 0x3f | w12
  unsigned int v29; // stack - 0x3b | w12
  int v30; // stack - 0x37 | w4
  undefined3 v31; // stack - 0x33
  
  v24 = &((long *)a0)[1];
  v9 = *v24;
  v5 = *(long *)*a2;
  v18 = ((unsigned long *)*a2)[1];
  v19 = *(unsigned long *)a2[1];
  v20 = *(unsigned long *)&a2[1][8];
  v27._0_3_ = (undefined3)(v18 >> 0x28);
  v26 = v18 >> 8;
  v25 = v18;
  v29._0_3_ = (undefined3)((unsigned long)v19 >> 0x28);
  v28 = (unsigned long)v19 >> 8;
  ((char *)&v27)[3] = (char)v19;
  v31 = (undefined3)((unsigned long)v20 >> 0x28);
  v30 = (unsigned long)v20 >> 8;
  ((char *)&v29)[3] = (char)v20;
  if (v25 != 2) { // branch-flip
    v10 = (unsigned long)&v5 | 8;
    ((unsigned int *)&v5)[1] = (unsigned int)((unsigned long)v5 >> 0x20);
    v8 = ((unsigned int *)&v5)[1] ^ ((unsigned int)((int)v5 * 0x27220a95) >> 0x1b | (int)v5 * -0x1bbead60);
    v8 = (unsigned int)v25 ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
    v8 = v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60;
    if (v18 & 1) { // branch-flip
      v8 = v26 ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
      v11 = 0xd;
      v12 = 9;
      v13 = 5;
    }
    else {
      v8 = (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60) ^ 0x14;
      v8 = v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60;
      v8 = v26 ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
      v8 = v27 ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
      v11 = 0x11;
      v12 = 0xd;
      v13 = 9;
    }
    v8 = *(unsigned int *)(v10 + v13) ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
    v1 = *(unsigned int *)(v10 + v12) ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
    v8 = 0;
    v1 = (*(unsigned int *)(v10 + v11) ^ (v1 * 0x27220a95 >> 0x1b | v1 * -0x1bbead60)) * 0x27220a95;
    v11 = *(long *)(v9 + 0x10);
  }
  else {
    v8 = v27 ^ ((v26 ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (v26 ^ 0xab13c2e7) * -0x1bbead60);
    v1 = v28 ^ (v8 * 0x27220a95 >> 0x1b | v8 * -0x1bbead60);
    v8 = 0;
    v1 = (v29 ^ (v1 * 0x27220a95 >> 0x1b | v1 * -0x1bbead60)) * 0x27220a95;
    v11 = *(long *)(v9 + 0x10);
  }
  while (!v11) {
    v4 = 1;
    v3 = 1 << (unsigned long)(v1 >> (unsigned long)(v8 & 0x1f) & 0x1f);
    if (!(*(unsigned int *)(v9 + 0x120) & v3)) goto label_105d5239c;
    v3 = *(unsigned int *)(v9 + 0x120) & v3 - 1;
    v15 = POPCOUNT((char)(v3 >> 8));
    v16 = POPCOUNT((char)(v3 >> 0x10));
    v17 = POPCOUNT((char)(v3 >> 0x18));
    v9 = *(long *)(v9 + (unsigned long)CONCAT41(CONCAT13(v17,CONCAT12(v16,CONCAT11(v15,POPCOUNT((char)v3)))) >> 8,POPCOUNT((char)v3) + v15 + v16 + v17) * 8 + 0x20);
    v8 += 5;
    v11 = *(long *)(v9 + 0x10);
  }
  if (v11 != 1) { // branch-flip
    if (*(long *)(v9 + 0x28)) {
      v11 = *(long *)(v9 + 0x28) * 0x68;
      v14 = (long *)(*(long *)(v9 + 0x20) + 9);
      v4 = 1;
      if (v18 & 1) { // branch-flip
        do {
          v2 = ((unsigned char *)v14)[-1];
          if ((((v25 == 2) == (v2 == 2)) && ((v2 == 2 || (v2 == (v25 & 1) && *(long *)((long)v14 + -9) == v5)))) && (v14[1] == CONCAT44(v29,v28) && *v14 == CONCAT44(v27,v26))) goto label_105d52390;
          v14 = &v14[0xd];
          v11 -= 0x68;
        } while (v11);
      }
      else {
        do {
          v2 = ((unsigned char *)v14)[-1];
          if ((v25 == 2) == (v2 == 2)) {
            if (v2 != 2) { // branch-flip
              if ((v2 == (v25 & 1) && *(long *)((long)v14 + -9) == v5) && ((*v14 == CONCAT44(v27,v26) && v14[1] == CONCAT44(v29,v28)) && *(int *)&v14[2] == v30)) goto label_105d52390;
            }
            else if (v14[1] == CONCAT44(v29,v28) && *v14 == CONCAT44(v27,v26)) goto label_105d52390;
          }
          v14 = &v14[0xd];
          v11 -= 0x68;
        } while (v11);
      }
      goto label_105d5239c;
    }
  }
  else {
    v10 = *(unsigned long *)(v9 + 0x1b8);
    if (5 <= v10) { // branch-flip
      v11 = *(long *)(v9 + 0x18);
      v10 = *(unsigned long *)(v9 + 0x20);
    }
    else {
      v11 = v9 + 0x18;
    }
    if (v10) {
      v9 = v10 * 0x68;
      v14 = (long *)(v11 + 9);
      v4 = 1;
      if (v18 & 1) { // branch-flip
        do {
          v2 = ((unsigned char *)v14)[-1];
          if (((v25 == 2) == (v2 == 2)) && (((v2 == 2 || (v2 == (v25 & 1) && *(long *)((long)v14 + -9) == v5)) && (v14[1] == CONCAT44(v29,v28) && *v14 == CONCAT44(v27,v26))))) goto label_105d52390;
          v14 = &v14[0xd];
          v9 -= 0x68;
        } while (v9);
      }
      else {
        do {
          v2 = ((unsigned char *)v14)[-1];
          if ((v25 == 2) == (v2 == 2)) {
            if (v2 != 2) { // branch-flip
              if ((v2 == (v25 & 1) && *(long *)((long)v14 + -9) == v5) && ((*v14 == CONCAT44(v27,v26) && v14[1] == CONCAT44(v29,v28)) && *(int *)&v14[2] == v30)) goto label_105d52390;
            }
            else if (v14[1] == CONCAT44(v29,v28) && *v14 == CONCAT44(v27,v26)) goto label_105d52390;
          }
          v14 = &v14[0xd];
          v9 -= 0x68;
        } while (v9);
      }
      goto label_105d5239c;
    }
  }
  v4 = 1;
label_105d5239c:
  *(unsigned __int128 *)v22 = *a2;
  *(unsigned __int128 *)v23 = a2[1];
  v7 = (unsigned long *)__RINvMsp_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_5EntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB17_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE14or_insert_withNCNvMs11_B17_INtB17_15HistorySnapshotB2a_NtB17_12WorktreeFileE18apply_register_set0EB19_(&v4);
  v4 = *v7;
  *(unsigned long *)v22 = v7[1];
  *(unsigned long *)&v22[8] = v7[2];
  *(unsigned long *)v23 = v7[3];
  if (v22[0] != 2) {
    if (*a1 != v4) { // branch-flip
      if (*a1 <= v4)
        return;
    }
    else {
      v8 = (unsigned int)*(unsigned char *)&a1[1] - (unsigned int)v22[0];
      if (!v8) {
        v18 = 0x10;
        if (!*(unsigned char *)&a1[1])
          v18 = 0x14;
        v6 = memcmp((void *)((long)a1 + 9),(void *)((unsigned long)&v4 | 9),v18);
        v8 = 0 < v6;
        if (v6 <= -1)
          v8 = 0xffffffff;
      }
      if ((char)v8 <= '\0')
        return;
    }
  }
  (*(void *)**(unsigned long **)a2[2])(&v4,&a2[3][8],*(unsigned long *)&a2[2][8],*(unsigned long *)a2[3]);
  (**(void **)(v7[4] + 0x20))(v7[7],v7[5],v7[6]);
  v7[4] = v4;
  v7[5] = *(unsigned long *)v22;
  v7[6] = *(unsigned long *)&v22[8];
  v7[7] = *(unsigned long *)v23;
  v18 = a1[1];
  v10 = a1[2];
  v21 = a1[3];
  *v7 = *a1;
  v7[1] = v18;
  v7[2] = v10;
  v7[3] = v21;
  return;
label_105d52390:
  v4 = 0;
  goto label_105d5239c;
}
