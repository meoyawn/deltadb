// Generated c pseudocode; not original source.
// Address: 0x10097f5f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(void *a0,long *******a1,unsigned int a2,unsigned long a3) // return-dupe, ite-dedupe
{
  char v1; // w11 | w8
  long v2; // x9
  unsigned int *v3; // x10
  char *v4; // x1 | x9
  char (*v5)[16]; // x1 | x11 | x8
  long *v6; // x0 | x9
  unsigned long v7; // x11 | x12 | x9
  void *v8; // x11 | x9
  char v9 [8]; // d1 | q0 | q1 | q2 | stack - 0x180 | stack - 0x190 | stack - 0x450 | stack - 0x460 | stack - 0x4c0 | stack - 0x517 | stack - 0x518 | stack - 0x51f | stack - 0x520 | x24
  char v10 [16]; // q0 | stack - 0x50b | stack - 0x50f | stack - 0x510 | stack - 0x90
  char v11 [16]; // q0 | stack - 0x440 | stack - 0x507 | stack - 0x50b
  char v12 [16]; // q0 | q3 | stack - 0x1d0 | stack - 0x460 | stack - 0x4b0 | stack - 0xd0
  char v13 [16]; // q0 | q1 | stack - 0x460 | stack - 0x4d0 | stack - 0x510
  char v14 [16]; // q2 | stack - 0x4a0
  char v15 [16]; // q0
  char v16 [16]; // q0
  char v17 [16]; // tmp
  char v18 [16]; // tmp
  undefined8 v19; // stack - 0x570 | stack - 0xd0 | x10 | x8
  long *******v20; // d0 | stack - 0x420 | stack - 0x500 | x0 | x25 | x8 | x9
  long *******v21 [62]; // d0 | d1 | q0 | q1 | stack - 0x148 | stack - 0x150 | stack - 0x400 | stack - 0x408 | stack - 0x410 | stack - 0x418 | stack - 0x420 | stack - 0x428 | stack - 0x470 | stack - 0x478 | stack - 0x480 | stack - 0x488 | stack - 0x490 | stack - 0x80 | stack - 0xe0 | x0 | x10 | x11 | x12 | x19 | x20 | x24 | x25 | x8
  unsigned long v22; // d0 | stack - 0x460 | stack - 0x540 | x27 | x8
  long *******v23; // stack - 0x548 | x1 | x11 | x22
  long *******v24; // d0 | stack - 0x1a0 | stack - 0x460 | x10 | x23 | x25 | x8
  char v25 [16]; // q1 | stack - 0x460 | stack - 0x4d0 | x10 | x9
  long v26; // stack - 0x4af | x11 | x12
  undefined7 v27; // stack - 0x51f
  unsigned long v28; // stack - 0x238 | x8 | x9
  long *******v29; // d0 | stack - 0x420 | stack - 0x490 | x0 | x25 | x9
  long *******v30; // d0 | q0 | stack - 0x130 | stack - 0x160 | stack - 0x448 | stack - 0x458 | stack - 0x528 | stack - 0xa0 | x8
  char v31 [8]; // d1 | q0 | q1 | stack - 0x190 | stack - 0x1d0 | stack - 0x460 | stack - 0x4d0 | stack - 0xd0 | x1:x0 | x24
  char v32 [16]; // q0 | stack - 0x1b0 | stack - 0x1d0 | stack - 0x440 | stack - 0x460 | x22 | x23 | x8 | x9
  long *******v33; // d0 | q1 | stack - 0x100 | stack - 0x188 | stack - 0x448 | stack - 0x458 | stack - 0x538 | stack - 0x548 | x1 | x10 | x22 | x23 | x8 | x9
  char v34 [16]; // q0 | stack - 0x440 | stack - 0x460 | stack - 0x570 | stack - 0xb0 | stack - 0xc8 | stack - 0xd0 | x10 | x24 | x8
  long *******v35; // stack - 0x198 | stack - 0x458 | stack - 0x538 | stack - 0x548 | stack - 0xa8 | x1 | x10 | x11 | x19 | x22 | x23 | x8 | x9
  long *******v36; // d0 | q1 | stack - 0x100 | stack - 0x448 | stack - 0xa0 | w8
  unsigned long v37; // d0 | stack - 0x450 | stack - 0x460 | stack - 0x530 | x24
  bool v38; // cy | tmpcy
  bool v39; // tmpzr | w8 | zr
  bool v40; // tmpzr | zr
  int v41; // w0 | w8
  unsigned long v42; // stack - 0x460 | x0 | x10 | x11 | x19 | x2 | x8 | x9
  long *******v43; // q0 | stack - 0x198 | stack - 0x1d8 | stack - 0x1f0 | stack - 0x440 | stack - 0x458 | stack - 0x470 | stack - 0x488 | stack - 0x4e0 | stack - 0x538 | stack - 0x548 | stack - 0xb0 | x0 | x1 | x10 | x11 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  long *******v44; // stack - 0x500 | stack - 0x538 | x0 | x10 | x11 | x23 | x24 | x8 | x9
  unsigned long v45; // x1 | x10
  unsigned int v46; // w20 | w3
  unsigned int v47; // w8 | w9
  long v48; // x10 | x19 | x8 | x9
  unsigned long *v49; // x10 | x8 | x9
  unsigned long *v50; // x10 | x8 | x9
  long *v51; // x10 | x8 | x9
  long v52; // x10 | x11 | x8 | x9
  long *******v53; // q0 | stack - 0x1d8 | stack - 0x400 | stack - 0x418 | stack - 0x470 | stack - 0x488 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x548 | x1 | x10 | x11 | x12 | x19 | x2 | x20 | x22 | x23 | x25 | x8 | x9
  unsigned int v54; // stack - 0x448 | w11 | w12 | w23 | w8 | w9
  unsigned long *v55; // x11
  long *v56; // x1 | x11 | x12 | x13 | x8 | x9
  unsigned long v57; // x11
  long ******v58; // x11
  long ******v59; // x11
  long ******v60; // x11
  long *******v61; // d0 | q0 | stack - 0x128 | stack - 0x140 | stack - 0x158 | stack - 0x198 | stack - 0x1a0 | stack - 0x440 | stack - 0x458 | stack - 0x460 | stack - 0x490 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x500 | stack - 0x538 | stack - 0x548 | stack - 0x80 | stack - 0x98 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | x0 | x1 | x10 | x11 | x19 | x2 | x22 | x23 | x24 | x25 | x8 | x9
  undefined8 v62; // stack - 0x1d0 | stack - 0x1f8 | x22
  long *******v63; // stack - 0x100 | stack - 0x198 | stack - 0x1b0 | stack - 0x440 | stack - 0x450 | stack - 0x458 | stack - 0x538 | stack - 0x548 | x1 | x10 | x11 | x19 | x22 | x23 | x8 | x9
  char v64 [8]; // d1 | stack - 0x190 | stack - 0x450 | stack - 0x460 | x24
  unsigned long v65; // d0 | stack - 0x450 | stack - 0x460 | stack - 0x530 | stack - 0x540 | x0 | x10 | x11 | x12 | x2 | x22 | x24 | x27 | x8 | x9
  unsigned long v66; // stack - 0x458 | stack - 0x4c8 | x10 | x24 | x27
  long *******v67; // q0 | stack - 0x458 | stack - 0x538 | x10 | x19
  long *******v68; // d0 | q0 | q1 | stack - 0x448 | stack - 0x458 | stack - 0x528 | x9
  unsigned char v69; // stack - 0x520 | w10 | w8
  char v70; // stack - 0x518
  undefined7 v71; // stack - 0x517
  char v72; // stack - 0x510
  int v73; // stack - 0x50f | w14
  unsigned int v74; // stack - 0x50b
  undefined7 v75; // stack - 0x507
  long *******v76; // q0 | stack - 0x418 | stack - 0x4f8 | x10 | x9
  unsigned long v77; // stack - 0x4f0
  unsigned long v78; // stack - 0x4e8
  long *******v79; // stack - 0x400 | stack - 0x4e0 | x10 | x20 | x8 | x9
  char v80 [16]; // q0 | stack - 0x450 | stack - 0x4c0 | x8 | x9
  unsigned char v81; // stack - 0x4b0 | w11 | w9
  undefined7 v82; // stack - 0x4a7
  char v83; // stack - 0x4a0
  int v84; // stack - 0x49f | w15
  unsigned int v85; // stack - 0x49b | w11
  undefined7 v86; // stack - 0x497
  long *******v87; // q0 | stack - 0x418 | stack - 0x488 | x10 | x11
  unsigned long v88; // d1 | stack - 0x410 | stack - 0x480
  unsigned long v89; // q1 | stack - 0x408 | stack - 0x478
  long *******v90; // stack - 0x400 | stack - 0x470 | x10 | x12 | x20 | x8 | x9
  long *******v91; // d0 | q0 | q1 | stack - 0x188 | stack - 0x458 | stack - 0x528
  long *******v92; // d0 | d1 | q0 | q1 | stack - 0x170 | stack - 0x1b0 | stack - 0x440 | stack - 0x98 | stack - 0xb0 | stack - 0xf8 | x23 | x24 | x8
  long *******v93; // d1 | q0 | q1 | stack - 0x168 | stack - 0x438 | stack - 0x90 | stack - 0xf0 | x8
  long *******v94; // q1 | stack - 0x430 | stack - 0x88 | stack - 0xe8
  long v95; // stack - 0x230 | x11
  long v96; // stack - 0x228 | x12
  unsigned long v97; // stack - 0x1f8 | x22
  long *******v98; // stack - 0x1f0 | x10
  long *******v99; // stack - 0x1d8 | x25
  char v100 [16]; // q1 | stack - 0x1c0 | stack - 0x450
  long *******v101; // stack - 0x1b0 | stack - 0x440 | x23 | x8
  long *******v102; // d0 | q0 | stack - 0x198 | stack - 0x458 | stack - 0x538 | stack - 0x548 | stack - 0xa0 | x1 | x10 | x11 | x19 | x22 | x23 | x27 | x8 | x9
  long *******v103; // d0 | q0 | stack - 0x190 | stack - 0x98 | x24
  long *******v104; // d0 | q0 | q1 | stack - 0x188 | stack - 0x448 | stack - 0x458 | stack - 0x90
  long *******v105; // q0 | stack - 0x180 | stack - 0x440 | stack - 0x88 | stack - 0xf8 | x8
  long *******v106; // d1 | stack - 0x178 | stack - 0x438 | stack - 0x80 | stack - 0xf0 | x8
  char v107 [16]; // q0 | q1 | stack - 0x170 | x9
  long *******v108; // d0 | stack - 0x130 | stack - 0x160 | stack - 0x420 | stack - 0xa0 | x0 | x24
  long *******v109; // q0 | stack - 0x128 | stack - 0x158 | stack - 0x418 | stack - 0x98 | x9
  char v110 [16]; // d1 | q1 | q3 | stack - 0x150
  long *******v111; // stack - 0x140 | stack - 0x400 | stack - 0x80 | x10 | x19 | x8 | x9
  char v112 [16]; // q0 | stack - 0x130
  long *******v113; // d1 | stack - 0x120 | stack - 0x150 | stack - 0x90
  long *******v114; // q1 | stack - 0x118 | stack - 0x148 | stack - 0x88
  long *******v115; // stack - 0x110 | stack - 0x140 | stack - 0x80 | x8 | x9
  long *******v116; // q0 | stack - 0x180 | stack - 0xf8
  long *******v117; // d1 | stack - 0x178 | stack - 0xf0
  long *******v118; // d1 | q1 | stack - 0x170 | stack - 0x440 | stack - 0xe8
  long *******v119; // q1 | stack - 0x168 | stack - 0x438 | stack - 0xe0 | x8
  char v120 [16]; // q1 | stack - 0x450 | stack - 0xc0
  long *******v121; // stack - 0x440 | stack - 0xb0 | x24
  long *******v122; // d0 | q0 | q1 | stack - 0x100 | stack - 0x128 | stack - 0x158 | stack - 0x188 | stack - 0x458 | stack - 0x98 | x9
  long *******v123; // d0 | d1 | q0 | stack - 0x150 | stack - 0x180 | stack - 0x90 | stack - 0xf8
  long *******v124; // d1 | q0 | q1 | stack - 0x148 | stack - 0x178 | stack - 0x88 | stack - 0xf0
  long *******v125; // d1 | q1 | stack - 0x140 | stack - 0x170 | stack - 0x440 | stack - 0x80 | stack - 0xe8 | x8
  long *******v126; // q1 | stack - 0x168 | stack - 0x438 | stack - 0x78 | stack - 0xe0 | x8
  
  if (!a1)
    return;
  v46 = a3;
  v23 = a1;
  while (((!((a2 | v46) & 1) && (((long *)a0)[0xa8] != -1 && !((long *)a0)[0xd4])) && (!((long *)a0)[0xa4]))) {
    v65 = ((unsigned long *)a0)[0xd7];
    v48 = ((unsigned long *)a0)[0xaa] - v65;
    if (v65 <= ((unsigned long *)a0)[0xaa] && v48) {
      v55 = (unsigned long *)(((long *)a0)[0xa9] + v65 * 0x10 + 8);
      do {
        v65 += 1;
        if (((long ********)a0)[0xd3] < (long *******)*v55) {
          v63 = (long *******)v55[-1];
          if (v63 > ((long ********)a0)[0xd3]) goto label_10097fa0c;
          goto label_10097f690;
        }
        ((unsigned long *)a0)[0xd7] = v65;
        v55 = &v55[2];
        v48 -= 1;
      } while (v48);
    }
    v63 = (long *******)0xffffffffffffffff;
label_10097fa0c:
    if (!((unsigned int *)a0)[0x3a]) goto label_10097f690;
    v3 = (unsigned int *)((long)a0 + ((unsigned int *)a0)[0x3a] * 0x20UL + 0xd0);
    v51 = *(long **)&v3[4];
    if (((*v51 != 1) || (v65 = *(unsigned long *)&v3[6], *(unsigned int *)&v51[0x43] <= v65)) || ((*v3 & 1 || (v66 = *(unsigned long *)&v3[2], v66 != ((unsigned long *)a0)[0xd3])))) goto label_10097f690;
    if (!((unsigned int *)a0)[0x12]) goto label_1009808e0;
    v48 = (unsigned long)((unsigned int *)a0)[0x12] << 3;
    v56 = ((long **)a0)[8];
    v49 = &((unsigned long *)a0)[10];
    while( true ) {
      v52 = *v56;
      v50 = &v49[1];
      v42 = *v49;
      v45 = *(unsigned int *)(v52 + 0x228);
      if (*(unsigned int *)(v52 + 0x10) & 1) break;
      if (v45 <= v42) goto label_100980950;
      v56 = (long *)(v52 + v42 * 8 + 0x230);
      v48 -= 8;
      v49 = v50;
      if (!v48) goto label_1009808e0;
    }
    if (v45 <= v42) goto label_10097f690;
    v52 += v42 * 0x68;
    if (((*(char *)(v52 + 0x268) != *(char *)&v51[v65 * 0xd + 0x4b]) || (*(long *)(v52 + 0x248) != v51[v65 * 0xd + 0x47])) || (*(char *)(v52 + 0x250) != *(char *)&v51[v65 * 0xd + 0x48])) goto label_10097f690;
    if (!*(char *)(v52 + 0x250)) {
      if ((*(long *)(v52 + 0x251) == *(long *)((long)v51 + v65 * 0x68 + 0x241) && *(long *)(v52 + 0x259) == *(long *)((long)v51 + v65 * 0x68 + 0x249)) && *(int *)(v52 + 0x261) == *(int *)((long)v51 + v65 * 0x68 + 0x251)) goto label_1009804ec;
      goto label_10097f690;
    }
    if (*(long *)(v52 + 0x259) != *(long *)((long)v51 + v65 * 0x68 + 0x249) || *(long *)(v52 + 0x251) != *(long *)((long)v51 + v65 * 0x68 + 0x241)) goto label_10097f690;
label_1009804ec:
    if (((*(long *)(v52 + 0x240) != v51[v65 * 0xd + 0x46]) || (*(long *)(v52 + 0x230) != v51[v65 * 0xd + 0x44])) || ((!*(long *)(v52 + 0x230) && (*(long *)(v52 + 0x238) != v51[v65 * 0xd + 0x45])))) goto label_10097f690;
    v45 = *(unsigned long *)(v52 + 0x290);
    v42 = *(unsigned long *)(v52 + 0x278);
    if (v45 <= 1)
      v42 = v45;
    v57 = v51[v65 * 0xd + 0x50];
    v7 = v51[v65 * 0xd + 0x4d];
    if (v57 <= 1)
      v7 = v57;
    if (v42 != v7) goto label_10097f690;
    v56 = (long *)v51[v65 * 0xd + 0x4c];
    if (v57 <= 1)
      v56 = &v51[v65 * 0xd + 0x4c];
    v6 = (long *)*(long *)(v52 + 0x270);
    if (v45 <= 1)
      v6 = (long *)(v52 + 0x270);
    if ((!__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8hsSsqM5tuH_9delta_app(v6,v56,v42)) || (!((unsigned int *)a0)[0xc2])) goto label_10097f690;
    v48 = ((unsigned int *)a0)[0xc2] * 0x20UL;
    v56 = *(long **)((long)a0 + v48 + 0x300);
    if ((*v56 != 1) || ((v42 = *(unsigned long *)((long)a0 + v48 + 0x308), *(unsigned int *)&v56[0x43] <= v42 || (!__RNvXs1A_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_8FragmentNtNtB8_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs8hsSsqM5tuH_9delta_app(&v56[v42 * 0xd + 0x44],&v51[v65 * 0xd + 0x44]))))) goto label_10097f690;
    v53 = ((long ********)a0)[0xd5];
    if (a1 <= ((long ********)a0)[0xd5])
      v53 = a1;
    v24 = (long *******)(v66 + (long)v53);
    if (CARRY8(v66,(unsigned long)v53))
      v24 = (long *******)0xffffffffffffffff;
    if (v63 <= v24)
      v24 = v63;
    v63 = ((long ********)a0)[0xaf];
    v54 = *(unsigned int *)&(*v63)[4];
    if (v54) { // branch-flip
      v47 = 0;
      v53 = NULL;
      v60 = &(*v63)[5];
      v58 = v60;
      do {
        v59 = &v58[2];
        v47 |= (unsigned int)*v58;
        v53 = (long *******)((long)v58[1] + (long)v53);
        v58 = v59;
      } while (v59 != &v60[v54 * 2UL]);
      if (v24 <= v53)
        v53 = v24;
      if (!(v47 & 1))
        v24 = v53;
    }
    else {
      v24 = NULL;
    }
    *(unsigned __int128 *)v31 = __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB7_9allocator12ArcAllocatorE14parent_trackerCs8hsSsqM5tuH_9delta_app(v63);
    *(unsigned int *)&v36 = 0;
    *(unsigned long *)v9 = (char[8])v63;
    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v31,&v24,0);
    if (!(unsigned int)v36) goto label_10097f690;
    v48 = (unsigned long)(unsigned int)v36 * 0x20;
    v51 = *(long **)&v9[v48];
    if (((*v51 != 1) || (v60 = (long ******)(&v36)[(unsigned long)(unsigned int)v36 * 4], (long ******)(unsigned long)*(unsigned int *)&v51[0x43] <= v60)) || (*(unsigned int *)&v31[v48] & 1)) goto label_10097f690;
    v63 = *(long ********)&v9[v48 + -8];
    v54 = (unsigned int)v36;
    if (((unsigned int *)a0)[0x3a] <= (unsigned int)v36)
      v54 = ((unsigned int *)a0)[0x3a];
    v48 = v54 + 1UL;
    v52 = 0x108;
    do {
      v48 -= 1;
      if (!v48) goto label_10097f690;
      v50 = (unsigned long *)((long)a0 + v52);
      v2 = v52 + 0x20;
      v49 = (unsigned long *)((long)&v37 + v52);
      v52 = v2;
    } while (*v50 == *v49);
    if (*v49 <= *v50) goto label_10097f690;
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(a0,&v51[(long)v60 * 0xd + 0x46]);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0,&v51[(long)v60 * 0xd + 0x46]);
    memcpy((void *)((long)a0 + 0xd0),v31,0x220);
    v48 = ((long *)a0)[0xd3];
    ((long ********)a0)[0xd3] = v63;
    v48 = (long)v63 - v48;
    ((long *)a0)[0xd5] = ((long *)a0)[0xd5] - v48;
    a1 = (long *******)((long)a1 - v48);
