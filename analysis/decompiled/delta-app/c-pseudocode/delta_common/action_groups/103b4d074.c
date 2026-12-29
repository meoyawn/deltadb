// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::action_groups::ActionGroupTitleMaterializer>::new
// Address: 0x103b4d074; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_28ActionGroupTitleMaterializer3new(void *a0,unsigned long a1)
{
  char v1 [16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x188 | stack - 0xc0 | stack - 0xc8 | x20
  unsigned int v2; // stack - 0x3400 | stack - 0x6620 | w8
  char v3 [1104]; // stack - 0x79a0
  char v4 [1264]; // stack - 0x7550
  char v5 [8]; // stack - 0x6638 | w8
  unsigned long v6; // d0 | stack - 0xf0 | x24 | x8
  unsigned long v7; // d0 | stack - 0x170 | stack - 0xe8
  char v8 [16]; // stack - 0x66d0
  char v9 [8]; // stack - 0x66c0
  char v10 [128]; // stack - 0x33e8
  char v11 [1256]; // stack - 0x6bc0
  char v12 [16]; // q1 | stack - 0x6608
  long v13 [77]; // stack - 0x6588
  unsigned long v14 [1508]; // stack - 0x6320
  long v15 [77]; // stack - 0x3368
  unsigned long v16 [1505]; // stack - 0x3100
  long v17; // x19
  unsigned long *v18; // stack - 0x188 | stack - 0xc8 | x20
  unsigned long v19; // stack - 0x198 | stack - 0xd8 | x21
  unsigned long v20; // stack - 0x1a0 | stack - 0xe0 | x22
  unsigned long v21; // stack - 0x190 | stack - 0xd0 | x23
  unsigned long v22; // stack - 0x1b0 | stack - 0xf0 | x24
  unsigned long v23; // stack - 0x1a8 | stack - 0xe8 | x25
  unsigned long v24; // stack - 0x7060
  long v25; // stack - 0x66d8 | x8
  unsigned long v26; // q0 | stack - 0x6630 | stack - 0x66b8
  unsigned long v27; // d1 | stack - 0x6628 | stack - 0x66b0
  char v28 [16]; // q0 | stack - 0x6618 | stack - 0x66a0
  char v29 [16]; // q1 | stack - 0x6608 | stack - 0x6690
  unsigned long v30; // d0 | stack - 0x65f8 | stack - 0x6680
  unsigned long v31; // q0 | stack - 0x65f0 | stack - 0x6678
  unsigned long v32; // d1 | stack - 0x65e8 | stack - 0x6670
  unsigned long v33; // q1 | stack - 0x65e0 | stack - 0x6668
  unsigned long v34; // d0 | stack - 0x65d8 | stack - 0x6660
  unsigned long v35; // q0 | stack - 0x65d0 | stack - 0x6658
  unsigned long v36; // d1 | stack - 0x65c8 | stack - 0x6650
  unsigned long v37; // q1 | stack - 0x65c0 | stack - 0x6648
  unsigned long v38; // q0 | stack - 0x6630
  unsigned long v39; // d1 | stack - 0x6628
  unsigned int v40; // stack - 0x6620 | w8
  char v41 [16]; // q0 | stack - 0x6618
  unsigned long v42; // d0 | stack - 0x65f8
  unsigned long v43; // q0 | stack - 0x65f0
  unsigned long v44; // d1 | stack - 0x65e8
  unsigned long v45; // q1 | stack - 0x65e0
  unsigned long v46; // d0 | stack - 0x65d8
  unsigned long v47; // q0 | stack - 0x65d0
  unsigned long v48; // d1 | stack - 0x65c8
  unsigned long v49; // q1 | stack - 0x65c0
  unsigned long v50; // stack - 0x65b8 | stack - 0x79b0 | x1
  unsigned int v51; // stack - 0x3400 | w8
  unsigned long v52; // stack - 0x1f8 | x8
  long v53; // stack - 0x1f0 | x8
  unsigned long v54; // stack - 0x1e8
  unsigned long v55; // stack - 0x1e0
  unsigned long v56; // stack - 0x1d8
  unsigned long v57; // stack - 0x1b0 | stack - 0xf0 | x24 | x8
  unsigned long v58; // d0 | stack - 0x170 | stack - 0x1a8 | stack - 0xe8 | x25 | x8
  unsigned long v59; // q0 | stack - 0x168 | stack - 0x1a0 | stack - 0xe0 | x22
  unsigned long v60; // d1 | stack - 0x160 | stack - 0x198 | stack - 0xd8 | x21
  unsigned long v61; // q1 | stack - 0x158 | stack - 0x190 | stack - 0xd0 | x23
  unsigned long v62; // q0 | stack - 0x168 | stack - 0xe0
  unsigned long v63; // d1 | stack - 0x160 | stack - 0xd8
  unsigned long v64; // q1 | stack - 0x158 | stack - 0xd0
  unsigned long *v65; // d0 | stack - 0x150 | stack - 0xc8
  unsigned long v66; // q0 | stack - 0x148 | stack - 0xc0
  unsigned long v67; // d0 | q0 | stack - 0xe8 | x25
  unsigned long v68; // d1 | q0 | stack - 0xe0 | x22
  unsigned long v69; // d1 | q1 | stack - 0xd8 | x21
  unsigned long v70; // d2 | q1 | stack - 0xd0 | x23
  unsigned long *v71; // d0 | q2 | stack - 0xc8 | x20
  unsigned long v72; // d3 | q0 | stack - 0xc0
  unsigned long v73; // q3 | stack - 0xb8
  char v74 [16]; // q0 | stack - 0xb0
  char v75 [16]; // q1 | stack - 0xa0
  char v76 [16]; // q2 | stack - 0x90
  char v77 [16]; // q3 | stack - 0x80
  
  v24 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v3);
  __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex5empty(v4,a1,0);
  __RNvNtCs5yj3heXl1W2_12delta_common13action_groups31latest_assistant_response_start(v5,v3,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v3));
  if (v5[0] != '\xff') {
    v30 = v42;
    v31 = v43;
    v32 = v44;
    v33 = v45;
    v34 = v46;
    v35 = v47;
    v36 = v48;
    v37 = v49;
    v26 = v38;
    v27 = v39;
    memcpy(&v28,&v41,0x10);
    memcpy(&v29,&v12,0x10);
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24turns_starting_at_offset(v5,v3,v50);
    v22 = v57;
    if (v57 == 0xfffffffffffffffe) goto label_103b4d190;
label_103b4d174:
    v57 = 0xfffffffffffffffe;
    if (v22 != 0xffffffffffffffff) {
      v18 = *(unsigned long **)v1;
      v19 = v60;
      v20 = v59;
      v21 = v61;
      v23 = v58;
      while( true ) {
        __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs5yj3heXl1W2_12delta_common(&v6,v5);
        if (v6 != 0xffffffffffffffff) {
          v7 = v67;
          v62 = v68;
          v63 = v69;
          v64 = v70;
          v65 = v71;
          v66 = v72;
        }
        v57 = v6;
        v58 = v7;
        v59 = v62;
        v60 = v63;
        v61 = v64;
        *(unsigned long *)&v1[8] = v66;
        *(unsigned long *)v1 = v65;
        do {
          if (v22 != 1) {
            if (v22)
              (**(void **)(v23 + 0x20))(v21,v20,v19);
            goto label_103b4d2a0;
          }
          if (v25)
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109767080); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          v25 = -1;
          v6 = *v18;
          v67 = v18[1];
          v68 = v18[2];
          v69 = v18[3];
          v70 = v18[4];
          v71 = (unsigned long *)v18[5];
          v72 = v18[6];
          v73 = v18[7];
          *(unsigned __int128 *)v74 = *(char (*)[16])&v18[8];
          *(unsigned __int128 *)v75 = *(char (*)[16])&v18[10];
          *(unsigned __int128 *)v76 = *(char (*)[16])&v18[0xc];
          *(unsigned __int128 *)v77 = *(char (*)[16])&v18[0xe];
          __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1a_NtNtB7_9allocator11RcAllocatorE6insertCs5yj3heXl1W2_12delta_common(&v7,v8,&v6,v9);
          v25 += 1;
          v22 = v57;
          if (v57 != 0xfffffffffffffffe) goto label_103b4d174;
label_103b4d190:
          v57 = 0xfffffffffffffffe;
          __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs5yj3heXl1W2_12delta_common(&v6,v5);
          if (v6 == 0xffffffffffffffff) goto label_103b4d2a0;
          v18 = v71;
          v19 = v69;
          v20 = v68;
          v21 = v70;
          v22 = v6;
          v23 = v67;
        } while (v57 != 0xfffffffffffffffe);
      }
    }
