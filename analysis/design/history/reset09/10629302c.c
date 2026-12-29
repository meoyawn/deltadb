// Generated c pseudocode; not original source.
// Address: 0x10629302c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19mark_timeline_dirty(void *a0,unsigned long a1,long *a2)
{
  unsigned char v1; // w23
  char v2; // w26
  long v3; // stack - 0x98 | x10 | x25
  long *v4; // x8
  char v5; // w9
  long v6; // x10
  long *v7; // x11
  long *v8; // x11
  unsigned long v9; // x12
  unsigned long v10; // x13
  unsigned long v11; // stack - 0x88 | x13 | x24
  unsigned long v12; // d1 | x14
  unsigned long v13; // x14
  unsigned long v14; // d0 | x15
  void *v15; // x0 | x19
  long *v16; // x2 | x20
  long v17; // d0 | d1 | x16 | x21 | x23 | x8
  unsigned long *v18; // x23 | x26
  unsigned char v19; // d0 | tmps1
  unsigned char v20; // d0 | tmps1 | tmps2
  undefined3 v21; // s0
  unsigned int v22; // s0 | tmps1 | tmps2
  unsigned int v23; // s0 | tmps1 | tmps2
  long v24; // d0 | q1 | x22 | x23
  long v25; // d2
  long v26; // q2
  undefined3 v27; // s8
  unsigned int v28; // stack - 0x90 | w9
  unsigned int v29; // stack - 0x65 | stack - 0x8c | w8
  unsigned long v30; // d0 | stack - 0x88 | x22 | x24
  long v31; // q0 | stack - 0x80
  long *v32; // stack - 0x78 | x8
  unsigned long v33; // stack - 0x70 | x12
  unsigned int v34; // stack - 0x68 | w9
  undefined3 v35; // stack - 0x64
  
  if (((long *)a0)[0x12]) { // branch-flip
    v15 = a0;
    if (((long *)a0)[0x15]) goto label_1062932b4;
    ((unsigned long *)a0)[0x15] = 0xffffffffffffffff;
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtB13_7history3dag18DirtyTimelineStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(&v3,(long)a0 + 0xb0);
    if ((char)v28 == '\x02') {
      v11 = v30;
      v1 = ((unsigned char *)a2)[0x1c];
      v2 = ((char *)a2)[0x1d];
      v22 = *(unsigned int *)&a2[3];
      v27 = CONCAT12((char)((unsigned int)v22 >> 8),(short)v22) & 0xff00ff;
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7history3dag12EpochVersionENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBL_(&v3,a2);
      v23 = *(unsigned int *)(v11 - 8);
      v19 = (unsigned int)v23 >> 0x10;
      v20 = (unsigned int)v23 >> 0x18;
      v21 = (undefined3)CONCAT52((undefined5)(CONCAT16(v20,(undefined6)CONCAT14(v19,(unsigned int)CONCAT12((char)((unsigned int)v23 >> 8),(short)v23))) >> 0x10),(short)v23) & 0xff00ff;
      *(unsigned int *)(v11 - 8) = CONCAT13(v20 | (unsigned char)((unsigned int)v22 >> 0x18),CONCAT12(v19 | (unsigned char)((unsigned int)v22 >> 0x10),CONCAT11((unsigned char)(v21 >> 0x10) | (unsigned char)(v27 >> 0x10),(unsigned char)v21 | (unsigned char)v27)));
      *(unsigned char *)(v11 - 4) = *(unsigned char *)(v11 - 4) | v1;
      if (v2 == '\x01') {
        *(char *)(v11 - 3) = 1;
        v17 = *(long *)(v11 - 0x18);
        v24 = *(long *)(v11 - 0x10);
        *(unsigned long *)(v11 - 0x10) = 0;
        if (v24) {
          v18 = (unsigned long *)(v17 + 0x20);
          do {
            if (2 <= *v18)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18[-4],*v18 << 5,8);
            v18 = &v18[7];
            v24 -= 1;
          } while (v24);
        }
      }
      v17 = *(long *)(v11 - 0x10);
      if (v30 <= (unsigned long)(*(long *)(v11 - 0x20) - v17)) { // branch-flip
        if (v30) goto label_1062931dc;
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(v11 - 0x20,v17,v30,8,0x38);
        v17 = *(long *)(v11 - 0x10);
label_1062931dc:
        memcpy((void *)(*(long *)(v11 - 0x18) + v17 * 0x38),(void *)CONCAT44(v29,v28),v30 * 0x38);
      }
      *(unsigned long *)(v11 - 0x10) = v17 + v30;
      if (v3)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((void *)CONCAT44(v29,v28),v3 * 0x38,8);
      v17 = a2[1];
      v24 = a2[2];
      if (v24) {
        v18 = (unsigned long *)(v17 + 0x20);
        do {
          if (2 <= *v18)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18[-4],*v18 << 5,8);
          v18 = &v18[7];
          v24 -= 1;
        } while (v24);
      }
      if (*a2)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,*a2 * 0x38,8);
      goto label_106293270;
    }
    v35 = (undefined3)((unsigned int)v29 >> 8);
    v34._0_3_ = (undefined3)((unsigned int)v28 >> 8);
    ((char *)&v34)[3] = (char)v29;
    v8 = (long *)*v32;
    v11 = v32[1];
    v12 = v11 & v33;
    v17 = *(long *)((long)v8 + v12);
    v14 = CONCAT17(-(v17 < 0),CONCAT16(-((char)((unsigned long)v17 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v17 >> 8) < '\0'),-((char)v17 < '\0'))))))));
    v16 = a2;
    if (!v14) goto label_1062932c0;
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bb88);
label_1062932b4:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994bba0);
    v32 = v4;
    v3 = v6;
    v8 = v7;
    v33 = v9;
    v11 = v10;
    v12 = v13;
    *(char *)&v28 = v5;
