// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100017548

void __RNvCs40CL2fjZNU_5delta16exchange_request(char (*a0)[16],unsigned long a1,char (*a2)[16],unsigned long a3,unsigned long a4,char a5,unsigned long a6) // return-dupe x6
{
  int v1; // w9
  char v2 [16]; // d1 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x2d4 | stack - 0x2d8 | stack - 0x2f0 | x1 | x8
  unsigned long *******v3; // stack - 0x2d8 | stack - 0x2e0 | stack - 0x80 | x2 | x23
  char v4 [16]; // q0 | q1 | stack - 0x2e0
  char v5 [16]; // q1
  char v6 [16]; // tmp
  unsigned long *******v7; // stack - 0x2e0 | stack - 0x2e8 | x25
  unsigned long *******v8; // d0 | stack - 0x190 | stack - 0x2d0
  char v9 [16]; // d0 | q0 | ram 0x10067e880 | stack - 0x108 | stack - 0x110 | stack - 0x240 | stack - 0x2e8 | stack - 0x2f0 | x0 | x1 | x19 | x20 | x24 | x26 | x8
  unsigned long *v10; // stack - 0x248 | x0 | x8
  unsigned long *******v11; // stack - 0x1a0 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x88 | x25 | x8
  long v12; // stack - 0x1a8 | x1 | x8
  char *v13; // d0 | stack - 0x240 | stack - 0x2f0 | x8 | x9
  unsigned long v14; // stack - 0x300 | x0 | x3
  unsigned long *******v15; // stack - 0x100 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x80 | x2 | x23 | x25 | x9
  char *v16; // stack - 0x108 | x0 | x24 | x8 | x9
  long v17; // x0
  undefined8 v18; // stack - 0x2f0 | x0 | x19
  void *v19; // x0 | x20
  undefined8 v20; // x0
  unsigned long v21; // x0
  unsigned long *v22; // stack - 0x248 | x8
  unsigned long v23; // x9
  unsigned long *******v24; // stack - 0x198 | stack - 0xf8 | x0 | x20 | x22 | x23
  unsigned long *******v25; // stack - 0x198 | x20 | x22 | x23
  unsigned long *******v26; // stack - 0x198 | stack - 0x80 | x20 | x22 | x23
  unsigned long *******v27; // stack - 0x1a0 | stack - 0x310 | x8
  unsigned long v28; // stack - 0x2f8 | x1 | x4
  unsigned int v29; // stack - 0x2d8 | stack - 0x88 | w10
  unsigned int v30; // stack - 0x2d4
  unsigned long *******v31; // d0 | q0 | stack - 0x188 | stack - 0x190 | stack - 0x2c8 | stack - 0x2d0
  unsigned long *******v32; // d1 | q0 | stack - 0x180 | stack - 0x188 | stack - 0x2c0 | stack - 0x2c8 | x8
  unsigned long *******v33; // d0 | d1 | stack - 0x180 | stack - 0x2c0 | x8
  unsigned long v34; // q0 | q1 | stack - 0x178 | stack - 0x2b8
  char v35 [16]; // d1 | q0 | q1 | stack - 0x170 | stack - 0x2b0
  char v36 [16]; // d1 | q1 | stack - 0x160 | stack - 0x2a0
  unsigned long v37; // d0 | stack - 0x150 | stack - 0x290
  unsigned long v38; // q0 | stack - 0x148 | stack - 0x288
  unsigned long v39; // d0 | d1 | stack - 0x140 | stack - 0x280
  unsigned long v40; // q0 | q1 | stack - 0x138 | stack - 0x278
  unsigned long v41; // d0 | d1 | stack - 0x130 | stack - 0x270
  unsigned long v42; // q0 | q1 | stack - 0x128 | stack - 0x268
  unsigned long v43; // d1 | stack - 0x120 | stack - 0x260 | x8 | x9
  unsigned long v44; // q1 | stack - 0x258
  char v45; // stack - 0x250 | w23 | w5
  void *v46; // q0 | stack - 0x238 | stack - 0x2e8 | stack - 0x2f0 | x24
  unsigned long *******v47; // d1 | stack - 0x230 | stack - 0x2e0 | stack - 0x2e8 | x0 | x25 | x8
  void *v48; // q1 | stack - 0x228 | x0 | x20
  unsigned long *******v49; // d0 | stack - 0x100 | stack - 0x190 | stack - 0x220 | stack - 0x2d0 | x8
  unsigned long *******v50; // q0 | stack - 0x218
  unsigned long *******v51; // d0 | d1 | stack - 0x180 | stack - 0x210 | stack - 0x2c0 | stack - 0xf0 | x8
  unsigned long v52; // q0 | q1 | stack - 0x178 | stack - 0x208 | stack - 0x2b8 | stack - 0xe8
  unsigned long v53; // d0 | d1 | stack - 0x200 | stack - 0x2b0 | stack - 0xe0
  unsigned long v54; // q0 | q1 | stack - 0x1f8 | stack - 0x2a8 | stack - 0xd8
  unsigned long v55; // d1 | stack - 0x1f0 | stack - 0x2a0 | stack - 0xd0
  unsigned long v56; // q1 | stack - 0x1e8 | stack - 0x298 | stack - 0xc8
  unsigned long v57; // d0 | stack - 0x150 | stack - 0x1e0 | stack - 0x290 | stack - 0xc0
  unsigned long v58; // q0 | stack - 0x148 | stack - 0x1d8 | stack - 0x288 | stack - 0xb8
  unsigned long v59; // d0 | d1 | stack - 0x140 | stack - 0x1d0 | stack - 0x280 | stack - 0xb0
  unsigned long v60; // q0 | q1 | stack - 0x138 | stack - 0x1c8 | stack - 0x278 | stack - 0xa8
  unsigned long v61; // d0 | d1 | stack - 0x130 | stack - 0x1c0 | stack - 0x270 | stack - 0xa0
  unsigned long v62; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0x268 | stack - 0x98
  unsigned long v63; // stack - 0x120 | stack - 0x1b0 | stack - 0x260 | stack - 0x90 | x8 | x9
  unsigned long *******v64; // stack - 0x1a0 | x8
  unsigned long *******v65; // stack - 0x198 | x20 | x22 | x23
  unsigned long *******v66; // d0 | stack - 0x190 | stack - 0x2d0
  unsigned long *******v67; // q0 | stack - 0x188 | stack - 0x2c8
  unsigned long *******v68; // d1 | stack - 0x180 | stack - 0x2c0 | x8
  unsigned long v69; // q1 | stack - 0x178 | stack - 0x2b8
  char v70 [16]; // q0 | stack - 0x170 | stack - 0x2b0
  char v71 [16]; // q1 | stack - 0x160 | stack - 0x2a0
  unsigned long v72; // d0 | stack - 0x150 | stack - 0x290
  unsigned long v73; // q0 | stack - 0x148 | stack - 0x288
  unsigned long v74; // d1 | stack - 0x140 | stack - 0x280
  unsigned long v75; // q1 | stack - 0x138 | stack - 0x278
  unsigned long v76; // d0 | stack - 0x130 | stack - 0x270
  unsigned long v77; // q0 | stack - 0x128 | stack - 0x268
  unsigned long v78; // stack - 0x120 | stack - 0x260 | x8 | x9
  char v79 [16]; // d0 | stack - 0x100 | stack - 0x2d0 | stack - 0x2e0 | x9
  unsigned long *******v80; // q0 | stack - 0x2c8 | stack - 0xf8 | x0 | x20
  unsigned long *******v81; // d0 | stack - 0x2c0 | stack - 0xf0
  unsigned long v82; // q0 | stack - 0x2b8 | stack - 0xe8
  unsigned long v83; // d1 | stack - 0x2b0 | stack - 0xe0
  unsigned long v84; // q1 | stack - 0x2a8 | stack - 0xd8
  unsigned long v85; // d1 | stack - 0x2a0 | stack - 0xd0
  unsigned long v86; // q1 | stack - 0x298 | stack - 0xc8
  unsigned long v87; // d0 | stack - 0x290 | stack - 0xc0
  unsigned long v88; // q0 | stack - 0x288 | stack - 0xb8
  unsigned long v89; // d0 | stack - 0x280 | stack - 0xb0
  unsigned long v90; // q0 | stack - 0x278 | stack - 0xa8
  unsigned long v91; // d1 | stack - 0x270 | stack - 0xa0
  unsigned long v92; // q1 | stack - 0x268 | stack - 0x98
  unsigned long v93; // stack - 0x260 | stack - 0x90 | x8
  unsigned long *******v94; // stack - 0x198 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x80 | x2 | x20 | x22 | x23
  unsigned long v95; // stack - 0x78
  unsigned long v96; // stack - 0x70
  
  v14 = a3;
  v28 = a4;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1);
  if (!v16)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(char (*)[16])v16 = *(unsigned __int128 *)&s_10067ae99[0x556];
  *(char (*)[16])&v16[0x10] = *(unsigned __int128 *)&s_10067ae99[0x566];
  *(unsigned long *)&v16[0x20] = *(unsigned long *)&s_10067ae99[0x576];
  v79 = CONCAT48(0xd,v79);
  *(unsigned long *)&v2[8] = (unsigned long)v16;
  *(unsigned long *)v2 = 0x28;
  v79 = (unsigned long *******)0x28;
  v17 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_12IpcHandshakeECs40CL2fjZNU_5delta(a1,v2);
  if (v17) { // branch-flip
    v19 = (void *)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v17);
    *(unsigned long **)v9 = (unsigned long *)&v14;
    *(void **)&v9[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10072c8f3,v9);
    v48 = v19;
    *(unsigned long *)v9 = (char *)0xffffffffffffffff;
    v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(&v13,v9);
    *(unsigned long *)*a0 = 0xfffffffffffffffe;
    *(unsigned long *)&(*a0)[8] = v18;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x28,1);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x28,1);
    __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_20IpcHandshakeResponseECs40CL2fjZNU_5delta(v9,a1);
    if (*(unsigned long *)v9 != (char *)0xffffffffffffffff) { // branch-flip
      v23 = (unsigned long)*(unsigned long *)v9 ^ 0x8000000000000000;
      if (0 <= (long)*(unsigned long *)v9)
        v23 = 1;
      if (!v23) {
        v37 = *(unsigned long *)a2[6];
        v38 = *(unsigned long *)&a2[6][8];
        v39 = *(unsigned long *)a2[7];
        v40 = *(unsigned long *)&a2[7][8];
        v41 = *(unsigned long *)a2[8];
        v42 = *(unsigned long *)&a2[8][8];
        v43 = *(unsigned long *)a2[9];
        v44 = *(unsigned long *)&a2[9][8];
        v31 = *(unsigned long ********)a2[2];
        v32 = *(unsigned long ********)&a2[2][8];
        v33 = *(unsigned long ********)a2[3];
        v34 = *(unsigned long *)&a2[3][8];
        *(unsigned __int128 *)v35 = a2[4];
        *(unsigned __int128 *)v36 = a2[5];
        *(unsigned __int128 *)v9 = *a2;
        *(unsigned __int128 *)v4 = a2[1];
        v30 = SUB164(*(unsigned __int128 *)v4,0xc);
        v29 = SUB164(*(unsigned __int128 *)v4,8);
        v15 = SUB168(*(unsigned __int128 *)v4,0);
        v45 = a5;
        v17 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_10IpcRequestECs40CL2fjZNU_5delta(a1,v9);
        if (v17) {
          v24 = (unsigned long *******)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v17);
          v13 = (char *)&v14;
          v46 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10072c90f,&v13);
          v80 = v24;
          v13 = (char *)0xffffffffffffffff;
          v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(v2,&v13);
          *(unsigned long *)*a0 = 0xfffffffffffffffe;
          *(unsigned long *)&(*a0)[8] = v18;
          a2 = &v9;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a2); // return-dupe
          return;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(v9);
        v18 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
        *(unsigned long *)v9 = (char *)v18;
        v10 = (unsigned long *)__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v9);
        v13 = (char *)0xffffffffffffffff;
        v12 = 0;
        v64 = (unsigned long *******)0x1;
        v65 = NULL;
        __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs40CL2fjZNU_5delta(v9,a1);
        if (*(unsigned long *)v9 != (char *)0xffffffffffffffff) {
          v26 = NULL;
          v24 = NULL;
          v25 = NULL;
          v27 = (unsigned long *******)0x1;
          do {
            v8 = v31;
            v7 = v15;
            v18 = (unsigned long)*(unsigned long *)&v9[8];
            v3 = (unsigned long *******)CONCAT44(v30,v29);
            v72 = v37;
            v73 = v38;
            v74 = v39;
            v75 = v40;
            v76 = v41;
            v77 = v42;
            v78 = v43;
            v66 = v31;
            v67 = v32;
            v68 = v33;
            v69 = v34;
            memcpy(&v70,&v35,0x10);
            memcpy(&v71,&v36,0x10);
            v16 = &(*(char **)v9)[0x7ffffffffffffff3];
            if (*(char **)v9 <= (char *)0x800000000000000c)
              v16 = (char *)0x5;
            if (3 <= (long)v16) { // branch-flip
              if (6 <= (long)v16) { // branch-flip
                if ((v13 != (char *)0xffffffffffffffff) || (v24 = (unsigned long *******)((long)v25 + (long)v3), (unsigned long *******)0x1000001 <= v24)) {
                  v20 = __RNvCs40CL2fjZNU_5delta17unexpected_result(v14,v28);
                  goto label_100017b68;
                }
                if (v3 <= (unsigned long *******)(v12 - (long)v25)) { // branch-flip
                  if (v3) goto label_100017808;
                }
                else {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(&v12,v25,v3,1,1);
                  v27 = v64;
                  v24 = (unsigned long *******)((long)v65 + (long)v3);
                  v25 = v65;
label_100017808:
                  memcpy((char *)((long)v27 + (long)v25),v7,(unsigned long)v3);
                }
                v65 = v24;
                if ((void *)v18)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v18,1);
                v25 = v24;
                v26 = v24;
              }
              else {
                if (v16 != (char *)0x5) {
                  if (v16 != (char *)0x3) {
                    *(unsigned long *)&v9[8] = (void *)v15;
                    *(unsigned long *)v9 = (char *)v18;
                    v31 = v32;
                    v30 = (unsigned int)((unsigned long)v8 >> 0x20);
                    v29 = SUB84(v8,0);
                    v32 = v33;
                    v15 = v3;
                    v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs40CL2fjZNU_5delta(v9);
                    goto label_100017a00;
                  }
                  if (v26) {
                    v11 = v64;
                    v95 = 0;
                    v96 = 0;
                    v94 = v26;
                    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(v9,&v11);
                    v18 = (unsigned long)*(unsigned long *)v9;
                    v20 = (unsigned long)*(unsigned long *)&v9[8];
                    if (*(unsigned long *)v9 == (char *)0xffffffffffffffff) {
                      v18 = __RNCNvCs40CL2fjZNU_5delta16exchange_requests2_0B3_(v14,v28,*(unsigned long *)&v9[8]);
                      goto label_100017a00;
                    }
                    v89 = v39;
                    v90 = v40;
                    v91 = v41;
                    v92 = v42;
                    v93 = v43;
                    v81 = v33;
                    v82 = v34;
                    v83 = *(unsigned long *)v35;
                    v84 = *(unsigned long *)&v35[8];
                    v85 = *(unsigned long *)v36;
                    v86 = *(unsigned long *)&v36[8];
                    v87 = v37;
                    v88 = v38;
                    *(unsigned int *)&v2[8] = v29;
                    *(unsigned long *)v2 = (unsigned long)v15;
                    *(unsigned int *)&v2[0xc] = v30;
                    v79 = v31;
                    v80 = v32;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCslVgUnQAawMN_9delta_ipc9IpcResultEECs40CL2fjZNU_5delta(&v13);
                    v13 = (char *)v18;
                    v46 = (void *)v20;
                    v59 = v89;
                    v60 = v90;
                    v61 = v91;
                    v62 = v92;
                    v63 = v93;
                    v51 = v81;
                    v52 = v82;
                    v53 = v83;
                    v54 = v84;
                    v55 = v85;
                    v56 = v86;
                    v57 = v87;
                    v58 = v88;
                    v47 = (unsigned long *******)*(unsigned long *)v2;
                    v48 = (void *)*(unsigned long *)&v2[8];
                    v49 = v79;
                    v50 = (void *)v80;
                  }
                  *(unsigned long *)a0[6] = v57;
                  *(unsigned long *)&a0[6][8] = v58;
                  *(unsigned long *)a0[7] = v59;
                  *(unsigned long *)&a0[7][8] = v60;
                  *(unsigned long *)a0[8] = v61;
                  *(unsigned long *)&a0[8][8] = v62;
                  *(unsigned long *)a0[9] = v63;
                  *(unsigned long ********)a0[2] = v49;
                  *(void **)&a0[2][8] = v50;
                  *(unsigned long ********)a0[3] = v51;
                  *(unsigned long *)&a0[3][8] = v52;
                  *(unsigned long *)a0[4] = v53;
                  *(unsigned long *)&a0[4][8] = v54;
                  *(unsigned long *)a0[5] = v55;
                  *(unsigned long *)&a0[5][8] = v56;
                  *(unsigned long *)&v4[8] = (unsigned long)v46;
                  *(unsigned long *)v4 = (unsigned long)v13;
                  *(unsigned long *)&v5[8] = (unsigned long)v48;
                  *(unsigned long *)v5 = (unsigned long)v47;
                  *a0 = *(unsigned __int128 *)v4;
                  a0[1] = *(unsigned __int128 *)v5;
                  if (!v12) goto label_100017cf8;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v12,1);
                  v1 = *(int *)&v10[2];
                  *(int *)&v10[2] = v1 + -1;
                  v22 = v10;
                  if (v1 + -1)
                    return;
                  goto label_100017d0c;
                }
                if ((v13 != (char *)0xffffffffffffffff) || (v24)) {
                  *(unsigned long *)&v2[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                  *(unsigned long *)v2 = (unsigned long)&v14;
                  v18 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072bf64,v2);
                  *(unsigned long *)*a0 = 0xfffffffffffffffe;
                  *(unsigned long *)&(*a0)[8] = v18;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(v9);
                  goto label_100017df8;
                }
                v63 = v43;
                v57 = v37;
                v58 = v38;
                v59 = v39;
                v60 = v40;
                v61 = v41;
                v62 = v42;
                v49 = v31;
                v50 = (void *)v32;
                v51 = v33;
                v52 = v34;
                v53 = *(unsigned long *)v35;
                v54 = *(unsigned long *)&v35[8];
                v55 = *(unsigned long *)v36;
                v56 = *(unsigned long *)&v36[8];
                v46 = *(unsigned long *)&v9[8];
                v47 = v15;
                v48 = (void *)CONCAT44(v30,v29);
                v25 = NULL;
                v13 = *(char **)v9;
              }
            }
            else {
              if (v16) { // branch-flip
                if (v16 == (char *)0x1) {
                  v17 = __RNvXsn_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6StderrNtB7_5Write9write_all(a6,v15);
                  goto label_1000177d0;
                }
                v11 = v15;
                *(unsigned long *)&v2[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                *(unsigned long *)v2 = (unsigned long)&v11;
                v94 = v3;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x10072bf93,v2);
                v20 = (unsigned long)*(unsigned long *)&v9[8];
                v17 = __RNvXsn_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6StderrNtB7_5Write9write_all(a6,*(unsigned long *)&v9[8],v15);
                if (v17) {
                  v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v17);
                  *(unsigned long *)*a0 = 0xfffffffffffffffe;
                  *(unsigned long *)&(*a0)[8] = v21;
                  if (*(unsigned long *)v9)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,*(unsigned long *)v9,1);
                  goto label_100017da4;
                }
                if (*(unsigned long *)v9)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,*(unsigned long *)v9,1);
              }
              else {
                v17 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v10,v15,v3);
