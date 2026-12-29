// Generated c pseudocode; not original source.
// Address: 0x1055ec14c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB7_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(long *a0,unsigned long a1,char *a2) // return-dupe x8
{
  char v1; // w23
  unsigned long v2; // x27
  long v3; // x23
  unsigned int v4; // stack - 0x9c | stack - 0xbc | w25 | w9
  long v5; // stack - 0x1a0 | stack - 0x98 | stack - 0xb8 | x27 | x8 | x9
  long v6; // stack - 0x188 | stack - 0x98 | stack - 0xb8 | x8 | x9
  long v7; // stack - 0x1a8 | stack - 0x98 | stack - 0xb8 | x8 | x9
  long v8; // stack - 0xb8 | x22
  long v9; // stack - 0xb0 | x28
  char v10 [16]; // stack - 0xa0
  char v11; // stack - 0xa0 | stack - 0xc0 | w8
  char v12 [16]; // stack - 0x178
  char v13 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x22 | x8
  unsigned long v14; // stack - 0x168 | stack - 0xe8 | w8
  char v15; // stack - 0x179 | tmpzr | w8 | zr
  char v16 [16]; // stack - 0x15e
  char v17 [16]; // stack - 0x14d
  char v18 [16]; // stack - 0x13c
  char v19 [17]; // stack - 0x12b
  unsigned long v20; // stack - 0x18c | stack - 0xd0 | w8
  char v21; // stack - 0x12c | w8
  char v22 [16]; // stack - 0x11a
  char v23 [16]; // stack - 0x109
  char v24; // stack - 0x10a | w8
  char v25 [16]; // stack - 0xf8
  char v26; // stack - 0xf9 | w8
  long v27; // x0
  unsigned long v28; // x0 | x20
  long v29; // stack - 0x198 | stack - 0x98 | stack - 0xb8 | x0 | x22 | x9
  int v30; // w25
  unsigned int v31; // stack - 0x168 | stack - 0xe7 | w8
  undefined3 v32; // stack - 0x164
  char v33; // stack - 0x15f | w22
  char v34; // stack - 0x14e | w8
  char v35; // stack - 0x13d | w8
  unsigned long v36; // stack - 0xe0 | x20 | x26 | x28
  char v37; // stack - 0x1ac | stack - 0xd8 | w26 | w8
  unsigned long v38; // stack - 0xc8 | x20
  unsigned short v39; // stack - 0x9f | stack - 0xbf | w9
  char v40; // stack - 0x9d | stack - 0xbd | w9
  unsigned int v41; // stack - 0x9c | stack - 0xbc | w25 | w9
  long v42; // stack - 0x188 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x98 | stack - 0xb8 | x10 | x21 | x22 | x27 | x8 | x9
  long v43; // stack - 0xb0 | x24 | x28
  unsigned long v44; // stack - 0xa8 | stack - 0xc8 | stack - 0xe0 | x0 | x20 | x26 | x28
  char v45 [12]; // stack - 0x9c | stack - 0xbc | w25 | w9
  long v46; // stack - 0x98
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v11);
  if (v11 != '\xff') { // branch-flip
    v13[3] = v40;
    *(unsigned short *)&v13[1] = v39;
    v13[0] = v11;
    v45 = v41;
    v46 = (void *)v42;
    v29 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v13);
  }
  else {
    v4 = v41;
    if (v41) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v12,v13,0);
      }
      v15 = v1 == '\x01';
      __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v14,a1,&v15);
      if ((char)v14 == '\x01') {
        v20 = (char *)0x109117625;
        v38 = 0x1b;
        *(unsigned long **)v13 = &v20;
        v46 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,0x109413bc2,v13);
        v44 = v36;
        *(unsigned long *)v13 = (unsigned long *)0xffffffffffffffff;
        v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v11,v13);
        v14 = (char *)0x1091181bb;
        v36 = 0x30;
        v46 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
        *(unsigned long **)v13 = &v14;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,0x1094153e7,v13);
        v44 = v28;
        *(unsigned long *)v13 = (unsigned long *)0xffffffffffffffff;
        v29 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v11,v13);
        *a0 = -1;
        a0[1] = v29;
        return;
      }
      v32 = (undefined3)((unsigned long)v14 >> 0x28);
      v31 = *(unsigned int *)((char *)&v14 + 1);
      if (v4 != 1) { // branch-flip
        if (v1) {
          *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v16,v13,1);
        }
        v33 = v1 != '\0';
        __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECselsIFnXOfRf_12delta_remote(&v11,a1);
        memcpy(&v10,&v13,0x10);
        if (v11 != '\xff') {
          v13[3] = v40;
          *(unsigned short *)&v13[1] = v39;
          v45 = v41;
          v46 = (void *)SUB168(v10,8);
          v13[0] = v11;
          v44 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v13);
          v28 = 0x109416e86;
