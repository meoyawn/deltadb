// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::response::split_request_for_compaction
// Address: 0x103572c6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsdNV5Aq88hmr_5agent8response28split_request_for_compaction(unsigned long *a0,struct_147 *a1) // return-dupe
{
  bool v1; // tmp
  unsigned int v2; // stack - 0x2b0 | w22
  char v3; // w10 | w26
  char v4; // stack - 0x2a5 | w26
  char v5; // stack - 0x2a6 | stack - 0x3c4 | w14 | w8
  char v6; // stack - 0x2a8 | w23
  char v7 [16]; // q0 | stack - 0x297 | stack - 0x298
  char v8 [16]; // q0 | stack - 0x297 | stack - 0x298
  char v9 [16]; // d1 | q0 | q1 | stack - 0x297 | stack - 0x298 | stack - 0xf0
  char v10 [16]; // d0 | q0 | stack - 0x297 | stack - 0x298 | stack - 0xe0
  char v11 [16]; // d1 | q0 | q1 | stack - 0x297 | stack - 0x298 | stack - 0xd0
  char v12 [16]; // q0 | stack - 0x288 | stack - 0x297
  char v13 [16]; // q0 | stack - 0x288 | stack - 0x297
  char v14 [16]; // q0 | stack - 0x288 | stack - 0x297
  bool v15; // tmp
  unsigned long *v16; // stack - 0x3c0 | x8
  unsigned long *v17; // stack - 0x390 | x19 | x8
  unsigned long v18; // stack - 0x3a8 | x19 | x8
  unsigned long *v19; // d0 | stack - 0x2a0 | stack - 0x3c0 | x19 | x24 | x25 | x8
  long v20; // d0 | stack - 0x358 | stack - 0xc0 | x8
  unsigned long v21; // d0 | stack - 0xa8
  long v22; // d0 | d4 | stack - 0x358 | stack - 0xc0 | x8
  long *v23; // x0 | x13 | x21 | x8
  long *v24; // x13 | x8
  unsigned long *v25; // d1 | stack - 0x2a0 | stack - 0x390 | stack - 0x3d8 | x0 | x19 | x22 | x23 | x24 | x8 | x9
  long v26; // q1 | stack - 0x3d0 | x11 | x13 | x23 | x8 | x9
  char *v27; // x10 | x9
  void *v28; // q0 | stack - 0x3a0 | x10 | x21
  char *v29; // x10 | x9
  void *v30; // x12
  long v31; // q0 | q1 | tmp_ldxn | x13 | x14 | x22 | x23 | x28 | x8
  long v32; // x15 | x25
  unsigned long *v33; // stack - 0x2a0 | stack - 0x2e0 | stack - 0x3b0 | x19 | x26 | x8
  void *v34; // stack - 0x388 | x21
  unsigned long *v35; // stack - 0x380 | x0 | x22 | x24 | x9
  long v36; // d1 | stack - 0x320 | x0 | x21 | x23 | x8
  unsigned long v37; // x23
  unsigned long *v38; // stack - 0x2a0 | stack - 0x2f8 | stack - 0x380 | stack - 0x3d0 | x0 | x24 | x27 | x8
  unsigned long *v39; // stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  unsigned long v40; // stack - 0x318 | stack - 0x328 | stack - 0x398 | x22 | x25 | x28
  unsigned long v41; // stack - 0x318 | stack - 0x328 | stack - 0x398 | stack - 0x3a8 | x19 | x25 | x27 | x28 | x8
  unsigned int v42; // s8 | stack - 0x2ac
  unsigned long *v43; // stack - 0x3d8 | x19 | x8
  long v44; // stack - 0x3b8 | x8
  unsigned long *v45; // stack - 0x3b0 | x26 | x8
  void *v46; // stack - 0x3a0 | x21 | x8
  unsigned long v47; // stack - 0x398 | x22 | x27 | x8
  void *v48; // stack - 0x388 | x21 | x8
  unsigned long *v49; // stack - 0x380 | x22 | x27 | x8
  long v50; // d0 | stack - 0x378 | w9 | x10
  long v51; // q0 | stack - 0x370 | x11
  long v52; // d1 | stack - 0x368 | x12
  long v53; // q1 | stack - 0x360 | x13
  long v54; // q0 | q4 | stack - 0x350 | stack - 0xb8 | x8
  long v55; // d3 | stack - 0x348 | stack - 0xb0 | x14 | x23 | x8
  unsigned long v56; // d0 | q3 | stack - 0x340 | stack - 0xa8
  unsigned long v57; // d0 | q0 | stack - 0x338 | stack - 0xa0
  unsigned long v58; // q0 | stack - 0x330 | stack - 0x98 | x15
  unsigned long v59; // d2 | stack - 0x318 | stack - 0x328 | x25 | x28
  long v60; // q2 | stack - 0x320 | x0 | x21
  unsigned long v61; // d1 | stack - 0x318 | stack - 0x328 | x25 | x28
  unsigned long *v62; // q1 | stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  unsigned long v63; // d1 | d2 | stack - 0x308 | stack - 0xf0
  unsigned long v64; // q1 | q2 | stack - 0x300 | stack - 0xe8
  unsigned long *v65; // d3 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | x0 | x24
  unsigned long v66; // d0 | q3 | stack - 0x2f0 | stack - 0xe0
  unsigned long v67; // d4 | q0 | stack - 0x2e8 | stack - 0xd8
  unsigned long *v68; // q4 | stack - 0x2a0 | stack - 0x2e0 | x19
  unsigned long v69; // d0 | d1 | stack - 0x2d8 | stack - 0xd0
  unsigned long v70; // q0 | q1 | stack - 0x2d0 | stack - 0xc8
  unsigned long *v71; // d1 | stack - 0x2a0 | stack - 0x2c8 | x8
  char v72 [16]; // d0 | d2 | q0 | q1 | stack - 0x2c0 | stack - 0x90
  unsigned int v73; // stack - 0x2b0 | w22
  unsigned int v74; // s8 | stack - 0x2ac
  char v75; // stack - 0x2a8 | w23
  char v76; // stack - 0x2a7 | w9
  char v77; // stack - 0x2a6 | stack - 0x3c4 | w14 | w8
  char v78; // stack - 0x2a5 | w26
  unsigned int v79; // stack - 0x2a4
  char v80; // stack - 0x298
  undefined7 v81; // stack - 0x297
  unsigned long *v82; // d1 | q0 | stack - 0x290 | stack - 0x3b0 | x26 | x8
  char v83; // stack - 0x288
  undefined7 v84; // stack - 0x287
  unsigned long v85; // d0 | stack - 0x280
  void *v86; // q0 | stack - 0x278
  unsigned long *v87; // d1 | stack - 0x270
  long v88; // q1 | stack - 0x268
  long v89; // d0 | stack - 0x260
  long v90; // q0 | stack - 0x258
  long v91; // d1 | stack - 0x250
  long v92; // q1 | stack - 0x248
  unsigned long v93; // d0 | stack - 0x240
  long v94; // q0 | stack - 0x238
  long v95; // d1 | stack - 0x230
  long v96; // q1 | stack - 0x228
  long v97; // d0 | stack - 0x220
  long v98; // q0 | stack - 0x218
  long v99; // d1 | stack - 0x210
  long v100; // q1 | stack - 0x208
  long v101; // d0 | stack - 0x200
  long v102; // q0 | stack - 0x1f8
  long v103; // d1 | stack - 0x1f0
  long v104; // q1 | stack - 0x1e8
  long v105; // d0 | stack - 0x1e0
  long v106; // q0 | stack - 0x1d8
  long v107; // stack - 0x1d0 | x8
  long v108; // d0 | stack - 0x1c8 | stack - 0x378 | x10
  long v109; // q0 | stack - 0x1c0 | stack - 0x370 | x11
  long v110; // d1 | stack - 0x1b8 | stack - 0x368 | x12
  long v111; // q1 | stack - 0x1b0 | stack - 0x360 | x13
  long v112; // d0 | d4 | stack - 0x1a8 | stack - 0x358 | stack - 0xc0 | x8
  long v113; // q0 | q4 | stack - 0x1a0 | stack - 0x350 | stack - 0xb8
  long v114; // d3 | stack - 0x198 | stack - 0x348 | x8
  unsigned long v115; // d0 | q3 | stack - 0x190 | stack - 0x340 | stack - 0xa8
  unsigned long v116; // d0 | q0 | stack - 0x188 | stack - 0x338 | stack - 0xa0
  unsigned long v117; // q0 | stack - 0x180 | stack - 0x330 | stack - 0x98 | x15
  unsigned long v118; // d2 | stack - 0x178 | stack - 0x318 | stack - 0x328 | x25 | x28
  long v119; // q2 | stack - 0x170 | stack - 0x320 | x0 | x21
  unsigned long v120; // d1 | stack - 0x168 | stack - 0x318 | stack - 0x328 | x25 | x28
  unsigned long *v121; // q1 | stack - 0x160 | stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  unsigned long v122; // d1 | d2 | stack - 0x158 | stack - 0x308 | stack - 0xf0
  unsigned long v123; // q1 | q2 | stack - 0x150 | stack - 0x300 | stack - 0xe8
  unsigned long *v124; // d3 | stack - 0x148 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | x0 | x24
  unsigned long v125; // d0 | q3 | stack - 0x140 | stack - 0x2f0 | stack - 0xe0
  unsigned long v126; // d4 | q0 | stack - 0x138 | stack - 0x2e8 | stack - 0xd8
  unsigned long *v127; // q4 | stack - 0x130 | stack - 0x2a0 | stack - 0x2e0 | x19
  unsigned long v128; // d0 | d1 | stack - 0x128 | stack - 0x2d8 | stack - 0xd0
  unsigned long v129; // q0 | q1 | stack - 0x120 | stack - 0x2d0 | stack - 0xc8
  unsigned long *v130; // d1 | stack - 0x118 | stack - 0x2a0 | stack - 0x2c8 | x8
  unsigned long v131; // q1 | stack - 0x110 | stack - 0x2c0
  unsigned long v132; // d2 | stack - 0x108 | stack - 0x2b8
  unsigned long v133; // q2 | stack - 0x100
  unsigned long v134; // stack - 0xf8 | x9
  long v135; // q0 | stack - 0xb8
  long v136; // stack - 0x348 | stack - 0xb0 | x14 | x23 | x8
  unsigned long v137; // q0 | stack - 0xa0
  unsigned long v138; // stack - 0x98 | x15
  unsigned long v139; // d0 | stack - 0x90
  unsigned long *v140; // q0 | stack - 0x290 | stack - 0x88
  
  v34 = a1->field_0x28;
  v25 = a1->field_0x30;
  v36 = (long)v25 * 0x28;
  v28 = &((char *)v34)[v36];
  v30 = &((char *)v34)[v36];
  v31 = (long)v25 * -0x28;
  v35 = v25;
  do {
    v26 = v31;
    if (!v26) {
      if (!v25) goto label_103572d5c;
      break;
    }
    v27 = &((char *)v30)[-7];
    v30 = &((char *)v30)[-0x28];
    v35 = (unsigned long *)((long)v35 + -1);
    v31 = v26 + 0x28;
  } while (*v27);
  do {
    v25 = (unsigned long *)((long)v25 + -1);
    if ((!((char *)v28)[-7]) && (((long *)v28)[-3])) {
      v31 = ((long *)v28)[-3] * 0xa0;
      v23 = ((long **)v28)[-4];
      while (v31) {
        v24 = &v23[0x14];
        v32 = *v23;
        v31 -= 0xa0;
        v23 = v24;
        if (v32 != -0x7ffffffffffffffb) {
          v35 = v25;
          goto label_103572d38;
        }
      }
    }
    v28 = &((char *)v28)[-0x28];
  } while (v34 != v28);
  if (v26) { // branch-flip
label_103572d38:
    v25 = NULL;
    v31 = v36;
    v27 = &((char *)v34)[0x21];
    do {
      v29 = &v27[0x28];
      if (*v27 != '\x02' && v25 < v35) {
        v15 = 1;
        goto label_103572dc8;
      }
      v25 = (unsigned long *)((long)v25 + 1);
      v31 -= 0x28;
      v27 = v29;
    } while (v31);
label_103572d5c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v23 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd8,8);
    if (v23) {
      v31 = a1->field_0xa8;
      v36 = a1->field_0xb0;
      v26 = a1->field_0xb8;
      v23[0x14] = a1->field_0xa0;
      v23[0x15] = v31;
      v23[0x16] = v36;
      v23[0x17] = v26;
      v31 = a1->field_0xc8;
      v23[0x18] = a1->field_0xc0;
      v23[0x19] = v31;
      v23[0x1a] = a1->field_0xd0;
      v31 = a1->field_0x68;
      v36 = a1->field_0x70;
      v26 = a1->field_0x78;
      v23[0xc] = a1->field_0x60;
      v23[0xd] = v31;
      v23[0xe] = v36;
      v23[0xf] = v26;
      v31 = a1->field_0x88;
      v36 = a1->field_0x90;
      v26 = a1->field_0x98;
      v23[0x10] = a1->field_0x80;
      v23[0x11] = v31;
      v23[0x12] = v36;
      v23[0x13] = v26;
      v28 = a1->field_0x28;
      v25 = a1->field_0x30;
      v31 = a1->field_0x38;
      v23[4] = *(long *)a1->field_0x20;
      v23[5] = (long)v28;
      v23[6] = (long)v25;
      v23[7] = v31;
      v31 = a1->field_0x48;
      v36 = a1->field_0x50;
      v26 = a1->field_0x58;
      v23[8] = a1->field_0x40;
      v23[9] = v31;
      v23[10] = v36;
      v23[0xb] = v26;
      v31 = a1->field_0x8;
      v36 = a1->field_0x10;
      v26 = a1->field_0x18;
      *v23 = a1->field_0x0;
      v23[1] = v31;
      v23[2] = v36;
      v23[3] = v26;
      *a0 = 2;
      a0[1] = (unsigned long)v23;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd8);
    v25 = a0;
    v136 = v36;
    v38 = v65;
    v33 = v68;
    v2 = v73;
    v42 = v74;
    v6 = v75;
    v5 = v77;
    v4 = v78;
label_1035734c0:
    v78 = v4;
    v77 = v5;
    v75 = v6;
    v74 = v42;
    v73 = v2;
    v68 = v33;
    v65 = v38;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent(&v22,v136,v35,8,0x28);
    v136 = v55;
label_103573350:
    memcpy((void *)(v54 + v136 * 0x28),v34,(long)v35 * 0x28);
    v2 = v73;
    v42 = v74;
    v6 = v75;
    v5 = v77;
    v4 = v78;
  }
  else {
    if (((char *)v34)[0x21] == '\x02') {
      v27 = &((char *)v34)[0x49];
      v31 = v36;
      do {
        v31 -= 0x28;
        if (!v31) goto label_103572d5c;
        v29 = &v27[0x28];
        v3 = *v27;
        v27 = v29;
      } while (v3 == '\x02');
    }
    v15 = 0;
label_103572dc8:
    v31 = 0;
    v25 = NULL;
    v16 = NULL;
    v44 = 8;
    v45 = NULL;
    v18 = 0;
    v46 = (void *)0x8;
    v47 = 0;
    v17 = NULL;
    v48 = (void *)0x8;
    v49 = NULL;
    v26 = *(long *)a1->field_0x20;
    *(unsigned long *)a1->field_0x20 = 0;
    a1->field_0x28 = (void *)0x8;
    a1->field_0x30 = NULL;
    do {
      while( true ) {
        v38 = v49;
        v41 = v47;
        v33 = v45;
        v32 = *(long *)((long)v34 + v31);
        if (v32 == -1) {
          if (v36 + -0x28 != v31) {
            v25 = (unsigned long *)((long)v34 + v31 + 0x40);
            v41 = (unsigned long)((v36 - v31) - 0x28U) / 0x28;
            do {
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&v25[-3]);
              if (v25[-3])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25[-2],v25[-3] * 0xa0,8);
              v23 = (long *)*v25;
              if (v23) {
                v31 = *v23;
                *v23 = v31 + -1;
                LORelease();
                if (v31 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(v25);
                }
              }
              v25 = &v25[5];
              v41 -= 1;
            } while (v41);
          }
          goto label_103573018;
        }
        v19 = *(unsigned long **)((long)v34 + v31 + 8);
        v80 = (char)*(unsigned long *)((long)v34 + v31 + 0x10);
        *(unsigned __int128 *)v14 = *(char (*)[16])((long)v34 + v31 + 0x11);
        v83 = SUB161(*(unsigned __int128 *)v14,0xf);
        v82 = SUB168(*(unsigned __int128 *)v14,7);
        v81 = SUB167(*(unsigned __int128 *)v14,0);
        v3 = ((char *)v34)[v31 + 0x21];
        v50 = CONCAT26(((unsigned short *)&v50)[3],*(void *)((long)v34 + v31 + 0x22));
        if (v3 != '\x02') break;
        if (v45 == v16)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&v16);
        v23 = (long *)(v44 + (long)v33 * 0x28);
        *v23 = v32;
        v23[1] = (long)v19;
        v23[2] = CONCAT71(v81,v80);
        *(unsigned long *)&v12[7] = (unsigned long)v82;
        memcpy(&v12,&v81,7);
        v12[0xf] = v83;
        *(char (*)[16])((long)v23 + 0x11) = *(unsigned __int128 *)v12;
        ((char *)v23)[0x21] = 2;
        *(unsigned int *)((long)v23 + 0x22) = (unsigned int)v50;
        ((unsigned short *)v23)[0x13] = ((unsigned short *)&v50)[2];
        v45 = (unsigned long *)((long)v33 + 1);
