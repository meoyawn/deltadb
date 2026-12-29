// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10001a5bc

unsigned long __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(unsigned long *a0,char (*a1)[16],unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5,unsigned long a6,unsigned long a7)
{
  char v1; // w5 | w8
  char v2 [16]; // tmp
  char v3 [16]; // tmp
  char v4 [8]; // stack - 0x280 | x27
  char v5 [8]; // stack - 0x280 | x25
  void *v6; // d0 | stack - 0x1b0 | stack - 0x298 | stack - 0x2c0 | stack - 0x300 | stack - 0x90 | w27 | w8 | x1
  unsigned int v7; // stack - 0x180 | w8
  char v8 [8]; // d0 | q1 | stack - 0x170 | stack - 0x280 | x25 | x27 | x8
  char v9 [16]; // d0 | q0 | q1 | ram 0x100680d98 | stack - 0x168 | stack - 0x170 | stack - 0x190 | stack - 0x2c0 | stack - 0x2e0 | x1 | x24 | x25 | x8
  long v10; // stack - 0x2b0 | x1
  unsigned long v11; // d0 | stack - 0x110 | stack - 0x220
  void *v12; // d0 | stack - 0x178 | stack - 0x1b0 | stack - 0x298 | stack - 0x88 | stack - 0x90 | x0 | x10 | x21 | x28
  void *v13; // d0 | stack - 0x198 | stack - 0x2c8 | x0
  int v14; // stack - 0x17c | stack - 0x2cc | stack - 0x8c | w0 | w27 | w8
  void *v15; // q0 | stack - 0x278 | x24 | x28
  void *v16; // stack - 0x278 | stack - 0x88 | stack - 0xa0 | x21 | x24
  unsigned long v17; // stack - 0x160 | stack - 0x188 | stack - 0x2d8 | x8 | x9
  unsigned int v18; // stack - 0x7c | w0
  unsigned int *v19; // x0 | x24
  long v20; // stack - 0x280 | x0 | x10 | x28 | x8
  unsigned long v21; // x0
  undefined8 v22; // x0 | x21
  void *v23; // pc | stack - 0x178 | stack - 0x268 | stack - 0x278 | x0 | x21 | x28 | x8
  undefined8 v24; // stack - 0x270 | stack - 0x2a8 | x0 | x21 | x26
  void *v25; // pc | stack - 0x168 | stack - 0x278 | x24 | x8
  void *v26; // d0 | stack - 0x1b0 | stack - 0x298 | stack - 0x2fc | stack - 0x300 | w8
  void *v27; // q0 | stack - 0x1a8 | stack - 0x290 | stack - 0x2f8
  unsigned int v28; // stack - 0x2f0 | w0
  unsigned int v29; // stack - 0x2ec | w0
  void *v30; // d0 | stack - 0x198 | stack - 0x2c8 | stack - 0x2e8
  void *v31; // q0 | stack - 0x190 | stack - 0x2c0 | stack - 0x2e0
  unsigned long v32; // stack - 0x188 | stack - 0x2d8 | x8 | x9
  void *v33; // q0 | stack - 0x190 | stack - 0x278 | stack - 0x2c0 | x1 | x28
  unsigned int v34; // stack - 0x2b8
  unsigned int v35; // stack - 0x26c | stack - 0x2b4 | w9
  unsigned long v36; // stack - 0x2a8 | x26
  unsigned long v37; // stack - 0x2a0 | x2
  void *v38; // q0 | stack - 0x1a8 | stack - 0x290 | stack - 0x80 | stack - 0x88 | w0 | x10 | x11 | x22 | x23
  void *v39; // stack - 0x1a0 | stack - 0x288 | stack - 0x80 | w0 | x11 | x8
  char v40 [16]; // d1 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x270 | stack - 0x2b8 | w8 | w9 | x26
  unsigned long v41; // d0 | stack - 0x150 | stack - 0x260
  char *v42; // q0 | stack - 0x148 | stack - 0x258
  unsigned long v43; // d1 | stack - 0x140 | stack - 0x250
  unsigned long v44; // q1 | stack - 0x138 | stack - 0x248
  unsigned long v45; // d0 | d1 | stack - 0x130 | stack - 0x240
  unsigned long v46; // q0 | q1 | stack - 0x128 | stack - 0x238
  unsigned long v47; // d0 | d1 | stack - 0x120 | stack - 0x230
  unsigned long v48; // q0 | q1 | stack - 0x118 | stack - 0x228
  unsigned long v49; // q0 | stack - 0x108 | stack - 0x218
  unsigned long v50; // d1 | stack - 0x100 | stack - 0x210
  unsigned long v51; // q1 | stack - 0x208 | stack - 0xf8
  unsigned long v52; // d0 | d1 | stack - 0x200 | stack - 0xf0
  unsigned long v53; // q0 | q1 | stack - 0x1f8 | stack - 0xe8
  unsigned long v54; // d0 | stack - 0x1f0 | stack - 0xe0 | x8
  unsigned long v55; // q0 | stack - 0x1e8 | stack - 0xd8
  unsigned long v56; // d0 | stack - 0x1e0 | stack - 0xd0
  unsigned long v57; // q0 | stack - 0x1d8 | stack - 0xc8
  unsigned long v58; // d1 | stack - 0x1d0 | stack - 0xc0
  unsigned long v59; // q1 | stack - 0x1c8 | stack - 0xb8
  unsigned long v60; // stack - 0x1c0 | stack - 0xb0 | x8
  void *v61; // q0 | stack - 0x1a8 | stack - 0x290
  void *v62; // stack - 0x1a0 | stack - 0x288 | x8
  void *v63; // d0 | stack - 0x198 | stack - 0x2c8
  void *v64; // q0 | stack - 0x190 | stack - 0x2c0
  unsigned long v65; // stack - 0x188 | stack - 0x2d8 | x9
  int v66; // stack - 0x17c | w8
  void *v67; // stack - 0x178 | stack - 0x268 | x0 | x21
  unsigned long v68; // stack - 0x158
  unsigned long v69; // d0 | stack - 0x150
  char *v70; // q0 | stack - 0x148
  unsigned long v71; // d1 | stack - 0x140
  unsigned long v72; // q1 | stack - 0x138
  unsigned long v73; // d0 | d1 | stack - 0x130
  unsigned long v74; // q0 | q1 | stack - 0x128
  unsigned long v75; // d0 | d1 | stack - 0x120
  unsigned long v76; // q0 | q1 | stack - 0x118
  unsigned long v77; // d0 | stack - 0x110
  unsigned long v78; // q0 | stack - 0x108
  unsigned long v79; // d1 | stack - 0x100
  unsigned long v80; // q1 | stack - 0xf8
  unsigned long v81; // d0 | d1 | stack - 0xf0
  unsigned long v82; // q0 | q1 | stack - 0xe8
  unsigned long v83; // d0 | d1 | stack - 0xe0
  unsigned long v84; // q0 | q1 | stack - 0xd8
  unsigned long v85; // d0 | stack - 0xd0
  unsigned long v86; // q0 | stack - 0xc8
  unsigned long v87; // d1 | stack - 0xc0
  unsigned long v88; // q1 | stack - 0xb8
  unsigned long v89; // stack - 0xb0 | x8
  unsigned long v90; // stack - 0x270 | stack - 0x98 | x26
  void *v91; // q0 | stack - 0x1a8 | stack - 0x290 | stack - 0x2c8 | stack - 0x2f8 | stack - 0x88 | w0 | x0 | x10 | x21 | x28
  void *v92; // stack - 0x80 | w0 | x11 | x22 | x23 | x8
  unsigned long v93; // stack - 0x78 | x0 | x21
  
  if ((((unsigned int)a6 & 0xff) != 2) && (v20 = *(long *)*a1, v20 != -0x7ffffffffffffff4 || ((long *)*a1)[1] == -1)) {
    v26 = (void *)CONCAT44(((unsigned int *)&v26)[1],2);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v6,a4,a5,"cli.sockapp_busy",8);
    v1 = a1[2][0];
    if (v20 != -0x8000000000000000)
      v1 = 2;
    __RNvCs40CL2fjZNU_5delta20connect_or_start_app(&v7,v91,v92,a4,a5,(unsigned char)v1);
    if (!(v7 & 1)) {
      v14 = v66;
      if (v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v6,1);
label_10001ab3c:
      v77 = *(unsigned long *)a1[6];
      v78 = *(unsigned long *)&a1[6][8];
      v79 = *(unsigned long *)a1[7];
      v80 = *(unsigned long *)&a1[7][8];
      v81 = *(unsigned long *)a1[8];
      v82 = *(unsigned long *)&a1[8][8];
      v83 = *(unsigned long *)a1[9];
      v84 = *(unsigned long *)&a1[9][8];
      v69 = *(unsigned long *)a1[2];
      v70 = *(char **)&a1[2][8];
      v71 = *(unsigned long *)a1[3];
      v72 = *(unsigned long *)&a1[3][8];
      v73 = *(unsigned long *)a1[4];
      v74 = *(unsigned long *)&a1[4][8];
      v75 = *(unsigned long *)a1[5];
      v76 = *(unsigned long *)&a1[5][8];
      *(unsigned __int128 *)v9 = *a1;
      v68 = SUB168(a1[1],8);
      v17 = SUB168(a1[1],0);
      __RNvCs40CL2fjZNU_5delta16exchange_request(v8,&v14,v9,a2,a3,a6,a7);
      v21 = (unsigned int)close(v14);
      if ((int)v26 != 2) {
        v6 = v26;
        v91 = v27;
        v92 = (unsigned long)CONCAT44(v29,v28);
        *(void **)v9 = (void **)v30;
        *(void **)&v9[8] = v31;
        v17 = v32;
        v20 = __RNvCs40CL2fjZNU_5delta20finish_private_owner(&v6);
        if (v20) {
          *a0 = 0xfffffffffffffffe;
          a0[1] = v20;
          __RNvXs1_NtCs4r8XWyb23u7_8tempfile3dirNtB5_7TempDirNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v9);
          if (*(unsigned long *)&v9[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v9[8],1);
          if (((int *)&v91)[1] != -1)
            close(((int *)&v91)[1]);
          if ((int)v92 != -1)
            close((int)v92);
          v18 = ((unsigned int *)&v92)[1];
          if (((unsigned int *)&v92)[1] != 0xffffffff)
            v18 = close(((unsigned int *)&v92)[1]);
          v21 = v18;
          if (*(unsigned long *)v8 == 0xfffffffffffffffe)
            return __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v15);
          if (*(unsigned long *)v8 == 0xffffffffffffffff)
            return v21;
          v20 = (long)*(unsigned long *)v8 + 0x7ffffffffffffffa;
          if ((unsigned long)*(unsigned long *)v8 <= 0x8000000000000005)
            v20 = 5;
          if (v20 > 3) {
            if (v20 == 4)
              return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v15);
            if (v20 == 5)
              return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(v8);
            return v21;
          }
          if (v20 == 2)
            return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v15);
          if (v20 == 3)
            return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v15);
          return v21;
        }
        __RNvXs1_NtCs4r8XWyb23u7_8tempfile3dirNtB5_7TempDirNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v9);
        if (*(unsigned long *)&v9[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v9[8],1);
        if (((int *)&v91)[1] != -1)
          close(((int *)&v91)[1]);
        if ((int)v92 != -1)
          close((int)v92);
        v21 = (unsigned long)((unsigned int *)&v92)[1];
        if (((unsigned int *)&v92)[1] != 0xffffffff)
          v21 = (unsigned int)close(((unsigned int *)&v92)[1]);
      }
      a0[0xc] = v11;
      a0[0xd] = v49;
      a0[0xe] = v50;
      a0[0xf] = v51;
      a0[0x10] = v52;
      a0[0x11] = v53;
      a0[0x12] = v54;
      a0[4] = v41;
      a0[5] = (unsigned long)v42;
      a0[6] = v43;
      a0[7] = v44;
      a0[8] = v45;
      a0[9] = v46;
      a0[10] = v47;
      a0[0xb] = v48;
      *a0 = *(unsigned long *)v8;
      a0[1] = (unsigned long)v15;
      a0[2] = *(unsigned long *)v40;
      a0[3] = *(unsigned long *)&v40[8];
      return v21;
    }
    v12 = v67;
    v25 = *(void **)(*(long *)v67 + 0x20);
    memcpy(&v9,&dat_100680d98,0x10);
    v23 = v67;
    if (!(*v25)(v67,v9)) {
      v15 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      *(unsigned long *)v8 = (char[8])&v12;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v17,0x10067ae93,v8);
      v71 = 0xf;
      v72 = CONCAT62(SUB86(v72,2),0xe01);
      v70 = "app_unavailable  ErrorDocumentreasonmessageretryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
      *(unsigned long *)&v2[8] = 0;
      *(unsigned long *)v2 = (unsigned long)*(unsigned long *)&v9[8];
      *(unsigned __int128 *)v9 = *(unsigned __int128 *)v2 << 0x40;
      v23 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v12);
    }
    v12 = v91;
    v38 = v92;
    *(void ***)v9 = &v12;
    *(void **)&v9[8] = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v67 = v23;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10072c98d,v9);
    *(unsigned long *)&v40[8] = (unsigned long)v23;
    *(unsigned long *)v9 = (void **)0xffffffffffffffff;
    v24 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(v8,v9);
    *a0 = 0xfffffffffffffffe;
    a0[1] = v24;
    if (!v6) {
      v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1); // return-dupe
      return v21;
    }
  }
  else {
    v17 = 1;
    v69 = SUB168(dat_10067e8c0,8);
    v68 = SUB168(dat_10067e8c0,0);
    v70._0_6_ = (undefined6)(unsigned int)v70;
    v70 = (char *)((unsigned long)v70 & 0xffffffffffff0000);
    *(unsigned long *)&v9[8] = (void *)0x5;
    *(unsigned long *)v9 = &dat_10067ba48;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1);
    if (!v19)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v19 = 0x706d742f;
    __RINvNtCs4r8XWyb23u7_8tempfile4util13create_helperNtNtB4_3dir7TempDirNCINvMs_B4_NtB4_7Builder10tempdir_inNtNtCs82bWklYMk3w_3std4path7PathBufE0ECs40CL2fjZNU_5delta(v8,v19,4,0x10067ba48,5,1,0,6,v9);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,4,1);
    v4 = *(unsigned long *)v8;
    if (v40[0] == '\x02') {
      v24 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(*(unsigned long *)v8);
      *a0 = 0xfffffffffffffffe;
      a0[1] = v24;
      v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1);
      return v21;
    }
    v23 = v15;
    v35 = *(unsigned int *)&v40[4];
    v13 = (void *)*(unsigned long *)v8;
    v33 = v15;
    v34 = SUB164(*(unsigned __int128 *)v40,0);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v10,*(unsigned long *)v8,v15,"cli.sockapp_busy",8);
    __RNvCs40CL2fjZNU_5delta22current_cli_executable(v9);
    v24 = (unsigned long)*(unsigned long *)v9;
    v22 = (unsigned long)*(unsigned long *)&v9[8];
    v25 = *(unsigned long *)&v9[8];
    if (*(unsigned long *)v9 != (void **)0xffffffffffffffff) { // branch-flip
      __RNvNtCslNj21SK8CUd_21delta_release_channel12installation16app_path_for_cli(v8,*(unsigned long *)&v9[8],v17);
      if (v24)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v24,1);
      v5 = *(unsigned long *)v8;
      v25 = v15;
      if (*(unsigned long *)v8 == 0xffffffffffffffff) goto label_10001a9d4;
      v24 = *(unsigned long *)v40;
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(v9,v15,*(unsigned long *)v40);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v9,"--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xe);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v9,v4,v23);
      v56 = v85;
      v57 = v86;
      v58 = v87;
      v59 = v88;
      v60 = v89;
      v11 = v77;
      v49 = v78;
      v50 = v79;
      v51 = v80;
      v52 = v81;
      v53 = v82;
      v54 = v83;
      v55 = v84;
      v41 = v69;
      v42 = v70;
      v43 = v71;
      v44 = v72;
      v45 = v73;
      v46 = v74;
      v47 = v75;
      v48 = v76;
      *(unsigned long *)&v40[8] = v68;
      *(unsigned long *)v40 = v17;
      memcpy(&v8,&v9,0x10);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,0x10067b794,0xb);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,0x10067ba4d,0xd);
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&v11,0x10067b7ac,0xf,0x10067ba5a,1);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command5stdin(v8,2);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stdout(v8,1);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stderr(v8,1);
      __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(&v6,v8);
      if ((int)v6 != 2) { // branch-flip
        v12 = v6;
        v38 = v91;
        v39 = v92;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v8);
        v24 = v36;
        __RNvCs40CL2fjZNU_5delta12wait_for_app(&v6,v36,v37,&v12);
        if ((int)v6 != 1) {
          v32 = CONCAT44(v35,v34);
          v64 = v33;
          v63 = v13;
          v62 = v39;
          v61 = v38;
          v26 = v12;
          v27 = v38;
          v30 = v13;
          v29 = (unsigned int)((unsigned long)v39 >> 0x20);
          v28 = SUB84(v39,0);
          v31 = v33;
          v14 = ((int *)&v6)[1];
          v65 = v32;
          if (v5)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v5,1);
          if (v10)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v10,1);
          a6 = 2;
          goto label_10001ab3c;
        }
        v20 = __RNvCs40CL2fjZNU_5delta20finish_private_owner(&v12);
        if (v20) {
          *(unsigned long *)v8 = (char[8])v20;
          *(unsigned long *)&v9[8] = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          *(unsigned long *)v9 = (void **)v8;
          __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10067ba5b,v9);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
        }
        v16 = v91;
        v23 = *(void **)(*(long *)v91 + 0x20);
        memcpy(&v9,&dat_100680d98,0x10);
        if ((*v23)(v91,v9)) { // branch-flip
          *a0 = 0xfffffffffffffffe;
          a0[1] = (unsigned long)v91;
        }
        else {
          v15 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          *(unsigned long *)v8 = (char[8])&v16;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v17,0x10067ae93,v8);
          v71 = 0xf;
          v72 = CONCAT62(SUB86(v72,2),0xe01);
          v70 = "app_unavailable  ErrorDocumentreasonmessageretryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
          *(unsigned long *)&v3[8] = 0;
          *(unsigned long *)v3 = (unsigned long)*(unsigned long *)&v9[8];
          *(unsigned __int128 *)v9 = *(unsigned __int128 *)v3 << 0x40;
          v24 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v16);
          *a0 = 0xfffffffffffffffe;
          a0[1] = v24;
        }
        if (((int *)&v38)[1] != -1)
          close(((int *)&v38)[1]);
        if ((int)v39 != -1)
          close((int)v39);
        if (((int *)&v39)[1] != -1)
          close(((int *)&v39)[1]);
      }
      else {
        v22 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v91);
        v16 = v25;
        v90 = v24;
        *(void ***)v9 = &v16;
        *(void **)&v9[8] = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10072c955,v9);
        v93 = v22;
        *(unsigned long *)v9 = (void **)0xffffffffffffffff;
        v24 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(&v6,v9);
        *a0 = 0xfffffffffffffffe;
        a0[1] = v24;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v8);
      }
      if (v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v5,1);
    }
    else {
label_10001a9d4:
      *a0 = 0xfffffffffffffffe;
      a0[1] = (unsigned long)v25;
    }
    if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v10,1);
    __RNvXs1_NtCs4r8XWyb23u7_8tempfile3dirNtB5_7TempDirNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v13);
    if (!v33) {
      v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1);
      return v21;
    }
    v91 = v13;
    v6 = v33;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v6,1);
  v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1);
  return v21;
}