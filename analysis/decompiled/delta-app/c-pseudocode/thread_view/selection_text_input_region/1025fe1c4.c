// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::selection_text_input_region
// Address: 0x1025fe1c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view27selection_text_input_region(struct_118 *a0,unsigned long a1,struct_117 *a2,unsigned long a3) // return-dupe
{
  unsigned long v1; // stack - 0x6da0 | x21 | x27 | x3 | x8
  unsigned long v2; // stack - 0x6d98 | x1 | x20 | x21 | x27
  char v3 [16]; // d1 | q1 | stack - 0x6610 | stack - 0x6688 | stack - 0x6690 | x27
  char v4 [16]; // d0 | q0 | stack - 0x65b0 | stack - 0x65b4 | stack - 0x65b8 | stack - 0xb0 | w8 | x19 | x22 | x8 | x9
  unsigned int v5; // stack - 0x3380 | stack - 0x65a0 | w8
  unsigned long v6; // x2
  char v7 [1104]; // stack - 0x6d90
  unsigned long v8; // stack - 0x65b4 | stack - 0x65b8 | w8
  long v9; // stack - 0x68b8 | x8
  long v10; // d0 | stack - 0x6640 | stack - 0x66c0 | stack - 0x6dd0 | x24
  unsigned long v11; // d0 | stack - 0x6590 | stack - 0x6940 | w8
  unsigned long v12; // stack - 0x6d98 | x1 | x20 | x21 | x27 | x9
  char v13 [128]; // stack - 0x3368
  unsigned int v14; // stack - 0x65a0 | w8
  unsigned int v15; // stack - 0x3380 | w8
  unsigned long v16; // q0 | stack - 0x6588
  long v17 [77]; // stack - 0x6508
  unsigned long v18 [72]; // stack - 0x62a0
  long v19 [77]; // stack - 0x32e8
  unsigned long v20 [1505]; // stack - 0x3080
  long v21; // d0 | stack - 0x128 | stack - 0xa8 | stack - 0xe0 | tmp_ldxn | x19 | x8
  unsigned long v22; // stack - 0x100 | stack - 0x65a8 | stack - 0x80 | stack - 0xa0 | x0 | x10 | x2 | x21 | x25 | x8
  long v23; // stack - 0x6640 | stack - 0x6890 | stack - 0x6dd0 | x0 | x20 | x21 | x24 | x8
  unsigned long v24; // q0 | stack - 0x100 | stack - 0x120 | stack - 0x6510 | stack - 0x65a8 | stack - 0x6610 | stack - 0x6d98 | stack - 0x80 | stack - 0xa0 | stack - 0xa8 | stack - 0xd8 | x0 | x1 | x19 | x2 | x20 | x21 | x25 | x26 | x27 | x8 | x9
  unsigned long v25; // stack - 0x6510 | x19
  unsigned long *v26; // x19 | x20
  unsigned long v27; // stack - 0x100 | stack - 0x130 | stack - 0x65a8 | stack - 0x80 | stack - 0xa0 | stack - 0xb0 | x0 | x10 | x2 | x21 | x22 | x25 | x26 | x8
  undefined8 v28; // stack - 0x108 | stack - 0x88 | x25
  unsigned long v29; // stack - 0x100 | stack - 0x130 | stack - 0x6610 | stack - 0x80 | stack - 0xb0 | x21 | x22 | x27 | x8
  unsigned long v30; // d1 | stack - 0x118 | stack - 0x98 | stack - 0xd0 | x27
  unsigned long v31; // q1 | stack - 0x110 | stack - 0x90 | stack - 0xc8 | x28
  unsigned __int128 v32; // x1:x0
  long v33; // stack - 0x6630 | stack - 0x6dc0 | x1 | x23 | x8
  long v34; // stack - 0x6628 | stack - 0x6db8 | x2 | x22 | x8
  long v35; // stack - 0x6638 | stack - 0x6db0 | x8 | x9
  unsigned long v36; // stack - 0x6620 | stack - 0x6da8 | x0 | x8
  unsigned long v37; // q0 | stack - 0x6588 | stack - 0x6938
  unsigned long v38; // d1 | stack - 0x6580 | stack - 0x6930
  unsigned long v39; // q1 | stack - 0x6578 | stack - 0x6928
  char v40 [16]; // q0 | stack - 0x6570 | stack - 0x6920
  unsigned long v41; // d1 | stack - 0x6560 | stack - 0x6910
  unsigned long v42; // q1 | stack - 0x6558 | stack - 0x6908
  unsigned long v43; // d0 | stack - 0x6550 | stack - 0x6900
  unsigned long v44; // q0 | stack - 0x6548 | stack - 0x68f8
  unsigned long v45; // d1 | stack - 0x6540 | stack - 0x68f0
  unsigned long v46; // q1 | stack - 0x6538 | stack - 0x68e8
  unsigned long v47; // d0 | stack - 0x6530 | stack - 0x68e0
  unsigned long v48; // q0 | stack - 0x6528 | stack - 0x68d8
  unsigned long v49; // d1 | stack - 0x6520 | stack - 0x68d0
  unsigned long v50; // q1 | stack - 0x6518 | stack - 0x68c8
  unsigned long v51; // stack - 0x6510 | stack - 0x68c0 | x19
  unsigned long v52; // stack - 0x68b0
  long v53; // stack - 0x68a0 | x8
  long v54; // stack - 0x6898 | x0 | x19 | x8
  long v55; // stack - 0x6890 | x20 | x21
  long v56; // d0 | stack - 0x66c0
  long v57; // q0 | stack - 0x66b8
  long v58; // d1 | stack - 0x66b0
  long v59; // q1 | stack - 0x66a8
  char v60 [16]; // q0 | stack - 0x66a0
  long v61; // d1 | stack - 0x6690
  long v62; // q1 | stack - 0x6688
  long v63; // d0 | stack - 0x6680
  long v64; // q0 | stack - 0x6678
  long v65; // d1 | stack - 0x6670
  long v66; // q1 | stack - 0x6668
  long v67; // d0 | stack - 0x6660
  long v68; // q0 | stack - 0x6658
  long v69; // d1 | stack - 0x6650
  long v70; // q1 | stack - 0x6648
  long v71; // q0 | stack - 0x6638 | stack - 0x66b8 | stack - 0x6db0 | x9
  long v72; // d1 | stack - 0x6630 | stack - 0x66b0 | stack - 0x6dc0 | x8
  long v73; // q1 | stack - 0x6628 | stack - 0x66a8 | stack - 0x6db8 | x8
  char v74 [16]; // q0 | stack - 0x6620 | stack - 0x66a0 | stack - 0x6da8 | x8
  long v75; // d0 | stack - 0x6600 | stack - 0x6680
  long v76; // q0 | stack - 0x65f8 | stack - 0x6678
  long v77; // d1 | stack - 0x65f0 | stack - 0x6670
  long v78; // q1 | stack - 0x65e8 | stack - 0x6668
  long v79; // d0 | stack - 0x65e0 | stack - 0x6660
  long v80; // q0 | stack - 0x65d8 | stack - 0x6658
  long v81; // d1 | stack - 0x65d0 | stack - 0x6650
  long v82; // q1 | stack - 0x65c8 | stack - 0x6648
  long v83; // stack - 0x65b0 | x8
  unsigned long v84; // stack - 0x6510 | stack - 0x65a8 | x19 | x8 | x9
  unsigned int v85; // stack - 0x659c
  unsigned long v86; // stack - 0x6598
  unsigned long v87; // d0 | stack - 0x6590
  unsigned long v88; // d1 | stack - 0x6580
  unsigned long v89; // q1 | stack - 0x6578
  char v90 [16]; // q0 | stack - 0x6570
  unsigned long v91; // d1 | stack - 0x6560
  unsigned long v92; // q1 | stack - 0x6558
  unsigned long v93; // d0 | stack - 0x6550
  unsigned long v94; // q0 | stack - 0x6548
  unsigned long v95; // d1 | stack - 0x6540
  unsigned long v96; // q1 | stack - 0x6538
  unsigned long v97; // d0 | stack - 0x6530
  unsigned long v98; // q0 | stack - 0x6528
  unsigned long v99; // d1 | stack - 0x6520
  unsigned long v100; // q1 | stack - 0x6518
  unsigned long v101; // stack - 0x6510 | x19
  unsigned long v102; // stack - 0x6060
  unsigned long v103; // stack - 0x3398 | x8
  long v104; // stack - 0x3390 | x8
  unsigned long v105; // stack - 0x3388
  unsigned int v106; // stack - 0x337c
  unsigned long v107; // stack - 0x3378
  unsigned long v108; // stack - 0x178 | x8
  long v109; // stack - 0x170 | x8
  unsigned long v110; // stack - 0x168
  unsigned long v111; // stack - 0x160
  unsigned long v112; // stack - 0x158
  unsigned long v113; // stack - 0x130 | stack - 0xb0 | x22 | x8
  long v114; // d0 | stack - 0x128 | stack - 0xa8 | stack - 0xe0 | x19 | x8
  unsigned long v115; // q0 | stack - 0x120 | stack - 0xa0 | stack - 0xd8 | x26
  unsigned long v116; // d1 | stack - 0x118 | stack - 0x98 | stack - 0xd0 | x27
  unsigned long v117; // q1 | stack - 0x110 | stack - 0x90 | stack - 0xc8 | x28
  char v118 [16]; // d0 | q0 | stack - 0x108 | stack - 0x80 | stack - 0x88 | stack - 0xb8 | stack - 0xc0 | x21 | x25
  unsigned long *v119; // stack - 0xf0 | x8
  char v120; // stack - 0xe8
  long v121; // d0 | stack - 0xa8 | stack - 0xe0
  unsigned long v122; // q0 | stack - 0xa0 | stack - 0xd8
  unsigned long v123; // d1 | stack - 0x98 | stack - 0xd0
  unsigned long v124; // q1 | stack - 0x90 | stack - 0xc8
  unsigned long v125; // d0 | stack - 0x88 | stack - 0xc0
  unsigned long v126; // q0 | stack - 0x80 | stack - 0xb8
  unsigned long v127; // q0 | stack - 0x65a8 | stack - 0xa0 | x10 | x26 | x8
  unsigned long v128; // d1 | stack - 0x98 | x27
  unsigned long v129; // q1 | stack - 0x90 | x28
  unsigned long v130; // d0 | stack - 0x88 | x25
  unsigned long v131; // q0 | stack - 0x80 | x21
  
  v102 = 0;
  if (a2->field_0x0 != '\x03' || a2->field_0x28 != '\x03') {
    a0->field_0x0 = 0x1b;
    return;
  }
  v27 = a2->field_0x30;
  v29 = a2->field_0x8;
  v1 = v27;
  if (v29 <= v27)
    v1 = v29;
  v2 = v27;
  if (v27 <= v29)
    v2 = v29;
  v12 = v2;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v7);
  v22 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v7);
  __RNvMsb_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22raw_last_turn_boundary(&v8,v7);
  v23 = CONCAT44(((unsigned int *)&v8)[1],(int)v8);
  if (v23 != -1) { // branch-flip
    if (v23) {
      if (v23 != 1)
        (**(void **)(v83 + 0x20))(v86,v84,CONCAT44(v85,v14));
      goto label_1025fe294;
    }
    v43 = v93;
    v44 = v94;
    v45 = v95;
    v46 = v96;
    v47 = v97;
    v48 = v98;
    v49 = v99;
    v50 = v100;
    v11 = v87;
    v37 = v16;
    v38 = v88;
    v39 = v89;
    memcpy(&v40,&v90,0x10);
    v41 = v91;
    v42 = v92;
    v51 = v101;
    v25 = v101;
  }
  else {
label_1025fe294:
    v11 = CONCAT71(SUB87(v11,1),0xff);
  }
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot18trailing_draft_run(&v9,v7);
  v23 = __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode14composer_draft(&v9,a1,a3);
  v24 = __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags17chat_mode_enabled(a3);
  if ((((v23) && (v24 & 1)) && (v24 = *(unsigned long *)(v23 + 0x100), v24 <= v1)) && (v6 = *(unsigned long *)(v23 + 0x108), v2 <= *(unsigned long *)(v23 + 0x108))) {
label_1025fe390:
    v22 = v6;
label_1025fe8b4:
    v32 = __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot33region_clamped_to_embedded_blocks(v7,v24,v22,v1,v2);
    a0->field_0x8 = SUB168(v32,0);
    a0->field_0x10 = SUB168(v32,8);
    a0->field_0x0 = 0x1c;
label_1025fe8c8:
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v9 << 7,8);
    if (v55) {
      v26 = (unsigned long *)(v54 + 0x110);
      v23 = v55;
      do {
        v21 = *(long *)*v26;
        *(long *)*v26 = v21 + -1;
        LORelease();
        if (v21 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v26);
        }
        v26 = &v26[0x27];
        v23 -= 1;
      } while (v23);
    }
    if (!v53) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7); // return-dupe
      return;
    }
  }
  else {
    if (v2 == v22) {
      if (v23) {
label_1025fe38c:
        v24 = *(unsigned long *)(v23 + 0x100);
        v6 = *(unsigned long *)(v23 + 0x108);
        goto label_1025fe390;
      }
      if (v27 != v29) {
label_1025fe360:
        v24 = v2;
        if ((char)v11 != '\xff') goto label_1025fe410;
        goto label_1025fe8b4;
      }
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&v8,a1);
      if (__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29has_active_composer_for_actor(a1,&v8) & 1) goto label_1025fe360;
      v32 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot35next_composer_draft_opening_storage(v7);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,SUB168(v32,0),SUB168(v32,8));
      goto label_1025fe8c8;
    }
    if (((char)v11 != '\xff') && (v25 <= v2)) {
      if (v23) goto label_1025fe38c;
label_1025fe410:
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot28comment_summary_header_range(&v8,v7,&v11);
      if (!(int)v8)
        v84 = v25;
      v24 = v22;
      if (v84 <= v22)
        v24 = v84;
      goto label_1025fe8b4;
    }
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(&v8,v7,v1);
    __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0Cs8IpwkmZUuEM_11thread_view(&v10,&v8);
    v5 = v14;
    v23 = v10;
    if (v10 != -1) {
      v63 = *(long *)(*(unsigned long *)&v74[8] + 0x40);
      v64 = *(long *)(*(unsigned long *)&v74[8] + 0x48);
      v65 = *(long *)(*(unsigned long *)&v74[8] + 0x50);
      v66 = *(long *)(*(unsigned long *)&v74[8] + 0x58);
      v67 = *(long *)(*(unsigned long *)&v74[8] + 0x60);
      v68 = *(long *)(*(unsigned long *)&v74[8] + 0x68);
      v69 = *(long *)(*(unsigned long *)&v74[8] + 0x70);
      v70 = *(long *)(*(unsigned long *)&v74[8] + 0x78);
      v56 = *(long *)*(unsigned long *)&v74[8];
      v57 = *(long *)(*(unsigned long *)&v74[8] + 8);
      v58 = *(long *)(*(unsigned long *)&v74[8] + 0x10);
      v59 = *(long *)(*(unsigned long *)&v74[8] + 0x18);
      *(unsigned __int128 *)v60 = *(char (*)[16])(*(unsigned long *)&v74[8] + 0x20);
      v61 = *(long *)(*(unsigned long *)&v74[8] + 0x30);
      v62 = *(long *)(*(unsigned long *)&v74[8] + 0x38);
      v29 = *(unsigned long *)v3;
      v36 = *(unsigned long *)v74;
      v35 = v71;
      v34 = v73;
      v33 = v72;
    }
    if (v14) {
      v21 = 0;
      v14 = 0;
      do {
        if (((char *)&v16)[v21] != '\xff')
          (**(void **)(*(long *)((long)v17 + v21) + 0x20))(*(unsigned long *)((long)v17 + v21 + 0x18),*(unsigned long *)((long)v17 + v21 + 8),*(unsigned long *)((long)v17 + v21 + 0x10));
        if (*(unsigned long *)((long)v18 + v21) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v18 + v21))
          (**(void **)(*(long *)((long)v18 + v21 + 8) + 0x20))(*(unsigned long *)((long)v18 + v21 + 0x20),*(unsigned long *)((long)v18 + v21 + 0x10),*(unsigned long *)((long)v18 + v21 + 0x18));
        v21 += 800;
      } while (v5 * 800UL - v21);
    }
    if (v103 != 0xffffffffffffffff && 2 <= v103) { // branch-flip
      (**(void **)(v104 + 0x20))(v107,v105,CONCAT44(v106,v15));
      if (v23 == -1) goto label_1025fe634;
    }
    else if (v23 == -1) {
label_1025fe634:
      v24 = 0;
      goto label_1025fe8b4;
    }
    v75 = v63;
    v76 = v64;
    v77 = v65;
    v78 = v66;
    v79 = v67;
    v80 = v68;
    v81 = v69;
    v82 = v70;
    v10 = v56;
    v71 = v57;
    v72 = v58;
    v73 = v59;
    *(unsigned long *)&v3[8] = v62;
    *(unsigned long *)v3 = v61;
    memcpy(&v74,&v60,0x10);
    if (!v23) {
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(&v8,v7,&v10);
      if (CONCAT44(((unsigned int *)&v8)[1],(int)v8) != 1) // branch-flip
        __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot10turn_range(v4,v7,&v10);
      else {
        *(unsigned int *)&v4[4] = ((unsigned int *)&v8)[1];
        *(unsigned int *)v4 = (int)v8;
        *(unsigned long *)&v4[8] = v83;
        v127 = v84;
      }
      v27 = v127;
      v24 = *(unsigned long *)&v4[8];
      if (!(*(unsigned int *)v4 & 1)) {
        v27 = v22;
        v24 = v29;
      }
      v22 = v27;
      goto label_1025fe8b4;
    }
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24turns_starting_at_offset(&v8,v7,v1);
    v120 = 0;
    v119 = &v12;
