// Generated c pseudocode; not original source.
// Address: 0x105e8e308; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend29insert_checkpoint_publicationB9_(int *a0,char *a1,unsigned long *a2) // return-dupe
{
  unsigned long v1; // tmp
  unsigned char *v2; // tmp
  unsigned char v3; // tmp
  char v4 [16]; // d0 | q0 | q2 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x368 | stack - 0x370
  char v5 [16]; // q0 | q1 | stack - 0x138 | stack - 0x2f8 | x23
  char v6 [16]; // q0 | q1 | stack - 0x2f8 | stack - 0xd8 | stack - 0xf8 | x25 | x26
  char v7 [16]; // q0 | q3 | ram 0x106fe7200 | stack - 0x1a0 | stack - 0x2c8 | x1:x0
  undefined8 v8; // q1 | stack - 0x2f8 | stack - 0x388 | stack - 0xf8 | x22 | x25
  unsigned long v9; // q1 | stack - 0x2f8 | stack - 0xd8 | x26
  char v10 [16]; // q0 | stack - 0x390 | x22 | x24
  long v11; // d0 | stack - 0x1a0 | stack - 0x300 | w8 | w9 | x26
  unsigned long v12; // stack - 0xa0
  char v13 [16]; // d0 | q0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x328 | stack - 0x330 | x8
  unsigned long v14; // stack - 0x80
  unsigned long *v15; // stack - 0x70 | x8
  unsigned long v16; // stack - 0xc0
  unsigned long v17; // stack - 0xe0
  unsigned long v18; // stack - 0x100
  unsigned long v19; // stack - 0x120
  unsigned long v20; // stack - 0x140
  unsigned long v21; // stack - 0x160
  unsigned long v22; // stack - 0x180 | x8
  char v23 [16]; // d0 | q0 | ram 0x106fe7200 | stack - 0x198 | stack - 0x1a0 | x1 | x8
  long *v24; // d1 | stack - 0x170 | x8
  long *v25; // d1 | stack - 0x190 | x0 | x8
  unsigned long v26; // x0 | x10 | x23
  unsigned long *v27; // x0
  long *v28; // x0 | x22 | x24 | x26
  long *v29; // x0 | x22 | x26
  undefined8 v30; // q1 | stack - 0x138 | stack - 0x2f8 | stack - 0x390 | x0 | x23 | x24
  long v31; // d0 | q0 | stack - 0x158 | stack - 0x2b8 | stack - 0x300 | tmp_ldxn | x1 | x11 | x25 | x26 | x8 | x9
  long v32; // d0 | q0 | q1 | stack - 0x218 | stack - 0xb8 | x10 | x8
  long *v33; // x8
  long *v34; // x23 | x8
  unsigned long v35; // x9
  unsigned long v36; // x13 | x9
  unsigned long v37; // d0 | x10 | x12 | x9
  unsigned long v38; // x11 | x12
  long *v39; // x22 | x24
  unsigned long v40; // q0 | stack - 0x118 | stack - 0x278 | x24
  unsigned char v41; // b0 | d0 | h0 | s0 | w25
  char v42; // wzr
  undefined7 v43; // xzr
  char v44 [16]; // d0 | q0 | q1
  long v45; // d1
  long v46; // q1
  unsigned char v47; // b2
  unsigned char v48; // h2
  unsigned char v49; // s2
  unsigned char v50; // s2
  unsigned char v51; // d2
  unsigned char v52; // d2
  unsigned char v53; // d2
  unsigned char v54; // d2
  long v55; // q2
  unsigned long v56; // d1 | stack - 0x2f8 | stack - 0x380
  long *v57; // q1 | stack - 0x2f0 | stack - 0x378
  unsigned long v58; // d0 | stack - 0x2e8 | stack - 0x370
  unsigned long v59; // q0 | stack - 0x2e0 | stack - 0x368
  long v60; // d0 | d1 | stack - 0x2d8 | stack - 0x360
  long *v61; // q0 | q1 | stack - 0x2d0 | stack - 0x358
  char v62 [16]; // d1 | d2 | q1 | q2 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x350
  long v63; // stack - 0x2b8 | stack - 0x340 | x8
  char v64 [16]; // d1 | q1 | stack - 0x298 | stack - 0x2a0 | stack - 0x320
  unsigned long v65; // stack - 0x290 | stack - 0x310 | x8
  unsigned long v66; // d1 | q0 | q1 | stack - 0x138 | stack - 0x198 | stack - 0x2f8 | stack - 0xd8 | stack - 0xf8 | x10 | x23 | x25 | x26
  long *v67; // d0 | d1 | q1 | stack - 0x190 | stack - 0x2f0 | x0 | x1
  unsigned long v68; // d0 | q0 | stack - 0x2e8 | x10
  unsigned long v69; // d1 | q0 | stack - 0x2e0 | x11
  long v70; // d0 | d1 | q0 | q1 | stack - 0x178 | stack - 0x2d8 | x8
  long *v71; // d1 | q0 | q1 | stack - 0x170 | stack - 0x2d0
  unsigned long v72; // d0 | q1 | stack - 0x168 | stack - 0x2c8
  unsigned long v73; // q0 | stack - 0x2c0 | x11
  long v74; // q0 | stack - 0x158 | stack - 0x2b8 | x8
  unsigned long v75; // d1 | stack - 0x150 | stack - 0x2b0
  unsigned long v76; // q1 | stack - 0x148 | stack - 0x2a8
  unsigned long v77; // stack - 0x2a0
  unsigned long v78; // q1 | stack - 0x138 | stack - 0x298 | stack - 0x2f8 | x23
  unsigned long v79; // d0 | stack - 0x130 | stack - 0x290 | x8
  unsigned long v80; // q0 | stack - 0x128 | stack - 0x288
  unsigned long v81; // stack - 0x280
  unsigned long v82; // q0 | stack - 0x118 | stack - 0x278 | x24
  unsigned long v83; // d1 | stack - 0x110 | stack - 0x270
  unsigned long v84; // q1 | stack - 0x108 | stack - 0x268
  unsigned long v85; // stack - 0x260
  unsigned long v86; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0xf8 | x25
  unsigned long v87; // d0 | stack - 0x250 | stack - 0xf0
  unsigned long v88; // q0 | stack - 0x248 | stack - 0xe8
  unsigned long v89; // stack - 0x240
  unsigned long v90; // q1 | stack - 0x238 | stack - 0x2f8 | stack - 0xd8 | x26
  unsigned long v91; // d0 | stack - 0x230 | stack - 0xd0
  unsigned long v92; // q0 | stack - 0x228 | stack - 0xc8
  unsigned long v93; // stack - 0x220
  long v94; // q1 | stack - 0x218 | stack - 0xb8 | x8
  unsigned long v95; // d0 | stack - 0x210 | stack - 0xb0
  unsigned long v96; // q0 | stack - 0x208 | stack - 0xa8
  unsigned long v97; // stack - 0x200
  unsigned long v98; // q1 | stack - 0x1f8 | stack - 0x98 | x8
  unsigned long v99; // d0 | stack - 0x1f0 | stack - 0x90
  unsigned long v100; // q0 | stack - 0x1e8 | stack - 0x88
  char v101 [16]; // q0 | stack - 0x1e0 | stack - 0x330
  char v102 [16]; // q1 | stack - 0x1d0 | stack - 0x320
  unsigned long v103; // stack - 0x1c0
  long v104; // stack - 0x1b8 | x8
  unsigned long v105; // stack - 0x188
  long v106; // q0 | stack - 0x178 | stack - 0x2d8 | x1 | x8
  unsigned long v107; // q1 | stack - 0x168
  long v108; // q0 | stack - 0x158 | stack - 0x2b8 | x8
  unsigned long v109; // d1 | stack - 0x150
  unsigned long v110; // q1 | stack - 0x148
  unsigned long v111; // q1 | stack - 0x138 | stack - 0x2f8 | x23
  unsigned long v112; // d0 | stack - 0x130
  unsigned long v113; // q0 | stack - 0x128
  unsigned long v114; // q0 | stack - 0x118 | stack - 0x278 | x24
  unsigned long v115; // d1 | stack - 0x110
  unsigned long v116; // q1 | stack - 0x108
  unsigned long v117; // q1 | stack - 0x2f8 | stack - 0xf8 | x25
  unsigned long v118; // d0 | stack - 0xf0
  unsigned long v119; // q0 | stack - 0xe8
  unsigned long v120; // q1 | stack - 0x2f8 | stack - 0xd8 | x26
  unsigned long v121; // d0 | stack - 0xd0
  unsigned long v122; // q0 | stack - 0xc8
  long v123; // q1 | stack - 0x218 | stack - 0xb8 | x8
  unsigned long v124; // d0 | stack - 0xb0
  unsigned long v125; // q0 | stack - 0xa8
  unsigned long v126; // q1 | stack - 0x1f8 | stack - 0x98 | x8
  unsigned long v127; // d0 | stack - 0x90
  unsigned long v128; // q0 | stack - 0x88
  unsigned long v129; // stack - 0x78
  void *v130; // stack - 0x68
  
  *(unsigned __int128 *)v10 = *(char (*)[16])&a2[6];
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v30 = *(unsigned long *)v10;
  v8 = *(unsigned long *)&v10[8];
  v26 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],v10);
  v31 = 0;
  v32 = *(long *)&a1[8];
  v37 = *(unsigned long *)&a1[0x10];
  v3 = v26 >> 0x38;
  v41 = v3 >> 1;
  v38 = v26 & v37;
  v2 = (unsigned char *)(v32 + v38);
  v47 = *v2;
  v48 = v2[1];
  v49 = v2[2];
  v50 = v2[3];
  v51 = v2[4];
  v52 = v2[5];
  v53 = v2[6];
  v54 = v2[7];
  v36 = CONCAT17(-(v54 == v41),CONCAT16(-(v53 == v41),CONCAT15(-(v52 == v41),CONCAT14(-(v51 == v41),CONCAT13(-(v50 == v41),CONCAT12(-(v49 == v41),CONCAT11(-(v48 == v41),-(v47 == v41)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v36) {
label_105e8e3c8:
      if (!(NEON_umaxv(CONCAT17(-(v54 == 0xff),CONCAT16(-(v53 == 0xff),CONCAT15(-(v52 == 0xff),CONCAT14(-(v51 == 0xff),CONCAT13(-(v50 == 0xff),CONCAT12(-(v49 == 0xff),CONCAT11(-(v48 == 0xff),-(v47 == 0xff)))))))),1) & 1)) goto label_105e8e3d8;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v11,&a1[0x88],v10);
      if ((int)v11 != -1) {
        *(long **)&a0[4] = v67;
        *(unsigned long *)&a0[6] = v68;
        *(unsigned long *)&a0[8] = v69;
        *(long *)&a0[10] = v70;
        *(unsigned long *)&v7[8] = v72;
        *(unsigned long *)v7 = (unsigned long)v71;
        *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v7;
        *(unsigned long *)&a0[0x10] = v73;
        *a0 = (int)v11;
        a0[1] = ((int *)&v11)[1];
        *(unsigned long *)&a0[2] = v66;
        goto label_105e8e688;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&a1[0x88],v66);
      v31 = v11;
      *(unsigned long *)&v62[8] = v73;
      *(unsigned long *)v62 = v72;
      v60 = v70;
      v61 = v71;
      v63 = v74;
      v56 = v66;
      v57 = v67;
      v58 = v68;
      v59 = v69;
      if (!v11) goto label_105e8e768;
      *(unsigned long *)&v13[8] = v76;
      *(unsigned long *)v13 = v75;
      *(unsigned long *)&v64[8] = v78;
      *(unsigned long *)v64 = v77;
      v65 = v79;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v27 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v27) {
        *v27 = 1;
        v27[1] = 1;
        v27[5] = v58;
        v27[6] = v59;
        v27[7] = v60;
        v27[8] = (unsigned long)v61;
        v27[2] = v31;
        v27[9] = *(unsigned long *)v62;
        v27[10] = *(unsigned long *)&v62[8];
        v27[0xb] = v63;
        v27[3] = v56;
        v27[4] = (unsigned long)v57;
        v27[0xc] = *(unsigned long *)v13;
        v27[0xd] = *(unsigned long *)&v13[8];
        v27[0xe] = *(unsigned long *)v64;
        v27[0xf] = *(unsigned long *)&v64[8];
        v27[0x10] = v65;
        v34 = *(long **)&a1[8];
        v36 = *(unsigned long *)&a1[0x10];
        v26 = v36 & v26;
        v31 = *(long *)((long)v34 + v26);
        v37 = CONCAT17(-(v31 < 0),CONCAT16(-((char)((unsigned long)v31 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v31 >> 8) < '\0'),-((char)v31 < '\0'))))))));
        if (!v37) {
          v31 = 8;
          do {
            v26 = v26 + v31 & v36;
            v32 = *(long *)((long)v34 + v26);
            v37 = CONCAT17(-(v32 < 0),CONCAT16(-((char)((unsigned long)v32 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v32 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v32 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v32 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v32 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v32 >> 8) < '\0'),-((char)v32 < '\0'))))))));
            v31 += 8;
          } while (!v37);
        }
        v37 = (v37 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v37 & 0x5555555555555555) << 1;
        v37 = (v37 & 0xcccccccccccccccc) >> 2 | (v37 & 0x3333333333333333) << 2;
        v37 = (v37 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v37 & 0xf0f0f0f0f0f0f0f) << 4;
        v37 = (v37 & 0xff00ff00ff00ff00) >> 8 | (v37 & 0xff00ff00ff00ff) << 8;
        v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
        v38 = v26 + ((unsigned long)LZCOUNT(v37 >> 0x20 | v37 << 0x20) >> 3) & v36;
        v37 = ((char *)v34)[v38];
        if ('\0' <= ((char *)v34)[v38]) {
label_105e8e990:
          v31 = *v34;
          v37 = CONCAT17(-(v31 < 0),CONCAT16(-((char)((unsigned long)v31 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v31 >> 8) < '\0'),-((char)v31 < '\0'))))))));
          v37 = (v37 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v37 & 0x5555555555555555) << 1;
          v37 = (v37 & 0xcccccccccccccccc) >> 2 | (v37 & 0x3333333333333333) << 2;
          v37 = (v37 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v37 & 0xf0f0f0f0f0f0f0f) << 4;
          v37 = (v37 & 0xff00ff00ff00ff00) >> 8 | (v37 & 0xff00ff00ff00ff) << 8;
          v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
          v38 = (unsigned long)LZCOUNT(v37 >> 0x20 | v37 << 0x20) >> 3;
          v37 = ((unsigned char *)v34)[v38];
        }
        ((unsigned char *)v34)[v38] = v3 >> 1;
        ((unsigned char *)v34)[(v38 - 8 & v36) + 8] = v3 >> 1;
        v34 = &v34[v38 * -3];
        v34[-3] = v30;
        v34[-2] = v8;
        v34[-1] = (long)v27;
        *(long *)v44 = *(long *)&a1[0x18] - (v37 & 1);
        *(long *)&v44[8] = *(long *)&a1[0x20] + 1;
        *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v44;
        goto label_105e8e55c;
      }
      v27 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
      v34 = v33;
      v36 = v35;
      goto label_105e8e990;
    }
