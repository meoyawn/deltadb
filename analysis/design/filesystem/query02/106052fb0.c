// Generated c pseudocode; not original source.
// Address: 0x106052fb0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs2_NtCs3D23YHuNlAj_7deltadb9file_treeNtB5_10LineEnding10text_bytes(unsigned long *a0,int a1,unsigned long *a2,unsigned long a3) // return-dupe x2
{
  char v1 [16]; // q4 | tmpq1
  char v2 [16]; // tmp
  undefined3 v3; // s28
  undefined6 v4; // d28 | d29 | d7 | tmpd1
  undefined6 v5; // d30 | tmpd1
  undefined6 v6; // d28 | tmpd1
  unsigned short v7; // q1 | q3 | q5
  unsigned short v8; // q3 | q5
  unsigned short v9; // q6
  unsigned short v10; // q6
  unsigned short v11; // q6
  unsigned short v12; // q4
  unsigned short v13; // q4
  unsigned short v14; // q4
  unsigned int v15; // tmp
  unsigned long v16; // d0 | stack - 0x78 | x2 | x20 | x23 | x8
  void *v17; // x0
  unsigned long *v18; // x1
  unsigned long *v19; // x1
  unsigned long *v20; // x8
  unsigned long *v21; // x8
  unsigned long *v22; // x8
  unsigned long v23; // d0 | d1 | stack - 0x78 | x11 | x12 | x15 | x2 | x20 | x23 | x28 | x8 | x9
  unsigned long *v24; // x9
  char *v25; // x9
  unsigned long *v26; // x9
  unsigned long *v27; // x9
  unsigned long *v28; // stack - 0x80 | x1 | x10 | x13 | x14 | x19 | x21 | x24 | x25 | x8 | x9
  long v29; // d0 | d1 | x0 | x10
  long v30; // d0 | d1 | q0 | x10 | x15
  long v31; // x10
  long v32; // x10
  unsigned long v33; // x11
  char *v34; // x11 | x12 | x9
  unsigned long v35; // stack - 0x68 | x12 | x21 | x8
  char *v36; // x12 | x8 | x9
  unsigned long v37; // x12
  char *v38; // x12
  unsigned long *v39; // x13
  unsigned long *v40; // x1 | x10 | x13 | x21 | x9
  unsigned long v41; // stack - 0x70 | x0 | x14 | x22
  char *v42; // x14 | x9
  long v43; // x15
  unsigned long *v44; // x1 | x10 | x13 | x19 | x21 | x24 | x8
  unsigned long v45; // d1 | d6 | x21 | x22
  bool v46; // w27
  unsigned short v47; // h0 | h1 | q0 | q1 | q3 | q5
  unsigned short v48; // h0 | q0 | q1 | q3
  unsigned int v49; // s0 | s1 | s3
  undefined6 v50; // d0 | d1 | d3
  long v51; // d0 | d1 | q0 | x15
  char v52 [16]; // d0 | q0
  char v53 [16]; // d0 | q0
  char v54 [16]; // d0 | q0
  char v55 [16]; // d0 | q0
  long v56; // d0 | d1 | q0 | q1
  unsigned short v57; // h1 | q0 | q1 | q3
  unsigned int v58; // s1 | s4
  undefined6 v59; // d1 | d4
  char v60 [16]; // d1 | q1
  char v61 [16]; // d1 | q1
  char v62; // q28 | s1 | s28 | tmps1
  char v63; // q28 | s1 | tmpd1
  char v64; // d1
  char v65; // d1
  char v66; // d1
  char v67; // d1
  long v68; // d4 | q0 | q1
  char v69 [16]; // b3 | d3 | h3 | q3 | s3
  unsigned short v70; // h3
  unsigned short v71; // h3 | q0 | q1 | q3
  unsigned int v72; // s3 | s5
  undefined6 v73; // d3 | d5
  char v74 [16]; // d3 | q3
  char v75 [16]; // d3 | q3
  char v76 [16]; // b4 | d4 | h4 | q4 | q5 | s4
  char v77 [16]; // b4 | d4 | h4 | q4 | s4
  unsigned short v78; // h4
  long v79; // d4 | q1 | q4
  char v80 [16]; // d4 | q4
  long v81; // d4 | d5 | q4
  unsigned short v82; // h5
  long v83; // d5 | q4 | q5
  char v84 [16]; // d5 | q5
  long v85; // d5 | d6 | q5
  long v86; // d6 | q5 | q6
  unsigned short v87; // h6
  unsigned int v88; // s6
  undefined6 v89; // d6
  char v90 [16]; // d6 | q6
  char v91; // d26 | d28 | h1 | h6 | q27 | q29 | s6 | tmpd1 | tmps1
  long v92; // d7 | q6
  long v93; // d7 | q7
  long v94; // d16 | q7
  long v95; // d16 | q16
  long v96; // d17 | q16
  long v97; // d17 | q17
  long v98; // d18 | q17
  long v99; // d18 | q18
  long v100; // d19 | q18
  long v101; // d19 | q19
  long v102; // d20 | q19
  long v103; // d20 | q20
  long v104; // d21 | q20
  long v105; // d21 | q21
  long v106; // d22 | q21
  long v107; // d22 | q22
  long v108; // d23 | q22
  long v109; // d23 | q23
  long v110; // d24 | q23
  long v111; // d24 | q24
  long v112; // d25 | q24
  long v113; // d25 | q25
  long v114; // q25
  unsigned long v115; // q0 | stack - 0x70 | x0 | x22
  unsigned long v116; // stack - 0x68 | x21 | x8
  
  v23 = a3;
  if (!a1) {
    if (0 <= (long)a3) { // branch-flip
      if (!a3) {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v45 = 1;
      v17 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1);
      if (v17) {
        *a0 = a3;
        a0[1] = (unsigned long)v17;
        memcpy(v17,a2,a3);
        a0[2] = a3;
        return;
      }
    }
    else {
      v45 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v45,a3);
    a2 = v18;
    goto label_1060530e8;
  }
  v44 = (unsigned long *)((long)a2 + a3);
  if (v44 <= a2) goto label_1060530e8;
  if (0xf < a3) {
    v40 = (unsigned long *)(((unsigned long)a2 & 0xfffffffffffffff0) + 0x10);
    v28 = v40;
    if (v40 <= (unsigned long *)((long)a2 + 1))
      v28 = (unsigned long *)((long)a2 + 1);
    v23 = (long)v28 - (long)a2;
    if (8 <= v23) goto label_1060530fc;
    v29 = 0;
    v28 = a2;
    goto label_10605335c;
  }
  if (8 <= a3) { // branch-flip
    v23 = *a2;
    v45 = NEON_sdot(CONCAT17(-((char)(v23 >> 0x38) == '\n'),CONCAT16(-((char)(v23 >> 0x30) == '\n'),CONCAT15(-((char)(v23 >> 0x28) == '\n'),CONCAT14(-((char)(v23 >> 0x20) == '\n'),CONCAT13(-((char)(v23 >> 0x18) == '\n'),CONCAT12(-((char)(v23 >> 0x10) == '\n'),CONCAT11(-((char)(v23 >> 8) == '\n'),-((char)v23 == '\n')))))))),0x101010101010101,1);
    v23 = (unsigned int)-((int)v45 + (int)((unsigned long)v45 >> 0x20));
    if (a3 != (a3 & 8)) {
      v40 = (unsigned long *)((long)a2 + (a3 & 8));
      goto label_1060530d0;
    }
  }
  else {
    v23 = 0;
    v40 = a2;
label_1060530d0:
    do {
      v28 = (unsigned long *)((long)v40 + 1);
      if (*(char *)v40 == '\n')
        v23 += 1;
      v40 = v28;
    } while (v28 != v44);
  }
  v23 += a3;
label_1060530e8:
  v28 = a0;
  if (0 <= (long)v23) goto label_1060536e4;
label_1060530ec:
  v45 = 0;
  v28 = a0;
label_1060530f0:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v45,v23);
  a2 = v19;
  v44 = v20;
  v40 = v24;
  v23 = v33;
  a0 = v28;
