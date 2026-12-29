// Generated c pseudocode; not original source.
// Address: 0x10629b8d8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag44validate_timeline_fork_metadata_relationship(void *a0,long *a1,long *a2,char (*a3)[16]) // early-return, return-dupe
{
  unsigned long v1; // x11 | x12 | x13
  unsigned char v2; // w23 | w9
  char v3; // w12
  long *v4; // x2
  char (*v5)[16]; // x10 | x11
  long v6; // d0 | ram 0x109948800 | stack - 0xb0 | x9
  char v7 [16]; // q2 | stack - 0x90
  long v8; // d0 | stack - 0x70
  unsigned long v9; // x0 | x19
  unsigned long v10; // x10 | x9
  long v11; // x0 | x11 | x21 | x8
  long v12; // x1 | x22
  long v13; // x24
  long v14; // x25
  long v15; // q0 | ram 0x109948808 | stack - 0xa8 | x9
  char v16 [16]; // q1 | ram 0x109948810 | stack - 0xa0
  char v17 [16]; // q0 | stack - 0x80
  unsigned long v18; // q0 | stack - 0x68
  char v19 [16]; // q1 | stack - 0x60
  
  v12 = *a1;
  if ((*(long *)*a3 == v12) && (v2 = ((unsigned char *)*a3)[8], v2 == *(unsigned char *)&a1[1])) {
    if (v2 & 1) { // branch-flip
      if (*(long *)&a3[1][1] != *(long *)((long)a1 + 0x11) || *(long *)((long)*a3 + 9) != *(long *)((long)a1 + 9)) goto label_10629b93c;
    }
    else if ((*(long *)((long)*a3 + 9) != *(long *)((long)a1 + 9) || *(long *)&a3[1][1] != *(long *)((long)a1 + 0x11)) || *(int *)&a3[1][9] != *(int *)((long)a1 + 0x19)) goto label_10629b93c;
    v9 = 0x10943cd08;
    *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt; // return-dupe
    *(unsigned long *)v7 = (unsigned long)a1;
    v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
    return v9;
  }
label_10629b93c:
  if (a2) {
    if ((*a2 == *(long *)*a3) && (*(char *)&a2[1] == ((char *)*a3)[8])) {
      if (*(char *)&a2[1]) { // branch-flip
        if (*(long *)((long)a2 + 0x11) == *(long *)&a3[1][1] && *(long *)((long)a2 + 9) == *(long *)((long)*a3 + 9)) {
label_10629b9a8:
          v10 = a2[5];
          v4 = (long *)a2[4];
          if ((unsigned long)a2[8] <= 1) {
            v10 = a2[8];
            v4 = &a2[4];
          }
          v1 = *(unsigned long *)&a3[4][8];
          v5 = *(char (**)[16])a3[4];
          if (*(unsigned long *)a3[6] <= 1) {
            v1 = *(unsigned long *)a3[6];
            v5 = &a3[4];
          }
          if (v10 == v1) {
            if (v10) {
              v11 = 0;
              do {
                if ((*(long *)((long)v4 + v11) != *(long *)&(*v5)[v11]) || (v3 = ((char *)v4)[v11 + 8], v3 != (*v5)[v11 + 8])) {
                  v9 = 0x10943cc77; // return-dupe
                  *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                  *(unsigned long *)v7 = (unsigned long)a1;
                  v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
                  return v9;
                }
                if (v3) { // branch-flip
                  if (*(long *)((long)v4 + v11 + 0x11) != *(long *)&v5[1][v11 + 1] || *(long *)((long)v4 + v11 + 9) != *(long *)&(*v5)[v11 + 9]) {
                    v9 = 0x10943cc77;
                    *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                    *(unsigned long *)v7 = (unsigned long)a1;
                    v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
                    return v9;
                  }
                }
                else if ((*(long *)((long)v4 + v11 + 9) != *(long *)&(*v5)[v11 + 9] || *(long *)((long)v4 + v11 + 0x11) != *(long *)&v5[1][v11 + 1]) || *(int *)((long)v4 + v11 + 0x19) != *(int *)&v5[1][v11 + 9]) {
                  v9 = 0x10943cc77;
                  *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                  *(unsigned long *)v7 = (unsigned long)a1;
                  v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
                  return v9;
                }
                v11 += 0x20;
                v10 -= 1;
              } while (v10);
            }
            goto label_10629ba9c;
          }
        }
      }
      else if ((*(long *)((long)a2 + 9) == *(long *)((long)*a3 + 9) && *(long *)((long)a2 + 0x11) == *(long *)&a3[1][1]) && *(int *)((long)a2 + 0x19) == *(int *)&a3[1][9]) goto label_10629b9a8;
    }
    v9 = 0x10943cc77;
    *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    *(unsigned long *)v7 = (unsigned long)a1;
    v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
    return v9;
  }
label_10629ba9c:
  v8 = *(long *)*a3;
  v18 = ((unsigned long *)*a3)[1];
  *(unsigned __int128 *)v19 = a3[1];
  v6 = dat_109948800;
  v15 = dat_109948808;
  memcpy(&v16,&dat_109948810,0x10);
  *(unsigned __int128 *)v7 = *a3;
  *(unsigned __int128 *)v17 = a3[1];
  v11 = ((long *)a0)[0x12];
  if (v11) {
    v2 = *(unsigned char *)&a1[1];
    if (v2 & 1) { // branch-flip
      v13 = *(long *)((long)a1 + 0x11);
      v14 = *(long *)((long)a1 + 9);
      do {
        v11 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v11 + 0x10,v7);
        if ((!v11) || (*(char *)(v11 + 0x98) == '\x02')) {
label_10629bbf0:
          v12 = v15 * 0x21 + 0x29;
          if (!v15 || !v12)
            return 0;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6 + v15 * -0x20 + -0x20,v12,8);
          return 0;
        }
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v6,&v8) & 1) {
          v9 = 0x10943cca8; // return-dupe
          *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt; // return-dupe
          *(unsigned long *)v7 = (unsigned long)a1;
          v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v6);
          return v9;
        }
        if (((*(long *)(v11 + 0x90) == v12) && (*(unsigned char *)(v11 + 0x98) == v2)) && (*(long *)(v11 + 0xa1) == v13 && *(long *)(v11 + 0x99) == v14)) {
          v9 = 0x10943ccd6; // return-dupe
          *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v7 = (unsigned long)a1;
          v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v6);
          return v9;
        }
        v8 = *(long *)(v11 + 0x90);
        v18 = *(unsigned long *)(v11 + 0x98);
        *(unsigned __int128 *)v19 = *(char (*)[16])(v11 + 0xa0);
        *(unsigned __int128 *)v7 = *(char (*)[16])(v11 + 0x90);
        *(unsigned __int128 *)v17 = *(char (*)[16])(v11 + 0xa0);
        v11 = ((long *)a0)[0x12];
      } while (v11);
    }
    else {
      do {
        v11 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v11 + 0x10,v7);
        if ((!v11) || (*(char *)(v11 + 0x98) == '\x02')) goto label_10629bbf0;
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v6,&v8) & 1) {
          v9 = 0x10943cca8;
          *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v7 = (unsigned long)a1;
          v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v6);
          return v9;
        }
        if (((*(long *)(v11 + 0x90) == v12) && (*(unsigned char *)(v11 + 0x98) == v2)) && ((*(long *)(v11 + 0x99) == *(long *)((long)a1 + 9) && *(long *)(v11 + 0xa1) == *(long *)((long)a1 + 0x11)) && *(int *)(v11 + 0xa9) == *(int *)((long)a1 + 0x19))) {
          v9 = 0x10943ccd6;
          *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          *(unsigned long *)v7 = (unsigned long)a1;
          v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v6);
          return v9;
        }
        v8 = *(long *)(v11 + 0x90);
        v18 = *(unsigned long *)(v11 + 0x98);
        *(unsigned __int128 *)v19 = *(char (*)[16])(v11 + 0xa0);
        *(unsigned __int128 *)v7 = *(char (*)[16])(v11 + 0x90);
        *(unsigned __int128 *)v17 = *(char (*)[16])(v11 + 0xa0);
        v11 = ((long *)a0)[0x12];
      } while (v11);
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
  v9 = 0x10943cca8;
  *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v7 = (unsigned long)a1;
  v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v6);
  return v9;
  v9 = 0x10943ccd6;
  *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v7 = (unsigned long)a1;
  v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v9,v7);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v6);
  return v9;
}
