// Generated c pseudocode; not original source.
// Address: 0x105c1b48c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1B_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB7_8FragmentNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *a2) // return-dupe x3
{
  char v1; // w26
  int v2; // w25
  unsigned long v3; // x23
  unsigned int v4; // stack - 0x9c | stack - 0xfc | w25 | w9
  char v5; // stack - 0xd8 | w24
  char v6; // stack - 0x100 | stack - 0xa0 | w8
  char v7 [16]; // stack - 0x158
  char v8 [4]; // q0 | stack - 0x100 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xfd | stack - 0xff | w8 | w9 | x8
  char v9; // stack - 0x159 | tmpzr | w8 | zr
  char v10 [16]; // stack - 0x110
  char *v11; // stack - 0xd0 | x27
  char v12; // stack - 0x111 | w27
  char *v13; // stack - 0xc0
  long v14; // x0
  char **v15; // x0
  unsigned long v16; // stack - 0xa8 | stack - 0xc8 | x0 | x20 | x22 | x28
  unsigned int v17; // stack - 0x148 | w8
  undefined3 v18; // stack - 0x144
  char v19 [16]; // d0 | q0 | stack - 0x140 | stack - 0xf0 | stack - 0xf8
  char v20 [16]; // d1 | q1 | stack - 0x130 | stack - 0xe0 | stack - 0xe8
  unsigned short v21; // stack - 0x9f | stack - 0xff | w9
  char v22; // stack - 0x9d | stack - 0xfd | w9
  unsigned int v23; // stack - 0x9c | stack - 0xfc | w25 | w9
  unsigned long v24; // stack - 0x98 | stack - 0xf8 | x10 | x21
  unsigned long v25; // stack - 0xf0 | x26
  unsigned long v26; // d0 | stack - 0x170 | stack - 0xc8 | stack - 0xe8 | x20 | x28
  unsigned long v27; // q0 | stack - 0x168 | stack - 0xe0
  unsigned int v28; // stack - 0xd8 | w24
  unsigned int v29; // stack - 0x145 | stack - 0xd4 | w8
  unsigned long v30; // stack - 0xc8 | x20 | x28
  unsigned long v31; // stack - 0xb8
  unsigned long v32; // stack - 0xa8 | stack - 0xf8 | x21 | x22
  char v33 [12]; // stack - 0x9c | stack - 0xfc | w25 | w9
  unsigned long v34; // stack - 0x98
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v6);
  if (v6 != '\xff') {
    v8[3] = v22;
    *(unsigned short *)&v8[1] = v21;
    v33 = SUB1612(*(unsigned __int128 *)v8,4);
    v8[0] = v6;
    v33 = v23;
    v34 = (void *)v24;
    v16 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v8);
    goto label_105c1b788;
  }
  v4 = v23;
  if (!v23) {
    v16 = __RNCINvXs1B_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB9_8FragmentNtNtBb_5delta12LocalDeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0Bb_();
    goto label_105c1b788;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v8,0);
  }
  v9 = v1 == '\x01';
  __RINvXs1m_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB7_10FragmentIdNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v6,a1,&v9);
  v5 = v28;
  v16 = CONCAT44(v23,CONCAT13(v22,CONCAT21(v21,v6)));
  if ((char)v28 != '\x02') { // branch-flip
    *(unsigned long *)&v19[8] = v25;
    *(unsigned long *)v19 = v24;
    *(unsigned long *)&v20[8] = v27;
    *(unsigned long *)v20 = v26;
    v18 = (undefined3)((unsigned int)v29 >> 8);
    v17._0_3_ = (undefined3)((unsigned int)v28 >> 8);
    ((char *)&v17)[3] = (char)v29;
    if (v4 == 1) {
      v16 = __RNCINvXs1B_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB9_8FragmentNtNtBb_5delta12LocalDeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0Bb_();
      goto label_105c1b788;
    }
    if (v1) {
      *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v10,v8,1);
    }
    v12 = v1 != '\0';
    __RINvXs1u_NtCs3D23YHuNlAj_7deltadb14fragment_indexNtB7_6LengthNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v11,a1,&v12);
    if (v11 != (char *)0x2) {
      if (v4 <= 2) {
        v16 = __RNCINvXs1B_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB9_8FragmentNtNtBb_5delta12LocalDeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Bb_();
        goto label_105c1b788;
      }
      if (v1) {
        *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v6,v8,2);
      }
      __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v6,a1);
      if (CONCAT44(v23,CONCAT13(v22,CONCAT21(v21,v6))) != 1) {
        v3 = CONCAT44(v29,v28);
        v2 = v4 - 3;
        while( true ) {
          if (!v2) {
            a0[10] = v26;
            a0[0xb] = v27;
            a0[3] = *(unsigned long *)v19;
            a0[4] = *(unsigned long *)&v19[8];
            a0[5] = *(unsigned long *)v20;
            a0[6] = *(unsigned long *)&v20[8];
            *(unsigned int *)((long)a0 + 0x39) = v17;
            ((char *)&v17)[3] = (char)((unsigned int)v17 >> 0x18);
            ((unsigned int *)a0)[0xf] = CONCAT31(v18,((char *)&v17)[3]);
            *a0 = (unsigned long)v11;
            a0[1] = v30;
            a0[2] = v16;
            *(char *)&a0[7] = v5;
            a0[8] = v24;
            a0[9] = v25;
            a0[0xc] = v3;
            return;
          }
          v14 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
          if (v14) break;
          v2 -= 1;
        }
        *a0 = 2;
        a0[1] = v14;
        if (v3 <= 1)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v3 << 5,8);
        return;
      }
      v11 = (char *)0x1091c4d87;
      v30 = 0x3a;
      v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(char ***)v8 = &v11;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10942e6be,v8);
      v32 = v24;
      goto label_105c1b774;
    }
    v16 = v30;
    v13 = (char *)0x1091c4d87;
    v31 = 0x3a;
    *(char ***)v8 = &v13;
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942dd28,v8);
    v26 = v16;
    v15 = (char **)&v6;
  }
  else {
    v11 = (char *)0x1091c4d87;
    v30 = 0x3a;
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(char ***)v8 = &v11;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10942e102,v8);
    v32 = v16;
label_105c1b774:
    v15 = &v13;
  }
  *(unsigned long *)v8 = (char **)0xffffffffffffffff;
  v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v15,v8);
label_105c1b788:
  *a0 = 2;
  a0[1] = v16;
  return;
}
