// Generated c pseudocode; not original source.
// Address: 0x1062f9a24; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvMsh_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction6commit(long *a0)
{
  unsigned long *v1; // x11
  long *v2; // x8
  long v3; // x12
  unsigned long v4; // x11
  int v5; // w22
  int v6; // w8
  unsigned long v7; // tmp
  char v8 [16]; // q0 | q1 | stack - 0x104 | stack - 0x108 | stack - 0xb8 | stack - 0xc0 | w8 | x10 | x8 | x9
  int v9; // stack - 0x108 | w8
  long v10; // stack - 0x140 | stack - 0x178 | x9
  char v11 [16]; // q0 | stack - 0x140 | stack - 0x170 | stack - 0x178 | x10 | x19 | x23 | x8 | x9
  long v12; // stack - 0x1a8 | x1
  long v13; // stack - 0x140 | stack - 0x190 | x8
  long v14; // stack - 0x160 | stack - 0x1b8 | x8 | x9
  long v15; // stack - 0x120 | stack - 0x140 | x8
  long *v16; // stack - 0x148 | x27 | x8
  unsigned long v17; // tmp_ldxn | x19 | x25 | x26 | x27 | x8
  undefined8 v18; // stack - 0x138 | stack - 0x1b8 | x0 | x19 | x2 | x23 | x3
  unsigned int *v19; // x1
  void *v20; // x1
  void *v21; // x1
  void *v22; // x1
  unsigned int v23; // w2
  unsigned long v24; // x0 | x5
  unsigned long v25; // x6
  long v26; // stack - 0x150 | stack - 0x1a8 | stack - 0x1b0 | tmp_ldxn | x1 | x10 | x20 | x21 | x23 | x8 | x9
  unsigned long v27; // x14 | x8
  unsigned long *v28; // stack - 0x158 | stack - 0x1b0 | x19 | x22 | x8 | x9
  unsigned long v29; // ram 0x1099f7578 | tmp_ldxn | tmp_stxn | x10 | x8 | x9
  long v30; // x10
  long v31; // x10 | x8
  unsigned long v32; // x13
  unsigned char v33; // b0 | d0 | h0 | s0 | w14
  unsigned long v34; // x21
  unsigned long *v35; // x22
  void *v36; // x23 | x4
  long *v37; // stack - 0x148 | x23 | x24 | x27 | x8 | x9
  void *v38; // pc | x24 | x26 | x3
  long v39; // d0 | x0 | x22 | x23 | x25
  void *v40; // pc | ram 0x1099f7590 | x1 | x24 | x26 | x3
  void *v41; // ram 0x1099f7590 | x1 | x23 | x26 | x4
  long v42; // d0 | tmp_ldxn | x1 | x28 | x8
  char v43 [16]; // d1 | q1
  unsigned long *v44; // stack - 0x158 | stack - 0x1b0 | x19 | x8 | x9
  unsigned long v45; // stack - 0x1a0
  unsigned long v46; // stack - 0x198
  unsigned long v47; // stack - 0x138 | stack - 0x188 | x9
  unsigned long v48; // stack - 0x130 | stack - 0x180 | x10 | x8
  unsigned long v49; // stack - 0x138 | stack - 0x170 | x10
  unsigned long v50; // stack - 0x130 | stack - 0x168 | x8
  unsigned long *v51; // stack - 0x158 | stack - 0x1b0 | x19 | x8 | x9
  long v52; // stack - 0x150 | x20 | x8
  unsigned long v53; // stack - 0x130 | stack - 0x168 | x10 | x8 | x9
  unsigned long v54; // stack - 0x118 | stack - 0x138 | x23
  unsigned long v55; // stack - 0x110 | stack - 0x130 | x9
  char v56 [12]; // stack - 0x104
  unsigned long v57; // stack - 0xf8
  unsigned long v58; // stack - 0x138 | stack - 0xf0 | x19 | x23
  unsigned long v59; // d0 | stack - 0xe8
  unsigned long v60; // q0 | stack - 0xe0
  unsigned long v61; // d1 | stack - 0xd8
  unsigned long v62; // q1 | stack - 0xd0
  unsigned long v63; // stack - 0xc8 | x8
  char v64 [16]; // q0 | stack - 0xa8 | stack - 0xb0 | stack - 0xf0 | stack - 0xf8 | x9
  unsigned long v65; // d0 | stack - 0xa0 | stack - 0xe8 | x12
  unsigned long v66; // q0 | stack - 0x98 | stack - 0xe0
  unsigned long v67; // d1 | stack - 0x90 | stack - 0xd8
  unsigned long v68; // q1 | stack - 0x88 | stack - 0xd0
  unsigned long v69; // stack - 0x80 | stack - 0xc8 | x8
  
  v12 = 0;
  v45 = 1;
  v46 = 0;
  v26 = *a0;
  if (0x7fffffffffffffff <= *(unsigned long *)(v26 + 0x40)) goto label_1062fa58c;
  *(unsigned long *)(v26 + 0x40) = *(unsigned long *)(v26 + 0x40) + 1;
  v29 = *(unsigned long *)(v26 + 0x60);
  v1 = (unsigned long *)(*(long *)(v26 + 0x118) + 0x68);
  v17 = *v1;
  *v1 = (v29 < v17) * v17 + (v17 <= v29) * v29;
  *(long *)(v26 + 0x40) = *(long *)(v26 + 0x40) + -1;
  v26 = *a0;
  v17 = *(unsigned long *)(v26 + 0x40);
  if (0x7fffffffffffffff <= v17) goto label_1062fa598;
  *(unsigned long *)(v26 + 0x40) = v17 + 1;
  v39 = *(long *)(v26 + 0x60);
  if (v39) {
    v38 = *(void **)(v26 + 0x48);
    v40 = &v38[8];
    v42 = *(long *)v38;
    v17 = CONCAT17(-(0 <= v42),CONCAT16(-('\0' <= (char)((unsigned long)v42 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v42 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v42 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v42 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v42 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v42 >> 8)),-('\0' <= (char)v42)))))))) & 0x8080808080808080;
    do {
      while (!v17) {
        v41 = &v40[8];
        v42 = *(long *)v40;
        v38 = &v38[-0x80];
        v17 = CONCAT17(-(0 <= v42),CONCAT16(-('\0' <= (char)((unsigned long)v42 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v42 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v42 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v42 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v42 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v42 >> 8)),-('\0' <= (char)v42)))))))) & 0x8080808080808080;
        v40 = v41;
      }
      v29 = (v17 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v17 >> 7 & 0xff00ff00ff00ff) << 8;
      v29 = (v29 & 0xffff0000ffff0000) >> 0x10 | (v29 & 0xffff0000ffff) << 0x10;
      v36 = &v38[(LZCOUNT(v29 >> 0x20 | v29 << 0x20) & 0x78U) * -2];
      v42 = *(long *)&v36[-0x10];
      v29 = *(unsigned long *)(v42 + 0x10);
      if (0x7fffffffffffffff <= v29) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
