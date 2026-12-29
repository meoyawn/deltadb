// Generated c pseudocode; not original source.
// Address: 0x106292f64; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag18timeline_parent_id(unsigned long *a0,void *a1,unsigned long a2)
{
  char v1; // w8
  unsigned long *v2; // x0
  long v3; // x0 | x21
  unsigned long v4; // q0
  unsigned long v5; // d1
  unsigned long v6; // q1
  
  v3 = ((long *)a1)[0x12];
  if (!v3)
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v2 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v3 + 0x30);
  if ((v2) && (v1 = *(char *)&v2[1], v1 != '\x02')) {
    *a0 = *v2;
    *(char *)&a0[1] = v1;
    v4 = *(unsigned long *)((long)v2 + 0x11);
    *(unsigned long *)((long)a0 + 9) = *(unsigned long *)((long)v2 + 9);
    *(unsigned long *)((long)a0 + 0x11) = v4;
    a0[3] = v2[3];
    return;
  }
  v3 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v3 + 0x10,a2);
  if ((v3) && (*(char *)(v3 + 0x98) != '\x02')) {
    v4 = *(unsigned long *)(v3 + 0x98);
    v5 = *(unsigned long *)(v3 + 0xa0);
    v6 = *(unsigned long *)(v3 + 0xa8);
    *a0 = *(unsigned long *)(v3 + 0x90);
    a0[1] = v4;
    a0[2] = v5;
    a0[3] = v6;
    return;
  }
  *(char *)&a0[1] = 2;
  return;
}
