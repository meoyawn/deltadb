// Generated c pseudocode; not original source.
// Address: 0x105d3d600; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs3F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateTimelineDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long *a1,char *a2)
{
  char *v1; // stack - 0x160
  long v2; // stack - 0x150
  unsigned long v3; // stack - 0xc8 | x20
  unsigned int v4; // stack - 0x9c | w27 | w9
  long v5; // stack - 0x150 | x11
  char v6; // stack - 0x180 | stack - 0xa0 | w8
  unsigned long v7; // stack - 0x9c | stack - 0xa0 | w27 | w8 | w9 | x8
  char v8 [16]; // stack - 0x1a1
  char *v9; // stack - 0xd0 | w26 | w8
  char v10; // stack - 0x1a2 | tmpzr | w8 | zr
  char v11 [16]; // stack - 0x190
  char v12; // stack - 0x191 | tmpzr | w21 | zr
  char *v13; // stack - 0xc0
  long v14; // stack - 0x158 | x0 | x10
  char *v15; // stack - 0x118 | x1 | x22
  char *v16; // x9
  char *v17; // stack - 0x160 | x9
  char *v18; // x9
  char *v19; // x9
  long v20; // x10
  long v21; // x10
  long v22; // x10
  long v23; // x11
  long v24; // x11
  long v25; // x11
  long v26; // x12
  long v27; // x12
  long v28; // x12
  long v29; // x12
  long v30; // x12
  long v31; // stack - 0x140 | x24
  unsigned long v32; // stack - 0x120 | x25
  unsigned int v33; // stack - 0xcc | w26
  int v34; // w27
  char v35; // stack - 0x178 | w28 | w8
  char v36 [16]; // q0 | stack - 0x180
  long v37; // stack - 0x148 | stack - 0x200 | x0 | x12 | x8
  long v38; // stack - 0x150 | stack - 0x1f8 | x11 | x2
  long v39; // stack - 0x158 | stack - 0x1f0 | x1 | x10
  char *v40; // stack - 0x160 | stack - 0x1e8 | x8 | x9
  char v41 [16]; // q0 | stack - 0x138 | stack - 0x1e0
  long v42; // stack - 0x128 | stack - 0x1d0 | x8
  unsigned long v43; // d0 | stack - 0x1c0
  undefined7 v44; // stack - 0x16f | stack - 0x1b8
  char v45; // stack - 0x168 | stack - 0x1b1
  undefined7 v46; // stack - 0x167 | stack - 0x1b0
  unsigned short v47; // stack - 0x17f | stack - 0x9f | w9
  char v48; // stack - 0x17d | stack - 0x9d | w9
  unsigned int v49; // stack - 0x17c | stack - 0x9c | w27 | w9
  char v50; // stack - 0x178 | w28
  undefined7 v51; // stack - 0x177
  char v52; // stack - 0x170
  undefined7 v53; // stack - 0x16f
  char v54; // stack - 0x168
  undefined7 v55; // stack - 0x167
  char *v56; // stack - 0x160 | x9
  long v57; // stack - 0x158 | x10
  long v58; // stack - 0x150 | x11
  long v59; // stack - 0x148 | x8
  long v60; // stack - 0x140 | x24
  char v61 [16]; // q0 | stack - 0x138
  long v62; // stack - 0x128 | x8
  unsigned long v63; // stack - 0x120 | x25
  char *v64; // stack - 0x118 | x22
  long v65; // d0 | stack - 0x110 | stack - 0x1e0
  long v66; // q0 | stack - 0x108 | stack - 0x1d8
  long v67; // stack - 0x100 | stack - 0x128 | stack - 0x1d0 | x8
  unsigned long v68; // d0 | stack - 0x1c0 | stack - 0xf0
  undefined7 v69; // stack - 0x16f | stack - 0x1b8 | stack - 0xe8
  char v70; // stack - 0x168 | stack - 0x1b1 | stack - 0xe1
  undefined7 v71; // stack - 0x167 | stack - 0x1b0 | stack - 0xe0
  unsigned long v72; // stack - 0xc8 | x20
  unsigned long v73; // stack - 0xb8
  char *v74; // stack - 0xa8 | x21
  void *v75; // stack - 0x178 | stack - 0x98 | x10
  unsigned long v76; // stack - 0x88 | stack - 0xc8 | x20
  
  v15 = &v6;
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v7,a1);
  v4 = ((unsigned int *)&v7)[1];
  if ((char)v7 != '\xff') {
    v47 = *(unsigned short *)((char *)&v7 + 1);
    v48 = ((char *)&v7)[3];
    v6 = v7;
    v49 = ((unsigned int *)&v7)[1];
    v51 = (undefined7)((unsigned long)v75 >> 8);
    v50 = (char)v75;
    v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v6);
    goto label_105d3d818;
  }
  if (((unsigned int *)&v7)[1]) { // branch-flip
    if (!a1[1]) {
label_105d3d984:
      v14 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_105d3d818:
      *a0 = v14;
      *(char *)&a0[1] = 0xff;
      return;
    }
    v17 = &((char *)*a1)[1];
    if (*(char *)*a1 != '\xc0') {
      v35 = *a2;
      if (v35 == '\x01') {
        v36 = *(char (*)[16])&a2[1];
        v51 = SUB167(v36,9);
        v50 = SUB161(v36,8);
        v49 = SUB164(v36,4);
        v48 = SUB161(v36,3);
        v47 = SUB162(v36,1);
        v6 = SUB161(v36,0);
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,&v6,0);
      }
      v10 = v35 == '\x01';
      __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v9,a1,&v10);
      if ((int)v9 != 1) {
        v17 = v18;
        v14 = v21;
        v5 = v24;
        v30 = v27;
        v33 = ((unsigned int *)&v9)[1];
        v1 = v56;
        v2 = v58;
        goto label_105d3d6ec;
      }
      v3 = v72;
      v13 = "deltadb::history::CreateTimelineDeltadeltadb::git::GitIdentitydeltadb::history::SetSerializedVersionDeltadeltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
      v73 = 0x25;
      v49 = (unsigned long)&v13 >> 0x20;
      v48 = (char)((unsigned long)&v13 >> 0x18);
      v47 = (unsigned short)((unsigned long)&v13 >> 8);
      v6 = (char)&v13;
      v51 = 0x1062ff8;
      v50 = 'L';
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x109430d3a,&v6);
      v76 = v3;
      v49 = 0xffffffff;
      v48 = 0xff;
      v47 = 0xffff;
      v6 = '\xff';
      v14 = -0x90;
      v15 = &v6;