label_1062fa550:
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("dirty node must have a fetched refcountassertion failed: handle.db_rc == Some(0)assertion failed: matches!(handle.db_rc, Some(0) | None)",0x27,0x10994e570);
        goto label_1062fa568;
      }
      v19 = (unsigned int *)(v42 + 0x18);
      *(unsigned long *)(v42 + 0x10) = v29 + 1;
      if (!(*v19 & 1)) goto label_1062fa550;
      v34 = *(long *)(v42 + 0x20);
      v5 = *(int *)(v42 + 0x1c);
      if (v5) {
        v6 = *(int *)&v36[-8];
label_1062f9d90:
        if (v6) { // branch-flip
          if (v6 != 1) { // branch-flip
            v46 = 0;
            __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle9serialize(v11,v19,&v12);
            if (*(unsigned long *)v11 == -1) goto label_1062fa4dc;
            v49 = *(unsigned long *)&v11[8];
            v50 = v53;
            v10 = *(unsigned long *)v11;
            v37 = (long *)(*(long *)(*a0 + 0x118) + 0x48);
            *v37 = *v37 + 1;
            v37 = (long *)(*(long *)(*a0 + 0x118) + 0x60);
            *v37 = *v37 + v53;
            v31 = *a0;
            v37 = *(long **)(v31 + 0x110);
            if (v37) { // branch-flip
              if (*v37) goto label_1062fa574;
              v31 = v37[5] + v53;
              if (CARRY8(v37[5],v53))
                v31 = -1;
              v37[5] = v31;
              v31 = *a0;
              v24 = *(unsigned long *)(v31 + 0x110);
              v18 = *(unsigned long *)(v31 + 0x30);
              v31 = *(long *)(v31 + 0x38);
              v23 = *(unsigned int *)&v36[-4];
            }
            else {
              v24 = 0;
              v18 = *(unsigned long *)(v31 + 0x30);
              v31 = *(long *)(v31 + 0x38);
              v23 = *(unsigned int *)&v36[-4];
            }
            v10 = *(unsigned long *)v11;
            (**(void **)(v31 + 0x198))(&v9,v18,v34,v23,v5,&v10,v24);
label_1062f9ebc:
            if (v9 == -1) goto label_1062f9b04;
          }
          else {
            if (v5 == *(int *)&v36[-4]) goto label_1062f9b04;
            (**(void **)(*(long *)(*a0 + 0x38) + 0x188))(&v9,*(unsigned long *)(*a0 + 0x30),v34,*(int *)&v36[-4],v5);
            if (v9 == -1) {
              v37 = (long *)(*(long *)(*a0 + 0x118) + 0x50);
              goto label_1062f9d7c;
            }
          }
label_1062fa384:
          v65 = v59;
          v66 = v60;
          v67 = v61;
          v68 = v62;
          v69 = v63;
          *(unsigned long *)&v64[8] = v58;
          *(unsigned long *)v64 = v57;
          memcpy(&v8[4],&v56,0xc);
          *(unsigned int *)v8 = v9;
          v39 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v8);
        }
        else {
          v46 = 0;
          __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle9serialize(v11,v19,&v12);
          if (*(unsigned long *)v11 != -1) {
            v13 = *(unsigned long *)v11;
            v47 = *(unsigned long *)&v11[8];
            v48 = v53;
            v36 = (void *)(unsigned long)*(unsigned short *)(v42 + 0x48);
            if ((0xfffffffffffffff0 <= dat_1099f7578) || ((unsigned int)dat_1099f7578 >> 3 & 1))
              __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0);
            else {
              dat_1099f7578 += 0x10;
            }
            v29 = dat_1099f7578;
            v41 = dat_1099f7590;
            if (v36 < dat_1099f7590) {
              v28 = (unsigned long *)(dat_1099f7588 + (long)v36 * 0x60);
              v18 = *v28;
              v41 = (void *)v28[1];
              dat_1099f7578 -= 0x10;
              LORelease();
              if ((v29 & 0xfffffffffffffff2) == 0x12) {
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
                v36 = v41;
              }
              v37 = (long *)(*(long *)(*a0 + 0x118) + 0x40);
              *v37 = *v37 + 1;
              v37 = (long *)(*(long *)(*a0 + 0x118) + 0x60);
              *v37 = *v37 + v48;
              v31 = *a0;
              v37 = *(long **)(v31 + 0x110);
              if (v37) { // branch-flip
                if (*v37) goto label_1062fa574;
                v31 = v37[5] + v48;
                if (CARRY8(v37[5],v48))
                  v31 = -1;
                v37[5] = v31;
                v31 = *a0;
                v25 = *(unsigned long *)(v31 + 0x110);
                v24 = *(unsigned long *)(v31 + 0x30);
                v31 = *(long *)(v31 + 0x38);
              }
              else {
                v25 = 0;
                v24 = *(unsigned long *)(v31 + 0x30);
                v31 = *(long *)(v31 + 0x38);
              }
              (**(void **)(v31 + 0x178))(&v9,v24,v34,v5,v18,v41,&v13,v25);
              goto label_1062f9ebc;
            }
            goto label_1062fa5d4;
          }
