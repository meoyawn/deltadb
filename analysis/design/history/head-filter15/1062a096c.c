// Generated c pseudocode; not original source.
// Address: 0x1062a096c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtBX_10HistoryDag20insert_headers_innerNCNvBT_18insert_on_timelines_0Es9_0INtB7_5FnMutTRNtBZ_12DeltaBatchIdEE8call_mutB11_(unsigned long *a0,char (*a1)[16])
{
  char v1; // stack - 0x160 | stack - 0xc0 | w19 | w26 | w8
  long *v2; // stack - 0x190 | x5
  char (*v3)[16]; // x24
  unsigned long *v4; // x22
  unsigned long v5; // x21
  unsigned long *v6; // x8 | x9
  char *v7; // x20 | x25 | x8
  unsigned long v8; // x2
  long *v9; // stack - 0x178 | x23
  char v10; // w10
  unsigned char *v11; // tmp
  bool v12; // tmp
  char v13 [16]; // q0 | stack - 0x100 | stack - 0x110 | stack - 0x160 | stack - 0xb0 | stack - 0xc0 | stack - 0xf8 | stack - 0xfb
  char v14 [16]; // q0 | stack - 0x140 | x20 | x22 | x8
  undefined7 v15; // stack - 0x15f
  char v16; // stack - 0xc0 | w19
  int v17; // stack - 0x110 | w8
  char v18; // stack - 0x160 | w26
  undefined7 v19; // stack - 0xbf
  unsigned int v20; // stack - 0xb7
  int v21; // w0 | w8
  long *v22; // stack - 0x168 | stack - 0x1a0 | x1 | x10 | x11 | x8 | x9
  long v23; // q0 | stack - 0x170 | stack - 0xa8 | x6
  unsigned char v24; // stack - 0x128 | stack - 0xb8 | w23 | w24 | w8
  long *v25; // stack - 0x1b0 | x8
  long v26; // stack - 0x188 | x26 | x27 | x28 | x3 | x8
  unsigned long v27; // stack - 0x180 | x2 | x8
  char v28; // w8 | w9
  unsigned long v29; // stack - 0x130 | x10 | x11 | x12 | x14 | x2 | x20 | x21 | x22 | x8 | x9
  long v30; // d0 | stack - 0x138 | stack - 0xb0 | x10 | x22
  long *v31; // stack - 0x1a0 | x11
  unsigned char v32; // b0 | d0 | h0 | s0 | w12 | w14
  unsigned long v33; // q0 | stack - 0xb8 | x11 | x13 | x21 | x26 | x28
  unsigned int v34; // w19 | w8
  unsigned long v35; // d2 | stack - 0x130 | stack - 0xc0 | x19 | x2 | x20 | x21 | x27
  char (*v36)[16]; // x19 | x23
  long v37; // stack - 0x1a8 | x10 | x11 | x19 | x22 | x23 | x26 | x27 | x28
  unsigned long v38; // stack - 0x130 | x19 | x2 | x27
  unsigned long v39; // d0 | stack - 0xc0 | x9
  undefined8 v40; // d0 | q0 | stack - 0x108 | stack - 0x138 | stack - 0xb0 | x20
  unsigned long v41; // q0 | stack - 0xa8
  unsigned char v42; // b1
  unsigned char v43; // h1
  unsigned char v44; // s1
  unsigned char v45; // s1
  unsigned char v46; // d1
  unsigned char v47; // d1
  unsigned char v48; // d1
  unsigned char v49; // d1
  unsigned long v50; // q2 | stack - 0xb8
  undefined5 v51; // stack - 0x158
  undefined3 v52; // stack - 0x153
  undefined5 v53; // stack - 0x150
  char v54 [16]; // q1 | stack - 0x128 | stack - 0x130 | w8 | x19 | x21
  unsigned long v55; // stack - 0x120
  unsigned int v56; // stack - 0x10c
  undefined5 v57; // stack - 0x108
  undefined3 v58; // stack - 0x103 | stack - 0xb3
  undefined5 v59; // stack - 0x100
  undefined3 v60; // stack - 0xab | stack - 0xfb
  unsigned long v61; // q1 | stack - 0xa8 | stack - 0xf8
  unsigned long v62; // d0 | stack - 0xf0
  unsigned long v63; // q0 | stack - 0xe8
  unsigned long v64; // d1 | stack - 0xe0
  unsigned long v65; // q1 | stack - 0xd8
  unsigned long v66; // stack - 0xd0 | x8
  unsigned char v67; // stack - 0xb8 | w10 | w11 | w23 | w24
  unsigned int v68; // stack - 0xb3
  unsigned int v69; // stack - 0xaf
  unsigned int v70; // stack - 0xab
  unsigned int v71; // stack - 0xa7 | w17
  undefined3 v72; // stack - 0xa3
  unsigned long v73; // d0 | stack - 0xa0 | stack - 0xf0
  unsigned long v74; // q0 | stack - 0x98 | stack - 0xe8
  unsigned long v75; // d1 | stack - 0x90 | stack - 0xe0
  unsigned long v76; // q1 | stack - 0x88 | stack - 0xd8
  unsigned long v77; // stack - 0x80 | stack - 0xd0 | x8
  
  v25 = (long *)*a0;
  v9 = (long *)*v25;
  v37 = v25[1];
  v31 = (long *)(v37 + 0x20);
  *(unsigned __int128 *)v14 = ZEXT816(8) << 0x40;
  v54._0_9_ = ZEXT89(0);
  v29 = *(unsigned long *)(v37 + 0x28);
  v22 = (long *)*v31;
  if (*(unsigned long *)(v37 + 0x40) <= 1) {
    v29 = *(unsigned long *)(v37 + 0x40);
    v22 = v31;
  }
  if ((v29) && (v9[3])) {
    v24 = 0;
    v35 = 0;
    v26 = *v9;
    v27 = v9[1];
    v2 = &v22[v29 * 4];
    do {
      v39 = *v22;
      v33 = v22[1];
      v19 = (undefined7)(v39 >> 8);
      v16 = v39;
      v68._0_3_ = (undefined3)(v33 >> 0x28);
      v20 = (unsigned int)(v33 >> 8);
      v67 = v33;
      v30 = v22[2];
      v23 = v22[3];
      v70._0_3_ = (undefined3)((unsigned long)v30 >> 0x28);
      v69 = (unsigned int)((unsigned long)v30 >> 8);
      ((char *)&v68)[3] = (char)v30;
      v72 = (undefined3)((unsigned long)v23 >> 0x28);
      v71 = (unsigned long)v23 >> 8;
      ((char *)&v70)[3] = (char)v23;
      v29 = v33 & 0xff ^ ((unsigned long)(v39 * 0x517cc1b727220a95) >> 0x3b | v39 * 0x2f9836e4e44152a0);
      v30 = 0;
      if (v33 & 1) { // branch-flip
        v29 = CONCAT44(v68,v20) ^ (v29 * 0x517cc1b727220a95 >> 0x3b | v29 * 0x2f9836e4e44152a0);
        v33 = (CONCAT44(v70,v69) ^ (v29 * 0x517cc1b727220a95 >> 0x3b | v29 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v32 = v33 >> 0x39;
        v33 &= v27;
        v11 = (unsigned char *)(v26 + v33);
        v42 = *v11;
        v43 = v11[1];
        v44 = v11[2];
        v45 = v11[3];
        v46 = v11[4];
        v47 = v11[5];
        v48 = v11[6];
        v49 = v11[7];
        v29 = CONCAT17(-(v49 == v32),CONCAT16(-(v48 == v32),CONCAT15(-(v47 == v32),CONCAT14(-(v46 == v32),CONCAT13(-(v45 == v32),CONCAT12(-(v44 == v32),CONCAT11(-(v43 == v32),-(v42 == v32)))))))) & 0x8080808080808080;
label_1062a0aa4:
        if (!v29) {
          if (NEON_umaxv(CONCAT17(-(v49 == 0xff),CONCAT16(-(v48 == 0xff),CONCAT15(-(v47 == 0xff),CONCAT14(-(v46 == 0xff),CONCAT13(-(v45 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v43 == 0xff),-(v42 == 0xff)))))))),1) & 1) goto label_1062a0a38;
          v30 += 8;
          v33 = v33 + v30 & v27;
          v11 = (unsigned char *)(v26 + v33);
          v42 = *v11;
          v43 = v11[1];
          v44 = v11[2];
          v45 = v11[3];
          v46 = v11[4];
          v47 = v11[5];
          v48 = v11[6];
          v49 = v11[7];
          v29 = CONCAT17(-(v49 == v32),CONCAT16(-(v48 == v32),CONCAT15(-(v47 == v32),CONCAT14(-(v46 == v32),CONCAT13(-(v45 == v32),CONCAT12(-(v44 == v32),CONCAT11(-(v43 == v32),-(v42 == v32)))))))) & 0x8080808080808080;
          goto label_1062a0aa4;
        }
        v38 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
        v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
        v23 = v26 + (v33 + ((unsigned long)LZCOUNT(v38 >> 0x20 | v38 << 0x20) >> 3) & v27) * -0x40;
        if (((v39 != *(long *)(v23 + -0x40)) || (!*(char *)(v23 + -0x38))) || (!(CONCAT44(v70,v69) == *(unsigned long *)(v23 + -0x2f) && CONCAT44(v68,v20) == *(unsigned long *)(v23 + -0x37)))) {
          v29 = v29 - 1 & v29;
          goto label_1062a0aa4;
        }
      }
      else {
        v29 = (v29 * 0x517cc1b727220a95 >> 0x3b | v29 * 0x2f9836e4e44152a0) ^ 0x14;
        v29 = CONCAT44(v68,v20) ^ (v29 * 0x517cc1b727220a95 >> 0x3b | v29 * 0x2f9836e4e44152a0);
        v29 = CONCAT44(v70,v69) ^ (v29 * 0x517cc1b727220a95 >> 0x3b | v29 * 0x2f9836e4e44152a0);
        v33 = ((unsigned long)v71 ^ (v29 * 0x517cc1b727220a95 >> 0x3b | v29 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v32 = v33 >> 0x39;
        v33 &= v27;
        v11 = (unsigned char *)(v26 + v33);
        v42 = *v11;
        v43 = v11[1];
        v44 = v11[2];
        v45 = v11[3];
        v46 = v11[4];
        v47 = v11[5];
        v48 = v11[6];
        v49 = v11[7];
        v29 = CONCAT17(-(v49 == v32),CONCAT16(-(v48 == v32),CONCAT15(-(v47 == v32),CONCAT14(-(v46 == v32),CONCAT13(-(v45 == v32),CONCAT12(-(v44 == v32),CONCAT11(-(v43 == v32),-(v42 == v32)))))))) & 0x8080808080808080;
label_1062a0b74:
        if (!v29) {
          if (NEON_umaxv(CONCAT17(-(v49 == 0xff),CONCAT16(-(v48 == 0xff),CONCAT15(-(v47 == 0xff),CONCAT14(-(v46 == 0xff),CONCAT13(-(v45 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v43 == 0xff),-(v42 == 0xff)))))))),1) & 1) goto label_1062a0a38;
          v30 += 8;
          v33 = v33 + v30 & v27;
          v11 = (unsigned char *)(v26 + v33);
          v42 = *v11;
          v43 = v11[1];
          v44 = v11[2];
          v45 = v11[3];
          v46 = v11[4];
          v47 = v11[5];
          v48 = v11[6];
          v49 = v11[7];
          v29 = CONCAT17(-(v49 == v32),CONCAT16(-(v48 == v32),CONCAT15(-(v47 == v32),CONCAT14(-(v46 == v32),CONCAT13(-(v45 == v32),CONCAT12(-(v44 == v32),CONCAT11(-(v43 == v32),-(v42 == v32)))))))) & 0x8080808080808080;
          goto label_1062a0b74;
        }
        v38 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
        v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
        v23 = v26 + (v33 + ((unsigned long)LZCOUNT(v38 >> 0x20 | v38 << 0x20) >> 3) & v27) * -0x40;
        if (((v39 != *(long *)(v23 + -0x40)) || (*(unsigned char *)(v23 + -0x38) & 1)) || (!((CONCAT44(v68,v20) == *(long *)(v23 + -0x37) && CONCAT44(v70,v69) == *(long *)(v23 + -0x2f)) && v71 == *(unsigned int *)(v23 + -0x27)))) {
          v29 = v29 - 1 & v29;
          goto label_1062a0b74;
        }
      }
      if (*(long *)(v23 + -0x10)) {
        v36 = *(char (**)[16])(v23 + -0x18);
        v3 = &v36[*(long *)(v23 + -0x10) * 2];
        do {
          while( true ) {
            v15 = (undefined7)((unsigned long)*(unsigned long *)*v36 >> 8);
            v18 = (char)*(unsigned long *)*v36;
            v1 = v18;
            v51 = (undefined5)*(unsigned long *)&(*v36)[8];
            v53 = (undefined5)((unsigned long)*(unsigned long *)&(*v36)[0xd] >> 0x18);
            v52 = (undefined3)*(unsigned long *)&(*v36)[0xd];
            v29 = *(unsigned long *)&v36[1][8];
            v30 = *(unsigned long *)&v14[8];
            if (v35) break;
            v33 = 0;
label_1062a0ca4:
            *(unsigned __int128 *)v13 = *v36;
            v57 = SUB165(*(unsigned __int128 *)v13,8);
            v56 = SUB164(*(unsigned __int128 *)v13,4);
            v17 = SUB164(*(unsigned __int128 *)v13,0);
            v59 = (undefined5)((unsigned long)*(unsigned long *)&(*v36)[0xd] >> 0x18);
            v58 = (undefined3)*(unsigned long *)&(*v36)[0xd];
            if (v35 == *(unsigned long *)v14) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v14);
              v30 = *(unsigned long *)&v14[8];
            }
            v4 = (unsigned long *)(v30 + v33 * 0x20);
            if (v33 <= v35 && v35 - v33)
              memmove(&v4[4],v4,(v35 - v33) * 0x20);
            *v4 = CONCAT44(v56,v17);
            v4[1] = CONCAT35(v58,v57);
            v4[2] = CONCAT35(v60,v59);
            v4[3] = v29;
            v35 += 1;
            *(unsigned long *)v54 = v35;
            v36 = &v36[2];
            if (v36 == v3) goto label_1062a0a08;
          }
          if (v35 != 1) { // branch-flip
            v33 = 0;
            v38 = v35;
            do {
              v5 = (v38 >> 1) + v33;
              v7 = (char *)(v30 + v5 * 0x20);
              v10 = *v7;
              v28 = v10 - v1;
              if (!v28) {
                v8 = 0x10;
                if (!v10)
                  v8 = 0x14;
                v21 = memcmp(&v7[1],&v15,v8);
                v28 = 0 < v21;
                if (v21 <= -1)
                  v28 = '\xff';
              }
              if (v28 != '\x01')
                v33 = v5;
              v38 -= v38 >> 1;
            } while (2 <= v38);
          }
          else {
            v33 = 0;
          }
          v7 = (char *)(v30 + v33 * 0x20);
          v1 = *v7 - v1;
          if (!v1) {
            v38 = 0x10;
            if (!*v7)
              v38 = 0x14;
            v21 = memcmp(&v7[1],&v15,v38);
            v1 = 0 < v21;
            if (v21 <= -1)
              v1 = '\xff';
          }
          if (v1) {
            if (v1 == '\xff')
              v33 += 1;
            goto label_1062a0ca4;
          }
          if (v29 <= *(unsigned long *)&v7[0x18])
            v29 = *(unsigned long *)&v7[0x18];
          *(unsigned long *)&v7[0x18] = v29;
          v36 = &v36[2];
        } while (v36 != v3);
label_1062a0a08:
        v24 = v54[8];
      }
      v24 |= *(unsigned char *)(v23 + -8);
      v54[8] = v24;
label_1062a0a38:
      v22 = &v22[4];
    } while (v22 != v2);
  }
  v40 = ((unsigned long *)*a1)[1];
  v61 = *(unsigned long *)&a1[1][8];
  v56 = (unsigned long)*(unsigned long *)*a1 >> 0x20;
  v17 = (int)*(unsigned long *)*a1;
  v58 = (undefined3)((unsigned long)v40 >> 0x28);
  v57 = (undefined5)v40;
  v60 = (undefined3)((unsigned long)*(unsigned long *)a1[1] >> 0x28);
  v59 = (undefined5)*(unsigned long *)a1[1];
  v35 = *(unsigned long *)*a1;
  v50 = ((unsigned long *)*a1)[1];
  v40 = *(unsigned long *)a1[1];
  v41 = *(unsigned long *)&a1[1][8];
  v19 = (undefined7)(v35 >> 8);
  v16 = v35;
  v68._0_3_ = (undefined3)((unsigned long)v50 >> 0x28);
  v20 = (unsigned int)((unsigned long)v50 >> 8);
  v67 = v50;
  v24 = v67;
  v70._0_3_ = (undefined3)((unsigned long)v40 >> 0x28);
  v69 = (unsigned int)((unsigned long)v40 >> 8);
  ((char *)&v68)[3] = (char)v40;
  v72 = (undefined3)((unsigned long)v41 >> 0x28);
  v71 = (unsigned long)v41 >> 8;
  ((char *)&v70)[3] = (char)v41;
  v29 = *(unsigned long *)(v37 + 0x28);
  v22 = *(long **)(v37 + 0x20);
  if (*(unsigned long *)(v37 + 0x40) <= 1) {
    v29 = *(unsigned long *)(v37 + 0x40);
    v22 = v31;
  }
  if (v29) { // branch-flip
    if (v29 != 1) { // branch-flip
      v37 = 0;
      do {
        v26 = (v29 >> 1) + v37;
        v6 = (unsigned long *)&v22[v26 * 4];
        v27 = *v6;
        v34 = v35 < v27;
        if (v27 < v35)
          v34 = 0xffffffff;
        if (v27 == v35) {
          v34 = (unsigned int)*(unsigned char *)&v6[1] - (unsigned int)v24;
          if (!v34) {
            v27 = 0x10;
            if (!*(unsigned char *)&v6[1])
              v27 = 0x14;
            v21 = memcmp((void *)((long)v6 + 9),(void *)((unsigned long)&v16 | 9),v27);
            v34 = 0 < v21;
            if (v21 <= -1)
              v34 = 0xffffffff;
          }
        }
        if ((v34 & 0xff) != 1)
          v37 = v26;
        v29 -= v29 >> 1;
      } while (2 <= v29);
    }
    else {
      v37 = 0;
    }
    v6 = (unsigned long *)&v22[v37 * 4];
    if ((*v6 != v35) || (*(unsigned char *)&v6[1] != v67)) goto label_1062a0e48;
    v29 = 0x10;
    if (!*(unsigned char *)&v6[1])
      v29 = 0x14;
    if (memcmp((void *)((long)v6 + 9),(void *)((unsigned long)&v16 | 9),v29)) goto label_1062a0e48;
label_1062a101c:
    v12 = 0;
    v34 = 1;
  }
  else {
label_1062a0e48:
    v36 = (char (*)[16])((unsigned long)&v17 | 8);
    *(unsigned __int128 *)v13 = *v36;
    v51 = SUB165(*(unsigned __int128 *)v13,8);
    v15 = SUB167(*(unsigned __int128 *)v13,1);
    v18 = SUB161(*(unsigned __int128 *)v13,0);
    v53 = (undefined5)((unsigned long)*(unsigned long *)&(*v36)[0xd] >> 0x18);
    v52 = (undefined3)*(unsigned long *)&(*v36)[0xd];
    if (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&v9[8],&v18) & 1)) {
      if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtNtBQ_3dag19StagedDeltaCoverageINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(v9,&v17) & 1) {
        v19 = (undefined7)((unsigned long)*(unsigned long *)*v36 >> 8);
        v16 = (char)*(unsigned long *)*v36;
        v1 = v16;
        v20 = (unsigned int)((unsigned long)*(unsigned long *)&(*v36)[8] >> 8);
        v67 = (unsigned char)*(unsigned long *)&(*v36)[8];
        v69 = (unsigned int)((unsigned long)*(unsigned long *)&(*v36)[0xd] >> 0x20);
        v68 = (unsigned int)*(unsigned long *)&(*v36)[0xd];
        if (*(unsigned long *)v54) {
          v40 = *(unsigned long *)&v14[8];
          if (*(unsigned long *)v54 != 1) { // branch-flip
            v37 = 0;
            v29 = *(unsigned long *)v54;
            do {
              v26 = (v29 >> 1) + v37;
              v7 = (char *)(v40 + v26 * 0x20);
              v10 = *v7;
              v28 = v10 - v1;
              if (!v28) {
                v35 = 0x10;
                if (!v10)
                  v35 = 0x14;
                v21 = memcmp(&v7[1],&v19,v35);
                v28 = 0 < v21;
                if (v21 <= -1)
                  v28 = '\xff';
              }
              if (v28 != '\x01')
                v37 = v26;
              v29 -= v29 >> 1;
            } while (2 <= v29);
          }
          else {
            v37 = 0;
          }
          v7 = (char *)(v40 + v37 * 0x20);
          if (*v7 == v1) {
            v29 = 0x10;
            if (!*v7)
              v29 = 0x14;
            if ((!memcmp(&v7[1],&v19,v29)) && (CONCAT44(v56,v17) <= *(unsigned long *)&v7[0x18])) goto label_1062a101c;
          }
        }
        v12 = 0;
        v34 = 0;
        goto label_1062a1024;
      }
      v19 = (undefined7)(CONCAT44(v56,v17) >> 8);
      v16 = v17;
      v20 = (unsigned int)((undefined5)v57 >> 8);
      v67 = (unsigned char)v57;
      v24 = v67;
      v69 = (unsigned int)((undefined5)v59 >> 8);
      ((char *)&v68)[3] = (char)v59;
      v68 = CONCAT13(((char *)&v68)[3],v58);
      v72 = (undefined3)((unsigned long)v61 >> 0x28);
      v71 = (unsigned long)v61 >> 8;
      ((char *)&v70)[3] = (char)v61;
      v70 = CONCAT13(((char *)&v70)[3],v60);
      v29 = v9[0xd];
      v22 = (long *)v9[0xc];
      if ((unsigned long)v9[0x10] <= 1) {
        v29 = v9[0x10];
        v22 = &v9[0xc];
      }
      if (v29) {
        v35 = CONCAT71(v19,v16);
        if (v29 != 1) { // branch-flip
          v37 = 0;
          do {
            v26 = (v29 >> 1) + v37;
            v6 = (unsigned long *)&v22[v26 * 4];
            v27 = *v6;
            v34 = v35 < v27;
            if (v27 < v35)
              v34 = 0xffffffff;
            if (v27 == v35) {
              v34 = (unsigned int)*(unsigned char *)&v6[1] - (unsigned int)v24;
              if (!v34) {
                v27 = 0x10;
                if (!*(unsigned char *)&v6[1])
                  v27 = 0x14;
                v21 = memcmp((void *)((long)v6 + 9),&v20,v27);
                v34 = 0 < v21;
                if (v21 <= -1)
                  v34 = 0xffffffff;
              }
            }
            if ((v34 & 0xff) != 1)
              v37 = v26;
            v29 -= v29 >> 1;
          } while (2 <= v29);
        }
        else {
          v37 = 0;
        }
        v6 = (unsigned long *)&v22[v37 * 4];
        if ((*v6 == v35) && (*(unsigned char *)&v6[1] == v67)) {
          v29 = 0x10;
          if (!*(unsigned char *)&v6[1])
            v29 = 0x14;
          v34 = 0;
          v12 = 1;
          if ((!memcmp((void *)((long)v6 + 9),&v20,v29)) && (v54[8] & 1)) goto label_1062a101c;
          goto label_1062a1024;
        }
      }
    }
    v34 = 0;
    v12 = 1;
  }