label_1025fe538:
    v29 = v113;
    v113 = 0xfffffffffffffffe;
    if (v29 != 0xfffffffffffffffe) { // branch-flip
      if (v29 == 0xffffffffffffffff) goto label_1025fe6b8;
      v21 = v114;
      v22 = *(unsigned long *)&v118[8];
      v28 = *(unsigned long *)v118;
      v24 = v115;
      v30 = v116;
      v31 = v117;
label_1025fe5a0:
      __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs8IpwkmZUuEM_11thread_view(v4,&v8);
      if (*(unsigned long *)v4 != 0xffffffffffffffff) {
        v121 = *(unsigned long *)&v4[8];
        v122 = v127;
        v123 = v128;
        v124 = v129;
        v125 = v130;
        v126 = v131;
      }
      v113 = *(unsigned long *)v4;
      v114 = v121;
      v115 = v122;
      v116 = v123;
      v117 = v124;
      *(unsigned long *)&v118[8] = v126;
      *(unsigned long *)v118 = v125;
      v27 = *(unsigned long *)v4;
    }
    else {
      __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs8IpwkmZUuEM_11thread_view(v4,&v8);
      if (*(unsigned long *)v4 == 0xffffffffffffffff) goto label_1025fe6b8;
      v27 = v113;
      v21 = *(unsigned long *)&v4[8];
      v22 = v131;
      v29 = *(unsigned long *)v4;
      v28 = v130;
      v24 = v127;
      v30 = v128;
      v31 = v129;
      if (v113 == 0xfffffffffffffffe) goto label_1025fe5a0;
    }
    if (v22 < v12) {
      if (v29 == 1) goto label_1025fe538;
      if (!v29) {
        v21 = 0x64c0;
        if (v27 != 0xffffffffffffffff)
          v21 = 0x64b8;
        v29 = v22;
        if (v22 <= *(unsigned long *)((long)&v8 + v21))
          v29 = *(unsigned long *)((long)&v8 + v21);
        __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v4,v7,v28);
        v27 = v127;
        v24 = *(unsigned long *)&v4[8];
        if (!*(unsigned int *)v4) {
          v27 = v29;
          v24 = v22;
        }
        __RNvXNtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB2_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1R_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB3k_16transcript_index17TranscriptSummaryENtB4e_10SeekPrefixNtNtBU_9allocator11RcAllocatorEKj10_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&v14);
        if ((v108 != 0xffffffffffffffff) && (2 <= v108))
          (**(void **)(v109 + 0x20))(v112,v110,v111);
        __RNvXNtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB2_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1R_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB3k_16transcript_index17TranscriptSummaryENtB4e_10SeekPrefixNtNtBU_9allocator11RcAllocatorEKj10_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&v15);
        if (((v113 != 0xfffffffffffffffe) && (v113 != 0xffffffffffffffff)) && (2 <= v113))
          (**(void **)(v114 + 0x20))(v117,v115,v116,v1);
        v32 = __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot33region_clamped_to_embedded_blocks(v7,v24,v27,v1,v2);
        a0->field_0x8 = SUB168(v32,0);
        a0->field_0x10 = SUB168(v32,8);
        a0->field_0x0 = 0x1c;
        if (v23 != 1)
          (**(void **)(v35 + 0x20))(v36,v33,v34);
        goto label_1025fe8c8;
      }
      (**(void **)(v21 + 0x20))(v31,v24,v30);
      goto label_1025fe538;
    }
    v120 = 1;
    if (2 <= v29)
      (**(void **)(v21 + 0x20))(v31,v24,v30);