label_103572f1c:
        v32 = v31 + 0x28;
        v25 = (unsigned long *)((long)v25 + 1);
        v31 += 0x28;
        if (!(v36 - v32)) goto label_103573018;
      }
      v1 = 0;
      if (v35 <= v25)
        v1 = v15;
      if (v1) {
        if (v49 == v17)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&v17);
        v23 = (long *)((long)v48 + (long)v38 * 0x28);
        *v23 = v32;
        v23[1] = (long)v19;
        v23[2] = CONCAT71(v81,v80);
        *(unsigned long *)&v13[7] = (unsigned long)v82;
        memcpy(&v13,&v81,7);
        v13[0xf] = v83;
        *(char (*)[16])((long)v23 + 0x11) = *(unsigned __int128 *)v13;
        ((char *)v23)[0x21] = v3;
        *(unsigned int *)((long)v23 + 0x22) = (unsigned int)v50;
        ((unsigned short *)v23)[0x13] = ((unsigned short *)&v50)[2];
        v49 = (unsigned long *)((long)v38 + 1);
        goto label_103572f1c;
      }
      if (v47 == v18)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&v18);
      v23 = (long *)((long)v46 + v41 * 0x28);
      *v23 = v32;
      v23[1] = (long)v19;
      v23[2] = CONCAT71(v81,v80);
      *(unsigned long *)&v14[7] = (unsigned long)v82;
      memcpy(&v14,&v81,7);
      v14[0xf] = v83;
      *(char (*)[16])((long)v23 + 0x11) = *(unsigned __int128 *)v14;
      ((char *)v23)[0x21] = v3;
      *(unsigned int *)((long)v23 + 0x22) = (unsigned int)v50;
      ((unsigned short *)v23)[0x13] = ((unsigned short *)&v50)[2];
      v47 = v41 + 1;
      v31 += 0x28;
      v25 = (unsigned long *)((long)v25 + 1);
    } while (v36 - v31);