label_10097f66c:
    v23 = a1;
    if (!a1)
      return;
  }
label_10097f690:
  if (!((unsigned int *)a0)[0x12]) {
label_1009808e0:
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
label_1009808f8:
    if ((long *******)0x2 <= v90)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(long)v90 << 5,8);
    goto label_100980914;
  }
  v48 = (unsigned long)((unsigned int *)a0)[0x12] << 3;
  v51 = ((long **)a0)[8];
  v49 = &((unsigned long *)a0)[10];
  while( true ) {
    v52 = *v51;
    v50 = &v49[1];
    v42 = *v49;
    v45 = *(unsigned int *)(v52 + 0x228);
    if (*(unsigned int *)(v52 + 0x10) & 1) break;
    if (v45 <= v42) goto label_100980950;
    v51 = (long *)(v52 + v42 * 8 + 0x230);
    v48 -= 8;
    v49 = v50;
    if (!v48) goto label_1009808e0;
  }
  if (v45 <= v42) {
    if (!((unsigned int *)a0)[0xc2])
      return;
    v48 = ((unsigned int *)a0)[0xc2] * 0x20UL;
    v51 = *(long **)((long)a0 + v48 + 0x300);
    if (*v51 != 1)
      return;
    v65 = *(unsigned long *)((long)a0 + v48 + 0x308);
    if (*(unsigned int *)&v51[0x43] <= v65)
      return;
    *(unsigned __int128 *)v9 = *(char (*)[16])&v51[v65 * 0xd + 0x46];
    v92 = (long *******)v51[v65 * 0xd + 0x48];
    v93 = (long *******)v51[v65 * 0xd + 0x49];
    v21[0] = SUB168(*(char (*)[16])&v51[v65 * 0xd + 0x4a],8);
    v94 = SUB168(*(char (*)[16])&v51[v65 * 0xd + 0x4a],0);
    v61 = *(long ********)*(char (*)[16])&v51[v65 * 0xd + 0x44];
    v43 = (long *******)v51[v65 * 0xd + 0x45];
    *(unsigned __int128 *)v12 = *(char (*)[16])&v51[v65 * 0xd + 0x44];
    v53 = (long *******)v51[v65 * 0xd + 0x4d];
    v63 = (long *******)v51[v65 * 0xd + 0x4c];
    if ((long *******)v51[v65 * 0xd + 0x50] <= (long *******)0x1) {
      v53 = (long *******)v51[v65 * 0xd + 0x50];
      v63 = (long *******)&v51[v65 * 0xd + 0x4c];
    }
    a1 = (long *******)((long)v53 << 5);
    if (v53 <= 1) {
      memcpy(&v21[1],v63,(unsigned long)a1);
      v48 = 0x20;
label_10097f95c:
      *(long ********)((long)v21 + v48 + 8) = v53;
      v108 = v21[1];
      v109 = v21[2];
      *(unsigned long *)&v110[8] = (unsigned long)v21[4];
      *(unsigned long *)v110 = (unsigned long)v21[3];
      v111 = v21[5];
      v103 = (long *******)*(unsigned long *)v9;
      v104 = v36;
      *(unsigned long *)&v107[8] = (unsigned long)v21[0];
      *(unsigned long *)v107 = (unsigned long)v94;
      v106 = v93;
      v105 = v92;
      memcpy(&v31,&v12,0x10);
      v24 = v61;
      v102 = v43;
      v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(a0,&v24,a2,&v23,a3);
      if ((long *******)0x2 <= v111)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v108,(long)v111 << 5,8);
      a1 = v23;
      if (!(v65 & 1))
        return;
      goto label_10097f66c;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v44 = (long *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,8);
    if (v44) {
      memcpy(v44,v63,(unsigned long)a1);
      v21[1] = v44;
      v48 = 8;
      v21[5] = v53;
      goto label_10097f95c;
    }
    goto label_100980968;
  }
  v52 += v42 * 0x68;
  *(unsigned __int128 *)v9 = *(char (*)[16])(v52 + 0x240);
  v92 = *(long ********)(v52 + 0x250);
  v93 = *(long ********)(v52 + 600);
  v21[0] = SUB168(*(char (*)[16])(v52 + 0x260),8);
  v94 = SUB168(*(char (*)[16])(v52 + 0x260),0);
  v65 = *(unsigned long *)*(char (*)[16])(v52 + 0x230);
  v61 = *(long ********)(v52 + 0x238);
  *(unsigned __int128 *)v12 = *(char (*)[16])(v52 + 0x230);
  v53 = *(long ********)(v52 + 0x278);
  v8 = *(void **)(v52 + 0x270);
  if (*(long ********)(v52 + 0x290) <= (long *******)0x1) {
    v53 = *(long ********)(v52 + 0x290);
    v8 = (void *)(v52 + 0x270);
  }
  v63 = (long *******)((long)v53 << 5);
  if (v53 <= (long *******)0x1) {
    memcpy(&v21[1],v8,(unsigned long)v63);
    v48 = 0x20;
label_10097f818:
    *(long ********)((long)v21 + v48 + 8) = v53;
    v20 = v21[1];
    v76 = v21[2];
    v77 = (unsigned long)v21[3];
    v78 = (unsigned long)v21[4];
    v79 = v21[5];
    v37 = (unsigned long)*(unsigned long *)v9;
    v68 = v36;
    *(unsigned long *)&v13[8] = (unsigned long)v21[0];
    *(unsigned long *)v13 = (unsigned long)v94;
    v71 = (undefined7)((unsigned long)v93 >> 8);
    v70 = SUB81(v93,0);
    v27 = (undefined7)((unsigned long)v92 >> 8);
    v69 = (unsigned char)v92;
    v75 = (undefined7)((unsigned long)v21[0] >> 8);
    v74 = SUB164(*(unsigned __int128 *)v13,5);
    v73 = (unsigned long)v94 >> 8;
    v72 = SUB81(v94,0);
    v22 = v65; // branch-flip
    v67 = v61;
    memcpy(&v31,&v12,0x10);
    if (((unsigned int *)a0)[0xc2]) {
      v48 = ((unsigned int *)a0)[0xc2] * 0x20UL;
      v51 = *(long **)((long)a0 + v48 + 0x300);
      if ((*v51 != 1) || (v65 = *(unsigned long *)((long)a0 + v48 + 0x308), *(unsigned int *)&v51[0x43] <= v65)) goto label_10097f8dc;
      *(unsigned __int128 *)v9 = *(char (*)[16])&v51[v65 * 0xd + 0x46];
      v92 = (long *******)v51[v65 * 0xd + 0x48];
      v93 = (long *******)v51[v65 * 0xd + 0x49];
      v21[0] = SUB168(*(char (*)[16])&v51[v65 * 0xd + 0x4a],8);
      v94 = SUB168(*(char (*)[16])&v51[v65 * 0xd + 0x4a],0);
      v42 = *(unsigned long *)*(char (*)[16])&v51[v65 * 0xd + 0x44];
      v66 = v51[v65 * 0xd + 0x45];
      *(unsigned __int128 *)v13 = *(char (*)[16])&v51[v65 * 0xd + 0x44];
      v53 = (long *******)v51[v65 * 0xd + 0x4d];
      v56 = (long *)v51[v65 * 0xd + 0x4c];
      if ((long *******)v51[v65 * 0xd + 0x50] <= (long *******)0x1) {
        v53 = (long *******)v51[v65 * 0xd + 0x50];
        v56 = &v51[v65 * 0xd + 0x4c];
      }
      v63 = (long *******)((long)v53 << 5);
      if (2 <= v53) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v61 = (long *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v63,8);
        if (!v61) goto label_10098095c;
        memcpy(v61,v56,(unsigned long)v63);
        v21[1] = v61;
        v48 = 8;
        v21[5] = v53;
      }
      else {
        memcpy(&v21[1],v56,(unsigned long)v63);
        v48 = 0x20;
      }
      v65 = v37;
      *(long ********)((long)v21 + v48 + 8) = v53;
      *(unsigned long *)&v12[8] = (unsigned long)v93;
      *(unsigned long *)v12 = (unsigned long)v92;
      *(unsigned long *)&v14[8] = (unsigned long)v21[0];
      *(unsigned long *)v14 = (unsigned long)v94;
      v86 = (undefined7)((unsigned long)v21[0] >> 8);
      v85 = SUB164(*(unsigned __int128 *)v14,5);
      v84 = (unsigned long)v94 >> 8;
      v83 = SUB81(v94,0);
      v29 = v21[1];
      v87 = v21[2];
      v88 = v21[3];
      v89 = v21[4];
      v90 = v21[5];
      memcpy(&v80,&v9,0x10);
      v82 = (undefined7)((unsigned long)v93 >> 8);
      v26 = SUB168(*(unsigned __int128 *)v12,1);
      v81 = (unsigned char)v92;
      ((unsigned char *)&v85)[3] = (unsigned char)v21[0];
      *(unsigned long *)&v80[8] = SUB168(*(unsigned __int128 *)v9,8);
      v54 = (unsigned int)((unsigned char *)&v85)[3];
      v54 -= v74 >> 0x18;
      v63 = (long *******)(unsigned long)v54;
      memcpy(&v80,&v9,0x10);
      memcpy(&v25,&v13,0x10);
      memcpy(&v31,&v13,0x10);
      if (((v54) || (v39 = v68 != (long *******)*(unsigned long *)&v80[8], v39)) || (v69 != v81)) {
label_10097fc30:
        v38 = (unsigned long)*(unsigned long *)&v80[8] < v68;
        v40 = (long *******)*(unsigned long *)&v80[8] != v68;
        v39 = v68 < (unsigned long)*(unsigned long *)&v80[8];
        v47 = v39;
        if (v38)
          v47 = 0xffffffff;
        if ((v40) || (v47 = (unsigned int)v81 - (unsigned int)v69, v47 & 0xff)) {
          if (v47 & 0xff)
            v54 = v47;
        }
        else {
          v65 = 0x10;
          if (!((unsigned long)v92 & 1))
            v65 = 0x14;
          v41 = memcmp(&v26,&v27,v65);
          v47 = 0 < v41;
          if (v41 <= -1)
            v47 = 0xffffffff;
          if (v47 & 0xff)
            v54 = v47;
        }
        v1 = v54;
        if ('\x01' <= v1) { // branch-flip
          if (!(__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(a0,v25,a2,&v23,a3) & 1)) {
            v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&v22,a2,&v23,a3,0);
label_10097fd24:
            if (!(v65 & 1)) goto label_1009808f8;
          }
        }
        else if (!(__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&v22,a2,&v23,a3,0) & 1)) {
          v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E22join_incoming_fragmentCs8hsSsqM5tuH_9delta_app(a0,v25,a2,&v23,a3);
          goto label_10097fd24;
        }
      }
      else {
        if (!(v69 & 1)) {
          if (!((CONCAT17(v70,v27) != v26 || CONCAT17(v72,v71) != CONCAT17(v83,v82)) || v73 != v84)) goto label_10097fb60;
          goto label_10097fc30;
        }
        if (CONCAT17(v72,v71) != CONCAT17(v83,v82) || CONCAT17(v70,v27) != v26) goto label_10097fc30;
label_10097fb60:
        *(unsigned long *)v80 = SUB168(*(unsigned __int128 *)v9,0);
        v48 = ((long *)a0)[0xd4];
        v45 = v48 + *(unsigned long *)v80;
        v7 = v37 - v45;
        v1 = v45 <= v37 && v7;
        if (v45 > v37)
          v1 = '\xff';
        if (v1) {
          if (v1 == '\x01') {
            if (v42 & 1)
              v66 = 0xffffffffffffffff;
            v65 = v66 - v48;
            if (v7 <= v66 - v48)
              v65 = v7;
            v53 = v21[2];
            if (v21[5] <= (long *******)0x1)
              v53 = v21[5];
            if (!v53) {
              v52 = 0;
              if (v65 <= ((unsigned long *)a0)[0xd5])
                v52 = ((unsigned long *)a0)[0xd5] - v65;
              ((long *)a0)[0xd5] = v52;
            }
            ((unsigned long *)a0)[0xd4] = v65 + v48;
            if (v66 <= v65 + v48) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
              ((unsigned long *)a0)[0xd4] = 0;
            }
            goto label_10097fbf0;
          }
          v65 = __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&v22,a2,&v23,a3,1,v45 - v37);
          goto label_10097fd24;
        }
        __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E26target_fragment_for_resultCs8hsSsqM5tuH_9delta_app(&v28,a0);
        v53 = v99;
        v62 = v97;
        if ((v22) && (*(unsigned long *)v25)) {
          if (a2 & 1) { // branch-flip
            v43 = v90;
            v61 = v29;
            v53 = v87;
            v44 = (long *******)&v29;
          }
          else {
            v43 = v79;
            v61 = v20;
            v53 = v76;
            v44 = (long *******)&v20;
          }
          if (v43 <= (long *******)0x1) {
            v53 = v43;
            v61 = v44;
          }
          v92 = NULL;
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(v31,v61,&v61[(long)v53 * 4]);
          v63 = v92;
          memcpy(&v32,&v31,0x10);
          memcpy(&v12,&v32,0x10);
          memcpy(&v100,&v9,0x10);
          v101 = v92;
          v53 = v76;
          if (v79 <= (long *******)0x1)
            v53 = v79;
          *(unsigned long *)&v32[8] = SUB168(*(unsigned __int128 *)v31,8);
          if (v92 <= (long *******)0x1)
            *(long ********)&v32[8] = v92;
          v39 = v53 == *(long ********)&v32[8];
          memcpy(&v32,&v12,0x10);
          if (v39) {
            *(unsigned long *)v32 = SUB168(*(unsigned __int128 *)v31,0);
            v62 = *(unsigned long *)v32;
            v4 = (char *)*(unsigned long *)v32;
            if (v92 <= (long *******)0x1)
              v4 = v32;
            v61 = v20;
            if (v79 <= (long *******)0x1)
              v61 = (long *******)&v20;
            if (__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8hsSsqM5tuH_9delta_app(v61,v4,v53) & 1) {
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
              if (((unsigned int *)a0)[0x3a]) {
                v48 = ((unsigned int *)a0)[0x3a] * 0x20UL;
                v51 = *(long **)((long)a0 + v48 + 0xe0);
                if ((*v51 == 1) && (*(unsigned long *)((long)a0 + v48 + 0xe8) < (unsigned long)*(unsigned int *)&v51[0x43]))
                  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0xd0);
              }
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
              ((unsigned long *)a0)[0xd4] = 0;
              v23 = NULL;
              if ((long *******)0x2 <= v63)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,(long)v63 << 5,8);
              goto label_10098028c;
            }
          }
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0ECs8hsSsqM5tuH_9delta_app(a0,1,v32);
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
          if (((unsigned int *)a0)[0x3a]) {
            v48 = ((unsigned int *)a0)[0x3a] * 0x20UL;
            v51 = *(long **)((long)a0 + v48 + 0xe0);
            if ((*v51 == 1) && (*(unsigned long *)((long)a0 + v48 + 0xe8) < (unsigned long)*(unsigned int *)&v51[0x43]))
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0xd0);
          }
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
          ((unsigned long *)a0)[0xd4] = 0;
          v23 = NULL;
