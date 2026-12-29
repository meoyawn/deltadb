// Generated c pseudocode; not original source.
// Address: 0x10628ca44; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15create_timeline(char (*a0)[16],char (*a1)[16],char (*a2)[16],char (*a3)[16],char (*a4)[16],char (*a5)[16]) // return-dupe x3
{
  long *v1; // x0
  char v2; // w8
  char (*v3)[16]; // stack - 0x1b8 | x0 | x2 | x20 | x21 | x9
  char v4 [16]; // q0 | stack - 0xc8 | stack - 0xd0 | stack - 0xd7
  char v5 [16]; // stack - 0xa8
  char v6; // stack - 0xd8 | w19
  char v7 [16]; // d0 | q0 | q1 | q2 | stack - 0x148 | stack - 0x150 | stack - 0xc0
  char v8 [16]; // d0 | q0 | q1 | stack - 0xc0 | w26 | w8
  void *v9; // d0 | stack - 0x190 | x0 | x27
  unsigned long v10 [2]; // stack - 0x170 | x10 | x19 | x8 | x9
  unsigned long v11 [2]; // d0 | q0 | stack - 0x1b0 | stack - 0x98 | stack - 0xa0 | x10 | x19 | x8
  char v12 [8]; // q0 | stack - 0x188
  unsigned char v13 [8]; // stack - 0x160 | w8
  char v14; // stack - 0xd8 | w19
  unsigned long v15; // stack - 0x158 | stack - 0xe0 | x8
  char v16 [9]; // stack - 0x69
  unsigned int v17; // w0 | w25 | w28 | w8
  long v18; // stack - 0x1a8 | x0 | x19 | x21 | x8 | x9
  void *v19; // stack - 0x190 | stack - 0xc0 | x0 | x25 | x26 | x27
  long *v20; // x0 | x21 | x25 | x8 | x9
  char (*v21)[16]; // stack - 0x1b8 | x0 | x10 | x9
  unsigned long *v22; // stack - 0x148 | x0 | x26 | x8
  void *v23; // x1
  unsigned long v24; // x0 | x1
  unsigned long v25; // x10 | x8 | x9
  unsigned long v26; // stack - 0x1b0 | stack - 0xa0 | x10 | x19 | x2 | x8 | x9
  unsigned long v27; // x9
  unsigned long v28; // x10 | x9
  long v29; // x0 | x19 | x8
  char (*v30)[16]; // stack - 0x150 | stack - 0x1a8 | x10 | x2 | x20 | x21 | x23 | x24 | x3 | x8 | x9
  char (*v31)[16]; // x2 | x20 | x21
  long v32; // x21
  char (*v33)[16]; // x21
  char (*v34)[16]; // stack - 0x150 | x10 | x22 | x4
  char (*v35)[16]; // stack - 0x150 | stack - 0x1a0 | stack - 0x1a8 | x0 | x10 | x19 | x2 | x20 | x21 | x23 | x24 | x27 | x28 | x3 | x8 | x9
  char (*v36)[16]; // stack - 0x150 | stack - 0x1a0 | stack - 0x1a8 | x0 | x10 | x19 | x2 | x20 | x21 | x23 | x24 | x27 | x28 | x3 | x8 | x9
  unsigned long v37; // stack - 0x1b0 | x0 | x10 | x19 | x2 | x25 | x8 | x9
  unsigned char v38; // w19 | w26 | w27 | w8
  unsigned char v39; // stack - 0xbc | w26 | w27 | w9
  char (*v40)[16]; // stack - 0x150 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | x0 | x1 | x10 | x19 | x2 | x20 | x21 | x23 | x24 | x26 | x27 | x28 | x3 | x8 | x9
  char (*v41)[16]; // stack - 0x150 | stack - 0x198 | stack - 0x1a0 | stack - 0x1a8 | x0 | x1 | x10 | x11 | x19 | x2 | x20 | x21 | x23 | x24 | x26 | x27 | x28 | x3 | x8 | x9
  char v42 [16]; // q1 | stack - 0x180
  unsigned long v43; // stack - 0x158 | x8
  char v44 [16]; // d0 | d1 | q0 | q1 | ram 0x106fe71f0 | ram 0x106fe71f8 | stack - 0x138 | stack - 0x140 | stack - 0xb0
  unsigned long v45; // d0 | d1 | stack - 0x130 | stack - 0xa0 | x8
  undefined8 v46; // q0 | q1 | stack - 0x128 | stack - 0x98
  unsigned long v47; // d0 | d1 | stack - 0x120 | stack - 0x90 | stack - 0xc0
  unsigned long v48; // q0 | q1 | stack - 0x118 | stack - 0x88 | stack - 0xb8
  unsigned long v49; // d0 | d1 | stack - 0x110 | stack - 0x80 | stack - 0xb0 | x8
  unsigned long v50; // q0 | q1 | stack - 0x108 | stack - 0xa8
  unsigned long v51; // d1 | stack - 0x100 | stack - 0xa0 | x8
  unsigned long v52; // q1 | stack - 0xf8
  unsigned long v53; // d0 | stack - 0xf0
  unsigned long v54; // q0 | stack - 0xe8
  undefined7 v55; // stack - 0xd7
  unsigned long v56; // stack - 0xd0
  char v57; // stack - 0xc8
  undefined7 v58; // stack - 0xc7
  char v59 [16]; // d1 | q0 | q1 | stack - 0xb0 | x8
  unsigned long v60; // d1 | stack - 0x90
  unsigned long v61; // q1 | stack - 0x88
  unsigned long v62; // stack - 0x80 | x8
  
  v29 = *(long *)a1[9];
  if (!v29) goto label_10628d900;
  v18 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v29 + 0x10);
  v30 = a4;
  v35 = a0;
  if (v18) {
    v38 = *(unsigned char *)(v18 + 0x98);
    v39 = (*a5)[8];
    v17 = 0;
    if (v39 == 2)
      v17 = v38 == 2;
    v40 = (char (*)[16])(unsigned long)v17;
    if (v38 != 2 && v39 != 2) { // branch-flip
      v29 = *(long *)(v18 + 0xf8);
      v32 = *(long *)&a5[6][8];
      if ((v29 != v32) || ((*(long *)(v18 + 0x90) != *(long *)*a5 || (v38 != v39)))) {
label_10628ce6c:
        v40 = NULL;
      }
      else {
        if (v38 & 1) {
          if (*(long *)(v18 + 0xa1) == *(long *)&a5[1][1] && *(long *)(v18 + 0x99) == *(long *)&(*a5)[9]) goto label_10628cdb4;
          v38 = 1;
          v39 = 1;
          goto label_10628ce6c;
        }
        if ((*(long *)(v18 + 0x99) != *(long *)&(*a5)[9] || *(long *)(v18 + 0xa1) != *(long *)&a5[1][1]) || *(int *)(v18 + 0xa9) != *(int *)&a5[1][9]) { // branch-flip
          v40 = NULL;
          v38 = 0;
        }
        else {
label_10628cdb4:
          v26 = *(unsigned long *)(v18 + 0xf0);
          v37 = *(unsigned long *)(v18 + 0xd8);
          if (v26 <= 1)
            v37 = v26;
          v28 = *(unsigned long *)a5[6];
          v25 = *(unsigned long *)&a5[4][8];
          if (v28 <= 1)
            v25 = v28;
          if (v37 != v25) goto label_10628ce6c;
          v41 = *(char (**)[16])a5[4];
          if (v28 <= 1)
            v41 = &a5[4];
          v20 = (long *)*(long *)(v18 + 0xd0);
          if (v26 <= 1)
            v20 = (long *)(v18 + 0xd0);
          if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v20,v41,v37)) { // branch-flip
            v37 = *(unsigned long *)(v18 + 0xc0);
            if (v37 != *(unsigned long *)a5[3]) goto label_10628ce6c;
            v23 = *(void **)&a5[2][8];
            v19 = *(void **)(v18 + 0xb8);
            v40 = (char (*)[16])(unsigned long)(memcmp(v19,v23,v37) == 0);
          }
          else {
            v40 = NULL;
          }
        }
      }
      v37 = 0;
      if (v29 == v32) {
label_10628ce70:
        if (*(long *)(v18 + 0x90) == *(long *)*a5 && v38 == v39) {
          if (v38 & 1) { // branch-flip
            if (*(long *)(v18 + 0xa1) == *(long *)&a5[1][1] && *(long *)(v18 + 0x99) == *(long *)&(*a5)[9]) {
label_10628ceec:
              v25 = *(unsigned long *)(v18 + 0xf0);
              v26 = *(unsigned long *)(v18 + 0xd8);
              if (v25 <= 1)
                v26 = v25;
              v27 = *(unsigned long *)a5[6];
              v28 = *(unsigned long *)&a5[4][8];
              if (v27 <= 1)
                v28 = v27;
              if (v26 == v28) {
                v41 = *(char (**)[16])a5[4];
                if (v27 <= 1)
                  v41 = &a5[4];
                v20 = (long *)*(long *)(v18 + 0xd0);
                if (v25 <= 1)
                  v20 = (long *)(v18 + 0xd0);
                if ((__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v20,v41,v26)) && (*(unsigned long *)(v18 + 0xc0) == *(unsigned long *)a5[3])) {
                  v17 = memcmp(*(void **)(v18 + 0xb8),*(void **)&a5[2][8],*(unsigned long *)(v18 + 0xc0));
                  v39 = v38;
                  goto label_10628cf68;
                }
              }
            }
          }
          else if ((*(long *)(v18 + 0x99) == *(long *)&(*a5)[9] && *(long *)(v18 + 0xa1) == *(long *)&a5[1][1]) && *(int *)(v18 + 0xa9) == *(int *)&a5[1][9]) goto label_10628ceec;
        }
      }
    }
    else {
      if (v38 != 2 || v39 == 2) // branch-flip
        v37 = 0;
      else {
        v37 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(v29 + 0x70,a2);
        v38 = *(unsigned char *)(v18 + 0x98);
        v39 = (*a5)[8];
      }
      if (v38 != 2) { // branch-flip
        if ((v39 != 2) && (*(long *)(v18 + 0xf8) == *(long *)&a5[6][8])) goto label_10628ce70;
      }
      else {
        v17 = (unsigned int)(v39 != 2) & ((unsigned int)v37 ^ 0xffffffff);
label_10628cf68:
        if (!v17) {
          if ((int)v40) goto label_10628d0b0;
          if (v39 == 2) goto label_10628d0b0;
          if (v37 & 1) {
            v41 = NULL;
            if (((char *)*a4)[8] != '\x02')
              v41 = a4;
            *(unsigned __int128 *)v7 = *a2;
            *(unsigned __int128 *)v44 = a2[1];
            v19 = (void *)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag44validate_timeline_fork_metadata_relationship(a1,v7,v41,a5);
            goto label_10628cd18;
          }
          goto label_10628cb10;
        }
      }
    }
    v24 = 0x10943c949;
