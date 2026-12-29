// Generated c pseudocode; not original source.
// Address: 0x10628e9cc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16epoch_of_version(unsigned long *a0,void *a1,char (*a2)[16],unsigned long *a3) // return-dupe x4
{
  unsigned long *v1; // x8 | x9
  unsigned long *v2; // x8
  char v3 [16]; // d0 | q0 | q1 | stack - 0x118 | stack - 0x198 | stack - 0x1a0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x228 | stack - 0x258 | stack - 0x290 | stack - 0xa0 | stack - 0xd8
  char v4 [8]; // q0 | q1 | stack - 0x1c0 | stack - 0x210 | w8 | x25 | x8
  int v5 [2]; // s0 | stack - 0x1bc | stack - 0x1c0 | stack - 0x2b0 | w10 | w11 | w12 | w8
  char (*v6 [2])[16]; // d0 | d1 | q0 | stack - 0x1b0 | stack - 0x2a8 | stack - 0xe8 | stack - 0xf0 | x0 | x27 | x8
  char (*v7)[16]; // d0 | d1 | stack - 0x108 | stack - 0x140 | stack - 0x188 | stack - 0x190 | stack - 0x1b8 | stack - 0x280 | x0 | x22 | x25 | x8
  char (**v8)[16]; // stack - 0x208 | w8 | x0 | x20 | x22
  bool v9; // tmpzr | w10 | w11 | w14 | w15 | zr
  int v10; // s0 | stack - 0x1ac | stack - 0x1c0 | stack - 0x1c8 | stack - 0x2b0 | w0 | w11 | w23 | w8 | w9
  long v11; // stack - 0x200 | x0 | x1 | x10 | x13 | x21 | x24 | x8
  char (*v12)[16]; // stack - 0x140 | stack - 0x208 | x0 | x19 | x20 | x22 | x26 | x27
  long *v13; // x0 | x24
  unsigned long v14; // x0 | x20
  unsigned long v15; // x27 | x8
  long v16; // x8
  unsigned int v17; // stack - 0x100 | stack - 0x138 | stack - 0x180 | stack - 0x188 | stack - 0x278 | stack - 0x2b4 | w8 | w9
  unsigned long v18; // x10 | x12
  unsigned int v19; // w11 | w13
  unsigned long v20; // stack - 0x1c0 | x11 | x23 | x28 | x8 | x9
  unsigned long v21; // stack - 0x1c0 | x10 | x23 | x28 | x8
  char (*v22)[16]; // x23
  char (*v23)[16]; // stack - 0x190 | stack - 0x1b8 | stack - 0x208 | stack - 0x220 | stack - 0x250 | stack - 0x288 | x0 | x10 | x11 | x13 | x20 | x22 | x24 | x25 | x8 | x9
  undefined8 v24; // stack - 0x210 | x25
  char (**v25)[16]; // stack - 0x120 | x26
  unsigned long v26; // stack - 0x1c0 | x12 | x28
  unsigned long *v27; // stack - 0x2c0 | x2 | x20 | x28 | x8 | x9
  unsigned long *v28; // x28 | x8
  char (**v29)[16]; // d1 | q1 | stack - 0x298
  unsigned long v30; // d0 | q1 | stack - 0x1a0 | stack - 0x290
  char (*v31)[16]; // q0 | stack - 0x198 | stack - 0x288 | x10 | x24 | x8 | x9
  char (*v32)[16]; // d1 | stack - 0x190 | stack - 0x280 | x8
  unsigned int v33; // stack - 0x188 | stack - 0x278 | stack - 0x2b4 | w8 | w9
  unsigned int v34; // stack - 0x184 | stack - 0x274 | w11
  unsigned long v35; // d0 | d1 | stack - 0x210 | stack - 0x240 | stack - 0x270
  char (**v36)[16]; // q0 | q1 | stack - 0x1a8 | stack - 0x208 | stack - 0x238 | stack - 0x268
  char (**v37)[16]; // d1 | stack - 0x260
  unsigned long v38; // q1 | stack - 0x198 | stack - 0x228 | stack - 0x258
  char (*v39)[16]; // stack - 0x190 | stack - 0x220 | stack - 0x250 | x10 | x11 | x13 | x9
  unsigned long v40; // d0 | d1 | stack - 0x210 | stack - 0x240 | stack - 0x270
  char (**v41)[16]; // q0 | q1 | stack - 0x1a8 | stack - 0x208 | stack - 0x238
  char v42 [16]; // d1 | q2 | stack - 0x1a0 | stack - 0x230
  char (*v43)[16]; // stack - 0x190 | stack - 0x220 | x10 | x13 | x9
  char v44 [16]; // q0 | q1 | q2 | stack - 0x1a0 | stack - 0x1b0 | stack - 0x200 | stack - 0x230 | w9 | x21 | x24 | x8 | x9
  unsigned long v45; // d0 | stack - 0x1a0 | stack - 0x1f0
  unsigned long v46; // q0 | stack - 0x198 | stack - 0x1e8
  char (*v47)[16]; // d1 | stack - 0x1e0
  char (*v48)[16]; // q1 | stack - 0x1d8 | x8
  unsigned long v49; // stack - 0x1d0 | x8
  int v50; // stack - 0x1c8 | w23
  char (*v51)[16]; // d0 | q0 | stack - 0x1b8 | stack - 0x2a8 | stack - 0xf0 | x0 | x1 | x11 | x22 | x25
  unsigned int v52; // stack - 0x1b0
  int v53; // stack - 0x1ac | stack - 0x1c8 | w23
  char (**v54)[16]; // d1 | q0 | q1 | stack - 0x1a8 | stack - 0x208 | stack - 0x238 | stack - 0x298 | x8
  char v55 [16]; // d0 | q0 | q1 | q2 | stack - 0x198 | stack - 0x1a0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x200 | stack - 0x228 | stack - 0x230 | stack - 0x290 | x26 | x8 | x9
  char (*v56)[16]; // d1 | stack - 0x190 | stack - 0x1e0 | stack - 0x220 | stack - 0x280 | x10 | x13 | x8 | x9
  char (*v57)[16]; // q1 | stack - 0x188 | stack - 0x1d8 | x8
  unsigned long v58; // d0 | stack - 0x180 | stack - 0x1d0 | w9 | x10 | x8
  unsigned long v59; // d0 | d1 | stack - 0x178 | stack - 0x210 | stack - 0x240 | stack - 0x270
  char (**v60)[16]; // q0 | q1 | stack - 0x170 | stack - 0x1a8 | stack - 0x208 | stack - 0x238 | stack - 0x268
  char (**v61)[16]; // d1 | stack - 0x168 | stack - 0x260
  unsigned long v62; // q1 | stack - 0x160 | stack - 0x198 | stack - 0x228 | stack - 0x258
  char (*v63)[16]; // stack - 0x158 | stack - 0x190 | stack - 0x220 | stack - 0x250 | x10 | x11 | x13 | x9
  char (*v64)[16]; // stack - 0x150 | stack - 0x188 | x8
  unsigned int v65; // stack - 0x148 | stack - 0x180 | w9
  unsigned int v66; // stack - 0x100 | stack - 0x138 | stack - 0x180 | stack - 0x188 | stack - 0x278 | w9
  unsigned int v67; // stack - 0x134 | stack - 0xbc
  unsigned int v68; // stack - 0x130 | stack - 0xb8
  unsigned int v69; // stack - 0x12c | stack - 0xb4
  unsigned int v70; // stack - 0x128 | stack - 0xb0
  unsigned int v71; // stack - 0x124 | stack - 0xac
  char (**v72)[16]; // d1 | q1 | stack - 0x120 | stack - 0x260 | stack - 0x298 | stack - 0xa8 | stack - 0xe0 | x26
  unsigned int v73; // stack - 0x118 | stack - 0xa0
  char v74 [12]; // stack - 0x114
  char (*v75)[16]; // d1 | stack - 0x108 | stack - 0x140 | stack - 0x188 | stack - 0x190 | stack - 0x280 | x8
  unsigned int v76; // stack - 0x100 | stack - 0x138 | stack - 0x180 | stack - 0x188 | stack - 0x278 | w9
  unsigned int v77; // stack - 0xfc | w11
  char v78 [16]; // d0 | d1 | q0 | stack - 0x210 | stack - 0x240 | stack - 0x270 | stack - 0xf0
  char (**v79)[16]; // d1 | q1 | stack - 0x260 | stack - 0x298 | stack - 0xa8 | stack - 0xe0
  unsigned long v80; // d0 | q1 | stack - 0x198 | stack - 0x1a0 | stack - 0x228 | stack - 0x258 | stack - 0x290 | stack - 0xa0 | stack - 0xd8
  char (*v81)[16]; // q0 | stack - 0x190 | stack - 0x198 | stack - 0x220 | stack - 0x250 | stack - 0x288 | stack - 0x98 | stack - 0xd0 | x10 | x11 | x13 | x8 | x9
  unsigned int v82; // stack - 0xbc
  unsigned int v83; // stack - 0xb8
  unsigned int v84; // stack - 0xb4
  unsigned int v85; // stack - 0xb0
  unsigned int v86; // stack - 0xac
  char (**v87)[16]; // d1 | q1 | stack - 0x260 | stack - 0x298 | stack - 0xa8 | stack - 0xe0
  unsigned int v88; // stack - 0x118 | stack - 0xa0
  unsigned int v89; // stack - 0x9c
  char (*v90)[16]; // q0 | stack - 0x190 | stack - 0x198 | stack - 0x220 | stack - 0x250 | stack - 0x288 | stack - 0x98 | stack - 0xd0 | x10 | x11 | x13 | x8 | x9
  unsigned long v91; // d0 | stack - 0x210 | stack - 0x90
  char (**v92)[16]; // q0 | stack - 0x1a8 | stack - 0x208 | stack - 0x88
  unsigned long v93; // stack - 0x128 | stack - 0x1a0 | stack - 0x200 | stack - 0x80 | x8 | x9
  
  v21 = a3[1];
  v27 = (unsigned long *)*a3;
  if ((unsigned long)a3[4] <= 1) {
    v21 = a3[4];
    v27 = a3;
  }
  if (v21) {
    v23 = NULL;
    v24 = (char (*)[16])(v21 * 0x20);
    do {
      v1 = (unsigned long *)((long)v27 + (long)v23);
      v51 = (char (*)[16])v1[1];
      v5[1] = (int)((unsigned long)*v1 >> 0x20);
      v5[0] = (int)*v1;
      *(unsigned __int128 *)v3 = *(char (*)[16])&v1[2];
      v54 = SUB168(*(unsigned __int128 *)v3,8);
      v53 = SUB164(*(unsigned __int128 *)v3,4);
      v52 = SUB164(*(unsigned __int128 *)v3,0);
      if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f1bc;
      *(unsigned __int128 *)v4 = *(char (*)[16])((long)a1 + 0xdd);
      if ((__RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionbNCNvMsj_NtNtB4_7history3dagNtB16_10HistoryDag8contains0EB4_(v4,v5,0x10994bd98) & 1) && (v2 = (unsigned long *)((long)v27 + (long)v23), *(char *)&v2[1] != '\x02')) {
        v21 = *v2;
        if ((char (*)[16])((long)v24 + -0x20) == v23) goto label_10628eafc;
        v12 = (char (*)[16])&v2[5];
        v15 = (long)v24 + (0xffffffffffffffe0U - (long)v23);
        v24 = (char (*)[16])v5;
        v15 >>= 5;
        v20 = v21;
        goto label_10628eaa8;
      }
      v23 = &v23[2];
    } while ((long)v24 - (long)v23);
  }
  *a0 = 0;
  return;
label_10628ec00:
  v10 = 0;
label_10628ed50:
  ((unsigned long *)a1)[0x15] = v15;
  v13 = (long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
  v11 = *v13;
  if (!v11) goto label_10628f270;
  if (!(((unsigned char *)a1)[0xdc] & 1)) {
label_10628f1bc:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
    goto label_10628f1d4;
  }
  v7 = *(char (**)[16])((long)a1 + 0xdd);
  v67 = (unsigned int)((unsigned long)*(unsigned long *)((long)a1 + 0xe5) >> 0x20);
  v66 = (unsigned int)*(unsigned long *)((long)a1 + 0xe5);
  *(unsigned __int128 *)v4 = *a2;
  *(unsigned __int128 *)v44 = a2[1];
  (**(void **)(*(long *)(v11 + 0x38) + 0x68))(v5,*(unsigned long *)(v11 + 0x30),&v7,v4,v21);
  if (v5[0] == -2) goto label_10628f270;
  v40 = CONCAT44(v53,v52);
  v8 = (char (*)[16])v54;
  *(unsigned long *)v4 = (char[8])v40;
  memcpy(&v44,&v55,0x10);
  v17 = (unsigned int)v58;
  v43 = v56;
  v41 = v54;
  memcpy(&v42,&v55,0x10);
  if (v5[0] != -1) {
    v14 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v5);
    if ((!(int)v24) && ((char (*)[16])0x2 <= v31))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6[0],(long)v31 << 5,8);
    a0[1] = v14;
    goto label_10628eb94;
  }
  v9 = v51 == (char (*)[16])0x1;
  if (v9) {
    *(unsigned long *)v42 = SUB168(*(unsigned __int128 *)v55,0);
    v36 = v54;
    v37 = (char (**)[16])*(unsigned long *)v42;
    v38 = *(unsigned long *)&v55[8];
    v39 = v56;
    v35 = v40;
  }
  v58 = v9;
  v51 = v6[0];
  v53 = (unsigned long)v6[1] >> 0x20;
  v52 = SUB84(v6[1],0);
  v54 = v29;
  *(unsigned long *)&v55[8] = (unsigned long)v31;
  *(unsigned long *)v55 = v30;
  v56 = v32;
  v59 = v35;
  v60 = v36;
  v61 = v37;
  v62 = v38;
  v63 = v39;
  v64 = v57;
  v65 = (unsigned int)v58;
  v5[0] = v10;
  if (v10 != 2) {
    v5[0] = 2;
    if (v10)
      v5[0] = 0;
    if (v10 != 1) goto label_10628ee74;
    *(unsigned long *)&v78[8] = (unsigned long)v6[1];
    *(unsigned long *)v78 = (unsigned long)v6[0];
    v79 = v29;
    v80 = v30;
    v81 = v31;
    v7 = v32;
    v23 = (char (*)[16])(unsigned long)v34;
    v17 = v33;
label_10628ee8c:
    v5[1] = 0;
    v84 = SUB164(*(unsigned __int128 *)v78,4);
    v83 = SUB164(*(unsigned __int128 *)v78,0);
    v86 = SUB164(*(unsigned __int128 *)v78,0xc);
    v85 = SUB164(*(unsigned __int128 *)v78,8);
    v87 = v79;
    v89 = (unsigned int)((unsigned long)v80 >> 0x20);
    v88 = (unsigned int)v80;
    v68 = v83;
    v67 = v82;
    v70 = v85;
    v69 = v84;
    v90 = v81;
    v72 = v79;
    v71 = v86;
    *(unsigned long *)&v3[8] = (unsigned long)v81;
    *(unsigned long *)v3 = v80;
    v74._0_12_ = SUB1612(*(unsigned __int128 *)v3,4);
    v77 = SUB84(v23,0);
    v57 = (char (*)[16])CONCAT44(v34,v33);
    v66 = v17;
    v73 = v88;
    v75 = v7;
    v76 = v17;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_5chain5ChainINtNtBc_6option8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7history3dag12EpochVersionEB1h_ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyB1F_TymENCNvMsj_B1H_NtB1H_10HistoryDag19epoch_for_timestamps1_0E0EB2K_4foldTB3C_B1F_ENCINvNvB2K_6max_by4foldB4L_INvB2I_7compareB1F_B3C_EE0EB1L_(&v8,v5,&v7);
    if ((char (*)[16])0x2 <= v48)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v44[8],(long)v48 << 5,8);
    v10 = v50;
    if (!v50) goto label_10628ef30;
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag13epoch_version(v5,a1,a2,v50);
    v23 = v51;
    if (CONCAT44(v5[1],v5[0]) == 2) {
      a0[1] = (unsigned long)v51;
      goto label_10628eb94;
    }
    v91 = CONCAT44(v53,v52);
    v8 = (char (*)[16])v54;
    *(unsigned long *)v4 = (char[8])v91;
    *(unsigned long *)v44 = *(unsigned long *)v55;
    if (CONCAT44(v5[1],v5[0]) != 1) { // branch-flip
      v25 = NULL;
      v91 = 0;
      v92 = NULL;
      v93 = 0;
    }
    else {
      v92 = v54;
      v93 = *(unsigned long *)v55;
      v25 = (char (**)[16])*(unsigned long *)&v55[8];
    }
    v69 = (unsigned int)((unsigned long)v92 >> 0x20);
    v68 = SUB84(v92,0);
    v67 = (unsigned int)((unsigned long)v91 >> 0x20);
    v66 = (unsigned int)v91;
    v7 = v51;
    v71 = (unsigned int)((unsigned long)v93 >> 0x20);
    v70 = (unsigned int)v93;
    v24 = (char[8])v51;
    v72 = v25;
    if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f1bc;
    v11 = *v13;
    if (v11) {
      *(unsigned __int128 *)v3 = *(char (*)[16])((long)a1 + 0xdd);
      v51 = SUB168(*(unsigned __int128 *)v3,8);
      v5[1] = SUB164(*(unsigned __int128 *)v3,4);
      v5[0] = SUB164(*(unsigned __int128 *)v3,0);
      (**(void **)(*(long *)(v11 + 0x38) + 0x3e0))(v4,*(unsigned long *)(v11 + 0x30),v5,a3,&v7);
      if (*(unsigned int *)v4 == -1) {
        if (v4[4] & 1) {
          *(unsigned int *)a0 = 0;
          ((int *)a0)[1] = v50;
          if (v25 <= (char (**)[16])0x1)
            return;
          v11 = (long)v25 << 5;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v11,8); // return-dupe
          return;
        }
        if ((char (**)[16])0x2 <= v25)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)v25 << 5,8);
        goto label_10628ef30;
      }
      goto label_10628f1f8;
    }
    goto label_10628f288;
  }