label_1062fa4dc:
          *(long *)v8 = (long)(v42 + 0x20);
          v18 = *(unsigned long *)&v11[8];
          *(void **)&v8[8] = __RNvXNtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB2_6NodeIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x109434cfb,v8);
          v58 = v18;
          *(unsigned long *)v8 = (long *)0xffffffffffffffff;
          v39 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v9,v8);
        }
        *(long *)(v42 + 0x10) = *(long *)(v42 + 0x10) + -1;
        *(long *)(v26 + 0x40) = *(long *)(v26 + 0x40) + -1;
        v26 = v12;
        goto label_1062fa53c;
      }
      if (*(int *)&v36[-8]) {
        v31 = *a0;
        v29 = *(unsigned long *)(v31 + 0xe8);
        if (0x7fffffffffffffff <= v29) goto label_1062fa580;
        *(unsigned long *)(v31 + 0xe8) = v29 + 1;
        if (*(long *)(v31 + 0x108)) {
          v30 = 0;
          v3 = *(long *)(v31 + 0xf0);
          v4 = *(unsigned long *)(v31 + 0xf8);
          v33 = (unsigned long)(v34 * 0x517cc1b727220a95) >> 0x39;
          v32 = v34 * 0x517cc1b727220a95 & v4;
          *(unsigned long *)v43 = *(unsigned long *)(v3 + v32);
          *(unsigned long *)&v43[8] = 0;
          v27 = CONCAT17(-((unsigned char)(*(unsigned long *)v43 >> 0x38) == v33),CONCAT16(-((unsigned char)(*(unsigned long *)v43 >> 0x30) == v33),CONCAT15(-((unsigned char)(*(unsigned long *)v43 >> 0x28) == v33),CONCAT14(-((unsigned char)(*(unsigned long *)v43 >> 0x20) == v33),CONCAT13(-((unsigned char)(*(unsigned long *)v43 >> 0x18) == v33),CONCAT12(-((unsigned char)(*(unsigned long *)v43 >> 0x10) == v33),CONCAT11(-((unsigned char)(*(unsigned long *)v43 >> 8) == v33),-((unsigned char)*(unsigned long *)v43 == v33)))))))) & 0x8080808080808080;
          while( true ) {
            if (v27) {
              v7 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
              v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
              if (v34 != *(long *)(v3 + (v32 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v4) * -8 + -8)) {
                v27 = v27 - 1 & v27;
                continue;
              }
              *(unsigned long *)(v31 + 0xe8) = v29;
              v6 = *(int *)&v36[-8];
              goto label_1062f9d90;
            }
            if (NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v43,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v43,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v43,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v43,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v43,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v43,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v43,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v43,0) == '\xff')))))))),1) & 1) break;
            v30 += 8;
            v32 = v32 + v30 & v4;
            *(unsigned long *)v43 = *(unsigned long *)(v3 + v32);
            *(unsigned long *)&v43[8] = 0;
            v27 = CONCAT17(-((unsigned char)(*(unsigned long *)v43 >> 0x38) == v33),CONCAT16(-((unsigned char)(*(unsigned long *)v43 >> 0x30) == v33),CONCAT15(-((unsigned char)(*(unsigned long *)v43 >> 0x28) == v33),CONCAT14(-((unsigned char)(*(unsigned long *)v43 >> 0x20) == v33),CONCAT13(-((unsigned char)(*(unsigned long *)v43 >> 0x18) == v33),CONCAT12(-((unsigned char)(*(unsigned long *)v43 >> 0x10) == v33),CONCAT11(-((unsigned char)(*(unsigned long *)v43 >> 8) == v33),-((unsigned char)*(unsigned long *)v43 == v33)))))))) & 0x8080808080808080;
          }
        }
        *(unsigned long *)(v31 + 0xe8) = v29;
        (**(void **)(*(long *)(*a0 + 0x38) + 0x168))(&v9,*(unsigned long *)(*a0 + 0x30),v34);
        if (v9 != -1) goto label_1062fa384;
        v37 = (long *)(*(long *)(*a0 + 0x118) + 0x58);
