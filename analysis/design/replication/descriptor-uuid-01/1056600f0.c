// Generated c pseudocode; not original source.
// Address: 0x1056600f0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(unsigned char *a0,long *a1)
{
  unsigned char v1; // w13
  unsigned int *v2; // stack - 0x30 | x9
  unsigned int v3; // stack - 0x4c | w9
  char v4 [24]; // stack - 0x48
  unsigned long v5; // q0 | x0
  unsigned char *v6; // x19 | x8
  char v7; // stack - 0x30 | w9
  unsigned char *v8; // x10 | x9
  char v9; // stack - 0x2f | w10
  unsigned int v10; // w10 | w8
  unsigned long v11; // x10
  unsigned long v12; // x11
  void *v13; // stack - 0x28
  
  v12 = a1[1];
  if (v12) { // branch-flip
    v8 = (unsigned char *)*a1;
    v1 = *v8;
    v10 = v1;
    v6 = (unsigned char *)(unsigned long)v10;
    *a1 = (long)&v8[1];
    a1[1] = v12 - 1;
    if ('\0' <= (char)v1) { // branch-flip
      v9 = 0;
label_1056601f0:
      v7 = 2;
    }
    else if (0x90 <= v10) { // branch-flip
      if (0xa0 <= v10) { // branch-flip
        if (0xc0 <= v10) {
          if (0xe0 <= v10)
            v10 = 0xe0;
          v9 = (char)v10;
          if (v10 != 0xc6) { // branch-flip
            if (v10 != 0xc5) {
              if (v10 != 0xc4) goto label_1056601f0;
              if (v12 - 1) {
                v6 = &v8[2];
                v3 = v8[1];
                v11 = v12 - 2;
                goto label_1056601a8;
              }
label_105660248:
              a1[1] = 0;
              v7 = 1;
              goto label_105660250;
            }
            v11 = v12 - 3;
            if (v12 <= 2) goto label_105660240;
            v6 = &v8[3];
            v3 = (unsigned int)(*(unsigned short *)&v8[1] >> 8) | (*(unsigned short *)&v8[1] & 0xff00ff) << 8;
          }
          else {
            v11 = v12 - 5;
            if (v12 <= 4) {
label_105660240:
              v9 = (char)v11;
              v6 = &v8[v12];
              *a1 = (long)v6;
              goto label_105660248;
            }
            v6 = &v8[5];
            v10 = (*(unsigned int *)&v8[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v8[1] & 0xff00ff) << 8;
            v3 = v10 >> 0x10 | v10 << 0x10;
          }
label_1056601a8:
          *a1 = (long)v6;
          a1[1] = v11;
          if (v3 != 0x10) { // branch-flip
            v2 = &v3;
            v13 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x109419a4c,&v2);
            v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECselsIFnXOfRf_12delta_remote(v4);
          }
          else {
            if (0x10 <= v11) {
              *a1 = (long)&v6[0x10];
              a1[1] = v11 - 0x10;
              v5 = *(unsigned long *)&v6[8];
              *(unsigned long *)&a0[1] = *(unsigned long *)v6;
              *(unsigned long *)&a0[9] = v5;
              *a0 = 0;
              return;
            }
            *a1 = (long)&v6[v11];
            a1[1] = 0;
            v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCselsIFnXOfRf_12delta_remote(0x1098d04b0);
          }
          goto label_105660270;
        }
        v7 = 2;
        v9 = 0xa0;
        v6 = (unsigned char *)(unsigned long)(v10 & 0x1f);
      }
      else {
        v7 = 2;
        v9 = 0x90;
        v6 = (unsigned char *)(unsigned long)(v10 & 0xf);
      }
    }
    else {
      v7 = 2;
      v9 = 0x80;
      v6 = (unsigned char *)(unsigned long)(v10 & 0xf);
    }
  }
  else {
    v7 = 0;
    v6 = a0;
  }
label_105660250:
  v2 = (unsigned int *)CONCAT71(CONCAT52(SUB85(v2,3),CONCAT11((char)v6,v9)),v7);
  v13 = (void *)0x1098d04b0;
  v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v2);
label_105660270:
  *(unsigned long *)&a0[8] = v5;
  *a0 = 1;
  return;
}