label_10628ee74:
  *(unsigned long *)&v78[8] = (unsigned long)v36;
  *(unsigned long *)v78 = v35;
  v79 = v37;
  v80 = v38;
  v81 = v39;
  v58 = 0;
  v7 = v57;
  v23 = v39;
  if (v9) goto label_10628ee8c;
  v10 = 0;
  v57 = (char (*)[16])CONCAT44(v34,v33);
label_10628ef30:
  v7 = NULL;
  v5[1] = (int)((unsigned long)a1 >> 0x20);
  v5[0] = (int)a1;
  v52 = 1;
  v54 = &v7;
  v51 = a2;
  v53 = v10;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB29_3map3MapINtNtB29_3rev3RevINtNtNtB2d_3ops5range5RangemEENCNvMsj_NtBW_3dagNtB48_10HistoryDag16epoch_of_versions0_0EINtNtB2d_6result6ResultNtNtB2d_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterBY_(v4,v5);
  v12 = v7;
  v23 = v8;
  v11 = *(unsigned long *)v44;
  if (v7) {
    if (*(unsigned long *)v44) {
      v22 = &v8[2];
      do {
        if (2 <= *(unsigned long *)*v22)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v22[-2],*(unsigned long *)*v22 << 5,8);
        v22 = (char (*)[16])((long)v22[2] + 8);
        v11 -= 1;
      } while (v11);
    }
    if (*(unsigned long *)v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)*(unsigned long *)v4 * 0x28,8);