label_103b4d2a0:
    v2 = v40;
    if (v40) {
      v17 = 0;
      v40 = 0;
      do {
        if (v12[v17] != '\xff')
          (**(void **)(*(long *)((long)v13 + v17) + 0x20))(*(unsigned long *)((long)v13 + v17 + 0x18),*(unsigned long *)((long)v13 + v17 + 8),*(unsigned long *)((long)v13 + v17 + 0x10));
        if (*(unsigned long *)((long)v14 + v17) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v14 + v17))
          (**(void **)(*(long *)((long)v14 + v17 + 8) + 0x20))(*(unsigned long *)((long)v14 + v17 + 0x20),*(unsigned long *)((long)v14 + v17 + 0x10),*(unsigned long *)((long)v14 + v17 + 0x18));
        v17 += 800;
      } while (v2 * 800UL - v17);
    }
    v2 = v51;
    if (v52 != 0xffffffffffffffff && 1 < v52) {
      (**(void **)(v53 + 0x20))(v56,v54,v55);
      v2 = v51;
    }
    v51 = v2;
    if (v2) {
      v17 = 0;
      v51 = 0;
      do {
        if (v10[v17] != '\xff')
          (**(void **)(*(long *)((long)v15 + v17) + 0x20))(*(unsigned long *)((long)v15 + v17 + 0x18),*(unsigned long *)((long)v15 + v17 + 8),*(unsigned long *)((long)v15 + v17 + 0x10));
        if (*(unsigned long *)((long)v16 + v17) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v16 + v17))
          (**(void **)(*(long *)((long)v16 + v17 + 8) + 0x20))(*(unsigned long *)((long)v16 + v17 + 0x20),*(unsigned long *)((long)v16 + v17 + 0x10),*(unsigned long *)((long)v16 + v17 + 0x18));
        v17 += 800;
      } while (v2 * 800UL - v17);
    }
    if (v57 <= 0xfffffffffffffffd && 1 < v57)
      (**(void **)(v58 + 0x20))(v61,v59,v60);
    __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex16rebuild_response(v4,v9,v50,v3);
  }
  __RNvMs0_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_17TranscriptChanges7consume(v5,v11);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeECs5yj3heXl1W2_12delta_common(v5);
  memcpy(a0,v4,0xe90);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v3);
  return;
}
