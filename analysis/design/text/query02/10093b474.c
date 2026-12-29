// Generated c pseudocode; not original source.
// Address: 0x10093b474; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECs8hsSsqM5tuH_9delta_app(long *a0,char (*a1)[16],long a2,long *a3,long *a4,long *a5,unsigned int a6) // return-dupe x3
{
  char v1; // w9
  unsigned long *v2; // stack - 0x2848 | x8
  unsigned long *v3; // x8
  unsigned long v4; // x20 | x25 | x8
  unsigned long v5; // stack - 0x2308 | x19 | x21 | x22
  unsigned char v6; // stack - 0x1098 | w24
  char v7 [16]; // q0 | stack - 0x10c0 | stack - 0x1110 | stack - 0x11c0 | stack - 0x11c8
  char v8 [16]; // q0 | q1 | stack - 0x10a7 | stack - 0x10a8 | stack - 0x1137 | stack - 0x1138 | stack - 0x113f | stack - 0x1140 | stack - 0x2278 | x8
  char v9 [16]; // d0 | q0 | stack - 0x1094 | stack - 0x1098 | stack - 0x109c | stack - 0x10a0 | stack - 0x1127 | stack - 0x1128 | stack - 0x1130 | stack - 0x1190
  char v10 [16]; // d0 | q0 | stack - 0x10b4 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x1144 | stack - 0x1148 | stack - 0x1150 | stack - 0x11a8 | stack - 0x11b0 | stack - 0x11d8 | stack - 0x11e0 | stack - 0x2830 | stack - 0x2838 | w8 | w9 | x0 | x10 | x8 | x9
  char v11 [16]; // q0 | stack - 0x10a8 | stack - 0x10af | stack - 0x10b0 | stack - 0x10b4 | stack - 0x10b7
  char v12 [16]; // q0 | q1 | stack - 0x10a7 | stack - 0x10a8 | stack - 0x10af | stack - 0x10b0 | stack - 0x10d0 | stack - 0x1137 | stack - 0x1138 | stack - 0x113f | stack - 0x1140 | stack - 0x11a0 | stack - 0x11d0 | x8
  char v13 [16]; // q0 | stack - 0x1098 | stack - 0x109c | stack - 0x10a0 | stack - 0x10a7 | stack - 0x10a8 | stack - 0x10b8 | stack - 0x10c0 | stack - 0x1150 | x1:x0
  char v14 [16]; // q1 | stack - 0x1094 | stack - 0x1098 | stack - 0x1130
  char v15 [16]; // q1 | stack - 0x1094 | stack - 0x1098 | stack - 0x1130
  char v16 [16]; // q0 | q1 | stack - 0x1094 | stack - 0x1098 | stack - 0x109c | stack - 0x10a0 | stack - 0x10a8 | stack - 0x10b0 | stack - 0x1140 | x1:x0
  unsigned long v17; // stack - 0x11f0 | x11 | x20 | x25
  undefined8 v18; // stack - 0x11a8 | stack - 0x2838 | x0 | x10 | x9
  long v19; // d0 | d1 | q1 | stack - 0x2268 | stack - 0x22e8 | x9
  unsigned long v20; // d0 | stack - 0x10c0 | stack - 0x1150 | stack - 0x11b0 | stack - 0x1220 | stack - 0x2308 | stack - 0x2338 | stack - 0x27e8 | x10 | x21 | x25 | x26 | x8 | x9
  char v21 [544]; // stack - 0x2788
  char v22 [544]; // stack - 0x2560
  long v23; // d0 | stack - 0x2300 | x8
  unsigned long v24; // d0 | stack - 0x10c0 | stack - 0x1150 | stack - 0x11b0 | stack - 0x11c8 | x22 | x23 | x8
  unsigned long v25 [5]; // stack - 0x1e30
  long v26; // d0 | stack - 0x10e0 | stack - 0x11b0 | stack - 0x11e0 | x8
  unsigned long v27; // d0 | stack - 0x2338 | x8
  char v28 [16]; // d0 | q0 | stack - 0x10d8 | stack - 0x10e0 | stack - 0x11d8 | stack - 0x11e0 | x0
  unsigned long v29; // stack - 0x11c8 | x8
  unsigned long v30; // d1 | stack - 0x10c0 | stack - 0x2290 | x8
  char v31 [3032]; // stack - 0x1e08
  bool v32; // cy | tmpcy
  bool v33; // stack - 0x27fc | tmpzr | w9 | zr
  unsigned long v34; // stack - 0x10c0 | stack - 0x1210 | stack - 0x1220 | stack - 0x27e8 | x1 | x12 | x21 | x25 | x26 | x9
  undefined8 v35; // stack - 0x11b0 | stack - 0x2830 | x3 | x8
  long v36; // stack - 0x10e0 | x0 | x8
  long *v37; // stack - 0x2260 | x10 | x8
  char (*v38)[16]; // stack - 0x2860 | x11 | x8
  unsigned long v39; // stack - 0x1150 | stack - 0x1200 | x20 | x22 | x23 | x25 | x8
  unsigned long v40; // stack - 0x1150 | stack - 0x11e8 | stack - 0x1230 | stack - 0x27f8 | stack - 0x2808 | x0 | x1 | x10 | x11 | x19 | x22 | x23 | x24 | x8
  unsigned int v41; // w19 | w9
  unsigned long *v42; // x10 | x12 | x13 | x14 | x20 | x9
  unsigned long *v43; // stack - 0x2810 | x8 | x9
  unsigned long *v44; // x10 | x12 | x13 | x14
  unsigned long *v45; // x10
  long v46; // x10
  unsigned long v47; // stack - 0x11e8 | x10 | x23 | x24
  unsigned int v48; // w11
  long v49; // stack - 0x22f0 | stack - 0x27e0 | x12 | x19 | x9
  long v50; // x13
  long v51; // stack - 0x2818 | x10 | x14 | x20 | x9
  unsigned int v52; // w15
  unsigned int v53; // w16
  unsigned long v54; // stack - 0x10a8 | stack - 0x1218 | stack - 0x1230 | stack - 0x2798 | stack - 0x27c8 | x0 | x10 | x12 | x13 | x19 | x22 | x24 | x26 | x8 | x9
  unsigned long v55; // stack - 0x1210 | stack - 0x1220 | stack - 0x27a0 | stack - 0x27e8 | x1 | x19 | x21 | x26 | x9
  unsigned int v56; // w11 | w13 | w15 | w16 | w17 | w19 | w21
  unsigned long v57; // stack - 0x11f0 | x10 | x11 | x20 | x21 | x25
  unsigned char *v58; // x22
  unsigned int *v59; // x22
  unsigned long v60; // stack - 0x10a8 | stack - 0x1100 | stack - 0x11b8 | stack - 0x1208 | stack - 0x2790 | stack - 0x2798 | stack - 0x27c8 | x10 | x11 | x19 | x20 | x22 | x24 | x26 | x8 | x9
  unsigned long v61; // stack - 0x1220 | stack - 0x27e8 | x21 | x26 | x27 | x9
  unsigned long v62; // stack - 0x11f8 | x14 | x23 | x24 | x25 | x28
  long v63; // stack - 0x2818 | stack - 0x2828 | x19 | x2 | x22 | x9
  unsigned long v64; // stack - 0x10b0 | stack - 0x1210 | stack - 0x1220 | stack - 0x27e8 | stack - 0x2820 | x12 | x21 | x26 | x8 | x9
  long v65; // stack - 0x2818 | stack - 0x2828 | x10 | x22 | x8 | x9
  unsigned long v66; // stack - 0x11f8 | stack - 0x27f8 | stack - 0x2808 | x14 | x19 | x23 | x24 | x25
  unsigned long v67; // stack - 0x11f8 | stack - 0x27f8 | stack - 0x2808 | x10 | x14 | x19 | x23 | x24 | x25 | x8 | x9
  unsigned long v68; // stack - 0x1220 | stack - 0x27e8 | x10 | x21 | x26 | x8 | x9
  long v69; // stack - 0x27c0 | x8
  long v70; // stack - 0x27a8 | x8
  unsigned long v71; // stack - 0x10b8 | stack - 0x1218 | stack - 0x2798 | x10 | x12 | x13 | x19 | x20 | x22 | x8 | x9
  unsigned long v72; // stack - 0x10a8 | stack - 0x1208 | stack - 0x2790 | x11 | x12 | x13 | x19 | x22 | x8 | x9
  long *v73; // stack - 0x2258 | stack - 0x2568 | stack - 0x27f0 | x10 | x23 | x24 | x4
  long *v74; // stack - 0x2258 | stack - 0x2340 | stack - 0x27b0 | x10 | x20 | x5
  unsigned long v75; // q0 | stack - 0x10b8 | stack - 0x2330
  unsigned long v76; // stack - 0x2328
  long v77; // stack - 0x2320 | x1
  unsigned long v78; // stack - 0x2318
  unsigned long v79; // stack - 0x2310
  unsigned long v80; // stack - 0x2308 | x21 | x8
  long v81; // q0 | stack - 0x22f8 | x8
  long v82; // d1 | stack - 0x22f0 | x19
  long v83; // d0 | stack - 0x2268 | stack - 0x22e8 | x8
  long *v84; // q0 | stack - 0x2260 | stack - 0x22e0
  long *v85; // d1 | stack - 0x2258 | stack - 0x22d8
  unsigned long v86; // q1 | stack - 0x22d0
  long v87; // d0 | stack - 0x2248 | stack - 0x22c8
  long v88; // q0 | stack - 0x2240 | stack - 0x22c0
  long v89; // d1 | stack - 0x2238 | stack - 0x22b8
  long v90; // q1 | stack - 0x2230 | stack - 0x22b0 | x8
  long v91; // d0 | stack - 0x2228 | stack - 0x22a8
  long v92; // q0 | stack - 0x2220 | stack - 0x22a0
  long v93; // stack - 0x2218 | stack - 0x2298 | x9
  unsigned long v94; // d0 | q1 | stack - 0x1150 | stack - 0x2288
  long v95; // d0 | q0 | stack - 0x2280
  long *v96; // d0 | q0 | q1 | stack - 0x2260 | stack - 0x22e0 | w8 | x10 | x8
  long *v97; // d0 | d1 | q0 | stack - 0x2258 | stack - 0x22d8 | stack - 0x2340 | stack - 0x2568 | stack - 0x27b0 | stack - 0x27f0 | x10 | x20 | x23 | x24 | x4 | x5
  unsigned int v98; // stack - 0x2250
  unsigned int v99; // stack - 0x224c
  long v100; // d0 | d1 | q1 | stack - 0x2248 | stack - 0x22c8
  long v101; // d0 | q0 | q1 | stack - 0x2240 | stack - 0x22c0
  long v102; // d0 | d1 | q0 | stack - 0x2238 | stack - 0x22b8
  long v103; // d1 | q0 | q1 | stack - 0x2230 | stack - 0x22b0
  long v104; // d0 | q1 | stack - 0x2228 | stack - 0x22a8
  long v105; // d0 | q0 | stack - 0x2220 | stack - 0x22a0
  long v106; // q0 | stack - 0x2218 | stack - 0x2298 | x8 | x9
  unsigned long v107; // stack - 0x2060
  unsigned int v108; // stack - 0x1e38
  unsigned long v109; // stack - 0x1230 | x0 | x8
  unsigned long v110; // stack - 0x1220 | stack - 0x27e8 | x21 | x26 | x9
  unsigned long v111; // stack - 0x1218 | stack - 0x2798 | x10 | x13 | x19 | x22
  unsigned long v112; // stack - 0x1210 | x12 | x21 | x26
  unsigned long v113; // stack - 0x1208 | stack - 0x2790 | x12 | x13 | x19 | x22 | x8
  unsigned long v114; // stack - 0x1200 | x20 | x25 | x8
  unsigned long v115; // stack - 0x11f8 | x14 | x23 | x24 | x25
  unsigned long v116; // stack - 0x11f0 | x11 | x20 | x25
  unsigned long v117; // stack - 0x11e8 | x10 | x23 | x24
  unsigned long v118; // q0 | stack - 0x10d8 | stack - 0x11a8 | stack - 0x11d8
  unsigned long v119; // stack - 0x10d0 | stack - 0x11a0 | stack - 0x11d0 | x8
  long v120; // stack - 0x11c0 | x8
  unsigned long v121; // stack - 0x1100 | stack - 0x1140 | stack - 0x11b8 | x20 | x8
  char v122 [16]; // q0 | stack - 0x10b8 | stack - 0x1180
  char v123 [16]; // q1 | stack - 0x10a8 | stack - 0x1170
  unsigned long v124; // stack - 0x1098 | stack - 0x1160 | x8 | x9
  unsigned int v125; // stack - 0x10b8 | stack - 0x1148
  unsigned int v126; // stack - 0x10b4 | stack - 0x1144 | w9
  char v127; // stack - 0x10a8 | stack - 0x10b0 | stack - 0x1140
  undefined7 v128; // stack - 0x10a7 | stack - 0x10af | stack - 0x113f
  char v129; // stack - 0x10a8 | stack - 0x1138
  undefined7 v130; // stack - 0x10a7 | stack - 0x1137
  long v131; // d0 | stack - 0x1130 | x8
  char v132; // stack - 0x1098 | stack - 0x1128
  undefined7 v133; // stack - 0x1127
  unsigned int v134; // stack - 0x1097 | stack - 0x1118 | w8 | w9
  undefined3 v135; // stack - 0x1114
  char v136 [16]; // q1 | stack - 0x10b0 | stack - 0x1100 | stack - 0x11b8 | x8
  unsigned long v137; // stack - 0x10a0 | stack - 0x10f0 | x8 | x9
  char v138 [16]; // q1 | stack - 0x10d0 | stack - 0x11d0 | x8
  unsigned int v139; // stack - 0x10b8 | stack - 0x1148 | stack - 0x11a8 | w8 | w9
  unsigned int v140; // stack - 0x10b4 | stack - 0x1144 | w10 | w9
  char v141; // stack - 0x10b0 | stack - 0x1140
  undefined7 v142; // stack - 0x10af | stack - 0x113f
  char v143; // stack - 0x10a8 | stack - 0x1128 | stack - 0x1138
  undefined7 v144; // stack - 0x10a7 | stack - 0x1127 | stack - 0x1137
  unsigned int v145; // stack - 0x10a0
  unsigned int v146; // stack - 0x109c
  unsigned int v147; // stack - 0x1098 | stack - 0x1128
  unsigned int v148; // stack - 0x1094 | w8
  unsigned long v149; // stack - 0x1090 | stack - 0x2308 | x8
  long v150; // stack - 0x1088 | stack - 0x10b0 | x8
  unsigned long v151; // stack - 0x1080
  unsigned long v152; // stack - 0x1060
  unsigned int v153; // stack - 0xe98
  char v154 [16]; // q0 | stack - 0x1098 | stack - 0xe90
  long v155; // stack - 0x10a8 | stack - 0xe80 | x9
  unsigned long v156; // stack - 0xe78
  unsigned int v157; // stack - 0xc90
  unsigned long v158; // stack - 0x88
  char v159; // stack - 0x80
  
  v152 = 0;
  v107 = 0;
  v51 = a4[0x23];
  v49 = *a5;
  v56 = *(unsigned int *)(*a4 + 0x20);
  if (v56) { // branch-flip
    v41 = 0;
    v36 = 0;
    v42 = (unsigned long *)(*a4 + 0x28);
    v44 = v42;
    do {
      v45 = &v44[2];
      v41 |= (unsigned int)*v44;
      v36 = v44[1] + v36;
      v44 = v45;
    } while (v45 != &v42[v56 * 2UL]);
    v50 = a5[0x23];
    v56 = *(unsigned int *)(v51 + 0x20);
    if (!v56) goto label_10093b5b0;
label_10093b508:
    v48 = 0;
    v46 = 0;
    v42 = (unsigned long *)(v51 + 0x28);
    do {
      v44 = &v42[2];
      v48 |= (unsigned int)*v42;
      v46 = v42[1] + v46;
      v42 = v44;
    } while (v44 != &((unsigned long *)(v51 + 0x28))[v56 * 2UL]);
    v56 = *(unsigned int *)(v49 + 0x20);
    if (!v56) goto label_10093b5c0;
label_10093b534:
    v52 = 0;
    v51 = 0;
    v42 = (unsigned long *)(v49 + 0x28);
    do {
      v44 = &v42[2];
      v52 |= (unsigned int)*v42;
      v51 = v42[1] + v51;
      v42 = v44;
    } while (v44 != &((unsigned long *)(v49 + 0x28))[v56 * 2UL]);
    v56 = *(unsigned int *)(v50 + 0x20);
    if (!v56) goto label_10093b5d0;
label_10093b560:
    v53 = 0;
    v49 = 0;
    v42 = (unsigned long *)(v50 + 0x28);
    do {
      v44 = &v42[2];
      v53 |= (unsigned int)*v42;
      v49 = v42[1] + v49;
      v42 = v44;
    } while (v44 != &((unsigned long *)(v50 + 0x28))[v56 * 2UL]);
    if (!((v41 | v48) & 1)) goto label_10093b5e8;
label_10093b5f0:
    if ((!((v52 | v53) & 1)) && (v49 != v51)) goto label_10093b600;
  }
  else {
    v36 = 0;
    v41 = 0;
    v50 = a5[0x23];
    v56 = *(unsigned int *)(v51 + 0x20);
    if (v56) goto label_10093b508;
label_10093b5b0:
    v46 = 0;
    v48 = 0;
    v56 = *(unsigned int *)(v49 + 0x20);
    if (v56) goto label_10093b534;
label_10093b5c0:
    v51 = 0;
    v52 = 0;
    v56 = *(unsigned int *)(v50 + 0x20);
    if (v56) goto label_10093b560;
label_10093b5d0:
    v49 = 0;
    v53 = 0;
    if ((v41 | v48) & 1) goto label_10093b5f0;
label_10093b5e8:
    if (v46 == v36) goto label_10093b5f0;
label_10093b600:
    *(unsigned __int128 *)v13 = *a1;
    *(unsigned __int128 *)v16 = a1[1];
    v140 = SUB164(*(unsigned __int128 *)v13,0xc);
    v139 = SUB164(*(unsigned __int128 *)v13,8);
    v20 = SUB168(*(unsigned __int128 *)v13,0);
    v144 = SUB167(*(unsigned __int128 *)v16,9);
    v143 = SUB161(*(unsigned __int128 *)v16,8);
    v142 = SUB167(*(unsigned __int128 *)v16,1);
    v141 = SUB161(*(unsigned __int128 *)v16,0);
    __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v19,&v20);
    if ((char)v96 != '\x02') {
      a0[1] = v19;
      a0[2] = (long)v96;
      a0[3] = (long)v97;
      a0[4] = CONCAT44(v99,v98);
      a0[5] = v100;
      a0[6] = v101;
      *a0 = -1;
      return;
    }
  }
  v37 = (long *)a4[4];
  if (a4[1]) { // branch-flip
    if (v37) goto label_10093cb9c;
    v19 = 0;
    v37 = &a4[1];
  }
  else {
    v19 = 1;
    if (!v37)
      v19 = 2;
  }
  v98 = 0;
  v96 = v37;
  v97 = a4;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v19);
  memcpy(v21,&v19,0x220);
  v37 = (long *)a5[4];
  v73 = a4; // branch-flip
  if (a5[1]) {
    if (v37) {
label_10093cb9c:
      *(unsigned __int128 *)v13 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
      v34 = SUB168(*(unsigned __int128 *)v13,8);
      v40 = SUB168(*(unsigned __int128 *)v13,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v34,0x10953b650); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v19 = 0;
    v37 = &a5[1];
  }
  else {
    v19 = 1;
    if (!v37)
      v19 = 2;
  }
  v98 = 0;
  v96 = v37;
  v97 = a5;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v19);
  memcpy(v22,&v19,0x220);
  v27 = 0;
  v75 = 8;
  v77 = 0;
  v76 = 0;
  v80 = 0;
  v78 = 1;
  v79 = 0;
  v20 = 0;
  v140 = 0;
  v139 = 8;
  v144 = 0;
  v143 = '\0';
  v142 = 0;
  v141 = 0;
  v149 = 0;
  v146 = 0;
  v145 = 1;
  v148 = 0;
  v147 = 0;
  v74 = a5;
  __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent6finish(&v19,&v20,a1);
  v30 = 0;
  if (a4[0x5d]) {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v20,&a4[0x5d]);
    v24 = CONCAT44(v140,v139);
    v126 = (unsigned int)((undefined7)v142 >> 0x18);
    v125 = (unsigned int)CONCAT71(v142,v141);
    v128 = v144;
    v127 = v143;
    v130 = (undefined7)(CONCAT44(v146,v145) >> 8);
    v129 = (char)v145;
    v30 = v20;
  }
  v23 = 0;
  v81 = 8;
  v87 = v100;
  v88 = v101;
  v89 = v102;
  v90 = v103;
  v91 = v104;
  v92 = v105;
  v82 = 0;
  v93 = v106;
  v86 = CONCAT44(v99,v98);
  v83 = v19;
  v84 = v96;
  v85 = v97;
  v95 = CONCAT44(v126,v125);
  memcpy(&v8[1],&v128,7);
  v8[0] = v127;
  v8[8] = v129;
  memcpy(&v8[9],&v130,7);
  v94 = v24;
  v150 = *a3 + 0x10;
  v155 = a2 + 0x10;
  v144 = (undefined7)((unsigned long)v155 >> 8);
  v143 = v155;
  v157 = 0;
  v158 = 0;
  v142 = (undefined7)((unsigned long)v150 >> 8);
  v141 = v150;
  v20 = 0;
  v159 = 0;
  *(unsigned __int128 *)v154 = ZEXT816(0);
  v149 = 0;
  v148 = 0;
  v147 = 0;
  v151 = 0;
  v145 = 1;
  v156 = 0;
  v153 = 1;
  __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(&v20);
  memcpy(&v19,&v20,0x1048);
  v110 = 2;
  v38 = (char (*)[16])((unsigned long)v10 | 9);
  while( true ) {
    v34 = v108;
    if (v34 <= v109) { // branch-flip
      v71 = v111;
      v72 = v113;
      if (v110 == 2) goto label_10093c900;
      v39 = v114;
      v64 = v110;
      v40 = v117;
      v57 = v116;
      v66 = v115;
      v62 = v115;
      v55 = v112;
      v54 = v111;
      v60 = v113;
      if (v110 == v112) goto label_10093b9d4;
label_10093bbe8:
      v110 = 2;
      v71 = v54;
      v72 = v60;
      v66 = v62;
      v68 = v64;
      v34 = v55;
label_10093bc18:
      v64 = v34;
      if (v39 & 1) {
        *(unsigned __int128 *)v13 = *a1;
        *(unsigned __int128 *)v16 = a1[1];
        v140 = SUB164(*(unsigned __int128 *)v13,0xc);
        v139 = SUB164(*(unsigned __int128 *)v13,8);
        v20 = SUB168(*(unsigned __int128 *)v13,0);
        v144 = SUB167(*(unsigned __int128 *)v16,9);
        v143 = SUB161(*(unsigned __int128 *)v16,8);
        v142 = SUB167(*(unsigned __int128 *)v16,1);
        v141 = SUB161(*(unsigned __int128 *)v16,0);
        __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&a0[1],&v20);
        *a0 = -1;
label_10093caa8:
        if (v82) {
          v42 = (unsigned long *)(v81 + 0x28);
          v49 = v82;
          do {
            if (v42[-1])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v42,v42[-1] << 6,8);
            v42 = &v42[7];
            v49 -= 1;
          } while (v49);
        }
        if (v23)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v23 * 0x38,8);
        if (v83)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v83 * 0x38,8);
        (**(void **)(v90 + 0x20))(v93,v91,v92);
        if (v30)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v30);
        if (v27)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v27 * 0x38,8);
        if (!v77)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v77,1);
        return;
      }
      if (!(v57 & 1)) {
        v47 = v40;
        goto label_10093bc54;
      }
      v35 = 1;
    }
    else {
      do {
        v54 = v109;
        v40 = v109;
        if (v34 <= v109) {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v34,0x10953b650);
        }
        v61 = v25[v109 * 6 + 2];
        v5 = v25[v109 * 6 + 3];
        v56 = v61; // branch-flip
        if (v31[v109 * 0x30]) {
          v42 = (unsigned long *)v25[v109 * 6 + 4];
          v40 = v42[9];
          if ((unsigned long)v42[0xc] <= 1)
            v40 = v42[0xc];
          v49 = v42[1];
          if (v40)
            v49 = 0;
          v4 = v25[v109 * 6];
          v62 = v25[v109 * 6 + 1];
          v57 = (unsigned int)v4 | (unsigned int)(v40 == 0) & (unsigned int)*v42;
          v40 = v49 + v62;
          v109 += 1;
          v55 = v61;
          v60 = v5;
        }
        else {
          v42 = (unsigned long *)v25[v109 * 6 + 4];
          v40 = v42[9];
          if ((unsigned long)v42[0xc] <= 1)
            v40 = v42[0xc];
          v49 = v42[1];
          if (v40)
            v49 = 0;
          v4 = v25[v109 * 6];
          v62 = v25[v109 * 6 + 1];
          v109 += 1;
          v55 = v56 | (unsigned int)(v40 == 0) & (unsigned int)*v42;
          v60 = v49 + v5;
          v57 = v4;
          v40 = v62;
        }
        v109 = v54 + 1;
        if (v34 <= v109) {
          v108 = 0;
          v109 = 0;
          __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(&v19);
        }
        v47 = v117;
        v17 = v116;
        v66 = v115;
        v39 = v114;
        v72 = v113;
        v34 = v112;
        v54 = v111;
        v64 = v110;
        v71 = v111;
        v110 = v61;
        v111 = v5;
        v112 = v55;
        v113 = v60;
        v114 = v4;
        v115 = v62;
        v116 = v57;
        v117 = v40;
        if (v64 != 2) { // branch-flip
          if (v34 != v61) { // branch-flip
label_10093bb08:
            if (((v64 != v34) || (v34 = v64, !(((unsigned int)v64 | (unsigned int)(v54 == v72)) & 1))) || (v39 != v17)) {
              v71 = v54;
              v57 = v17;
              v40 = v47;
              v68 = v64;
              goto label_10093bc18;
            }
            if (v39 & 1) goto label_10093ba04;
            v68 = v64;
            v39 = v4;
            v54 = v5;
            if (v66 != v47) goto label_10093bc54;
          }
          else {
            if (v72 == v5)
              v56 = 1;
            if ((v56 != 1 || v17 != v4) || ((!v4 && (v47 != v62)))) goto label_10093bb08;
            v110 = v64;
            v111 = v54;
            v114 = v39;
            v115 = v66;
            v61 = v64;
            v62 = v66;
          }
        }
        else {
label_10093ba04:
          v39 = v4;
          v54 = v5;
        }
        v64 = v61;
        v34 = v108;
      } while (v109 < v34);
      v66 = v62;
      v71 = v54;
      v72 = v60;
      if (v64 != v55) goto label_10093bbe8;