label_10628d1a8:
    *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    *(unsigned long *)v7 = (unsigned long)a2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner((long)*v35 + 8,v24,v7);
    *(unsigned long *)*v35 = 0;
label_10628d1b8:
    if ((*a5)[8] != '\x02') { // branch-flip
      if (2 <= *(unsigned long *)a5[6])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a5[4],*(unsigned long *)a5[6] << 5,8);
      (**(void **)(*(long *)a5[2] + 0x20))(*(unsigned long *)&a5[3][8],*(unsigned long *)&a5[2][8],*(unsigned long *)a5[3]);
      v2 = ((char *)*v30)[8];
    }
    else {
      v2 = ((char *)*v30)[8];
    }
    if (v2 != '\x02') {
label_10628d20c:
      if (2 <= *(unsigned long *)v30[4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v30[2],*(unsigned long *)v30[4] << 5,8);
    }
label_10628d228:
    v37 = *(unsigned long *)a3[2];
    if (v37 <= 1)
      return;
    v21 = *(char (**)[16])*a3;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v37 << 5,8); // return-dupe
    return;
  }
  if ((*a5)[8] == '\x02') goto label_10628d0b0;
label_10628cb10:
  v38 = ((unsigned char *)*a4)[8];
  v41 = NULL;
  if (v38 != 2)
    v41 = a4;
  v9 = *(void **)*a2;
  *(unsigned long *)v12 = *(char (*)[8])((long)*a2 + 8);
  *(unsigned __int128 *)v42 = a2[1];
  *(unsigned __int128 *)v7 = *a2;
  *(unsigned __int128 *)v44 = a2[1];
  v19 = (void *)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag44validate_timeline_fork_metadata_relationship(a1,v7,v41,a5);
  v40 = a2;
  if (v19) goto label_10628cd18;
  v31 = a3;
  v34 = a5;
  v36 = a1;
  if (!*(long *)a1[9]) goto label_10628d900;
  v20 = (long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(long *)a1[9] + 0x10,a5);
  if (!v20) goto label_10628d990;
  if (v20[6] != -1) { // branch-flip
    v35 = a1;
    if (!(a1[0xd][0xc] & 1)) goto label_10628d93c;
    v29 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    v41 = a2;
    if (!v29) {
label_10628da04:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
label_10628da1c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v41); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v31 = &a5[4];
    *(unsigned __int128 *)v7 = *(char (*)[16])&a1[0xd][0xd];
    (**(void **)(*(long *)(v29 + 0x38) + 0x3e0))(v8,*(unsigned long *)(v29 + 0x30),v7,&v20[0xc],&a5[4]);
    v35 = a0;
    if (*(unsigned int *)v8 != -1) goto label_10628d954;
    v39 = v8[4];
    if (((v38 != 2) && (*(long *)*a4 == *(long *)*a5)) && (v38 == (*a5)[8])) {
      if (v38 & 1) { // branch-flip
        if (*(long *)&a4[1][1] == *(long *)&a5[1][1] && *(long *)((long)*a4 + 9) == *(long *)&(*a5)[9]) {
label_10628cfbc:
          v26 = *(unsigned long *)a4[4];
          v37 = *(unsigned long *)&a4[2][8];
          if (v26 <= 1)
            v37 = v26;
          v28 = *(unsigned long *)a5[6];
          v25 = *(unsigned long *)&a5[4][8];
          if (v28 <= 1)
            v25 = v28;
          if (v37 == v25) {
            v41 = *(char (**)[16])*v31;
            if (v28 <= 1)
              v41 = v31;
            v21 = *(char (**)[16])a4[2];
            if (v26 <= 1)
              v21 = &a4[2];
            v19 = NULL;
            if ((__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v21,v41,v37) & 1) || (v39 & 1)) goto label_10628cd18;
            goto label_10628d03c;
          }
        }
      }
      else if ((*(long *)((long)*a4 + 9) == *(long *)&(*a5)[9] && *(long *)&a4[1][1] == *(long *)&a5[1][1]) && *(int *)&a4[1][9] == *(int *)&a5[1][9]) goto label_10628cfbc;
    }
    if (!(v8[4] & 1)) goto label_10628d03c;
  }
  else {
    if (((v38 != 2) && (*(long *)*a4 == *(long *)*a5)) && (v38 == (*a5)[8])) {
      if (v38 & 1) { // branch-flip
        if (*(long *)&a4[1][1] == *(long *)&a5[1][1] && *(long *)((long)*a4 + 9) == *(long *)&(*a5)[9]) {
label_10628d8ac:
          v26 = *(unsigned long *)a4[4];
          v37 = *(unsigned long *)&a4[2][8];
          if (v26 <= 1)
            v37 = v26;
          v28 = *(unsigned long *)a5[6];
          v25 = *(unsigned long *)&a5[4][8];
          if (v28 <= 1)
            v25 = v28;
          if (v37 == v25) {
            v41 = *(char (**)[16])a5[4];
            if (v28 <= 1)
              v41 = &a5[4];
            v21 = *(char (**)[16])a4[2];
            if (v26 <= 1)
              v21 = &a4[2];
            if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v21,v41,v37) & 1) goto label_10628d044;
          }
        }
      }
      else if ((*(long *)((long)*a4 + 9) == *(long *)&(*a5)[9] && *(long *)&a4[1][1] == *(long *)&a5[1][1]) && *(int *)&a4[1][9] == *(int *)&a5[1][9]) goto label_10628d8ac;
    }
