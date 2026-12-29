// Generated c pseudocode; not original source.
// Address: 0x106297e4c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag27common_ancestor_since_epoch(unsigned long *a0,unsigned long *a1,unsigned long *a2,unsigned long a3,void *a4,unsigned long a5)
{
  long v1; // x24
  long *v2; // x11
  unsigned long v3; // x13
  char v4; // stack - 0x28c | w25 | w8
  unsigned char v5; // tmp
  unsigned int *v6; // x11 | x9
  char v7 [16]; // q0 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x170 | stack - 0x1b0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0xe0
  char v8 [16]; // q0 | stack - 0x167 | stack - 0x168 | stack - 0x170 | stack - 0xd0
  char v9 [16]; // q0 | stack - 0x137 | stack - 0x138 | stack - 0xc0
  char v10 [16]; // q0 | stack - 0x137 | stack - 0x138 | stack - 0x13c | stack - 0x140 | stack - 0xd8
  char v11 [16]; // d0 | d1 | q0 | q1 | stack - 0x127 | stack - 0x128 | stack - 0x130 | stack - 0x188 | stack - 0xb0 | x19
  char v12 [16]; // d1 | q0 | q1 | stack - 0x110 | stack - 0xa8 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0
  char v13 [16]; // q0 | q1 | stack - 0x1c8 | stack - 0xc8 | stack - 0xc9 | stack - 0xcf | stack - 0xd0
  long *v14; // x9
  char v15 [16]; // stack - 0x118
  bool v16; // tmp
  unsigned long v17; // d0 | stack - 0x140 | stack - 0x1a0 | stack - 0x1e0 | stack - 0xd8 | stack - 0xe0 | x10 | x25 | x26 | x8 | x9
  long v18; // d0 | ram 0x109948800 | stack - 0x250 | x9
  unsigned int v19; // stack - 0x140 | stack - 0xd8 | w8
  long v20; // stack - 0x268 | x8
  char v21 [8]; // stack - 0x1e8
  char v22 [16]; // d0 | q0 | stack - 0x100 | stack - 0x120 | stack - 0x178 | stack - 0xb8 | x10 | x28 | x8 | x9
  unsigned char v23; // stack - 0x138 | stack - 0x160 | stack - 0xd0 | w26
  unsigned char v24; // stack - 0x168 | stack - 0x198 | stack - 0xc0 | w10 | w20 | w9
  unsigned long v25; // d0 | stack - 0x1c0 | stack - 0x1e0 | x8
  char v26 [16]; // q0 | stack - 0x200 | stack - 0x210
  unsigned long *v27; // stack - 0x228 | stack - 0x270 | x8
  undefined6 v28; // stack - 0x197
  unsigned long v29; // d0 | stack - 0x170 | stack - 0x1a0 | x10 | x19
  char v30 [16]; // q0 | stack - 0x100 | stack - 0x120 | stack - 0xb8 | stack - 0xbf | stack - 0xc0 | stack - 0xf8
  unsigned char v31; // stack - 0x168 | stack - 0x198 | w20 | w9
  bool v32; // tmpzr | w11 | zr
  int v33; // w0 | w8
  void *v34; // stack - 0x140 | x0 | x26
  unsigned int v35; // stack - 0x140 | stack - 0xd8 | w8 | w9
  unsigned long *v36; // x20 | x8
  long v37; // d0 | stack - 0x230 | x1 | x11 | x15 | x26 | x8
  unsigned long *v38; // stack - 0x218 | stack - 0x228 | stack - 0x270 | x1 | x20 | x21 | x23 | x24 | x26 | x8 | x9
  unsigned long *v39; // x8
  unsigned char v40; // b0 | d0 | h0 | s0 | stack - 0x138 | stack - 0x168 | stack - 0x198 | stack - 0xd0 | w12 | w20 | w26 | w9
  unsigned long v41; // d0 | x14
  unsigned long v42; // d0 | x15 | x16
  unsigned int v43; // stack - 0x290 | w19
  unsigned long *v44; // stack - 0x218 | x11 | x19 | x20 | x25 | x28 | x8 | x9
  unsigned long v45; // stack - 0x120 | stack - 0x278 | stack - 0xa0 | stack - 0xb8 | x10 | x19 | x2 | x23 | x25 | x8 | x9
  unsigned long *v46; // x1 | x20 | x23 | x8 | x9
  unsigned long v47; // stack - 0x120 | stack - 0x140 | stack - 0x178 | stack - 0xd8 | stack - 0xe0 | x10 | x14 | x16 | x20 | x21 | x26 | x28 | x8 | x9
  long v48; // x21 | x24 | x26 | x8
  unsigned long v49; // d0 | stack - 0x170 | stack - 0x1a0 | x10 | x12 | x14 | x19 | x22 | x9
  unsigned long *v50; // stack - 0x218 | stack - 0x280 | x0 | x24 | x28
  unsigned long v51; // stack - 0x140 | stack - 0x178 | stack - 0xd8 | stack - 0xe0 | x10 | x13 | x15 | x2 | x20 | x25 | x8 | x9
  unsigned long v52; // d0 | stack - 0x140 | stack - 0x167 | x0 | x8
  long v53; // d0 | stack - 0x220 | x15 | x17 | x25 | x8
  char v54; // h0
  char v55; // s0
  char v56; // s0
  char v57; // d0
  char v58; // d0
  char v59; // d0
  char v60; // d0
  unsigned long v61; // q0 | stack - 0xd8
  char v62 [16]; // d1 | q1
  char v63 [16]; // d1 | q1
  unsigned long v64; // d1 | stack - 0xd0
  unsigned long v65; // stack - 0x260
  unsigned long v66; // stack - 0x258
  unsigned long v67; // q0 | ram 0x109948808 | stack - 0x248 | x10 | x9
  char v68 [16]; // q1 | ram 0x109948810 | stack - 0x240 | x8
  long v69; // stack - 0x230 | x10 | x8
  long v70; // stack - 0x220 | x25 | x8
  unsigned long *v71; // stack - 0x218 | x19 | x24 | x26 | x8 | x9
  char v72 [16]; // q0 | stack - 0x200 | stack - 0x210
  unsigned long v73; // stack - 0x1f0
  unsigned char v74; // stack - 0x1b8 | stack - 0x1d8 | w11 | w8
  undefined7 v75; // stack - 0x1b7 | stack - 0x1d7
  unsigned long v76; // d1 | stack - 0x1d0 | stack - 0xd0
  long v77; // q1 | stack - 0x1c8
  unsigned long v78; // stack - 0x1c0 | stack - 0x1e0 | x8
  unsigned char v79; // stack - 0x1b8 | stack - 0x1d8 | w11 | w8
  undefined7 v80; // stack - 0x1b7 | stack - 0x1d7
  char v81; // stack - 0x1b0
  unsigned long v82; // stack - 0x1af | x0 | x10 | x12
  unsigned int v83; // stack - 0x1a7 | w2
  undefined3 v84; // stack - 0x1a3
  unsigned long v85; // d0 | stack - 0x170 | stack - 0x1a0 | stack - 0xe0 | x10 | x19
  unsigned char v86; // stack - 0x128 | stack - 0x191 | stack - 0xd1
  undefined7 v87; // stack - 0x127 | stack - 0x190
  char v88; // stack - 0x189
  unsigned long v89; // q1 | stack - 0x158 | stack - 0x188 | x9
  unsigned long v90; // stack - 0x178 | x20 | x8 | x9
  undefined7 v91; // stack - 0x167
  unsigned char v92; // stack - 0x160 | w8
  undefined7 v93; // stack - 0x15f
  char v94; // stack - 0x158
  undefined7 v95; // stack - 0x157
  unsigned long v96; // q1 | stack - 0x128 | stack - 0x150
  unsigned int v97; // stack - 0x13c
  undefined7 v98; // stack - 0x137 | stack - 0x15f
  long v99; // d0 | d1 | q0 | stack - 0x130 | stack - 0x198 | stack - 0x88 | stack - 0xc8
  unsigned char v100; // stack - 0x128 | stack - 0x191 | stack - 0xd1
  undefined7 v101; // stack - 0x127 | stack - 0x190
  unsigned long v102; // d1 | stack - 0xb0 | stack - 0xf0
  unsigned long v103; // q1 | stack - 0xa8 | stack - 0xe8
  unsigned int v104; // stack - 0x140 | stack - 0xd8 | w8
  char v105; // stack - 0x13d | stack - 0xd4
  unsigned short v106; // stack - 0xd3
  unsigned char v107; // stack - 0x128 | stack - 0x191 | stack - 0xd1
  unsigned char v108; // stack - 0x138 | stack - 0xd0 | w26
  undefined6 v109; // stack - 0xcf
  char v110; // stack - 0xc9
  long v111; // q0 | q1 | stack - 0x198 | stack - 0x1c8 | stack - 0xc8
  unsigned char v112; // stack - 0x160 | stack - 0x191 | stack - 0xc0
  undefined7 v113; // stack - 0x15f | stack - 0x190 | stack - 0xbf
  unsigned long v114; // q0 | stack - 0xb8 | stack - 0xf8 | x12 | x8 | x9
  unsigned long v115; // stack - 0x120 | stack - 0xa0 | x25 | x8 | x9
  unsigned long v116; // d0 | stack - 0x138 | stack - 0x1a0 | stack - 0x90
  long v117; // q0 | stack - 0x198 | stack - 0x88 | stack - 0xc8
  unsigned long v118; // stack - 0x128 | stack - 0x80 | x10
  
  v45 = 0xffffffffffffffff;
  if (a3 != 0x40)
    v45 = ~(-1L << (a3 & 0x3f));
  v4 = ((char *)a4)[8];
  v43 = (unsigned int)a5;
  if (v4 != '\x02') { // branch-flip
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag13epoch_version(&v17,a1,a4,a5);
    v52 = CONCAT17(v107,CONCAT25(v106,CONCAT14(v105,v104)));
    if (v17 == 2) {
      *a0 = 1;
      a0[1] = v52;
      return;
    }
    v50 = a1;
    if (v17 != 1) // branch-flip
      v32 = 0;
    else {
      a5 = *(unsigned long *)v11;
      if (2 <= v114)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v114 << 5,8);
      v32 = a5 != 0xffffffffffffffff;
    }
  }
  else {
    v32 = 0;
  }
  v18 = dat_109948800;
  v67 = dat_109948808;
  memcpy(&v68,&dat_109948810,0x10);
  v20 = 0;
  v65 = 8;
  v66 = 0;
  v69 = 0;
  v27 = NULL;
  v70 = 8;
  v71 = NULL;
  v73 = 0;
  *(unsigned __int128 *)v26 = ZEXT816(0);
  memcpy(&v72,&v26,0x10);
  if (a3) {
    v49 = 0;
    v50 = &a2[a3 * 5];
    do {
      v51 = a2[1];
      v38 = (unsigned long *)*a2;
      if (a2[4] <= 1) {
        v51 = a2[4];
        v38 = a2;
      }
      if (v51) {
        v47 = 1L << (v49 & 0x3f);
        v44 = &v38[v51 * 4];
label_106297fa8:
        v46 = v38;
        if (v32) {
          while( true ) {
            v36 = &v38[4];
            v51 = *v38;
            if (a5 < v51) {
              v40 = *(unsigned char *)&v46[1];
              *(unsigned __int128 *)v7 = *(char (*)[16])((long)v46 + 9);
              v109 = (undefined6)(v46[3] >> 0x10);
              v108 = v46[3] >> 8;
              v107 = SUB161(*(unsigned __int128 *)v7,0xf);
              v106 = SUB162(*(unsigned __int128 *)v7,0xd);
              v105 = SUB161(*(unsigned __int128 *)v7,0xc);
              v104 = SUB164(*(unsigned __int128 *)v7,8);
              v17 = SUB168(*(unsigned __int128 *)v7,0);
              if (v40 != 2) goto label_106297fe8;
            }
            v38 = v36;
            v46 = v36;
            if (v36 == v44) goto label_106297f74;
          }
        }
        while( true ) {
          v38 = &v46[4];
          v51 = *v46;
          v40 = *(unsigned char *)&v46[1];
          *(unsigned __int128 *)v7 = *(char (*)[16])((long)v46 + 9);
          v109 = (undefined6)(v46[3] >> 0x10);
          v108 = v46[3] >> 8;
          v107 = SUB161(*(unsigned __int128 *)v7,0xf);
          v106 = SUB162(*(unsigned __int128 *)v7,0xd);
          v105 = SUB161(*(unsigned __int128 *)v7,0xc);
          v104 = SUB164(*(unsigned __int128 *)v7,8);
          v17 = SUB168(*(unsigned __int128 *)v7,0);
          if (v40 != 2) break;
          v46 = v38;
          if (v38 == v44) goto label_106297f74;
        }
        goto label_106297fec;
      }
label_106297f74:
      a2 = &a2[5];
      v49 += 1;
    } while (a2 != v50);
  }
  __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTyNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEE3popB1h_(v21,&v20);
  if (v74 != 2) {
label_1062982ac:
    *(unsigned long *)&v7[8] = v77;
    *(unsigned long *)v7 = v76;
    v80 = v75;
    v79 = v74;
    v78 = v25;
    v84 = (undefined3)((unsigned long)v77 >> 0x28);
    v83 = (unsigned long)v77 >> 8;
    v82 = SUB168(*(unsigned __int128 *)v7,1);
    v81 = (char)v76;
    if (!*(unsigned long *)&v68[8]) {
label_106298874:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("no entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x16,0x10994bc60);
      goto label_10629888c;
    }
    v49 = (unsigned long)v74 ^ (v25 * 0x517cc1b727220a95 >> 0x3b | v25 * 0x2f9836e4e44152a0);
    if (v74 != 1) { // branch-flip
      v49 = (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0) ^ 0x14;
      v49 = CONCAT17(v81,v75) ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0);
      v49 = v82 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0);
      v49 = ((unsigned long)v83 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v40 = v49 >> 0x39;
      v52 = CONCAT17(v40,CONCAT16(v40,CONCAT15(v40,CONCAT14(v40,CONCAT13(v40,CONCAT12(v40,CONCAT11(v40,v40)))))));
      if (v74 & 1) goto label_1062983fc;
      v37 = 0;
      v49 &= v67;
      *(unsigned long *)v62 = *(unsigned long *)(v18 + v49);
      *(unsigned long *)&v62[8] = 0;
      v51 = CONCAT17(-((unsigned char)(*(unsigned long *)v62 >> 0x38) == v40),CONCAT16(-((unsigned char)(*(unsigned long *)v62 >> 0x30) == v40),CONCAT15(-((unsigned char)(*(unsigned long *)v62 >> 0x28) == v40),CONCAT14(-((unsigned char)(*(unsigned long *)v62 >> 0x20) == v40),CONCAT13(-((unsigned char)(*(unsigned long *)v62 >> 0x18) == v40),CONCAT12(-((unsigned char)(*(unsigned long *)v62 >> 0x10) == v40),CONCAT11(-((unsigned char)(*(unsigned long *)v62 >> 8) == v40),-((unsigned char)*(unsigned long *)v62 == v40)))))))) & 0x8080808080808080;
label_10629831c:
      if (!v51) {
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v62,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v62,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v62,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v62,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v62,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v62,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v62,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v62,0) == '\xff')))))))),1) & 1)) {
          v37 += 8;
          v49 = v49 + v37 & v67;
          *(unsigned long *)v62 = *(unsigned long *)(v18 + v49);
          *(unsigned long *)&v62[8] = 0;
          v51 = CONCAT17(-((unsigned char)(*(unsigned long *)v62 >> 0x38) == v40),CONCAT16(-((unsigned char)(*(unsigned long *)v62 >> 0x30) == v40),CONCAT15(-((unsigned char)(*(unsigned long *)v62 >> 0x28) == v40),CONCAT14(-((unsigned char)(*(unsigned long *)v62 >> 0x20) == v40),CONCAT13(-((unsigned char)(*(unsigned long *)v62 >> 0x18) == v40),CONCAT12(-((unsigned char)(*(unsigned long *)v62 >> 0x10) == v40),CONCAT11(-((unsigned char)(*(unsigned long *)v62 >> 8) == v40),-((unsigned char)*(unsigned long *)v62 == v40)))))))) & 0x8080808080808080;
          goto label_10629831c;
        }
        goto label_106298874;
      }
      v47 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
      v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
      v47 = v49 + ((unsigned long)LZCOUNT(v47 >> 0x20 | v47 << 0x20) >> 3) & v67;
      v53 = v18 + v47 * -0x28;
      if (((v25 != *(unsigned long *)(v53 + -0x28)) || (*(unsigned char *)(v53 + -0x20) & 1)) || ((CONCAT17(v81,v75) != *(long *)(v53 + -0x1f) || v82 != *(unsigned long *)(v53 + -0x17)) || v83 != *(unsigned int *)(v53 + -0xf))) {
        v51 = v51 - 1 & v51;
        goto label_10629831c;
      }
    }
    else {
      v49 = CONCAT17(v81,v75) ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0);
      v49 = (v82 ^ (v49 * 0x517cc1b727220a95 >> 0x3b | v49 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v40 = v49 >> 0x39;
      v52 = CONCAT17(v40,CONCAT16(v40,CONCAT15(v40,CONCAT14(v40,CONCAT13(v40,CONCAT12(v40,CONCAT11(v40,v40)))))));
label_1062983fc:
      v37 = 0;
      v49 &= v67;
      *(unsigned long *)v63 = *(unsigned long *)(v18 + v49);
      *(unsigned long *)&v63[8] = 0;
      v54 = (unsigned long)v52 >> 8;
      v55 = (unsigned long)v52 >> 0x10;
      v56 = (unsigned long)v52 >> 0x18;
      v57 = (unsigned long)v52 >> 0x20;
      v58 = (unsigned long)v52 >> 0x28;
      v59 = (unsigned long)v52 >> 0x30;
      v60 = (unsigned long)v52 >> 0x38;
      v51 = CONCAT17(-((char)(*(unsigned long *)v63 >> 0x38) == v60),CONCAT16(-((char)(*(unsigned long *)v63 >> 0x30) == v59),CONCAT15(-((char)(*(unsigned long *)v63 >> 0x28) == v58),CONCAT14(-((char)(*(unsigned long *)v63 >> 0x20) == v57),CONCAT13(-((char)(*(unsigned long *)v63 >> 0x18) == v56),CONCAT12(-((char)(*(unsigned long *)v63 >> 0x10) == v55),CONCAT11(-((char)(*(unsigned long *)v63 >> 8) == v54),-((char)*(unsigned long *)v63 == (char)v52)))))))) & 0x8080808080808080;
label_10629841c:
      if (!v51) {
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v63,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v63,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v63,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v63,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v63,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v63,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v63,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v63,0) == '\xff')))))))),1) & 1)) {
          v37 += 8;
          v49 = v49 + v37 & v67;
          *(unsigned long *)v63 = *(unsigned long *)(v18 + v49);
          *(unsigned long *)&v63[8] = 0;
          v51 = CONCAT17(-((char)(*(unsigned long *)v63 >> 0x38) == v60),CONCAT16(-((char)(*(unsigned long *)v63 >> 0x30) == v59),CONCAT15(-((char)(*(unsigned long *)v63 >> 0x28) == v58),CONCAT14(-((char)(*(unsigned long *)v63 >> 0x20) == v57),CONCAT13(-((char)(*(unsigned long *)v63 >> 0x18) == v56),CONCAT12(-((char)(*(unsigned long *)v63 >> 0x10) == v55),CONCAT11(-((char)(*(unsigned long *)v63 >> 8) == v54),-((char)*(unsigned long *)v63 == (char)v52)))))))) & 0x8080808080808080;
          goto label_10629841c;
        }
        goto label_106298874;
      }
      v47 = (v51 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v51 >> 7 & 0xff00ff00ff00ff) << 8;
      v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
      v47 = v49 + ((unsigned long)LZCOUNT(v47 >> 0x20 | v47 << 0x20) >> 3) & v67;
      v53 = v18 + v47 * -0x28;
      if (((v25 != *(unsigned long *)(v53 + -0x28)) || (!*(char *)(v53 + -0x20))) || (v82 != *(unsigned long *)(v53 + -0x17) || CONCAT17(v81,v75) != *(long *)(v53 + -0x1f))) {
        v51 = v51 - 1 & v51;
        goto label_10629841c;
      }
    }
    if (!(((unsigned char *)a1)[0xdc] & 1)) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v50); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v49 = *(unsigned long *)(v18 + v47 * -0x28 + -8);
    *(unsigned __int128 *)v7 = *(char (*)[16])((long)a1 + 0xdd);
    v98 = SUB167(*(unsigned __int128 *)v7,9);
    v23 = SUB161(*(unsigned __int128 *)v7,8);
    v97 = SUB164(*(unsigned __int128 *)v7,4);
    v19 = SUB164(*(unsigned __int128 *)v7,0);
    __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtNtB4_7history3dag18HistoryDeltaHeaderENCNvMsj_B1B_NtB1B_10HistoryDag6header0EB4_(&v17,&v19,&v25,0x10994bd50);
    v35 = v104;
    if ((v104 & 0xff) != 2) { // branch-flip
      v24 = v112;
      v28 = (undefined6)v113;
      v86 = (unsigned char)((undefined7)v113 >> 0x30);
      v87 = (undefined7)v114;
      v88 = (char)(v114 >> 0x38);
      v89 = SUB168(*(unsigned __int128 *)v11,0);
      v16 = 1;
      v85 = 1;
      if (v49 == v45) goto label_10629853c;
label_106298508:
      v69 -= 1;
      v37 = v69;
    }
    else {
      v16 = 0;
      v85 = 0;
      if (v49 != v45) goto label_106298508;
label_10629853c:
      v38 = (unsigned long *)&v24;
      if (!v16)
        v38 = (unsigned long *)v26;
      v47 = CONCAT17(v88,v87);
      v51 = v90;
      if (!v16)
        v51 = 0;
      if (!v16)
        v47 = 0;
      v44 = (unsigned long *)*v38;
      if (v51 <= 1) {
        v47 = v51;
        v44 = v38;
      }
      v50 = (unsigned long *)(v47 << 5);
      if (2 <= v47) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v34 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v50,8);
        if (!v34) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v50);
        }
        memcpy(v34,v44,(unsigned long)v50);
        *(unsigned long *)v22 = v47;
        v97 = (unsigned int)((unsigned long)v34 >> 0x20);
        v19 = (unsigned int)v34;
        v38 = (unsigned long *)&v23;
      }
      else {
        memcpy(&v19,v44,(unsigned long)v50);
        v38 = (unsigned long *)v22;
      }
      v50 = v71;
      *v38 = v47;
      v17 = v25;
      v107 = (unsigned char)((undefined7)v75 >> 0x30);
      v106 = (unsigned short)((undefined7)v75 >> 0x20);
      v105 = (char)((undefined7)v75 >> 0x18);
      v104 = (unsigned int)CONCAT71(v75,v74);
      v110 = (char)((unsigned long)v76 >> 0x38);
      v109 = (undefined6)((unsigned long)v76 >> 8);
      v108 = v76;
      v111 = v77;
      v9[8] = v23;
      *(unsigned long *)v9 = CONCAT44(v97,v19);
      memcpy(&v9[9],&v98,7);
      v11[8] = v100;
      *(unsigned long *)v11 = v99;
      memcpy(&v11[9],&v101,7);
      v114 = SUB168(*(unsigned __int128 *)v9,8);
      v113 = (undefined7)(CONCAT44(v97,v19) >> 8);
      v112 = v19;
      v115 = *(unsigned long *)v22;
      if (v71 == v27)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v27);
      v38 = (unsigned long *)(v70 + (long)v50 * 0x48);
      *v38 = v17;
      v38[1] = CONCAT17(v107,CONCAT25(v106,CONCAT14(v105,v104)));
      v38[6] = *(unsigned long *)v11;
      v38[7] = *(unsigned long *)&v11[8];
      v38[4] = CONCAT71(v113,v112);
      v38[5] = v114;
      memcpy(&v13[1],&v109,6);
      v13[0] = v108;
      v13[7] = v110;
      *(unsigned long *)&v13[8] = v111;
      *(char (*)[16])&v38[2] = *(unsigned __int128 *)v13;
      v38[8] = v115;
      v71 = (unsigned long *)((long)v50 + 1);
      v37 = v69;
    }
    v51 = v90;
    if (v37) {
      if (v16) {
        v50 = (unsigned long *)CONCAT17(v86,CONCAT61(v28,v24));
        v47 = CONCAT17(v88,v87);
        v38 = v50;
        if (v90 <= 1) {
          v47 = v90;
          v38 = (unsigned long *)&v24;
        }
        if (v47) {
          v44 = &v38[v47 * 4];
          do {
            v47 = *v38;
            *(unsigned __int128 *)v7 = *(char (*)[16])&v38[1];
            v91 = SUB167(*(unsigned __int128 *)v7,9);
            v31 = SUB161(*(unsigned __int128 *)v7,8);
            v29 = SUB168(*(unsigned __int128 *)v7,0);
            v93 = (undefined7)(v38[3] >> 8);
            v92 = v38[3];
            if (!(bool)(v32 & v47 <= a5)) {
              v97 = (unsigned int)(v47 >> 0x20);
              v19 = v47;
              v35 = v19;
              *(unsigned __int128 *)v7 = *(char (*)[16])&v38[1];
              v99 = SUB168(*(unsigned __int128 *)v7,8);
              v98 = SUB167(*(unsigned __int128 *)v7,1);
              v23 = SUB161(*(unsigned __int128 *)v7,0);
              v101 = (undefined7)(v38[3] >> 8);
              v100 = v38[3];
              __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtNtB13_8worktree17WorktreeObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(&v17,&v18,&v19);
              if ((char)v104 != '\x02') { // branch-flip
                v97._0_3_ = (undefined3)(CONCAT13(v107,CONCAT21(v106,v105)) >> 8);
                v19 = CONCAT13(v105,SUB43(v104,1));
                v14 = (long *)CONCAT71(v113,v112);
                v2 = (long *)*v14;
                v3 = v14[1];
                v41 = v3 & v114;
                v37 = *(long *)((long)v2 + v41);
                v42 = CONCAT17(-(v37 < 0),CONCAT16(-((char)((unsigned long)v37 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v37 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v37 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v37 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v37 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v37 >> 8) < '\0'),-((char)v37 < '\0'))))))));
                if (!v42) {
                  v37 = 8;
                  do {
                    v41 = v41 + v37 & v3;
                    v53 = *(long *)((long)v2 + v41);
                    v42 = CONCAT17(-(v53 < 0),CONCAT16(-((char)((unsigned long)v53 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v53 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v53 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v53 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v53 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v53 >> 8) < '\0'),-((char)v53 < '\0'))))))));
                    v37 += 8;
                  } while (!v42);
                }
                v42 = (v42 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v42 & 0x5555555555555555) << 1;
                v42 = (v42 & 0xcccccccccccccccc) >> 2 | (v42 & 0x3333333333333333) << 2;
                v42 = (v42 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v42 & 0xf0f0f0f0f0f0f0f) << 4;
                v42 = (v42 & 0xff00ff00ff00ff00) >> 8 | (v42 & 0xff00ff00ff00ff) << 8;
                v42 = (v42 & 0xffff0000ffff0000) >> 0x10 | (v42 & 0xffff0000ffff) << 0x10;
                v42 = v41 + ((unsigned long)LZCOUNT(v42 >> 0x20 | v42 << 0x20) >> 3) & v3;
                v41 = ((char *)v2)[v42];
                if ('\0' <= ((char *)v2)[v42]) {
                  v37 = *v2;
                  v41 = CONCAT17(-(v37 < 0),CONCAT16(-((char)((unsigned long)v37 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v37 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v37 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v37 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v37 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v37 >> 8) < '\0'),-((char)v37 < '\0'))))))));
                  v41 = (v41 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v41 & 0x5555555555555555) << 1;
                  v41 = (v41 & 0xcccccccccccccccc) >> 2 | (v41 & 0x3333333333333333) << 2;
                  v41 = (v41 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v41 & 0xf0f0f0f0f0f0f0f) << 4;
                  v41 = (v41 & 0xff00ff00ff00ff00) >> 8 | (v41 & 0xff00ff00ff00ff) << 8;
                  v41 = (v41 & 0xffff0000ffff0000) >> 0x10 | (v41 & 0xffff0000ffff) << 0x10;
                  v42 = (unsigned long)LZCOUNT(v41 >> 0x20 | v41 << 0x20) >> 3;
                  v41 = ((unsigned char *)v2)[v42];
                }
                v40 = v114 >> 0x38;
                ((unsigned char *)v2)[v42] = v40 >> 1;
                ((unsigned char *)v2)[(v42 - 8 & v3) + 8] = v40 >> 1;
                v2[v42 * -5 + -5] = v17;
                *(char *)&v2[v42 * -5 + -4] = v104;
                *(unsigned int *)((long)v2 + v42 * -0x28 + -0x1f) = v19;
                *(unsigned int *)((long)v2 + v42 * -0x28 + -0x1c) = CONCAT31((undefined3)v97,v105);
                v2[v42 * -5 + -3] = CONCAT17(v110,CONCAT61(v109,v108));
                v2[v42 * -5 + -2] = v111;
                v2[v42 * -5 + -1] = v49;
                v14[2] = v14[2] - (v41 & 1);
                v14[3] = v14[3] + 1;
                if (v49 != v45)
                  v69 += 1;
                v107 = v47 >> 0x38;
                v106 = (unsigned short)(v47 >> 0x28);
                v105 = (char)(v47 >> 0x20);
                v8[8] = v31;
                *(unsigned long *)v8 = v29;
                memcpy(&v8[9],&v91,7);
                v111 = SUB168(*(unsigned __int128 *)v8,8);
                v110 = (char)(v29 >> 0x38);
                v109 = (undefined6)(v29 >> 8);
                v108 = v29;
                v113 = v93;
                v112 = v92;
                v17 = v47;
                v104 = v35;
                __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTyNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEE4pushB1h_(&v20,&v17);
              }
              else {
                v37 = CONCAT17(v110,CONCAT61(v109,v108));
                v47 = *(unsigned long *)(v37 + -8) | v49;
                if (v47 != *(unsigned long *)(v37 + -8)) {
                  if (v47 != v45) // branch-flip
                    *(unsigned long *)(v37 + -8) = v47;
                  else {
                    v69 -= 1;
                    *(unsigned long *)(v37 + -8) = v47;
                  }
                }
              }
            }
            v38 = &v38[4];
          } while (v38 != v44);
        }
        if (2 <= v51)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v51 << 5,8);
      }
      __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTyNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEE3popB1h_(v21,&v20);
      if (v74 == 2) goto label_106298220;
      goto label_1062982ac;
    }
    __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTyNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEE3popB1h_(&v29,&v20);
    if (v92 != 2) {
      v50 = (unsigned long *)0x48;
      do {
        if (!(((unsigned char *)a1)[0xdc] & 1)) {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v50);
        }
        *(unsigned __int128 *)v30 = *(char (*)[16])((long)a1 + 0xdd);
        __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtNtB4_7history3dag18HistoryDeltaHeaderENCNvMsj_B1B_NtB1B_10HistoryDag6header0EB4_(&v17,v30,&v31,0x10994bd50);
        v38 = v71;
        if ((char)v104 != '\x02') { // branch-flip
          memcpy(&v30[1],&v113,7);
          v30[0] = v112;
          *(unsigned long *)&v30[8] = v114;
          v102 = *(unsigned long *)v11;
          v103 = *(unsigned long *)&v11[8];
          v45 = v115;
        }
        else {
          v45 = 0;
        }
        v99 = CONCAT71(v95,v94);
        v97 = (unsigned int)((undefined7)v91 >> 0x18);
        v19 = (unsigned int)CONCAT71(v91,v31);
        v98 = v93;
        v23 = v92;
        v101 = (undefined7)((unsigned long)v96 >> 8);
        v100 = v96;
        memcpy(&v22,&v30,0x10);
        *(unsigned long *)&v12[8] = v103;
        *(unsigned long *)v12 = v102;
        if (v71 == v27)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v27);
        v39 = (unsigned long *)(v70 + (long)v38 * 0x48);
        *v39 = CONCAT44(v97,v19);
        v39[1] = CONCAT71(v98,v23);
        v39[2] = v99;
        v39[3] = CONCAT71(v101,v100);
        v39[4] = *(unsigned long *)v22;
        v39[5] = *(unsigned long *)&v22[8];
        *(char (*)[16])&v39[6] = *(unsigned __int128 *)v12;
        v39[8] = v45;
        v71 = (unsigned long *)((long)v38 + 1);
        __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTyNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEE3popB1h_(&v29,&v20);
      } while (v92 != 2);
    }
    if (((v35 & 0xff) != 2) && (2 <= v90))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v86,CONCAT61(v28,v24)),v90 << 5,8);
  }