label_1055ec794:
          *(unsigned long **)v13 = &v14;
          v46 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
          v36 = 0x30;
          v14 = (char *)0x1091181bb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,v28,v13);
          *(unsigned long *)v13 = (unsigned long *)0xffffffffffffffff;
          v29 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v11,v13);
          *a0 = -1;
          a0[1] = v29;
          return;
        }
        v29 = v42;
        if (3 <= v4) { // branch-flip
          if (v1) {
            *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v17,v13,2);
          }
          v34 = v1 != '\0';
          __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECselsIFnXOfRf_12delta_remote(&v11,a1);
          memcpy(&v10,&v13,0x10);
          if (v11 != '\xff') {
            v13[3] = v40;
            *(unsigned short *)&v13[1] = v39;
            v45 = v41;
            v46 = (void *)SUB168(v10,8);
            v13[0] = v11;
            v44 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v13);
            v28 = 0x109416ec0;
            goto label_1055ec794;
          }
          v5 = v42;
          if (v4 != 3) { // branch-flip
            if (v1) {
              *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v18,v13,3);
            }
            v35 = v1 != '\0';
            __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECselsIFnXOfRf_12delta_remote(&v11,a1);
            memcpy(&v10,&v13,0x10);
            if (v11 != '\xff') {
              v13[3] = v40;
              *(unsigned short *)&v13[1] = v39;
              v45 = v41;
              v46 = (void *)SUB168(v10,8);
              v13[0] = v11;
              v44 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v13);
              v28 = 0x109416ef8;
              goto label_1055ec794;
            }
            v6 = v42;
            if (5 <= v4) { // branch-flip
              if (v1) {
                *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v19,v13,4);
              }
              v21 = v1 != '\0';
              __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v20,a1,&v21);
              if ((int)v20 == 1) {
                v28 = 0x109416f38;
                v44 = v38;
                goto label_1055ec794;
              }
              if (v4 != 5) { // branch-flip
                if (v1) {
                  *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v22,v13,5);
                }
                __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECselsIFnXOfRf_12delta_remote(&v11,a1);
                memcpy(&v10,&v13,0x10);
                if (v11 != '\xff') {
                  v13[3] = v40;
                  *(unsigned short *)&v13[1] = v39;
                  v45 = v41;
                  v46 = (void *)SUB168(v10,8);
                  v13[0] = v11;
                  v28 = 0x109416f76;
                  v44 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v13);
                  goto label_1055ec794;
                }
                v7 = v42;
                if (7 <= v4) {
                  if (v1) {
                    *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
                    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v23,v13,6);
                  }
                  v24 = v1 != '\0';
                  __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v13,a1,&v24);
                  __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdENtB5_5ErrorEINtB5_7ContextB1a_B2u_E12with_contextNtNtB1f_6string6StringNCINvXs6R_B1J_NtB1J_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0ECselsIFnXOfRf_12delta_remote(&v11,v13);
                  v8 = v42;
                  v2 = CONCAT44(v41,CONCAT13(v40,CONCAT21(v39,v11)));
                  if (v2 == -1) {
                    *a0 = -1;
                    a0[1] = v42;
                    return;
                  }
                  v9 = v43;
                  if (v4 != 7) { // branch-flip
                    if (v1) {
                      *(unsigned __int128 *)v13 = *(char (*)[16])&a2[1];
                      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v25,v13,7);
                    }
                    v26 = v1 != '\0';
                    __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v13,a1,&v26);
                    __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextB1a_NCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB2N_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0ECselsIFnXOfRf_12delta_remote(&v11,v13);
                    v3 = CONCAT44(v41,CONCAT13(v40,CONCAT21(v39,v11)));
                    if (v3 != -1) {
                      if (9 <= v4) {
                        v30 = v4 - 8;
                        do {
                          v27 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(a1);
                          if (v27) {
                            *a0 = -1;
                            a0[1] = v27;
                            if (v3)
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v3,1);
                            if (!v2)
                              return;
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2 << 5,8); // return-dupe
                            return;
                          }
                          v30 -= 1;
                        } while (v30);
                      }
                      *(unsigned int *)&a0[6] = v31;
                      *(unsigned int *)((long)a0 + 0x33) = CONCAT31(v32,((char *)&v31)[3]);
                      *a0 = v2;
                      a0[1] = v8;
                      a0[2] = v9;
                      a0[3] = v3;
                      a0[4] = v42;
                      a0[5] = v43;
                      *(unsigned long *)((long)a0 + 0x37) = v36;
                      ((char *)a0)[0x3f] = v37;
                      a0[8] = v29;
                      a0[9] = v5;
                      a0[10] = v6;
                      a0[0xb] = v7;
                      *(unsigned int *)&a0[0xc] = ((unsigned int *)&v20)[1];
                      return;
                    }
                    *a0 = -1;
                    a0[1] = v42;
                    if (!v2)
                      return;
                  }
                  else {
                    v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsl_0CselsIFnXOfRf_12delta_remote();
                    *a0 = -1;
                    a0[1] = v29;
                    if (!v2)
                      return;
                  }
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2 << 5,8);
                  return;
                }
                v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsk_0CselsIFnXOfRf_12delta_remote();
              }
              else {
                v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsj_0CselsIFnXOfRf_12delta_remote();
              }
            }
            else {
              v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsi_0CselsIFnXOfRf_12delta_remote();
            }
          }
          else {
            v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsh_0CselsIFnXOfRf_12delta_remote();
          }
        }
        else {
          v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsg_0CselsIFnXOfRf_12delta_remote();
        }
      }
      else {
        v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0CselsIFnXOfRf_12delta_remote();
      }
    }
    else {
      v29 = __RNCINvXs6R_NtCs3D23YHuNlAj_7deltadb7historyNtB9_30HistoryReplicationPackDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEse_0CselsIFnXOfRf_12delta_remote();
    }
  }
  *a0 = -1;
  a0[1] = v29;
  return;
}
