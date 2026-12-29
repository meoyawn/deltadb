// Generated c pseudocode; not original source.
// Address: 0x105d43714; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs4r_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long *a1,char *a2) // return-dupe x7
{
  char v1; // w22
  int v2; // w22
  void *v3; // stack - 0x138 | stack - 0x1d8 | x8
  long *v4; // stack - 0x190 | stack - 0xd0 | x22
  unsigned int v5; // stack - 0x13c | stack - 0x9c | w23 | w9
  unsigned long v6; // stack - 0x13c | stack - 0x140 | stack - 0x9c | stack - 0xa0 | w23 | w8 | w9 | x8
  char v7 [16]; // stack - 0x17c
  char v8 [4]; // d0 | q0 | stack - 0x140 | stack - 0xa0 | w8 | x20 | x8
  char *v9; // stack - 0x16c | stack - 0xc0 | w8
  char v10; // stack - 0x17d | tmpzr | w8 | zr
  char v11 [16]; // stack - 0x161
  char v12; // stack - 0x162 | w20
  char v13 [16]; // stack - 0x150
  long *v14; // stack - 0x190 | stack - 0xd0 | x22
  char v15; // stack - 0x151 | w8
  long *v16; // stack - 0x190 | stack - 0xd0 | x22 | x8
  long v17; // tmp_ldxn | x8
  long v18; // stack - 0x188 | stack - 0xc8 | x0 | x21 | x26
  long v19; // stack - 0xb8 | tmp_ldxn | x0 | x20 | x28 | x8
  long v20; // x10
  long v21; // x10
  long v22; // x10
  long v23; // x11
  long v24; // x11
  long v25; // x11
  long v26; // stack - 0x140 | x20
  long v27; // d1 | stack - 0x130 | x24
  long v28; // q1 | stack - 0x118 | x27
  long v29; // d1 | stack - 0x120 | stack - 0x1e8 | x11 | x19 | x21 | x8
  long v30; // stack - 0x128 | stack - 0x1e0 | x1 | x10 | x9
  long v31; // stack - 0x138 | stack - 0x1d8 | x10 | x19 | x8 | x9
  unsigned long v32; // stack - 0x110 | stack - 0x1d0 | x9
  long v33; // stack - 0x108 | stack - 0x1c8 | x0 | x8
  char v34 [16]; // q0 | stack - 0x100 | stack - 0x1c0
  long v35; // d1 | stack - 0x1b0 | stack - 0xf0
  long v36; // q1 | stack - 0x1a8 | stack - 0xe8
  long v37; // stack - 0x1a0 | stack - 0xe0 | x10 | x8
  long v38; // stack - 0x188 | stack - 0xc8 | x21 | x26 | x9
  unsigned int v39; // stack - 0x16c | stack - 0xbf | w10 | w8
  undefined3 v40; // stack - 0x168
  char v41 [12]; // stack - 0x13c | stack - 0x9c | w23 | w9
  void *v42; // q0 | stack - 0x138 | stack - 0x1d8 | stack - 0x98 | x10 | x8 | x9
  long v43; // stack - 0x130 | x24
  long v44; // q1 | stack - 0x128 | stack - 0x1e0 | x10 | x9
  long v45; // stack - 0x120 | stack - 0x1e8 | x8
  long v46; // stack - 0x118 | x27
  unsigned long v47; // d0 | stack - 0x110 | stack - 0x1d0 | x9
  long v48; // q0 | stack - 0x108 | stack - 0x1c8 | x8
  char v49 [16]; // d0 | q0 | stack - 0x100 | stack - 0x1c0
  long v50; // d1 | stack - 0x1b0 | stack - 0xf0
  long v51; // q1 | stack - 0x1a8 | stack - 0xe8
  long v52; // stack - 0x1a0 | stack - 0xe0 | x8
  long v53; // stack - 0x188 | stack - 0xc8 | x21 | x26
  long v54; // stack - 0xb8 | x20 | x28
  char v55; // stack - 0xb0 | w21
  long v56; // stack - 0xa8
  void *v57; // stack - 0x138 | stack - 0x98 | x10
  long v58; // stack - 0x188 | stack - 0x88 | stack - 0xb8 | stack - 0xc8 | x20 | x21 | x26 | x28
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v6,a1);
  v5 = ((unsigned int *)&v6)[1];
  if ((char)v6 != '\xff') {
    v41 = SUB1612(*(unsigned __int128 *)v8,4);
    v8._1_3_ = (undefined3)((unsigned long)v6 >> 8);
    v8[0] = (char)v6;
    v41 = ((unsigned int *)&v6)[1];
    v42 = v57;
    v19 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v8);
label_105d43970:
    *a0 = -3;
    a0[1] = v19;
    return;
  }
  v16 = NULL;
  if (!((unsigned int *)&v6)[1]) {
    v19 = __RNCINvXs4r_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CreateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0Bb_();
    goto label_105d43970;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v8,0);
  }
  v10 = v1 == '\x01';
  __RINvXs7_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_17LocalRepositoryIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v9,a1,&v10);
  v19 = v54;
  if ((char)v9 == '\x01') {
    v14 = (long *)0x1091c5ee8;
    v53 = 0x25;
    *(long ***)v8 = &v14;
    v42 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x109431a58,v8);
    v58 = v19;
    *(unsigned long *)v8 = (long **)0xffffffffffffffff;
    v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
    v26 = -3;
    *a0 = -3;
    a0[1] = v19;
    v31 = (void *)v20;
    v29 = v23;
