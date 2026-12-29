// Generated c pseudocode; not original source.
// Address: 0x10565b724; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(unsigned int *a0,long *a1)
{
  unsigned char v1; // w9
  char v2; // stack - 0x30 | w10
  unsigned char v3; // w9
  unsigned int v4; // w11 | w9
  int v5; // w11 | w9
  unsigned long v6; // x9
  unsigned int v7; // w10 | w13 | w9
  unsigned char *v8; // x10
  unsigned char *v9; // x10 | x11
  unsigned long v10; // x12
  char v11; // w13
  long v12; // x14 | x8
  char v13; // stack - 0x2f | w13
  unsigned char v14; // stack - 0x2e | w13 | w9
  unsigned long v15; // stack - 0x28
  
  v10 = a1[1];
  if (!v10) {
    v2 = 0;
    v13 = v11;
    v14 = v3;
    goto label_10565b99c;
  }
  v9 = (unsigned char *)*a1;
  v12 = v10 - 1;
  v14 = *v9;
  v4 = v14;
  v6 = v4;
  *a1 = (long)&v9[1];
  a1[1] = v12;
  if ('\0' <= (char)v14) goto label_10565b758;
  if (v4 <= 0x8f) {
    v14 &= 0xf;
    v2 = 2;
    v13 = 0x80;
    goto label_10565b99c;
  }
  if (v4 <= 0x9f) {
    v14 &= 0xf;
    v2 = 2;
    v13 = 0x90;
    goto label_10565b99c;
  }
  if (v4 <= 0xbf) {
    v14 &= 0x1f;
    v2 = 2;
    v13 = 0xa0;
    goto label_10565b99c;
  }
  v7 = v4;
  if (0xe0 <= v4)
    v7 = 0xe0;
  v13 = (char)v7;
  v2 = 2;
  if (0xd0 <= v7) {
    if (0xd2 <= v7) { // branch-flip
      if (v7 != 0xd2) { // branch-flip
        if (v7 != 0xd3) {
          v5 = v4;
          if (v7 != 0xe0) goto label_10565b99c;
          goto label_10565b998;
        }
        v6 = v10 - 9;
        if (v10 <= 8) goto label_10565b974;
        v10 = (*(unsigned long *)&v9[1] & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)&v9[1] & 0xff00ff00ff00ff) << 8;
        v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
        v4 = v10 >> 0x20;
        *a1 = (long)&v9[9];
        a1[1] = v6;
        if (!(v10 & 0xffffffff)) goto label_10565b758;
      }
      else {
        if (v10 <= 4) {
label_10565b974:
          v14 = v6;
          goto label_10565b978;
        }
        v4 = (*(unsigned int *)&v9[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v9[1] & 0xff00ff) << 8;
        v4 = v4 >> 0x10 | v4 << 0x10;
        *a1 = (long)&v9[5];
        a1[1] = v10 - 5;
        if (0 <= (int)v4) {
label_10565b758:
          *a0 = 0;
          a0[1] = v4;
          return;
        }
      }
      v5 = v4;
    }
    else if (v7 != 0xd0) { // branch-flip
      if (v7 != 0xd1) goto label_10565b99c;
      if (v10 <= 2) goto label_10565b978;
      v4 = (unsigned int)(*(unsigned short *)&v9[1] >> 8) | (*(unsigned short *)&v9[1] & 0xff00ff) << 8;
      v5 = v4 << 0x10;
      *a1 = (long)&v9[3];
      a1[1] = v10 - 3;
      if (0 <= v5) {
        *a0 = 0;
        a0[1] = v4;
        return;
      }
    }
    else {
      if (!v12) goto label_10565b980;
      v1 = v9[1];
      v5 = (unsigned int)(char)v1;
      v4 = (unsigned int)(char)v1;
      *a1 = (long)&v9[2];
      a1[1] = v10 - 2;
      if ('\0' <= (char)v1) goto label_10565b758;
    }
label_10565b998:
    v14 = v5;
    v2 = 3;
    goto label_10565b99c;
  }
  if (0xce <= v7) { // branch-flip
    if (v7 != 0xce) { // branch-flip
      if (v7 != 0xcf) goto label_10565b99c;
      if (9 <= v10) {
        v6 = (*(unsigned long *)&v9[1] & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)&v9[1] & 0xff00ff00ff00ff) << 8;
        v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
        v4 = v6 >> 0x20;
        *a1 = (long)&v9[9];
        a1[1] = v10 - 9;
        v5 = v4;
        if (!(v6 & 0xffffffff)) goto label_10565b758;
        goto label_10565b998;
      }
    }
    else {
      v12 = v10 - 5;
      if (5 <= v10) {
        v8 = &v9[5];
        v4 = (*(unsigned int *)&v9[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v9[1] & 0xff00ff) << 8;
        v4 = v4 >> 0x10 | v4 << 0x10;
label_10565b900:
        *a1 = (long)v8;
        a1[1] = v12;
        *a0 = 0;
        a0[1] = v4;
        return;
      }
    }
label_10565b978:
    *a1 = (long)&v9[v10];
  }
  else {
    if (v7 != 0xcc) {
      if (v7 != 0xcd) goto label_10565b99c;
      v12 = v10 - 3;
      if (3 <= v10) {
        v8 = &v9[3];
        v4 = (unsigned int)(*(unsigned short *)&v9[1] >> 8) | (*(unsigned short *)&v9[1] & 0xff00ff) << 8;
        goto label_10565b900;
      }
      goto label_10565b978;
    }
    if (v12) {
      v1 = v9[1];
      *a1 = (long)&v9[2];
      a1[1] = v10 - 2;
      *a0 = 0;
      a0[1] = (unsigned int)v1;
      return;
    }
  }
label_10565b980:
  a1[1] = 0;
  v2 = 1;
label_10565b99c:
  v15 = 0x1098d04b0;
  *(unsigned long *)&a0[2] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v2);
  *a0 = 1;
  return;
}