label_105e8e394:
    v1 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v34 = (long *)(v32 + (v38 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v37) * -0x18);
    if (v34[-2] == v8 && v34[-3] == v30) goto label_105e8e55c;
    v36 = v36 - 1 & v36;
  }
label_105e8e3d8:
  v31 += 8;
  v38 = v38 + v31 & v37;
  v2 = (unsigned char *)(v32 + v38);
  v47 = *v2;
  v48 = v2[1];
  v49 = v2[2];
  v50 = v2[3];
  v51 = v2[4];
  v52 = v2[5];
  v53 = v2[6];
  v54 = v2[7];
  v36 = CONCAT17(-(v54 == v41),CONCAT16(-(v53 == v41),CONCAT15(-(v52 == v41),CONCAT14(-(v51 == v41),CONCAT13(-(v50 == v41),CONCAT12(-(v49 == v41),CONCAT11(-(v48 == v41),-(v47 == v41)))))))) & 0x8080808080808080;
  if (v36) goto label_105e8e394;
  goto label_105e8e3c8;
label_105e8e55c:
  v34 = &v34[-1];
  v31 = *(long *)*v34;
  if (v31 == 1)
    *(long *)*v34 = CONCAT71(v43,v42);
  v39 = (long *)*v34;
  if (v31 != 1) { // branch-flip
    v28 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v39[2]);
    v31 = *v39;
    *v39 = v31 + -1;
    LORelease();
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v34);
    }
    *v34 = (long)v28;
  }
  else if (v39[1] != 1) { // branch-flip
    *(unsigned __int128 *)v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v31 = SUB168(*(unsigned __int128 *)v7,8);
    v29 = SUB168(*(unsigned __int128 *)v7,0);
    v28 = v29;
    if (v31) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,v29);
    }
    if (!v28) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v29,v31);
