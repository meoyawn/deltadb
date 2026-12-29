// Generated c pseudocode; not original source.
// Address: 0x105be9484; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E6retainNCNvMs4_BL_NtBL_14HistoryVersion7observe0EBN_(long *a0,long *a1) // return-dupe
{
  unsigned long v1; // stack - 0xa0 | x20 | x9
  long *v2; // x19
  unsigned long *v3; // x23
  unsigned long *v4; // x8 | x9
  unsigned long v5; // stack - 0x90 | x8 | x9
  long *v6; // stack - 0x98 | stack - 0xa8 | x0 | x10 | x26 | x27 | x8 | x9
  unsigned char v7; // w19
  long *v8; // x1 | x9
  int v9; // w0 | w8
  unsigned long v10; // d1 | stack - 0x88 | stack - 0xc0 | x0 | x10 | x11 | x2 | x27 | x8
  unsigned int v11; // w8
  unsigned long v12; // stack - 0x88 | stack - 0xc0 | x10 | x11 | x2 | x27 | x8
  unsigned long v13; // d2 | x2 | x8
  unsigned long v14; // d0 | stack - 0xa0 | x20 | x9
  unsigned long v15; // q0 | x21 | x8 | x9
  long v16; // d0 | x22 | x26
  unsigned long *v17; // stack - 0xb0 | x27 | x28
  unsigned long *v18; // stack - 0xb0 | stack - 0xb8 | x27 | x28 | x8
  unsigned long v19; // q1 | x28
  long v20; // q0 | x22
  long v21; // d1
  long v22; // q1
  long v23; // d2
  long v24; // q2
  unsigned long v25; // q2
  long v26; // q3
  unsigned long v27; // q3
  long v28; // stack - 0x88 | x11 | x9
  
  v17 = (unsigned long *)&a0[4];
  v18 = (unsigned long *)&a0[1];
  v5 = *v18;
  if (*v17 <= 1)
    v5 = *v17;
  if (v5) { // branch-flip
    v12 = a1[1];
    v8 = (long *)*a1;
    if ((unsigned long)a1[4] <= 1) {
      v12 = a1[4];
      v8 = a1;
    }
    if (v12) { // branch-flip
      if (v12 != 1) { // branch-flip
        v28 = 0;
        v14 = 0;
        do {
          v10 = *v17;
          v15 = *v18;
          if (v10 <= 1)
            v15 = v10;
          if (v15 <= v14) {
            v10 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v14,v15,0x109931180); // return-dupe
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v15,0x109931198); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v16 = 0;
          v1 = v14 + 1;
          v6 = (long *)*a0;
          if (v10 <= 1)
            v6 = a0;
          v3 = (unsigned long *)&v6[v14 * 4];
          v19 = *v3;
          v7 = *(unsigned char *)&v3[1];
          v10 = v12;
          do {
            v20 = (v10 >> 1) + v16;
            v4 = (unsigned long *)&v8[v20 * 4];
            v13 = *v4;
            v11 = v19 < v13;
            if (v13 < v19)
              v11 = 0xffffffff;
            if (v13 == v19) {
              v11 = (unsigned int)*(unsigned char *)&v4[1] - (unsigned int)v7;
              if (!v11) {
                v13 = 0x10;
                if (!*(unsigned char *)&v4[1])
                  v13 = 0x14;
                v9 = memcmp((void *)((long)v4 + 9),(void *)((long)v3 + 9),v13);
                v11 = 0 < v9;
                if (v9 <= -1)
                  v11 = 0xffffffff;
              }
            }
            if ((v11 & 0xff) != 1)
              v16 = v20;
            v10 -= v10 >> 1;
          } while (2 <= v10);
          v4 = (unsigned long *)&v8[v16 * 4];
          if ((*v4 != v19) || (*(unsigned char *)&v4[1] != v7)) {
label_105be9738:
            if (v28) {
              v10 = v14 - v28;
              if (v15 <= v10) {
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v15,0x109931198);
              }
              v4 = (unsigned long *)&v6[v10 * 4];
              v10 = *v4;
              v19 = v4[1];
              v14 = v4[2];
              v15 = v4[3];
              v27 = v3[1];
              v13 = v3[2];
              v25 = v3[3];
              *v4 = *v3;
              v4[1] = v27;
              v4[2] = v13;
              v4[3] = v25;
              *v3 = v10;
              v3[1] = v19;
              v3[2] = v14;
              v3[3] = v15;
            }
          }
          else {
            v10 = 0x10;
            if (!v7)
              v10 = 0x14;
            if (memcmp((void *)((long)v4 + 9),(void *)((long)v3 + 9),v10)) goto label_105be9738;
            v28 += 1;
          }
          v14 = v1;
        } while (v1 != v5);
      }
      else {
        v28 = 0;
        v14 = 0;
        do {
          v12 = *v17;
          v15 = *v18;
          if (v12 <= 1)
            v15 = v12;
          if (v15 <= v14) {
            v10 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v14,v15,0x109931180);
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v15,0x109931198);
          }
          v6 = (long *)*a0;
          if (v12 <= 1)
            v6 = a0;
          v2 = &v6[v14 * 4];
          if ((*v8 != *v2) || (*(char *)&v8[1] != *(char *)&v2[1])) {
label_105be9584:
            if (v28) {
              v10 = v14 - v28;
              if (v15 <= v10) {
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v10,v15,0x109931198);
              }
              v6 = &v6[v28 * -4 + v14 * 4];
              v21 = *v6;
              v22 = v6[1];
              v16 = v6[2];
              v20 = v6[3];
              v26 = v2[1];
              v23 = v2[2];
              v24 = v2[3];
              *v6 = *v2;
              v6[1] = v26;
              v6[2] = v23;
              v6[3] = v24;
              *v2 = v21;
              v2[1] = v22;
              v2[2] = v16;
              v2[3] = v20;
            }
          }
          else {
            v12 = 0x10;
            if (!*(char *)&v8[1])
              v12 = 0x14;
            if (memcmp((void *)((long)v8 + 9),(void *)((long)v6 + v14 * 0x20 + 9),v12)) goto label_105be9584;
            v28 += 1;
          }
          v14 += 1;
        } while (v5 != v14);
      }
    }
    else {
      v28 = 0;
    }
  }
  else {
    v28 = 0;
  }
  if (*v17 <= 1)
    v18 = v17;
  if (*v18 > v5 - v28) {
    *v18 = v5 - v28;
    return;
  }
  return;
}
