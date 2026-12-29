// Generated c pseudocode; not original source.
// Address: 0x1055ed4e0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB7_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(unsigned long *a0,unsigned char *a1,unsigned char *a2)
{
  unsigned char v1; // w23 | w25
  unsigned int v2; // stack - 0x9c | stack - 0xbc | w21 | w22 | w24 | w9
  bool v3; // tmp
  char v4 [4]; // q0 | stack - 0x180 | stack - 0x1a1 | stack - 0xa0 | stack - 0xc0 | stack - 0xe0 | stack - 0xf0 | w8 | x21 | x28 | x8 | x9
  unsigned char *v5; // d0 | stack - 0x158 | stack - 0x9c | stack - 0xa0 | stack - 0xbc | stack - 0xc0 | w21 | w22 | w24 | w25 | w8 | w9 | x22 | x27
  char v6 [16]; // q0 | stack - 0xf0
  char v7 [16]; // q0 | stack - 0xe0
  char v8 [16]; // q0 | stack - 0x1a1
  char v9 [16]; // stack - 0x190
  char v10 [16]; // q0 | stack - 0x180
  char v11 [16]; // stack - 0x138
  unsigned char *v12; // stack - 0x158 | stack - 0xc0 | x23 | x27
  char v13; // stack - 0x191 | w8
  unsigned char *v14; // d0 | stack - 0x158 | stack - 0x170 | stack - 0xa0 | stack - 0xc0 | x22 | x23
  int v15; // stack - 0x128 | w8
  char v16; // stack - 0x139 | w8
  char v17 [16]; // stack - 0x111
  char v18; // stack - 0x112 | w21
  char v19 [16]; // stack - 0x100
  char v20; // stack - 0x101 | w8
  unsigned char *v21; // stack - 0xd0
  long v22; // x0
  unsigned long v23; // stack - 0x90 | x0 | x26 | x8
  void *v24; // stack - 0x98 | x21
  unsigned long *v25; // stack - 0x88 | x22
  unsigned char *v26; // d0 | stack - 0xa0 | stack - 0xc0 | x22
  unsigned long v27; // stack - 0x90 | x23
  int v28; // stack - 0xbc | w22 | w24
  unsigned int v29; // stack - 0xbc | w25
  unsigned char *v30; // stack - 0x150 | stack - 0xb8 | x21 | x25
  unsigned int v31; // w27
  long v32; // x28
  unsigned char *v33; // q0 | stack - 0x150 | stack - 0x168 | stack - 0x98 | stack - 0xb8 | x0 | x20 | x21
  unsigned long v34; // stack - 0x148 | stack - 0x160 | x24
  unsigned char *v35; // stack - 0x150 | x21
  unsigned long v36; // stack - 0x148 | x24
  unsigned int v37; // stack - 0x124 | w23
  unsigned char *v38; // q0 | stack - 0x120 | stack - 0x98 | stack - 0xb8 | x0 | x20 | x21
  unsigned long v39; // stack - 0xc8
  unsigned char *v40; // q0 | stack - 0x150 | stack - 0x98 | stack - 0xb8 | x0 | x10 | x20 | x21 | x25
  unsigned int v41; // stack - 0x1a8 | stack - 0x90 | stack - 0xb0 | stack - 0xc8 | w10 | w11 | w9
  unsigned char v42; // stack - 0x8c | stack - 0xac | w10 | w11
  char v43; // stack - 0x8b | stack - 0xab | w8
  unsigned short v44; // stack - 0x8a | stack - 0xaa | w10 | w9
  unsigned char *v45; // stack - 0x98 | stack - 0xa8 | x0 | x21
  char v46 [12]; // stack - 0x9c | stack - 0xbc | w21 | w9
  void *v47; // stack - 0x1b0 | stack - 0x98 | stack - 0xd0 | x10 | x11 | x12 | x21 | x8 | x9
  unsigned long v48; // d0 | stack - 0x1a8 | stack - 0x90 | stack - 0xc8 | w10 | w11 | w8 | w9 | x23
  unsigned long *v49; // q0 | stack - 0x88 | x22
  
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECselsIFnXOfRf_12delta_remote(v4);
  if (((char *)&v48)[5] == '\x02') {
    *a0 = 0xffffffffffffffff;
    a0[1] = (unsigned long)*(unsigned long *)v4;
    return;
  }
  v25 = &v5;
  if (2 <= ((unsigned char *)&v48)[4]) { // branch-flip
    if (((unsigned char *)&v48)[4] != 2) { // branch-flip
      if ((((unsigned char *)&v48)[4] != 3) || (v48 & 0x10000000000)) goto label_1055ed6b8;
      v1 = *a2;
      v27 = v1;
      if (v1 == 1) {
        *(unsigned __int128 *)v4 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v6,v4,3);
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v5,a1);
      if ((char)v5 == '\xff') {
        v28 = ((int *)&v5)[1];
        if (((int *)&v5)[1]) {
          if (v1) {
            memcpy(&v4,&v6,0x10);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v4,0);
          }
          __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECselsIFnXOfRf_12delta_remote(v4,a1);
          v45 = (void *)*(unsigned char **)v4;
          if (((char *)&v48)[5] != '\x02') {
            v21 = (unsigned char *)v47;
            v39 = CONCAT44(((unsigned int *)&v39)[1],(unsigned int)v48);
            v24 = (void *)*(unsigned char **)v4; // branch-flip
            if (((char *)&v48)[4]) {
              if (((char *)&v48)[4] != '\x01') { // branch-flip
                if ((((char *)&v48)[4] == '\x02') && (v48 & 0x10000000000)) {
                  v3 = 0;
                  v31 = 2;
                  goto label_1055ed980;
                }
              }
              else if (!(v48 & 0x10000000000)) {
                if (v1) {
                  memcpy(&v4,&v7,0x10);
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v14,v4,1);
                }
                __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v5,a1);
                v2 = ((unsigned int *)&v5)[1];
                if ((char)v5 != '\xff') { // branch-flip
                  v46 = SUB1612(*(unsigned __int128 *)v4,4);
                  v4._1_3_ = (undefined3)((unsigned long)v5 >> 8);
                  v4[0] = (char)v5;
                  v46 = ((unsigned int *)&v5)[1];
                  v47 = (void *)v40;
                  v45 = (unsigned char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v4);
                }
                else {
                  v24 = (unsigned char *)(unsigned long)((unsigned int *)&v5)[1];
                  if (((unsigned int *)&v5)[1]) { // branch-flip
                    if (v1) {
                      v47 = (void *)v33;
                      *(unsigned long *)v4 = (unsigned char **)v14;
                      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v12 + 1,v4,0);
                    }
                    v12 = (unsigned char *)CONCAT71(SUB87(v12,1),v1 != 0);
                    __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v4,a1,&v12);
                    __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultmNtB5_5ErrorEINtB5_7ContextmB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs7q_NtCs3D23YHuNlAj_7deltadb7historyNtB2H_23FetchHistoryDeltasErrorNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0ECselsIFnXOfRf_12delta_remote(&v5,v4);
                    if ((int)v5 != 1) { // branch-flip
                      v29 = ((unsigned int *)&v5)[1];
                      do {
                        v2 -= 1;
                        if (!v2) {
                          v3 = 0;
                          v31 = 1;
                          v25 = NULL;
                          goto label_1055ed980;
                        }
                        v45 = (unsigned char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(a1);
                      } while (!v45);
                    }
                    else {
                      v45 = (void *)v40;
                    }
                  }
                  else {
                    v45 = (unsigned char *)__RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsi_0CselsIFnXOfRf_12delta_remote();
                  }
                }
                goto label_1055edc84;
              }
            }
            else if (v48 & 0x10000000000) {
              v3 = 0;
              v31 = 0;
              goto label_1055ed980;
            }
            v5 = (unsigned char *)*(unsigned char **)v4;
            v40 = (unsigned char *)v47;
            v41 = (unsigned int)v48;
            v42 = ((char *)&v48)[4];
            v43 = ((char *)&v48)[5];
            v44 = ((unsigned short *)&v48)[3];
            __RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECselsIFnXOfRf_12delta_remote(v4,a1,&v5);
            v45 = v47;
            if (*(long *)v4) {
              v31 = 3;
              v3 = 1;
              v24 = v47;
              v25 = v49;
              v27 = v48;
              v32 = (long)*(long *)v4;
label_1055ed980:
              do {
                v28 -= 1;
                if (!v28) {
                  *a0 = 0x8000000000000003;
                  *(unsigned int *)&a0[1] = v31;
                  ((unsigned int *)a0)[3] = v29;
                  a0[2] = v32;
                  a0[3] = (unsigned long)v24;
                  a0[4] = v27;
                  a0[5] = (unsigned long)v25;
                  return;
                }
                v22 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(a1);
              } while (!v22);
              *a0 = 0xffffffffffffffff;
              a0[1] = v22;
              if (v3) {
                (**(void **)(v32 + 0x20))(v25,v24,v27);
                return;
              }
              return;
            }
          }