label_105e8e768:
      *(long *)&a0[8] = v60;
      *(long **)&a0[10] = v61;
      *(unsigned long *)&a0[0xc] = *(unsigned long *)v62;
      *(unsigned long *)&a0[0xe] = *(unsigned long *)&v62[8];
      *(long *)&a0[0x10] = v63;
      *(unsigned long *)&v4[8] = v59;
      *(unsigned long *)v4 = v58;
      *(unsigned long *)a0 = v56;
      *(long **)&a0[2] = v57;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v4;
      goto label_105e8e688;
    }
    *v28 = 1;
    v28[1] = 1;
    v31 = v39[2];
    v32 = v39[3];
    v45 = v39[4];
    v46 = v39[5];
    v55 = v39[7];
    *(unsigned __int128 *)v7 = *(char (*)[16])&v39[8];
    v28[6] = v39[6];
    v28[7] = v55;
    *(char (*)[16])&v28[8] = *(unsigned __int128 *)v7;
    v28[2] = v31;
    v28[3] = v32;
    v28[4] = v45;
    v28[5] = v46;
    *(unsigned __int128 *)v7 = *(char (*)[16])&v39[10];
    *(unsigned __int128 *)v44 = *(char (*)[16])&v39[0xc];
    *(unsigned __int128 *)v4 = *(char (*)[16])&v39[0xe];
    v28[0x10] = v39[0x10];
    *(char (*)[16])&v28[0xc] = *(unsigned __int128 *)v44;
    *(char (*)[16])&v28[0xe] = *(unsigned __int128 *)v4;
    *(char (*)[16])&v28[10] = *(unsigned __int128 *)v7;
    *v34 = (long)v28;
    if (v39 != (long *)0xffffffffffffffff) {
      v31 = v39[1];
      v39[1] = v31 + -1;
      LORelease();
      if (v31 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x88,8);
      }
    }
  }
  else {
    *v39 = 1;
    v28 = v39;
  }
  __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_actor_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&v28[2],&a1[0x88],&a2[1]);
  if ((int)v11 != -1) { // branch-flip
    *(unsigned long *)&a0[6] = v68;
    *(unsigned long *)&a0[8] = v69;
    *(long *)&a0[10] = v70;
    *(long **)&a0[0xc] = v71;
    *(unsigned long *)&a0[0xe] = v72;
    *(unsigned long *)&a0[0x10] = v73;
    *(unsigned long *)&v5[8] = (unsigned long)v67;
    *(unsigned long *)v5 = v66;
    *a0 = (int)v11;
    a0[1] = ((int *)&v11)[1];
    *(char (*)[16])&a0[2] = *(unsigned __int128 *)v5;
  }
  else {
    v30 = v66;
    v40 = *a2;
    __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning22intern_history_versionNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&v28[2],&a1[0x88],&a2[9]);
    v8 = v66;
    if ((int)v11 == -1) {
      if (v67)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v67,1);
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning22intern_history_versionNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&v28[2],&a1[0x88],&a2[0xe]);
      if ((int)v11 == -1) {
        v9 = v66;
        if (v67)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v67,1);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
        if (!v25)
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        v31 = a2[5];
        *v25 = a2[4];
        v25[1] = v31;
        v105 = 0x10;
        memcpy(&v23,&dat_106fe7200,0x10);
        memcpy(&v7,&v23,0x10);
        v106 = v28[0xe];
        v22 = 1;
        v31 = a2[8];
        v12 = 0x1091e2217;
        v126 = 0x21;
        if (0 <= v31) { // branch-flip
          v21 = 1;
          v111 = v30;
          v20 = 1;
          v19 = 1;
          v18 = 1;
          v117 = v8;
          v17 = 1;
          v120 = v9;
          v32 = a2[0x13];
          v12 = 0x1091e2238;
          v126 = 0x2a;
          v108 = v31; // branch-flip
          v114 = v40;
          if (0 <= v32) {
            v16 = 1;
            v126 = *(unsigned char *)&a2[0x16];
            v12 = 1;
            v14 = 0x1091e2262;
            v129 = 0x24;
            v123 = v32; // branch-flip
            if (0 <= (long)a2[0x14]) {
              *(unsigned long *)&v13[8] = a2[0x14];
              *(unsigned long *)v13 = 1;
              v14 = 0x1091e2286;
              v129 = 0x22;
              if (0 <= (long)a2[0x15]) {
                *(unsigned long *)v23 = SUB168(dat_106fe7200,0);
                *(unsigned long *)&v23[8] = SUB168(dat_106fe7200,8);
                v11 = *(unsigned long *)v23;
                v66 = *(unsigned long *)&v23[8];
                v67 = v25;
                v68 = 0x10;
                v69 = 1;
                v71 = v24;
                v72 = v107;
                v73 = 1;
                v75 = v109;
                v76 = v110;
                v77 = 1;
                v78 = v30;
                v79 = v112;
                v80 = v113;
                v81 = 1;
                v83 = v115;
                v84 = v116;
                v85 = 1;
                v86 = v8;
                v87 = v118;
                v88 = v119;
                v89 = 1;
                v90 = v9;
                v91 = v121;
                v92 = v122;
                v93 = 1;
                v95 = v124;
                v96 = v125;
                v97 = 1;
                v99 = v127;
                v100 = v128;
                memcpy(&v101,&v13,0x10);
                memcpy(&v102,&v64,0x10);
                v103 = 1;
                v70 = v106;
                v74 = v31;
                v82 = v40;
                v94 = v32;
                v98 = v126;
                v104 = a2[0x15];
                memcpy(&v23,&v7,0x10);
                *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e22a8,0x20e,&v11,0xb);
                if (SUB168(*(unsigned __int128 *)v7,0) != 1) { // branch-flip
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v11,0xb);
                  *a0 = -1;
                }
                else {
                  *a0 = 10;
                  *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v11,0xb);
                }
                goto label_105e8e688;
              }
              v15 = &v14;
              v130 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              v30 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v15);
              *a0 = 10;
              *(unsigned long *)&a0[2] = v30;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v13);
            }
            else {
              v15 = &v14;
              v130 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              v30 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v15);
              *a0 = 10;
              *(unsigned long *)&a0[2] = v30;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v12);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v16);
          }
          else {
            *(unsigned long *)&v13[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
            *(unsigned long *)v13 = (unsigned long)&v12;
            v30 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v13);
            *a0 = 10;
            *(unsigned long *)&a0[2] = v30;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v17);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v18);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v19);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v20);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v21);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v22);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v23);
        }
        else {
          *(unsigned long *)&v13[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          *(unsigned long *)v13 = (unsigned long)&v12;
          v30 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v13);
          *a0 = 10;
          *(unsigned long *)&a0[2] = v30;
          if (3 <= v22) {
            if ((v22 != 3) && (v106 == -1)) {
              v31 = *v24;
              *v24 = v31 + -1;
              if (!(v31 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v24);
            }
            else if (v106)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v106,1);
          }
          if (3 <= (unsigned long)*(unsigned long *)v23) {
            if ((*(unsigned long *)v23 != 3) && (*(unsigned long *)&v23[8] == -1)) {
              v31 = *v25;
              *v25 = v31 + -1;
              if (!(v31 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v25);
            }
            else if (*(unsigned long *)&v23[8])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,*(unsigned long *)&v23[8],1);
          }
        }
        goto label_105e8e688;
      }
    }
    *(long *)&a0[10] = v70;
    *(long **)&a0[0xc] = v71;
    *(unsigned long *)&a0[0xe] = v72;
    *(unsigned long *)&a0[0x10] = v73;
    *(unsigned long *)&v6[8] = (unsigned long)v67;
    *(unsigned long *)v6 = v66;
    *(char (*)[16])&a0[2] = *(unsigned __int128 *)v6;
    *(unsigned long *)&a0[6] = v68;
    *(unsigned long *)&a0[8] = v69;
    *a0 = (int)v11;
    a0[1] = ((int *)&v11)[1];
  }
label_105e8e688:
  if (*a1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
    return;
  }
  *a1 = v42;
  return;
}