label_103573018:
    if (v26)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v26 * 0x28,8);
    v81 = (undefined7)((unsigned long)v44 >> 8);
    v80 = (char)v44;
    v19 = v16;
    v82 = v45;
    v25 = a1->field_0x30;
    if (v25) {
      v23 = a1->field_0x28;
      do {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(v23);
        if (*v23)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[1],*v23 * 0xa0,8);
        v24 = (long *)v23[3];
        if (v24) {
          v31 = *v24;
          *v24 = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(&v23[3]);
          }
        }
        v23 = &v23[5];
        v25 = (unsigned long *)((long)v25 + -1);
      } while (v25);
    }
    if (*(long *)a1->field_0x20)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x28,*(long *)a1->field_0x20 * 0x28,8);
    v7[8] = v80;
    *(unsigned long *)v7 = (unsigned long)v19;
    memcpy(&v7[9],&v81,7);
    a1->field_0x20[0] = (char)v19;
    a1->field_0x20[1] = (char)((unsigned long)v19 >> 8);
    a1->field_0x20[2] = (char)((unsigned long)v19 >> 0x10);
    a1->field_0x20[3] = (char)((unsigned long)v19 >> 0x18);
    a1->field_0x20[4] = (char)((unsigned long)v19 >> 0x20);
    a1->field_0x20[5] = (char)((unsigned long)v19 >> 0x28);
    a1->field_0x20[6] = (char)((unsigned long)v19 >> 0x30);
    a1->field_0x20[7] = (char)((unsigned long)v19 >> 0x38);
    a1->field_0x28 = (void *)SUB168(*(unsigned __int128 *)v7,8);
    a1->field_0x30 = v82;
    if (a1->field_0x68 != -1) { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,&a1->field_0x68);
      memcpy(&v9[1],&v81,7);
      v9[0] = v80;
      *(unsigned long *)&v9[8] = (unsigned long)v82;
      v39 = v19;
      if (a1->field_0x80 != -1) goto label_10357310c;
