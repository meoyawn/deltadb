// Generated c pseudocode; not original source.
// Address: 0x106299604; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag29contains_version_for_timeline(void *a0,unsigned long a1,char (*a2)[16])
{
  unsigned long v1; // x10 | x21 | x22 | x8
  unsigned long v2; // x10 | x11
  char v3; // w11
  unsigned long *v4; // x0 | x8
  char v5 [16]; // q0 | stack - 0x70
  char v6 [16]; // q0 | stack - 0x50
  bool v7; // tmpzr | w20 | zr
  unsigned long *v8; // x0
  long v9; // x23 | x9
  unsigned long v10; // x10 | x21 | x22 | x8
  char (*v11)[16]; // x2 | x20 | x22 | x9
  char (*v12)[16]; // x22
  char v13 [16]; // q1 | stack - 0x60
  
  v10 = *(unsigned long *)a2[2];
  v1 = ((unsigned long *)*a2)[1];
  if (v10 <= 1)
    v1 = v10;
  if (v1) { // branch-flip
    if (!((long *)a0)[0x12])
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v8 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a0)[0x12] + 0x90);
    v11 = *(char (**)[16])*a2; // branch-flip
    if (v8) {
      v2 = v8[1];
      v4 = (unsigned long *)*v8;
      if ((unsigned long)v8[4] <= 1) {
        v2 = v8[4];
        v4 = v8;
      }
      if (v10 <= 1)
        v11 = a2;
      if (v2 == v1) {
        v9 = 0;
        v10 = v1;
        do {
          if ((*(long *)((long)v4 + v9) != *(long *)((long)*v11 + v9)) || (v3 = ((char *)v4)[v9 + 8], v3 != ((char *)*v11)[v9 + 8])) goto label_106299720;
          if (v3) { // branch-flip
            if (*(long *)((long)v4 + v9 + 0x11) != *(long *)&v11[1][v9 + 1] || *(long *)((long)v4 + v9 + 9) != *(long *)((long)*v11 + v9 + 9)) goto label_106299720;
          }
          else if ((*(long *)((long)v4 + v9 + 9) != *(long *)((long)*v11 + v9 + 9) || *(long *)((long)v4 + v9 + 0x11) != *(long *)&v11[1][v9 + 1]) || *(int *)((long)v4 + v9 + 0x19) != *(int *)&v11[1][v9 + 9]) goto label_106299720;
          v9 += 0x20;
          v10 -= 1;
        } while (v10);
        v7 = 1; // return-dupe
        return v7;
      }
    }
    else if (v10 <= 1)
      v11 = a2;
label_106299720:
    v9 = v1 << 5;
    do {
      v7 = v9 == 0;
      if (!v9)
        return 1;
      v12 = &v11[2];
      *(unsigned __int128 *)v5 = *v11;
      *(unsigned __int128 *)v13 = v11[1];
      if (!(((unsigned char *)a0)[0xdc] & 1)) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
      }
      *(unsigned __int128 *)v6 = *(char (*)[16])((long)a0 + 0xdd);
      v9 -= 0x20;
      v11 = v12;
    } while (__RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionbNCNvMsj_NtNtB4_7history3dagNtB16_10HistoryDag8contains0EB4_(v6,v5,0x10994bd98) & 1);
  }
  else {
    v7 = 1;
  }
  return v7;
}
