// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::delta_thread::markdown_code_block
// Address: 0x1031f81e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools12delta_thread19markdown_code_block(unsigned long a0,unsigned char *a1,unsigned char *a2,unsigned long a3) // return-dupe
{
  unsigned int v1; // w14
  unsigned char *v2; // stack - 0x68 | stack - 0x98 | x1 | x13
  long v3; // stack - 0x58 | x1
  unsigned long v4; // stack - 0xa8 | x3
  unsigned long v5; // stack - 0x40 | x0
  unsigned long v6; // x0 | x9
  unsigned char *v7; // stack - 0x68 | stack - 0x80 | stack - 0x90 | stack - 0x98 | x1 | x13 | x2 | x20
  unsigned char *v8; // stack - 0x78 | stack - 0x88 | x1 | x10 | x11 | x21 | x9
  unsigned char *v9; // x11
  unsigned char *v10; // stack - 0x78 | stack - 0x88 | x1 | x10 | x11 | x21 | x9
  unsigned int v11; // w12 | w14
  unsigned __int128 v12; // x1:x0
  unsigned long v13; // stack - 0xa0
  void *v14; // stack - 0x90
  unsigned char *v15; // stack - 0x88 | x1 | x10 | x11 | x21 | x9
  void *v16; // stack - 0x80
  unsigned char *v17; // stack - 0x78 | stack - 0x88 | x1 | x10 | x11 | x21 | x9
  void *v18; // stack - 0x70 | x9
  unsigned char *v19; // stack - 0x68 | stack - 0x98 | x1 | x13
  unsigned short v20; // stack - 0x60
  unsigned long v21; // stack - 0x50
  unsigned long v22; // stack - 0x38 | x1
  
  v13 = 4;
  v18 = (unsigned char *)&a1[(long)a2];
  v2 = NULL;
  v20 = 1;
  if (a2) { // branch-flip
    v7 = NULL;
    v8 = a1;
    v10 = a1;
    do {
      v9 = &v10[1];
      v11 = *v10;
      if ('\0' <= (char)*v10) { // branch-flip
label_1031f829c:
        v19 = &v9[v7 - v8];
        v8 = v9;
      }
      else {
        if (v11 <= 0xdf) {
          v9 = &v8[2];
          v11 = v8[1] & 0x3f | (v11 & 0x1f) << 6;
          goto label_1031f829c;
        }
        v1 = v8[2] & 0x3f | (v8[1] & 0x3f) << 6;
        if (0xf0 <= v11) { // branch-flip
          v10 = &v8[4];
          v11 = v8[3] & 0x3f | v1 << 6 | (v11 & 7) << 0x12;
          v19 = &v10[v7 - v8];
          v8 = v10;
        }
        else {
          v10 = &v8[3];
          v11 = v1 | (v11 & 0x1f) << 0xc;
          v19 = &v10[v7 - v8];
          v8 = v10;
        }
      }
      if (v11 != 0x60) {
        v2 = v19;
        v17 = v8;
        goto label_1031f8300;
      }
      v7 = v19;
      v17 = (unsigned char *)v18;
      v10 = v8;
    } while ((void *)v8 != v18);
  }
  else {
    v19 = NULL;
    v17 = a1;
  }
  v20 = 0x101;
  v7 = a2;
label_1031f8300:
  v4 = a3;
  v14 = (void *)a2;
  v15 = a1;
  v16 = (void *)a2;
  v6 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_3str4iter5SplitNCNvNtCsjRfj4QlNGuc_5tools12delta_thread19markdown_code_block0ENvMB12_e3lenENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB2A_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB1s_(&v2,v7);
  if (v6 <= 2)
    v6 = 2;
  __RNvMNtCshxvaOLs88l5_5alloc5sliceSh6repeatCsjRfj4QlNGuc_5tools(&v3,0x107e859b7,1,v6 + 1);
  v12 = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(a1,a2);
  v22 = SUB168(v12,8);
  v5 = SUB168(v12,0);
  v14 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v15 = (unsigned long *)&v4;
  v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v17 = (unsigned long *)&v5;
  v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v2 = (unsigned char *)&v3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x107e859b8,&v2);
  if (v3) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
    return;
  }
  return;
}
