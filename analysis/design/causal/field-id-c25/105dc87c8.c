// Generated c pseudocode; not original source.
// Address: 0x105dc87c8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(unsigned char *a0,long *a1)
{
  unsigned char v1; // w13
  long v2; // x21
  unsigned long v3; // stack - 0x80 | x20
  unsigned char v4; // stack - 0x60 | w8 | w9
  char v5 [24]; // stack - 0x78
  unsigned long v6; // x0
  unsigned char *v7; // x1 | x19 | x8
  unsigned long v8; // x8
  unsigned int v9; // w10 | w20 | w8 | w9
  unsigned char *v10; // x10 | x22 | x9
  char v11; // w10
  unsigned long v12; // x11
  char v13; // stack - 0x5f | w10
  char v14; // stack - 0x5e
  unsigned int v15; // stack - 0x5d
  char v16; // stack - 0x59
  undefined7 v17; // stack - 0x58
  char v18; // stack - 0x51
  unsigned long v19; // stack - 0x50
  void *v20; // stack - 0x48
  
  v12 = a1[1];
  if (v12) { // branch-flip
    v10 = (unsigned char *)*a1;
    v1 = *v10;
    v9 = v1;
    v7 = (unsigned char *)(unsigned long)v9;
    *a1 = (long)&v10[1];
    a1[1] = v12 - 1;
    if ('\0' <= (char)v1) { // branch-flip
      v13 = 0;
label_105dc8918:
      v4 = 2;
    }
    else if (0x90 <= v9) { // branch-flip
      if (0xa0 <= v9) { // branch-flip
        if (0xc0 <= v9) {
          if (0xe0 <= v9)
            v9 = 0xe0;
          v13 = (char)v9;
          if (v9 != 0xc6) { // branch-flip
            if (v9 != 0xc5) {
              if (v9 != 0xc4) goto label_105dc8918;
              if (v12 - 1) {
                v7 = &v10[2];
                v9 = v10[1];
                v8 = v12 - 2;
                goto label_105dc8888;
              }
label_105dc8970:
              a1[1] = 0;
              v4 = 1;
              goto label_105dc8978;
            }
            v8 = v12 - 3;
            if (v12 <= 2) goto label_105dc8968;
            v7 = &v10[3];
            v9 = (unsigned int)(*(unsigned short *)&v10[1] >> 8) | (*(unsigned short *)&v10[1] & 0xff00ff) << 8;
          }
          else {
            v8 = v12 - 5;
            if (v12 <= 4) {
label_105dc8968:
              v7 = &v10[v12];
              *a1 = (long)v7;
              goto label_105dc8970;
            }
            v7 = &v10[5];
            v9 = (*(unsigned int *)&v10[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v10[1] & 0xff00ff) << 8;
            v9 = v9 >> 0x10 | v9 << 0x10;
          }
label_105dc8888:
          *a1 = (long)v7;
          a1[1] = v8;
          v3 = v9;
          if (0x10 <= v9) { // branch-flip
            v16 = (char)((unsigned long)&v3 >> 0x38);
            v15 = (unsigned int)((unsigned long)&v3 >> 0x18);
            v14 = (char)((unsigned long)&v3 >> 0x10);
            v13 = (char)((unsigned long)&v3 >> 8);
            v4 = (unsigned char)&v3;
            v18 = 0;
            v17 = 0x106d3c274;
            v19 = 0x1091dd048;
            v20 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x109435e7c,&v4);
            v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v5);
          }
          else {
            v17 = 0;
            v16 = 0;
            v15 = 0;
            v14 = 0;
            v13 = 0;
            v4 = 0;
            v2 = v8 - v3;
            if (v3 <= v8) {
              v10 = &v7[v3];
              if (v9 != 1) // branch-flip
                memcpy(&v4,v7,v3);
              else {
                v4 = *v7;
              }
              *a1 = (long)v10;
              a1[1] = v2;
              a0[1] = v9;
              *(unsigned long *)&a0[2] = CONCAT17(v16,CONCAT43(v15,CONCAT12(v14,CONCAT11(v13,v4))));
              *(unsigned long *)&a0[9] = CONCAT71(v17,v16);
              *a0 = 0;
              return;
            }
            *a1 = (long)&v7[v8];
            a1[1] = 0;
            v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(0x10993a900);
          }
          goto label_105dc8998;
        }
        v4 = 2;
        v13 = 0xa0;
        v7 = (unsigned char *)(unsigned long)(v9 & 0x1f);
      }
      else {
        v4 = 2;
        v13 = 0x90;
        v7 = (unsigned char *)(unsigned long)(v9 & 0xf);
      }
    }
    else {
      v4 = 2;
      v13 = 0x80;
      v7 = (unsigned char *)(unsigned long)(v9 & 0xf);
    }
  }
  else {
    v4 = 0;
    v7 = a0;
    v13 = v11;
  }
label_105dc8978:
  v14 = SUB81(v7,0);
  v18 = 0;
  v17 = 0x10993a900;
  v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v4);
label_105dc8998:
  *(unsigned long *)&a0[8] = v6;
  *a0 = 1;
  return;
}
