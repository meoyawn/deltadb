// Generated c pseudocode; not original source.
// Address: 0x10628f890; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16timeline_version(void *a0)
{
  long *v1; // tmp
  long v2; // x9
  long v3; // x0 | x9
  
  if (!((long *)a0)[0x12])
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v3 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a0)[0x12] + 0x10);
  if (v3) {
    v1 = (long *)(v3 + 0x30);
    v2 = v3 + 0x60;
    v3 = 0;
    if (*v1 != -1)
      v3 = v2;
  }
  return v3;
}