label_1062932c0:
    v17 = 8;
    do {
      v12 = v12 + v17 & v11;
      v24 = *(long *)((long)v8 + v12);
      v14 = CONCAT17(-(v24 < 0),CONCAT16(-((char)((unsigned long)v24 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v24 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v24 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v24 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v24 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v24 >> 8) < '\0'),-((char)v24 < '\0'))))))));
      v17 += 8;
    } while (!v14);
  }
  v14 = (v14 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v14 & 0x5555555555555555) << 1;
  v14 = (v14 & 0xcccccccccccccccc) >> 2 | (v14 & 0x3333333333333333) << 2;
  v14 = (v14 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v14 & 0xf0f0f0f0f0f0f0f) << 4;
  v14 = (v14 & 0xff00ff00ff00ff00) >> 8 | (v14 & 0xff00ff00ff00ff) << 8;
  v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
  v12 = v12 + ((unsigned long)LZCOUNT(v14 >> 0x20 | v14 << 0x20) >> 3) & v11;
  v14 = ((char *)v8)[v12];
  if ('\0' <= ((char *)v8)[v12]) {
    v17 = *v8;
    v12 = CONCAT17(-(v17 < 0),CONCAT16(-((char)((unsigned long)v17 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v17 >> 8) < '\0'),-((char)v17 < '\0'))))))));
    v12 = (v12 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v12 & 0x5555555555555555) << 1;
    v12 = (v12 & 0xcccccccccccccccc) >> 2 | (v12 & 0x3333333333333333) << 2;
    v12 = (v12 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v12 & 0xf0f0f0f0f0f0f0f) << 4;
    v12 = (v12 & 0xff00ff00ff00ff00) >> 8 | (v12 & 0xff00ff00ff00ff) << 8;
    v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
    v12 = (unsigned long)LZCOUNT(v12 >> 0x20 | v12 << 0x20) >> 3;
    v14 = ((unsigned char *)v8)[v12];
  }
  v1 = v33 >> 0x38;
  ((unsigned char *)v8)[v12] = v1 >> 1;
  ((unsigned char *)v8)[(v12 - 8 & v11) + 8] = v1 >> 1;
  v8[v12 * -8 + -8] = v3;
  *(char *)&v8[v12 * -8 + -7] = v28;
  *(unsigned int *)((long)v8 + v12 * -0x40 + -0x37) = v34;
  *(unsigned int *)((long)v8 + v12 * -0x40 + -0x34) = CONCAT31(v35,((char *)&v34)[3]);
  v17 = *v16;
  v24 = v16[1];
  v25 = v16[2];
  v26 = v16[3];
  v8[v12 * -8 + -6] = v30;
  v8[v12 * -8 + -5] = v31;
  v8[v12 * -8 + -4] = v17;
  v8[v12 * -8 + -3] = v24;
  v8[v12 * -8 + -2] = v25;
  v8[v12 * -8 + -1] = v26;
  v32[2] = v32[2] - (v14 & 1);
  v32[3] = v32[3] + 1;
label_106293270:
  ((long *)v15)[0x15] = ((long *)v15)[0x15] + 1;
  return;
}
