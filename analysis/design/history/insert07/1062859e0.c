// Generated c pseudocode; not original source.
// Address: 0x1062859e0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs0_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_18HistoryDeltaHeader10from_delta(unsigned long *a0,void *a1)
{
  unsigned long v1; // stack - 0x90 | x11 | x24 | x9
  unsigned long *v2; // d0 | stack - 0x78 | x10 | x8
  unsigned long *v3; // d0 | stack - 0x78 | stack - 0xb0 | x0 | x23 | x8
  long v4; // stack - 0x80 | x8
  unsigned long v5 [2]; // stack - 0x58 | stack - 0x90 | x11 | x24 | x8 | x9
  unsigned long v6; // q0 | stack - 0x70 | stack - 0xa8
  unsigned long *v7; // x0 | x23
  unsigned long v8; // x21
  unsigned long *v9; // x25
  unsigned long v10; // q0
  unsigned long v11; // d1
  unsigned long v12; // q1
  unsigned long v13; // d1 | stack - 0x68 | stack - 0xa0
  unsigned long v14; // q1 | stack - 0x60 | stack - 0x98
  unsigned long *v15; // d0 | stack - 0x78 | x8
  unsigned long v16; // q0 | stack - 0x70
  unsigned long v17; // d1 | stack - 0x68
  unsigned long v18; // q1 | stack - 0x60
  unsigned long v19; // stack - 0x58 | x8
  
  __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch13causal_parent(&v4);
  if (v4 != 1) { // branch-flip
    v1 = v15[1];
    v2 = (unsigned long *)*v15;
    if ((unsigned long)v15[4] <= 1) {
      v1 = v15[4];
      v2 = v15;
    }
    v8 = v1 << 5;
    if (2 <= v1) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,8);
      if (!v7)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v9 = &v6;
      memcpy(v7,v2,v8);
      v3 = v7;
      v5[0] = v1;
    }
    else {
      v9 = v5;
      memcpy(&v3,v2,v8);
    }
    *v9 = v1;
  }
  else {
    v3 = v15;
    v6 = v16;
    v13 = v17;
    v14 = v18;
    v5[0] = v19;
  }
  v10 = ((unsigned long *)a1)[4];
  v11 = ((unsigned long *)a1)[5];
  v12 = ((unsigned long *)a1)[6];
  *a0 = ((unsigned long *)a1)[3];
  a0[1] = v10;
  a0[2] = v11;
  a0[3] = v12;
  a0[4] = (unsigned long)v3;
  a0[5] = v6;
  a0[6] = v13;
  a0[7] = v14;
  a0[8] = v5[0];
  return;
}