label_10357315c:
      v25 = (unsigned long *)0xffffffffffffffff;
      if (a1->field_0x98 == -1) goto label_103573170;
label_103573130:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,&a1->field_0x98);
      memcpy(&v11[1],&v81,7);
      v11[0] = v80;
      *(unsigned long *)&v11[8] = (unsigned long)v82;
      v33 = v19;
    }
    else {
      v39 = (unsigned long *)0xffffffffffffffff;
      if (a1->field_0x80 == -1) goto label_10357315c;
label_10357310c:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,&a1->field_0x80);
      memcpy(&v10[1],&v81,7);
      v10[0] = v80;
      *(unsigned long *)&v10[8] = (unsigned long)v82;
      v25 = v19;
      if (a1->field_0x98 != -1) goto label_103573130;
label_103573170:
      v33 = (unsigned long *)0xffffffffffffffff;
    }
    v4 = ((char *)&a1->field_0xd0)[3];
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsdNV5Aq88hmr_5agent(&v20,a1->field_0x20);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsdNV5Aq88hmr_5agent(&v21,&a1->field_0x38);
    v41 = a1->field_0x60;
    v31 = v41 * 0x18;
    v38 = v25;
    if (v41 <= 0x555555555555555) goto label_1035731bc;
    v37 = 0;
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v37,v31);
      v38 = v25;