label_1060530fc:
  if (0x20 <= v23) { // branch-flip
    v29 = 0;
    v30 = 0;
    v51 = 0;
    v56 = 0;
    v35 = v23 & 0xffffffffffffffe0;
    v68 = 0;
    v79 = 0;
    v28 = &a2[2];
    v81 = 0;
    v83 = 0;
    v41 = v23 & 0xffffffffffffffe0;
    v98 = 0;
    v99 = 0;
    v85 = 0;
    v86 = 0;
    v94 = 0;
    v95 = 0;
    v92 = 0;
    v93 = 0;
    v102 = 0;
    v103 = 0;
    v96 = 0;
    v97 = 0;
    v104 = 0;
    v105 = 0;
    v110 = 0;
    v111 = 0;
    v100 = 0;
    v101 = 0;
    v108 = 0;
    v109 = 0;
    v106 = 0;
    v107 = 0;
    v112 = 0;
    v113 = 0;
    do {
      v91 = -(((char *)v28)[-0xb] == '\n');
      v62 = -(((char *)v28)[-7] == '\n');
      v63 = -(((char *)v28)[-3] == '\n');
      v3 = CONCAT12(v62,CONCAT11(v62,-(*(char *)&v28[-1] == '\n'))) & 0xff00ff;
      v4 = (undefined6)CONCAT14(v63,(unsigned int)CONCAT12(v63,(unsigned short)(unsigned char)-(((char *)v28)[-4] == '\n'))) & 0xffff0000ffff;
      v102 += (unsigned long)(-(((char *)v28)[-2] == '\n') & 1);
      v103 += (unsigned long)(-(((char *)v28)[-1] == '\n') & 1);
      v5 = (undefined6)CONCAT14(v91,(unsigned int)CONCAT12(v91,(unsigned short)(unsigned char)-(((char *)v28)[-0xc] == '\n'))) & 0xffff0000ffff;
      v6 = (undefined6)CONCAT14((char)(v3 >> 0x10),(unsigned int)v3) & 0xffff0000ffff;
      v92 += (unsigned long)((unsigned char)v4 & 1);
      v93 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
      v94 += (unsigned long)(-(((char *)v28)[-6] == '\n') & 1);
      v95 += (unsigned long)(-(((char *)v28)[-5] == '\n') & 1);
      v98 += (unsigned long)(-(((char *)v28)[-10] == '\n') & 1);
      v99 += (unsigned long)(-(((char *)v28)[-9] == '\n') & 1);
      v85 += (unsigned long)((unsigned char)v6 & 1);
      v86 += (unsigned long)((unsigned char)(v6 >> 0x20) & 1);
      v91 = -(((char *)v28)[5] == '\n');
      v81 += (unsigned long)((unsigned char)v5 & 1);
      v83 += (unsigned long)((unsigned char)(v5 >> 0x20) & 1);
      v68 += (unsigned long)(-(((char *)v28)[-0xe] == '\n') & 1);
      v79 += (unsigned long)(-(((char *)v28)[-0xd] == '\n') & 1);
      v51 += (unsigned long)(-(*(char *)&v28[-2] == '\n') & 1);
      v56 += (unsigned long)(-(((char *)v28)[-0xf] == '\n') & 1);
      v112 += (unsigned long)(-(((char *)v28)[0xe] == '\n') & 1);
      v113 += (unsigned long)(-(((char *)v28)[0xf] == '\n') & 1);
      v4 = (undefined6)CONCAT14(v91,(unsigned int)CONCAT12(v91,(unsigned short)(unsigned char)-(((char *)v28)[4] == '\n'))) & 0xffff0000ffff;
      v106 += (unsigned long)(-(((char *)v28)[0xc] == '\n') & 1);
      v107 += (unsigned long)(-(((char *)v28)[0xd] == '\n') & 1);
      v108 += (unsigned long)(-(((char *)v28)[10] == '\n') & 1);
      v109 += (unsigned long)(-(((char *)v28)[0xb] == '\n') & 1);
      v110 += (unsigned long)(-(((char *)v28)[6] == '\n') & 1);
      v111 += (unsigned long)(-(((char *)v28)[7] == '\n') & 1);
      v100 += (unsigned long)(-(*(char *)&v28[1] == '\n') & 1);
      v101 += (unsigned long)(-(((char *)v28)[9] == '\n') & 1);
      v104 += (unsigned long)((unsigned char)v4 & 1);
      v105 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
      v29 += (unsigned long)(-(((char *)v28)[2] == '\n') & 1);
      v30 += (unsigned long)(-(((char *)v28)[3] == '\n') & 1);
      v96 += (unsigned long)(-(*(char *)v28 == '\n') & 1);
      v97 += (unsigned long)(-(((char *)v28)[1] == '\n') & 1);
      v28 = &v28[4];
      v41 -= 0x20;
    } while (v41);
    v29 = v96 + v51 + v100 + v85 + v104 + v81 + v106 + v92 + v29 + v68 + v108 + v94 + v110 + v98 + v112 + v102 + v97 + v56 + v101 + v86 + v105 + v83 + v107 + v93 + v30 + v79 + v109 + v95 + v111 + v99 + v113 + v103;
    if (v23 == v35) goto label_106053370;
    if (!(v23 & 0x18)) goto label_106053a2c;
  }
  else {
    v35 = 0;
    v29 = 0;
  }
  v41 = v23 & 0xfffffffffffffff8;
  v51 = 0;
  v56 = 0;
  v68 = 0;
  v30 = v35 - v41;
  v79 = 0;
  v81 = 0;
  v83 = 0;
  v85 = 0;
  v34 = &((char *)a2)[v35];
  do {
    v36 = &v34[8];
    v45 = *(unsigned long *)v34;
    v91 = -((char)((unsigned long)v45 >> 8) == '\n');
    v4 = (undefined6)CONCAT14(v91,(unsigned int)CONCAT12(v91,(unsigned short)(unsigned char)-((char)v45 == '\n'))) & 0xffff0000ffff;
    v83 += (unsigned long)(-((char)((unsigned long)v45 >> 0x30) == '\n') & 1);
    v85 += (unsigned long)(-((char)((unsigned long)v45 >> 0x38) == '\n') & 1);
    v51 += (unsigned long)(-((char)((unsigned long)v45 >> 0x20) == '\n') & 1);
    v56 += (unsigned long)(-((char)((unsigned long)v45 >> 0x28) == '\n') & 1);
    v79 += (unsigned long)(-((char)((unsigned long)v45 >> 0x10) == '\n') & 1);
    v81 += (unsigned long)(-((char)((unsigned long)v45 >> 0x18) == '\n') & 1);
    v29 += (unsigned long)((unsigned char)v4 & 1);
    v68 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
    v30 += 8;
    v34 = v36;
  } while (v30);
  v29 = v29 + v51 + v79 + v83 + v68 + v56 + v81 + v85;
  v28 = (unsigned long *)((long)a2 + v41);
  if (v23 == v41) goto label_106053370;
