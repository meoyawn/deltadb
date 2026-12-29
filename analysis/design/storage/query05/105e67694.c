// Generated c pseudocode; not original source.
// Address: 0x105e67694; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection8transact(unsigned long *a0,unsigned long a1,void *a2)
{
  unsigned char v1; // w9
  char v2 [16]; // q0 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | stack - 0xf0
  char v3 [16]; // q1 | stack - 0x60 | stack - 0xa0 | stack - 0xa8
  char v4 [16]; // d1 | q0 | q1 | stack - 0x48 | stack - 0x50 | stack - 0x90 | stack - 0x98 | stack - 0xd8 | stack - 0xe0 | x20 | x21 | x22
  void *v5; // d0 | d1 | stack - 0x110 | stack - 0xc8 | x8
  unsigned long *v6; // stack - 0xd0 | x8
  unsigned long v7; // stack - 0x120 | x2 | x8 | x9
  void *v8; // d0 | d1 | stack - 0x110 | stack - 0x80 | stack - 0xc8 | x8
  char v9 [16]; // d0 | q0 | q1 | ram 0x1091dddb0 | stack - 0x108 | stack - 0x110 | stack - 0xc0 | x8
  unsigned long *v10; // stack - 0x138 | x0 | x19 | x8
  int v11; // w0
  unsigned long v12; // q1 | stack - 0x48 | stack - 0x68 | stack - 0x70 | stack - 0x90 | stack - 0xd8 | x0 | x20 | x22
  long v13; // x0 | x20
  unsigned long *v14; // stack - 0x130 | x8
  unsigned long *v15; // stack - 0x130 | x8
  unsigned short v16; // stack - 0x128
  unsigned long v17; // stack - 0x118 | x3
  long v18; // d1 | stack - 0x100 | stack - 0xb8 | stack - 0xc0 | x8
  long v19; // q1 | stack - 0xb0 | stack - 0xb8 | stack - 0xf8
  unsigned long v20; // d1 | stack - 0x98 | stack - 0xa0 | stack - 0xe0
  unsigned long v21; // q1 | stack - 0x48 | stack - 0x90 | stack - 0x98 | stack - 0xd8 | x20 | x21 | x22
  void *v22; // d0 | d1 | stack - 0x110 | stack - 0xc8 | w10 | x8
  long v23; // d1 | q0 | q1 | stack - 0x100 | stack - 0x108 | stack - 0xb8 | stack - 0xc0
  long v24; // d1 | q1 | stack - 0x100 | stack - 0xb0 | stack - 0xb8 | stack - 0xf8
  long v25; // q1 | stack - 0xb0 | stack - 0xf8
  unsigned long v26; // stack - 0xa8
  unsigned long v27; // d1 | stack - 0x98 | stack - 0xa0 | stack - 0xe0
  unsigned long v28; // d1 | q1 | stack - 0x48 | stack - 0x90 | stack - 0x98 | stack - 0xd8 | stack - 0xe0 | x20 | x22
  unsigned long v29; // q1 | stack - 0x48 | stack - 0x90 | stack - 0xd8 | x20 | x21 | x22
  long v30; // q0 | q1 | stack - 0x108 | stack - 0x78 | stack - 0xc0
  char v31 [16]; // d1 | q1 | q2 | stack - 0x100 | stack - 0x68 | stack - 0x70 | stack - 0xb0 | stack - 0xb8 | stack - 0xf8 | x0 | x20
  
  v14 = &a0[0x10];
  v1 = *(unsigned char *)v14;
  *(unsigned char *)v14 = 1;
  if (v1 & 1) // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091f2254,0xd7,0x10993e220);
  else {
    v16 = 0;
    v10 = a0;
    v15 = v14;
    if (*a0 <= 0x7ffffffffffffffe) {
      *a0 = *a0 + 1;
      if (*(char *)&a0[0xe] == '\xff') {
        v6 = (unsigned long *)CONCAT44(((unsigned int *)&v6)[1],6);
        v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v6);
        goto label_105e67a5c;
      }
      if (0x7fffffffffffffff <= a0[1]) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10993c118); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      a0[1] = a0[1] + 1;
      __RINvMs_NtCsbMU4bRriP2c_8rusqlite16inner_connectionNtB5_15InnerConnection11db_readonlyReECs3D23YHuNlAj_7deltadb(&v6,&a0[2],"main",4);
      a0[1] = a0[1] - 1;
      if (v6 != (unsigned long *)0xffffffffffffffff) { // branch-flip
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite5error5ErrorECs3D23YHuNlAj_7deltadb(&v6);
        v7 = 0x1091f2217;
        v17 = 0xf;
      }
      else {
        v7 = 0x1091f2212;
        if (!(char)v22)
          v7 = 0x1091f2217;
        v17 = 5;
        if (!(char)v22)
          v17 = 0xf;
      }
      __RNvMs1_CsbMU4bRriP2c_8rusqliteNtB5_10Connection18prepare_with_flags(&v6,&a0[1],v7,v17);
      if (v6 != (unsigned long *)0x1) { // branch-flip
        v12 = v29;
        *(unsigned long *)&v4[8] = v29;
        *(unsigned long *)v4 = v28;
        *(unsigned long *)&v31[8] = v25;
        *(unsigned long *)v31 = v24;
        v8 = v22;
        v30 = v23;
        *(unsigned long *)&v3[8] = v27;
        *(unsigned long *)v3 = v26;
        v11 = _sqlite3_bind_parameter_count(v29);
        if (v11) { // branch-flip
          v18 = v11;
          memcpy(&v9,&dat_1091dddb0,0x10);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v8);
          v5 = (void *)*(unsigned long *)v9;
        }
        else {
          __RNvMNtCsbMU4bRriP2c_8rusqlite9statementNtB2_9Statement29execute_with_bound_parameters(v9,v8,v12);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v8);
          v5 = (void *)*(unsigned long *)v9;
        }
      }
      else {
        *(unsigned long *)&v9[8] = v23;
        *(unsigned long *)v9 = (unsigned long)v22;
        *(unsigned long *)&v2[8] = v27;
        *(unsigned long *)v2 = v26;
        v18 = v24;
        v19 = v25;
        v20 = v28;
        v21 = v29;
        v5 = v22;
      }
      if (v5 != (void *)0xffffffffffffffff) {
        v6 = (unsigned long *)*(unsigned long *)v9;
        v22 = (void *)*(unsigned long *)&v9[8];
        v26 = SUB168(*(unsigned __int128 *)v2,8);
        v25 = SUB168(*(unsigned __int128 *)v2,0);
        v23 = v18;
        v24 = v19;
        v27 = v20;
        v28 = v21;
        v12 = __RNvNtNtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connection11diagnostics13capture_error(&a0[1],0x1091f2226,5,&v6);
        v6 = &v7;
        v22 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x109434da3,&v6);
        *(unsigned long *)&v31[8] = v12;
        v6 = (unsigned long *)0xffffffffffffffff;
        v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,&v6);
        goto label_105e67a5c;
      }
      ((char *)&v16)[1] = (char)((unsigned short)v16 >> 8);
      v16 = CONCAT11(((char *)&v16)[1],1);
      v13 = (*((void **)a2)[4])(a1,a0,0x10993e078);
      if (v13) { // branch-flip
label_105e678e0:
        __RNvMs1_CsbMU4bRriP2c_8rusqliteNtB5_10Connection18prepare_with_flags(&v6,&a0[1],"ROLLBACKbind.tmp",8);
        if (v6 != (unsigned long *)0x1) { // branch-flip
          *(unsigned long *)&v4[8] = v29;
          *(unsigned long *)v4 = v28;
          *(unsigned long *)&v31[8] = v25;
          *(unsigned long *)v31 = v24;
          v8 = v22;
          v30 = v23;
          *(unsigned long *)&v3[8] = v27;
          *(unsigned long *)v3 = v26;
          v11 = _sqlite3_bind_parameter_count(v29);
          if (v11) { // branch-flip
            v18 = v11;
            memcpy(&v9,&dat_1091dddb0,0x10);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v8);
            v5 = (void *)*(unsigned long *)v9;
          }
          else {
            __RNvMNtCsbMU4bRriP2c_8rusqlite9statementNtB2_9Statement29execute_with_bound_parameters(v9,v8,v29);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v8);
            v5 = (void *)*(unsigned long *)v9;
          }
        }
        else {
          *(unsigned long *)&v9[8] = v23;
          *(unsigned long *)v9 = (unsigned long)v22;
          *(unsigned long *)&v2[8] = v27;
          *(unsigned long *)v2 = v26;
          v18 = v24;
          v19 = v25;
          v20 = v28;
          v21 = v29;
          v5 = v22;
        }
        if (v5 != (void *)0xffffffffffffffff)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite5error5ErrorECs3D23YHuNlAj_7deltadb(v9);
      }
      else {
        __RNvMs1_CsbMU4bRriP2c_8rusqliteNtB5_10Connection18prepare_with_flags(&v6,&a0[1],0x1091f222b,6);
        if (v6 != (unsigned long *)0x1) { // branch-flip
          v12 = v29;
          *(unsigned long *)&v4[8] = v29;
          *(unsigned long *)v4 = v28;
          *(unsigned long *)&v31[8] = v25;
          *(unsigned long *)v31 = v24;
          v8 = v22;
          v30 = v23;
          *(unsigned long *)&v3[8] = v27;
          *(unsigned long *)v3 = v26;
          v11 = _sqlite3_bind_parameter_count(v29);
          if (v11) { // branch-flip
            v18 = v11;
            memcpy(&v9,&dat_1091dddb0,0x10);
          }
          else {
            __RNvMNtCsbMU4bRriP2c_8rusqlite9statementNtB2_9Statement29execute_with_bound_parameters(v9,v8,v12);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v8);
        }
        else {
          *(unsigned long *)&v9[8] = v23;
          *(unsigned long *)v9 = (unsigned long)v22;
          v18 = v24;
          v19 = v25;
          *(unsigned long *)&v2[8] = v27;
          *(unsigned long *)v2 = v26;
          v20 = v28;
          v21 = v29;
        }
        if ((unsigned long *)*(unsigned long *)v9 != (unsigned long *)0xffffffffffffffff) {
          v6 = (unsigned long *)*(unsigned long *)v9;
          v22 = (void *)*(unsigned long *)&v9[8];
          v23 = v18;
          v24 = v19;
          v26 = SUB168(*(unsigned __int128 *)v2,8);
          v25 = SUB168(*(unsigned __int128 *)v2,0);
          v28 = v21;
          v27 = v20;
          v12 = __RNvNtNtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connection11diagnostics13capture_error(&a0[1],"commitFailed to run git cat-file commit--independentFailed to run git merge-base --independentgit merge-base --independent returned a commit outside its inputsupdate-refFailed to run git update-ref-dFailed to run git update-ref -dmerge-tree--write-tree--name-only-zFailed to run git merge-treegit merge-tree produced no outputnon-utf8 git merge-tree tree idnon-utf8 conflicted path from git merge-treeusage:unknown optionremoteget-urlFailed to run git remote get-url--quietFailed to run git rev-parse-m-pFailed to run git commit-tree--allFailed to run git merge-basegit merge-basesymbolic-ref--shortFailed to run git symbolic-reffailed to parse git rev-list --count outputfetch_refspecs requires at least one refspecFailed to run git fetchinit.defaultBranchFailed to read git init.defaultBranch--format=%(refname) %(objectname) %(symref)--no-pagerFailed to run git check-ref-format --branchgit merge-base without shallow boundaries--porcelainFailed to run git push--is-shallow-repositoryFailed to check whether git repository is shallow--unshallow",6,&v6);
          v8 = (void *)0x1091f2231;
          v30 = 0x23;
          *(unsigned long *)v31 = v12;
          v6 = (unsigned long *)0xffffffffffffffff;
          v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v8,&v6);
          goto label_105e678e0;
        }
        v13 = 0;
      }
      v16 = CONCAT11(1,(char)v16);
label_105e67a5c:
      *a0 = *a0 - 1;
      __RNvXs_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB4_16TransactionGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v10);
      return v13;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10993e208);
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10993c118);
}
