// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100018df0

void __RNvCs40CL2fjZNU_5delta22render_worktree_result(long *a0,long *a1,unsigned long a2) // return-dupe x6
{
  unsigned long v1; // x22 | x28
  unsigned long *v2; // stack - 0x140 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x20 | x28 | x8
  char v3 [16]; // q0 | ram 0x10067b886 | ram 0x10067b88a | x1:x0
  char v4 [16]; // stack - 0x198
  char v5 [16]; // stack - 0xe6 | stack - 0xe8 | w22
  char v6 [16]; // stack - 0xe6 | stack - 0xe8 | w22
  long v7; // q1 | stack - 0x210 | stack - 0xc8 | x0
  long *v8; // stack - 0x148 | stack - 0x1a0 | stack - 0x258 | x10 | x21 | x8 | x9
  char v9 [8]; // q0 | q1 | stack - 0x100 | stack - 0x1b0 | w8 | x1 | x8
  long *v10; // d0 | stack - 0x248 | x1 | x10 | x21 | x8 | x9
  long *v11; // d0 | stack - 0x148 | stack - 0x200 | x1 | x11 | x22 | x23 | x8 | x9
  char v12 [16]; // d0 | q0 | q1 | ram 0x10067e8a0 | ram 0x10067e8b0 | stack - 0x100 | stack - 0x198 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1f8 | stack - 0x200 | stack - 0xf0 | x0 | x1 | x21 | x8
  long v13; // d0 | stack - 0x160
  long *v14; // stack - 0x110 | x1 | x10 | x20 | x8
  long *v15; // stack - 0x88 | x25 | x8
  char v16 [17]; // stack - 0x71
  long *v17; // stack - 0x130 | x14
  unsigned long v18; // stack - 0x120 | x12
  bool v19; // tmpzr | zr
  long *v20; // stack - 0x138 | stack - 0x148 | stack - 0x1a0 | stack - 0x200 | stack - 0x248 | stack - 0x258 | stack - 0x268 | x0 | x1 | x21 | x22 | x23 | x24 | x25 | x26 | x9
  unsigned long *v21; // stack - 0x140 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x0 | x19 | x20 | x26 | x28 | x8
  unsigned long v22; // stack - 0x100 | stack - 0x80 | x0 | x19 | x23 | x24
  void *v23; // stack - 0x1a0 | x0 | x20 | x22
  struct_5 *v24; // x0 | x21
  unsigned int *v25; // stack - 0x1a0 | x0
  long v26; // stack - 0x1a0 | stack - 0x1a8 | stack - 0x240 | stack - 0xf8 | x0 | x1 | x10 | x19 | x21 | x23 | x24
  struct_6 *v27; // x0 | x20
  unsigned long v28; // x0 | x10
  long *v29; // stack - 0x138 | stack - 0x88 | x0 | x23 | x25
  long v30; // x1
  unsigned long v31; // stack - 0x198 | stack - 0x1a8 | stack - 0xf0 | x0 | x1 | x11 | x13 | x14 | x16 | x17 | x19 | x2 | x21 | x22 | x8
  long v32; // stack - 0x260 | x8 | x9
  long v33; // x22 | x8
  char (*v34)[16]; // x8
  unsigned long *v35; // x12 | x9
  unsigned long *v36; // x9
  unsigned long v37; // x1 | x11 | x13 | x14 | x16 | x8
  unsigned long v38; // x11
  unsigned long v39; // x13 | x14 | x16 | x17 | x8
  unsigned long v40; // x13 | x14 | x16 | x2 | x8
  unsigned long v41; // x15
  unsigned long v42; // x19
  long v43; // x20
  unsigned long *v44; // stack - 0x140 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x20 | x28 | x8
  unsigned short v45; // stack - 0xe8 | w22
  void *v46; // x22 | x23
  unsigned long v47; // x23
  unsigned long v48; // x26
  unsigned long *v49; // stack - 0x198 | x26 | x28
  unsigned long v50; // x27
  unsigned long v51; // stack - 0x258 | x8 | x9
  unsigned long v52; // stack - 0x250 | x10 | x9
  long v53; // q0 | stack - 0x240 | x0 | x9
  long v54; // stack - 0x238 | x8
  unsigned long v55; // stack - 0x230
  unsigned long v56; // d0 | stack - 0x228
  char v57 [16]; // d1 | q0 | q1 | ram 0x10075d3e8 | stack - 0x220
  long v58; // stack - 0x208 | x1 | x8
  void *v59; // q0 | stack - 0x1f8 | x10 | x9
  long *v60; // stack - 0x138 | stack - 0x1f0 | x8
  long **v61; // q1 | stack - 0x1e8 | stack - 0xe0
  void *v62; // stack - 0x1c0 | stack - 0xb8 | x8
  char v63 [16]; // q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1f0 | stack - 0xf0 | x1 | x21 | x8 | x9
  long **v64; // d0 | stack - 0x190 | stack - 0xe0
  void *v65; // q0 | stack - 0x188 | stack - 0xd8
  long **v66; // d1 | stack - 0x180 | stack - 0xd0
  unsigned long *v67; // stack - 0x170 | stack - 0xc0 | x8
  long v68; // q0 | stack - 0x158
  long v69; // stack - 0x150 | stack - 0x1a0 | stack - 0x238 | x1 | x8
  unsigned long *v70; // stack - 0x140 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x250 | x0 | x19 | x28 | x8 | x9
  long *v71; // stack - 0x138 | x10 | x23 | x25 | x8
  unsigned long v72; // stack - 0x128 | x13
  unsigned long v73; // stack - 0x118 | x11
  unsigned long v74; // stack - 0x108 | x9
  long v75; // d0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x200 | stack - 0xf8 | x0 | x23 | x8
  undefined6 v76; // stack - 0xe6
  long **v77; // d0 | q1 | stack - 0xe0 | stack - 0xf0 | x10 | x19 | x23 | x8
  void *v78; // q0 | stack - 0xd8
  long **v79; // d1 | stack - 0xd0 | x8
  unsigned short v80; // stack - 0xc8
  undefined6 v81; // stack - 0xc6
  unsigned long *v82; // stack - 0xc0 | x8
  void *v83; // stack - 0xb8 | x8
  unsigned long v84; // stack - 0xb0
  unsigned short v85; // stack - 0xa8
  long **v86; // stack - 0xa0 | x8
  void *v87; // stack - 0x98
  unsigned long v88; // stack - 0x80 | x24
  char v89 [10]; // d1 | q0 | stack - 0x1a0 | stack - 0x1f0 | stack - 0x1f8 | stack - 0x238 | stack - 0xe8 | stack - 0xf0 | x21 | x8 | x9
  
  v31 = *a1 + 0x8000000000000001U & *a1 >> 0x3f;
  v20 = a0;
  if (!(a2 & 1)) {
    if (3 <= (long)v31) {
      if (4 < (long)v31) {
        if (v31 == 5) {
          v8 = &a1[1];
          v20 = (long *)a1[0xc];
          v11 = (long *)a1[8];
          v59 = a1[9];
          *(long ***)v9 = (long **)&v10;
          v75 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          *(void **)&v89[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          *(unsigned long *)v89 = (unsigned long)&v8;
          v78 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v10 = v20;
          v77 = &v11;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c2cb,v9);
          if (v20) {
            v26 = (long)v20 * 0x50;
            v20 = (long *)(a1[0xb] + 0x40);
            do {
              *(long ***)v9 = (long **)&v20[-5];
              v11 = (long *)v20[-1];
              v59 = (void *)*v20;
              v75 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              *(void **)&v89[8] = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              *(unsigned long *)v89 = (unsigned long)&v11;
              v31 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c2f7,v9);
              if (v31 & 1) goto label_100019e08;
              v20 = &v20[10];
              v26 -= 0x50;
            } while (v26);
          }
          goto label_1000194bc;
        }
        v11 = &a1[1];
        *(unsigned long *)v12 = (unsigned long)&a1[4];
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v9 = (char[8])&v11;
        *(void **)&v89[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v89 = (unsigned long)v12;
        v22 = 0x10072c300;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v22,v9); // return-dupe
        return;
      }
      if (v31 == 3) {
        v11 = &a1[1];
        *(unsigned __int128 *)v12 = *(char (*)[16])&a1[5];
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v9 = (char[8])&v11;
        *(void **)&v89[8] = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        *(unsigned long *)v89 = (unsigned long)v12;
        v22 = 0x10072c249;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v22,v9);
        return;
      }
      v15 = &a1[10];
      v14 = &a1[1];
      if (*v15 != -1) { // branch-flip
        v19 = ((char *)a1)[0x81] == '\0';
        v8 = &dat_10067ea20;
        if (v19)
          v8 = (long *)0x10067eb50;
        v70 = (unsigned long *)0x10;
        if (v19)
          v70 = (unsigned long *)0x8;
        v10 = (long *)a1[5];
        v53 = a1[6];
        v11 = (long *)0x10067b896;
        if (a1[0xd] != -1)
          v11 = (long *)a1[0xe];
        v59 = (void *)3;
        if (a1[0xd] != -1)
          v59 = (void *)a1[0xf];
        *(long ***)v9 = (long **)&v8;
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(void **)&v89[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v89 = (unsigned long)&v15;
        v77 = &v10;
        v78 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v79 = &v11;
        v81 = 0x10008;
        v80 = 0xadcc;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c25c,v9);
        if (a1[9]) {
          __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs40CL2fjZNU_5delta(v9,a1[8],a1[9],0x10067b94d,2);
          v59 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v11 = (long *)v9;
          v31 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c299,&v11);
          if (v31 & 1) {
            v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
            *a0 = -1;
            a0[1] = v26;
            if (*(unsigned long *)v9)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,*(unsigned long *)v9,1);
            goto label_100019e14;
          }
          if (*(unsigned long *)v9)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,*(unsigned long *)v9,1);
        }
      }
      else {
        v10 = &dat_10067b984;
        if (!*(char *)&a1[0x10])
          v10 = &dat_10067b94f;
        v53 = 0x23;
        if (!*(char *)&a1[0x10])
          v53 = 0x35;
        v11 = (long *)a1[5];
        v59 = (void *)a1[6];
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v9 = (char[8])&v10;
        *(void **)&v89[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v89 = (unsigned long)&v14;
        v77 = &v11;
        v78 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c2bd,v9);
        if (((unsigned char *)a1)[0x82] & 1) {
          v26 = *(unsigned long *)v63;
          if ((unsigned long)(*(unsigned long *)v12 - *(unsigned long *)v63) < 0x51) goto label_10001a3d8;
          goto label_100019b20;
        }
      }
