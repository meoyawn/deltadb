// Generated c pseudocode; not original source.
// Address: 0x100941bbc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13coalesce_refsNtNtB6_5delta7DeltaIdECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1,long a2)
{
  long v1; // x8
  unsigned long *v2; // x8
  unsigned long v3; // x23
  unsigned long v4; // x22
  long v5; // stack - 0x78 | x24 | x8
  long v6; // d0 | stack - 0x88 | x8
  bool v7; // cy | tmpcy | tmpzr | zr
  unsigned long v8; // d1 | x9
  unsigned long v9; // x10
  unsigned long v10; // q0 | x10
  char v11 [16]; // q0 | q1 | stack - 0x50 | stack - 0x60
  unsigned long v12; // q1
  long v13; // q0 | stack - 0x80 | x8
  long v14; // stack - 0x78 | x24 | x8
  unsigned long v15; // d0 | stack - 0x70 | x11
  unsigned long v16; // q0 | stack - 0x68 | x10
  char v17; // stack - 0x60 | w10
  long v18; // stack - 0x5f | x10 | x11
  undefined7 v19; // stack - 0x57
  char v20; // stack - 0x50
  int v21; // stack - 0x4f | w14
  unsigned int v22; // stack - 0x4b | w10
  undefined7 v23; // stack - 0x47
  
  v6 = 0;
  v13 = 8;
  v14 = 0;
  if (a2) {
    a2 <<= 6;
    do {
      while( true ) {
        v5 = v14;
        v15 = *a1;
        v16 = a1[1];
        v11 = *(char (*)[16])&a1[2];
        v19 = SUB167(v11,9);
        v18 = SUB168(v11,1);
        v17 = SUB161(v11,0);
        v11 = *(char (*)[16])&a1[4];
        v23 = SUB167(v11,9);
        v22 = SUB164(v11,5);
        v21 = SUB164(v11,1);
        v20 = SUB161(v11,0);
        v3 = a1[6];
        v4 = a1[7];
        if (v14) break;
label_100941cc4:
        if (v14 == v6)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v6);
        v2 = (unsigned long *)(v13 + v5 * 0x40);
        v10 = a1[1];
        v8 = a1[2];
        v12 = a1[3];
        *v2 = *a1;
        v2[1] = v10;
        v2[2] = v8;
        v2[3] = v12;
        v10 = a1[5];
        v2[4] = a1[4];
        v2[5] = v10;
        v2[6] = v3;
        v2[7] = v4;
        v14 = v5 + 1;
        a1 = &a1[8];
        a2 -= 0x40;
        if (!a2) goto label_100941d28;
      }
      v1 = v13 + v14 * 0x40;
      ((char *)&v22)[3] = SUB161(v11,8);
      v7 = *(char *)(v1 + -0x18) != ((char *)&v22)[3];
      if (((v7) || (*(unsigned long *)(v1 + -0x38) != v16)) || (*(char *)(v1 + -0x30) != v17)) goto label_100941cc4;
      if (!*(char *)(v1 + -0x30)) {
        if ((*(long *)(v1 + -0x2f) == v18 && *(long *)(v1 + -0x27) == CONCAT17(v20,v19)) && *(int *)(v1 + -0x1f) == v21) goto label_100941c90;
        goto label_100941cc4;
      }
      if (*(long *)(v1 + -0x27) != CONCAT17(v20,v19) || *(long *)(v1 + -0x2f) != v18) goto label_100941cc4;
label_100941c90:
      if (*(unsigned int *)(v1 + -0x10) & 1) goto label_100941cc4;
      v8 = *(unsigned long *)(v1 + -8);
      v10 = *(unsigned long *)(v1 + -0x40) + v8;
      if ((v10 < *(unsigned long *)(v1 + -0x40)) || (v10 != v15)) goto label_100941cc4;
      if (v3 & 1) // branch-flip
        v9 = 1;
      else {
        v7 = CARRY8(v8,v4);
        v8 += v4;
        if (v7)
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c118); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        v9 = 0;
      }
      *(unsigned long *)(v1 + -0x10) = v9;
      *(unsigned long *)(v1 + -8) = v8;
      a1 = &a1[8];
      a2 -= 0x40;
    } while (a2);
  }
label_100941d28:
  *a0 = v6;
  a0[1] = v13;
  a0[2] = v14;
  return;
}
