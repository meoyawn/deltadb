// Generated c pseudocode; not original source.
// Address: 0x106297b04; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag26set_timeline_fork_metadata(unsigned long a0,char (*a1)[16],char (*a2)[16])
{
  unsigned char v1; // tmp
  char v2 [16]; // stack - 0x78
  long v3; // d2 | ram 0x109948810
  long v4; // q2 | ram 0x109948818
  char v5; // stack - 0x68 | w9
  char v6 [16]; // q0 | stack - 0x90
  char v7 [16]; // q0 | stack - 0x38 | stack - 0x70 | w8 | w9 | x10
  long v8; // d0 | d1 | ram 0x109948800 | x0 | x16 | x22
  long *v9; // x8
  char v10; // w9
  long v11; // x10
  long *v12; // x11
  long *v13; // x11
  unsigned long v14; // x12
  unsigned long v15; // x12
  unsigned long v16; // x13
  unsigned long v17; // x14
  unsigned long v18; // d1 | x14
  unsigned long v19; // d0 | x15
  long v20; // d0 | q1 | ram 0x109948808
  unsigned long v21; // d0 | q0
  unsigned long v22; // d1 | q0
  unsigned long v23; // q1
  char v24 [16]; // q1 | s0 | stack - 0x78 | stack - 0x80
  char v25 [16]; // d0 | q0 | q1 | stack - 0x60 | x11
  long *v26; // stack - 0x50 | x8
  unsigned long v27; // stack - 0x48 | x13
  unsigned int v28; // stack - 0x38 | stack - 0x67 | w8 | w9
  undefined3 v29; // stack - 0x34
  
  v8 = __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(a0);
  *(unsigned __int128 *)v6 = *a2;
  *(unsigned __int128 *)v24 = a2[1];
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetBZ_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB2F_E11rustc_entryB13_(v7,v8 + 0x40,v6);
  if (v7[8] != '\x02') {
    v29 = SUB163(*(unsigned __int128 *)v7,0xd);
    v13 = (long *)*v26;
    v15 = v26[1];
    v18 = v15 & v27;
    v8 = *(long *)((long)v13 + v18);
    v19 = CONCAT17(-(v8 < 0),CONCAT16(-((char)((unsigned long)v8 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v8 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v8 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v8 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v8 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v8 >> 8) < '\0'),-((char)v8 < '\0'))))))));
    v28 = *(unsigned int *)&v7[9];
    v5 = v7[8];
    if (!v19) goto label_106297ce4;
    while( true ) {
      v19 = (v19 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v19 & 0x5555555555555555) << 1;
      v19 = (v19 & 0xcccccccccccccccc) >> 2 | (v19 & 0x3333333333333333) << 2;
      v19 = (v19 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v19 & 0xf0f0f0f0f0f0f0f) << 4;
      v19 = (v19 & 0xff00ff00ff00ff00) >> 8 | (v19 & 0xff00ff00ff00ff) << 8;
      v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
      v19 = v18 + ((unsigned long)LZCOUNT(v19 >> 0x20 | v19 << 0x20) >> 3) & v15;
      v18 = ((char *)v13)[v19];
      if ('\0' <= ((char *)v13)[v19]) {
        v8 = *v13;
        v18 = CONCAT17(-(v8 < 0),CONCAT16(-((char)((unsigned long)v8 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v8 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v8 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v8 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v8 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v8 >> 8) < '\0'),-((char)v8 < '\0'))))))));
        v18 = (v18 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v18 & 0x5555555555555555) << 1;
        v18 = (v18 & 0xcccccccccccccccc) >> 2 | (v18 & 0x3333333333333333) << 2;
        v18 = (v18 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v18 & 0xf0f0f0f0f0f0f0f) << 4;
        v18 = (v18 & 0xff00ff00ff00ff00) >> 8 | (v18 & 0xff00ff00ff00ff) << 8;
        v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
        v19 = (unsigned long)LZCOUNT(v18 >> 0x20 | v18 << 0x20) >> 3;
        v18 = ((unsigned char *)v13)[v19];
      }
      v1 = v27 >> 0x38;
      ((unsigned char *)v13)[v19] = v1 >> 1;
      ((unsigned char *)v13)[(v19 - 8 & v15) + 8] = v1 >> 1;
      v13 = &v13[v19 * -8];
      v13[-8] = *(long *)v7;
      *(char *)&v13[-7] = v7[8];
      *(unsigned int *)((long)v13 + -0x37) = v28;
      ((unsigned int *)v13)[-0xd] = CONCAT31(v29,((char *)&v28)[3]);
      v4 = dat_109948818;
      v3 = dat_109948810;
      v20 = dat_109948808;
      v8 = dat_109948800;
      v13[-6] = *(unsigned long *)v25;
      v13[-5] = *(unsigned long *)&v25[8];
      v13[-4] = v8;
      v13[-3] = v20;
      v13[-2] = v3;
      v13[-1] = v4;
      v26[2] = v26[2] - (v18 & 1);
      v26[3] = v26[3] + 1;