label_106298220:
  if (v4 != '\x02') { // branch-flip
label_10629888c:
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag13epoch_version(&v17,a1,a4,v43);
    v52 = CONCAT17(v107,CONCAT25(v106,CONCAT14(v105,v104)));
    if (v17 == 2) {
      *a0 = 1;
      a0[1] = v52;
      if (v71) {
        v38 = (unsigned long *)(v70 + 0x40);
        v44 = v71;
        do {
          if (2 <= *v38)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[-4],*v38 << 5,8);
          v38 = &v38[9];
          v44 = (unsigned long *)((long)v44 + -1);
        } while (v44);
      }
      if (v27)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v27 * 0x48,8);
      goto label_106298b90;
    }
    v85 = CONCAT17(v110,CONCAT61(v109,v108));
    v86 = (unsigned long)v111 >> 0x38;
    v28 = (undefined6)((unsigned long)v111 >> 8);
    v24 = v111;
    v88 = (char)((undefined7)v113 >> 0x30);
    v87 = (undefined7)CONCAT71(v113,v112);
    if (v17 != 1) { // branch-flip
      v45 = 0;
      v116 = 0;
      v117 = 0;
      v118 = 0;
    }
    else {
      v116 = v85;
      v117 = v111;
      v118 = CONCAT17(v88,v87);
      v45 = v114;
    }
    v98 = (undefined7)(v116 >> 8);
    v23 = v116;
    v99 = v117;
    v97 = (unsigned int)((unsigned long)v52 >> 0x20);
    v19 = v104;
    v101 = (undefined7)((unsigned long)v118 >> 8);
    v100 = v118;
    *(unsigned long *)v22 = v45;
    v37 = v70 + (long)v71 * 0x48;
    v38 = v27;
    v53 = v70;
  }
  else {
    *(unsigned long *)&v15[8] = 0;
    *(unsigned long *)v15 = *(unsigned long *)&v22[8];
    *(unsigned __int128 *)v22 = *(unsigned __int128 *)v15 << 0x40;
    v97 = 0;
    v19 = 0;
    v98 = 0;
    v23 = 0;
    v99 = 0;
    v101 = 0;
    v100 = 0;
    v37 = v70 + (long)v71 * 0x48;
    v38 = v27;
    v53 = v70;
  }
  v48 = v37; // branch-flip
  v27 = v38;
  v70 = v53;
  if (v71) {
    do {
      v37 = v48 + -0x48;
      v40 = *(unsigned char *)(v48 + -0x40);
      if (v40 == 2) {
        goto label_106298b04;
      }
      v49 = *(unsigned long *)(v48 + -0x48);
      v29 = v49;
      v31 = v40;
      v52 = *(unsigned long *)(v48 + -0x3f);
      v92 = (unsigned long)v52 >> 0x38;
      v91 = (undefined7)v52;
      v93 = (undefined7)*(unsigned long *)(v48 + -0x37);
      v89 = *(unsigned long *)(v48 + -0x30);
      v95 = (undefined7)((unsigned long)v89 >> 8);
      v94 = (char)v89;
      v61 = *(unsigned long *)(v48 + -0x20);
      v64 = *(unsigned long *)(v48 + -0x18);
      v113 = (undefined7)((unsigned long)*(unsigned long *)(v48 + -8) >> 8);
      v112 = (unsigned char)*(unsigned long *)(v48 + -8);
      v17 = *(unsigned long *)(v48 + -0x28);
      v107 = (unsigned long)v61 >> 0x38;
      v106 = (unsigned short)((unsigned long)v61 >> 0x28);
      v105 = (char)((unsigned long)v61 >> 0x20);
      v104 = v61;
      v110 = (char)((unsigned long)v64 >> 0x38);
      v109 = (undefined6)((unsigned long)v64 >> 8);
      v108 = v64;
      v111 = *(long *)(v48 + -0x10);
      v86 = (unsigned long)v52 >> 0x30;
      v28 = (undefined6)v52;
      v24 = v40;
      v88 = (char)((unsigned long)*(unsigned long *)(v48 + -0x37) >> 0x30);
      v87 = (undefined7)CONCAT71(v93,v92);
      v45 = CONCAT71(v98,v23);
      v6 = (unsigned int *)CONCAT44(v97,v19);
      if ((unsigned long)*(unsigned long *)v22 <= 1) {
        v45 = *(unsigned long *)v22;
        v6 = &v19;
      }
      v85 = v49; // branch-flip
      if (v45) {
        if (v45 != 1) { // branch-flip
          v48 = 0;
          do {
            v1 = (v45 >> 1) + v48;
            v44 = (unsigned long *)&v6[v1 * 8];
            v51 = *v44;
            v35 = v49 < v51;
            if (v51 < v49)
              v35 = 0xffffffff;
            if (v51 == v49) {
              v35 = (unsigned int)*(unsigned char *)&v44[1] - (unsigned int)v40;
              if (!v35) {
                v51 = 0x10;
                if (!*(unsigned char *)&v44[1])
                  v51 = 0x14;
                v33 = memcmp((void *)((long)v44 + 9),&v28,v51);
                v35 = 0 < v33;
                if (v33 <= -1)
                  v35 = 0xffffffff;
              }
            }
            if ((v35 & 0xff) != 1)
              v48 = v1;
            v45 -= v45 >> 1;
          } while (2 <= v45);
        }
        else {
          v48 = 0;
        }
        v44 = (unsigned long *)&v6[v48 * 8];
        if ((*v44 != v49) || (*(unsigned char *)&v44[1] != v24)) goto label_106298a4c;
        v45 = 0x10;
        if (!*(unsigned char *)&v44[1])
          v45 = 0x14;
        if (memcmp((void *)((long)v44 + 9),&v28,v45)) goto label_106298a4c;
      }
      else {
label_106298a4c:
        __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe(&v19,&v29,&v17);
      }
      if (2 <= CONCAT71(v113,v112))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,CONCAT71(v113,v112) << 5,8);
      v48 = v37;
    } while (v53 != v37);
  }
  else {
label_106298b04:
    if (v37 - v53) {
      v45 = (unsigned long)(v37 - v53) / 0x48;
      v44 = (unsigned long *)(v53 + 0x40);
      do {
        if (2 <= *v44)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44[-4],*v44 << 5,8);
        v44 = &v44[9];
        v45 -= 1;
      } while (v45);
    }
  }
  if (v38)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,(long)v38 * 0x48,8);
  *(unsigned int *)&v10[4] = v97;
  *(unsigned int *)v10 = v19;
  v10[8] = v23;
  memcpy(&v10[9],&v98,7);
  *(char (*)[16])&a0[1] = *(unsigned __int128 *)v10;
  a0[3] = v99;
  a0[4] = CONCAT71(v101,v100);
  a0[5] = *(unsigned long *)v22;
  *a0 = 0;