label_10628f068:
    a0[1] = (unsigned long)v12;
label_10628eb94:
    *(unsigned int *)a0 = 1;
    return;
  }
  v24 = *(unsigned long *)v4;
  v12 = v8;
  if (*(unsigned long *)v4 == 0xffffffffffffffff) goto label_10628f068;
  if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f1bc;
  v16 = *v13;
  if (v16) {
    *(unsigned __int128 *)v3 = *(char (*)[16])((long)a1 + 0xdd);
    v51 = SUB168(*(unsigned __int128 *)v3,8);
    v5[1] = SUB164(*(unsigned __int128 *)v3,4);
    v5[0] = SUB164(*(unsigned __int128 *)v3,0);
    (**(void **)(*(long *)(v16 + 0x38) + 1000))(v4,*(unsigned long *)(v16 + 0x30),v5,a3,v8,*(unsigned long *)v44,0);
    if (*(unsigned int *)v4 == -1) {
      v10 += ~*(unsigned int *)v44;
      if (!(int)v8)
        v10 = 0;
      *(unsigned int *)a0 = 0;
      ((int *)a0)[1] = v10;
      if (v11) {
        v12 = &v23[2];
        do {
          if (2 <= *(unsigned long *)*v12)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v12[-2],*(unsigned long *)*v12 << 5,8);
          v12 = (char (*)[16])((long)v12[2] + 8);
          v11 -= 1;
        } while (v11);
      }
      if (!v24)
        return;
      v11 = (long)v24 * 0x28;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v11,8);
      return;
    }
    goto label_10628f234;
  }
  goto label_10628f2a0;
  while( true ) {
    *(unsigned __int128 *)v4 = *(char (*)[16])((long)a1 + 0xdd);
    v10 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionbNCNvMsj_NtNtB4_7history3dagNtB16_10HistoryDag8contains0EB4_(v4,v5,0x10994bd98);
    v21 = v20;
    if (v20 <= v26)
      v21 = v26;
    if (!v10)
      v21 = v20;
    v12 = &v12[2];
    v15 -= 1;
    v20 = v21;
    if (!v15) break;
label_10628eaa8:
    v26 = ((unsigned long *)v12[-1])[1];
    *(unsigned __int128 *)v3 = *v12;
    v53 = SUB164(*(unsigned __int128 *)v3,0xc);
    v52 = SUB164(*(unsigned __int128 *)v3,8);
    v51 = SUB168(*(unsigned __int128 *)v3,0);
    v54 = *(char (***)[16])v12[1];
    v5[1] = (int)(v26 >> 0x20);
    v5[0] = (int)v26;
    if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f1bc;
  }