label_10098028c:
          if ((v28 == 2) || (v99 <= 1)) goto label_10097fbf0;
          v62 = v97;
          v53 = v99;
        }
        else {
          v61 = v67;
          if (v22 & 1)
            v61 = (long *******)0xffffffffffffffff;
          v66 = *(unsigned long *)&v25[8];
          if (*(unsigned long *)v25 & 1)
            v66 = 0xffffffffffffffff;
          v63 = (long *******)(v66 - ((long *)a0)[0xd4]);
          if (v61 <= v63)
            v63 = v61;
          if (v28 == 2) {
            v53 = v87; // branch-flip
            if (a2 & 1) {
              v43 = v87;
              if (v90 <= (long *******)0x1)
                v43 = v90;
              if (!v43) {
                v43 = a1;
                if (v63 <= a1)
                  v43 = v63;
                v23 = (long *******)((long)a1 - (long)v43);
                v63 = v43;
                if (v90 <= (long *******)0x1)
                  v53 = v90;
                goto label_100980148;
              }
              if (v90 <= (long *******)0x1)
                v53 = v90;
              if (v53) goto label_10097fe6c;
label_10098014c:
              v48 = 0;
              if (v63 <= ((long ********)a0)[0xd5])
                v48 = (long)((long ********)a0)[0xd5] - (long)v63;
              ((long *)a0)[0xd5] = v48;
              if (v63 == v61) goto label_10097fe74;
label_100980164:
              v122 = (long *******)CONCAT71(v27,v69);
              v30 = v68;
              v123 = (long *******)CONCAT71(v71,v70);
              v10[8] = v72;
              *(unsigned long *)v10 = (unsigned long)v123;
              *(unsigned int *)&v10[9] = v73;
              memcpy(&v10[0xd],&(undefined3)v74,3);
              v124 = SUB168(*(unsigned __int128 *)v10,8);
              v125 = (long *******)CONCAT71(v75,((char *)&v74)[3]);
              v53 = v76;
              v61 = v20;
              if (v79 <= (long *******)0x1) {
                v53 = v79;
                v61 = (long *******)&v20;
              }
              v105 = NULL;
              __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&v24,v61,&v61[(long)v53 * 4]);
              v102 = v30;
              v103 = v122;
              v105 = v124;
              v104 = v123;
              v106 = v125;
              v24 = (long *******)((long)v63 + v65);
              v33 = v63;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(a0,1,&v24,&v33);
              *(unsigned long *)&v17[8] = 0;
              *(unsigned long *)v17 = (unsigned long)v63;
              *(unsigned __int128 *)v31 = *(unsigned __int128 *)v17 << 0x40;
              v36 = v30;
              *(unsigned long *)v9 = (char[8])v65;
              v92 = v122;
              v94 = v124;
              v93 = v123;
              v21[0] = v125;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v31,1);
              v48 = ((long *)a0)[0xa7];
              if (v48 == ((long *)a0)[0xa5])
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
              v49 = (unsigned long *)(((long *)a0)[0xa6] + v48 * 0x30);
              *v49 = (unsigned long)v24;
              v49[1] = (unsigned long)v102;
              v49[2] = (unsigned long)v103;
              v49[3] = (unsigned long)v104;
              *(unsigned long *)&v15[8] = (unsigned long)v106;
              *(unsigned long *)v15 = (unsigned long)v105;
              *(char (*)[16])&v49[4] = *(unsigned __int128 *)v15;
              ((long *)a0)[0xa7] = v48 + 1;
            }
            else {
              if (v90 <= (long *******)0x1)
                v53 = v90;
label_100980148:
              if (!v53) goto label_10098014c;
label_10097fe6c:
              if (v63 != v61) goto label_100980164;
label_10097fe74:
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
            }
            v65 = ((long *)a0)[0xd4] + (long)v63;
            ((unsigned long *)a0)[0xd4] = v65;
            if (v66 <= v65) {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
              ((unsigned long *)a0)[0xd4] = 0;
            }
            goto label_10098028c;
          }
          v43 = (long *******)((v95 - v65) + v96);
          if (v63 <= v43)
            v43 = v63;
          v44 = v63;
          if (!(v28 & 1))
            v44 = v43;
          if (a2 & 1) { // branch-flip
            v43 = v87;
            if (v90 <= (long *******)0x1)
              v43 = v90;
            v49 = (unsigned long *)v25;
          }
          else {
            v43 = v98;
            if (v99 <= (long *******)0x1)
              v43 = v99;
            v49 = &v22;
          }
          v63 = v44;
          if (!v43) {
            v63 = a1;
            if (v44 <= a1)
              v63 = v44;
            v23 = (long *******)((long)a1 - (long)v63);
          }
          v43 = v98;
          if (v99 <= (long *******)0x1)
            v43 = v99;
          if (v43) { // branch-flip
            v43 = v87;
            if (v90 <= (long *******)0x1)
              v43 = v90;
            if (!v43) goto label_1009802e0;
label_10097fef8:
            if (v63 >= v61) goto label_100980300;
label_10097ff08:
            memcpy(&v9[1],&v27,7);
            v9[0] = v69;
            v9[8] = v70;
            memcpy(&v9[9],&v71,7);
            v91 = v68;
            *(unsigned long *)v31 = (char[8])v37;
            *(unsigned int *)&v11[5] = v74;
            v11._0_5_ = CONCAT41(v73,v72);
            memcpy(&v11[9],&v75,7);
            v93 = SUB168(*(unsigned __int128 *)v11,8);
            v92 = (long *******)CONCAT35((undefined3)v74,CONCAT41(v73,v72));
            v42 = v49[9];
            v50 = (unsigned long *)v49[8];
            if (v49[0xc] <= 1) {
              v42 = v49[0xc];
              v50 = &v49[8];
            }
            v125 = NULL;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(&v30,v50,&v50[v42 * 4]);
            v111 = v125;
            *(unsigned long *)&v110[8] = (unsigned long)v124;
            *(unsigned long *)v110 = (unsigned long)v123;
            v103 = (long *******)*(unsigned long *)v31;
            v104 = v91;
            v106 = SUB168(*(unsigned __int128 *)v9,8);
            v105 = SUB168(*(unsigned __int128 *)v9,0);
            v108 = v30;
            v109 = v122;
            *(unsigned long *)&v107[8] = (unsigned long)v93;
            *(unsigned long *)v107 = (unsigned long)v92;
            v24 = NULL;
            v61 = v122;
            if (v125 <= (long *******)0x1)
              v61 = v125;
            v102 = v63;
            if ((v46) && (!v61)) {
              *(unsigned __int128 *)v31 = *(char (*)[16])((long)a0 + 0x558);
              *(unsigned __int128 *)v9 = *(char (*)[16])((long)a0 + 0x568);
              __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(&v24,v31);
              v33 = v104;
              v116 = v105;
              v117 = v106;
              v118 = (long *******)*(unsigned long *)v107;
              v119 = (long *******)*(unsigned long *)&v107[8];
              *(unsigned long *)&v112[8] = (unsigned long)v109;
              *(unsigned long *)v112 = (unsigned long)v108;
              v113 = (long *******)*(unsigned long *)v110;
              v114 = (long *******)*(unsigned long *)&v110[8];
              v115 = v111;
              v61 = v102;
              v64 = (char[8])v103;
              if ((unsigned long)v24 & 1) {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("split prefixes are boundedinternal error: entered unreachable code: empty internal node",0x1a,0x10953c608); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
            }
            else {
              v33 = v91;
              v118 = v92;
              v119 = v93;
              *(unsigned long *)&v112[8] = (unsigned long)v122;
              *(unsigned long *)v112 = (unsigned long)v30;
              v113 = v123;
              v114 = v124;
              v115 = v125;
              v61 = v63;
              v64 = *(unsigned long *)v31;
            }
            v123 = v105;
            v122 = v33;
            v125 = v118;
            v124 = v106;
            v126 = v119;
            v30 = (long *******)((long)v61 + (long)v64);
            v116 = v105;
            v117 = v106;
            v35 = v61;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B1a_INtB1a_13FragmentIndexB1X_B2x_E20split_at_fragment_id0ECs8hsSsqM5tuH_9delta_app(a0,1,&v30,&v35);
            *(unsigned long *)&v18[8] = 0;
            *(unsigned long *)v18 = (unsigned long)v61;
            *(unsigned __int128 *)v31 = *(unsigned __int128 *)v18 << 0x40;
            v36 = v33;
            *(unsigned long *)v9 = v64;
            v92 = v116;
            v93 = v117;
            v94 = v118;
            v21[0] = v119;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(a0,v31,1);
            v48 = ((long *)a0)[0xa7];
            if (v48 == ((long *)a0)[0xa5])
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_((long)a0 + 0x528);
            v49 = (unsigned long *)(((long *)a0)[0xa6] + v48 * 0x30);
            *v49 = (unsigned long)v30;
            v49[1] = (unsigned long)v122;
            v49[2] = (unsigned long)v123;
            v49[3] = (unsigned long)v124;
            *(unsigned long *)&v16[8] = (unsigned long)v126;
            *(unsigned long *)v16 = (unsigned long)v125;
            *(char (*)[16])&v49[4] = *(unsigned __int128 *)v16;
            ((long *)a0)[0xa7] = v48 + 1;
            if (((unsigned int *)a0)[0x3a]) {
              v48 = ((unsigned int *)a0)[0x3a] * 0x20UL;
              v51 = *(long **)((long)a0 + v48 + 0xe0);
              if ((((*v51 == 1) && (v42 = *(unsigned long *)((long)a0 + v48 + 0xe8), v42 < *(unsigned int *)&v51[0x43])) && (!(*(unsigned int *)&v51[v42 * 0xd + 0x44] & 1))) && ((unsigned long)(v51[v42 * 0xd + 0x46] + v51[v42 * 0xd + 0x45]) <= (long)v63 + v65)) {
label_100980764:
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0xd0);
              }
            }
          }
          else {
            ((long *)a0)[0xd3] = ((long *)a0)[0xd3] + (long)v63;
            v43 = v87;
            if (v90 <= (long *******)0x1)
              v43 = v90;
            if (v43) goto label_10097fef8;
label_1009802e0:
            v48 = 0;
            if (v63 <= ((long ********)a0)[0xd5])
              v48 = (long)((long ********)a0)[0xd5] - (long)v63;
            ((long *)a0)[0xd5] = v48;
            if (v61 > v63) goto label_10097ff08;
label_100980300:
            v42 = v49[9];
            v50 = (unsigned long *)v49[8];
            if (v49[0xc] <= 1) {
              v42 = v49[0xc];
              v50 = &v49[8];
            }
            v92 = NULL;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEECs8hsSsqM5tuH_9delta_app(v31,v50,&v50[v42 * 4]);
            v43 = v92;
            v121 = v92;
            memcpy(&v34,&v31,0x10);
            memcpy(&v12,&v34,0x10);
            memcpy(&v120,&v9,0x10);
            *(unsigned long *)&v34[8] = SUB168(*(unsigned __int128 *)v31,8);
            v61 = *(unsigned long *)&v34[8];
            if (v92 <= (long *******)0x1)
              v61 = v92;
            *(unsigned long *)v34 = SUB168(*(unsigned __int128 *)v31,0);
            v19 = *(unsigned long *)v34;
            if ((v46) && (!v61)) {
              v48 = 8;
              v5 = (char (*)[16])*(unsigned long *)v34;
              if (v92 <= (long *******)0x1) {
                v48 = 0x20;
                v5 = &v34;
              }
              *(unsigned __int128 *)v13 = *(char (*)[16])((long)a0 + 0x568);
              *v5 = *(char (*)[16])((long)a0 + 0x558);
              v5[1] = *(unsigned __int128 *)v13;
              *(unsigned long *)&v34[v48] = 1;
            }
            v61 = v76;
            if (v79 <= (long *******)0x1)
              v61 = v79;
            if (v92 <= (long *******)0x1)
              *(long ********)&v34[8] = v92;
            if (v61 != *(long ********)&v34[8]) {
label_100980454:
              memcpy(&v34,&v12,0x10);
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs8_B1a_INtB1a_20WorktreeFragmentJoinB2x_B2x_B2x_E20join_shared_fragment0ECs8hsSsqM5tuH_9delta_app(a0,1,v34);
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
              if (!((unsigned int *)a0)[0x3a]) goto label_10098076c;
              v48 = ((unsigned int *)a0)[0x3a] * 0x20UL;
              v51 = *(long **)((long)a0 + v48 + 0xe0);
              if ((((*v51 != 1) || (v42 = *(unsigned long *)((long)a0 + v48 + 0xe8), *(unsigned int *)&v51[0x43] <= v42)) || (*(unsigned int *)&v51[v42 * 0xd + 0x44] & 1)) || ((long)v63 + v65 < (unsigned long)(v51[v42 * 0xd + 0x46] + v51[v42 * 0xd + 0x45]))) goto label_10098076c;
              goto label_100980764;
            }
            v5 = (char (*)[16])*(unsigned long *)v34;
            if (v92 <= (long *******)0x1)
              v5 = &v34;
            v44 = v20;
            if (v79 <= (long *******)0x1)
              v44 = (long *******)&v20;
            memcpy(&v34,&v12,0x10);
            v42 = __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCs8hsSsqM5tuH_9delta_app(v44,v5,v61);
            memcpy(&v12,&v34,0x10);
            if (!(v42 & 1)) goto label_100980454;
            __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(a0);
            if (((unsigned int *)a0)[0x3a]) {
              v48 = ((unsigned int *)a0)[0x3a] * 0x20UL;
              v51 = *(long **)((long)a0 + v48 + 0xe0);
              if (((*v51 == 1) && (v42 = *(unsigned long *)((long)a0 + v48 + 0xe8), v42 < *(unsigned int *)&v51[0x43])) && ((!(*(unsigned int *)&v51[v42 * 0xd + 0x44] & 1) && ((unsigned long)(v51[v42 * 0xd + 0x46] + v51[v42 * 0xd + 0x45]) <= (long)v63 + v65))))
                __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0xd0);
            }
            if ((long *******)0x2 <= v43)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,(long)v43 << 5,8);
          }