label_1055edc84:
          v12 = (unsigned char *)0x109118489;
          v35 = (unsigned char *)0x2c;
          *(unsigned long **)v4 = (unsigned long *)&v12;
          v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x109414e06,v4);
          *(unsigned long *)v4 = (unsigned char **)0xffffffffffffffff;
          v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v5,v4);
          *a0 = 0xffffffffffffffff;
          a0[1] = v23;
          return;
        }
        v23 = __RNCINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB9_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0CselsIFnXOfRf_12delta_remote();
        goto label_1055eda9c;
      }
    }
    else {
      if (v48 & 0x10000000000) goto label_1055ed6b8;
      v1 = *a2;
      v30 = (unsigned char *)(unsigned long)v1;
      if (v1 == 1) {
        *(unsigned __int128 *)v4 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v10,v4,2);
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v5,a1);
      if ((char)v5 == '\xff') {
        v2 = ((unsigned int *)&v5)[1];
        v14 = (unsigned char *)0xffffffffffffffff;
        v12 = (unsigned char *)0xffffffffffffffff;
        if (((unsigned int *)&v5)[1]) { // branch-flip
          if (v1) {
            memcpy(&v4,&v10,0x10);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v4,0);
          }
          v16 = v1 != 0;
          __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v15,a1,&v16);
          if (v15 != 1) { // branch-flip
            if (v2 == 1) {
              v23 = __RNCINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB9_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs1_0CselsIFnXOfRf_12delta_remote();
              *a0 = 0xffffffffffffffff;
              a0[1] = v23;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history30HistoryReplicationPackDownloadEEECselsIFnXOfRf_12delta_remote(&v12);
              return;
            }
            if (v1) {
              memcpy(&v4,&v10,0x10);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v17,v4,1);
            }
            v18 = v1 != 0;
            __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v4,a1,&v18);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtB5_5ErrorEINtB5_7ContextB1a_B2z_E12with_contextNtNtB1f_6string6StringNCINvXs7w_B1J_NtB1J_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0ECselsIFnXOfRf_12delta_remote(&v5,v4);
            a2 = v40;
            v26 = v5;
            v38 = a1;
            if (v5 != (unsigned char *)0xffffffffffffffff) {
              v23 = CONCAT26(v44,CONCAT15(v43,CONCAT14(v42,v41)));
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchEEECselsIFnXOfRf_12delta_remote(&v14);
              v14 = v26;
              v33 = a2;
              if (3 <= v2) { // branch-flip
                if (v1) {
                  memcpy(&v4,&v10,0x10);
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v19,v4,2);
                }
                v20 = v1 != 0;
                __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history30HistoryReplicationPackDownloadENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v4,a1,&v20);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history30HistoryReplicationPackDownloadENtB5_5ErrorEINtB5_7ContextB1a_B2M_E12with_contextNtNtB1f_6string6StringNCINvXs7w_B1J_NtB1J_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0ECselsIFnXOfRf_12delta_remote(&v5,v4);
                if (v5 == (unsigned char *)0xffffffffffffffff) {
                  v38 = a2;
                  goto label_1055edb74;
                }
                v32 = CONCAT26(v44,CONCAT15(v43,CONCAT14(v42,v41)));
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history30HistoryReplicationPackDownloadEEECselsIFnXOfRf_12delta_remote(&v12);
                v12 = v5;
                for (v28 = v2 - 3; v30 = v40, v28; v28 = v28 + -1) {
                  v22 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(a1);
                  if (v22) goto label_1055edabc;
                }
              }
              else {
                v5 = (unsigned char *)0xffffffffffffffff;
              }
              v47 = (void *)a2;
              *(unsigned char **)v4 = (unsigned char **)v26;
              if (v5 != (unsigned char *)0xffffffffffffffff) {
                *a0 = (unsigned long)v26;
                a0[1] = (unsigned long)a2;
                a0[2] = v23;
                a0[3] = (unsigned long)v5;
                a0[4] = (unsigned long)v30;
                a0[5] = v32;
                *(unsigned int *)&a0[6] = v37;
                return;
              }
              v23 = __RNCINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB9_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0CselsIFnXOfRf_12delta_remote();
              *a0 = 0xffffffffffffffff;
              a0[1] = v23;
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(v4);
              if (!v26)
                return;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,(long)v26 * 0x60,8); // return-dupe
              return;
            }
          }
          else {
            v21 = (unsigned char *)0x109118489;
            v39 = 0x2c;
            *(unsigned char ***)v4 = &v21;
            v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x1094173f8,v4);
            v26 = (unsigned char *)0xffffffffffffffff;
            v45 = (void *)v38;
            *(unsigned long *)v4 = (unsigned char **)0xffffffffffffffff;
            v40 = (unsigned char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v5,v4);
          }
