// Generated c pseudocode; not original source.
// Address: 0x106286d5c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext16register_changes(void *a0)
{
  unsigned long v1; // x12
  unsigned char v2; // tmp
  char v3 [16]; // d0 | q0 | stack - 0x54 | stack - 0x58 | stack - 0x60 | stack - 0x80
  long v4; // d0 | stack - 0x60 | stack - 0x80 | x10
  long *v5; // x8
  unsigned long v6; // d1 | x14
  unsigned long v7; // d0 | x15
  long *v8; // d0 | stack - 0x50 | x0 | x11 | x20
  long v9; // d0 | d1 | x16 | x21
  char v10 [16]; // d0 | q0
  long v11; // d0
  long v12; // q0 | stack - 0x78
  unsigned int v13; // stack - 0x58 | w9
  unsigned int v14; // stack - 0x54 | stack - 0x7d | w8 | w9
  long *v15; // d0 | stack - 0x50 | stack - 0x70 | x20 | x8 | x9
  long v16; // q0 | stack - 0x48 | x19
  long *v17; // stack - 0x40 | x8
  unsigned long v18; // stack - 0x38 | x13
  
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtB13_6client17RegisterObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(&v4,((long *)a0)[1] + 0x318);
  if ((char)v13 != '\xff') { // branch-flip
    v8 = (long *)*v17;
    v1 = v17[1];
    v6 = v1 & v18;
    v9 = *(long *)((long)v8 + v6);
    v7 = CONCAT17(-(v9 < 0),CONCAT16(-((char)((unsigned long)v9 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v9 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v9 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v9 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v9 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v9 >> 8) < '\0'),-((char)v9 < '\0'))))))));
    if (!v7) {
      v9 = 8;
      do {
        v6 = v6 + v9 & v1;
        v11 = *(long *)((long)v8 + v6);
        v7 = CONCAT17(-(v11 < 0),CONCAT16(-((char)((unsigned long)v11 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v11 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v11 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v11 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v11 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v11 >> 8) < '\0'),-((char)v11 < '\0'))))))));
        v9 += 8;
      } while (!v7);
    }
    v7 = (v7 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v7 & 0x5555555555555555) << 1;
    v7 = (v7 & 0xcccccccccccccccc) >> 2 | (v7 & 0x3333333333333333) << 2;
    v7 = (v7 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v7 & 0xf0f0f0f0f0f0f0f) << 4;
    v7 = (v7 & 0xff00ff00ff00ff00) >> 8 | (v7 & 0xff00ff00ff00ff) << 8;
    v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
    v7 = v6 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v1;
    v6 = ((char *)v8)[v7];
    if ('\0' <= ((char *)v8)[v7]) {
      v9 = *v8;
      v6 = CONCAT17(-(v9 < 0),CONCAT16(-((char)((unsigned long)v9 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v9 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v9 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v9 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v9 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v9 >> 8) < '\0'),-((char)v9 < '\0'))))))));
      v6 = (v6 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v6 & 0x5555555555555555) << 1;
      v6 = (v6 & 0xcccccccccccccccc) >> 2 | (v6 & 0x3333333333333333) << 2;
      v6 = (v6 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v6 & 0xf0f0f0f0f0f0f0f) << 4;
      v6 = (v6 & 0xff00ff00ff00ff00) >> 8 | (v6 & 0xff00ff00ff00ff) << 8;
      v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
      v7 = (unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 3;
      v6 = ((unsigned char *)v8)[v7];
    }
    v2 = v18 >> 0x38;
    ((unsigned char *)v8)[v7] = v2 >> 1;
    ((unsigned char *)v8)[(v7 - 8 & v1) + 8] = v2 >> 1;
    v8 = &v8[v7 * -7];
    v8[-7] = v4;
    *(char *)&v8[-6] = v13;
    *(int *)((long)v8 + -0x2f) = (int)CONCAT43(v14,(undefined3)((unsigned int)v13 >> 8));
    ((unsigned int *)v8)[-0xb] = v14;
    v8[-5] = (long)v15;
    v8[-4] = v16;
    v8[-3] = 0;
    v8[-2] = 8;
    v8[-1] = 0;
    *(long *)v10 = v17[2] - (v6 & 1);
    *(long *)&v10[8] = v17[3] + 1;
    *(char (*)[16])&v17[2] = *(unsigned __int128 *)v10;
  }
  else {
    v8 = v15;
  }
  __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc7channeluECs3D23YHuNlAj_7deltadb(&v4,1);
  *(unsigned int *)&v3[8] = v13;
  *(unsigned long *)v3 = v4;
  *(unsigned int *)&v3[0xc] = v14;
  v9 = v8[-1];
  if (v9 == v8[-3])
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&v8[-3]);
  v5 = (long *)(v8[-2] + v9 * 0x18);
  v12 = SUB168(*(unsigned __int128 *)v3,8);
  *v5 = v4;
  v5[1] = v12;
  v5[2] = (long)v15;
  v8[-1] = v9 + 1;
  return v16;
}