label_1000177d0:
                if (v17) {
                  v20 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v17);
label_100017b68:
                  *(unsigned long *)*a0 = 0xfffffffffffffffe;
                  *(unsigned long *)&(*a0)[8] = v20;
label_100017da4:
                  if ((void *)v18)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v18,1);
                  goto label_100017df8;
                }
              }
              if ((void *)v18)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v18,1);
            }
            __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs40CL2fjZNU_5delta(v9,a1);
          } while (*(unsigned long *)v9 != (char *)0xffffffffffffffff);
        }
        v24 = (unsigned long *******)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(*(unsigned long *)&v9[8]);
        *(unsigned long **)v9 = (unsigned long *)&v14;
        *(void **)&v9[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10072c92a,v9);
        v80 = v24;
        *(unsigned long *)v9 = (char *)0xffffffffffffffff;
        v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(v2,v9);
label_100017a00:
        *(unsigned long *)*a0 = 0xfffffffffffffffe;
        *(unsigned long *)&(*a0)[8] = v18;
label_100017df8:
        if (v12)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v12,1);
        if (v13 != (char *)0xffffffffffffffff) {
          v16 = &v13[0x7ffffffffffffffa];
          if (v13 <= (char *)0x8000000000000005)
            v16 = (char *)0x5;
          if (4 <= (long)v16) { // branch-flip
            if (v16 == (char *)0x4) {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta((unsigned long)&v13 | 8);
              v1 = *(int *)&v10[2];
              *(int *)&v10[2] = v1 + -1;
              v22 = v10;
              if (v1 + -1)
                return;
              goto label_100017d0c;
            }
            if (v16 == (char *)0x5) {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v13);
              v1 = *(int *)&v10[2];
              *(int *)&v10[2] = v1 + -1;
              v22 = v10;
              if (v1 + -1)
                return;
              goto label_100017d0c;
            }
          }
          else if (v16 != (char *)0x2) { // branch-flip
            if (v16 == (char *)0x3) {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta((unsigned long)&v13 | 8);
              v1 = *(int *)&v10[2];
              *(int *)&v10[2] = v1 + -1;
              v22 = v10;
              if (v1 + -1)
                return;
              goto label_100017d0c;
            }
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta((unsigned long)&v13 | 8);
          }
        }