label_100019b58:
      *a0 = *(unsigned long *)v12;
      a0[1] = *(unsigned long *)&v12[8];
      v69 = *(unsigned long *)v63;
      goto label_10001a2c8;
    }
    if (!v31) {
      v15 = &a1[3];
      v8 = &a1[6];
      v10 = &a1[9];
      *(long ***)v9 = (long **)&v14;
      v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      *(void **)&v89[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      *(unsigned long *)v89 = (unsigned long)&v8;
      v77 = &v15;
      v78 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v79 = &v10;
      v81 = 0x10008;
      v80 = 0x418;
      v14 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10072c1d9,v9);
      if (*(unsigned char *)&a1[0x12] & 1) {
        if ((unsigned long)(*(unsigned long *)v12 - *(unsigned long *)v63) < 0x1c)
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(v12,*(unsigned long *)v63,0x1c,1,1);
        v21 = (unsigned long *)(*(unsigned long *)&v12[8] + *(long *)v63);
        *v21 = dat_10067b87a;
        v21[1] = CONCAT44(dat_10067b886,dat_10067b882);
        memcpy(&v3[4],&dat_10067b88a,0xc);
        *(unsigned int *)v3 = dat_10067b886;
        *(char (*)[16])((long)v21 + 0xc) = *(unsigned __int128 *)v3;
        *(long *)v63 += 0x1c;
      }
      if (a1[0xe]) {
        v20 = (long *)a1[0xd];
        v26 = a1[0xe] * 0x18;
        do {
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v11 = v20;
          *(long ***)v9 = (char[8])&v11;
          if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c20b,v9) & 1) goto label_100019e08;
          v20 = &v20[3];
          v26 -= 0x18;
        } while (v26);
      }
      if (a1[0x11]) {
        v20 = (long *)a1[0x10];
        v26 = a1[0x11] * 0x18;
        do {
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v11 = v20;
          *(long ***)v9 = (char[8])&v11;
          v31 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v12,0x10075d458,0x10072c227,v9);
          if (v31 & 1) goto label_100019e08;
          v20 = &v20[3];
          v26 -= 0x18;
        } while (v26);
      }