label_10628d03c:
    if (!*v20) goto label_10628d9d4;
  }
label_10628d044:
  v19 = NULL;
  v35 = a0;
label_10628cd18:
  while( true ) {
    while( true ) {
      v31 = a3;
      v36 = a1;
      if (v19) goto label_10628d050;
label_10628d0b0:
      v29 = *(long *)a1[9];
      v31 = a3;
      v34 = a5;
      v36 = a1;
      if (v29) break;
label_10628d900:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
      a5 = v34;
label_10628d918:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyhistory replication pack fetch failed: too_largehistory replication pack fetch failed: download_failedhistory replication pack fetch failed: not_foundhistory replication pack fetch failed: invalid_contenthistory replication pack fetch failed: unsupported_responseError`Ready` polled after completionretired legacy storage field was accessedrepo_",0x37,v16,0x10994b870,0x10994c380);
      a4 = v30;
      a0 = v35;
      v35 = v36;
label_10628d93c:
      a3 = a4;
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
      v30 = a0;
label_10628d954:
      v45 = v11[0];
      v46 = v11[1];
      v47 = v60;
      v48 = v61;
      v49 = v62;
      memcpy(&v7,&v8,0x10);
      memcpy(&v44,&v59,0x10);
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v7,0x10994d440,0x10994d1e8);
      a4 = a3;
      a3 = v31;
      a0 = v30;
      a1 = v35;
      a2 = v40;
label_10628d990:
      *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      *(unsigned long *)v7 = (unsigned long)a5;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10943c473,v7);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
      v19 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v8,v7);
      v40 = a2;
      v35 = a0;
      v30 = a4;
    }
    v20 = (long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v29 + 0x30,a2);
    if (v20) {
      v38 = *(unsigned char *)&v20[1];
      v39 = ((unsigned char *)*v30)[8];
      if (v38 != 2) { // branch-flip
        if ((v39 != 2) && (*v20 == *(long *)*v30 && v38 == v39)) {
          if (v38 & 1) { // branch-flip
            if (*(long *)((long)v20 + 0x11) == *(long *)&v30[1][1] && *(long *)((long)v20 + 9) == *(long *)((long)*v30 + 9)) {
label_10628d7fc:
              v26 = v20[8];
              v37 = v20[5];
              if (v26 <= 1)
                v37 = v26;
              v28 = *(unsigned long *)v30[4];
              v25 = *(unsigned long *)&v30[2][8];
              if (v28 <= 1)
                v25 = v28;
              if (v37 == v25) {
                v41 = *(char (**)[16])v30[2];
                if (v28 <= 1)
                  v41 = &v30[2];
                v1 = (long *)v20[4];
                if (v26 <= 1)
                  v1 = &v20[4];
                if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v1,v41,v37) & 1) goto label_10628d0e0;
              }
            }
          }
          else if ((*(long *)((long)v20 + 9) == *(long *)((long)*v30 + 9) && *(long *)((long)v20 + 0x11) == *(long *)&v30[1][1]) && *(int *)((long)v20 + 0x19) == *(int *)&v30[1][9]) goto label_10628d7fc;
        }
      }
      else if (v39 == 2) goto label_10628d0e0;
      v24 = 0x10943c982;
      goto label_10628d1a8;
    }