label_10093b9d4:
      v110 = 2;
      v62 = v66;
      v55 = v64;
      v54 = v71;
      v60 = v72;
      if (v71 != v72 && !v64 || v39 != v57) goto label_10093bbe8;
      if (v39) {
label_10093c900:
        v110 = 2;
        v20 = v27;
        v140 = (unsigned int)((unsigned long)v75 >> 0x20);
        v139 = v75;
        v144 = (undefined7)((unsigned long)v77 >> 8);
        v143 = v77;
        v142 = (undefined7)((unsigned long)v76 >> 8);
        v141 = v76;
        v148 = (unsigned int)((unsigned long)v79 >> 0x20);
        v147 = v79;
        v146 = (unsigned int)((unsigned long)v78 >> 0x20);
        v145 = (unsigned int)v78;
        v149 = v80;
        __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent6finish(&v19,&v20,a1);
        if (v83)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v83 * 0x38,8);
        (**(void **)(v90 + 0x20))(v93,v91,v92);
        a0[0xc] = v105;
        a0[0xd] = v106;
        a0[0xe] = v30;
        a0[0xf] = v94;
        a0[0x10] = v95;
        a0[0x11] = *(unsigned long *)v8;
        a0[0x12] = *(unsigned long *)&v8[8];
        a0[4] = (long)v96;
        a0[5] = (long)v97;
        a0[6] = CONCAT44(v99,v98);
        a0[7] = v100;
        a0[8] = v101;
        a0[9] = v102;
        a0[10] = v103;
        a0[0xb] = v104;
        *a0 = v23;
        a0[1] = v81;
        a0[2] = v82;
        a0[3] = v19;
        return;
      }
      v47 = v40;
      v68 = v64;
      if (v66 == v40) goto label_10093c900;
