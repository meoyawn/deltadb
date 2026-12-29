// Generated c pseudocode; not original source.
// Address: 0x10096135c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1m_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB7_10FragmentIdNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1,char *a2) // return-dupe
{
  char v1; // w25
  char v2 [15]; // stack - 0x120 | stack - 0xf8 | stack - 0xff
  unsigned int v3; // stack - 0x9c | stack - 0xbc | w23 | w9
  unsigned int v4; // stack - 0x9c | stack - 0xbc | w27 | w9
  char v5 [16]; // stack - 0xa0
  char v6 [16]; // q0 | stack - 0x170
  char v7; // stack - 0xa0 | stack - 0xc0 | w8
  char v8 [4]; // q0 | stack - 0x170 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w10 | w11 | w8 | w9 | x8
  char v9 [16]; // stack - 0x130
  long v10; // stack - 0x108 | x24
  char v11; // stack - 0x131 | w8
  char v12 [16]; // stack - 0xe0
  char v13 [16]; // stack - 0x141
  unsigned long v14; // stack - 0xd0
  long v15; // stack - 0x108 | stack - 0xa8 | x0 | x20 | x24
  unsigned long v16; // x0
  unsigned char v17; // stack - 0x9e | w11 | w8
  unsigned char v18; // w9
  unsigned char v19; // w9
  unsigned char v20; // stack - 0x9f | w11 | w8 | w9
  int v21; // w22 | w27
  char v22; // stack - 0xa0 | w10 | w28
  unsigned long v23; // d0 | stack - 0x160
  undefined7 v24; // stack - 0x158
  char v25; // stack - 0x111 | stack - 0x151 | stack - 0xf0
  undefined7 v26; // stack - 0x110 | stack - 0x150 | stack - 0xef
  char v27; // stack - 0x111 | stack - 0xf0
  undefined7 v28; // stack - 0x110 | stack - 0xef
  char v29; // stack - 0x100 | w26
  undefined7 v30; // stack - 0xff
  unsigned long v31; // stack - 0xf8
  char v32; // stack - 0xf0
  undefined7 v33; // stack - 0xef
  unsigned long v34; // stack - 0xc8
  unsigned short v35; // stack - 0x9f | stack - 0xbf | w9
  char v36; // stack - 0x9d | stack - 0xbd | w9
  unsigned int v37; // stack - 0x9c | stack - 0xbc | w23 | w27 | w9
  long v38; // stack - 0x98 | stack - 0xb8 | x10 | x21 | x9
  long v39; // stack - 0x108 | stack - 0xa8 | x0 | x20 | x24
  char v40 [12]; // stack - 0x9c | stack - 0xbc | w23 | w27 | w9
  long v41; // stack - 0x98
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs8hsSsqM5tuH_9delta_app(&v7,a1);
  if (v7 != '\xff') {
    v8[3] = v36;
    *(unsigned short *)&v8[1] = v35;
    v8[0] = v7;
    v40 = v37;
    v41 = (void *)v38;
    v15 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs8hsSsqM5tuH_9delta_app(v8);
    goto label_100961744;
  }
  v3 = v37;
  if (!v37) {
    v15 = __RNCINvXs1m_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB9_10FragmentIdNtNtBb_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Cs8hsSsqM5tuH_9delta_app();
    goto label_100961744;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v6,v8,0);
  }
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs8hsSsqM5tuH_9delta_app(&v7,a1);
  if (v7 != '\xff') { // branch-flip
    v8[3] = v36;
    *(unsigned short *)&v8[1] = v35;
    v8[0] = v7;
    v40 = v37;
    v41 = (void *)v38;
    v15 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs8hsSsqM5tuH_9delta_app(v8);
label_1009616f4:
    v16 = 0x109353310;
  }
  else {
    v4 = v37;
    if (!v37) {
      v15 = __RNCINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB8_11InsertionIdNtNtBa_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Cs8hsSsqM5tuH_9delta_app();
      goto label_1009616f4;
    }
    if (v1) {
      memcpy(&v8,&v6,0x10);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v8,0);
    }
    v11 = v1 != '\0';
    __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECs8hsSsqM5tuH_9delta_app(&v10,a1,&v11);
    v15 = v10;
    if (v29 == '\x02') {
      v14 = 0x107767d9f;
      v34 = 0x33;
      v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      *(unsigned long **)v8 = &v14;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x1093561d2,v8);
      v39 = v15;