label_1000194bc:
      *a0 = *(unsigned long *)v12;
      a0[1] = *(unsigned long *)&v12[8];
      a0[2] = *(unsigned long *)v63;
      return;
    }
    if (v31 == 1) {
      *(unsigned long *)v12 = (unsigned long)&a1[1];
      v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      *(unsigned long *)v9 = (char[8])v12;
      v22 = 0x10072bd8a;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v22,v9);
      return;
    }
    v8 = NULL;
    v70 = (unsigned long *)0x8;
    v71 = NULL;
    if (a1[3]) { // branch-flip
      v26 = a1[2];
      v32 = v26 + a1[3] * 0x78;
      do {
        if (*(long *)(v26 + 0x60) != -1) { // branch-flip
          v52 = *(unsigned long *)(v26 + 0x68);
          v51 = *(unsigned long *)(v26 + 0x70);
          v33 = *(long *)(v26 + 0x40);
          if (!v33) goto label_100019558;
label_10001952c:
          v43 = *(long *)(v26 + 0x38);
          v33 = v43 + v33 * 0x50;
label_10001963c:
          do {
            v42 = *(unsigned long *)(*(unsigned char *)(v43 + 0x48) * 8UL + 0x10067e6b0);
            v50 = *(unsigned long *)(*(unsigned char *)(v43 + 0x48) * 8UL + 0x10075d848);
            v22 = *(unsigned long *)(v26 + 8);
            v1 = *(unsigned long *)(v26 + 0x10);
            v10 = *(long **)(v43 + 8);
            v53 = *(long *)(v43 + 0x10);
            *(unsigned __int128 *)v12 = ZEXT816(1) << 0x40;
            *(unsigned long *)&v4[8] = 0;
            *(unsigned long *)v4 = *(unsigned long *)&v63[8];
            *(unsigned __int128 *)v63 = *(unsigned __int128 *)v4 << 0x40;
            *(unsigned long *)v89 = 0x60000020;
            *(char **)v9 = (char *)v12;
            v75 = (void *)0x10075d458;
            if (__RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v10,v9)) {
              v26 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed((char *)0x10067d19b,0x37,v16,0x10075d590,0x10075d5f0);
              goto label_100019d8c;
            }
            v20 = v71;
            v11 = (long *)*(unsigned long *)v12;
            v59 = (void *)*(unsigned long *)&v12[8];
            v60 = (long *)*(unsigned long *)v63;
            if (*(long *)(v43 + 0x30) != -1) { // branch-flip
              v47 = *(unsigned long *)(v43 + 0x38);
              v48 = *(unsigned long *)(v43 + 0x40);
            }
            else {
              v47 = 0;
            }
            memcpy(&v9,&v12,0x10);
            *(unsigned long *)v89 = *(unsigned long *)v63;
            if (v71 == v8)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTReNtNtB7_6string6StringBN_BN_INtNtCs8Mbv00yxnRz_4core6option6OptionBN_EEE8grow_oneCs40CL2fjZNU_5delta(&v8);
            v43 += 0x50;
            v34 = (char (*)[16])&v70[(long)v20 * 0xb];
            *v34 = *(unsigned __int128 *)v9;
            *(unsigned long *)v34[1] = *(unsigned long *)v89;
            ((unsigned long *)v34[1])[1] = v22;
            *(unsigned long *)v34[2] = v1;
            ((unsigned long *)v34[2])[1] = v50;
            *(unsigned long *)v34[3] = v42;
            ((unsigned long *)v34[3])[1] = v52;
            *(unsigned long *)v34[4] = v51;
            ((unsigned long *)v34[4])[1] = v47;
            *(unsigned long *)v34[5] = v48;
            v71 = (long *)((long)v20 + 1);
          } while (v43 != v33);
        }
        else {
          v51 = 3;
          v52 = 0x10067b896;
          v33 = *(long *)(v26 + 0x40);
          if (v33) goto label_10001952c;
label_100019558:
          v22 = *(unsigned long *)(v26 + 8);
          v1 = *(unsigned long *)(v26 + 0x10);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v27 = (struct_6 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1);
          if (!v27) goto label_10001a400;
          v29 = v71;
          v27->field_0x2 = 0x94;
          v27->field_0x0 = 0x80e2;
          if (v71 == v8)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTReNtNtB7_6string6StringBN_BN_INtNtCs8Mbv00yxnRz_4core6option6OptionBN_EEE8grow_oneCs40CL2fjZNU_5delta(&v8);
          v21 = &v70[(long)v29 * 0xb];
          *v21 = 3;
          v21[1] = (unsigned long)v27;
          v21[2] = 3;
          v21[3] = v22;
          v21[4] = v1;
          v21[5] = 0x10067b899;
          v21[6] = 9;
          v21[7] = v52;
          v21[8] = v51;
          v21[9] = 0;
          v71 = (long *)((long)v29 + 1);
          if (*(long *)(v26 + 0x40)) {
            v43 = *(long *)(v26 + 0x38);
            v33 = v43 + *(long *)(v26 + 0x40) * 0x50;
            goto label_10001963c;
          }
        }
        v21 = v70;
        v26 += 0x78;
      } while (v26 != v32);
      if (!v71) goto label_100019a7c;
      a1 = &v70[(long)v71 * 0xb];
      if (0x20 <= (unsigned long)v70[4]) // branch-flip
        v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v70[3]);
      else {
        v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v70[3],v70[4]);
      }
      v28 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterTReNtNtCshxvaOLs88l5_5alloc6string6StringB1o_B1o_INtNtBc_6option6OptionB1o_EEENCNvCs40CL2fjZNU_5delta22render_worktree_result0ENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB3q_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB2H_(&v21[0xb],a1,v22);
      v21 = v70;
      v31 = v28;
      if (v28 <= 10)
        v31 = 10;
      v45 = (unsigned short)v31;
      v20 = (long *)(v28 >> 0x10);
      if (v71) { // branch-flip
        v44 = &v70[(long)v71 * 0xb];
        if (0x20 <= (unsigned long)v70[2]) // branch-flip
          v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v70[1]);
        else {
          v22 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v70[1],v70[2]);
        }
        v29 = (long *)__RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterTReNtNtCshxvaOLs88l5_5alloc6string6StringB1o_B1o_INtNtBc_6option6OptionB1o_EEENCNvCs40CL2fjZNU_5delta22render_worktree_results_0ENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB3s_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB2H_(&v21[0xb],v44,v22);
        a1 = v29;
        if (v29 <= (long *)0x9)
          a1 = (long *)0x9;
        if (v71) { // branch-flip
          v31 = v70[6];
          if (v71 != (long *)0x1) {
            v37 = (long)v71 * 0x58 - 0x58;
            v28 = v37 / 0x58;
            if (0x160 <= v37) { // branch-flip
              v38 = v28 & 0x3fffffffffffffc;
              v35 = &v70[0x1c];
              v41 = v28 & 0x3fffffffffffffc;
              v39 = v31;
              v40 = v31;
              v37 = v31;
              do {
                if (v31 <= v35[-0xb])
                  v31 = v35[-0xb];
                if (v37 <= *v35)
                  v37 = *v35;
                if (v40 <= v35[0xb])
                  v40 = v35[0xb];
                if (v39 <= v35[0x16])
                  v39 = v35[0x16];
                v35 = &v35[0x2c];
                v41 -= 4;
              } while (v41);
              if (v31 <= v37)
                v31 = v37;
              if (v31 <= v40)
                v31 = v40;
              if (v31 <= v39)
                v31 = v39;
              if (v28 == v38) goto label_10001a0a4;
            }
            else {
              v38 = 0;
            }
            v26 = v28 - v38;
            v35 = &v70[v38 * 0xb + 0x11];
            do {
              v36 = &v35[0xb];
              if (v31 <= *v35)
                v31 = *v35;
              v26 -= 1;
              v35 = v36;
            } while (v26);
          }
label_10001a0a4:
          if (v31 <= 5)
            v31 = 5;
        }
        else {
          v31 = 5;
        }
        if (((v20) || ((unsigned long)v29 >> 0x10)) || (v31 >> 0x10)) {
label_10001a350:
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10067b92d,0x41,0x10075d4b8);
          goto label_10001a368;
        }
      }
      else {
        if (v20) goto label_10001a350;
        a1 = (long *)0x9;
        v31 = 5;
      }
    }
    else {
label_100019a7c:
      a1 = (long *)0x9;
      v45 = 10;
      v31 = 5;
    }
    *(unsigned long *)v9 = 0x10075d488;
    v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    memcpy(&v6[2],&v76,6);
    *(unsigned short *)v6 = v45;
    *(unsigned long *)&v6[8] = 0;
    *(unsigned __int128 *)v89 = *(unsigned __int128 *)v6 << 0x40;
    v77 = (long **)0x10075d498;
    v78 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v79 = NULL;
    v82 = (unsigned long *)0x10075d4a8;
    v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v84 = 0;
    v80 = (short)a1;
    v85 = (short)v31;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10067b8d7,v9);
    v44 = v70;
    v20 = v8;
    v49 = &v70[(long)v71 * 0xb];
    *(unsigned long *)&v12[8] = (unsigned long)v70;
    *(unsigned long *)v12 = (unsigned long)v70;
    *(unsigned long *)&v63[8] = (unsigned long)v49;
    *(unsigned long *)v63 = (long)v8;
    v21 = v70;
    if (v71) {
      v2 = v70;
      do {
        v21 = &v2[0xb];
        if ((long *)*v2 == (long *)0xffffffffffffffff) goto label_10001a24c;
        v29 = (long *)v2[9];
        v22 = v2[10];
        v14 = (long *)v2[7];
        v74 = v2[8];
        v18 = v2[5];
        v73 = v2[6];
        v17 = (long *)v2[3];
        v72 = v2[4];
        v60 = SUB168(*(char (*)[16])&v2[1],8);
        v59 = SUB168(*(char (*)[16])&v2[1],0);
        *(long ***)v9 = (long **)&v17;
        v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        memcpy(&v5[2],&v76,6);
        *(unsigned short *)v5 = v45;
        *(unsigned long *)&v5[8] = 0;
        *(unsigned __int128 *)v89 = *(unsigned __int128 *)v5 << 0x40;
        v78 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v79 = NULL;
        v82 = &v18;
        v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v84 = 0;
        v86 = &v14;
        v87 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        v11 = (long *)*v2;
        v77 = &v11;
        v80 = (short)a1;
        v85 = (short)v31;
        v28 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v10,0x10075d458,0x10067b905,v9);
        if (v28 & 1) {
label_10001a2ec:
          *(unsigned long *)&v12[8] = (unsigned long)v21;
          v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
          *a0 = -1;
          a0[1] = v26;
          if (v11)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v11,1);
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTReNtNtB9_6string6StringBX_BX_INtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEENtNtNtB1v_3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v12);
          if (!v10)
            return;
          v26 = v53;
          v20 = v10;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v20,1); // return-dupe
          return;
        }
        if (v29) {
          *(long ***)v9 = (long **)&v15;
          v75 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          v15 = v29;
          v88 = v22;
          v28 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v10,0x10075d458,0x10072c242,v9);
          if (v28 & 1) goto label_10001a2ec;
        }
        if (v11)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v11,1);
        v2 = v21;
      } while (v21 != v49);
      v21 = v49;