label_10093bc54:
      if (v47 < v66) {
        *(unsigned __int128 *)v13 = *a1;
        *(unsigned __int128 *)v16 = a1[1];
        v126 = SUB164(*(unsigned __int128 *)v13,0xc);
        v125 = SUB164(*(unsigned __int128 *)v13,8);
        v24 = SUB168(*(unsigned __int128 *)v13,0);
        v130 = SUB167(*(unsigned __int128 *)v16,9);
        v129 = SUB161(*(unsigned __int128 *)v16,8);
        v128 = SUB167(*(unsigned __int128 *)v16,1);
        v127 = SUB161(*(unsigned __int128 *)v16,0);
        __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,&v24);
        *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v141,CONCAT43(v140,SUB43(v139,1)));
        *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v143,v142);
        *(unsigned int *)&v13[7] = v145;
        memcpy(&v13,&v144,7);
        *(unsigned int *)&v13[0xb] = v146;
        v13[0xf] = (char)v147;
        *(char (*)[16])((long)a0 + 0x21) = *(unsigned __int128 *)v13;
        a0[6] = CONCAT44(v148,v147);
        *(char *)&a0[2] = (char)v139;
        *a0 = -1;
        a0[1] = v20;
        goto label_10093caa8;
      }
      v35 = 0;
    }
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22visible_fragment_spansCs8hsSsqM5tuH_9delta_app(v10,a3,v66,v35);
    v35 = *(unsigned long *)v10;
    if (*(unsigned long *)v10 == -1) {
      *(unsigned __int128 *)v13 = *a1;
      *(unsigned __int128 *)v16 = a1[1];
      v126 = SUB164(*(unsigned __int128 *)v13,0xc);
      v125 = SUB164(*(unsigned __int128 *)v13,8);
      v24 = SUB168(*(unsigned __int128 *)v13,0);
      v130 = SUB167(*(unsigned __int128 *)v16,9);
      v129 = SUB161(*(unsigned __int128 *)v16,8);
      v128 = SUB167(*(unsigned __int128 *)v16,1);
      v127 = SUB161(*(unsigned __int128 *)v16,0);
      __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,&v24);
      *(unsigned int *)((long)a0 + 0x11) = CONCAT13((char)v140,SUB43(v139,1));
      ((unsigned int *)a0)[5] = v140;
      *(unsigned int *)&v16[4] = v146;
      *(unsigned int *)v16 = v145;
      *(unsigned int *)&v16[8] = v147;
      *(unsigned int *)&v16[0xc] = v148;
      *(char *)&a0[2] = (char)v139;
      a0[3] = CONCAT71(v142,v141);
      a0[4] = CONCAT71(v144,v143);
      *(char (*)[16])&a0[5] = *(unsigned __int128 *)v16;
      *a0 = -1;
      a0[1] = v20;
      goto label_10093caa8;
    }
    v18 = *(unsigned long *)&v10[8];
    v26 = 0;
    v118 = 8;
    v119 = 0;
    v29 = 0;
    v120 = 8;
    v121 = 0;
    if (*(unsigned long *)v12) { // branch-flip
      v63 = 0;
      v65 = 0;
      v33 = 0;
      v2 = (unsigned long *)(*(unsigned long *)&v10[8] + *(unsigned long *)v12 * 8 * 8);
      v43 = (unsigned long *)*(unsigned long *)&v10[8];
      v67 = v66;
      do {
        v40 = v43[6];
        if (v40 == 2) break;
        v34 = *v43;
        v62 = v43[7];
        *(unsigned __int128 *)v122 = *(char (*)[16])&v43[1];
        *(unsigned __int128 *)v123 = *(char (*)[16])&v43[3];
        v124 = v43[5];
        if (v33) {
          *(unsigned __int128 *)v13 = *a1;
          *(unsigned __int128 *)v16 = a1[1];
          v140 = SUB164(*(unsigned __int128 *)v13,0xc);
          v139 = SUB164(*(unsigned __int128 *)v13,8);
          v20 = SUB168(*(unsigned __int128 *)v13,0);
          v144 = SUB167(*(unsigned __int128 *)v16,9);
          v143 = SUB161(*(unsigned __int128 *)v16,8);
          v142 = SUB167(*(unsigned __int128 *)v16,1);
          v141 = SUB161(*(unsigned __int128 *)v16,0);
          __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(v10,&v20);
label_10093c780:
          if (v35)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v35 << 6,8);
          if (v10[8] == '\x02') goto label_10093b910;
          a0[1] = *(unsigned long *)v10;
          a0[2] = *(unsigned long *)&v10[8];
          *(char (*)[16])&a0[3] = *(unsigned __int128 *)v12;
          *(char (*)[16])&a0[5] = *(unsigned __int128 *)v9;
          *a0 = -1;
          if (v29)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v29 << 5,8);
          if (v26)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v118,v26 << 6,8);
          goto label_10093caa8;
        }
        v33 = v40 != 0;
        if (v40) {
          v140 = (unsigned int)(v43[1] >> 0x20);
          v139 = v43[1];
          v142 = (undefined7)(v43[2] >> 8);
          v141 = v43[2];
          *(unsigned __int128 *)v13 = *(char (*)[16])&v43[3];
          v146 = SUB164(*(unsigned __int128 *)v13,0xc);
          v145 = SUB164(*(unsigned __int128 *)v13,8);
          v144 = SUB167(*(unsigned __int128 *)v13,1);
          v143 = SUB161(*(unsigned __int128 *)v13,0);
          v148 = (unsigned int)(v43[5] >> 0x20);
          v147 = v43[5];
          v20 = v34;
          *(unsigned __int128 *)v13 = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&v20,a4);
          v40 = SUB168(*(unsigned __int128 *)v13,8);
          if (SUB168(*(unsigned __int128 *)v13,0) != 2) {
            *(unsigned __int128 *)v16 = __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection15source_tail_endNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&v20,a5);
            v55 = SUB168(*(unsigned __int128 *)v16,8);
            if (SUB168(*(unsigned __int128 *)v16,0) != 2) {
              if (SUB168(*(unsigned __int128 *)v13,0) != 1) { // branch-flip
                if (!(SUB168(*(unsigned __int128 *)v16,0) & 1)) {
                  v49 = 1;
                  goto label_10093bddc;
                }
                v62 = v55 - v34;
label_10093bdb4:
                if (v34 <= v55) goto label_10093bdc8;
              }
              else if (!(SUB164(*(unsigned __int128 *)v16,0) & (unsigned int)(v40 != v55))) {
                v62 = v40 - v34;
                v55 = v40;
                goto label_10093bdb4;
              }
            }
          }
