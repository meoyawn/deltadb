// Generated c pseudocode; not original source.
// Address: 0x1062997b4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag30ensure_acyclic_timeline_origin(void *a0,long *a1,char (*a2)[16]) // early-return, return-dupe
{
  unsigned char v1; // w23 | w8
  long v2; // d0 | ram 0x109948800 | stack - 0xb0 | x9
  char v3 [16]; // q2 | stack - 0x90
  long v4; // d0 | stack - 0x70
  char (*v5)[16]; // x0 | x21
  unsigned long v6; // x0 | x19
  long v7; // x8
  long v8; // x1 | x22
  long v9; // x24
  long v10; // x25
  long v11; // q0 | ram 0x109948808 | stack - 0xa8 | x9
  char v12 [16]; // q1 | ram 0x109948810 | stack - 0xa0
  char v13 [16]; // q0 | stack - 0x80
  unsigned long v14; // q0 | stack - 0x68
  char v15 [16]; // q1 | stack - 0x60
  
  v8 = *a1;
  if ((*(long *)*a2 == v8) && (v1 = ((unsigned char *)*a2)[8], v1 == *(unsigned char *)&a1[1])) {
    if (v1 & 1) { // branch-flip
      if (*(long *)&a2[1][1] == *(long *)((long)a1 + 0x11) && *(long *)((long)*a2 + 9) == *(long *)((long)a1 + 9)) {
        *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        *(unsigned long *)v3 = (unsigned long)a1;
        return __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943cb82,v3); // return-dupe
      }
    }
    else if ((*(long *)((long)*a2 + 9) == *(long *)((long)a1 + 9) && *(long *)&a2[1][1] == *(long *)((long)a1 + 0x11)) && *(int *)&a2[1][9] == *(int *)((long)a1 + 0x19)) {
      *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      *(unsigned long *)v3 = (unsigned long)a1;
      return __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943cb82,v3);
    }
  }
  v4 = *(long *)*a2;
  v14 = ((unsigned long *)*a2)[1];
  *(unsigned __int128 *)v15 = a2[1];
  v2 = dat_109948800;
  v11 = dat_109948808;
  memcpy(&v12,&dat_109948810,0x10);
  *(unsigned __int128 *)v3 = *a2;
  *(unsigned __int128 *)v13 = a2[1];
  v7 = ((long *)a0)[0x12];
  if (v7) {
    v1 = *(unsigned char *)&a1[1];
    if (v1 & 1) { // branch-flip
      v9 = *(long *)((long)a1 + 0x11);
      v10 = *(long *)((long)a1 + 9);
      do {
        v5 = (char (*)[16])__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v7 + 0x30,v3);
        if ((!v5) || ((*v5)[8] == '\x02')) {
label_10629997c:
          v8 = v11 * 0x21 + 0x29;
          if (!v11 || !v8)
            return 0;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2 + v11 * -0x20 + -0x20,v8,8);
          return 0;
        }
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v2,&v4) & 1) {
          v6 = 0x10943cb23; // return-dupe
          *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt; // return-dupe
          *(unsigned long *)v3 = (unsigned long)a1;
          v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,v3);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v2);
          return v6;
        }
        if (((*(long *)*v5 == v8) && ((*v5)[8] == v1)) && (*(long *)&v5[1][1] == v9 && *(long *)&(*v5)[9] == v10)) {
          v6 = 0x10943cb57; // return-dupe
          *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v3 = (unsigned long)a1;
          v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,v3);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v2);
          return v6;
        }
        v4 = *(long *)*v5;
        v14 = *(unsigned long *)&(*v5)[8];
        *(unsigned __int128 *)v15 = v5[1];
        *(unsigned __int128 *)v3 = *v5;
        *(unsigned __int128 *)v13 = v5[1];
        v7 = ((long *)a0)[0x12];
      } while (v7);
    }
    else {
      do {
        v5 = (char (*)[16])__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v7 + 0x30,v3);
        if ((!v5) || ((*v5)[8] == '\x02')) goto label_10629997c;
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v2,&v4) & 1) {
          v6 = 0x10943cb23;
          *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v3 = (unsigned long)a1;
          v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,v3);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v2);
          return v6;
        }
        if (((*(long *)*v5 == v8) && ((*v5)[8] == v1)) && ((*(long *)&(*v5)[9] == *(long *)((long)a1 + 9) && *(long *)&v5[1][1] == *(long *)((long)a1 + 0x11)) && *(int *)&v5[1][9] == *(int *)((long)a1 + 0x19))) {
          v6 = 0x10943cb57;
          *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v3 = (unsigned long)a1;
          v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,v3);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v2);
          return v6;
        }
        v4 = *(long *)*v5;
        v14 = *(unsigned long *)&(*v5)[8];
        *(unsigned __int128 *)v15 = v5[1];
        *(unsigned __int128 *)v3 = *v5;
        *(unsigned __int128 *)v13 = v5[1];
        v7 = ((long *)a0)[0x12];
      } while (v7);
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
  v6 = 0x10943cb23;
  *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v3 = (unsigned long)a1;
  v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,v3);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v2);
  return v6;
  v6 = 0x10943cb57;
  *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v3 = (unsigned long)a1;
  v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v6,v3);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v2);
  return v6;
}
