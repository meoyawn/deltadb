// Generated c pseudocode; not original source.
// Address: 0x105dcd4ac; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(unsigned char *a0,long *a1)
{
  unsigned char v1; // w13
  unsigned long v2; // stack - 0x70 | x11
  unsigned long v3; // stack - 0x50
  char v4 [24]; // stack - 0x68
  unsigned long v5; // q0 | x0
  unsigned char *v6; // x19 | x8
  char v7; // stack - 0x50 | w9
  unsigned int v8; // w10 | w8 | w9
  unsigned char *v9; // x10 | x9
  char v10; // stack - 0x4f | w10
  unsigned long v11; // x10
  unsigned long v12; // x11
  void *v13; // stack - 0x48
  unsigned long v14; // stack - 0x40
  void *v15; // stack - 0x38
  char *v16; // sp | stack - 0x30 | x9
  void *v17; // stack - 0x28
  
  v16 = &v2;
  v12 = a1[1];
  if (v12) { // branch-flip
    v9 = (unsigned char *)*a1;
    v1 = *v9;
    v8 = v1;
    v6 = (unsigned char *)(unsigned long)v8;
    *a1 = (long)&v9[1];
    a1[1] = v12 - 1;
    if ('\0' <= (char)v1) { // branch-flip
      v10 = 0;
label_105dcd5b8:
      v7 = 2;
    }
    else if (0x90 <= v8) { // branch-flip
      if (0xa0 <= v8) { // branch-flip
        if (0xc0 <= v8) {
          if (0xe0 <= v8)
            v8 = 0xe0;
          v10 = (char)v8;
          if (v8 != 0xc6) { // branch-flip
            if (v8 != 0xc5) {
              if (v8 != 0xc4) goto label_105dcd5b8;
              if (v12 - 1) {
                v6 = &v9[2];
                v8 = v9[1];
                v11 = v12 - 2;
                goto label_105dcd564;
              }
label_105dcd610:
              a1[1] = 0;
              v7 = 1;
              goto label_105dcd618;
            }
            v11 = v12 - 3;
            if (v12 <= 2) goto label_105dcd608;
            v6 = &v9[3];
            v8 = (unsigned int)(*(unsigned short *)&v9[1] >> 8) | (*(unsigned short *)&v9[1] & 0xff00ff) << 8;
          }
          else {
            v11 = v12 - 5;
            if (v12 <= 4) {
label_105dcd608:
              v10 = (char)v11;
              v6 = &v9[v12];
              *a1 = (long)v6;
              goto label_105dcd610;
            }
            v6 = &v9[5];
            v8 = (*(unsigned int *)&v9[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v9[1] & 0xff00ff) << 8;
            v8 = v8 >> 0x10 | v8 << 0x10;
          }
label_105dcd564:
          *a1 = (long)v6;
          a1[1] = v11;
          v2 = v8;
          if (v8 != 0x14) { // branch-flip
            v3 = 0x1091dd070;
            v13 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            v14 = 0x1091dd070;
            v15 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            v17 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x109435f45,&v3);
            v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v4);
          }
          else {
            if (0x14 <= v11) {
              *a1 = (long)&v6[0x14];
              a1[1] = v11 - 0x14;
              v5 = *(unsigned long *)&v6[8];
              *(unsigned long *)&a0[1] = *(unsigned long *)v6;
              *(unsigned long *)&a0[9] = v5;
              *(unsigned int *)&a0[0x11] = *(unsigned int *)&v6[0x10];
              *a0 = 0;
              return;
            }
            *a1 = (long)&v6[v11];
            a1[1] = 0;
            v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(0x10993a900);
          }
          goto label_105dcd638;
        }
        v7 = 2;
        v10 = 0xa0;
        v6 = (unsigned char *)(unsigned long)(v8 & 0x1f);
      }
      else {
        v7 = 2;
        v10 = 0x90;
        v6 = (unsigned char *)(unsigned long)(v8 & 0xf);
      }
    }
    else {
      v7 = 2;
      v10 = 0x80;
      v6 = (unsigned char *)(unsigned long)(v8 & 0xf);
    }
  }
  else {
    v7 = 0;
    v6 = a0;
  }
label_105dcd618:
  v3 = CONCAT71(CONCAT52(SUB85(v3,3),CONCAT11((char)v6,v10)),v7);
  v13 = (void *)0x10993a900;
  v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v3);
label_105dcd638:
  *(unsigned long *)&a0[8] = v5;
  *a0 = 1;
  return;
}
