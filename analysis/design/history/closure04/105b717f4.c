// Generated c pseudocode; not original source.
// Address: 0x105b717f4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionE6retainNCNvNtBH_3dag15prune_ancestorss0_0EBJ_(void *a0,unsigned long *a1)
{
  unsigned long v1; // x10
  unsigned long *v2; // x20
  unsigned long *v3; // x21
  char v4; // w10
  unsigned char v5; // w9
  char (*v6)[16]; // x26 | x8
  unsigned long v7; // x1
  unsigned long v8; // x8 | x9
  char (*v9)[16]; // x8
  unsigned long v10; // x8
  unsigned long v11; // x19
  long v12; // x22
  long v13; // x23
  unsigned long v14; // x1 | x25
  long v15; // x25
  long v16; // x26
  char (*v17)[16]; // x26
  char v18 [16]; // q0
  unsigned long v19; // d1
  unsigned long v20; // q1
  
  v14 = ((unsigned long *)a0)[2];
  if (!v14)
    return;
  v16 = 0;
  v11 = 0;
  v2 = (unsigned long *)*a1;
  v3 = (unsigned long *)a1[1];
  v12 = a1[2];
  v8 = *v2;
  while( true ) {
    while (v1 = v8 + v11, *v3 <= v1) {
      *v2 = v1 + 1;
      v11 += 1;
      v16 += 0x28;
      if (v14 == v11)
        return;
    }
    if (*(unsigned long *)(v12 + 0x10) <= v1) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v8 + v11,*(unsigned long *)(v12 + 0x10),0x109930f10);
      v14 = v7;
      v8 = v10;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v8,v14,0x109930f10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v4 = *(char *)(v8 + v11 + *(long *)(v12 + 8));
    *v2 = v8 + v11 + 1;
    if (v4 != '\x01') break;
    v11 += 1;
    v16 += 0x28;
    if (v14 == v11)
      return;
  }
  v13 = ((long *)a0)[1];
  v8 = ((unsigned long *)(v13 + v16))[4];
  if (2 <= v8)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v13 + v16),v8 << 5,8);
  if (v11 + 1 < v14) {
    v15 = ~v11 + v14;
    v6 = (char (*)[16])(v13 + v16);
    do {
      v17 = (char (*)[16])&v6[2][8];
      v8 = *v2;
      if (*v3 <= v8) { // branch-flip
        *v2 = v8 + 1;
label_105b71910:
        v9 = (char (*)[16])(v13 + v11 * 0x28);
        v18 = *v17;
        v19 = *(unsigned long *)&v6[3][8];
        v20 = *(unsigned long *)v6[4];
        *(unsigned long *)v9[2] = *(unsigned long *)&v6[4][8];
        *v9 = v18;
        *(unsigned long *)v9[1] = v19;
        *(unsigned long *)&v9[1][8] = v20;
        v11 += 1;
      }
      else {
        v14 = *(unsigned long *)(v12 + 0x10);
        if (v14 <= v8)
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v8,v14,0x109930f10);
        v5 = *(unsigned char *)(*(long *)(v12 + 8) + v8);
        *v2 = v8 + 1;
        if (v5 & 1) goto label_105b71910;
        if (2 <= *(unsigned long *)&v6[4][8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v17,*(unsigned long *)&v6[4][8] << 5,8);
      }
      v15 -= 1;
      v6 = v17;
    } while (v15);
  }
  ((unsigned long *)a0)[2] = v11;
  return;
}
