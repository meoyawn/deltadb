// Generated c pseudocode; not original source.
// Address: 0x106296634; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22timeline_ancestors_mut(void *a0,char (*a1)[16])
{
  unsigned long v1; // stack - 0x60
  char v2 [16]; // q0 | stack - 0x40
  long *v3; // x0
  long *v4; // x0
  long v5; // x8
  unsigned long v6; // stack - 0x58
  unsigned long v7; // stack - 0x50
  unsigned int v8; // stack - 0x48
  unsigned short v9; // stack - 0x44
  char v10 [16]; // q1 | stack - 0x30
  
  v5 = ((long *)a0)[0x12];
  if (!v5)
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  if (!__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(v5 + 0x10))
    return NULL;
  v8 = 1;
  v9 = 1;
  v1 = 0;
  v6 = 8;
  v7 = 0;
  *(unsigned __int128 *)v2 = *a1;
  *(unsigned __int128 *)v10 = a1[1];
  __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19mark_timeline_dirty(a0,v2,&v1);
  v3 = (long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(a0),a1);
  if (v3) {
    v4 = &v3[6];
    v3 = NULL;
    if (*v4 != -1)
      v3 = v4;
  }
  return v3;
}