label_1009616e0:
      *(unsigned long *)v8 = (long *)0xffffffffffffffff;
      v15 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs8hsSsqM5tuH_9delta_app(&v7,v8);
      goto label_1009616f4;
    }
    *(unsigned long *)&v2[7] = v31;
    memcpy(&v2,&v30,7);
    v28 = v33;
    v27 = v32;
    if (v4 == 1) {
      v15 = __RNCINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB8_11InsertionIdNtNtBa_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs8hsSsqM5tuH_9delta_app();
      goto label_1009616f4;
    }
    v20 = v18;
    if (v1) {
      memcpy(&v8,&v6,0x10);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v12,v8,1);
      v20 = v19;
    }
    if (!a1[1]) {
      v22 = 0;
      v17 = 0;
label_100961684:
      *(long *)v8 = (long)(CONCAT71(SUB167(*(unsigned __int128 *)v8,3),v17) << 0x10);
      v41 = (void *)0x1095775d8;
      v8[1] = v20;
      v8[0] = v22;
      v15 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs8hsSsqM5tuH_9delta_app(v8);
      v10 = 0x107767d9f;
      v30 = 0;
      v29 = '3';
      v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      *(long **)v8 = &v10;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x10935619b,v8);
      v39 = v15;
      goto label_1009616e0;
    }
    v17 = *(unsigned char *)*a1;
    *a1 = (unsigned long)&((unsigned char *)*a1)[1];
    a1[1] = a1[1] + -1;
    if ('\0' <= (char)v17) {
      v20 = 0;
label_100961650:
      v22 = 2;
      goto label_100961684;
    }
    if (v17 <= 0x8f) {
      v17 &= 0xf;
      v22 = 2;
      v20 = 0x80;
      goto label_100961684;
    }
    if (v17 <= 0x9f) {
      v17 &= 0xf;
      v22 = 2;
      v20 = 0x90;
      goto label_100961684;
    }
    if (v17 <= 0xbf) {
      v17 &= 0x1f;
      v22 = 2;
      v20 = 0xa0;
      goto label_100961684;
    }
    v20 = v17;
    if (0xe0 <= v17)
      v20 = 0xe0;
    if (v20 != 0xc2) { // branch-flip
      if (v20 != 0xc3) goto label_100961650;
      v22 = 1;
    }
    else {
      v22 = 0;
    }
    if (3 <= v4) {
      v21 = v4 - 2;
      do {
        v15 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs8hsSsqM5tuH_9delta_app(a1);
        if (v15) goto label_1009616f4;
        v21 -= 1;
      } while (v21);
    }
    v24 = SUB157(v2._0_15_,8);
    v23 = SUB158(v2._0_15_,0);
    v26 = v28;
    v25 = v27;
    if (v3 == 1) {
      v15 = __RNCINvXs1m_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB9_10FragmentIdNtNtBb_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs8hsSsqM5tuH_9delta_app();
      goto label_100961744;
    }
    if (v1) {
      *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v13,v8,1);
    }
    __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECs8hsSsqM5tuH_9delta_app(&v7,a1);
    memcpy(&v5,&v8,0x10);
    if (v7 == '\xff') {
      if (3 <= v3) {
        v21 = v3 - 2;
        do {
          v15 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs8hsSsqM5tuH_9delta_app(a1);
          if (v15) goto label_100961744;
          v21 -= 1;
        } while (v21);
      }
      *(char *)&a0[2] = v29;
      *(unsigned long *)((long)a0 + 0x11) = v23;
      *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v25,v24);
      a0[4] = CONCAT71(v26,v25);
      *a0 = v38;
      a0[1] = v10;
      *(char *)&a0[5] = v22;
      return;
    }
    v8[3] = v36;
    *(unsigned short *)&v8[1] = v35;
    v40 = v37;
    v41 = (void *)SUB168(v5,8);
    v8[0] = v7;
    v15 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs8hsSsqM5tuH_9delta_app(v8);
    v16 = 0x1093532da;
  }
  *(long **)v8 = &v10;
  v30 = 0;
  v29 = 0x3c;
  v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v10 = 0x107767460;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,v16,v8);
  *(unsigned long *)v8 = (long *)0xffffffffffffffff;
  v39 = v15;
  v15 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs8hsSsqM5tuH_9delta_app(&v7,v8);
label_100961744:
  *a0 = v15;
  *(char *)&a0[5] = 2;
  return;
}
