// Generated c pseudocode; not original source.
// Address: 0x1009139a0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXs8_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_11BTreeNodeIdENtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(unsigned long *a0,long *a1)
{
  unsigned int v1; // w10 | w11 | w8
  char v2; // w12 | w13 | w16
  char v3 [16]; // d0 | q0 | stack - 0x41 | stack - 0x48 | stack - 0x50 | stack - 0xa61 | stack - 0xa68 | stack - 0xa70
  unsigned long v4; // d0 | stack - 0x50 | stack - 0xa70
  unsigned long v5; // stack - 0x41 | stack - 0x48 | stack - 0xa68
  unsigned long v6; // stack - 0x41 | stack - 0x48 | stack - 0x558
  unsigned long v7; // d0 | stack - 0x50 | stack - 0x560
  long v8; // x0 | x12 | x15 | x20
  int v9; // stack - 0x560 | w8
  unsigned int v10; // w10 | w11 | w12 | w8 | w9
  unsigned long v11; // x12 | x15 | x9
  long *v12; // x10 | x13
  long *v13; // x11 | x14
  long v14; // x14
  long v15; // x17
  unsigned long v16; // q0
  undefined7 v17; // stack - 0xa60
  undefined7 v18; // stack - 0x550
  unsigned long v19; // d0 | stack - 0x50 | stack - 0x560 | stack - 0xa70
  undefined7 v20; // stack - 0x48 | stack - 0x558 | stack - 0xa68
  char v21; // stack - 0x41 | stack - 0x551 | stack - 0xa61
  undefined7 v22; // stack - 0x40 | stack - 0x550 | stack - 0xa60
  
  v4 = 0;
  if (*a1 != 1) {
    v1 = *(unsigned int *)&a1[2];
    v10 = v1;
    if (0x20 <= v1)
      v10 = 0x20;
    if (v1) { // branch-flip
      v12 = &v6;
      v13 = &a1[4];
      v11 = v10 * 0x28;
      do {
        v2 = *(char *)v13;
        if (v2 != '\x02') {
          v14 = v13[-1];
          v4 = *(unsigned long *)((long)v13 + 1);
          v5._0_7_ = (undefined7)*(unsigned long *)((long)v13 + 9);
          v17 = (undefined7)((unsigned long)v13[2] >> 8);
          ((char *)&v5)[7] = (char)v13[2];
        }
        v8 = v13[3];
        v19 = v4;
        v20 = (undefined7)v5;
        v22 = v17;
        v21 = ((char *)&v5)[7];
        *v12 = v14;
        *(char *)&v12[1] = v2;
        memcpy(&v3[8],&(undefined7)v5,7);
        *(unsigned long *)v3 = v4;
        v3[0xf] = ((char *)&v5)[7];
        *(char (*)[16])((long)v12 + 9) = *(unsigned __int128 *)v3;
        v12[3] = CONCAT71(v17,((char *)&v5)[7]);
        v12[4] = v8;
        v12 = &v12[5];
        v13 = &v13[5];
        v11 -= 0x28;
      } while (v11);
      v9 = (int)((v10 * 0x28 - 0x28UL) / 0x28) + 1;
    }
    else {
      v9 = 0;
    }
    v7 = CONCAT44(((unsigned int *)&v7)[1],v9);
    v4 &= 0xffffffff00000000;
    __RNvXsp_NtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB5_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBX_5btree9BTreeNodeINtNtBX_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB1P_11BTreeNodeIdENtBV_12ArcAllocatorEEKj20_ENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs8hsSsqM5tuH_9delta_app(&v4,&a1[0xa3]);
    v8 = a1[1];
    memcpy(&a0[2],&v7,0x508);
    memcpy(&a0[0xa3],&v4,0x108);
    *a0 = 0;
    a0[1] = v8;
    return;
  }
  v1 = *(unsigned int *)&a1[2];
  v10 = v1;
  if (0x20 <= v1)
    v10 = 0x20;
  if (v1) { // branch-flip
    v12 = &v5;
    v13 = &a1[4];
    v11 = v10 * 0x28;
    do {
      v2 = *(char *)v13;
      if (v2 != '\x02') {
        v15 = v13[-1];
        v7 = *(unsigned long *)((long)v13 + 1);
        v6._0_7_ = (undefined7)*(unsigned long *)((long)v13 + 9);
        v18 = (undefined7)((unsigned long)v13[2] >> 8);
        ((char *)&v6)[7] = (char)v13[2];
      }
      v8 = v13[3];
      v19 = v7;
      v20 = (undefined7)v6;
      v22 = v18;
      v21 = ((char *)&v6)[7];
      *v12 = v15;
      *(char *)&v12[1] = v2;
      *(unsigned long *)((long)v12 + 9) = v7;
      *(unsigned long *)((long)v12 + 0x11) = CONCAT17(((char *)&v6)[7],(undefined7)v6);
      v12[3] = CONCAT71(v18,((char *)&v6)[7]);
      v12[4] = v8;
      v12 = &v12[5];
      v13 = &v13[5];
      v11 -= 0x28;
    } while (v11);
    v4 = (int)((v10 * 0x28 - 0x28UL) / 0x28) + 1U;
    v1 = *(unsigned int *)&a1[0xa3];
    v10 = v1;
    if (0x20 <= v1)
      v10 = 0x20;
    if (!v1) {
      v9 = 0;
      goto label_100913ba8;
    }
  }
  else {
    v4 = 0;
    v1 = *(unsigned int *)&a1[0xa3];
    v10 = v1;
    if (0x20 <= v1)
      v10 = 0x20;
    v9 = 0;
    if (!v1) goto label_100913ba8;
  }
  v9 = 0;
  v11 = v10 * 0x28;
  v12 = &v6;
  v13 = &a1[0xa8];
  do {
    v2 = *(char *)&v13[-3];
    if (v2 == '\x02') break;
    *v12 = v13[-4];
    *(char *)&v12[1] = v2;
    v16 = *(unsigned long *)((long)v13 + -0xf);
    *(unsigned long *)((long)v12 + 9) = *(unsigned long *)((long)v13 + -0x17);
    *(unsigned long *)((long)v12 + 0x11) = v16;
    v8 = *v13;
    v12[3] = v13[-1];
    v12[4] = v8;
    v12 = &v12[5];
    v9 += 1;
    v13 = &v13[5];
    v11 -= 0x28;
  } while (v11);
label_100913ba8:
  v7 = CONCAT44(((unsigned int *)&v7)[1],v9);
  v8 = a1[1];
  memcpy(&a0[2],&v4,0x508);
  memcpy(&a0[0xa3],&v7,0x508);
  *a0 = 1;
  a0[1] = v8;
  return;
}
