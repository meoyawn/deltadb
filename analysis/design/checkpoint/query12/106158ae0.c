// Generated c pseudocode; not original source.
// Address: 0x106158ae0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs18_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_25HistoryCheckpointRegisterNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // w22
  int v2; // w25
  long v3; // stack - 0x178 | x0 | x22 | x8 | x9
  long v4; // stack - 0xf0 | x26
  char v5; // stack - 0xe8 | w28
  long v6; // stack - 0x170 | stack - 0xe0 | x2 | x20 | x8 | x9
  unsigned int v7; // stack - 0x9c | stack - 0xbc | w27 | w9
  char v8; // stack - 0xa0 | stack - 0xc0 | stack - 0xd0 | w8
  char v9 [16]; // stack - 0x160
  char v10 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x8
  long v11; // stack - 0xf0 | x22 | x23 | x26
  char v12; // stack - 0x161 | tmpzr | w8 | zr
  char v13 [16]; // stack - 0x131
  char *v14; // stack - 0xcc | stack - 0xd0 | w8 | w9
  char v15 [16]; // stack - 0x120
  char v16; // stack - 0x121 | w8
  long v17; // x0
  long v18; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x21
  long v19; // stack - 0xf0 | x0 | x23
  void *v20; // pc | x8
  unsigned long v21; // d0 | stack - 0x150
  undefined7 v22; // stack - 0x148
  char v23; // stack - 0x141 | stack - 0xd8
  undefined7 v24; // stack - 0x140 | stack - 0xd7
  unsigned long v25; // d0 | stack - 0x110
  undefined7 v26; // stack - 0x108
  char v27; // stack - 0x101 | stack - 0xd8
  undefined7 v28; // stack - 0x100 | stack - 0xd7
  char v29; // stack - 0xe8 | w24 | w28
  undefined7 v30; // stack - 0xe7
  long v31; // stack - 0x170 | stack - 0xe0 | x2 | x20 | x8 | x9
  char v32; // stack - 0x101 | stack - 0xd8
  undefined7 v33; // stack - 0x100 | stack - 0xd7
  long v34; // stack - 0xc8 | x10
  unsigned short v35; // stack - 0x9f | stack - 0xbf | stack - 0xcf | w9
  char v36; // stack - 0x9d | stack - 0xbd | stack - 0xcd | w9
  unsigned int v37; // stack - 0x9c | stack - 0xbc | stack - 0xcc | w27 | w9
  long v38; // stack - 0x98 | stack - 0xb8 | stack - 0xc8 | x10 | x21
  unsigned long v39; // stack - 0xb0 | x9
  long v40; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | stack - 0xf0 | x0 | x21 | x22 | x23
  char v41 [12]; // stack - 0x9c | stack - 0xbc | w27 | w9
  long v42; // stack - 0x98
  unsigned long v43; // stack - 0x90 | stack - 0xb0 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v8);
  if (v8 != '\xff') { // branch-flip
    v10[3] = v36;
    *(unsigned short *)&v10[1] = v35;
    v41 = SUB1612(*(unsigned __int128 *)v10,4);
    v10[0] = v8;
    v41 = v37;
    v42 = (void *)v38;
    v19 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v10);
  }
  else {
    v7 = v37;
    if (v37) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v10,0);
      }
      v12 = v1 == '\x01';
      __RINvXs2u_NtCs3D23YHuNlAj_7deltadb7historyNtB7_10RegisterIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v11,a1,&v12);
      v5 = v29;
      v19 = v11;
      if (v29 != '\xff') { // branch-flip
        v22 = (undefined7)((unsigned long)v31 >> 8);
        v21 = CONCAT17((char)v31,v30);
        v24 = v33;
        v23 = v32;
        if (v7 == 1) {
          v19 = __RNCINvXs9_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB8_16CowBTreeMapEntryuNtNtBa_5btree11BTreeNodeIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs3D23YHuNlAj_7deltadb();
          goto label_106158dd4;
        }
        if (v1) {
          *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v13,v10,1);
        }
        __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v14,a1);
        if ((char)v14 != '\xff') { // branch-flip
          v35 = *(unsigned short *)((char *)&v14 + 1);
          v36 = ((char *)&v14)[3];
          v8 = (char)v14;
          v37 = ((unsigned int *)&v14)[1];
          v38 = v34;
          v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v8);
        }
        else {
          __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v8,a1,((unsigned int *)&v14)[1]);
          *(long *)v10 = (long)CONCAT44(v37,CONCAT13(v36,CONCAT21(v35,v8)));
          v18 = v38;
          if (*(long *)v10 != (unsigned long *)0xffffffffffffffff) {
            v42 = (void *)v38;
            v43 = v39;
            __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v11,v10);
            v4 = v11;
            v18 = CONCAT71(v30,v29);
            if (v11) {
              v6 = v31;
              v3 = CONCAT71(v33,v32);
              if (3 <= v7) { // branch-flip
                if (v1) {
                  *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v15,v10,2);
                }
                v16 = v1 != '\0';
                __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v11,a1,&v16);
                if (v29 != '\x02') { // branch-flip
                  v26 = (undefined7)((unsigned long)v31 >> 8);
                  v25 = CONCAT17((char)v31,v30);
                  v2 = v7 - 3;
                  v27 = v32;
                  v28 = v33;
                  while( true ) {
                    if (!v2) {
                      *(unsigned long *)((long)a0 + 9) = v25;
                      *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v27,v26);
                      *(unsigned long *)((long)a0 + 0x29) = v21;
                      *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v23,v22);
                      *a0 = v11;
                      *(char *)&a0[1] = v29;
                      a0[3] = CONCAT71(v28,v27);
                      a0[4] = v19;
                      *(char *)&a0[5] = v5;
                      a0[7] = CONCAT71(v24,v23);
                      a0[8] = v4;
                      a0[9] = v18;
                      a0[10] = v6;
                      a0[0xb] = v3;
                      return;
                    }
                    v17 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                    if (v17) break;
                    v2 -= 1;
                  }
                }
                else {
                  v14 = (char *)0x1091c4c39;
                  v34 = 0x36;
                  *(unsigned long **)v10 = &v14;
                  v42 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942e0c9,v10);
                  v40 = v11;
                  *(unsigned long *)v10 = (unsigned long *)0xffffffffffffffff;
                  v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
                }
                *a0 = v17;
                *(char *)&a0[1] = 2;
                v20 = *(void **)(v4 + 0x20);
              }
              else {
                *a0 = __RNCINvXs18_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointRegisterNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs6_0Bb_();
                *(char *)&a0[1] = 2;
                v20 = *(void **)(v11 + 0x20);
              }
              (*v20)(v3,v18,v6);
              return;
            }
          }
        }
        v14 = (char *)0x1091c4c39;
        v34 = 0x36;
        v42 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long **)v10 = &v14;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942e094,v10);
        v40 = v18;
      }
      else {
        v14 = (char *)0x1091c4c39;
        v34 = 0x36;
        v42 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long **)v10 = &v14;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942e102,v10);
        v40 = v11;
      }
      *(unsigned long *)v10 = (unsigned long *)0xffffffffffffffff;
      v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
    }
    else {
      v19 = __RNCINvXs18_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointRegisterNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs4_0Bb_();
    }
  }
label_106158dd4:
  *a0 = v19;
  *(char *)&a0[1] = 2;
  return;
}
