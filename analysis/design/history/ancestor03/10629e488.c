// Generated c pseudocode; not original source.
// Address: 0x10629e488; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvNtNtCs3D23YHuNlAj_7deltadb7history3dag15prune_ancestors(void *a0)
{
  unsigned long v1; // x11 | x12 | x13 | x24 | x8
  unsigned char v2; // w9
  long *v3; // x8
  unsigned long v4; // stack - 0x78 | stack - 0x88 | stack - 0x90 | x20 | x8
  unsigned long v5; // stack - 0x70
  unsigned long v6; // stack - 0x78 | stack - 0x88 | stack - 0x90 | x20 | x8
  unsigned long *v7; // stack - 0x68 | x8
  bool v8; // tmpzr | w21 | zr
  unsigned char *v9; // stack - 0x80 | x0 | x22
  long v10; // x23 | x8
  unsigned long *v11; // x11 | x12 | x13 | x8
  unsigned long v12; // x10 | x11 | x21 | x8 | x9
  unsigned long *v13; // x10 | x11 | x8
  unsigned long v14; // x11 | x12 | x24 | x8
  unsigned long v15; // x11 | x12 | x13 | x14 | x24
  unsigned long v16; // x0 | x12 | x14
  unsigned long v17; // stack - 0x78 | stack - 0x88 | stack - 0x90 | x20 | x8
  unsigned long v18; // stack - 0x78 | stack - 0x88 | stack - 0x90 | x10 | x20 | x21 | x8
  unsigned char *v19; // stack - 0x80 | x0 | x22
  unsigned char *v20; // x22
  unsigned long v21; // x10 | x11 | x12 | x24 | x9
  long v22; // x25
  unsigned char *v23; // stack - 0x80 | x0 | x22
  unsigned long v24; // stack - 0x78 | stack - 0x88 | stack - 0x90 | x20 | x8
  char *v25; // sp | stack - 0x60 | x9
  unsigned long *v26; // stack - 0x58 | x8
  
  v18 = ((unsigned long *)a0)[2];
  if (9 <= v18) { // branch-flip
    v22 = ((long *)a0)[1];
    v10 = v22 + v18 * 0x28;
    v21 = *(unsigned long *)(v10 + -0x20);
    v3 = (long *)*(long *)(v10 + -0x28);
    if (*(unsigned long *)(v10 + -8) <= 1) {
      v21 = *(unsigned long *)(v10 + -8);
      v3 = (long *)(v10 + -0x28);
    }
    if (v21 && (unsigned long *)&v3[v21 * 4 + -4]) // branch-flip
      v21 = v3[v21 * 4 + -4];
    else {
      v21 = 0;
    }
    v17 = v18 - 8;
    v4 = v17;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = (unsigned char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18 - 8,1);
    if (!v9)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v17); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v10 = v18 - 9;
    v19 = v9;
    v6 = v17;
    v23 = v9;
    if (v10) { // branch-flip
      _quirks_memset.memset(v9,1,v10);
      v9[v10] = 1;
      v11 = (unsigned long *)(v22 + v17 * 0x28);
      v12 = v11[1];
      v13 = (unsigned long *)*v11;
      if ((unsigned long)v11[4] <= 1) {
        v12 = v11[4];
        v13 = v11;
      }
      v14 = v21;
      if (v12 && &v13[v12 * 4 + -4]) {
        v12 = v13[v12 * 4 + -4];
        v14 = 0;
        if (v12 <= v21)
          v14 = v21 - v12;
      }
      v13 = (unsigned long *)(v22 + v18 * 0x28 + -400);
      v12 = v18;
      do {
        v24 = v17;
        if (v18 <= v12 - 10) {
          v16 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12 - 10,v18,0x10994bf38);
label_10629e6fc:
          v16 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v17,0x10994bf68);
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v18,0x10994bf50); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v17);
        }
        v16 = v13[1];
        v11 = (unsigned long *)*v13;
        if ((unsigned long)v13[4] <= 1) {
          v16 = v13[4];
          v11 = v13;
        }
        v15 = v21;
        if (v16 && &v11[v16 * 4 + -4]) {
          v16 = v11[v16 * 4 + -4];
          v15 = 0;
          if (v16 <= v21)
            v15 = v21 - v16;
        }
        v16 = v12 - 9;
        v1 = v14;
        if (v14 <= 1)
          v1 = 1;
        if (v1 << 1 <= v15) { // branch-flip
          if (v18 <= v16) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v16,v18,0x10994bf50);
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v17);
          }
          v15 = v13[6];
          v11 = (unsigned long *)v13[5];
          if ((unsigned long)v13[9] <= 1) {
            v15 = v13[9];
            v11 = &v13[5];
          }
          v14 = v21;
          if (v15) {
            if (&v11[v15 * 4 + -4]) {
              v15 = v11[v15 * 4 + -4];
              v14 = 0;
              if (v15 <= v21)
                v14 = v21 - v15;
            }
          }
        }
        else {
          if (v17 <= v16) goto label_10629e6fc;
          v9[v12 - 9] = 0;
        }
        v12 -= 1;
        v13 = &v13[-5];
      } while (2 <= v16);
      v18 = v17;
    }
    else {
      *v9 = 1;
      v24 = 1;
      v18 = 1;
    }
    do {
      v8 = v18 != 0;
      if (!v18) goto label_10629e6b8;
      v20 = &v19[1];
      v2 = *v19;
      v18 -= 1;
      v19 = v20;
    } while (v2 & 1);
    v7 = &v5;
    v5 = 0;
    v26 = &v6;
    v25 = &v4;
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionE6retainNCNvNtBH_3dag15prune_ancestorss0_0EBJ_(a0,&v7);
    v17 = v6;
label_10629e6b8:
    if (v17)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v17,1);
  }
  else {
    v8 = 0;
  }
  return v8;
}