label_10093c6b4:
          *(unsigned __int128 *)v13 = *a1;
          *(unsigned __int128 *)v16 = a1[1];
          v126 = SUB164(*(unsigned __int128 *)v13,0xc);
          v125 = SUB164(*(unsigned __int128 *)v13,8);
          v24 = SUB168(*(unsigned __int128 *)v13,0);
          v130 = SUB167(*(unsigned __int128 *)v16,9);
          v129 = SUB161(*(unsigned __int128 *)v16,8);
          v128 = SUB167(*(unsigned __int128 *)v16,1);
          v127 = SUB161(*(unsigned __int128 *)v16,0);
          __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,&v24);
          *(unsigned int *)*v38 = CONCAT13((char)v140,SUB43(v139,1));
          *(unsigned int *)&(*v38)[3] = v140;
          *(unsigned int *)&v9[4] = v146;
          *(unsigned int *)v9 = v145;
          *(unsigned int *)&v9[0xc] = v148;
          *(unsigned int *)&v9[8] = v147;
          memcpy(&v12[1],&v142,7);
          v12[0] = v141;
          v12[8] = v143;
          memcpy(&v12[9],&v144,7);
          v10[8] = (char)v139;
          *(unsigned long *)v10 = v20;
          goto label_10093c780;
        }