label_10001a24c:
      *(unsigned long *)&v12[8] = (unsigned long)v21;
    }
    if ((long)v49 - (long)v21) {
      v31 = (unsigned long)((long)v49 - (long)v21) / 0x58;
      v21 = &v21[1];
      do {
        if (v21[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[-1],1);
        v21 = &v21[0xb];
        v31 -= 1;
      } while (v31);
    }
    if (v20)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,(long)v20 * 0x58,8);
    *a0 = (long)v10;
    a0[1] = v53;
    v69 = v54;
label_10001a2c8:
    a0[2] = v69;
    return;
  }
  if (v31 != 5) { // branch-flip
    if (v31 != 6) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
      if (v26) {
        *(unsigned long *)v9 = 0x80;
        v75 = (void *)v26;
        *(unsigned long *)v89 = 0;
        v11 = (long *)v9;
        v26 = __RINvXNvCslVgUnQAawMN_9delta_ipcsN_1__NtB5_14WorktreeResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs40CL2fjZNU_5delta(a1,&v11);
        if (v26) {
label_100019d8c:
          if (*(unsigned long *)v9)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,*(unsigned long *)v9,1);
label_100019dac:
          v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v26);
          *v20 = -1;
          v20[1] = v26;
          return;
        }
        v26 = v75;
        if (*(unsigned long *)v9 == 0xffffffffffffffff) goto label_100019dac;
        *(unsigned long *)v12 = *(unsigned long *)v9;
        *(unsigned long *)&v12[8] = (unsigned long)v75;
        *(unsigned long *)v63 = *(unsigned long *)v89;
        v75 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        *(unsigned long *)v9 = (char[8])v12;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10072bd8a,v9);
        if ((char *)*(unsigned long *)v12)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v12[8],*(unsigned long *)v12,1);
