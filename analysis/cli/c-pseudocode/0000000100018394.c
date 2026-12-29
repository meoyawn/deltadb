// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100018394

void __RNvCs40CL2fjZNU_5delta20connect_or_start_app(struct_3 *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4,char a5) // return-dupe x4
{
  char v1 [16]; // q1 | stack - 0x170 | stack - 0x174 | stack - 0x175 | stack - 0x176 | stack - 0x177 | stack - 0x178 | stack - 0x260 | x20 | x23
  char v2 [16]; // stack - 0x260
  undefined8 v3; // stack - 0x260 | x23
  undefined8 v4; // tmp
  char v5; // stack - 0x178
  void *v6; // stack - 0x170 | x20 | x26 | x8
  unsigned long v7; // d0 | stack - 0x118 | stack - 0x200
  long v8; // stack - 0x90 | x1
  int v9; // stack - 0x190 | w27
  unsigned long v10; // stack - 0x88 | stack - 0xb0 | x25
  void *v11; // stack - 0xa0 | x8
  long v12; // x0 | x23 | x26
  void *v13; // stack - 0x170 | stack - 0x188 | stack - 0x78 | x0 | x26
  unsigned long v14; // x2
  unsigned long v15; // x0 | x23
  unsigned long v16; // x24
  unsigned long v17; // stack - 0x168 | stack - 0x180 | x1 | x24
  int v18; // stack - 0x190 | w27
  void *v19; // stack - 0x170 | x20 | x28
  char v20 [16]; // stack - 0x250 | stack - 0x268 | x28 | x8
  unsigned long v21; // d0 | stack - 0x158 | stack - 0x240
  unsigned long v22; // q0 | stack - 0x150 | stack - 0x238
  unsigned long v23; // d1 | stack - 0x148 | stack - 0x230
  unsigned long v24; // q1 | stack - 0x140 | stack - 0x228
  unsigned long v25; // d0 | d1 | ram 0x10067eb10 | stack - 0x138 | stack - 0x220
  unsigned long v26; // q1 | stack - 0x130 | stack - 0x218
  unsigned long v27; // d0 | stack - 0x128 | stack - 0x210
  unsigned long v28; // q0 | stack - 0x120 | stack - 0x208
  unsigned long v29; // q0 | stack - 0x110 | stack - 0x1f8
  unsigned long v30; // d1 | stack - 0x108 | stack - 0x1f0
  unsigned long v31; // q1 | stack - 0x100 | stack - 0x1e8
  unsigned long v32; // d1 | stack - 0x1e0 | stack - 0xf8
  unsigned long v33; // q1 | stack - 0x1d8 | stack - 0xf0
  unsigned long v34; // d0 | stack - 0x1d0 | stack - 0xe8
  unsigned long v35; // q0 | stack - 0x1c8 | stack - 0xe0
  unsigned long v36; // d0 | stack - 0x1c0 | stack - 0xd8
  unsigned long v37; // q0 | stack - 0x1b8 | stack - 0xd0
  unsigned long v38; // d1 | stack - 0x1b0 | stack - 0xc8
  unsigned long v39; // q1 | stack - 0x1a8 | stack - 0xc0
  unsigned long v40; // stack - 0x1a0 | stack - 0xb8 | x8
  unsigned int v41; // stack - 0x18c | w28
  void *v42; // stack - 0x170 | stack - 0x188 | stack - 0x78 | w0 | x0 | x26
  unsigned long v43; // stack - 0x168 | stack - 0x180 | w0 | x24
  char v44; // stack - 0x177
  char v45; // stack - 0x176
  char v46; // stack - 0x175
  unsigned int v47; // stack - 0x174 | w28 | w8
  unsigned long v48; // stack - 0x168 | x24
  unsigned long v49; // d0 | stack - 0x158
  unsigned long v50; // q0 | stack - 0x150
  unsigned long v51; // d1 | stack - 0x148
  unsigned long v52; // q1 | stack - 0x140
  unsigned long v53; // d1 | stack - 0x138
  unsigned long v54; // q1 | stack - 0x130
  unsigned long v55; // d0 | stack - 0x128
  unsigned long v56; // q0 | stack - 0x120
  unsigned long v57; // d0 | stack - 0x118
  unsigned long v58; // q0 | stack - 0x110
  unsigned long v59; // d1 | stack - 0x108
  unsigned long v60; // q1 | stack - 0x100
  unsigned long v61; // d1 | stack - 0xf8
  unsigned long v62; // q1 | stack - 0xf0
  unsigned long v63; // d0 | stack - 0xe8
  unsigned long v64; // q0 | stack - 0xe0
  unsigned long v65; // d0 | stack - 0xd8
  unsigned long v66; // q0 | stack - 0xd0
  unsigned long v67; // d1 | stack - 0xc8
  unsigned long v68; // q1 | stack - 0xc0
  unsigned long v69; // stack - 0xb8 | x8
  unsigned long v70; // stack - 0x80 | stack - 0xa8 | x26
  void *v71; // stack - 0x98
  unsigned long v72; // stack - 0x88 | x25
  unsigned long v73; // stack - 0x80 | x26
  void *v74; // stack - 0x170 | stack - 0x188 | stack - 0x78 | x0 | x26
  
  __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(&v5,a1,a2);
  if (CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5))) != 1) {
    a0->field_0x0 = 0;
    a0->field_0x4 = v47;
    return;
  }
  v19 = v6;
  v16 = (unsigned long)v6 & 3;
  if (2 <= v16) { // branch-flip
    v15 = (unsigned long)v6 >> 0x20;
    if (v16 == 2)
      v15 = (**(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8))(v15);
  }
  else if (v16) // branch-flip
    v15 = (unsigned char)v6[0x1f];
  else {
    v15 = (unsigned char)v6[0x10];
  }
  if (v15 & 0xfd) // branch-flip
    a0->field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v19);
  else {
    if (2 <= v16 - 2 && v16) { // branch-flip
      v6 = &v19[-1];
      v5 = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v6);
      __RNvCs40CL2fjZNU_5delta22current_cli_executable(&v5);
      v12 = CONCAT44(v47,CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5))));
      memcpy(&v2,&v1,0x10);
      v19 = v6;
    }
    else {
      __RNvCs40CL2fjZNU_5delta22current_cli_executable(&v5);
      v12 = CONCAT44(v47,CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5))));
      memcpy(&v2,&v1,0x10);
      v19 = v6;
    }
    *(void **)&v1[8] = v19;
    if (v12 != -1) {
      memcpy(&v1,&v2,0x10);
      v6 = v19;
      __RNvNtCslNj21SK8CUd_21delta_release_channel12installation16app_path_for_cli(v1,v19,v48);
      if (v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v12,1);
      v3 = *(unsigned long *)v1;
      v4 = (unsigned long)*(unsigned long *)&v1[8];
      if (*(unsigned long *)v1 != -1) {
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&v5,*(unsigned long *)&v1[8],*(unsigned long *)v20);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&v5,"--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xe);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&v5,a3,a4);
        v36 = v65;
        v37 = v66;
        v38 = v67;
        v39 = v68;
        v40 = v69;
        v7 = v57;
        v29 = v58;
        v30 = v59;
        v31 = v60;
        v32 = v61;
        v33 = v62;
        v34 = v63;
        v35 = v64;
        v21 = v49;
        v22 = v50;
        v23 = v51;
        v24 = v52;
        v25 = v53;
        v26 = v54;
        v27 = v55;
        v28 = v56;
        v1[1] = v44;
        v1[0] = v5;
        v1[2] = v45;
        v1[3] = v46;
        *(unsigned int *)&v1[4] = v47;
        *(unsigned long *)&v1[8] = v6;
        if (a5) { // branch-flip
          if (a5 != '\x02') goto label_100018584;
          v17 = 0x10067b794;
          v14 = 0xb;
        }
        else {
          v17 = 0x10067b79f;
          v14 = 0xd;
        }
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v1,v17,v14);
label_100018584:
        __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&v7,0x10067b7ac,0xf);
        v17 = 1;
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command5stdin(v1,1);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stdout(v1,1);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stderr(v1,1);
        v25 = dat_10067eb10;
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v8,a3,a4,0x10067ba21,10);
        v44 = 1;
        v5 = 0xff;
        v45 = 1;
        v12 = __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&v5,v72,v73);
        v19 = (void *)*(unsigned long *)v20; // branch-flip
        if (v12) {
          v10 = v72;
          v70 = v73;
          v11 = (void *)&v10;
          v71 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10072c968,&v11);
          v13 = (void *)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v12,&v5);
          v18 = 2;
        }
        else {
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(v1,v72,v73);
          __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(&v5,v1);
          v18 = CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5)));
          if (v18 != 2) { // branch-flip
            v17 = v48;
            v13 = v6;
            v19 = (void *)(unsigned long)v47;
          }
          else {
            v13 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v6);
          }
        }
        if (v8)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v8,1);
        if (v18 != 2) { // branch-flip
          v41 = SUB84(v19,0);
          v9 = v18;
          v42 = v13;
          v43 = v17;
          __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10067b7bb,0x5f);
          __RNvCs40CL2fjZNU_5delta12wait_for_app(a0,a1,a2,&v9);
          if (((int *)&v42)[1] != -1)
            close(((int *)&v42)[1]);
          if ((int)v43 != -1)
            close(v43);
          if (((int *)&v43)[1] != -1)
            close(((int *)&v43)[1]);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v1);
          if (!v3)
            return;
        }
        else {
          v11 = (void *)v4;
          v71 = (void *)*(unsigned long *)v20;
          v47 = (unsigned long)&v11 >> 0x20;
          v46 = (char)((unsigned long)&v11 >> 0x18);
          v45 = (char)((unsigned long)&v11 >> 0x10);
          v44 = (char)((unsigned long)&v11 >> 8);
          v5 = SUB81(&v11,0);
          v6 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10072c955,&v5);
          v47 = 0xffffffff;
          v46 = 0xff;
          v45 = 0xff;
          v44 = 0xff;
          v5 = 0xff;
          v74 = v13;
          a0->field_0x8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(&v8,&v5);
          a0->field_0x0 = 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v1);
          if (!v3)
            return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
        return;
      }
    }
    a0->field_0x8 = (unsigned long)*(void **)&v1[8];
  }
  a0->field_0x0 = 1;
  return;
}