label_10093bdc8:
        v49 = 0;
        if (~v34 < v62) goto label_10093c6b4;
label_10093bddc:
        if (v49 || v62) {
label_10093bde8:
          v142 = SUB167(*(unsigned __int128 *)v122,9);
          v141 = SUB161(*(unsigned __int128 *)v122,8);
          v140 = SUB164(*(unsigned __int128 *)v122,4);
          v139 = SUB164(*(unsigned __int128 *)v122,0);
          v146 = SUB164(*(unsigned __int128 *)v123,0xc);
          v145 = SUB164(*(unsigned __int128 *)v123,8);
          v144 = SUB167(*(unsigned __int128 *)v123,1);
          v143 = SUB161(*(unsigned __int128 *)v123,0);
          v148 = (unsigned int)(v124 >> 0x20);
          v147 = v124;
          v20 = v34;
          __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&v24,&v20,v49,v62,a4,v21,a4,1);
          v40 = v24;
          if (v24 == 0xffffffffffffffff) {
            *(unsigned __int128 *)v7 = *a1;
            *(unsigned __int128 *)v136 = a1[1];
            __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,v7);
            *(unsigned int *)&v10[8] = v139;
            *(unsigned long *)v10 = v20;
            *(unsigned int *)&v10[0xc] = v140;
            memcpy(&v12[1],&v142,7);
            v12[0] = v141;
            memcpy(&v12[9],&v144,7);
            v12[8] = v143;
            *(unsigned int *)&v9[4] = v146;
            *(unsigned int *)v9 = v145;
            *(unsigned int *)&v9[0xc] = v148;
            *(unsigned int *)&v9[8] = v147;
            goto label_10093c780;
          }
          if (v24 != 2) { // branch-flip
            v55 = CONCAT44(v126,v125);
            v70 = CONCAT71(v128,v127);
            v69 = CONCAT71(v130,v129);
          }
          else {
            v142 = SUB167(*(unsigned __int128 *)v122,9);
            v141 = SUB161(*(unsigned __int128 *)v122,8);
            v140 = SUB164(*(unsigned __int128 *)v122,4);
            v139 = SUB164(*(unsigned __int128 *)v122,0);
            v146 = SUB164(*(unsigned __int128 *)v123,0xc);
            v145 = SUB164(*(unsigned __int128 *)v123,8);
            v144 = SUB167(*(unsigned __int128 *)v123,1);
            v143 = SUB161(*(unsigned __int128 *)v123,0);
            v148 = (unsigned int)(v124 >> 0x20);
            v147 = v124;
            v20 = v34;
            __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19project_source_spanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1m_ECs8hsSsqM5tuH_9delta_app(&v24,&v20,v49,v62,a5,v22,a4,a6);
            if (v24 == 0xffffffffffffffff) {
              *(unsigned __int128 *)v7 = *a1;
              *(unsigned __int128 *)v136 = a1[1];
              __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,v7);
              *(unsigned int *)&v10[8] = v139;
              *(unsigned long *)v10 = v20;
              *(unsigned int *)&v10[0xc] = v140;
              memcpy(&v12[1],&v142,7);
              v12[0] = v141;
              memcpy(&v12[9],&v144,7);
              v12[8] = v143;
              *(unsigned int *)&v9[4] = v146;
              *(unsigned int *)v9 = v145;
              *(unsigned int *)&v9[0xc] = v148;
              *(unsigned int *)&v9[8] = v147;
              goto label_10093c780;
            }
            if (v24 == 2) {
              *(unsigned __int128 *)v13 = *a1;
              *(unsigned __int128 *)v16 = a1[1];
              v126 = SUB164(*(unsigned __int128 *)v13,0xc);
              v125 = SUB164(*(unsigned __int128 *)v13,8);
              v24 = SUB168(*(unsigned __int128 *)v13,0);
              v130 = SUB167(*(unsigned __int128 *)v16,9);
              v129 = SUB161(*(unsigned __int128 *)v16,8);
              v128 = SUB167(*(unsigned __int128 *)v16,1);
              v127 = SUB161(*(unsigned __int128 *)v16,0);
              __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,&v24);
              *(unsigned int *)&v10[8] = v139;
              *(unsigned long *)v10 = v20;
              *(unsigned int *)&v10[0xc] = v140;
              memcpy(&v12[1],&v142,7);
              v12[0] = v141;
              memcpy(&v12[9],&v144,7);
              v12[8] = v143;
              *(unsigned int *)&v9[4] = v146;
              *(unsigned int *)v9 = v145;
              *(unsigned int *)&v9[0xc] = v148;
              *(unsigned int *)&v9[8] = v147;
              goto label_10093c780;
            }
            v55 = CONCAT44(v126,v125);
            v70 = CONCAT71(v128,v127);
            v69 = CONCAT71(v130,v129);
          }
          v39 = v24;
          v54 = CONCAT71(v133,v132);
          v60 = v54 + v55;
          v57 = 2;
          if (!CARRY8(v54,v55))
            v57 = 0;
          if (!v24) {
            if (!CARRY8(v54,v55)) goto label_10093bf94;
            *(unsigned __int128 *)v7 = *a1;
            *(unsigned __int128 *)v136 = a1[1];
            __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,v7);
            v56 = v139 & 0xff;
            v131 = CONCAT44(v146,v145);
            *(unsigned int *)&v14[8] = v147;
            *(unsigned long *)v14 = v131;
            *(unsigned int *)&v14[0xc] = v148;
            v133 = SUB167(*(unsigned __int128 *)v14,9);
            v132 = (char)v147;
            v41 = v139 & 0xff;
            v24 = v20;
            v125 = v139;
            v126 = v140;
            v127 = v141;
            v128 = v142;
            v129 = v143;
            v130 = v144;