label_1062f9d7c:
        *v37 = *v37 + 1;
label_1062f9b04:
        v29 = *(long *)(v42 + 0x10) - 1;
      }
      v17 = v17 - 1 & v17;
      *(unsigned long *)(v42 + 0x10) = v29;
      v39 -= 1;
    } while (v39);
    v17 = *(long *)(v26 + 0x40) - 1;
  }
  *(unsigned long *)(v26 + 0x40) = v17;
  v26 = *a0;
  if (0x7fffffffffffffff <= *(unsigned long *)(v26 + 0x68)) goto label_1062fa5a4;
  *(unsigned long *)(v26 + 0x68) = *(unsigned long *)(v26 + 0x68) + 1;
  *(long **)v8 = *(long **)(v26 + 0x70);
  v39 = **(long **)v8;
  v65 = *(unsigned long *)(v26 + 0x88);
  *(unsigned long *)&v8[8] = (void *)(CONCAT17(-(0 <= v39),CONCAT16(-('\0' <= (char)((unsigned long)v39 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v39 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v39 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v39 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v39 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v39 >> 8)),-('\0' <= (char)v39)))))))) & 0x8080808080808080);
  *(unsigned long *)&v64[8] = (long)*(long **)v8 + *(long *)(v26 + 0x78) + 1;
  *(unsigned long *)v64 = (unsigned long)&(*(long **)v8)[1];
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EEE9from_iterB17_(&v14,v8);
  *(long *)(v26 + 0x68) = *(long *)(v26 + 0x68) + -1;
  v26 = *a0;
  if (0x7fffffffffffffff <= *(unsigned long *)(v26 + 0x40)) goto label_1062fa5b0;
  if (*(unsigned long *)(v26 + 0x68) <= 0x7ffffffffffffffe) {
    v17 = *(unsigned long *)(v26 + 0x90);
    if (v17 <= 0x7ffffffffffffffe) {
      *(unsigned long *)(v26 + 0x90) = v17 + 1;
      v39 = *(long *)(v26 + 0xb0);
      if (v39) {
        v37 = *(long **)(v26 + 0x98);
        v38 = (void *)&v37[1];
        v42 = *v37;
        v17 = CONCAT17(-(0 <= v42),CONCAT16(-('\0' <= (char)((unsigned long)v42 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v42 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v42 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v42 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v42 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v42 >> 8)),-('\0' <= (char)v42)))))))) & 0x8080808080808080;