label_106298b90:
  if (v20)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v20 * 0x28,8);
  if ((v67) && (v37 = v67 * 0x29 + 0x31, v37))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18 + v67 * -0x28 + -0x28,v37,8);
  return;
label_106297fe8:
  v38 = &v46[4];
label_106297fec:
  v85 = v17;
  v28 = (undefined6)(CONCAT25(v106,CONCAT14(v105,v104)) >> 8);
  v24 = v104;
  v87 = (undefined7)(CONCAT62(v109,CONCAT11(v108,v107)) >> 8);
  v86 = v107;
  v97 = (unsigned int)(v51 >> 0x20);
  v19 = v51;
  v35 = v19;
  v99 = CONCAT62(v28,CONCAT11(v24,(char)(v17 >> 0x38)));
  v98 = (undefined7)v17;
  v23 = v40;
  v100 = v86;
  v101 = v87;
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtNtB13_8worktree17WorktreeObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(&v17,&v18,&v19);
  if ((char)v104 != '\x02') { // branch-flip
    v97._0_3_ = (undefined3)(CONCAT13(v107,CONCAT21(v106,v105)) >> 8);
    v19 = CONCAT13(v105,SUB43(v104,1));
    v14 = (long *)CONCAT71(v113,v112);
    v2 = (long *)*v14;
    v3 = v14[1];
    v41 = v3 & v114;
    v37 = *(long *)((long)v2 + v41);
    v42 = CONCAT17(-(v37 < 0),CONCAT16(-((char)((unsigned long)v37 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v37 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v37 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v37 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v37 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v37 >> 8) < '\0'),-((char)v37 < '\0'))))))));
    if (!v42) {
      v37 = 8;
      do {
        v41 = v41 + v37 & v3;
        v53 = *(long *)((long)v2 + v41);
        v42 = CONCAT17(-(v53 < 0),CONCAT16(-((char)((unsigned long)v53 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v53 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v53 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v53 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v53 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v53 >> 8) < '\0'),-((char)v53 < '\0'))))))));
        v37 += 8;
      } while (!v42);
    }
    v42 = (v42 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v42 & 0x5555555555555555) << 1;
    v42 = (v42 & 0xcccccccccccccccc) >> 2 | (v42 & 0x3333333333333333) << 2;
    v42 = (v42 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v42 & 0xf0f0f0f0f0f0f0f) << 4;
    v42 = (v42 & 0xff00ff00ff00ff00) >> 8 | (v42 & 0xff00ff00ff00ff) << 8;
    v42 = (v42 & 0xffff0000ffff0000) >> 0x10 | (v42 & 0xffff0000ffff) << 0x10;
    v42 = v41 + ((unsigned long)LZCOUNT(v42 >> 0x20 | v42 << 0x20) >> 3) & v3;
    v41 = ((char *)v2)[v42];
    if ('\0' <= ((char *)v2)[v42]) {
      v37 = *v2;
      v41 = CONCAT17(-(v37 < 0),CONCAT16(-((char)((unsigned long)v37 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v37 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v37 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v37 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v37 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v37 >> 8) < '\0'),-((char)v37 < '\0'))))))));
      v41 = (v41 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v41 & 0x5555555555555555) << 1;
      v41 = (v41 & 0xcccccccccccccccc) >> 2 | (v41 & 0x3333333333333333) << 2;
      v41 = (v41 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v41 & 0xf0f0f0f0f0f0f0f) << 4;
      v41 = (v41 & 0xff00ff00ff00ff00) >> 8 | (v41 & 0xff00ff00ff00ff) << 8;
      v41 = (v41 & 0xffff0000ffff0000) >> 0x10 | (v41 & 0xffff0000ffff) << 0x10;
      v42 = (unsigned long)LZCOUNT(v41 >> 0x20 | v41 << 0x20) >> 3;
      v41 = ((unsigned char *)v2)[v42];
    }
    v5 = v114 >> 0x38;
    ((unsigned char *)v2)[v42] = v5 >> 1;
    ((unsigned char *)v2)[(v42 - 8 & v3) + 8] = v5 >> 1;
    v2[v42 * -5 + -5] = v17;
    *(char *)&v2[v42 * -5 + -4] = v104;
    *(unsigned int *)((long)v2 + v42 * -0x28 + -0x1f) = v19;
    *(unsigned int *)((long)v2 + v42 * -0x28 + -0x1c) = CONCAT31((undefined3)v97,v105);
    v2[v42 * -5 + -3] = CONCAT17(v110,CONCAT61(v109,v108));
    v2[v42 * -5 + -2] = v111;
    v2[v42 * -5 + -1] = v47;
    v14[2] = v14[2] - (v41 & 1);
    v14[3] = v14[3] + 1;
    if (v47 != v45)
      v69 += 1;
    v107 = v51 >> 0x38;
    v106 = (unsigned short)(v51 >> 0x28);
    v105 = (char)(v51 >> 0x20);
    v111 = CONCAT62(v28,CONCAT11(v24,(char)(v85 >> 0x38)));
    v110 = (char)(v85 >> 0x30);
    v109 = (undefined6)v85;
    v113 = v87;
    v112 = v86;
    v17 = v51;
    v104 = v35;
    v108 = v40;
    __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTyNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEE4pushB1h_(&v20,&v17);
  }
  else {
    v37 = CONCAT17(v110,CONCAT61(v109,v108));
    v51 = *(unsigned long *)(v37 + -8) | v47;
    if (v51 != *(unsigned long *)(v37 + -8)) {
      if (v51 != v45) // branch-flip
        *(unsigned long *)(v37 + -8) = v51;
      else {
        v69 -= 1;
        *(unsigned long *)(v37 + -8) = v51;
      }
    }
  }
  if (v38 == v44) goto label_106297f74;
  goto label_106297fa8;
}