label_100017cf8:
        v1 = *(int *)&v10[2];
        *(int *)&v10[2] = v1 + -1;
        v22 = v10;
        if (v1 + -1)
          return;
label_100017d0c:
        v22[1] = 0;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v22);
        return;
      }
      if (v23 != 1) { // branch-flip
        *(unsigned long *)v2 = (unsigned long)*(unsigned long *)&v9[8];
        v13 = v2;
        v46 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v15,0x10072bea6,&v13);
        v32 = (unsigned long *******)0x10067eb38;
        v33 = (unsigned long *******)0x8;
        v34 = CONCAT62(SUB86(v34,2),0xe01);
        memcpy(&v9,&dat_10067e880,0x10);
        v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
      }
      else {
        v11 = (unsigned long *******)CONCAT44(((unsigned int *)&v11)[1],v29);
        memcpy(&v2,&v9,0x10);
        v79 = v15;
        v13 = "\r";
        v46 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v47 = (unsigned long *******)v2;
        v48 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v49 = (unsigned long *******)&v11;
        v50 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v15,0x10072be36,&v13);
        v33 = (unsigned long *******)0x10;
        v34 = CONCAT62(SUB86(v34,2),0xd00);
        v32 = &dat_10067ea00;
        *(unsigned long *)&v6[8] = 0;
        *(unsigned long *)v6 = (unsigned long)*(unsigned long *)&v9[8];
        *(unsigned __int128 *)v9 = *(unsigned __int128 *)v6 << 0x40;
        v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
        if ((unsigned long ******)*(unsigned long *)v2)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v2[8],*(unsigned long *)v2,1);
      }
    }
    else {
      v47 = (unsigned long *******)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(*(unsigned long *)&v9[8]);
      v13 = "Delta app did not complete the CLI protocol handshake; restart Delta and retrya sequence";
      v46 = (void *)0x4e;
      *(unsigned long *)v9 = (char *)0xffffffffffffffff;
      v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs40CL2fjZNU_5delta(&v13,v9);
    }
    *(unsigned long *)*a0 = 0xfffffffffffffffe;
    *(unsigned long *)&(*a0)[8] = v18;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a2);
  return;
}