label_10628d0e0:
    v18 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v29 + 0x10,a2);
    a4 = a3;
    if ((v18) && (*(long *)(v18 + 0x30) != -1)) {
      v37 = *(unsigned long *)(v18 + 0x68);
      v22 = *(void **)(unsigned long *)(v18 + 0x60);
      if (*(unsigned long *)(v18 + 0x80) <= 1) {
        v37 = *(unsigned long *)(v18 + 0x80);
        v22 = (unsigned long *)(v18 + 0x60);
      }
      v20 = (long *)(v37 << 5);
      if (2 <= v37) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v19 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
        if (!v19) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
        }
        v31 = (char (*)[16])v12;
        memcpy(v19,v22,(unsigned long)v20);
        v10[0] = v37;
        v9 = v19;
      }
      else {
        v31 = (char (*)[16])v10;
        memcpy(&v9,v22,(unsigned long)v20);
      }
      *(unsigned long *)*v31 = v37;
      a0 = v30;
      v40 = a1;
      if (!(a1[0xd][0xc] & 1)) goto label_10628d93c;
      v29 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
      v41 = a1;
      if (!v29) goto label_10628da04;
      *(unsigned __int128 *)v7 = *(char (*)[16])&a1[0xd][0xd];
      (**(void **)(*(long *)(v29 + 0x38) + 0x3e0))(v8,*(unsigned long *)(v29 + 0x30),v7,&v9,a3);
      v31 = a3;
      if (*(unsigned int *)v8 != -1) goto label_10628d954;
      if (!(v8[4] & 1)) {
        *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        *(unsigned long *)v7 = (unsigned long)a2;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner((long)*v35 + 8,0x10943c9e7,v7);
        *(unsigned long *)*v35 = 1;
        if (2 <= v10[0])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10[0] << 5,8);
        goto label_10628d1b8;
      }
      v36 = v35;
      if (!*(long *)a1[9]) goto label_10628d900;
      v37 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(*(long *)a1[9] + 0x30,a2);
      if (!(v37 & 1)) {
        v45 = *(unsigned long *)v30[2];
        v46 = *(unsigned long *)&v30[2][8];
        v47 = *(unsigned long *)v30[3];
        v48 = *(unsigned long *)&v30[3][8];
        v49 = *(unsigned long *)v30[4];
        *(unsigned __int128 *)v7 = *v30;
        *(unsigned __int128 *)v44 = v30[1];
        *(unsigned __int128 *)v8 = *a2;
        *(unsigned __int128 *)v59 = a2[1];
        __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19set_timeline_origin(a1,v8,v7);
      }
      if ((*a5)[8] != '\x02') { // branch-flip
        v49 = *(unsigned long *)a5[4];
        v50 = *(unsigned long *)&a5[4][8];
        v51 = *(unsigned long *)a5[5];
        v52 = *(unsigned long *)&a5[5][8];
        v53 = *(unsigned long *)a5[6];
        v54 = *(unsigned long *)&a5[6][8];
        *(unsigned __int128 *)v7 = *a5;
        *(unsigned __int128 *)v44 = a5[1];
        v45 = *(unsigned long *)a5[2];
        v46 = *(unsigned long *)&a5[2][8];
        v47 = *(unsigned long *)a5[3];
        v48 = *(unsigned long *)&a5[3][8];
        *(unsigned __int128 *)v8 = *a2;
        *(unsigned __int128 *)v59 = a2[1];
        __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag37install_remote_timeline_fork_metadata(v13,a1,v8,v7);
        if (v13[0] & 1) { // branch-flip
          v15 = v43;
          v55 = 0;
          v14 = 0;
          v56 = 1;
          v58 = 0;
          v57 = 0;
          *(unsigned long *)v59 = 0x60000020;
          *(unsigned long *)&v8[8] = 0x10994c350;
          *(unsigned long *)v8 = (unsigned long)&v14;
          if (__RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v15,v8)) goto label_10628d918;
          v6 = v14;
          *(unsigned long *)&v4[7] = v56;
          memcpy(&v4,&v55,7);
          v4[0xf] = v57;
          *(char (*)[16])((long)*v35 + 9) = *(unsigned __int128 *)v4;
          *(unsigned long *)&v35[1][8] = CONCAT71(v58,v57);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v15);
          *(unsigned long *)*v35 = 0;
          ((char *)*v35)[8] = v6;
        }
        else {
          ((char *)*v35)[8] = 0;
          *(unsigned long *)*v35 = 2;
        }
        if (2 <= v10[0])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10[0] << 5,8);
      }
      else {
        ((char *)*v35)[8] = 0;
        *(unsigned long *)*v35 = 2;
        if ((2 <= v10[0]) && (__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10[0] << 5,8), (*a5)[8] != '\x02')) {
          if (2 <= *(unsigned long *)a5[6])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a5[4],*(unsigned long *)a5[6] << 5,8);
          (**(void **)(*(long *)a5[2] + 0x20))(*(unsigned long *)&a5[3][8],*(unsigned long *)&a5[2][8],*(unsigned long *)a5[3]);
        }
      }
      v17 = 0;
      if (((char *)*v30)[8] != '\x02')
        v17 = v37;
      if (v17 & 1) goto label_10628d20c;
      goto label_10628d228;
    }
    if (((char *)*v30)[8] != '\x02') {
      v29 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v29 + 0x10,v30);
      if ((v29) && (*(long *)(v29 + 0x30) != -1)) {
        *(unsigned __int128 *)v7 = *a2;
        *(unsigned __int128 *)v44 = a2[1];
        v19 = (void *)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag30ensure_acyclic_timeline_origin(a1,v7,v30);
        if (!v19) {
          v20 = (long *)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag38origin_checkpoint_requires_inheritance(a1,v30,a3);
          v37 = __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag29contains_version_for_timeline(a1,a2,a3);
          if (!((unsigned long)v20 & 1)) goto label_10628d2c4;
          goto label_10628d2ec;
        }
      }
      else {
        *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        *(unsigned long *)v7 = (unsigned long)v30;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10943c42b,v7);
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
        v19 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v8,v7);
      }