label_10605335c:
  do {
    v39 = (unsigned long *)((long)v28 + 1);
    if (*(char *)v28 == '\n')
      v29 += 1;
    v28 = v39;
  } while (v39 < v40);
label_106053370:
  if (0x40 <= a3) {
    for (; v40 <= &v44[-8]; v40 = &v40[8]) {
      v70 = CONCAT11(-(((char *)v40)[1] == '\n'),-(*(char *)v40 == '\n'));
      v49 = CONCAT13(-(((char *)v40)[3] == '\n'),CONCAT12(-(((char *)v40)[2] == '\n'),v70));
      v50 = CONCAT15(-(((char *)v40)[5] == '\n'),CONCAT14(-(((char *)v40)[4] == '\n'),v49));
      *(unsigned long *)v74 = CONCAT17(-(((char *)v40)[7] == '\n'),CONCAT16(-(((char *)v40)[6] == '\n'),v50));
      v74[8] = -(*(char *)&v40[1] == '\n');
      v74[9] = -(((char *)v40)[9] == '\n');
      v74[10] = -(((char *)v40)[10] == '\n');
      v74[0xb] = -(((char *)v40)[0xb] == '\n');
      v74[0xc] = -(((char *)v40)[0xc] == '\n');
      v74[0xd] = -(((char *)v40)[0xd] == '\n');
      v74[0xe] = -(((char *)v40)[0xe] == '\n');
      v74[0xf] = -(((char *)v40)[0xf] == '\n');
      v78 = CONCAT11(-(((char *)v40)[0x11] == '\n'),-(*(char *)&v40[2] == '\n'));
      v58 = CONCAT13(-(((char *)v40)[0x13] == '\n'),CONCAT12(-(((char *)v40)[0x12] == '\n'),v78));
      v59 = CONCAT15(-(((char *)v40)[0x15] == '\n'),CONCAT14(-(((char *)v40)[0x14] == '\n'),v58));
      *(unsigned long *)v80 = CONCAT17(-(((char *)v40)[0x17] == '\n'),CONCAT16(-(((char *)v40)[0x16] == '\n'),v59));
      v80[8] = -(*(char *)&v40[3] == '\n');
      v80[9] = -(((char *)v40)[0x19] == '\n');
      v80[10] = -(((char *)v40)[0x1a] == '\n');
      v80[0xb] = -(((char *)v40)[0x1b] == '\n');
      v80[0xc] = -(((char *)v40)[0x1c] == '\n');
      v80[0xd] = -(((char *)v40)[0x1d] == '\n');
      v80[0xe] = -(((char *)v40)[0x1e] == '\n');
      v80[0xf] = -(((char *)v40)[0x1f] == '\n');
      v82 = CONCAT11(-(((char *)v40)[0x21] == '\n'),-(*(char *)&v40[4] == '\n'));
      v72 = CONCAT13(-(((char *)v40)[0x23] == '\n'),CONCAT12(-(((char *)v40)[0x22] == '\n'),v82));
      v73 = CONCAT15(-(((char *)v40)[0x25] == '\n'),CONCAT14(-(((char *)v40)[0x24] == '\n'),v72));
      *(unsigned long *)v84 = CONCAT17(-(((char *)v40)[0x27] == '\n'),CONCAT16(-(((char *)v40)[0x26] == '\n'),v73));
      v84[8] = -(*(char *)&v40[5] == '\n');
      v84[9] = -(((char *)v40)[0x29] == '\n');
      v84[10] = -(((char *)v40)[0x2a] == '\n');
      v84[0xb] = -(((char *)v40)[0x2b] == '\n');
      v84[0xc] = -(((char *)v40)[0x2c] == '\n');
      v84[0xd] = -(((char *)v40)[0x2d] == '\n');
      v84[0xe] = -(((char *)v40)[0x2e] == '\n');
      v84[0xf] = -(((char *)v40)[0x2f] == '\n');
      v87 = CONCAT11(-(((char *)v40)[0x31] == '\n'),-(*(char *)&v40[6] == '\n'));
      v88 = CONCAT13(-(((char *)v40)[0x33] == '\n'),CONCAT12(-(((char *)v40)[0x32] == '\n'),v87));
      v89 = CONCAT15(-(((char *)v40)[0x35] == '\n'),CONCAT14(-(((char *)v40)[0x34] == '\n'),v88));
      *(unsigned long *)v90 = CONCAT17(-(((char *)v40)[0x37] == '\n'),CONCAT16(-(((char *)v40)[0x36] == '\n'),v89));
      v90[8] = -(*(char *)&v40[7] == '\n');
      v90[9] = -(((char *)v40)[0x39] == '\n');
      v90[10] = -(((char *)v40)[0x3a] == '\n');
      v90[0xb] = -(((char *)v40)[0x3b] == '\n');
      v90[0xc] = -(((char *)v40)[0x3c] == '\n');
      v90[0xd] = -(((char *)v40)[0x3d] == '\n');
      v90[0xe] = -(((char *)v40)[0x3e] == '\n');
      v90[0xf] = -(((char *)v40)[0x3f] == '\n');
      v71 = CONCAT11(v74[9],v74[8]);
      v57 = CONCAT11(v74[0xb],v74[10]);
      v48 = CONCAT11(v74[0xd],v74[0xc]);
      v8 = CONCAT11(v84[9],v84[8]);
      v7 = CONCAT11(v84[0xb],v84[10]);
      v47 = CONCAT11(v84[0xd],v84[0xc]);
      v11 = CONCAT11(v90[9],v90[8]);
      v10 = CONCAT11(v90[0xb],v90[10]);
      v9 = CONCAT11(v90[0xd],v90[0xc]);
      v14 = CONCAT11(v80[9],v80[8]);
      v13 = CONCAT11(v80[0xb],v80[10]);
      v12 = CONCAT11(v80[0xd],v80[0xc]);
      v15 = CONCAT11((char)(unsigned short)((unsigned long)*(unsigned long *)v74 >> 0x34),(char)(unsigned short)((undefined6)v50 >> 0x24)) & 0x8888;
      v4 = (undefined6)CONCAT13((char)(v7 >> 4),CONCAT12((char)(v8 >> 4),CONCAT11((char)(unsigned short)((unsigned long)*(unsigned long *)v84 >> 0x34),(char)(unsigned short)((undefined6)v73 >> 0x24)))) & 0x88888888;
      v76[0] = POPCOUNT((unsigned char)(v82 >> 4) & 0x88);
      v76[1] = POPCOUNT((unsigned char)(unsigned short)((unsigned int)v72 >> 0x14) & 0x88);
      v76[2] = POPCOUNT((char)v4);
      v76[3] = POPCOUNT((char)(v4 >> 8));
      v76[4] = POPCOUNT((char)(v4 >> 0x10));
      v76[5] = POPCOUNT((char)(v4 >> 0x18));
      v76[6] = POPCOUNT((unsigned char)(v47 >> 4) & 0x88);
      v76[7] = POPCOUNT((unsigned char)(SUB162(*(unsigned __int128 *)v84,0xe) >> 4) & 0x88);
      v76[8] = POPCOUNT((unsigned char)(v87 >> 4) & 0x88);
      v76[9] = POPCOUNT((unsigned char)(unsigned short)((unsigned int)v88 >> 0x14) & 0x88);
      v76[10] = POPCOUNT((unsigned char)(unsigned short)((undefined6)v89 >> 0x24) & 0x88);
      v76[0xb] = POPCOUNT((unsigned char)(unsigned short)((unsigned long)*(unsigned long *)v90 >> 0x34) & 0x88);
      v76[0xc] = POPCOUNT((unsigned char)(v11 >> 4) & 0x88);
      v76[0xd] = POPCOUNT((unsigned char)(v10 >> 4) & 0x88);
      v76[0xe] = POPCOUNT((unsigned char)(v9 >> 4) & 0x88);
      v76[0xf] = POPCOUNT((unsigned char)(SUB162(*(unsigned __int128 *)v90,0xe) >> 4) & 0x88);
      v1[8] = 1;
      *(unsigned long *)v1 = 0x101010101010101;
      v1[9] = 1;
      v1[10] = 1;
      v1[0xb] = 1;
      v1[0xc] = 1;
      v1[0xd] = 1;
      v1[0xe] = 1;
      v1[0xf] = 1;
      *(unsigned __int128 *)v76 = NEON_udot(*(unsigned __int128 *)v1,*(unsigned __int128 *)v76,1);
      v69[0] = POPCOUNT((unsigned char)(v70 >> 4) & 0x88);
      v69[1] = POPCOUNT((unsigned char)(unsigned short)((unsigned int)v49 >> 0x14) & 0x88);
      v69[2] = POPCOUNT((char)v15);
      v69[3] = POPCOUNT((char)(v15 >> 8));
      v69[4] = POPCOUNT((unsigned char)(v71 >> 4) & 0x88);
      v69[5] = POPCOUNT((unsigned char)(v57 >> 4) & 0x88);
      v69[6] = POPCOUNT((unsigned char)(v48 >> 4) & 0x88);
      v69[7] = POPCOUNT((unsigned char)(SUB162(*(unsigned __int128 *)v74,0xe) >> 4) & 0x88);
      v69[8] = POPCOUNT((unsigned char)(v78 >> 4) & 0x88);
      v69[9] = POPCOUNT((unsigned char)(unsigned short)((unsigned int)v58 >> 0x14) & 0x88);
      v69[10] = POPCOUNT((unsigned char)(unsigned short)((undefined6)v59 >> 0x24) & 0x88);
      v69[0xb] = POPCOUNT((unsigned char)(unsigned short)((unsigned long)*(unsigned long *)v80 >> 0x34) & 0x88);
      v69[0xc] = POPCOUNT((unsigned char)(v14 >> 4) & 0x88);
      v69[0xd] = POPCOUNT((unsigned char)(v13 >> 4) & 0x88);
      v69[0xe] = POPCOUNT((unsigned char)(v12 >> 4) & 0x88);
      v69[0xf] = POPCOUNT((unsigned char)(SUB162(*(unsigned __int128 *)v80,0xe) >> 4) & 0x88);
      v2[8] = 1;
      *(unsigned long *)v2 = 0x101010101010101;
      v2[9] = 1;
      v2[10] = 1;
      v2[0xb] = 1;
      v2[0xc] = 1;
      v2[0xd] = 1;
      v2[0xe] = 1;
      v2[0xf] = 1;
      *(unsigned __int128 *)v1 = NEON_udot(*(unsigned __int128 *)v2,*(unsigned __int128 *)v69,1);
      v29 = (unsigned long)SUB164(*(unsigned __int128 *)v1,0) + (unsigned long)SUB164(*(unsigned __int128 *)v1,4) + (unsigned long)SUB164(*(unsigned __int128 *)v76,0) + (unsigned long)SUB164(*(unsigned __int128 *)v76,4) + (unsigned long)SUB164(*(unsigned __int128 *)v1,8) + (unsigned long)SUB164(*(unsigned __int128 *)v1,0xc) + (unsigned long)SUB164(*(unsigned __int128 *)v76,8) + (unsigned long)SUB164(*(unsigned __int128 *)v76,0xc) + v29;
    }
  }
  for (; v40 <= &v44[-2]; v40 = &v40[2]) {
    v47 = CONCAT11(-(((char *)v40)[1] == '\n'),-(*(char *)v40 == '\n'));
    v49 = CONCAT13(-(((char *)v40)[3] == '\n'),CONCAT12(-(((char *)v40)[2] == '\n'),v47));
    v50 = CONCAT15(-(((char *)v40)[5] == '\n'),CONCAT14(-(((char *)v40)[4] == '\n'),v49));
    *(unsigned long *)v60 = CONCAT17(-(((char *)v40)[7] == '\n'),CONCAT16(-(((char *)v40)[6] == '\n'),v50));
    v60[8] = -(*(char *)&v40[1] == '\n');
    v60[9] = -(((char *)v40)[9] == '\n');
    v60[10] = -(((char *)v40)[10] == '\n');
    v60[0xb] = -(((char *)v40)[0xb] == '\n');
    v60[0xc] = -(((char *)v40)[0xc] == '\n');
    v60[0xd] = -(((char *)v40)[0xd] == '\n');
    v60[0xe] = -(((char *)v40)[0xe] == '\n');
    v60[0xf] = -(((char *)v40)[0xf] == '\n');
    v71 = CONCAT11(v60[9],v60[8]);
    v57 = CONCAT11(v60[0xb],v60[10]);
    v48 = CONCAT11(v60[0xd],v60[0xc]);
    v23 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v60,0xe) >> 4),CONCAT16((char)(v48 >> 4),CONCAT15((char)(v57 >> 4),CONCAT14((char)(v71 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v60 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v50 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v49 >> 0x14),(char)(v47 >> 4)))))))) & 0x8888888888888888;
    v91 = POPCOUNT((char)(v23 >> 8));
    v62 = POPCOUNT((char)(v23 >> 0x10));
    v63 = POPCOUNT((char)(v23 >> 0x18));
    v64 = POPCOUNT((char)(v23 >> 0x20));
    v65 = POPCOUNT((char)(v23 >> 0x28));
    v66 = POPCOUNT((char)(v23 >> 0x30));
    v67 = POPCOUNT((char)(v23 >> 0x38));
    v29 = ((unsigned long)CONCAT17(v67,CONCAT16(v66,CONCAT15(v65,CONCAT14(v64,CONCAT13(v63,CONCAT12(v62,CONCAT11(v91,POPCOUNT((char)v23)))))))) & 0xffffffffffffff00 | (unsigned long)(POPCOUNT((char)v23) + v91 + v62 + v63 + v64 + v65 + v66 + v67) & 0xff) + v29;
  }
  if (v44 <= v40) {
    v30 = 0;
    goto label_1060536d8;
  }
  v34 = &((char *)a2)[a3 - (long)v40];
  if (8 <= v34) { // branch-flip
    if (0x20 <= v34) { // branch-flip
      v30 = 0;
      v51 = 0;
      v56 = 0;
      v68 = 0;
      v36 = (char *)((unsigned long)v34 & 0xffffffffffffffe0);
      v79 = 0;
      v81 = 0;
      v28 = &v40[2];
      v83 = 0;
      v85 = 0;
      v23 = (unsigned long)v34 & 0xffffffffffffffe0;
      v99 = 0;
      v100 = 0;
      v86 = 0;
      v92 = 0;
      v95 = 0;
      v96 = 0;
      v93 = 0;
      v94 = 0;
      v103 = 0;
      v104 = 0;
      v97 = 0;
      v98 = 0;
      v105 = 0;
      v106 = 0;
      v111 = 0;
      v112 = 0;
      v101 = 0;
      v102 = 0;
      v109 = 0;
      v110 = 0;
      v107 = 0;
      v108 = 0;
      v113 = 0;
      v114 = 0;
      do {
        v91 = -(((char *)v28)[-0xb] == '\n');
        v62 = -(((char *)v28)[-7] == '\n');
        v63 = -(((char *)v28)[-3] == '\n');
        v3 = CONCAT12(v62,CONCAT11(v62,-(*(char *)&v28[-1] == '\n'))) & 0xff00ff;
        v4 = (undefined6)CONCAT14(v63,(unsigned int)CONCAT12(v63,(unsigned short)(unsigned char)-(((char *)v28)[-4] == '\n'))) & 0xffff0000ffff;
        v103 += (unsigned long)(-(((char *)v28)[-2] == '\n') & 1);
        v104 += (unsigned long)(-(((char *)v28)[-1] == '\n') & 1);
        v5 = (undefined6)CONCAT14(v91,(unsigned int)CONCAT12(v91,(unsigned short)(unsigned char)-(((char *)v28)[-0xc] == '\n'))) & 0xffff0000ffff;
        v6 = (undefined6)CONCAT14((char)(v3 >> 0x10),(unsigned int)v3) & 0xffff0000ffff;
        v93 += (unsigned long)((unsigned char)v4 & 1);
        v94 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
        v95 += (unsigned long)(-(((char *)v28)[-6] == '\n') & 1);
        v96 += (unsigned long)(-(((char *)v28)[-5] == '\n') & 1);
        v99 += (unsigned long)(-(((char *)v28)[-10] == '\n') & 1);
        v100 += (unsigned long)(-(((char *)v28)[-9] == '\n') & 1);
        v86 += (unsigned long)((unsigned char)v6 & 1);
        v92 += (unsigned long)((unsigned char)(v6 >> 0x20) & 1);
        v91 = -(((char *)v28)[5] == '\n');
        v83 += (unsigned long)((unsigned char)v5 & 1);
        v85 += (unsigned long)((unsigned char)(v5 >> 0x20) & 1);
        v79 += (unsigned long)(-(((char *)v28)[-0xe] == '\n') & 1);
        v81 += (unsigned long)(-(((char *)v28)[-0xd] == '\n') & 1);
        v56 += (unsigned long)(-(*(char *)&v28[-2] == '\n') & 1);
        v68 += (unsigned long)(-(((char *)v28)[-0xf] == '\n') & 1);
        v113 += (unsigned long)(-(((char *)v28)[0xe] == '\n') & 1);
        v114 += (unsigned long)(-(((char *)v28)[0xf] == '\n') & 1);
        v4 = (undefined6)CONCAT14(v91,(unsigned int)CONCAT12(v91,(unsigned short)(unsigned char)-(((char *)v28)[4] == '\n'))) & 0xffff0000ffff;
        v107 += (unsigned long)(-(((char *)v28)[0xc] == '\n') & 1);
        v108 += (unsigned long)(-(((char *)v28)[0xd] == '\n') & 1);
        v109 += (unsigned long)(-(((char *)v28)[10] == '\n') & 1);
        v110 += (unsigned long)(-(((char *)v28)[0xb] == '\n') & 1);
        v111 += (unsigned long)(-(((char *)v28)[6] == '\n') & 1);
        v112 += (unsigned long)(-(((char *)v28)[7] == '\n') & 1);
        v101 += (unsigned long)(-(*(char *)&v28[1] == '\n') & 1);
        v102 += (unsigned long)(-(((char *)v28)[9] == '\n') & 1);
        v105 += (unsigned long)((unsigned char)v4 & 1);
        v106 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
        v30 += (unsigned long)(-(((char *)v28)[2] == '\n') & 1);
        v51 += (unsigned long)(-(((char *)v28)[3] == '\n') & 1);
        v97 += (unsigned long)(-(*(char *)v28 == '\n') & 1);
        v98 += (unsigned long)(-(((char *)v28)[1] == '\n') & 1);
        v28 = &v28[4];
        v23 -= 0x20;
      } while (v23);
      v30 = v97 + v56 + v101 + v86 + v105 + v83 + v107 + v93 + v30 + v79 + v109 + v95 + v111 + v99 + v113 + v103 + v98 + v68 + v102 + v92 + v106 + v85 + v108 + v94 + v51 + v81 + v110 + v96 + v112 + v100 + v114 + v104;
      if (v34 == v36) goto label_1060536d8;
      if (!((unsigned long)v34 & 0x18)) goto label_106053a48;
    }
    else {
      v36 = NULL;
      v30 = 0;
    }
    v42 = (char *)((unsigned long)v34 & 0xfffffffffffffff8);
    v28 = (unsigned long *)((long)v40 + (long)v42);
    v56 = 0;
    v68 = 0;
    v79 = 0;
    v51 = v36 - v42;
    v81 = 0;
    v83 = 0;
    v85 = 0;
    v86 = 0;
    v36 = (char *)((long)v40 + (long)v36);
    do {
      v25 = &v36[8];
      v45 = *(unsigned long *)v36;
      v91 = -((char)((unsigned long)v45 >> 8) == '\n');
      v4 = (undefined6)CONCAT14(v91,(unsigned int)CONCAT12(v91,(unsigned short)(unsigned char)-((char)v45 == '\n'))) & 0xffff0000ffff;
      v85 += (unsigned long)(-((char)((unsigned long)v45 >> 0x30) == '\n') & 1);
      v86 += (unsigned long)(-((char)((unsigned long)v45 >> 0x38) == '\n') & 1);
      v56 += (unsigned long)(-((char)((unsigned long)v45 >> 0x20) == '\n') & 1);
      v68 += (unsigned long)(-((char)((unsigned long)v45 >> 0x28) == '\n') & 1);
      v81 += (unsigned long)(-((char)((unsigned long)v45 >> 0x10) == '\n') & 1);
      v83 += (unsigned long)(-((char)((unsigned long)v45 >> 0x18) == '\n') & 1);
      v30 += (unsigned long)((unsigned char)v4 & 1);
      v79 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
      v51 += 8;
      v36 = v25;
    } while (v51);
    v30 = v30 + v56 + v81 + v85 + v79 + v68 + v83 + v86;
    if (v34 == v42) goto label_1060536d8;
  }
  else {
    v30 = 0;
    v28 = v40;
  }