label_1062f9fac:
        while (!v17) {
          v40 = &v38[8];
          v42 = *(long *)v38;
          v37 = &v37[-0x10];
          v17 = CONCAT17(-(0 <= v42),CONCAT16(-('\0' <= (char)((unsigned long)v42 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v42 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v42 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v42 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v42 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v42 >> 8)),-('\0' <= (char)v42)))))))) & 0x8080808080808080;
          v38 = v40;
        }
        v29 = (v17 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v17 >> 7 & 0xff00ff00ff00ff) << 8;
        v29 = (v29 & 0xffff0000ffff0000) >> 0x10 | (v29 & 0xffff0000ffff) << 0x10;
        *(unsigned __int128 *)v11 = *(char (*)[16])((long)v37 + (LZCOUNT(v29 >> 0x20 | v29 << 0x20) & 0x78U) * -2 + -0x10);
        (**(void **)(*(long *)(*a0 + 0x38) + 0x1a8))(&v9,*(unsigned long *)(*a0 + 0x30),v11);
        if (v9 == -1) goto label_1062fa008;
        v65 = v59;
        v66 = v60;
        v67 = v61;
        v68 = v62;
        v69 = v63;
        *(unsigned long *)&v64[8] = v58;
        *(unsigned long *)v64 = v57;
        memcpy(&v8[4],&v56,0xc);
        *(unsigned int *)v8 = v9;
        v39 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v8);
        *(long *)(v26 + 0x90) = *(long *)(v26 + 0x90) + -1;
        if (v52) {
          v28 = v51;
          v26 = v52;
          do {
            v42 = *(long *)*v28;
            *(long *)*v28 = v42 + -1;
            LORelease();
            if (v42 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v28);
            }
            v28 = &v28[1];
            v26 -= 1;
          } while (v26);
        }
        v26 = v12;
        if (v14) {
          v44 = v51;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v14 << 3,8); // crossjump-dupe
          v26 = v12;
        }
        goto label_1062fa53c;
      }
      goto label_1062fa020;
    }
    goto label_1062fa5c8;
  }
  goto label_1062fa5bc;