label_1035731bc:
      v5 = ((char *)&a1->field_0xd0)[2];
      if (!v31) {
        v36 = 8;
        goto label_103573284;
      }
      v25 = (unsigned long *)a1->field_0x58;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v37 = 8;
      v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,8);
    } while (!v36);
    if (v41) {
      v26 = 0;
      v40 = v41;
      do {
        if (!(v31 - v26)) break;
        v40 -= 1;
        v35 = &v25[3];
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,v25);
        v8[8] = v80;
        *(unsigned long *)v8 = (unsigned long)v19;
        memcpy(&v8[9],&v81,7);
        *(char (*)[16])(v36 + v26) = *(unsigned __int128 *)v8;
        *(unsigned long **)((char (*)[16])(v36 + v26))[1] = v82;
        v26 += 0x18;
        v25 = v35;
      } while (v40);
    }
label_103573284:
    v2 = *(unsigned int *)&a1->field_0xc8;
    v42 = ((unsigned int *)&a1->field_0xc8)[1];
    v6 = *(char *)&a1->field_0xd0;
    v71 = (unsigned long *)a1->field_0xb0;
    if (v71 != (unsigned long *)0xffffffffffffffff) {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,&a1->field_0xb0);
      v139 = CONCAT71(v81,v80);
      v140 = v82;
      v71 = v19;
    }
    v76 = ((char *)&a1->field_0xd0)[1];
    v50 = a1->field_0x0;
    v51 = a1->field_0x8;
    v52 = a1->field_0x10;
    v53 = a1->field_0x18;
    v63 = *(unsigned long *)v9;
    v64 = *(unsigned long *)&v9[8];
    v66 = *(unsigned long *)v10;
    v67 = *(unsigned long *)&v10[8];
    v69 = *(unsigned long *)v11;
    v70 = *(unsigned long *)&v11[8];
    v22 = v20;
    v54 = v135;
    v56 = v21;
    v57 = v137;
    v55 = v136;
    v58 = v138;
    *(unsigned long *)&v72[8] = (unsigned long)v140;
    *(unsigned long *)v72 = v139;
    v25 = v17;
    v34 = v48;
    v35 = v49;
    v43 = a0;
    v59 = v41;
    v60 = v36;
    v61 = v41;
    v62 = v39;
    if ((unsigned long *)(v20 - v136) < v49) goto label_1035734c0;
    v65 = v38;
    v68 = v33;
    v73 = v2;
    v74 = v42;
    v75 = v6;
    v77 = v5;
    v78 = v4;
    if (v49) goto label_103573350;
  }
  v78 = v4;
  v77 = v5;
  v75 = v6;
  v74 = v42;
  v73 = v2;
  v55 = v136 + (long)v35;
  if (v25)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,(long)v25 * 0x28,8);
  v40 = v47;
  v28 = v46;
  v41 = v18;
  v25 = a1->field_0x30;
  if (v47 <= (unsigned long)(*(long *)a1->field_0x20 - (long)v25)) { // branch-flip
    if (!v47) goto label_1035733c8;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent(a1->field_0x20,v25,v47,8,0x28);
    v25 = a1->field_0x30;
  }
  memcpy((void *)((long)a1->field_0x28 + (long)v25 * 0x28),v28,v40 * 0x28);
