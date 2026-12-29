// Generated c pseudocode; not original source.
// Address: 0x105d3db08; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB7_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x6
{
  char v1; // w27
  unsigned int v2; // stack - 0x10c | w24 | w9
  char v3; // stack - 0x98 | w25
  char v4; // stack - 0x110 | w8
  char v5 [16]; // stack - 0x190
  char v6; // stack - 0x110 | stack - 0xa0 | w8
  char v7; // stack - 0x191 | tmpzr | w8 | zr
  char v8 [16]; // stack - 0x168
  char v9; // stack - 0x169 | w8
  long v10 [3]; // q0 | stack - 0x150 | stack - 0x1d0 | x21
  char *v11; // stack - 0x108 | stack - 0xe0 | x8
  char v12 [16]; // stack - 0x120
  char v13; // stack - 0x121 | w8
  unsigned long v14 [3]; // stack - 0x1b0
  char *v15; // stack - 0x158
  char *v16; // stack - 0xb8
  long v17; // x0 | x20 | x27
  long v18; // x0
  char *v19; // stack - 0x108 | x19 | x22
  int v20; // w24
  long v21; // stack - 0x100 | stack - 0xf8 | x23 | x28
  char v22 [16]; // q0 | stack - 0xa0
  long v23; // d0 | stack - 0x1d0
  long v24; // q0 | stack - 0x1c8
  unsigned long v25; // d1 | stack - 0x180
  undefined7 v26; // stack - 0x178
  char v27; // stack - 0x171 | stack - 0x88
  undefined7 v28; // stack - 0x170 | stack - 0x87
  long v29; // stack - 0x138 | stack - 0x1c0 | x8
  unsigned long v30; // stack - 0x130 | x26
  unsigned short v31; // stack - 0x10f | w9
  char v32; // stack - 0x10d | w9
  unsigned int v33; // stack - 0x10c | w24 | w9
  char *v34; // stack - 0x108 | stack - 0x98 | x10 | x19 | x22 | x8
  long v35; // stack - 0x100 | x28
  long v36; // stack - 0xf8 | x0 | x20 | x23
  char v37 [16]; // q1 | stack - 0xf0
  unsigned long v38; // stack - 0xd0
  char v39 [16]; // q1 | stack - 0xc8 | stack - 0xf0
  unsigned long v40; // stack - 0xb0
  char *v41; // stack - 0x108 | stack - 0xa8 | x8
  unsigned short v42; // stack - 0x10f | stack - 0x9f | w9
  char v43; // stack - 0x10d | stack - 0x9d | w9
  unsigned int v44; // stack - 0x10c | stack - 0x9c | w24 | w9
  char v45; // stack - 0x98 | w25
  undefined7 v46; // stack - 0x97
  unsigned long v47; // stack - 0x90
  char v48; // stack - 0x88
  undefined7 v49; // stack - 0x87
  char v50 [16]; // stack - 0xd8
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v4);
  if (v4 != '\xff') { // branch-flip
    v42 = v31;
    v43 = v32;
    v6 = v4;
    v44 = v33;
    v46 = (undefined7)((unsigned long)v34 >> 8);
    v45 = (char)v34;
    v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v6);
  }
  else {
    v2 = v33;
    v14[0] = 0xffffffffffffffff;
    if (!v33) {
      v17 = __RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0Bb_();
      *a0 = -1;
      a0[1] = v17;
      return;
    }
    v1 = *a2;
    if (v1 == '\x01') {
      v22 = *(char (*)[16])&a2[1];
      v46 = SUB167(v22,9);
      v45 = SUB161(v22,8);
      v44 = SUB164(v22,4);
      v43 = SUB161(v22,3);
      v42 = SUB162(v22,1);
      v6 = SUB161(v22,0);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v5,&v6,0);
    }
    v7 = v1 == '\x01';
    __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v6,a1,&v7);
    v3 = v45;
    v21 = CONCAT44(v44,CONCAT13(v43,CONCAT21(v42,v6)));
    if (v45 != '\x02') { // branch-flip
      v26 = (undefined7)((unsigned long)v47 >> 8);
      v25 = CONCAT17((char)v47,v46);
      v28 = v49;
      v27 = v48;
      if (v2 == 1) {
label_105d3dbe0:
        v17 = __RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0Bb_();
        *a0 = -1;
        a0[1] = v17;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEEEB1y_(v14);
        return;
      }
      v17 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
      if (v17) goto label_105d3dbd8;
      if (v2 <= 2) goto label_105d3dbe0;
      if (v1) {
        v22 = *(char (*)[16])&a2[1];
        v46 = SUB167(v22,9);
        v45 = SUB161(v22,8);
        v44 = SUB164(v22,4);
        v43 = SUB161(v22,3);
        v42 = SUB162(v22,1);
        v6 = SUB161(v22,0);
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,&v6,2);
      }
      v9 = v1 != '\0';
      __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v4,a1,&v9);
      if (CONCAT44(v33,CONCAT13(v32,CONCAT21(v31,v4))) != 1) {
        memcpy(&v39,&v37,0x10);
        v11 = v34;
        __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(v10,&v11);
        if (v2 != 3) { // branch-flip
          if (v1) {
            v22 = *(char (*)[16])&a2[1];
            v46 = SUB167(v22,9);
            v45 = SUB161(v22,8);
            v44 = SUB164(v22,4);
            v43 = SUB161(v22,3);
            v42 = SUB162(v22,1);
            v6 = SUB161(v22,0);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v12,&v6,3);
          }
          v13 = v1 != '\0';
          __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtB6_9Versioned16decode_versionedRShEB15_(&v6,a1,&v13);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtB5_5ErrorEINtB5_7ContextB1a_B2u_E12with_contextNtNtB1f_6string6StringNCINvXs3h_B1J_NtB1J_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0EB1L_(&v4,&v6);
          v17 = CONCAT44(v33,CONCAT13(v32,CONCAT21(v31,v4)));
          if (v17 != -1) {
            if (v2 <= 4) {
label_105d3dbe0:
              v23 = (long)*(unsigned __int128 *)((char *)&v10 + 8);
              v24 = SUB168(*(unsigned __int128 *)((char *)&v10 + 8),8);
              *(unsigned long *)((long)a0 + 0x21) = v25;
              *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v27,v26);
              a0[6] = CONCAT71(v28,v27);
              a0[7] = v10[0];
              a0[8] = v23;
              a0[9] = v24;
              a0[10] = v29;
              a0[0xb] = v30;
              *a0 = v17;
              a0[1] = (long)v34;
              a0[2] = v35;
              a0[3] = v21;
              *(char *)&a0[4] = v3;
              return;
            }
            v20 = v2 - 4;
label_105d3dcf4:
            v18 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (!v18) goto label_105d3dd00;
            *a0 = -1;
            a0[1] = v18;
            if (v35) {
              v19 = v34;
              v21 = v35;
              do {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v19);
                v19 = &v19[0x110];
                v21 -= 1;
              } while (v21);
            }
            if (v17)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v17 * 0x110,8);
            goto label_105d3de18;
          }
          *a0 = -1;
          a0[1] = (long)v34;