label_105d3d970:
      v14 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&(&Stackfffffffffffffff0)[v14],v15);
      goto label_105d3d818;
    }
    v33 = 0;
    *a1 = (unsigned long)v17;
    a1[1] = a1[1] + -1;
    v14 = 0xc0;
    v5 = v23;
    v30 = v26;
    v1 = v56;
    v2 = v58;
label_105d3d6ec:
    v58 = v5;
    v5 = v58;
    if (v4 != 1) {
      if (!a1[1]) goto label_105d3d984;
      v56 = &((char *)*a1)[1];
      if (*(char *)*a1 != '\xc0') { // branch-flip
        v35 = *a2;
        v56 = v1;
        v58 = v2;
        if (v35 == '\x01') {
          v36 = *(char (*)[16])&a2[1];
          v51 = SUB167(v36,9);
          v50 = SUB161(v36,8);
          v49 = SUB164(v36,4);
          v48 = SUB161(v36,3);
          v47 = SUB162(v36,1);
          v6 = SUB161(v36,0);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,&v6,1);
        }
        v12 = v35 == '\x01';
        __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history20TimelineForkMetadataENtB6_9Versioned16decode_versionedRShEB1a_(&v6,a1,&v12);
        a2 = (char *)CONCAT44(v49,CONCAT13(v48,CONCAT21(v47,v6)));
        if (v50 == '\xff') {
          v9 = "deltadb::history::CreateTimelineDeltadeltadb::git::GitIdentitydeltadb::history::SetSerializedVersionDeltadeltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
          v72 = 0x25;
          v7 = &v9;
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x109430cfd,&v7);
          v7 = (unsigned long *)0xffffffffffffffff;
          v14 = -0xb0;
          v15 = (char *)&v7;
          v74 = a2;
          goto label_105d3d970;
        }
        v43 = CONCAT17(v52,v51);
        v44 = v53;
        v46 = v55;
        v45 = v54;
        v39 = v57;
        v40 = v56;
        v37 = v59;
        v38 = v58;
        memcpy(&v41,&v61,0x10);
        v42 = v62;
        v30 = v28;
        v15 = v64;
        v31 = v60;
        v32 = v63;
        v35 = v50;
        if (3 <= v4) goto label_105d3d7bc;
      }
      else {
        *a1 = (unsigned long)v56;
        a1[1] = a1[1] + -1;
        v35 = '\xff';
        if (3 <= v4) { // branch-flip
label_105d3d7bc:
          v34 = v4 - 2;
          do {
            v14 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (v14) {
              *a0 = v14;
              *(char *)&a0[1] = 0xff;
              if (v35 == '\x02')
                return;
              if (v35 != '\xff') {
                if (2 <= v32)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v32 << 5,8);
                (**(void **)&v40[0x20])(v37,v39,v38);
                return;
              }
              return;
            }
            v34 -= 1;
            v56 = v19;
            v57 = v22;
            v58 = v25;
            v30 = v29;
            v64 = v15;
          } while (v34);
        }
        else {
          v57 = 0xc0;
          v64 = v15;
        }
      }
      v17 = v56;
      v14 = v57;
      v5 = v58;
      v15 = v64;
      if (v35 != '\xff') {
        v68 = v43;
        v69 = v44;
        v71 = v46;
        v70 = v45;
        v65 = *(unsigned long *)v41;
        v66 = *(unsigned long *)&v41[8];
        v67 = v42;
        goto label_105d3d7e0;
      }
    }
  }
  else {
    v33 = 0;
    v17 = v16;
    v14 = v20;
    v5 = v23;
    v30 = v26;
  }
  v37 = v30;
  v38 = v5;
  v39 = v14;
  v40 = v17;
  v35 = '\x02';
  v64 = v15;
label_105d3d7e0:
  *a0 = (long)a2;
  *(char *)&a0[1] = v35;
  *(unsigned long *)((long)a0 + 9) = v68;
  *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v70,v69);
  a0[3] = CONCAT71(v71,v70);
  a0[4] = (long)v40;
  a0[5] = v39;
  a0[6] = v38;
  a0[7] = v37;
  a0[8] = v31;
  a0[9] = v65;
  a0[10] = v66;
  a0[0xb] = v67;
  a0[0xc] = v32;
  a0[0xd] = (long)v64;
  *(unsigned int *)&a0[0xe] = v33;
  return;
}