label_10628eafc:
  if (((long *)a1)[0x12]) { // branch-flip
    v15 = ((unsigned long *)a1)[0x15];
    v23 = (char (*)[16])v24;
    if (v15 <= 0x7ffffffffffffffe) {
      ((long *)a1)[0x15] = v15 + 1;
      v11 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag18DirtyTimelineStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_((long)a1 + 0xb0,a2);
      if ((v11) && (v20 = *(unsigned long *)(v11 + 0x10), v20)) {
        v27 = *(unsigned long **)(v11 + 8);
        v11 = v20 * 0x38;
        v1 = &v27[v20 * 7];
        v26 = v20 & 3;
        if (v26) {
          v28 = v27;
          do {
            v27 = &v28[7];
            v11 -= 0x38;
            v18 = v28[5];
            if (v18 < v21) {
              v9 = v11 == 0;
              goto label_10628ec44;
            }
            v26 -= 1;
            v28 = v27;
          } while (v26);
        }
        if (3 <= (v20 - 1 & 0x1fffffffffffffff)) {
          v24 = 1;
          v28 = v27;
          while (v18 = v28[5], v21 <= v18) {
            v18 = v28[0xc];
            if (v18 < v21) {
              v27 = &v28[0xe];
              v28 = &v28[7];
              goto label_10628ec34;
            }
            v18 = v28[0x13];
            if (v18 < v21) {
              v27 = &v28[0x15];
              v28 = &v28[0xe];
              goto label_10628ec34;
            }
            v27 = &v28[0x1c];
            v18 = v28[0x1a];
            v9 = v27 == v1;
            if (v18 < v21) {
              v28 = &v28[0x15];
              goto label_10628ec44;
            }
            v28 = v27;
            if (v27 == v1) goto label_10628ec00;
          }
          v27 = &v28[7];
label_10628ec34:
          v9 = v27 == v1;
label_10628ec44:
          if (!v9) {
            v19 = *(unsigned int *)&v28[6];
            v20 = (unsigned long)((long)v1 - (long)v27) / 0x38;
            do {
              v26 = v27[5];
              if (v26 != 0xffffffffffffffff && v26 < v21) {
                v9 = *(unsigned int *)&v27[6] < v19;
                if (v18 != v26)
                  v9 = v26 < v18;
                if (!v9) {
                  v28 = v27;
                  v18 = v26;
                  v19 = *(unsigned int *)&v27[6];
                }
              }
              v27 = &v27[7];
              v20 -= 1;
            } while (v20);
          }
          v17 = *(unsigned int *)&v28[6];
          v23 = (char (*)[16])v28[1];
          v27 = (unsigned long *)*v28;
          if ((char (*)[16])v28[4] <= (char (*)[16])0x1) {
            v23 = (char (*)[16])v28[4];
            v27 = v28;
          }
          v24 = (char (*)[16])((long)v23 << 5);
          if (2 <= v23) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v12 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v24,8);
            if (!v12) {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v24); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            memcpy(v12,v27,(unsigned long)v24);
            v6[0] = v12;
            v15 = ((long *)a1)[0x15] - 1;
            v11 = 8;
            v31 = v23;
          }
          else {
            memcpy(v6,v27,(unsigned long)v24);
            v11 = 0x20;
          }
          v24 = 0;
          *(char (**)[16])((long)v6 + v11) = v23;
          v32 = (char (*)[16])v28[5];
          v10 = 1;
          v33 = v17;
          goto label_10628ed50;
        }
      }
      v10 = 0;
      v24 = 1;
      goto label_10628ed50;
    }
  }
  else {
label_10628f1d4:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bb40);
    v23 = (char (*)[16])v24;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994bb58);