label_105d3de18:
          if (v30 <= 1)
            return;
        }
        else {
          v17 = __RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Bb_();
          *a0 = -1;
          a0[1] = v17;
          if (v30 < 2)
            return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10[0],v30 << 5,8);
        return;
      }
      v16 = "failed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
      v40 = 0x24;
      v41 = v34;
      v44 = 0xffffffff;
      v43 = 0xff;
      v42 = 0xffff;
      v6 = '\xff';
      v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v16,&v6);
      v11 = s_1091c5d1f;
      v50 = CONCAT88(v38,0x23);
      v44 = (unsigned long)&v11 >> 0x20;
      v43 = (char)((unsigned long)&v11 >> 0x18);
      v42 = (unsigned short)((unsigned long)&v11 >> 8);
      v6 = (char)&v11;
      v46 = 0x1062ff8;
      v45 = 0x4c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942fe81,&v6);
      v36 = v17;
    }
    else {
      v15 = s_1091c5d1f;
      v10[0] = 0x23;
      v44 = (unsigned long)&v15 >> 0x20;
      v43 = (char)((unsigned long)&v15 >> 0x18);
      v42 = (unsigned short)((unsigned long)&v15 >> 8);
      v6 = (char)&v15;
      v46 = 0x1062ff8;
      v45 = 0x4c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942e102,&v6);
      v36 = v21;
    }
    v44 = 0xffffffff;
    v43 = 0xff;
    v42 = 0xffff;
    v6 = '\xff';
    v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v4,&v6);
  }
label_105d3dbd8:
  *a0 = -1;
  a0[1] = v17;
  return;
label_105d3dd00:
  v20 -= 1;
  if (!v20) goto label_105d3dbe0;
  goto label_105d3dcf4;
}