label_1062a1024:
  if (*(unsigned long *)v14)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v14[8],*(unsigned long *)v14 << 5,8);
  if (!v12)
    return (v34 ^ 0xffffffff) & 1; // return-dupe
  v37 = v25[2];
  *(unsigned __int128 *)v14 = *a1;
  *(unsigned __int128 *)v54 = a1[1];
  v55 = 1;
  if (*(unsigned char *)(v37 + 0xdc) & 1) { // branch-flip
    v26 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!v26) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(unsigned __int128 *)v13 = *(char (*)[16])(v37 + 0xdd);
    v68._0_3_ = SUB163(*(unsigned __int128 *)v13,0xd);
    v20 = SUB164(*(unsigned __int128 *)v13,9);
    v67 = SUB161(*(unsigned __int128 *)v13,8);
    v19 = SUB167(*(unsigned __int128 *)v13,1);
    v16 = SUB161(*(unsigned __int128 *)v13,0);
    (**(void **)(*(long *)(v26 + 0x38) + 0x3e0))(&v17,*(unsigned long *)(v26 + 0x30),&v16,v31,v14);
    if (v17 == -1) {
      v34 = v56 & 0xff;
      return (v34 ^ 0xffffffff) & 1;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  }
  v73 = v62;
  v74 = v63;
  v75 = v64;
  v76 = v65;
  v77 = v66;
  memcpy(&v13[5],&v60,3);
  memcpy(&v13,&v59,5);
  *(unsigned long *)&v13[8] = v61;
  v20 = (unsigned int)((undefined5)v57 >> 8);
  v67 = (unsigned char)v57;
  v19 = (undefined7)(CONCAT44(v56,v17) >> 8);
  v16 = v17;
  v72 = (undefined3)((unsigned long)v61 >> 0x28);
  v71 = (unsigned long)v61 >> 8;
  v70 = SUB164(*(unsigned __int128 *)v13,5);
  v69 = (unsigned int)((undefined5)v59 >> 8);
  ((char *)&v68)[3] = (char)v59;
  v68 = CONCAT13(((char *)&v68)[3],v58);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v16,0x10994d440,0x10994d1e8);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
}