label_1060536c4:
  do {
    v40 = (unsigned long *)((long)v28 + 1);
    if (*(char *)v28 == '\n')
      v30 += 1;
    v28 = v40;
  } while (v40 != v44);
label_1060536d8:
  v23 = v30 + v29 + a3;
  v28 = a0;
  if ((long)v23 < 0) goto label_1060530ec;
label_1060536e4:
  if (v23) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v45 = 1;
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v23,1);
    if (!v41) goto label_1060530f0;
  }
  else {
    v41 = 1;
  }
  v35 = 0;
  v46 = 0;
  a0 = v28;
  v16 = v23;
  v115 = v41;
label_106053758:
  v116 = v35;
  if (v46) {
    v46 = 0;
    v23 = 2;
    v44 = a2;
    a0 = (unsigned long *)0x1092136ce;
    if (v16 - v35 < 2) goto label_1060539b8;
    v23 = 2;
label_10605373c:
    memcpy((void *)(v41 + v35),a0,v23);
    a2 = v44;
  }
  else {
    if (!a3) {
      *v28 = v16;
      v28[1] = v115;
      v28[2] = v35;
      return;
    }
    v44 = a2; // branch-flip
    v23 = a3;
    if (0x10 <= a3) {
      v47 = CONCAT11(-(((char *)a2)[1] == '\n'),-(*(char *)a2 == '\n'));
      v49 = CONCAT13(-(((char *)a2)[3] == '\n'),CONCAT12(-(((char *)a2)[2] == '\n'),v47));
      v50 = CONCAT15(-(((char *)a2)[5] == '\n'),CONCAT14(-(((char *)a2)[4] == '\n'),v49));
      *(unsigned long *)v52 = CONCAT17(-(((char *)a2)[7] == '\n'),CONCAT16(-(((char *)a2)[6] == '\n'),v50));
      v52[8] = -(*(char *)&a2[1] == '\n');
      v52[9] = -(((char *)a2)[9] == '\n');
      v52[10] = -(((char *)a2)[10] == '\n');
      v52[0xb] = -(((char *)a2)[0xb] == '\n');
      v52[0xc] = -(((char *)a2)[0xc] == '\n');
      v52[0xd] = -(((char *)a2)[0xd] == '\n');
      v52[0xe] = -(((char *)a2)[0xe] == '\n');
      v52[0xf] = -(((char *)a2)[0xf] == '\n');
      v71 = CONCAT11(v52[9],v52[8]);
      v57 = CONCAT11(v52[0xb],v52[10]);
      v48 = CONCAT11(v52[0xd],v52[0xc]);
      v23 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v52,0xe) >> 4),CONCAT16((char)(v48 >> 4),CONCAT15((char)(v57 >> 4),CONCAT14((char)(v71 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v52 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v50 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v49 >> 0x14),(char)(v47 >> 4)))))))) & 0x8888888888888888;
      if (!v23) {
        v36 = &((char *)a2)[a3];
        v29 = 0x10 - ((unsigned long)a2 & 0xf);
        v34 = &((char *)a2)[v29];
        if ((0x40 <= a3) && (v29 <= (long)(a3 - 0x40))) {
          v42 = &((char *)a2)[0x20 - ((unsigned long)a2 & 0xf)];
          do {
            v34 = v42;
            v71 = CONCAT11(-(v34[-0xf] == '\n'),-(v34[-0x10] == '\n'));
            v72 = CONCAT13(-(v34[-0xd] == '\n'),CONCAT12(-(v34[-0xe] == '\n'),v71));
            v73 = CONCAT15(-(v34[-0xb] == '\n'),CONCAT14(-(v34[-0xc] == '\n'),v72));
            *(unsigned long *)v75 = CONCAT17(-(v34[-9] == '\n'),CONCAT16(-(v34[-10] == '\n'),v73));
            v75[8] = -(v34[-8] == '\n');
            v75[9] = -(v34[-7] == '\n');
            v75[10] = -(v34[-6] == '\n');
            v75[0xb] = -(v34[-5] == '\n');
            v75[0xc] = -(v34[-4] == '\n');
            v75[0xd] = -(v34[-3] == '\n');
            v75[0xe] = -(v34[-2] == '\n');
            v75[0xf] = -(v34[-1] == '\n');
            v57 = CONCAT11(-(v34[0x11] == '\n'),-(v34[0x10] == '\n'));
            v58 = CONCAT13(-(v34[0x13] == '\n'),CONCAT12(-(v34[0x12] == '\n'),v57));
            v59 = CONCAT15(-(v34[0x15] == '\n'),CONCAT14(-(v34[0x14] == '\n'),v58));
            *(unsigned long *)v61 = CONCAT17(-(v34[0x17] == '\n'),CONCAT16(-(v34[0x16] == '\n'),v59));
            v61[8] = -(v34[0x18] == '\n');
            v61[9] = -(v34[0x19] == '\n');
            v61[10] = -(v34[0x1a] == '\n');
            v61[0xb] = -(v34[0x1b] == '\n');
            v61[0xc] = -(v34[0x1c] == '\n');
            v61[0xd] = -(v34[0x1d] == '\n');
            v61[0xe] = -(v34[0x1e] == '\n');
            v61[0xf] = -(v34[0x1f] == '\n');
            v48 = CONCAT11(-(v34[0x21] == '\n'),-(v34[0x20] == '\n'));
            v49 = CONCAT13(-(v34[0x23] == '\n'),CONCAT12(-(v34[0x22] == '\n'),v48));
            v50 = CONCAT15(-(v34[0x25] == '\n'),CONCAT14(-(v34[0x24] == '\n'),v49));
            *(unsigned long *)v53 = CONCAT17(-(v34[0x27] == '\n'),CONCAT16(-(v34[0x26] == '\n'),v50));
            v53[8] = -(v34[0x28] == '\n');
            v53[9] = -(v34[0x29] == '\n');
            v53[10] = -(v34[0x2a] == '\n');
            v53[0xb] = -(v34[0x2b] == '\n');
            v53[0xc] = -(v34[0x2c] == '\n');
            v53[0xd] = -(v34[0x2d] == '\n');
            v53[0xe] = -(v34[0x2e] == '\n');
            v53[0xf] = -(v34[0x2f] == '\n');
            v77[0] = -(*v34 == '\n') | -(v34[-0x10] == '\n') | -(v34[0x10] == '\n') | -(v34[0x20] == '\n');
            v77[1] = -(v34[1] == '\n') | -(v34[-0xf] == '\n') | -(v34[0x11] == '\n') | -(v34[0x21] == '\n');
            v77[2] = -(v34[2] == '\n') | -(v34[-0xe] == '\n') | -(v34[0x12] == '\n') | -(v34[0x22] == '\n');
            v77[3] = -(v34[3] == '\n') | -(v34[-0xd] == '\n') | -(v34[0x13] == '\n') | -(v34[0x23] == '\n');
            v77[4] = -(v34[4] == '\n') | -(v34[-0xc] == '\n') | -(v34[0x14] == '\n') | -(v34[0x24] == '\n');
            v77[5] = -(v34[5] == '\n') | -(v34[-0xb] == '\n') | -(v34[0x15] == '\n') | -(v34[0x25] == '\n');
            v77[6] = -(v34[6] == '\n') | -(v34[-10] == '\n') | -(v34[0x16] == '\n') | -(v34[0x26] == '\n');
            v77[7] = -(v34[7] == '\n') | -(v34[-9] == '\n') | -(v34[0x17] == '\n') | -(v34[0x27] == '\n');
            v77[8] = -(v34[8] == '\n') | v75[8] | v61[8] | v53[8];
            v77[9] = -(v34[9] == '\n') | v75[9] | v61[9] | v53[9];
            v77[10] = -(v34[10] == '\n') | v75[10] | v61[10] | v53[10];
            v77[0xb] = -(v34[0xb] == '\n') | v75[0xb] | v61[0xb] | v53[0xb];
            v77[0xc] = -(v34[0xc] == '\n') | v75[0xc] | v61[0xc] | v53[0xc];
            v77[0xd] = -(v34[0xd] == '\n') | v75[0xd] | v61[0xd] | v53[0xd];
            v77[0xe] = -(v34[0xe] == '\n') | v75[0xe] | v61[0xe] | v53[0xe];
            v77[0xf] = -(v34[0xf] == '\n') | v75[0xf] | v61[0xf] | v53[0xf];
            if (SUB168(NEON_umaxp(*(unsigned __int128 *)v77,*(unsigned __int128 *)v77,1),0)) {
              v8 = CONCAT11(v75[9],v75[8]);
              v7 = CONCAT11(v75[0xb],v75[10]);
              v47 = CONCAT11(v75[0xd],v75[0xc]);
              v23 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v75,0xe) >> 4),CONCAT16((char)(v47 >> 4),CONCAT15((char)(v7 >> 4),CONCAT14((char)(v8 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v75 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v73 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v72 >> 0x14),(char)(v71 >> 4)))))))) & 0x8888888888888888;
              if (v23) {
                v23 >>= 3;
                v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
                v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
                v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
                v44 = (unsigned long *)&v34[((unsigned long)LZCOUNT(v23 >> 0x20 | v23 << 0x20) >> 2) - 0x10];
                goto label_1060537f4;
              }
              v23 = CONCAT17((char)(CONCAT11(-(v34[0xf] == '\n'),-(v34[0xe] == '\n')) >> 4),CONCAT16((char)(CONCAT11(-(v34[0xd] == '\n'),-(v34[0xc] == '\n')) >> 4),CONCAT15((char)(CONCAT11(-(v34[0xb] == '\n'),-(v34[10] == '\n')) >> 4),CONCAT14((char)(CONCAT11(-(v34[9] == '\n'),-(v34[8] == '\n')) >> 4),CONCAT13((char)(CONCAT11(-(v34[7] == '\n'),-(v34[6] == '\n')) >> 4),CONCAT12((char)(CONCAT11(-(v34[5] == '\n'),-(v34[4] == '\n')) >> 4),CONCAT11((char)(CONCAT11(-(v34[3] == '\n'),-(v34[2] == '\n')) >> 4),(char)(CONCAT11(-(v34[1] == '\n'),-(*v34 == '\n')) >> 4)))))))) & 0x8888888888888888;
              if (v23) {
                v23 >>= 3;
                v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
                v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
                v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
                v23 = v23 >> 0x20 | v23 << 0x20;
                goto label_106053958;
              }
              v7 = CONCAT11(v61[9],v61[8]);
              v47 = CONCAT11(v61[0xb],v61[10]);
              v71 = CONCAT11(v61[0xd],v61[0xc]);
              v23 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v61,0xe) >> 4),CONCAT16((char)(v71 >> 4),CONCAT15((char)(v47 >> 4),CONCAT14((char)(v7 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v61 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v59 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v58 >> 0x14),(char)(v57 >> 4)))))))) & 0x8888888888888888;
              if (v23) { // branch-flip
                v23 >>= 3;
                v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
                v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
                v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
                v44 = (unsigned long *)&v34[((unsigned long)LZCOUNT(v23 >> 0x20 | v23 << 0x20) >> 2) + 0x10];
              }
              else {
                v47 = CONCAT11(v53[9],v53[8]);
                v71 = CONCAT11(v53[0xb],v53[10]);
                v57 = CONCAT11(v53[0xd],v53[0xc]);
                v23 = (CONCAT17((char)(SUB162(*(unsigned __int128 *)v53,0xe) >> 4),CONCAT16((char)(v57 >> 4),CONCAT15((char)(v71 >> 4),CONCAT14((char)(v47 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v53 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v50 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v49 >> 0x14),(char)(v48 >> 4)))))))) & 0x8888888888888888) >> 3;
                v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
                v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
                v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
                v44 = (unsigned long *)&v34[((unsigned long)LZCOUNT(v23 >> 0x20 | v23 << 0x20) >> 2) + 0x20];
              }
              goto label_1060537f4;
            }
            v42 = &v34[0x40];
          } while (&v34[0x30] <= &v36[-0x40]);
          v34 = &v34[0x30];
        }
        if (v34 <= &v36[-0x10]) {
label_1060538bc:
          v47 = CONCAT11(-(v34[1] == '\n'),-(*v34 == '\n'));
          v49 = CONCAT13(-(v34[3] == '\n'),CONCAT12(-(v34[2] == '\n'),v47));
          v50 = CONCAT15(-(v34[5] == '\n'),CONCAT14(-(v34[4] == '\n'),v49));
          *(unsigned long *)v54 = CONCAT17(-(v34[7] == '\n'),CONCAT16(-(v34[6] == '\n'),v50));
          v54[8] = -(v34[8] == '\n');
          v54[9] = -(v34[9] == '\n');
          v54[10] = -(v34[10] == '\n');
          v54[0xb] = -(v34[0xb] == '\n');
          v54[0xc] = -(v34[0xc] == '\n');
          v54[0xd] = -(v34[0xd] == '\n');
          v54[0xe] = -(v34[0xe] == '\n');
          v54[0xf] = -(v34[0xf] == '\n');
          v71 = CONCAT11(v54[9],v54[8]);
          v57 = CONCAT11(v54[0xb],v54[10]);
          v48 = CONCAT11(v54[0xd],v54[0xc]);
          v23 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v54,0xe) >> 4),CONCAT16((char)(v48 >> 4),CONCAT15((char)(v57 >> 4),CONCAT14((char)(v71 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v54 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v50 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v49 >> 0x14),(char)(v47 >> 4)))))))) & 0x8888888888888888;
          if (!v23) goto label_1060538d8;
          v23 >>= 3;
          v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
          v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
          v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
          v23 = v23 >> 0x20 | v23 << 0x20;
