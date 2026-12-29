// Generated c pseudocode; not original source.
// Address: 0x1062979c8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag25timeline_dependency_depth(void *a0,char (*a1)[16])
{
  long v1; // d0 | ram 0x109948800 | stack - 0x70 | x9
  unsigned long v2; // stack - 0x50
  unsigned long v3; // x0
  unsigned long *v4; // x0
  unsigned long *v5; // x8
  unsigned long v6; // stack - 0x41 | x8
  char v7; // w9
  long v8; // x19
  long v9; // x0 | x1 | x22 | x8
  unsigned long v10; // d0 | stack - 0x50
  char v11 [16]; // q0 | stack - 0x50
  long v12; // q0 | ram 0x109948808 | stack - 0x68 | x9
  unsigned long v13; // d1 | ram 0x109948810 | stack - 0x60
  unsigned long v14; // q1 | ram 0x109948818 | stack - 0x58
  undefined7 v15; // stack - 0x48
  char v16; // stack - 0x41
  undefined7 v17; // stack - 0x40
  undefined9 v18; // stack - 0x39
  
  v1 = dat_109948800;
  v12 = dat_109948808;
  v13 = dat_109948810;
  v14 = dat_109948818;
  v11 = *a1;
  v16 = SUB161(v11,0xf);
  v15 = SUB167(v11,8);
  v2 = SUB168(v11,0);
  v18 = SUB169(a1[1],7);
  v17 = SUB167(a1[1],0);
  v3 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v1,&v2);
  v8 = 0;
  while (!(v3 & 1)) {
    v9 = ((long *)a0)[0x12];
    if (!v9)
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v4 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v9 + 0x30,a1);
    if ((v4) && (v7 = *(char *)&v4[1], v7 != '\x02'))
      v5 = (unsigned long *)((long)v4 + 9);
    else {
      v9 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v9 + 0x10,a1);
      if ((!v9) || (v7 = *(char *)(v9 + 0x98), v7 == '\x02')) break;
      v4 = (unsigned long *)(v9 + 0x90);
      v5 = (unsigned long *)(v9 + 0x99);
    }
    v10 = *v5;
    v15 = (undefined7)v5[1];
    v6 = *(unsigned long *)((long)v5 + 0xf);
    v16 = (char)v6;
    *(unsigned long *)*a1 = *v4;
    ((char *)*a1)[8] = v7;
    *(unsigned long *)((long)*a1 + 9) = v10;
    *(unsigned long *)&a1[1][1] = CONCAT17(v16,v15);
    *(unsigned long *)&a1[1][8] = v6;
    v8 += 1;
    v11 = *a1;
    v16 = SUB161(v11,0xf);
    v15 = SUB167(v11,8);
    v2 = SUB168(v11,0);
    v18 = SUB169(a1[1],7);
    v17 = SUB167(a1[1],0);
    v3 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v1,&v2);
  }
  if ((v12) && (v9 = v12 * 0x21 + 0x29, v9))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1 + v12 * -0x20 + -0x20,v9,8);
  return v8;
}
