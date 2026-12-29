// Generated c pseudocode; not original source.
// Address: 0x10628e7c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16contains_version(void *a0,char (*a1)[16])
{
  unsigned long v1; // x12 | x16 | x8
  char v2; // w17
  int v3; // tmp
  char v4 [16]; // q0 | stack - 0x70
  char v5 [16]; // q0 | stack - 0x50
  bool v6; // tmpzr | w20 | zr
  long v7; // x9
  long v8; // d0 | x10 | x15 | x23
  long *v9; // x10 | x11
  long *v10; // x11
  long *v11; // x11 | x14
  unsigned long v12; // x12 | x15 | x16 | x17 | x8
  unsigned long v13; // x13
  char (*v14)[16]; // x1 | x14 | x22
  char (*v15)[16]; // x22
  char v16 [16]; // q1 | stack - 0x60
  
  v12 = *(unsigned long *)a1[2];
  v1 = ((unsigned long *)*a1)[1];
  if (v12 <= 1)
    v1 = v12;
  if (v1) { // branch-flip
    v8 = ((long *)a0)[0x12];
    if (!v8)
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v7 = *(long *)(v8 + 0xa8);
    v14 = *(char (**)[16])*a1; // branch-flip
    if (v7) {
      v9 = *(long **)(v8 + 0x90);
      v10 = &v9[1];
      v8 = *v9;
      v13 = CONCAT17(-(0 <= v8),CONCAT16(-('\0' <= (char)((unsigned long)v8 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v8 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v8 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v8 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v8 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v8 >> 8)),-('\0' <= (char)v8)))))))) & 0x8080808080808080;
      if (v12 <= 1)
        v14 = a1;
      do {
        while (!v13) {
          v11 = &v10[1];
          v8 = *v10;
          v9 = &v9[-0x48];
          v13 = CONCAT17(-(0 <= v8),CONCAT16(-('\0' <= (char)((unsigned long)v8 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v8 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v8 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v8 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v8 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v8 >> 8)),-('\0' <= (char)v8)))))))) & 0x8080808080808080;
          v10 = v11;
        }
        v12 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
        v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
        v3 = (unsigned long)LZCOUNT(v12 >> 0x20 | v12 << 0x20) >> 3;
        v12 = v9[-v3 * 9L + -4];
        v11 = (long *)v9[-v3 * 9L + -5];
        if ((unsigned long)v9[-v3 * 9L + -1] <= 1) {
          v12 = v9[-v3 * 9L + -1];
          v11 = &v9[-v3 * 9L + -5];
        }
        if (v12 == v1) {
          v8 = 0;
          v12 = v1;
          while ((*(long *)((long)v11 + v8) == *(long *)((long)*v14 + v8) && (v2 = ((char *)v11)[v8 + 8], v2 == ((char *)*v14)[v8 + 8]))) {
            if (v2) { // branch-flip
              if (*(long *)((long)v11 + v8 + 0x11) != *(long *)&v14[1][v8 + 1] || *(long *)((long)v11 + v8 + 9) != *(long *)((long)*v14 + v8 + 9)) break;
            }
            else if ((*(long *)((long)v11 + v8 + 9) != *(long *)((long)*v14 + v8 + 9) || *(long *)((long)v11 + v8 + 0x11) != *(long *)&v14[1][v8 + 1]) || *(int *)((long)v11 + v8 + 0x19) != *(int *)&v14[1][v8 + 9]) break;
            v8 += 0x20;
            v12 -= 1;
            if (!v12) {
              v6 = 1;
              return v6;
            }
          }
        }
        v13 = v13 - 1 & v13;
        v7 -= 1;
      } while (v7);
    }
    else if (v12 <= 1)
      v14 = a1;
    v8 = v1 << 5;
    do {
      v6 = v8 == 0;
      if (!v8)
        return 1;
      v15 = &v14[2];
      *(unsigned __int128 *)v4 = *v14;
      *(unsigned __int128 *)v16 = v14[1];
      if (!(((unsigned char *)a0)[0xdc] & 1)) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
      }
      *(unsigned __int128 *)v5 = *(char (*)[16])((long)a0 + 0xdd);
      v8 -= 0x20;
      v14 = v15;
    } while (__RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionbNCNvMsj_NtNtB4_7history3dagNtB16_10HistoryDag8contains0EB4_(v5,v4,0x10994bd98) & 1);
  }
  else {
    v6 = 1;
  }
  return v6;
}