label_10093bf7c:
            v20 = v24;
            v139 = v125;
            v140 = v126;
            v141 = v127;
            v142 = v128;
            v143 = v129;
            v144 = v130;
            if (v70) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
              v56 = v41;
            }
            goto label_10093c564;
          }
          v57 = 1;
label_10093bf94:
          if (v40 != 2) {
            if ((v68) || (v54 < v71)) {
label_10093c35c:
              if (v131) {
                v51 = v131 << 6;
                v59 = (unsigned int *)(v69 + 0x28);
                v60 = v54;
                do {
                  v57 = *(unsigned long *)&v59[2];
                  if (v57 == 2) break;
                  v61 = *(unsigned long *)&v59[4];
                  *(unsigned __int128 *)v13 = *(char (*)[16])&v59[-10];
                  *(unsigned __int128 *)v16 = *(char (*)[16])&v59[-6];
                  v146 = (unsigned int)((unsigned long)*(unsigned long *)&v59[-2] >> 0x20);
                  v145 = (unsigned int)*(unsigned long *)&v59[-2];
                  v140 = SUB164(*(unsigned __int128 *)v13,0xc);
                  v139 = SUB164(*(unsigned __int128 *)v13,8);
                  v20 = SUB168(*(unsigned __int128 *)v13,0);
                  v144 = SUB167(*(unsigned __int128 *)v16,9);
                  v143 = SUB161(*(unsigned __int128 *)v16,8);
                  v142 = SUB167(*(unsigned __int128 *)v16,1);
                  v141 = SUB161(*(unsigned __int128 *)v16,0);
                  v147 = *v59;
                  v148._1_3_ = (undefined3)(v59[1] >> 8);
                  *(char *)&v148 = (char)((unsigned int)*(unsigned int *)((long)v59 + 1) >> 0x18);
                  if (__RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&v26,&v20,v57,v61) & 1) goto label_10093c16c;
                  if ((!(v57 & 1)) && (v32 = CARRY8(v61,v60), v60 = v61 + v60, v32)) goto label_10093c3f4;
                  v59 = &v59[0x10];
                  v51 -= 0x40;
                } while (v51);
              }
              goto label_10093c474;
            }
            if (v57 != v64) { // branch-flip
              v1 = (char)v57 - (char)v64;
label_10093c358:
              if ('\x01' <= v1) goto label_10093c35c;
            }
            else if (!v64) {
              v1 = v72 < v60;
              if (v60 < v72)
                v1 = '\xff';
              goto label_10093c358;
            }
            v20 = 0;
            v140 = (unsigned int)(v71 >> 0x20);
            v139 = v71;
            v142 = 0;
            v141 = '\0';
            v144 = v133;
            v143 = v132;
            *(unsigned long *)&v28[8] = v118;
            *(unsigned long *)v28 = v26;
            *(unsigned long *)v138 = v119;
            v26 = 0;
            v118 = 8;
            v119 = 0;
            *(unsigned long *)&v7[8] = v120;
            *(unsigned long *)v7 = v29;
            *(unsigned long *)v136 = v121;
            v29 = 0;
            v120 = 8;
            v121 = 0;
            __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceB1l_ECs8hsSsqM5tuH_9delta_app(&v23,&v20,v63,v66,v28,v7,a4,a5);
            v40 = v55 + v67;
            v68 = v57;
            v71 = v60;
            if ((!v39 && !v65) && (CARRY8(v55,v67))) {
              *(unsigned __int128 *)v7 = *a1;
              *(unsigned __int128 *)v136 = a1[1];
              __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,v7);
              v56 = v139 & 0xff;
              v131 = CONCAT44(v146,v145);
              *(unsigned int *)&v15[8] = v147;
              *(unsigned long *)v15 = v131;
              *(unsigned int *)&v15[0xc] = v148;
              v133 = SUB167(*(unsigned __int128 *)v15,9);
              v132 = (char)v147;
              v41 = v56;
              v24 = v20;
              v125 = v139;
              v126 = v140;
              v127 = v141;
              v128 = v142;
              v129 = v143;
              v130 = v144;
              goto label_10093bf7c;
            }
            v63 = 2;
            if (v67 <= v40)
              v63 = 0;
            if (v39 || v65)
              v63 = 1;
            v65 = v63;
            v66 = v40;
            v67 = v40;
            if (v70)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
            goto label_10093c570;
          }
          if (v131) {
            v51 = v131 << 6;
            v58 = (unsigned char *)(v69 + 0x28);
            v60 = v54;
            do {
              v57 = *(unsigned long *)&v58[8];
              if (v57 == 2) break;
              v6 = *v58;
              v61 = *(unsigned long *)&v58[0x10];
              *(unsigned __int128 *)v7 = *(char (*)[16])&v58[-0x28];
              *(unsigned __int128 *)v136 = *(char (*)[16])&v58[-0x18];
              v137 = *(unsigned long *)&v58[-8];
              v134 = *(unsigned int *)&v58[1];
              v135 = (undefined3)((unsigned int)*(unsigned int *)&v58[4] >> 8);
              if (a6 & 1) { // branch-flip
label_10093c00c:
                v140 = SUB164(*(unsigned __int128 *)v7,0xc);
                v139 = SUB164(*(unsigned __int128 *)v7,8);
                v20 = SUB168(*(unsigned __int128 *)v7,0);
                v144 = SUB167(*(unsigned __int128 *)v136,9);
                v143 = SUB161(*(unsigned __int128 *)v136,8);
                v142 = SUB167(*(unsigned __int128 *)v136,1);
                v141 = SUB161(*(unsigned __int128 *)v136,0);
                v146 = (unsigned int)((unsigned long)v137 >> 0x20);
                v145 = (unsigned int)v137;
                v147._1_3_ = (undefined3)v134;
                v147 = CONCAT31(SUB43(v147,1),v6);
                v148 = CONCAT31(v135,((char *)&v134)[3]);
                if (__RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&v26,&v20,v57,v61) & 1) goto label_10093c16c;
                if (!(v57 & 1)) goto label_10093bfb0;
              }
              else {
                if (v6 & 1) {
                  *(unsigned __int128 *)v13 = *(char (*)[16])&v58[-0x28];
                  *(unsigned __int128 *)v16 = *(char (*)[16])&v58[-0x18];
                  v146 = (unsigned int)((unsigned long)*(unsigned long *)&v58[-8] >> 0x20);
                  v145 = (unsigned int)*(unsigned long *)&v58[-8];
                  v140 = SUB164(*(unsigned __int128 *)v13,0xc);
                  v139 = SUB164(*(unsigned __int128 *)v13,8);
                  v20 = SUB168(*(unsigned __int128 *)v13,0);
                  v144 = SUB167(*(unsigned __int128 *)v16,9);
                  v143 = SUB161(*(unsigned __int128 *)v16,8);
                  v142 = SUB167(*(unsigned __int128 *)v16,1);
                  v141 = SUB161(*(unsigned __int128 *)v16,0);
                  v148._1_3_ = (undefined3)((unsigned int)*(unsigned int *)&v58[4] >> 8);
                  *(char *)&v148 = (char)((unsigned int)*(unsigned int *)&v58[1] >> 0x18);
                  v147._1_3_ = (undefined3)*(unsigned int *)&v58[1];
                  v147 = CONCAT31(SUB43(v147,1),1);
                  if (!__RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection13validate_baseNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1g_ECs8hsSsqM5tuH_9delta_app(&v20,a5,a4)) goto label_10093c00c;
                }
                v5 = v80;
                if (v57 & 1) goto label_10093c16c;
                v140 = SUB164(*(unsigned __int128 *)v7,0xc);
                v139 = SUB164(*(unsigned __int128 *)v7,8);
                v20 = SUB168(*(unsigned __int128 *)v7,0);
                v144 = SUB167(*(unsigned __int128 *)v136,9);
                v143 = SUB161(*(unsigned __int128 *)v136,8);
                v142 = SUB167(*(unsigned __int128 *)v136,1);
                v141 = SUB161(*(unsigned __int128 *)v136,0);
                v146 = (unsigned int)((unsigned long)v137 >> 0x20);
                v145 = (unsigned int)v137;
                v147._1_3_ = (undefined3)v134;
                v147 = CONCAT31(SUB43(v147,1),v6);
                v148 = CONCAT31(v135,((char *)&v134)[3]);
                v36 = __RINvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_15CapturedContent14capture_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&v27,a5,&v20,v61,v60);
                if (v36) {
                  *(unsigned long *)v28 = v36;
                  *(unsigned __int128 *)v13 = *a1;
                  *(unsigned __int128 *)v16 = a1[1];
                  v140 = SUB164(*(unsigned __int128 *)v13,0xc);
                  v139 = SUB164(*(unsigned __int128 *)v13,8);
                  v20 = SUB168(*(unsigned __int128 *)v13,0);
                  v144 = SUB167(*(unsigned __int128 *)v16,9);
                  v143 = SUB161(*(unsigned __int128 *)v16,8);
                  v142 = SUB167(*(unsigned __int128 *)v16,1);
                  v141 = SUB161(*(unsigned __int128 *)v16,0);
                  __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v24,&v20);
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28);
                  goto label_10093c1b4;
                }
                *(unsigned __int128 *)v13 = *a1;
                *(unsigned __int128 *)v16 = a1[1];
                v142 = SUB167(*(unsigned __int128 *)v13,9);
                v141 = SUB161(*(unsigned __int128 *)v13,8);
                v140 = SUB164(*(unsigned __int128 *)v13,4);
                v139 = SUB164(*(unsigned __int128 *)v13,0);
                v146 = SUB164(*(unsigned __int128 *)v16,0xc);
                v145 = SUB164(*(unsigned __int128 *)v16,8);
                v144 = SUB167(*(unsigned __int128 *)v16,1);
                v143 = SUB161(*(unsigned __int128 *)v16,0);
                v147 &= 0xffffff00;
                v20 = v5;
                if (__RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&v26,&v20,0,v61)) goto label_10093c16c;