label_105d43c78:
    if (v16) {
      v19 = *v16;
      *v16 = v19 + -1;
      LORelease();
label_105d43abc:
      if (v19 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb10repository15RepositoryEntryE9drop_slowBL_(&v16);
      }
    }
    if (v26 + 3UL <= 1)
      return;
label_105d43aec:
    if (2 <= v26 + 1UL)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v26,1);
    if (0xfffffffffffffffe <= (unsigned long)(v30 - 1U)) { // branch-flip
      if (v32 <= 1)
        return;
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v30,1);
      if (v32 <= 1)
        return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v32 * 0x14,1);
    return;
  }
  v40 = (undefined3)((unsigned long)v9 >> 0x28);
  v39 = *(unsigned int *)((char *)&v9 + 1);
  if (v5 != 1) {
    if (!a1[1]) {
      v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
      v26 = -3;
      *a0 = -3;
      a0[1] = v19;
      v31 = (void *)v22;
      v29 = v25;
      goto label_105d43c78;
    }
    if (*(char *)*a1 != '\xc0') { // branch-flip
      if (v1) {
        *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v8,1);
      }
      v12 = v1 != '\0';
      __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git7GitHeadENtB6_9Versioned16decode_versionedRShEB1a_(v8,a1,&v12);
      v26 = (long)*(long *)v8;
      v3 = v42;
      if (*(long *)v8 == (long **)0xfffffffffffffffd) {
        v14 = (long *)0x1091c5ee8;
        v53 = 0x25;
        v6 = &v14;
        v57 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x1094319e9,&v6);
        v56 = (long)v3;
        v6 = (long **)0xffffffffffffffff;
        v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v9,&v6);
        *a0 = -3;
        a0[1] = v19;
        v31 = (void *)v21;
        v29 = v24;
        goto label_105d43c78;
      }
      v31 = v42;
      v29 = v45;
      v30 = v44;
      v32 = v47;
      v33 = v48;
      memcpy(&v34,&v49,0x10);
      v35 = v50;
      v36 = v51;
      v37 = v52;
      v27 = v43;
      v28 = v46;
    }
    else {
      *a1 = (unsigned long)&((char *)*a1)[1];
      a1[1] = a1[1] + -1;
      v26 = -3;
    }
    if (3 <= v5) {
      if (v1) {
        *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v13,v8,2);
      }
      v15 = v1 != '\0';
      __RINvXsx_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc4sync3ArcSNtNtCs3D23YHuNlAj_7deltadb10repository15RepositoryEntryENtB6_9Versioned16decode_versionedRShEB17_(&v14,a1,&v15);
      v18 = v53;
      v4 = v14;
      if (!v14) {
        v9 = (char *)0x1091c5ee8;
        v54 = 0x25;
        *(unsigned long **)v8 = (unsigned long *)&v9;
        v42 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x109431a21,v8);
        v58 = v18;
        *(unsigned long *)v8 = (long **)0xffffffffffffffff;
        v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
        *a0 = -3;
        a0[1] = v19;
        goto label_105d43c78;
      }
      if (v16) {
        v17 = *v16;
        *v16 = v17 + -1;
        LORelease();
        if (v17 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb10repository15RepositoryEntryE9drop_slowBL_(&v16);
        }
      }
      v16 = v4;
      v38 = v18;
      for (v2 = v5 - 3; v2; v2 = v2 + -1) {
        v18 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
        if (v18) {
          *a0 = -3;
          a0[1] = v18;
          if (!v16) {
            if (v26 + 3UL <= 1)
              return;
            goto label_105d43aec;
          }
          v19 = *v16;
          *v16 = v19 + -1;
          LORelease();
          goto label_105d43abc;
        }
      }
    }
    if (v26 != -3) {
      v42 = v31;
      v44 = v30;
      v47 = v32;
      v48 = v33;
      *(long *)v8 = (long **)v26;
      goto label_105d4392c;
    }
  }
  *(long *)v8 = (long **)0xfffffffffffffffe;
  v27 = v43;
  v29 = v45;
  v28 = v46;
  memcpy(&v34,&v49,0x10);
  v35 = v50;
  v36 = v51;
  v37 = v52;
label_105d4392c:
  if (v16) {
    *(unsigned int *)&a0[0xf] = v39;
    ((char *)&v39)[3] = (char)((unsigned int)v39 >> 0x18);
    *(unsigned int *)((long)a0 + 0x7b) = CONCAT31(v40,((char *)&v39)[3]);
    *(unsigned long *)v49 = SUB168(*(unsigned __int128 *)v34,0);
    *(unsigned long *)&v49[8] = SUB168(*(unsigned __int128 *)v34,8);
    a0[8] = *(unsigned long *)v49;
    a0[9] = *(unsigned long *)&v49[8];
    a0[10] = v35;
    a0[0xb] = v36;
    *a0 = (long)*(long *)v8;
    a0[1] = (long)v42;
    a0[2] = v27;
    a0[3] = v44;
    a0[4] = v29;
    a0[5] = v28;
    a0[6] = v47;
    a0[7] = v48;
    a0[0xc] = v37;
    a0[0xd] = (long)v16;
    a0[0xe] = v38;
    *(long *)((long)a0 + 0x7f) = v19;
    ((char *)a0)[0x87] = v55;
    return;
  }
  v19 = __RNCINvXs4r_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CreateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Bb_();
  *a0 = -3;
  a0[1] = v19;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git7GitHeadEEB11_(v8);
  return;
}