label_106053958:
          v44 = (unsigned long *)&v34[(unsigned long)LZCOUNT(v23) >> 2];
          goto label_1060537f4;
        }
label_1060538e4:
        if (v34 < v36) {
          v47 = CONCAT11(-(v36[-0xf] == '\n'),-(v36[-0x10] == '\n'));
          v49 = CONCAT13(-(v36[-0xd] == '\n'),CONCAT12(-(v36[-0xe] == '\n'),v47));
          v50 = CONCAT15(-(v36[-0xb] == '\n'),CONCAT14(-(v36[-0xc] == '\n'),v49));
          *(unsigned long *)v55 = CONCAT17(-(v36[-9] == '\n'),CONCAT16(-(v36[-10] == '\n'),v50));
          v55[8] = -(v36[-8] == '\n');
          v55[9] = -(v36[-7] == '\n');
          v55[10] = -(v36[-6] == '\n');
          v55[0xb] = -(v36[-5] == '\n');
          v55[0xc] = -(v36[-4] == '\n');
          v55[0xd] = -(v36[-3] == '\n');
          v55[0xe] = -(v36[-2] == '\n');
          v55[0xf] = -(v36[-1] == '\n');
          v71 = CONCAT11(v55[9],v55[8]);
          v57 = CONCAT11(v55[0xb],v55[10]);
          v48 = CONCAT11(v55[0xd],v55[0xc]);
          v23 = CONCAT17((char)(SUB162(*(unsigned __int128 *)v55,0xe) >> 4),CONCAT16((char)(v48 >> 4),CONCAT15((char)(v57 >> 4),CONCAT14((char)(v71 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v55 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v50 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v49 >> 0x14),(char)(v47 >> 4)))))))) & 0x8888888888888888;
          if (v23) {
            v23 >>= 3;
            v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
            v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
            v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
            v44 = (unsigned long *)&(&v36[-0x10])[(unsigned long)LZCOUNT(v23 >> 0x20 | v23 << 0x20) >> 2];
            goto label_1060537f4;
          }
        }
        goto label_1060537bc;
      }
      v23 >>= 3;
      v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
      v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
      v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
      v44 = (unsigned long *)((long)a2 + ((unsigned long)LZCOUNT(v23 >> 0x20 | v23 << 0x20) >> 2));