label_1025fe6b8:
    v5 = v14;
    if (v14) {
      v21 = 0;
      v14 = 0;
      do {
        if (((char *)&v16)[v21] != '\xff')
          (**(void **)(*(long *)((long)v17 + v21) + 0x20))(*(unsigned long *)((long)v17 + v21 + 0x18),*(unsigned long *)((long)v17 + v21 + 8),*(unsigned long *)((long)v17 + v21 + 0x10));
        if (*(unsigned long *)((long)v18 + v21) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v18 + v21))
          (**(void **)(*(long *)((long)v18 + v21 + 8) + 0x20))(*(unsigned long *)((long)v18 + v21 + 0x20),*(unsigned long *)((long)v18 + v21 + 0x10),*(unsigned long *)((long)v18 + v21 + 0x18));
        v21 += 800;
      } while (v5 * 800UL - v21);
    }
    if (v108 != 0xffffffffffffffff && 2 <= v108)
      (**(void **)(v109 + 0x20))(v112,v110,v111);
    v5 = v15;
    if (v15) {
      v21 = 0;
      v15 = 0;
      do {
        if (v13[v21] != '\xff')
          (**(void **)(*(long *)((long)v19 + v21) + 0x20))(*(unsigned long *)((long)v19 + v21 + 0x18),*(unsigned long *)((long)v19 + v21 + 8),*(unsigned long *)((long)v19 + v21 + 0x10));
        if (*(unsigned long *)((long)v20 + v21) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v20 + v21))
          (**(void **)(*(long *)((long)v20 + v21 + 8) + 0x20))(*(unsigned long *)((long)v20 + v21 + 0x20),*(unsigned long *)((long)v20 + v21 + 0x10),*(unsigned long *)((long)v20 + v21 + 0x18));
        v21 += 800;
      } while (v5 * 800UL - v21);
    }
    if (0xfffffffffffffffe <= v113 || v113 <= 1) // branch-flip
      a0->field_0x0 = 0x1a;
    else {
      (**(void **)(v114 + 0x20))(v117,v115,v116);
      a0->field_0x0 = 0x1a;
    }
    if (v23 != 1)
      (**(void **)(v35 + 0x20))(v36,v33,v34);
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v9 << 7,8);
    if (v55) {
      v26 = (unsigned long *)(v54 + 0x110);
      v23 = v55;
      do {
        v21 = *(long *)*v26;
        *(long *)*v26 = v21 + -1;
        LORelease();
        if (v21 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v26);
        }
        v26 = &v26[0x27];
        v23 -= 1;
      } while (v23);
    }
    if (!v53) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7);
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v53 * 0x138,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7);
  return;
}