label_10628f1f8:
  v56 = v47;
  v57 = v48;
  v58 = v49;
  v51 = SUB168(*(unsigned __int128 *)v4,8);
  v5[1] = SUB164(*(unsigned __int128 *)v4,4);
  v5[0] = SUB164(*(unsigned __int128 *)v4,0);
  v54 = SUB168(*(unsigned __int128 *)v44,8);
  v53 = SUB164(*(unsigned __int128 *)v44,4);
  v52 = SUB164(*(unsigned __int128 *)v44,0);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v5,0x10994d440,0x10994d1e8);
  v24 = (char[8])v23;
label_10628f234:
  *(unsigned long *)&v55[8] = v46;
  *(unsigned long *)v55 = v45;
  v56 = v47;
  v57 = v48;
  v58 = v49;
  v51 = SUB168(*(unsigned __int128 *)v4,8);
  v5[1] = SUB164(*(unsigned __int128 *)v4,4);
  v5[0] = SUB164(*(unsigned __int128 *)v4,0);
  v54 = SUB168(*(unsigned __int128 *)v44,8);
  v53 = SUB164(*(unsigned __int128 *)v44,4);
  v52 = SUB164(*(unsigned __int128 *)v44,0);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v5,0x10994d440,0x10994d230);
label_10628f270:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bb70);
label_10628f288:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
label_10628f2a0:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc18);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v24);
}