label_10093bfb0:
                v32 = CARRY8(v61,v60);
                v60 = v61 + v60;
                if (v32) goto label_10093c3f4;
              }
              v58 = &v58[0x40];
              v51 -= 0x40;
            } while (v51);
          }
label_10093c474:
          if (v70)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
          v60 = v121;
          if (v121 == v29)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v29);
          v3 = (unsigned long *)(v120 + v60 * 0x20);
          *v3 = v39;
          v3[1] = v55;
          v3[2] = v54;
          *(bool *)&v3[3] = v40 == 2;
          v121 = v60 + 1;
          v40 = v55 + v67;
          if ((!v39 && !v65) && (CARRY8(v55,v67))) {
            *(unsigned __int128 *)v7 = *a1;
            *(unsigned __int128 *)v136 = a1[1];
            __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,v7);
            v56 = v139 & 0xff;
            v126 = v140;
            v131 = CONCAT44(v146,v145);
            v133 = (undefined7)(CONCAT44(v148,v147) >> 8);
            v132 = (char)v147;
            v24 = v20;
            v125 = v139;
            v130 = v144;
            v129 = v143;
            v128 = v142;
            v127 = v141;
            goto label_10093c564;
          }
          v51 = 2;
          if (v67 <= v40)
            v51 = 0;
          if (v39 || v65)
            v51 = 1;
          v65 = v51;
          v67 = v40;
          if (!(v39 & 1)) goto label_10093c574;
          goto label_10093bce8;
        }