label_100019c3c:
        *a0 = v13;
        a0[1] = v68;
        goto label_10001a2c8;
      }
label_10001a40c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
      goto label_10001a418;
    }
    v20 = (long *)(*dat_1007dee38)();
    if (*(char *)&v20[2] != '\x01') { // branch-flip
label_10001a368:
      *(unsigned __int128 *)v3 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v58 = SUB168(*(unsigned __int128 *)v3,8);
      v7 = SUB168(*(unsigned __int128 *)v3,0);
      v20[1] = v58;
      *(char *)&v20[2] = 1;
    }
    else {
      v7 = *v20;
      v58 = v20[1];
    }
    *v20 = v7 + 1;
    v10 = NULL;
    v53 = 8;
    v54 = 0;
    v56 = SUB168(dat_10075d3d8,8);
    v55 = SUB168(dat_10075d3d8,0);
    memcpy(&v57,&dat_10075d3e8,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
    if (!v21) {
label_10001a3f4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
label_10001a400:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
      goto label_10001a40c;
    }
    *(char *)&v21[1] = 0x6e;
    *v21 = dat_10067b9f8;
    v8 = (long *)0x9;
    v70 = v21;
    v71 = (long *)0x9;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
    if (!v21) goto label_10001a3f4;
    *(char *)&v21[1] = 100;
    *v21 = dat_10067b899;
    memcpy(&v12,&dat_10067e8a0,0x10);
    *(unsigned long *)&v63[8] = 9;
    *(unsigned long *)v63 = (long)v21;
    v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
    v59 = (void *)v70;
    v11 = v8;
    v60 = v71;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
    v11 = (long *)v75;
    v59 = (void *)*(unsigned long *)v89;
    v60 = (long *)*(unsigned long *)&v89[8];
    v61 = v77;
    v62 = v83;
    if (v75 != (void *)0xffffffffffffffff)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
    if (!v21) goto label_10001a3f4;
    *(char *)&v21[1] = 100;
    *v21 = dat_10067ba01;
    v8 = (long *)0x9;
    v70 = v21;
    v71 = (long *)0x9;
    v31 = a1[3];
    if ((long)v31 < 0) goto label_100019d24;
    if (v31) { // branch-flip
      v46 = (void *)a1[2];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v22 = 1;
      v23 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1);
      if (!v23) goto label_100019d28;
      memcpy(v23,v46,v31);
    }
    else {
      v23 = (void *)0x1;
    }
    *(unsigned long *)&v12[8] = v31;
    *(unsigned long *)v12 = 0x8000000000000003;
    *(unsigned long *)&v63[8] = v31;
    *(unsigned long *)v63 = (long)v23;
    v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
    v59 = (void *)v70;
    v11 = v8;
    v60 = v71;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
    v11 = (long *)v75;
    v59 = (void *)*(unsigned long *)v89;
    v60 = (long *)*(unsigned long *)&v89[8];
    v61 = v77;
    v62 = v83;
    if (v75 != (void *)0xffffffffffffffff)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
    if (v21) {
      ((char *)v21)[4] = 0x72;
      *(unsigned int *)v21 = 0x656e776f;
      v8 = (long *)0x5;
      v70 = v21;
      v71 = (long *)0x5;
      v31 = a1[6];
      if (0 <= (long)v31) goto label_100019930;
      v22 = 0;
      do {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v31);
label_100019930:
        if (!v31) {
          v23 = (void *)0x1;
          goto label_100019b70;
        }
        v46 = (void *)a1[5];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = 1;
        v23 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1);
      } while (!v23);
      memcpy(v23,v46,v31);