label_10628d050:
      *(unsigned __int128 *)v8 = ZEXT816(1) << 0x40;
      *(unsigned long *)&v5[8] = 0;
      *(unsigned long *)v5 = *(unsigned long *)&v59[8];
      *(unsigned __int128 *)v59 = *(unsigned __int128 *)v5 << 0x40;
      *(unsigned long *)v44 = 0x60000020;
      *(unsigned long *)&v7[8] = 0x10994c350;
      *(unsigned long *)v7 = (unsigned long)v8;
      v9 = v19;
      if (__RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v9,v7)) goto label_10628d918;
      *(char (*)[16])((long)*v35 + 8) = *(unsigned __int128 *)v8;
      *(unsigned long *)&v35[1][8] = *(unsigned long *)v59;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v9);
      a3 = v31;
label_10628d0a4:
      *(unsigned long *)*v35 = 1;
      goto label_10628d1b8;
    }
    v20 = NULL;
    v37 = __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag29contains_version_for_timeline(a1,a2,a3);
label_10628d2c4:
    if (!(v37 & 1)) {
      *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      *(unsigned long *)v7 = (unsigned long)a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner((long)*v35 + 8,0x10943c9b6,v7);
      goto label_10628d0a4;
    }
label_10628d2ec:
    v24 = 0;
    v37 = *(unsigned long *)a3[2];
    v21 = *(char (**)[16])*a3;
    v26 = ((unsigned long *)*a3)[1];
    v3 = v21;
    if (v37 <= 1) {
      v26 = v37;
      v3 = a3;
    }
    if ((v26) && (&v3[v26 * 2 + -2]))
      v24 = *(unsigned long *)v3[v26 * 2 + -2];
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(a1,v24);
    v41 = (char (*)[16])(v26 << 5);
    if (2 <= v26) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,8);
      if (!v19) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v41);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20);
      }
      v33 = (char (*)[16])&v8[8];
      memcpy(v19,v3,(unsigned long)v41);
      *(unsigned long *)v8 = (unsigned long)v19;
      v11[0] = v26;
    }
    else {
      v33 = (char (*)[16])v11;
      memcpy(v8,v3,(unsigned long)v41);
    }
    *(unsigned long *)*v33 = v26;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v22 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
    if (v22) goto label_10628d53c;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
    a3 = v33;
    a0 = v35;
    a2 = v41;