label_1060537f4:
      v23 = (long)v44 - (long)a2;
      if (a3 < v23) goto label_106053a14;
      v29 = v23 + 1;
      if (a3 <= v23) goto label_106053a34;
      a3 -= v29;
      v44 = (unsigned long *)((long)a2 + v29);
      v46 = 1;
    }
    else {
      do {
        if (*(char *)v44 == '\n') goto label_1060537f4;
        v44 = (unsigned long *)((long)v44 + 1);
        v23 -= 1;
      } while (v23);
label_1060537bc:
      v46 = 0;
      v44 = (unsigned long *)0x1;
      v23 = a3;
      a3 = 0;
    }
    if (v16 - v35 < v23) {
      a0 = a2;
label_1060539b8:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v16,v35,v23,1,1);
      v35 = v116;
      v41 = v115;
      goto label_10605373c;
    }
    if (v23) {
      a0 = a2;
      goto label_10605373c;
    }
    v23 = 0;
    a2 = v44;
  }
  v35 += v23;
  goto label_106053758;
label_1060538d8:
  v34 = &v34[0x10];
  if (&v36[-0x10] < v34) goto label_1060538e4;
  goto label_1060538bc;
label_106053a14:
  a2 = SUB168(__RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v23,a3,s_109942888),8);
  v44 = v21;
  v40 = v26;
  v29 = v31;
  v35 = v37;
label_106053a2c:
  v28 = (unsigned long *)((long)a2 + v35);
  goto label_10605335c;
label_106053a34:
  a2 = SUB168(__RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v29,a3,a3,s_109942870),8);
  v44 = v22;
  v40 = v27;
  v29 = v32;
  v36 = v38;
  v30 = v43;
label_106053a48:
  v28 = (unsigned long *)((long)v40 + (long)v36);
  goto label_1060536c4;
}
