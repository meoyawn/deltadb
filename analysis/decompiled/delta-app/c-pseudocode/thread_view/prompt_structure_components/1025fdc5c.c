// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::prompt_structure_components
// Address: 0x1025fdc5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view27prompt_structure_components(unsigned long *a0,struct_115 *a1)
{
  long v1; // x26
  long v2; // x24
  long v3; // x9
  long v4; // x25
  long v5; // x23
  long v6; // x8
  char *v7; // stack - 0x60 | x8
  char v8; // stack - 0x51
  unsigned int *v9; // x0 | x20
  long v10; // x0
  unsigned long v11; // x21 | x8
  char (*v12)[16]; // x10 | x8 | x9
  char (*v13)[16]; // x10 | x9
  unsigned int *v14; // x0 | x20
  unsigned long v15; // x21 | x8
  long v16; // x22
  char v17 [16]; // q0
  unsigned long v18; // d1
  unsigned long v19; // q1
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,8);
  if (v9) { // branch-flip
    v1 = a1->field_0x0;
    v4 = a1->field_0x8;
    v2 = a1->field_0x10;
    v5 = a1->field_0x18;
    v16 = a1->field_0x20;
    v10 = __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown23total_tool_output_bytes(a1);
    v3 = a1->field_0x40;
    v6 = a1->field_0x48;
    *v9 = 0;
    *(char **)&v9[2] = "System PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[4] = 0xd;
    *(long *)&v9[6] = v1;
    *(char *)&v9[8] = 0;
    *(unsigned long *)&v9[10] = dat_106fee010;
    *(unsigned long *)&v9[0xc] = 0x107e30d00;
    *(unsigned long *)&v9[0xe] = 0x10;
    *(long *)&v9[0x10] = v4;
    *(char *)&v9[0x12] = 0;
    *(unsigned long *)&v9[0x14] = 0x100000001;
    *(char **)&v9[0x16] = "User MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[0x18] = 0xd;
    *(long *)&v9[0x1a] = v2;
    *(char *)&v9[0x1c] = 0;
    *(unsigned long *)&v9[0x1e] = dat_107e309a8;
    *(char **)&v9[0x20] = "Assistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[0x22] = 0xf;
    *(long *)&v9[0x24] = v5;
    *(char *)&v9[0x26] = 0;
    *(unsigned long *)&v9[0x28] = dat_107e309b0;
    *(char **)&v9[0x2a] = "Tool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[0x2c] = 0xb;
    *(long *)&v9[0x2e] = v16;
    *(char *)&v9[0x30] = 0;
    *(unsigned long *)&v9[0x32] = dat_107e309b8;
    *(char **)&v9[0x34] = "Tool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[0x36] = 0xc;
    *(long *)&v9[0x38] = v10;
    *(char *)&v9[0x3a] = 0;
    *(unsigned long *)&v9[0x3c] = dat_107e309c0;
    *(char **)&v9[0x3e] = "Thinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[0x40] = 0xf;
    *(long *)&v9[0x42] = v3;
    *(char *)&v9[0x44] = 0;
    *(unsigned long *)&v9[0x46] = dat_107dc9ea0;
    *(char **)&v9[0x48] = "CompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
    *(unsigned long *)&v9[0x4a] = 10;
    *(long *)&v9[0x4c] = v6;
    *(char *)&v9[0x4e] = 0;
    v14 = v9;
    if (!v1) goto label_1025fde2c;
    if (!v4) {
      v11 = 1;
      goto label_1025fde60;
    }
    if (!v2) {
      v11 = 2;
      goto label_1025fde60;
    }
    if (!v5) {
      v11 = 3;
      goto label_1025fde60;
    }
    if (!v16) {
      v11 = 4;
      goto label_1025fde60;
    }
    if (!v10) {
      v11 = 5;
      goto label_1025fde60;
    }
    if (!v3) {
      v11 = 6;
      goto label_1025fde60;
    }
    v15 = 7;
    if (v6)
      v15 = 8;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x140);
label_1025fde2c:
    v11 = 0;
