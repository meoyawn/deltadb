// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::can_set_thread_primary_repository
// Address: 0x100c640e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCs8hsSsqM5tuH_9delta_app33can_set_thread_primary_repository(void)
{
  bool v1; // w22
  unsigned long v2; // x8
  char v3 [16]; // d0 | q0 | stack - 0x78 | stack - 0x80 | stack - 0xb8 | stack - 0xc0 | stack - 0xf8 | x22
  unsigned int v4; // stack - 0x3370 | stack - 0x6590 | w8
  char v5 [1104]; // stack - 0x69f8
  char v6 [24]; // stack - 0x65a8
  unsigned long v7; // stack - 0xa8 | x28 | x8
  char v8 [128]; // stack - 0x3358
  char v9 [128]; // stack - 0x6578
  long v10 [77]; // stack - 0x64f8
  unsigned long v11 [70]; // stack - 0x6290
  long v12 [77]; // stack - 0x32d8
  unsigned long v13 [1505]; // stack - 0x3070
  unsigned long *v14; // x0
  unsigned long v15; // stack - 0x110 | stack - 0x98 | x19
  unsigned long v16; // stack - 0x108 | stack - 0x90 | x20
  long v17; // stack - 0x118 | stack - 0xa0 | x20 | x27
  unsigned long v18; // stack - 0x100 | stack - 0x88 | x21
  undefined8 v19; // stack - 0x80 | stack - 0xf8 | x22
  unsigned long v20; // stack - 0x120 | stack - 0xa8 | x28
  unsigned int v21; // stack - 0x6590 | w8
  unsigned long v22; // stack - 0x6060
  unsigned int v23; // stack - 0x3370 | w8
  unsigned long v24; // stack - 0x168 | x8
  long v25; // stack - 0x160 | x8
  unsigned long v26; // stack - 0x158
  unsigned long v27; // stack - 0x150
  unsigned long v28; // stack - 0x148
  unsigned long v29; // stack - 0x120 | stack - 0xa8 | x28 | x8
  long v30; // d0 | stack - 0x118 | stack - 0xa0 | stack - 0xe0 | x27 | x8
  unsigned long v31; // q0 | stack - 0x110 | stack - 0x98 | stack - 0xd8 | x19
  unsigned long v32; // d1 | stack - 0x108 | stack - 0x90 | stack - 0xd0 | x20
  unsigned long v33; // q1 | stack - 0x100 | stack - 0x88 | stack - 0xc8 | x21
  long v34; // d0 | stack - 0xa0 | stack - 0xe0
  unsigned long v35; // q0 | stack - 0x98 | stack - 0xd8
  unsigned long v36; // d1 | stack - 0x90 | stack - 0xd0
  unsigned long v37; // q1 | stack - 0x88 | stack - 0xc8
  unsigned long v38; // d0 | stack - 0x80 | stack - 0xc0
  unsigned long v39; // q0 | stack - 0x78 | stack - 0xb8
  long v40; // d0 | stack - 0xa0 | x27
  unsigned long v41; // q0 | stack - 0x98 | x19
  unsigned long v42; // d1 | stack - 0x90 | x20
  unsigned long v43; // q1 | stack - 0x88 | x21
  unsigned long v44; // d0 | stack - 0x80 | x22
  unsigned long v45; // q0 | stack - 0x78
  
  v22 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v5);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24turns_starting_at_offset(v6,v5,0);
  do {
    v20 = v29;
    v29 = 0xfffffffffffffffe;
    if (v20 != 0xfffffffffffffffe) { // branch-flip
      if (v20 == 0xffffffffffffffff) {
label_100c64258:
        v15 = 1;
        v4 = v21;
        goto label_100c64260;
      }
      v15 = v31;
      v16 = v32;
      v18 = v33;
      v19 = *(unsigned long *)v3;
      v17 = v30;
label_100c641cc:
      __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs8hsSsqM5tuH_9delta_app(&v7,v6);
      if (v7 != 0xffffffffffffffff) {
        v34 = v40;
        v35 = v41;
        v36 = v42;
        v37 = v43;
        v38 = v44;
        v39 = v45;
      }
      v29 = v7;
      v30 = v34;
      v31 = v35;
      v32 = v36;
      v33 = v37;
      *(unsigned long *)&v3[8] = v39;
      *(unsigned long *)v3 = v38;
    }
    else {
      __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs8hsSsqM5tuH_9delta_app(&v7,v6);
      if (v7 == 0xffffffffffffffff) goto label_100c64258;
      v15 = v41;
      v16 = v42;
      v18 = v43;
      v19 = v44;
      v17 = v40;
      v20 = v7;
      if (v29 == 0xfffffffffffffffe) goto label_100c641cc;
    }
    v14 = (unsigned long *)__RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(v5,v19);
    if (v14) { // branch-flip
      v2 = 0xf;
      if (0xf <= *v14)
        v2 = *v14 - 0xf;
      v1 = v2 != 0xd && (v2 & 0xfffffffffffffffe) != 10;
    }
    else {
      v1 = 1;
    }
    if (2 <= v20)
      (**(void **)(v17 + 0x20))(v18,v15,v16);
  } while (!v1);
  v15 = 0;
  v4 = v21;
label_100c64260:
  v21 = v4;
  if (v4) {
    v17 = 0;
    v21 = 0;
    do {
      if (v9[v17] != '\xff')
        (**(void **)(*(long *)((long)v10 + v17) + 0x20))(*(unsigned long *)((long)v10 + v17 + 0x18),*(unsigned long *)((long)v10 + v17 + 8),*(unsigned long *)((long)v10 + v17 + 0x10));
      if (*(unsigned long *)((long)v11 + v17) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v11 + v17))
        (**(void **)(*(long *)((long)v11 + v17 + 8) + 0x20))(*(unsigned long *)((long)v11 + v17 + 0x20),*(unsigned long *)((long)v11 + v17 + 0x10),*(unsigned long *)((long)v11 + v17 + 0x18));
      v17 += 800;
    } while (v4 * 800UL - v17);
  }
  v4 = v23;
  if (v24 != 0xffffffffffffffff && 1 < v24) {
    (**(void **)(v25 + 0x20))(v28,v26,v27);
    v4 = v23;
  }
  v23 = v4;
  if (v4) {
    v17 = 0;
    v23 = 0;
    do {
      if (v8[v17] != '\xff')
        (**(void **)(*(long *)((long)v12 + v17) + 0x20))(*(unsigned long *)((long)v12 + v17 + 0x18),*(unsigned long *)((long)v12 + v17 + 8),*(unsigned long *)((long)v12 + v17 + 0x10));
      if (*(unsigned long *)((long)v13 + v17) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v13 + v17))
        (**(void **)(*(long *)((long)v13 + v17 + 8) + 0x20))(*(unsigned long *)((long)v13 + v17 + 0x20),*(unsigned long *)((long)v13 + v17 + 0x10),*(unsigned long *)((long)v13 + v17 + 0x18));
      v17 += 800;
    } while (v4 * 800UL - v17);
  }
  if (v29 <= 0xfffffffffffffffd && 1 < v29)
    (**(void **)(v30 + 0x20))(v33,v31,v32);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8hsSsqM5tuH_9delta_app(v5);
  return v15;
}
