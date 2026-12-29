// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::subscription::EditSubscription>::peek
// Address: 0x10605829c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs3D23YHuNlAj_7deltadb12subscriptionNtB4_16EditSubscription4peek(unsigned long *a0,long *a1)
{
  unsigned long *v1; // x0 | x12
  unsigned long *v2; // x8
  unsigned long *v3; // x14 | x23 | x9
  unsigned long v4; // x10 | x22
  unsigned long *v5; // x11 | x14 | x23 | x9
  unsigned long *v6; // x0 | x12 | x9
  unsigned long *v7; // x12
  unsigned long v8; // x11 | x13
  unsigned long v9; // x10 | x11 | x13 | x19 | x22 | x9
  unsigned long v10; // d0 | q0 | x20
  long v11; // x21
  unsigned long v12; // x10 | x22
  unsigned long *v13; // x14 | x23 | x9
  unsigned long v14; // d1 | q0
  unsigned long v15; // d1 | q1
  unsigned long v16; // q1
  unsigned long v17; // q2
  unsigned long v18; // d3
  unsigned long v19; // q3
  
  v11 = *a1;
  if (0x7fffffffffffffff <= *(unsigned long *)(v11 + 0x10))
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1099426c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(unsigned long *)(v11 + 0x10) = *(unsigned long *)(v11 + 0x10) + 1;
  v12 = *(unsigned long *)(v11 + 0x28);
  v9 = v12 * 0x20;
  if (!(v12 >> 0x3b) && v9 < 0x7ffffffffffffff9) goto label_1060582f8;
  v10 = 0;
  do {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v9);
    a0 = v2;
label_1060582f8:
    if (!v9) {
      v1 = (unsigned long *)0x8;
      goto label_1060583ac;
    }
    v13 = *(unsigned long **)(v11 + 0x20);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 8;
    v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v9,8);
  } while (!v1);
  if (v12) {
    v9 = v12;
    if (v12 - 1 <= v12)
      v9 = v12 - 1;
    if (2 <= v9) { // branch-flip
      v9 &= 0x7fffffffffffffe;
      v3 = &v13[v9 * 4];
      v4 = v12 - v9;
      v6 = v1;
      v8 = v9;
      v5 = v13;
      do {
        v10 = *v5;
        v14 = v5[1];
        v15 = v5[2];
        v16 = v5[3];
        v17 = v5[5];
        v18 = v5[6];
        v19 = v5[7];
        v6[4] = v5[4];
        v6[5] = v17;
        v6[6] = v18;
        v6[7] = v19;
        v7 = &v6[8];
        *v6 = v10;
        v6[1] = v14;
        v6[2] = v15;
        v6[3] = v16;
        v5 = &v5[8];
        v8 -= 2;
        v6 = v7;
      } while (v8);
    }
    else {
      v9 = 0;
      v3 = v13;
      v4 = v12;
    }
    v5 = &v1[v9 * 4 + 2];
    do {
      if (v3 == &v13[v12 * 4]) break;
      v6 = &v3[4];
      v10 = v3[1];
      v14 = v3[2];
      v15 = v3[3];
      v5[-2] = *v3;
      v5[-1] = v10;
      *v5 = v14;
      v5[1] = v15;
      v5 = &v5[4];
      v4 -= 1;
      v3 = v6;
    } while (v4);
  }
label_1060583ac:
  *a0 = v12;
  a0[1] = (unsigned long)v1;
  a0[2] = v12;
  *(long *)(v11 + 0x10) = *(long *)(v11 + 0x10) + -1;
  return;
}
