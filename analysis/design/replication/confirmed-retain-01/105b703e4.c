// Generated c pseudocode; not original source.
// Address: 0x105b703e4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client20OutgoingHistoryDeltaE6retainNCNvMsY_BH_NtBH_6Client39drain_confirmed_outgoing_history_deltas0EBJ_(void *a0,long *a1,unsigned long a2) // return-dupe x3
{
  char (*v1)[16]; // x8
  unsigned char v2; // w25
  long v3; // stack - 0x68 | x8
  unsigned long *v4; // x21 | x22 | x23 | x27
  long v5; // x22 | x23
  unsigned long v6; // x23
  long v7; // x24
  unsigned long v8; // x26
  long v9; // x27
  long v10; // x28
  char v11 [16]; // q0
  unsigned long v12; // d1
  unsigned long v13; // q1
  unsigned long v14; // q2
  unsigned long v15; // d3
  unsigned long v16; // q3
  
  v6 = ((unsigned long *)a0)[2];
  if (!v6)
    return;
  v3 = ((long *)a0)[1];
  v7 = *a1;
  v2 = *(unsigned char *)&a1[1];
  v9 = *(long *)((long)a1 + 0x11);
  v10 = *(long *)((long)a1 + 9);
  v8 = 0;
  v5 = v3 + 0x20;
  if (v2 & 1) { // branch-flip
    while ((((*(long *)(v5 + -0x20) != v7 || (*(unsigned char *)(v5 + -0x18) != v2)) || (*(long *)(v5 + -0xf) != v9 || *(long *)(v5 + -0x17) != v10)) || (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2,v5) & 1)))) {
      v8 += 1;
      v5 += 0x40;
      if (v6 == v8)
        return;
    }
  }
  else {
    while (((*(long *)(v5 + -0x20) != v7 || (*(unsigned char *)(v5 + -0x18) != v2)) || (((*(long *)(v5 + -0x17) != *(long *)((long)a1 + 9) || *(long *)(v5 + -0xf) != *(long *)((long)a1 + 0x11)) || *(int *)(v5 + -7) != *(int *)((long)a1 + 0x19) || (!__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2,v5)))))) {
      v8 += 1;
      v5 += 0x40;
      if (v6 == v8)
        return;
    }
  }
  if (v8 + 1 < v6) {
    if (v2 & 1) { // branch-flip
      v5 = ~v8 + v6;
      v4 = (unsigned long *)(v3 + v8 * 0x40 + 0x60);
      do {
        if ((((*(long *)*(char (*)[16])&v4[-4] != v7) || (*(unsigned char *)&v4[-3] != v2)) || (*(long *)((long)v4 + -0xf) != v9 || *(long *)((long)v4 + -0x17) != v10)) || (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2,v4) & 1))) {
          v1 = (char (*)[16])(v3 + v8 * 0x40);
          v11 = *(char (*)[16])&v4[-4];
          v12 = v4[-2];
          v13 = v4[-1];
          v14 = v4[1];
          v15 = v4[2];
          v16 = v4[3];
          *(unsigned long *)v1[2] = *v4;
          *(unsigned long *)&v1[2][8] = v14;
          *(unsigned long *)v1[3] = v15;
          *(unsigned long *)&v1[3][8] = v16;
          *v1 = v11;
          *(unsigned long *)v1[1] = v12;
          *(unsigned long *)&v1[1][8] = v13;
          v8 += 1;
        }
        v4 = &v4[8];
        v5 -= 1;
      } while (v5);
    }
    else {
      v5 = ~v8 + v6;
      v4 = (unsigned long *)(v3 + v8 * 0x40 + 0x60);
      do {
        if ((*(long *)*(char (*)[16])&v4[-4] != v7) || (*(unsigned char *)&v4[-3] != v2)) {
label_105b705e4:
          v1 = (char (*)[16])(v3 + v8 * 0x40);
          v11 = *(char (*)[16])&v4[-4];
          v12 = v4[-2];
          v13 = v4[-1];
          v14 = v4[1];
          v15 = v4[2];
          v16 = v4[3];
          *(unsigned long *)v1[2] = *v4;
          *(unsigned long *)&v1[2][8] = v14;
          *(unsigned long *)v1[3] = v15;
          *(unsigned long *)&v1[3][8] = v16;
          *v1 = v11;
          *(unsigned long *)v1[1] = v12;
          *(unsigned long *)&v1[1][8] = v13;
          v8 += 1;
        }
        else if (((*(long *)((long)v4 + -0x17) != *(long *)((long)a1 + 9) || *(long *)((long)v4 + -0xf) != *(long *)((long)a1 + 0x11)) || *(int *)((long)v4 + -7) != *(int *)((long)a1 + 0x19)) || (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2,v4) & 1))) goto label_105b705e4;
        v4 = &v4[8];
        v5 -= 1;
      } while (v5);
    }
  }
  ((unsigned long *)a0)[2] = v8;
  return;
}