label_10098076c:
          v65 = ((long *)a0)[0xd4] + (long)v63;
          ((unsigned long *)a0)[0xd4] = v65;
          if (v66 <= v65) {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0);
            ((unsigned long *)a0)[0xd4] = 0;
          }
          if (v53 <= 1) goto label_10097fbf0;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,(long)v53 << 5,8);
      }
label_10097fbf0:
      if ((long *******)0x2 <= v90)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(long)v90 << 5,8);
    }
    else {
label_10097f8dc:
      if (!(__RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E20join_result_fragmentCs8hsSsqM5tuH_9delta_app(a0,&v22,a2,&v23,a3,0) & 1)) {
label_100980914:
        if (v79 > 1) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(long)v79 << 5,8);
          return;
        }
        return;
      }
    }
    a1 = v23;
    if (2 <= v79) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(long)v79 << 5,8);
      a1 = v23;
    }
    goto label_10097f66c;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v43 = (long *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v63,8);
  if (v43) {
    memcpy(v43,v8,(unsigned long)v63);
    v21[1] = v43;
    v48 = 8;
    v21[5] = v53;
    goto label_10097f818;
  }
label_10098095c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v63);
label_100980968:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a1);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("split prefixes are boundedinternal error: entered unreachable code: empty internal node",0x1a,0x10953c608);
label_100980950:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v42,v45,0x10953b050);
  goto label_10098095c;
}
