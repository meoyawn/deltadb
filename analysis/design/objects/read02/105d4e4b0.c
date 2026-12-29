// Generated c pseudocode; not original source.
// Address: 0x105d4e4b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsbS_NtCs3D23YHuNlAj_7deltadb7historyNtB7_9MapValuesNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *a2) // return-dupe x4
{
  char v1; // w8
  long v2; // tmp
  unsigned long v3; // stack - 0x11c | stack - 0x120 | stack - 0x9c | stack - 0xa0 | w27 | w8 | w9 | x8
  char v4 [16]; // stack - 0x140
  char v5 [4]; // q0 | stack - 0x120 | stack - 0xa0 | w8 | x8
  char v6; // stack - 0x141 | tmpzr | w8 | zr
  char *v7; // stack - 0xd0
  char v8 [24]; // stack - 0xc0
  long v9; // stack - 0x110 | x0 | x26
  unsigned long v10; // x0
  unsigned long *v11; // x19
  int v12; // stack - 0x11c | stack - 0x9c | w27 | w9
  char v13 [16]; // d0 | q0 | stack - 0x108 | stack - 0x130
  char v14 [12]; // stack - 0x11c | stack - 0x9c | w27 | w9
  long v15; // stack - 0x118 | stack - 0x98 | x10 | x20
  long v16; // stack - 0x110 | x26
  char v17 [16]; // q0 | stack - 0x108
  long v18; // stack - 0xf8 | x28
  unsigned long v19; // stack - 0xf0 | x23
  unsigned long v20; // stack - 0xe8 | x22
  unsigned long v21; // stack - 0xe0 | x24
  unsigned long v22; // stack - 0xd8 | x25
  unsigned long v23; // stack - 0xc8
  long v24; // stack - 0xa8
  void *v25; // stack - 0x118 | stack - 0x98 | x10
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v3);
  if ((char)v3 != '\xff') { // branch-flip
    v14 = SUB1612(*(unsigned __int128 *)v5,4);
    v5._1_3_ = (undefined3)((unsigned long)v3 >> 8);
    v5[0] = (char)v3;
    v14 = ((int *)&v3)[1];
    v15 = v25;
    v10 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v5);
  }
  else if (((int *)&v3)[1]) { // branch-flip
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v4,v5,0);
    }
    v6 = v1 == '\x01';
    __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_ENtB6_9Versioned16decode_versionedRShEB18_(v5,a1,&v6);
    v2 = v15;
    if (*(long *)v5 != 1) {
      memcpy(&v13,&v17,0x10);
      v12 = ((int *)&v3)[1];
      do {
        v12 -= 1;
        if (!v12) {
          a0[1] = v2;
          a0[2] = v16;
          a0[3] = *(unsigned long *)v13;
          a0[4] = *(unsigned long *)&v13[8];
          a0[5] = v18;
          a0[6] = v19;
          a0[7] = v20;
          a0[8] = v21;
          a0[9] = v22;
          *a0 = 0;
          return;
        }
        v9 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
      } while (!v9);
      *a0 = 1;
      a0[1] = v9;
      if (2 <= v22) {
        if (v16) {
          v11 = (unsigned long *)(v2 + 0x38);
          v9 = v16;
          do {
            (**(void **)(v11[-3] + 0x20))(*v11,v11[-2],v11[-1]);
            v11 = &v11[8];
            v9 -= 1;
          } while (v9);
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v22 << 6,8);
        return;
      }
      if (!v22)
        return;
      (**(void **)(v18 + 0x20))(v21,v19,v20);
      return;
    }
    v7 = (char *)0x1091d3657;
    v23 = 0x1b;
    v3 = &v7;
    v25 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x109433a2d,&v3);
    v24 = v2;
    v3 = (char **)0xffffffffffffffff;
    v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v8,&v3);
  }
  else {
    v10 = __RNCINvXsbS_NtCs3D23YHuNlAj_7deltadb7historyNtB9_9MapValuesNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
  }
  *a0 = 1;
  a0[1] = v10;
  return;
}