label_106297c00:
      *(unsigned __int128 *)v7 = *a1;
      *(unsigned __int128 *)v25 = a1[1];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v13[-4],v7);
      v8 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(a0),a1);
      if (v8) break;
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("fork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bc30);
      v26 = v9;
      *(long *)v7 = v11;
      v13 = v12;
      v15 = v14;
      v27 = v16;
      v18 = v17;
      v5 = v10;
label_106297ce4:
      v7[8] = v5;
      v8 = 8;
      do {
        v18 = v18 + v8 & v15;
        v20 = *(long *)((long)v13 + v18);
        v19 = CONCAT17(-(v20 < 0),CONCAT16(-((char)((unsigned long)v20 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v20 >> 8) < '\0'),-((char)v20 < '\0'))))))));
        v8 += 8;
      } while (!v19);
    }
    if (*(char *)(v8 + 0x98) != '\x02') {
      if (2 <= *(unsigned long *)(v8 + 0xf0))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v8 + 0xd0),*(unsigned long *)(v8 + 0xf0) << 5,8);
      (**(void **)(*(long *)(v8 + 0xb0) + 0x20))(*(unsigned long *)(v8 + 200),*(unsigned long *)(v8 + 0xb8),*(unsigned long *)(v8 + 0xc0));
    }
    v21 = *(unsigned long *)&a2[4][8];
    v22 = *(unsigned long *)a2[5];
    v23 = *(unsigned long *)&a2[5][8];
    *(unsigned long *)(v8 + 0xd0) = *(unsigned long *)a2[4];
    *(unsigned long *)(v8 + 0xd8) = v21;
    *(unsigned long *)(v8 + 0xe0) = v22;
    *(unsigned long *)(v8 + 0xe8) = v23;
    v21 = *(unsigned long *)&a2[6][8];
    *(unsigned long *)(v8 + 0xf0) = *(unsigned long *)a2[6];
    *(unsigned long *)(v8 + 0xf8) = v21;
    v21 = ((unsigned long *)*a2)[1];
    v22 = *(unsigned long *)a2[1];
    v23 = *(unsigned long *)&a2[1][8];
    *(unsigned long *)(v8 + 0x90) = *(unsigned long *)*a2;
    *(unsigned long *)(v8 + 0x98) = v21;
    *(unsigned long *)(v8 + 0xa0) = v22;
    *(unsigned long *)(v8 + 0xa8) = v23;
    v23 = *(unsigned long *)&a2[2][8];
    v21 = *(unsigned long *)a2[3];
    v22 = *(unsigned long *)&a2[3][8];
    *(unsigned long *)(v8 + 0xb0) = *(unsigned long *)a2[2];
    *(unsigned long *)(v8 + 0xb8) = v23;
    *(unsigned long *)(v8 + 0xc0) = v21;
    *(unsigned long *)(v8 + 200) = v22;
    *(unsigned int *)&v24[8] = (int)dat_107811d08;
    *(unsigned short *)&v24[0xc] = 0;
    *(unsigned __int128 *)v6 = ZEXT816(8) << 0x40;
    *(unsigned long *)&v2[8] = 0;
    *(unsigned long *)v2 = *(unsigned long *)&v24[8];
    *(unsigned __int128 *)v24 = *(unsigned __int128 *)v2 << 0x40;
    *(unsigned __int128 *)v7 = *a1;
    *(unsigned __int128 *)v25 = a1[1];
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19mark_timeline_dirty(a0,v7,v6);
    return;
  }
  v13 = (long *)*(unsigned long *)v25;
  goto label_106297c00;
}
