// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_select_all_target
// Address: 0x1025fd6f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view24thread_select_all_target(struct_121 *a0,unsigned long a1,struct_122 *a2,struct_117 *a3,long *a4) // return-dupe x2
{
  char *v1; // x0 | x10 | x9
  unsigned long v2; // x1 | x8
  char v3; // w25
  char v4; // w23
  unsigned int v5; // stack - 0x32d0 | w8
  char v6 [1104]; // stack - 0x3770
  char v7 [24]; // stack - 0x32e8
  unsigned long v8; // stack - 0x3320 | x27
  unsigned int v9 [2]; // stack - 0x80 | w8
  char v10 [128]; // stack - 0x32b8
  long v11 [59]; // stack - 0x3238
  unsigned long v12 [494]; // stack - 0x2fd0
  unsigned long v13; // x8
  char *v14; // x9
  unsigned long v15; // x0 | x20 | x21
  unsigned long v16; // stack - 0x3788 | x10 | x22
  unsigned long v17; // stack - 0x3778 | stack - 0x78 | x10 | x11 | x22 | x26 | x9
  long v18; // x21 | x24
  unsigned long v19; // stack - 0x37a8 | stack - 0x70 | x0 | x24 | x25 | x28 | x8
  unsigned long v20; // stack - 0x3780 | x10 | x28
  long v21; // stack - 0x3318 | stack - 0x3798 | x24 | x26
  unsigned long v22; // stack - 0x3310 | stack - 0x37b0 | x22
  unsigned long v23; // stack - 0x3308 | stack - 0x3790 | x23 | x24
  unsigned long v24; // stack - 0x3300 | stack - 0x37a0 | x26 | x28
  unsigned long v25; // stack - 0x32f8
  unsigned int v26; // stack - 0x32d0 | w8
  unsigned long v27; // stack - 0x3060
  unsigned long v28; // stack - 0x2060
  unsigned long v29; // stack - 0x1060
  unsigned long v30; // stack - 0xc8 | x8
  long v31; // stack - 0xc0 | x8
  unsigned long v32; // stack - 0xb8
  unsigned long v33; // stack - 0xb0
  unsigned long v34; // stack - 0xa8
  unsigned long v35; // stack - 0x3778 | stack - 0x78 | x10 | x11 | x22 | x9
  unsigned long v36; // stack - 0x37a8 | stack - 0x70 | x25 | x28 | x8
  
  v29 = 0;
  v28 = 0;
  v27 = 0;
  if (a2->field_0x0 != '\x03') {
    a0->field_0x0 = 0xff;
    return;
  }
  v15 = a2->field_0x8;
  v20 = a3->field_0x8;
  v3 = a3->field_0x28;
  v16 = a3->field_0x30;
  v4 = a3->field_0x0;
  if ((*a4 == 1 && v4 == '\x03') && v3 == '\x03') {
    v17 = a4[1];
    v19 = a4[2];
    if ((v17 <= v20 && v16 <= v19) && (v20 != v17 || v16 != v19)) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0[1].field_0x10[8],"Select Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0x11);
      a0->field_0x0 = 3;
      a0->field_0x8 = v17;
      a0->field_0x28 = 3;
      a0->field_0x30 = v19;
      return;
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v6,a1);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(v7,v6,v15);
  __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0Cs8IpwkmZUuEM_11thread_view(&v8,v7);
  if (v8 != 0xffffffffffffffff) {
    __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v9,v6,v25);
    if (v9[0] & 1) {
      v5 = v26;
      if (v26) {
        v18 = 0;
        v26 = 0;
        do {
          if (v10[v18] != '\xff')
            (**(void **)(*(long *)((long)v11 + v18) + 0x20))(*(unsigned long *)((long)v11 + v18 + 0x18),*(unsigned long *)((long)v11 + v18 + 8),*(unsigned long *)((long)v11 + v18 + 0x10));
          if (*(unsigned long *)((long)v12 + v18) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v12 + v18))
            (**(void **)(*(long *)((long)v12 + v18 + 8) + 0x20))(*(unsigned long *)((long)v12 + v18 + 0x20),*(unsigned long *)((long)v12 + v18 + 0x10),*(unsigned long *)((long)v12 + v18 + 0x18));
          v18 += 800;
        } while (v5 * 800UL - v18);
      }
      if (v30 != 0xffffffffffffffff && 2 <= v30)
        (**(void **)(v31 + 0x20))(v34,v32,v33);
      v14 = "Select User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
      v13 = 0x13;
      v17 = v35;
      v19 = v36;
      if ((((v4 == '\x03') && (v20 == v35)) && (v3 == '\x03')) && (v14 = "Select User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/", v16 == v36)) {
        v13 = 0x11;
        v14 = "Select All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
        v17 = 0;
        v19 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
      }
      v1 = "Select AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
      if ((v35 <= v15 && v15 < v36 || v36 == v15) && !v8)
        v1 = v14;
      v2 = 10;
      if ((v35 <= v15 && v15 < v36 || v36 == v15) && !v8)
        v2 = v13;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0[1].field_0x10[8],v1,v2);
      a0->field_0x0 = 3;
      a0->field_0x8 = v17;
      a0->field_0x28 = 3;
      a0->field_0x30 = v19;
      if (2 <= v8)
        (**(void **)(v21 + 0x20))(v24,v22,v23);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v6); // return-dupe
      return;
    }
    if (2 <= v8)
      (**(void **)(v21 + 0x20))(v24,v22,v23);
  }
  v5 = v26;
  if (v26) {
    v18 = 0;
    v26 = 0;
    do {
      if (v10[v18] != '\xff')
        (**(void **)(*(long *)((long)v11 + v18) + 0x20))(*(unsigned long *)((long)v11 + v18 + 0x18),*(unsigned long *)((long)v11 + v18 + 8),*(unsigned long *)((long)v11 + v18 + 0x10));
      if (*(unsigned long *)((long)v12 + v18) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v12 + v18))
        (**(void **)(*(long *)((long)v12 + v18 + 8) + 0x20))(*(unsigned long *)((long)v12 + v18 + 0x20),*(unsigned long *)((long)v12 + v18 + 0x10),*(unsigned long *)((long)v12 + v18 + 0x18));
      v18 += 800;
    } while (v5 * 800UL - v18);
  }
  if (v30 != 0xffffffffffffffff && 2 <= v30)
    (**(void **)(v31 + 0x20))(v34,v32,v33);
  v15 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0[1].field_0x10[8],"Select AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",10);
  a0->field_0x0 = 3;
  a0->field_0x8 = 0;
  a0->field_0x28 = 3;
  a0->field_0x30 = v15;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v6);
  return;
}