label_1055edb74:
          *a0 = 0xffffffffffffffff;
          a0[1] = (unsigned long)v40;
          a2 = v38;
        }
        else {
          v26 = (unsigned char *)0xffffffffffffffff;
          v22 = __RNCINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB9_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0CselsIFnXOfRf_12delta_remote();
label_1055edabc:
          *a0 = 0xffffffffffffffff;
          a0[1] = v22;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history30HistoryReplicationPackDownloadEEECselsIFnXOfRf_12delta_remote(&v12);
        }
        if (v26 == (unsigned char *)0xffffffffffffffff)
          return;
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&v14);
        if (!v26)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,(long)v26 * 0x60,8);
        return;
      }
    }
  }
  else {
    if (((unsigned char *)&v48)[4]) {
      if ((((unsigned char *)&v48)[4] == 1) && (v48 & 0x10000000000)) {
        *a0 = 0x8000000000000001;
        return;
      }
label_1055ed6b8:
      v5 = (unsigned char *)*(unsigned long *)v4;
      v40 = (unsigned char *)v47;
      v41 = (unsigned int)v48;
      v42 = ((unsigned char *)&v48)[4];
      v43 = ((char *)&v48)[5];
      v44 = ((unsigned short *)&v48)[3];
      __RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECselsIFnXOfRf_12delta_remote(v4,a1,&v5);
      if (!*(long *)v4) {
        *a0 = 0xffffffffffffffff;
        a0[1] = (unsigned long)v47;
        return;
      }
      a0[3] = v48;
      a0[4] = (unsigned long)v49;
      *a0 = 0x8000000000000004;
      a0[1] = (unsigned long)*(long *)v4;
      a0[2] = (unsigned long)v47;
      return;
    }
    if (v48 & 0x10000000000) goto label_1055ed6b8;
    v1 = *a2;
    if (v1 == 1) {
      *(unsigned __int128 *)v4 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v4,0);
    }
    __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v5,a1);
    if ((char)v5 == '\xff') {
      v14 = (unsigned char *)0xffffffffffffffff;
      if (!((int *)&v5)[1]) {
        v23 = __RNCINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB9_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs1_0CselsIFnXOfRf_12delta_remote();
        *a0 = 0xffffffffffffffff;
        a0[1] = v23;
        return;
      }
      if (v1) {
        memcpy(&v4,&v8,0x10);
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v4,0);
      }
      v13 = v1 != 0;
      __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v12,a1,&v13);
      if (v12 != (unsigned char *)0xffffffffffffffff) { // branch-flip
        v14 = v12;
        v33 = v35;
        v34 = v36;
        v28 = ((int *)&v5)[1];
        do {
          v28 -= 1;
          if (!v28) {
            *a0 = 0x8000000000000000;
            a0[1] = (unsigned long)v12;
            a0[2] = (unsigned long)v35;
            a0[3] = v36;
            return;
          }
          v22 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(a1);
        } while (!v22);
        *a0 = 0xffffffffffffffff;
        a0[1] = v22;
      }
      else {
        v21 = (unsigned char *)0x109118489;
        v39 = 0x2c;
        *(unsigned char ***)v4 = &v21;
        v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x1094173c2,v4);
        v45 = (void *)v35;
        *(unsigned long *)v4 = (unsigned char **)0xffffffffffffffff;
        v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v5,v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v23;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchEEECselsIFnXOfRf_12delta_remote(&v14);
      return;
    }
  }
  v46 = SUB1612(*(unsigned __int128 *)v4,4);
  v4._1_3_ = (undefined3)((unsigned long)v5 >> 8);
  v4[0] = (char)v5;
  v46 = ((unsigned int *)&v5)[1];
  v47 = (void *)v40;
  v23 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v4);
label_1055eda9c:
  *a0 = 0xffffffffffffffff;
  a0[1] = v23;
  return;
}