label_1062fa008:
  v17 = v17 - 1 & v17;
  v39 -= 1;
  if (!v39) goto label_1062fa018;
  goto label_1062f9fac;
label_1062fa018:
  v17 = *(long *)(v26 + 0x90) - 1;
label_1062fa020:
  *(unsigned long *)(v26 + 0x90) = v17;
  v44 = v51;
  if (v52) {
    v17 = v52 * 8 - 8;
    v28 = v51;
    do {
      v35 = &v28[1];
      v36 = (void *)0xffffffffffffffff;
      v37 = (long *)*v28;
      v46 = 0;
      v16 = v37;
      if (v37[2]) goto label_1062fa568;
      v37[2] = -1;
      v38 = (void *)(unsigned long)*(unsigned short *)&v37[6];
      v26 = v37[3];
      if (0xfffffffffffffff0 <= dat_1099f7578 || dat_1099f7578 & 8) // branch-flip
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0);
      else {
        dat_1099f7578 += 0x10;
      }
      v29 = dat_1099f7578;
      v40 = dat_1099f7590;
      if (dat_1099f7590 <= v38) goto label_1062fa5e4;
      v40 = *(void **)(dat_1099f7588 + (long)v38 * 0x60 + 0x58);
      dat_1099f7578 -= 0x10;
      LORelease();
      if ((v29 & 0xfffffffffffffff2) != 0x12) {
        if (!v40) goto label_1062fa108;
label_1062fa0f8:
        v39 = (*v40)(v26,a0);
        if (!v39) goto label_1062fa108;
label_1062fa420:
        v37[2] = v37[2] + 1;
        v26 = *v16;
        *v16 = v26 + -1;
        LORelease();
        if (v26 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v16);
        }
        if (v17) {
          v17 >>= 3;
          do {
            v26 = *(long *)*v35;
            *(long *)*v35 = v26 + -1;
            LORelease();
            if (v26 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v35);
            }
            v35 = &v35[1];
            v17 -= 1;
          } while (v17);
        }
        v26 = v12;
        if (v14) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v14 << 3,8);
          v26 = v12;
        }
label_1062fa53c:
        v12 = v26;
        if (!v26)
          return v39;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v26,1); // return-dupe
        return v39;
      }
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
      if (v40) goto label_1062fa0f8;
