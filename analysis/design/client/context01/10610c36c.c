// Generated c pseudocode; not original source.
// Address: 0x10610c36c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21insert_history_deltas(char (*a0)[16],unsigned long a1,long *a2,unsigned long a3,long a4,unsigned long a5,void *a6,void *a7) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x108 | stack - 0x110
  char *v2; // stack - 0x1f0 | x21
  long v3; // stack - 0x240 | x3
  unsigned long v4; // stack - 0x230 | x0
  long v5; // stack - 0x1f8 | x8
  char v6 [16]; // q0 | ram 0x1091c3870 | stack - 0x1d8 | stack - 0x1e0 | stack - 0xd8 | x1 | x10 | x11 | x12 | x13 | x20 | x9
  long v7; // stack - 0x110
  char v8; // stack - 0x51
  long *v9; // stack - 0x1e0 | stack - 0xd8 | x1 | x11 | x20
  unsigned long v10; // stack - 0x208 | x0
  unsigned long v11; // stack - 0x120 | x0
  unsigned long v12; // stack - 0x220 | x8
  unsigned long v13; // stack - 0x218 | x0
  unsigned long v14; // stack - 0x130 | x0
  unsigned long v15; // stack - 0xf8 | x0
  long v16; // stack - 0xe8 | x0
  unsigned long v17 [2]; // stack - 0x68
  long *v18; // x0 | x21
  long v19; // x0 | x8
  long v20; // d0
  char v21 [12]; // w1:x0
  unsigned long v22; // stack - 0x238 | x4
  unsigned int v23; // stack - 0x228 | w1
  unsigned int v24; // stack - 0x210 | w1
  unsigned int v25; // stack - 0x200 | w1
  char *v26; // stack - 0x1f0 | x21
  void *v27; // stack - 0x1e8 | x22
  long *v28; // d0 | ram 0x106fe7060 | sp | stack - 0x1d0 | stack - 0xd8 | x11 | x12
  void *v29; // q0 | ram 0x106fe7068 | stack - 0x1c8 | x10 | x11 | x8
  char *v30; // stack - 0x1c0 | stack - 0x1f0 | x21 | x8 | x9
  void *v31; // d0 | ram 0x106fe7070 | stack - 0x1b8 | stack - 0x1e8 | x22 | x9
  long v32; // q0 | ram 0x106fe7078 | stack - 0x1b0 | x10
  void *v33; // stack - 0x1a8
  long v34; // stack - 0x1a0 | x12
  void *v35; // d0 | ram 0x1092163c0 | stack - 0x198
  long v36; // stack - 0x190 | x9
  long **v37; // stack - 0x188 | x10
  unsigned long *v38; // stack - 0x180 | x13 | x8
  void *v39; // stack - 0x178
  long v40; // stack - 0x170 | x10
  void *v41; // stack - 0x168
  long v42; // stack - 0x160 | x0
  void *v43; // stack - 0x158
  long v44; // stack - 0x150 | x14
  void *v45; // stack - 0x148
  long v46; // stack - 0x140 | x11
  void *v47; // stack - 0x138
  unsigned int v48; // stack - 0x128 | w1
  unsigned int v49; // stack - 0x118 | w1
  unsigned long v50; // stack - 0x108
  unsigned long v51; // stack - 0x100 | x8
  unsigned int v52; // stack - 0xf0 | w1
  unsigned int v53; // stack - 0xe0 | w1
  void *v54; // stack - 0x1d8 | stack - 0x1e0 | stack - 0xd0 | x10
  long *v55; // d0 | ram 0x106fe7060 | sp | stack - 0xc8 | x8
  void *v56; // q0 | ram 0x106fe7068 | stack - 0xc0
  char *v57; // stack - 0xb8 | x8
  void *v58; // d0 | ram 0x106fe7090 | stack - 0xb0
  unsigned long *v59; // q0 | ram 0x106fe7098 | stack - 0xa8 | x9
  void *v60; // stack - 0xa0
  unsigned long *v61; // stack - 0x98 | x9
  void *v62; // d0 | ram 0x1092163b8 | stack - 0x90
  unsigned long *v63; // stack - 0x88 | x9
  void *v64; // stack - 0x80 | x10
  long *v65; // stack - 0x78 | x8 | x9
  void *v66; // stack - 0x70
  
  v3 = a4;
  v22 = a5;
  v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v23 = SUB124(v21,8);
  v4 = SUB128(v21,0);
  v12 = ((unsigned long *)a7)[2];
  v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&v4);
  v24 = SUB124(v21,8);
  v13 = SUB128(v21,0);
  v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v25 = SUB124(v21,8);
  v10 = SUB128(v21,0);
  v19 = ((long *)a6)[0x3d];
  if (v19) {
    *(long **)v6 = *(long **)(v19 + 0x10);
    v29 = (void *)((long)*(long **)v6 + *(long *)(v19 + 0x18) + 1);
    v28 = &(*(long **)v6)[1];
    v20 = **(long **)v6;
    v30 = *(char **)(v19 + 0x28);
    *(unsigned long *)&v6[8] = CONCAT17(-(0 <= v20),CONCAT16(-('\0' <= (char)((unsigned long)v20 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v20 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v20 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v20 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v20 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v20 >> 8)),-('\0' <= (char)v20)))))))) & 0x8080808080808080;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterB11_NtNtNtB15_7history3dag15TrackedTimelineENCNvMsj_B4e_NtB4e_10HistoryDag12timeline_ids0EE9from_iterB15_(&v5,v6);
    v18 = (long *)__RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory25insert_deltas_on_timeline(a6,a1,a3,a7);
    if (v18) { // branch-flip
      memcpy(&v6,&dat_1091c3870,0x10);
      v19 = (**(void **)(*v18 + 0x20))(v18,v6);
      if ((v19) && (dat_109a3e0f8)) {
        *(unsigned long *)&v6[8] = (unsigned long)__RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        *(unsigned long *)v6 = a2;
        v30 = (char *)(v19 + 0x90);
        v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v32 = v19 + 0xb0;
        v34 = v19 + 0xd0;
        v31 = __RNvXs35_NtCs3D23YHuNlAj_7deltadb7historyNtB6_12DeltaBatchIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v36 = v19 + 0x60;
        v38 = (unsigned long *)(v19 + 0xf8);
        v33 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v40 = v19 + 0x78;
        v44 = v19 + 0x30;
        v35 = __RNvXs1w_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v46 = v19 + 0x100;
        v37 = __RNvXsq_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdENtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmtBJ_;
        v39 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v41 = __RNvXsq_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdENtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmtBJ_;
        v42 = v19;
        v43 = __RNvXsR_NtCs8Mbv00yxnRz_4core6optionINtB5_6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtNtB7_3fmt5Debug3fmtBO_;
        v45 = __RNvXsR_NtCs8Mbv00yxnRz_4core6optionINtB5_6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtNtB7_3fmt5Debug3fmtBO_;
        v47 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v7 = 0;
        v60 = (void *)0x109214bec;
        v61 = (unsigned long *)0xf;
        v64 = (void *)v6;
        v63 = &dat_1094397a2;
        v9 = NULL;
        v54 = (void *)0x109214bec;
        v55 = dat_106fe7060;
        v56 = dat_106fe7068;
        v57 = "crates/deltadb/src/client.rs";
        v58 = dat_106fe7090;
        v59 = dat_106fe7098;
        v62 = dat_1092163b8;
        v65 = &v7;
        v66 = (void *)0x10994cbb0;
        v28 = &v3;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v8,&v9);
      }
      *(unsigned long *)*a0 = 0xffffffffffffffff;
      *(long **)&(*a0)[8] = v18;
      if (!v5)
        return;
    }
    else {
      v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&v10);
      v48 = SUB124(v21,8);
      v14 = SUB128(v21,0);
      v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      v49 = SUB124(v21,8);
      v11 = SUB128(v21,0);
      v19 = ((long *)a6)[0x3d];
      if (!v19) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v2 = v26;
      v31 = (long)((long)a6 + 0x158);
      *(long **)v6 = *(long **)(v19 + 0x10);
      v29 = (long)((long)*(long **)v6 + *(long *)(v19 + 0x18) + 1);
      v28 = &(*(long **)v6)[1];
      v20 = **(long **)v6;
      *(unsigned long *)&v6[8] = CONCAT17(-(0 <= v20),CONCAT16(-('\0' <= (char)((unsigned long)v20 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v20 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v20 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v20 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v20 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v20 >> 8)),-('\0' <= (char)v20)))))))) & 0x8080808080808080;
      v30 = *(char **)(v19 + 0x28);
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterNtNtB15_5delta10TimelineIdNtNtB13_3dag15TrackedTimelineENCNvMsj_B4L_NtB4L_10HistoryDag14timeline_infos0EE9from_iterB15_(&v9,v6);
      v29 = &v54[(long)v55 * 0x108];
      *(unsigned long *)&v6[8] = (unsigned long)v54;
      *(unsigned long *)v6 = (long *)v54;
      v28 = v9;
      v30 = v2;
      v31 = v27;
      __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1b_6filter6FilterINtNtB4_9into_iter8IntoIterNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENCNvNtNtB2M_6client9timelines16gained_timelines0ENCB3E_s_0ENtB3G_15HistoryTimelineEB2M_(&v7,v6);
      v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&v11);
      v52 = SUB124(v21,8);
      v15 = SUB128(v21,0);
      v21 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&v4);
      v53 = SUB124(v21,8);
      v16 = SUB128(v21,0);
      if (((v16) || (100000000 <= v53)) && (4 <= dat_109a3e0f8)) {
        v54 = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v56 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v57 = (char *)&v12;
        v58 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v59 = &v13;
        v60 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v61 = &v14;
        v62 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v63 = &v15;
        v64 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v65 = &v16;
        v66 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v17[0] = 0;
        v33 = (void *)0x109214bec;
        v34 = 0xf;
        v37 = (long **)&v9;
        v36 = 0x10943988d;
        *(unsigned __int128 *)v6 = ZEXT816(0x109214bec) << 0x40;
        v28 = dat_106fe7060;
        v29 = dat_106fe7068;
        v30 = "crates/deltadb/src/client.rs";
        v31 = dat_106fe7070;
        v32 = dat_106fe7078;
        v35 = dat_1092163c0;
        v38 = v17;
        v39 = (void *)0x10994cbb0;
        v9 = a2;
        v55 = &v3;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v8,v6);
      }
      *(unsigned long *)&v1[8] = v50;
      *(unsigned long *)v1 = v7;
      *a0 = *(unsigned __int128 *)v1;
      *(unsigned long *)a0[1] = v51;
      if (!v5)
        return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v5 << 5,8);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
}