label_100019b70:
      *(unsigned long *)&v12[8] = v31;
      *(unsigned long *)v12 = 0x8000000000000003;
      *(unsigned long *)&v63[8] = v31;
      *(unsigned long *)v63 = (long)v23;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
      v59 = (void *)v70;
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
      v59 = (void *)*(unsigned long *)v89;
      v60 = (long *)*(unsigned long *)&v89[8];
      v11 = (long *)v75;
      goto label_100019f7c;
    }
  }
  else {
    v24 = (struct_5 *)(*dat_1007dee38)();
    if (v24->field_0x10 != '\x01') { // branch-flip
      *(unsigned __int128 *)v3 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v58 = SUB168(*(unsigned __int128 *)v3,8);
      v7 = SUB168(*(unsigned __int128 *)v3,0);
      v24->field_0x8 = v58;
      v24->field_0x10 = 1;
    }
    else {
      v7 = v24->field_0x0;
      v58 = v24->field_0x8;
    }
    v24->field_0x0 = v7 + 1;
    v10 = NULL;
    v53 = 8;
    v54 = 0;
    v56 = SUB168(dat_10075d3d8,8);
    v55 = SUB168(dat_10075d3d8,0);
    memcpy(&v57,&dat_10075d3e8,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
    if (!v21) goto label_10001a3f4;
    *(char *)&v21[1] = 0x6e;
    *v21 = dat_10067b9f8;
    v8 = (long *)0x9;
    v70 = v21;
    v71 = (long *)0x9;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1);
    if (v25) {
      *(unsigned int *)((long)v25 + 3) = 0x6465746e;
      *v25 = 0x6e756f6d;
      memcpy(&v12,&dat_10067e8b0,0x10);
      *(unsigned long *)&v63[8] = 7;
      *(unsigned long *)v63 = (long)v25;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
      v59 = (void *)v70;
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
      v11 = (long *)v75;
      v59 = (void *)*(unsigned long *)v89;
      v60 = (long *)*(unsigned long *)&v89[8];
      v61 = v77;
      v62 = v83;
      if (v75 != (void *)0xffffffffffffffff)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
      if (!v21) goto label_10001a3f4;
      *(char *)&v21[1] = 100;
      *v21 = dat_10067ba01;
      v8 = (long *)0x9;
      v70 = v21;
      v71 = (long *)0x9;
      v31 = a1[3];
      if (0 <= (long)v31) { // branch-flip
        if (!v31) {
          v23 = (void *)0x1;
label_100019968:
          *(unsigned long *)&v12[8] = v31;
          *(unsigned long *)v12 = 0x8000000000000003;
          *(unsigned long *)&v63[8] = v31;
          *(unsigned long *)v63 = (long)v23;
          v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
          v59 = (void *)v70;
          v11 = v8;
          v60 = v71;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
          v11 = (long *)v75;
          v59 = (void *)*(unsigned long *)v89;
          v60 = (long *)*(unsigned long *)&v89[8];
          v61 = v77;
          v62 = v83;
          if (v75 != (void *)0xffffffffffffffff)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
          if (!v21) goto label_10001a424;
          ((char *)v21)[4] = 0x72;
          *(unsigned int *)v21 = 0x656e776f;
          v8 = (long *)0x5;
          v70 = v21;
          v71 = (long *)0x5;
          v31 = a1[6];
          if (0 <= (long)v31) {
            if (v31) { // branch-flip
              v46 = (void *)a1[5];
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v22 = 1;
              v23 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1);
              if (!v23) goto label_100019d28;
              memcpy(v23,v46,v31);
            }
            else {
              v23 = (void *)0x1;
            }
            *(unsigned long *)&v12[8] = v31;
            *(unsigned long *)v12 = 0x8000000000000003;
            *(unsigned long *)&v63[8] = v31;
            *(unsigned long *)v63 = (long)v23;
            v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
            v59 = (void *)v70;
            v11 = v8;
            v60 = v71;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
            v11 = (long *)v75;
            v59 = (void *)*(unsigned long *)v89;
            v60 = (long *)*(unsigned long *)&v89[8];
            v61 = v77;
            v62 = v83;
            if (v75 != (void *)0xffffffffffffffff)
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
            if (!v21) goto label_10001a3f4;
            *(char *)&v21[1] = 0x79;
            *v21 = dat_10067ba0f;
            v8 = (long *)0x9;
            v70 = v21;
            v71 = (long *)0x9;
            __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v9,a1[8],a1[9]);
            if (*(unsigned int *)v9 & 1) {
              v22 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs40CL2fjZNU_5delta("path contains invalid UTF-8 characters}",0x26); // return-dupe
              *(unsigned long *)v9 = (char[8])v22;
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",0x2b,v9,0x10075d570,0x10075d4d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v31 = *(unsigned long *)v89;
            if (0 <= (long)*(unsigned long *)v89) goto label_100019d34;
          }
          goto label_100019d24;
        }
        v46 = (void *)a1[2];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = 1;
        v23 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1);
        if (v23) {
          memcpy(v23,v46,v31);
          goto label_100019968;
        }
      }
      else {
label_100019d24:
        v22 = 0;
      }
