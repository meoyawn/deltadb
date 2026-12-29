// Generated c pseudocode; not original source.
// Address: 0x105d8d314; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(unsigned long *a0,long *a1)
{
  unsigned int v1; // w3
  unsigned short v2; // w9
  unsigned long v3; // stack - 0x30 | w3 | w8
  unsigned int v4; // stack - 0x48
  unsigned int v5; // stack - 0x33 | stack - 0x34 | w8
  unsigned long v6; // x0
  unsigned int v7; // w2 | w3
  unsigned char v8; // stack - 0x2f | stack - 0x33 | stack - 0x44 | w12 | w3
  unsigned long v9; // x8
  unsigned char *v10; // x11 | x9
  char v11; // w10
  unsigned char v12; // stack - 0x44 | w12
  char v13; // stack - 0x43
  char v14; // stack - 0x42
  char v15; // stack - 0x41
  unsigned long v16; // q0 | stack - 0x40
  unsigned int v17; // stack - 0x38 | w8
  void *v18; // stack - 0x28 | x0 | x8
  
  v9 = a1[1];
  if (!v9) {
label_105d8d500:
    v18 = (unsigned long)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(0x10993a900);
    goto label_105d8d50c;
  }
  v10 = (unsigned char *)*a1;
  v12 = *v10;
  v1 = v12;
  *a1 = (long)&v10[1];
  a1[1] = v9 - 1;
  v11 = 1;
  v4 = 1;
  v8 = v12;
  if ('\0' <= (char)v12) goto label_105d8d358;
  if (0x90 <= v1) { // branch-flip
    if (v1 > 0x9f) {
      if (0xc0 <= v1) { // branch-flip
        v7 = v1;
        if (0xe0 <= v1)
          v7 = 0xe0;
        if (v7 - 0xcc <= 3) {
          __RINvCscrEF41KkH36_9versioned22read_recorded_unsignedRShECs3D23YHuNlAj_7deltadb(&v3,a1,v7,v1,&v4);
          if (v3 & 1) {
            *a0 = (unsigned long)v18;
            ((char *)a0)[0x15] = 2;
            return;
          }
          v11 = 1;
          v8 = ((unsigned char *)&v3)[1];
          goto label_105d8d358;
        }
        if (2 > v7 - 0xdc) {
          if (v1 != 0xdc) { // branch-flip
            __RINvCscrEF41KkH36_9versioned19read_recorded_bytesKj4_RShECs3D23YHuNlAj_7deltadb(&v3,a1,&v4);
            if (v3 & 1) goto label_105d8d50c;
            v1 = (*(unsigned int *)((char *)&v3 + 1) & 0xff00ff00) >> 8 | (*(unsigned int *)((char *)&v3 + 1) & 0xff00ff) << 8;
            v5 = v1 >> 0x10 | v1 << 0x10;
          }
          else {
            if (v9 <= 2) {
              *a1 = (long)&v10[v9];
              a1[1] = 0;
              goto label_105d8d500;
            }
            v2 = *(unsigned short *)&v10[1];
            *a1 = (long)&v10[3];
            a1[1] = v9 - 3;
            v13 = (char)v2;
            v14 = (char)(v2 >> 8);
            v4 = 3;
            v5 = (unsigned int)(v2 >> 8) | (v2 & 0xff00ff) << 8;
          }
          if (v5 != 2) {
            v18 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
            goto label_105d8d530;
          }
          goto label_105d8d3a0;
        }
      }
      else {
        v8 = v12 & 0x1f;
        v7 = 0xa0;
      }
      goto label_105d8d4cc;
    }
    v5 = CONCAT31(SUB43(v5,1),(char)(v1 & 0xf));
    if ((v1 & 0xf) == 2) {
label_105d8d3a0:
      __RINvCscrEF41KkH36_9versioned24read_recorded_variant_idRShECs3D23YHuNlAj_7deltadb(&v3,a1,&v4);
      if (!((unsigned short)v3 & 1)) {
        v11 = 0;
        v8 = ((unsigned char *)&v3)[1];
label_105d8d358:
        *a0 = CONCAT17(v15,CONCAT16(v14,CONCAT15(v13,CONCAT14(v12,v4))));
        a0[1] = v16;
        *(unsigned int *)&a0[2] = v17;
        ((unsigned char *)a0)[0x14] = v8;
        ((char *)a0)[0x15] = v11;
        return;
      }
      goto label_105d8d50c;
    }
    v18 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
label_105d8d530:
    v6 = 0x1093b968e;
  }
  else {
    v8 = v12 & 0xf;
    v7 = 0x80;
label_105d8d4cc:
    *(unsigned short *)&v5 = CONCAT11(v8,(char)v7);
    v18 = __RNvXs4_NtCs4XOKGQdHBC6_3rmp6markerNtB5_6MarkerNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v6 = 0x1093b96b8;
  }
  v3 = &v5;
  v18 = (unsigned long)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,&v3);
label_105d8d50c:
  *a0 = (unsigned long)v18;
  ((char *)a0)[0x15] = 2;
  return;
}