label_10628d9d4:
    *(unsigned long *)&v8[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    *(unsigned long *)v8 = (unsigned long)&v9;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10943cbac,v8);
    v19 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v7);
    v40 = a2;
    v35 = a0;
    v30 = a4;
  }
label_10628d53c:
  if (2 <= v26) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,8);
    if (!v19) goto label_10628da1c;
    memcpy(v19,v3,(unsigned long)v41);
    v22[4] = v26;
    *v22 = (unsigned long)v19;
    v29 = 8;
  }
  else {
    memcpy(v22,v3,(unsigned long)v41);
    v29 = 0x20;
  }
  *(unsigned long *)((long)v22 + v29) = v26;
  v47 = *(unsigned long *)v8;
  v48 = *(unsigned long *)&v8[8];
  v49 = *(unsigned long *)v59;
  v50 = *(unsigned long *)&v59[8];
  v51 = v11[0];
  *(unsigned long *)v7 = 1;
  *(unsigned long *)&v7[8] = (unsigned long)v22;
  *(unsigned long *)v44 = dat_106fe71f0;
  *(unsigned long *)&v44[8] = dat_106fe71f8;
  v45 = 8;
  v46 = 0;
  v52 &= 0xffffffff00000000;
  *(unsigned __int128 *)v8 = *a2;
  *(unsigned __int128 *)v59 = a2[1];
  __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag28set_timeline_materialization(a1,v8,v7);
  if ((*a5)[8] != '\x02') {
    v49 = *(unsigned long *)a5[4];
    v50 = *(unsigned long *)&a5[4][8];
    v51 = *(unsigned long *)a5[5];
    v52 = *(unsigned long *)&a5[5][8];
    v53 = *(unsigned long *)a5[6];
    v54 = *(unsigned long *)&a5[6][8];
    *(unsigned long *)v7 = *(unsigned long *)*a5;
    *(unsigned long *)&v7[8] = *(unsigned long *)&(*a5)[8];
    *(unsigned long *)v44 = *(unsigned long *)a5[1];
    *(unsigned long *)&v44[8] = *(unsigned long *)&a5[1][8];
    v45 = *(unsigned long *)a5[2];
    v46 = *(unsigned long *)&a5[2][8];
    v47 = *(unsigned long *)a5[3];
    v48 = *(unsigned long *)&a5[3][8];
    *(unsigned __int128 *)v8 = *a2;
    *(unsigned __int128 *)v59 = a2[1];
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag26set_timeline_fork_metadata(a1,v8,v7);
  }
  v45 = *(unsigned long *)v30[2];
  v46 = *(unsigned long *)&v30[2][8];
  v47 = *(unsigned long *)v30[3];
  v48 = *(unsigned long *)&v30[3][8];
  v49 = *(unsigned long *)v30[4];
  *(unsigned __int128 *)v7 = *v30;
  *(unsigned __int128 *)v44 = v30[1];
  *(unsigned __int128 *)v8 = *a2;
  *(unsigned __int128 *)v59 = a2[1];
  __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19set_timeline_origin(a1,v8,v7);
  if ((unsigned long)v20 & 1) {
    *(unsigned __int128 *)v7 = *a3;
    *(unsigned __int128 *)v44 = a3[1];
    v45 = *(unsigned long *)a3[2];
    *(unsigned __int128 *)v8 = *a2;
    *(unsigned __int128 *)v59 = a2[1];
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag18install_checkpoint(a1,v8,v7);
    ((char *)*v35)[8] = 1;
    *(unsigned long *)*v35 = 2;
    return;
  }
  ((char *)*v35)[8] = 1;
  *(unsigned long *)*v35 = 2;
  if (v37 <= 1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v37 << 5,8);
  return;
}