label_100019d28:
      do {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v31);
label_100019d34:
        if (!v31) {
          v23 = (void *)0x1;
          goto label_100019e30;
        }
        v26 = v75;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v22 = 1;
        v23 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,1);
      } while (!v23);
      memcpy(v23,(void *)v26,v31);
label_100019e30:
      *(unsigned long *)&v12[8] = v31;
      *(unsigned long *)v12 = 0x8000000000000003;
      *(unsigned long *)&v63[8] = v31;
      *(unsigned long *)v63 = (long)v23;
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
      v59 = (void *)v70;
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
      v11 = (long *)v75;
      v59 = (void *)*(unsigned long *)v89;
      v60 = (long *)*(unsigned long *)&v89[8];
      v61 = v77;
      v62 = v83;
      if (v75 != (void *)0xffffffffffffffff)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
      if (!v21) goto label_10001a3f4;
      *(char *)&v21[1] = 0x73;
      *v21 = dat_10067ba18;
      v8 = (long *)0x9;
      v70 = v21;
      v71 = (long *)0x9;
      __RINvYNtNtNtCsiplOEWqr4uH_10serde_json5value3ser10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtNtCshxvaOLs88l5_5alloc3vec3VecNtCslVgUnQAawMN_9delta_ipc21ThreadMountedWorktreeEECs40CL2fjZNU_5delta(v9,&a1[10]);
      if (*(unsigned long *)v9 == 0xffffffffffffffff) {
        *(unsigned long *)v12 = (unsigned long)v75;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",0x2b,v12,0x10075d570,0x10075d4d0);
        v26 = v30;
label_10001a3d8:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(v12,v26,0x51,1,1);
label_100019b20:
        v21 = (unsigned long *)(*(unsigned long *)&v12[8] + *(long *)v63);
        *(char *)&v21[10] = 10;
        v21[4] = dat_10067b9c7;
        v21[5] = dat_10067b9cf;
        v21[6] = dat_10067b9d7;
        v21[7] = dat_10067b9df;
        v21[8] = dat_10067b9e7;
        v21[9] = dat_10067b9ef;
        *v21 = dat_10067b9a7;
        v21[1] = dat_10067b9af;
        v21[2] = dat_10067b9b7;
        v21[3] = dat_10067b9bf;
        *(long *)v63 += 0x51;
        goto label_100019b58;
      }
      v64 = v77;
      v65 = v78;
      v66 = v79;
      v67 = v82;
      memcpy(&v12,&v9,0x10);
      memcpy(&v63,&v89,0x10);
      v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v7,&v8);
      v59 = (void *)v70;
      v11 = v8;
      v60 = v71;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v9,&v10,v22,&v11,v12);
      v59 = (void *)*(unsigned long *)v89;
      v60 = (long *)*(unsigned long *)&v89[8];
      v11 = (long *)v75;