label_1025fde60:
    v15 = v11;
    if (*(long *)&v14[v11 * 10 + 0x10]) {
      v12 = (char (*)[16])&v14[v11 * 10];
      v18 = *(unsigned long *)&v14[v11 * 10 + 0xe];
      v19 = *(unsigned long *)&v14[v11 * 10 + 0x10];
      *v12 = *(char (*)[16])&v14[v11 * 10 + 10];
      *(unsigned long *)v12[1] = v18;
      ((unsigned long *)v12[1])[1] = v19;
      *(unsigned long *)v12[2] = *(unsigned long *)&v14[v11 * 10 + 0x12];
      v15 = v11 + 1;
    }
    if (v11 + 2 != 8) {
      v12 = (char (*)[16])&v14[(v11 + 2) * 10];
      if (((long *)v12[1])[1]) {
        v13 = (char (*)[16])&v14[v15 * 10];
        v17 = *v12;
        v18 = *(unsigned long *)v12[1];
        v19 = ((unsigned long *)v12[1])[1];
        *(unsigned long *)v13[2] = *(unsigned long *)v12[2];
        *v13 = v17;
        *(unsigned long *)v13[1] = v18;
        ((unsigned long *)v13[1])[1] = v19;
        v15 += 1;
      }
      if (v11 + 3 != 8) {
        v12 = (char (*)[16])&v14[(v11 + 3) * 10];
        if (((long *)v12[1])[1]) {
          v13 = (char (*)[16])&v14[v15 * 10];
          v17 = *v12;
          v18 = *(unsigned long *)v12[1];
          v19 = ((unsigned long *)v12[1])[1];
          *(unsigned long *)v13[2] = *(unsigned long *)v12[2];
          *v13 = v17;
          *(unsigned long *)v13[1] = v18;
          ((unsigned long *)v13[1])[1] = v19;
          v15 += 1;
        }
        if (v11 + 4 != 8) {
          v12 = (char (*)[16])&v14[(v11 + 4) * 10];
          if (((long *)v12[1])[1]) {
            v13 = (char (*)[16])&v14[v15 * 10];
            v17 = *v12;
            v18 = *(unsigned long *)v12[1];
            v19 = ((unsigned long *)v12[1])[1];
            *(unsigned long *)v13[2] = *(unsigned long *)v12[2];
            *v13 = v17;
            *(unsigned long *)v13[1] = v18;
            ((unsigned long *)v13[1])[1] = v19;
            v15 += 1;
          }
          if (v11 + 5 != 8) {
            v12 = (char (*)[16])&v14[(v11 + 5) * 10];
            if (((long *)v12[1])[1]) {
              v13 = (char (*)[16])&v14[v15 * 10];
              v17 = *v12;
              v18 = *(unsigned long *)v12[1];
              v19 = ((unsigned long *)v12[1])[1];
              *(unsigned long *)v13[2] = *(unsigned long *)v12[2];
              *v13 = v17;
              *(unsigned long *)v13[1] = v18;
              ((unsigned long *)v13[1])[1] = v19;
              v15 += 1;
            }
            if (v11 + 6 != 8) {
              v12 = (char (*)[16])&v14[(v11 + 6) * 10];
              if (((long *)v12[1])[1]) {
                v13 = (char (*)[16])&v14[v15 * 10];
                v17 = *v12;
                v18 = *(unsigned long *)v12[1];
                v19 = ((unsigned long *)v12[1])[1];
                *(unsigned long *)v13[2] = *(unsigned long *)v12[2];
                *v13 = v17;
                *(unsigned long *)v13[1] = v18;
                ((unsigned long *)v13[1])[1] = v19;
                v15 += 1;
              }
              if ((v11 + 7 != 8) && (v12 = (char (*)[16])&v14[(v11 + 7) * 10], ((long *)v12[1])[1])) {
                v13 = (char (*)[16])&v14[v15 * 10];
                v17 = *v12;
                v18 = *(unsigned long *)v12[1];
                v19 = ((unsigned long *)v12[1])[1];
                *(unsigned long *)v13[2] = *(unsigned long *)v12[2];
                *v13 = v17;
                *(unsigned long *)v13[1] = v18;
                ((unsigned long *)v13[1])[1] = v19;
                v15 += 1;
              }
            }
          }
        }
      }
    }
    v7 = &v8;
    if (v15 <= 1) goto label_1025fddf8;
    if (0x15 <= v15) {
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReverseyENCNvB11_27prompt_structure_componentss_0E0INtNtB1U_3vec3VecBZ_EEB11_(v14,v15,&v7);
      goto label_1025fddf8;
    }
  }
  __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReverseyENCNvB1o_21prompt_structure_rowss0_0E0EB1o_(v14,v15,1,&v7);
label_1025fddf8:
  *a0 = 8;
  a0[1] = (unsigned long)v14;
  a0[2] = v15;
  return;
}