label_1035733c8:
  a1->field_0x30 = (unsigned long *)((long)v25 + v40);
  if (v41)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v41 * 0x28,8);
  v101 = a1->field_0xa0;
  v102 = a1->field_0xa8;
  v103 = a1->field_0xb0;
  v104 = a1->field_0xb8;
  v105 = a1->field_0xc0;
  v106 = a1->field_0xc8;
  v93 = a1->field_0x60;
  v94 = a1->field_0x68;
  v95 = a1->field_0x70;
  v96 = a1->field_0x78;
  v97 = a1->field_0x80;
  v98 = a1->field_0x88;
  v99 = a1->field_0x90;
  v100 = a1->field_0x98;
  v85 = *(unsigned long *)a1->field_0x20;
  v86 = a1->field_0x28;
  v87 = a1->field_0x30;
  v88 = a1->field_0x38;
  v89 = a1->field_0x40;
  v90 = a1->field_0x48;
  v91 = a1->field_0x50;
  v92 = a1->field_0x58;
  v19 = (unsigned long *)a1->field_0x0;
  v82 = (long)a1->field_0x10;
  v81 = (undefined7)((unsigned long)a1->field_0x8 >> 8);
  v80 = (char)a1->field_0x8;
  v84 = (undefined7)((unsigned long)a1->field_0x18 >> 8);
  v83 = (char)a1->field_0x18;
  v133 = CONCAT44(v74,v73);
  v130 = v71;
  v131 = *(unsigned long *)v72;
  v132 = *(unsigned long *)&v72[8];
  v122 = v63;
  v123 = v64;
  v124 = v65;
  v125 = v66;
  v126 = v67;
  v127 = v68;
  v128 = v69;
  v129 = v70;
  v114 = v55;
  v115 = v56;
  v116 = v57;
  v117 = v58;
  v118 = v59;
  v119 = v60;
  v120 = v61;
  v121 = v62;
  v112 = v22;
  v113 = v54;
  v108 = v50;
  v109 = v51;
  v107 = a1->field_0xd0;
  v134 = CONCAT44(v79,CONCAT13(v78,CONCAT12(v77,CONCAT11(v76,v75))));
  v110 = v52;
  v111 = v53;
  memcpy(v43,&v19,0x1b0);
  return;
}
