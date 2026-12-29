// Generated c pseudocode; not original source.
// Address: 0x105cc13c0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsA_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_16LinkedFilePolicy5parse(unsigned long *a0,unsigned long a1,unsigned long a2,long a3,char ****a4,unsigned long a5)
{
  unsigned char v1; // w10
  unsigned char v2; // w12 | w9
  char ****v3; // stack - 0x138 | stack - 0xd0 | x0 | x28
  long v4; // stack - 0x170 | x2 | x25
  long v5; // stack - 0x188 | x8
  unsigned short v6; // stack - 0x140
  char ****v7; // tmp
  char ****v8; // stack - 0x130 | stack - 0xc0 | stack - 0xd0 | x0 | x1 | x28 | x8
  long v9; // stack - 0x170 | x10 | x2 | x25
  char ****v10; // stack - 0x110 | x0 | x25 | x8
  unsigned long v11; // d0 | d1 | ram 0x1099371c0 | stack - 0x1b0
  char ****v12; // stack - 0x130 | stack - 0xc0 | x0 | x1 | x8
  char ***v13; // stack - 0x128 | x1
  char v14 [24]; // stack - 0xe8
  char ****v15; // stack - 0x130 | stack - 0xc0 | stack - 0xd0 | x0 | x1 | x8
  unsigned long v16; // x0 | x25
  char *v17; // x0 | x27
  long v18; // x1 | x10 | x8
  char (*v19)[16]; // x1 | x28 | x8 | x9
  int v20; // w8
  unsigned char *v21; // x11 | x9
  unsigned int v22; // w10 | w12
  long v23; // x10
  char v24 [16]; // d0 | q0 | x1:x0
  unsigned __int128 v25; // x1:x0
  unsigned long v26; // q0 | q1 | ram 0x1099371c8 | stack - 0x1a8
  unsigned long v27; // d1 | d2 | ram 0x1099371d0 | stack - 0x1a0
  unsigned long v28; // q1 | q2 | ram 0x1099371d8 | stack - 0x198
  long v29; // stack - 0x188 | x25 | x8
  char ****v30; // stack - 0x180 | stack - 0xc0 | x8 | x9
  char ****v31; // stack - 0x158 | stack - 0x168 | stack - 0x178 | x3 | x9
  char ****v32; // stack - 0x158 | stack - 0x168 | stack - 0x178 | x3
  unsigned long v33; // stack - 0x160
  char ****v34; // stack - 0x158 | stack - 0x168 | stack - 0x178 | x3
  unsigned long v35; // stack - 0x150
  char v36; // stack - 0x148
  unsigned short v37; // stack - 0x140 | w10
  char ****v38; // stack - 0x138 | x0 | x8
  char *v39; // stack - 0x120 | x0
  unsigned long v40; // stack - 0x118
  char (*v41)[16]; // stack - 0x108 | x0 | x1 | x28 | x8 | x9
  unsigned long v42; // stack - 0xf8 | x0 | x28
  unsigned long v43; // stack - 0xf0 | x1 | x27
  char ****v44; // stack - 0x138 | stack - 0x1c0 | stack - 0xc8 | x0 | x8
  char ****v45; // stack - 0x130 | stack - 0xc0 | x8
  void *v46; // stack - 0xb8
  
  v11 = dat_1099371c0;
  v26 = dat_1099371c8;
  v27 = dat_1099371d0;
  v28 = dat_1099371d8;
  v29 = 0;
  v30 = NULL;
  v33 = 0;
  v35 = 0xa0000000a;
  v36 = 1;
  v37 = 0;
  v31 = a4;
  v9 = a3;
  v32 = a4;
  v34 = a4;
  do {
    v4 = v9;
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&v8,&v9);
    v6 = v37;
    v5 = v29;
    if (v8 != (char ****)0x1) { // branch-flip
      if (v37 & 0x100) break;
      v37 = CONCAT11(1,(char)v37);
      if ((!(v6 & 1)) && (v31 == v30)) break;
      v18 = (long)v31 - (long)v30;
      v17 = &((char *)v30)[v9];
      if (!v18) goto label_105cc14e0;
label_105cc14b4:
      if (v17[v18 + -1] != '\n') goto label_105cc14e0;
      if (v18 + -1) {
        v4 = v18 + -2;
        v23 = v18 + -2;
        v18 -= 1;
        if (v17[v4] == '\r')
          v18 = v23;
        goto label_105cc14e0;
      }
      v29 += 1;
      *(unsigned __int128 *)v24 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(v17,0);
      v19 = SUB168(*(unsigned __int128 *)v24,8);
      v17 = SUB168(*(unsigned __int128 *)v24,0);
    }
    else {
      v18 = (long)v45 - (long)v30;
      v17 = &((char *)v30)[v4];
      v30 = v45;
      if (v18) goto label_105cc14b4;
label_105cc14e0:
      v29 += 1;
      *(unsigned __int128 *)v24 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(v17,v18);
      v19 = SUB168(*(unsigned __int128 *)v24,8);
      v17 = SUB168(*(unsigned __int128 *)v24,0);
    }
    if (v19) {
      if (*v17 != '#') {
        __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&v8,v17,v19,"./empty path",2);
        do {
          __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher4next(&v10,&v8);
        } while (!v10);
        if (v10 != (char ****)0x1) // branch-flip
          v41 = v19;
        else {
        }
        v10 = (char ****)&v17[(long)v41];
        v19 = (char (*)[16])((long)v19 - (long)v41);
        do {
          v41 = v19;
          if (!v41) break;
          v21 = &((unsigned char *)((long)v10 + (long)v41))[-1];
          v20 = (unsigned int)(char)*v21;
          if (v20 <= -1) {
            v21 = &((unsigned char *)((long)v10 + (long)v41))[-2];
            v1 = *v21;
            if (-0x40 <= (char)v1) // branch-flip
              v22 = (int)(char)v1 & 0x1f;
            else {
              v21 = &((unsigned char *)((long)v10 + (long)v41))[-3];
              v2 = *v21;
              if ('\xc0' <= (char)v2) // branch-flip
                v22 = (int)(char)v2 & 0xf;
              else {
                v21 = &((unsigned char *)((long)v10 + (long)v41))[-4];
                v22 = v2 & 0x3f | (*v21 & 7) << 6;
              }
              v22 = v1 & 0x3f | v22 << 6;
            }
            v20 = v20 & 0x3f | v22 << 6;
          }
          v19 = (char (*)[16])&v21[-(long)v10];
        } while (v20 == 0x2f);
        __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(&v8,v10,v41,0,0x109937ea0);
        v7 = (char ****)v44;
        v3 = v8;
        if (v8 != (char ****)0xfffffffffffffffe) { // branch-flip
          if (v8 != (char ****)0xffffffffffffffff) { // branch-flip
            v8 = (char ****)&v10;
            v44 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
            v12 = (char ****)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109435c05,&v8);
            v38 = NULL;
            v15 = v12;
            if (!v3) goto label_105cc1658;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
            v3 = v38;
          }
          else {
            v8 = (char ****)0xffffffffffffffff;
            v38 = (char ****)v44;
            v3 = (char ****)v44;
            v12 = v45;
          }
          if (!v3) {
            v15 = v12;
            goto label_105cc1658;
          }
          if (v12) {
            *(unsigned __int128 *)v24 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc(v3,v12);
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(&v11,SUB168(*(unsigned __int128 *)v24,0),SUB168(*(unsigned __int128 *)v24,8));
            if (!v38)
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v12);
            goto label_105cc1444;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v17 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1);
          if (!v17) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v17[8] = 't';
          v17[9] = 'h';
          *(unsigned long *)v17 = *(unsigned long *)&s_1091d5b6e[0x16e];
          v13 = (char ***)0xa;
          v39 = v17;
          v40 = 10;
        }
        else {
          v38 = NULL;
          v12 = (char ****)v44;
          v15 = (char ****)v44;
label_105cc1658:
          v8 = v15;
          __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCs6SvTSpOxgPN_6anyhow5ErrorNtB5_12SpecToString14spec_to_stringCs3D23YHuNlAj_7deltadb(&v13,&v8);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v8);
        }
        __RINvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB3_7RelPath13from_unix_streECs3D23YHuNlAj_7deltadb(&v8,a1,a2,0x109937eb8);
        if (!v8) {
          v10 = (char ****)v44;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuerepository delta should apply to parent worktree snapshotdeltadb::worktreefile path can\'t be emptyworktree should exist in snapshot./empty path",0x2b,&v10,0x109937c40,0x109937ed0);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
        }
        v25 = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(v8,v44);
        v8 = (char ****)&v10;
        v45 = &v13;
        v44 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v46 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v10 = (char ****)(v5 + 1);
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x109434e65,&v8);
        v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v14);
        v41 = (char (*)[16])__RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit();
        *(unsigned long *)&v24[8] = 1;
        *(unsigned long *)v24 = 1;
        *v41 = *(unsigned __int128 *)v24;
        *(unsigned long *)v41[1] = v16;
        v10 = (char ****)0x1;
        v42 = SUB168(v25,0);
        v43 = SUB168(v25,8);
        __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderNtNtCs3D23YHuNlAj_7deltadb8worktree18WorktreeMountErrorE10do_send_nbB18_(&v8,a5,&v10);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorNtNtCs3D23YHuNlAj_7deltadb8worktree18WorktreeMountErrorEEEB1V_(&v8);
        if (v13)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v13,1);
      }
    }
label_105cc1444:
    ;
  } while (!(v37 & 0x100));
  *a0 = v11;
  a0[1] = v26;
  a0[2] = v27;
  a0[3] = v28;
  a0[4] = a1;
  a0[5] = a2;
  return;
}
