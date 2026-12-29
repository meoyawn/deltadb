// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::ipc_server::forward_open
// Address: 0x1006a2b3c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs8hsSsqM5tuH_9delta_app10ipc_server12forward_open(unsigned long a0,unsigned long a1,char (*a2)[16])
{
  char *v1; // x10 | x9
  char v2 [16]; // q1 | stack - 0x108 | stack - 0x1a4 | stack - 0x1a8
  int v3; // stack - 0x1c0
  int v4; // stack - 0x1bc
  void *v5; // q0 | stack - 0x198 | stack - 0xf0
  long v6; // stack - 0x1e0 | x1
  int v7; // stack - 0x1bc | stack - 0x1c0 | w8
  int v8; // stack - 0x1bc | stack - 0x1c4 | w0 | w8
  int *v9; // stack - 0x1d8 | stack - 0x80 | x8
  char (*v10)[16]; // stack - 0x118 | x1 | x8
  char (*v11)[16]; // d0 | stack - 0x110 | stack - 0x1b8 | stack - 0x1c0 | x0 | x21
  long v12; // x0 | x1
  unsigned long v13; // x0 | x20
  char (**v14)[16]; // x0
  unsigned long v15; // x1
  char (*v16)[16]; // stack - 0x118 | x1 | x8
  char *v17; // x8 | x9
  unsigned long v18; // x9
  int *v19; // stack - 0x1d8 | x0 | x8
  void *v20; // stack - 0x1d0 | x9
  char (*v21)[16]; // stack - 0x1b8 | x0 | x20
  char (*v22)[16]; // q0 | stack - 0x100 | stack - 0x108 | stack - 0x1b0 | x8 | x9
  unsigned int v23; // stack - 0x1a8 | stack - 0x80 | w10
  unsigned int v24; // stack - 0x1a4
  void *v25; // d0 | q0 | stack - 0x198 | stack - 0x1a0 | stack - 0xf0 | stack - 0xf8
  void *v26; // d0 | d1 | q0 | stack - 0x190 | stack - 0x198 | stack - 0xe8 | stack - 0xf0
  void *v27; // d0 | d1 | stack - 0x190 | stack - 0xe8
  unsigned long v28; // q0 | q1 | stack - 0x188 | stack - 0xe0
  unsigned long v29; // d0 | d1 | stack - 0x180 | stack - 0xd8
  unsigned long v30; // q0 | q1 | stack - 0x178 | stack - 0xd0
  unsigned long v31; // d1 | stack - 0x170 | stack - 0xc8
  unsigned long v32; // q1 | stack - 0x168 | stack - 0xc0
  unsigned long v33; // d0 | stack - 0x160 | stack - 0xb8
  unsigned long v34; // q0 | stack - 0x158 | stack - 0xb0
  unsigned long v35; // d0 | d1 | stack - 0x150 | stack - 0xa8
  unsigned long v36; // q0 | q1 | stack - 0x148 | stack - 0xa0
  unsigned long v37; // d0 | d1 | stack - 0x140 | stack - 0x98
  unsigned long v38; // q0 | q1 | stack - 0x138 | stack - 0x90
  unsigned long v39; // stack - 0x130 | stack - 0x88 | x8 | x9
  char v40; // stack - 0x120
  char (*v41)[16]; // stack - 0x110 | stack - 0x1b8 | x0
  char (*v42)[16]; // q0 | stack - 0x108 | stack - 0x1b0 | x9
  char (*v43)[16]; // stack - 0x100 | x8
  void *v44; // d0 | stack - 0x1a0 | stack - 0xf8
  void *v45; // q0 | stack - 0x198 | stack - 0xf0
  void *v46; // d0 | d1 | stack - 0x190 | stack - 0xe8
  unsigned long v47; // q0 | q1 | stack - 0x188 | stack - 0xe0
  unsigned long v48; // d0 | d1 | stack - 0x180 | stack - 0xd8
  unsigned long v49; // q0 | q1 | stack - 0x178 | stack - 0xd0
  unsigned long v50; // d1 | stack - 0x170 | stack - 0xc8
  unsigned long v51; // q1 | stack - 0x168 | stack - 0xc0
  unsigned long v52; // d0 | stack - 0x160 | stack - 0xb8
  unsigned long v53; // q0 | stack - 0x158 | stack - 0xb0
  unsigned long v54; // d0 | d1 | stack - 0x150 | stack - 0xa8
  unsigned long v55; // q0 | q1 | stack - 0x148 | stack - 0xa0
  unsigned long v56; // d0 | d1 | stack - 0x140 | stack - 0x98
  unsigned long v57; // q0 | q1 | stack - 0x138 | stack - 0x90
  unsigned long v58; // stack - 0x130 | stack - 0x88 | x8 | x9
  void *v59; // stack - 0x1d0 | stack - 0x78 | x9
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v6,a0,a1,"cli.sockTimedOutWorktreeNotFounddelta_idRejectedCanceledexpectedReadOnlyDatabaseNoRemoteTooLargeLoginUrlreceivedOverflowGoal\r",8);
  __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path7PathBufECs8hsSsqM5tuH_9delta_app(&v7,&v6);
  if ((int)v7 != 1) { // branch-flip
    v8 = ((int *)&v7)[1];
    v11 = (char (*)[16])__RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(&v8,0x1e,0);
    if (v11) { // branch-flip
label_1006a2ed0:
      v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v11);
    }
    else {
      v11 = (char (*)[16])__RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection17set_write_timeout(&v8,0x1e,0);
      if (v11) goto label_1006a2ed0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1);
      if (!v11)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      *v11 = dat_10776919f;
      v11[1] = dat_1077691af;
      *(unsigned long *)v11[2] = dat_1077691bf;
      v23 = 0xd;
      ((int *)&v7)[1] = 0;
      *(int *)&v7 = 0x28;
      v21 = (void *)v11;
      v22 = (char (*)[16])0x28;
      v12 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_12IpcHandshakeECs8hsSsqM5tuH_9delta_app(&v8,&v7);
      if (v12) { // branch-flip
        v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v12);
        v16 = (char (*)[16])0x28;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v16,1); // crossjump-dupe
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x28,1);
        __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app(&v7,&v8);
        v16 = (char (*)[16])CONCAT44(((int *)&v7)[1],(int)v7);
        v11 = (char (*)[16])v21;
        if (v16 == (char (*)[16])0xffffffffffffffff) goto label_1006a2ed0;
        v18 = (unsigned long)v16 ^ 0x8000000000000000;
        if (0 <= ((int *)&v7)[1])
          v18 = 1;
        if (!v18) {
          *(unsigned __int128 *)v2 = a2[1];
          v22 = SUB168(*a2,8);
          v21 = SUB168(*a2,0);
          v25 = SUB168(*(unsigned __int128 *)v2,8);
          v24 = SUB164(*(unsigned __int128 *)v2,4);
          v23 = SUB164(*(unsigned __int128 *)v2,0);
          v40 = 0;
          ((int *)&v7)[1] = -0x80000000;
          *(int *)&v7 = 0;
          v12 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_10IpcRequestECs8hsSsqM5tuH_9delta_app(&v8,&v7);
          if (v12) { // branch-flip
            v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v12);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs8hsSsqM5tuH_9delta_app(&v7);
            close(v8);
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs8hsSsqM5tuH_9delta_app(&v7);
            v11 = (char (*)[16])__RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(&v8,v15,0xffffffff);
            if (!v11) {
              __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(&v7,&v8);
              v16 = (char (*)[16])CONCAT44(((int *)&v7)[1],(int)v7);
              v11 = (char (*)[16])v21;
              if (v16 != (char (*)[16])0xffffffffffffffff) {
label_1006a2cd4:
                do {
                  v5 = v26;
                  v4 = ((int *)&v7)[1];
                  v3 = (int)v7;
                  v54 = v35;
                  v55 = v36;
                  v56 = v37;
                  v57 = v38;
                  v58 = v39;
                  v46 = v27;
                  v47 = v28;
                  v48 = v29;
                  v49 = v30;
                  v50 = v31;
                  v51 = v32;
                  v52 = v33;
                  v53 = v34;
                  *(unsigned int *)&v2[8] = v23;
                  *(unsigned long *)v2 = (unsigned long)v22;
                  *(unsigned int *)&v2[0xc] = v24;
                  v17 = &v16[0x7ffffffffffffff][3];
                  v1 = v17;
                  if (v16 <= (char (*)[16])0x800000000000000c)
                    v1 = (char *)0x5;
                  v43 = SUB168(*(unsigned __int128 *)v2,8);
                  v42 = v22;
                  v45 = v26;
                  v44 = v25;
                  *(int *)&v7 = (int)v11;
                  ((int *)&v7)[1] = (int)((unsigned long)v11 >> 0x20);
                  v10 = v16;
                  v41 = (void *)v11;
                  if (2 < (long)v1) {
                    if (v1 != (char *)0x3) { // branch-flip
                      if (v1 != (char *)0x4) goto label_1006a302c;
                      v21 = (void *)v22;
                      v24 = (unsigned int)((unsigned long)v25 >> 0x20);
                      v23 = SUB84(v25,0);
                      v22 = v43;
                      v26 = v27;
                      v25 = v5;
                      v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs8hsSsqM5tuH_9delta_app(&v7);
                      v17 = &v10[0x7ffffffffffffff][3];
                      if (v10 <= (char (*)[16])0x800000000000000c)
                        v17 = (char *)0x5;
                      if (v17 < (char *)0x5) goto label_1006a2e74;
label_1006a2e88:
                      v14 = &v10;
label_1006a2e8c:
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc11IpcResponseECs8hsSsqM5tuH_9delta_app(v14);
                    }
                    else {
                      v13 = 0;
                      if (v16 <= (char (*)[16])0x800000000000000c)
                        v17 = (char *)0x5;
                      *(int *)&v7 = v3;
                      ((int *)&v7)[1] = v4;
                      if ((char *)0x4 < v17) goto label_1006a2e88;
label_1006a2e74:
                      if (!(1L << ((unsigned long)v17 & 0x3f) & 0x13U)) goto label_1006a2e88;
                    }
                    close(v8);
                    if (!v6)
                      return v13;
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1); // return-dupe
                    return v13;
                  }
                  v9 = (int *)&v7; // branch-flip
                  if (v1) {
                    if (v1 != (char *)0x1) {
label_1006a302c:
                      ((int *)&v7)[1] = (int)((unsigned long)v16 >> 0x20);
                      *(int *)&v7 = (int)v16;
                      v9 = (int *)&v7;
                      v59 = __RNvXsM_CslVgUnQAawMN_9delta_ipcNtB5_11IpcResponseNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                      v21 = (void *)v11;
                      v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109357c1d,&v9);
                      v14 = (char (**)[16])&v7;
                      goto label_1006a2e8c;
                    }
                    v21 = (void *)v22;
                    v22 = v43;
                    v59 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x109457e24,&v9);
                    v12 = CONCAT44(((int *)&v7)[1],(int)v7);
                  }
                  else {
                    v21 = (void *)v22;
                    v22 = v43;
                    v59 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNtNtCs82bWklYMk3w_3std2io5stdio6__print(0x109457e24,&v9);
                    v12 = CONCAT44(((int *)&v7)[1],(int)v7);
                  }
                  if (v12)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v12,1);
                  v17 = &v10[0x7ffffffffffffff][3];
                  if (v10 <= (char (*)[16])0x800000000000000c)
                    v17 = (char *)0x5;
                  if (((char *)0x5 > v17) && (1L << ((unsigned long)v17 & 0x3f) & 0x13U)) {
                    __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(&v7,&v8);
                    v16 = (char (*)[16])CONCAT44(((int *)&v7)[1],(int)v7);
                    v11 = (char (*)[16])v21;
                    if (v16 == (char (*)[16])0xffffffffffffffff) break;
                    goto label_1006a2cd4;
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc11IpcResponseECs8hsSsqM5tuH_9delta_app(&v10);
                  __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(&v7,&v8);
                  v16 = (char (*)[16])CONCAT44(((int *)&v7)[1],(int)v7);
                  v11 = (char (*)[16])v21;
                } while (v16 != (char (*)[16])0xffffffffffffffff);
              }
            }
            v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v11);
            close(v8);
          }
          if (!v6)
            return v13;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
          return v13;
        }
        if (v18 != 1) { // branch-flip
          v10 = (char (*)[16])v21;
          ((int *)&v7)[1] = (int)((unsigned long)&v10 >> 0x20);
          *(int *)&v7 = (int)&v10;
          v21 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109357caa,&v7);
        }
        else {
          v9 = (int *)CONCAT44(((unsigned int *)&v9)[1],v23);
          v41 = v21;
          v42 = v22;
          ((int *)&v7)[1] = (int)((unsigned long)&v10 >> 0x20);
          *(int *)&v7 = (int)&v10;
          v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v22 = (char (*)[16])&v9;
          v24 = 1;
          v23 = 0x6d3b438;
          v25 = (void *)0x10776b50c;
          v26 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v10 = v16;
          v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109357c45,&v7);
          if (v10) {
            v11 = (char (*)[16])v41;
            v16 = v10;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v16,1);
          }
        }
      }
    }
    close(v8);
  }
  else {
    v11 = (char (*)[16])v21;
    v9 = v19;
    v59 = v20;
    v10 = (char (*)[16])&v9;
    v41 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x109357817,&v10);
    v13 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v11,&v7);
  }
  if (v6)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
  v6 = *(long *)*a2;
  if (v6 == -1)
    return v13;
  if (!v6)
    return v13;
  v19 = ((int **)*a2)[1];
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
  return v13;
}
