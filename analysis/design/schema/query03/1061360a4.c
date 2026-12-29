// Generated c pseudocode; not original source.
// Address: 0x1061360a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtNtCs3D23YHuNlAj_7deltadb6client11ClientStateNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(long *a0,char *a1,long a2) // return-dupe
{
  unsigned long v1; // tmp
  int v2; // tmp
  char v3 [4]; // stack - 0x90 | stack - 0xb0 | w8
  char *v4; // stack - 0x128 | x0 | x9
  long *v5; // stack - 0xe0 | x22
  char v6 [17]; // stack - 0xf1
  long v7; // stack - 0x110 | stack - 0xd8 | x21
  long **v8; // stack - 0x90 | x8
  long *v9; // stack - 0xc0
  long v10; // q0 | stack - 0x98 | x0 | x20
  long *v11; // x24 | x8
  char *v12; // stack - 0x128 | x9
  long v13; // stack - 0xd8 | x21
  long *v14; // stack - 0xe0 | x22 | x24 | x26
  long *v15; // x24
  long *v16; // stack - 0xe0 | x22 | x24 | x26
  unsigned long v17; // x27
  long v18; // d0 | stack - 0x100 | x1 | x23
  long v19; // d0
  long v20; // stack - 0x120 | x1 | x8
  long *v21; // stack - 0x118 | stack - 0xe0 | x22
  char v22 [16]; // q0 | stack - 0x108 | stack - 0xd0 | x23
  long v23; // stack - 0xd8 | x21
  char v24 [16]; // q0 | stack - 0xd0
  unsigned long v25; // stack - 0xb8
  int v26; // stack - 0x8c | stack - 0xac | w20 | w9
  unsigned long v27; // stack - 0xa8 | x10
  long v28; // stack - 0x98 | stack - 0xd8 | x0 | x20 | x21
  void *v29; // stack - 0x88
  
  v4 = a1;
  v20 = a2;
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(v3,&v4);
  if (v3[0] != '\xff') { // branch-flip
    v29 = (void *)v27;
    v10 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v8);
  }
  else {
    v21 = NULL;
    if (!v26) {
label_1061361a0:
      v13 = 0;
      v14 = &dat_109214228;
      v11 = (long *)0x1099441e8;
label_1061361b4:
      v10 = v11[2];
      a0[2] = v11[1];
      a0[3] = v10;
      *a0 = (long)v14;
      a0[1] = v13;
      return;
    }
    if (v20) { // branch-flip
      v12 = &v4[1];
      if (*v4 != '\xc0') { // branch-flip
        v6[0] = 0;
        __RINvXsq_CscrEF41KkH36_9versionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB1t_6client21PersistedGitCommonDirINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtB6_9Versioned16decode_versionedRShEB1t_(&v5,&v4,v6);
        if (!v5) {
          v9 = (long *)0x1091c52d8;
          v25 = 0x1c;
          v8 = &v9;
          v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x10942f635,&v8);
          v28 = v23;
          v8 = (long **)0xffffffffffffffff;
          v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v3,&v8);
          goto label_1061361c0;
        }
        memcpy(&v22,&v24,0x10);
        v21 = v5;
        v7 = v23;
        v13 = v23;
        v14 = v5;
      }
      else {
        v20 -= 1;
        v14 = NULL;
        v4 = v12;
      }
      do {
        if (!(v26 + -1)) {
          if (!v14) goto label_1061361a0;
          v11 = &v7;
          goto label_1061361b4;
        }
        v10 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&v4);
        v26 -= 1;
      } while (!v10);
      if ((v14) && (v13)) {
        if (*(unsigned long *)&v22[8]) {
          v11 = &v14[1];
          v18 = *v14;
          v17 = CONCAT17(-(0 <= v18),CONCAT16(-('\0' <= (char)((unsigned long)v18 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v18 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v18 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v18 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v18 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v18 >> 8)),-('\0' <= (char)v18)))))))) & 0x8080808080808080;
          v16 = v14;
          v18 = *(unsigned long *)&v22[8];
          do {
            while (!v17) {
              v15 = &v11[1];
              v19 = *v11;
              v16 = &v16[-0x30];
              v17 = CONCAT17(-(0 <= v19),CONCAT16(-('\0' <= (char)((unsigned long)v19 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v19 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v19 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v19 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v19 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v19 >> 8)),-('\0' <= (char)v19)))))))) & 0x8080808080808080;
              v11 = v15;
            }
            v1 = (v17 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v17 >> 7 & 0xff00ff00ff00ff) << 8;
            v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
            v2 = (unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3;
            if (v16[-v2 * 6L + -4])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[-v2 * 6L + -3],v16[-v2 * 6L + -4],1);
            v17 = v17 - 1 & v17;
            v18 -= 1;
          } while (v18);
        }
        v18 = v13 * 0x31 + 0x39;
        if (v18)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v14[v13 * -6 + -6],v18,8);
      }
    }
    else {
      v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
    }
  }
label_1061361c0:
  v5 = (long *)0x1091c52d8;
  v23 = 0x1c;
  v8 = &v5;
  v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x109434de3,&v8);
  v8 = (long **)0xffffffffffffffff;
  v28 = v10;
  v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v3,&v8);
  *a0 = 0;
  a0[1] = v10;
  return;
}