label_100019f7c:
      if (v11 != (long *)0xffffffffffffffff)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v11);
      v77 = (long **)v56;
      v78 = (void *)*(unsigned long *)v57;
      v79 = (long **)*(unsigned long *)&v57[8];
      v81 = (undefined6)((unsigned long)v7 >> 0x10);
      v80 = (unsigned short)v7;
      v82 = (unsigned long *)v58;
      *(unsigned long *)&v89[8] = (void *)v55;
      *(unsigned long *)v89 = v54;
      v75 = (void *)v53;
      *(unsigned long *)v9 = (char[8])v10;
      *(unsigned long *)&v12[8] = (unsigned long)__RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      *(unsigned long *)v12 = (unsigned long)v9;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10072bd8a,v12);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(v9);
      goto label_100019c3c;
    }
label_10001a418:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
  }
label_10001a424:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
  v22 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs40CL2fjZNU_5delta("path contains invalid UTF-8 characters}",0x26);
  *(unsigned long *)v9 = (char[8])v22;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",0x2b,v9,0x10075d570,0x10075d4d0);
label_100019e08:
  v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
  *a0 = -1;
  a0[1] = v26;
label_100019e14:
  if (!(long *)*(unsigned long *)v12)
    return;
  v26 = *(unsigned long *)&v12[8];
  v20 = (long *)*(unsigned long *)v12;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v20,1);
  return;
}