label_10093bce8:
        v43 = &v43[8];
      } while (v43 != v2);
    }
    else {
      v63 = 0;
    }
    if (v35)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v35 << 6,8);
label_10093b910:
    v20 = v68;
    v140 = (unsigned int)(v71 >> 0x20);
    v139 = v71;
    v142 = (undefined7)(v64 >> 8);
    v144 = (undefined7)(v72 >> 8);
    v143 = v72;
    *(unsigned long *)&v10[8] = v118;
    *(unsigned long *)v10 = v26;
    *(unsigned long *)v12 = v119;
    v126 = (unsigned int)((unsigned long)v120 >> 0x20);
    v125 = v120;
    v24 = v29;
    v128 = (undefined7)(v121 >> 8);
    v127 = v121;
    v141 = v64;
    __RINvMNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projectionINtB3_11ContentPlanNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11push_spliceB1l_ECs8hsSsqM5tuH_9delta_app(&v23,&v20,v63,v66,v10,&v24,a4,a5);
  }
label_10093c16c:
  *(unsigned __int128 *)v13 = *a1;
  *(unsigned __int128 *)v16 = a1[1];
  v140 = SUB164(*(unsigned __int128 *)v13,0xc);
  v139 = SUB164(*(unsigned __int128 *)v13,8);
  v20 = SUB168(*(unsigned __int128 *)v13,0);
  v144 = SUB167(*(unsigned __int128 *)v16,9);
  v143 = SUB161(*(unsigned __int128 *)v16,8);
  v142 = SUB167(*(unsigned __int128 *)v16,1);
  v141 = SUB161(*(unsigned __int128 *)v16,0);
  __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v24,&v20);
  goto label_10093c1b4;
label_10093c3f4:
  *(unsigned __int128 *)v28 = *a1;
  *(unsigned __int128 *)v138 = a1[1];
  __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,v28);
  v131 = CONCAT44(v146,v145);
  v133 = (undefined7)(CONCAT44(v148,v147) >> 8);
  v24 = v20;
  v125 = v139;
  v126 = v140;
  v127 = v141;
  v128 = v142;
  v129 = v143;
  v130 = v144;
  v132 = (char)v147;
label_10093c1b4:
  if (v70)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v70 << 6,8);
  v56 = v125 & 0xff;
label_10093c564:
  if (v56 != 2) {
    *(unsigned int *)&v10[0xc] = v126;
    *(unsigned int *)&v10[8] = v125;
    memcpy(&v12[1],&v128,7);
    v12[0] = v127;
    memcpy(&v12[9],&v130,7);
    v12[8] = v129;
    *(unsigned long *)v10 = v24;
    v9[8] = v132;
    *(unsigned long *)v9 = v131;
    memcpy(&v9[9],&v133,7);
    goto label_10093c780;
  }
label_10093c570:
  if (v39 & 1) goto label_10093bce8;
label_10093c574:
  v32 = CARRY8(v55,v34);
  v34 = v55 + v34;
  if (v32) {
    *(unsigned __int128 *)v13 = *a1;
    *(unsigned __int128 *)v16 = a1[1];
    v126 = SUB164(*(unsigned __int128 *)v13,0xc);
    v125 = SUB164(*(unsigned __int128 *)v13,8);
    v24 = SUB168(*(unsigned __int128 *)v13,0);
    v130 = SUB167(*(unsigned __int128 *)v16,9);
    v129 = SUB161(*(unsigned __int128 *)v16,8);
    v128 = SUB167(*(unsigned __int128 *)v16,1);
    v127 = SUB161(*(unsigned __int128 *)v16,0);
    __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection18invalid_projection(&v20,&v24);
    *(unsigned int *)&v11[3] = v140;
    memcpy(&v11,(char *)&v139 + 1,3);
    v11[7] = v141;
    memcpy(&v11[8],&v142,7);
    v11[0xf] = v143;
    *v38 = *(unsigned __int128 *)v11;
    *(unsigned long *)v38[1] = CONCAT17((char)v145,v144);
    *(unsigned long *)&v38[1][8] = CONCAT17((char)v147,CONCAT43(v146,SUB43(v145,1)));
    *(unsigned long *)&v38[1][0xf] = CONCAT44(v148,v147);
    v10[8] = (char)v139;
    *(unsigned long *)v10 = v20;
    goto label_10093c780;
  }
  v62 -= v55;
  if (!v49 && !v62) goto label_10093bce8;
  goto label_10093bde8;
}