label_1062fa108:
      v38 = (void *)(unsigned long)*(unsigned short *)&v37[6];
      v26 = v37[3];
      if ((0xfffffffffffffff0 <= dat_1099f7578) || ((unsigned int)dat_1099f7578 >> 3 & 1))
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0);
      else {
        dat_1099f7578 += 0x10;
      }
      v40 = dat_1099f7590;
      if (dat_1099f7590 <= v38) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v38,v40,0x10994d590); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v38 = *(void **)(dat_1099f7588 + (long)v38 * 0x60 + 0x20);
      v29 = dat_1099f7578 - 0x10;
      LORelease();
      v27 = dat_1099f7578 & 0xfffffffffffffff2;
      dat_1099f7578 = v29;
      if (v27 == 0x12)
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES);
      (*v38)(v11,v26,&v12);
      v18 = *(unsigned long *)&v11[8];
      if (*(unsigned long *)v11 == -1) {
        *(long **)v8 = &v37[4];
        *(void **)&v8[8] = __RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x109434d17,v8);
        v58 = v18;
        *(unsigned long *)v8 = (long *)0xffffffffffffffff;
        v39 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v9,v8);
        goto label_1062fa420;
      }
      v15 = *(unsigned long *)v11;
      v54 = *(unsigned long *)&v11[8];
      v55 = v53;
      v36 = (void *)(unsigned long)*(unsigned short *)&v37[6];
      if ((0xfffffffffffffff0 <= dat_1099f7578) || ((unsigned int)dat_1099f7578 >> 3 & 1))
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(NODE_TYPES,0);
      else {
        dat_1099f7578 += 0x10;
      }
      v29 = dat_1099f7578;
      v41 = dat_1099f7590;
      if (dat_1099f7590 <= v36) goto label_1062fa5d4;
      v28 = (unsigned long *)(dat_1099f7588 + (long)v36 * 0x60);
      v18 = *v28;
      v40 = (void *)v28[1];
      dat_1099f7578 -= 0x10;
      LORelease();
      if ((v29 & 0xfffffffffffffff2) == 0x12) {
        __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(NODE_TYPES,dat_1099f7590,v18);
        v38 = v40;
      }
      v2 = (long *)(*(long *)(*a0 + 0x118) + 0x70);
      *v2 = *v2 + 1;
      v2 = (long *)(*(long *)(*a0 + 0x118) + 0x78);
      *v2 = *v2 + v55;
      *(unsigned __int128 *)v8 = *(char (*)[16])&v37[4];
      (**(void **)(*(long *)(*a0 + 0x38) + 0x1a0))(&v9,*(unsigned long *)(*a0 + 0x30),v8,v18,v40,&v15,(unsigned char)((char *)v37)[0x32]);
      if (v9 != -1) {
        v65 = v59;
        v66 = v60;
        v67 = v61;
        v68 = v62;
        v69 = v63;
        *(unsigned long *)&v64[8] = v58;
        *(unsigned long *)v64 = v57;
        memcpy(&v8[4],&v56,0xc);
        *(unsigned int *)v8 = v9;
        v39 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v8);
        goto label_1062fa420;
      }
      v37[2] = v37[2] + 1;
      v26 = *v16;
      *v16 = v26 + -1;
      LORelease();
      if (v26 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v16);
      }
      v17 -= 8;
      v28 = v35;
    } while (v17 != 0xfffffffffffffff8);
  }
  if (v14)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v14 << 3,8);
  v39 = 0;
  v26 = v12;
  if (v12)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v26,1);
  return v39;
label_1062fa568:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994d680);
label_1062fa574:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994d5f0);
label_1062fa580:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e588);
label_1062fa58c:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e4e0);
label_1062fa598:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e4f8);
label_1062fa5a4:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e510);
label_1062fa5b0:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e528);
label_1062fa5bc:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e540);
label_1062fa5c8:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e558);
  v41 = v20;
label_1062fa5d4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v36,v41,0x10994d5a8);
  v40 = v21;
label_1062fa5e4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v38,v40,0x10994d560);
  v40 = v22;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v38,v40,0x10994d590);
}
