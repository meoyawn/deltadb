// Generated c pseudocode; not original source.
// Address: 0x10616f97c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB6_11InsertionIdNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(long *a0,unsigned long *a1,char *a2) // return-dupe
{
  char v1; // w26
  char v2 [16]; // stack - 0x90
  char v3; // stack - 0x90 | stack - 0xb0 | w8
  char v4 [16]; // stack - 0x120
  char v5 [2]; // q0 | stack - 0x8f | stack - 0x90 | stack - 0xaf | stack - 0xb0 | w10 | w11 | w8 | w9 | x8
  char *v6; // stack - 0xf8 | x23
  char v7; // stack - 0x121 | tmpzr | w8 | zr
  char v8 [16]; // stack - 0xd0
  char *v9; // stack - 0xc0
  long v10; // x0
  char *v11; // x0 | x20
  unsigned char v12; // stack - 0x8e | w11 | w8
  unsigned char v13; // w9
  unsigned char v14; // w9
  unsigned char v15; // stack - 0x8f | w11 | w8 | w9
  char v16; // w21
  int v17; // w22
  unsigned long v18; // d0 | stack - 0x110
  undefined7 v19; // stack - 0x108
  char v20; // stack - 0x101 | stack - 0xe0
  undefined7 v21; // stack - 0x100 | stack - 0xdf
  char v22; // stack - 0xf0 | w25
  undefined7 v23; // stack - 0xef
  unsigned long v24; // stack - 0xe8
  char v25; // stack - 0xe0
  undefined7 v26; // stack - 0xdf
  unsigned long v27; // stack - 0xb8
  unsigned short v28; // stack - 0x8f | stack - 0xaf | w9
  char v29; // stack - 0x8d | stack - 0xad | w9
  unsigned int v30; // stack - 0x8c | stack - 0xac | w24 | w9
  unsigned long v31; // stack - 0x88 | stack - 0xa8 | x10
  char *v32; // stack - 0x98 | stack - 0xf8 | x0 | x20 | x23
  unsigned char v33; // stack - 0x8e | w11 | w8
  char v34; // stack - 0x8d | stack - 0xad | w9
  char v35 [13]; // stack - 0x8d
  char v36 [12]; // stack - 0x8c | stack - 0xac | w24 | w9
  unsigned long v37; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v3);
  if (v3 != '\xff') {
    v34 = v29;
    *(unsigned short *)&v5[1] = v28;
    v36 = SUB1612(*(unsigned __int128 *)v5,4);
    v5[0] = v3;
    v36 = v30;
    v37 = (void *)v31;
    v10 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v5);
    goto label_10616fc30;
  }
  if (!v30) {
    v10 = __RNCINvXs37_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_22CheckpointReplayOpKindNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsa_0Bb_();
    goto label_10616fc30;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v4,v5,0);
  }
  v7 = v1 == '\x01';
  __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v6,a1,&v7);
  v32 = v6;
  if (v22 != '\x02') { // branch-flip
    v19 = (undefined7)((unsigned long)v24 >> 8);
    v18 = CONCAT17((char)v24,v23);
    v21 = v26;
    v20 = v25;
    if (v30 == 1) {
      v10 = __RNCINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB8_11InsertionIdNtNtBa_5delta12LocalDeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Ba_();
      goto label_10616fc30;
    }
    v15 = v13;
    if (v1) {
      *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v5,1);
      v15 = v14;
    }
    memcpy(&v2,&v5,0x10);
    if (a1[1]) { // branch-flip
      v12 = *(unsigned char *)*a1;
      *a1 = (unsigned long)&((unsigned char *)*a1)[1];
      a1[1] = a1[1] + -1;
      if ('\0' <= (char)v12) { // branch-flip
        v15 = 0;
label_10616fb8c:
        v5[0] = 2;
      }
      else if (0x90 <= v12) { // branch-flip
        if (0xa0 <= v12) { // branch-flip
          if (0xc0 <= v12) {
            v15 = v12;
            if (0xe0 <= v12)
              v15 = 0xe0;
            if (v15 == 0xc2) {
              v16 = 0;
label_10616fac4:
              if (3 <= v30) {
                v17 = v30 - 2;
                do {
                  v10 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                  if (v10) goto label_10616fc30;
                  v17 -= 1;
                } while (v17);
              }
              *(unsigned long *)((long)a0 + 9) = v18;
              *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v20,v19);
              a0[3] = CONCAT71(v21,v20);
              *a0 = (long)v6;
              *(char *)&a0[1] = v22;
              *(char *)&a0[4] = v16;
              return;
            }
            if (v15 == 0xc3) {
              v16 = 1;
              goto label_10616fac4;
            }
            goto label_10616fb8c;
          }
          v12 &= 0x1f;
          v5[0] = 2;
          v15 = 0xa0;
        }
        else {
          v12 &= 0xf;
          v5[0] = 2;
          v15 = 0x90;
        }
      }
      else {
        v12 &= 0xf;
        v5[0] = 2;
        v15 = 0x80;
      }
    }
    else {
      v5[0] = 0;
      v12 = 0;
    }
    v5[1] = v15;
    v35 = SUB1613(v2,3);
    v33 = v12;
    v37 = (void *)0x10993a900;
    v11 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v5);
    v6 = (char *)0x1091d4471;
    v23 = 0;
    v22 = '3';
    v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(char ***)v5 = &v6;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x1094342c6,v5);
    v32 = v11;
  }
  else {
    v9 = (char *)0x1091d4471;
    v27 = 0x33;
    v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(char ***)v5 = &v9;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10942e1a0,v5);
  }
  *(unsigned long *)v5 = (char **)0xffffffffffffffff;
  v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v3,v5);
label_10616fc30:
  *a0 = v10;
  *(char *)&a0[4] = 2;
  return;
}
