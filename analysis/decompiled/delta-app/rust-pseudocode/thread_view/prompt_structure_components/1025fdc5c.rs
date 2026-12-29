// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::prompt_structure_components
// Address: 0x1025fdc5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view27prompt_structure_components(mut a0: *mut u64, mut a1: *mut struct_115)
{
  let mut v1: i64; // x26
  let mut v2: i64; // x24
  let mut v3: i64; // x9
  let mut v4: i64; // x25
  let mut v5: i64; // x23
  let mut v6: i64; // x8
  let mut v7: *mut u8; // stack - 0x60 | x8
  let mut v8: u8; // stack - 0x51
  let mut v9: *mut u32; // x0 | x20
  let mut v10: i64; // x0
  let mut v11: u64; // x21 | x8
  let mut v12: *mut [u8; 16]; // x10 | x8 | x9
  let mut v13: *mut [u8; 16]; // x10 | x9
  let mut v14: *mut u32; // x0 | x20
  let mut v15: u64; // x21 | x8
  let mut v16: i64; // x22
  let mut v17: [u8; 16]; // q0
  let mut v18: u64; // d1
  let mut v19: u64; // q1
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,8) as *mut u32;
  if v9 != core::ptr::null_mut__ { // branch-flip
    v1 = (*a1).field_0x0;
    v4 = (*a1).field_0x8;
    v2 = (*a1).field_0x10;
    v5 = (*a1).field_0x18;
    v16 = (*a1).field_0x20;
    v10 = __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown23total_tool_output_bytes(a1);
    v3 = (*a1).field_0x40;
    v6 = (*a1).field_0x48;
    *v9 = 0;
    *(&mut v9[2] as *mut *mut u8) = _System_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[4] as *mut u64) = 0xd;
    *(&mut v9[6] as *mut i64) = v1;
    *(&mut v9[8] as *mut u8) = 0;
    *(&mut v9[10] as *mut u64) = dat_106fee010;
    *(&mut v9[0xc] as *mut u64) = 0x107e30d00;
    *(&mut v9[0xe] as *mut u64) = 0x10;
    *(&mut v9[0x10] as *mut i64) = v4;
    *(&mut v9[0x12] as *mut u8) = 0;
    *(&mut v9[0x14] as *mut u64) = 0x100000001;
    *(&mut v9[0x16] as *mut *mut u8) = _User_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[0x18] as *mut u64) = 0xd;
    *(&mut v9[0x1a] as *mut i64) = v2;
    *(&mut v9[0x1c] as *mut u8) = 0;
    *(&mut v9[0x1e] as *mut u64) = dat_107e309a8;
    *(&mut v9[0x20] as *mut *mut u8) = _Assistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[0x22] as *mut u64) = 0xf;
    *(&mut v9[0x24] as *mut i64) = v5;
    *(&mut v9[0x26] as *mut u8) = 0;
    *(&mut v9[0x28] as *mut u64) = dat_107e309b0;
    *(&mut v9[0x2a] as *mut *mut u8) = _Tool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[0x2c] as *mut u64) = 0xb;
    *(&mut v9[0x2e] as *mut i64) = v16;
    *(&mut v9[0x30] as *mut u8) = 0;
    *(&mut v9[0x32] as *mut u64) = dat_107e309b8;
    *(&mut v9[0x34] as *mut *mut u8) = _Tool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[0x36] as *mut u64) = 0xc;
    *(&mut v9[0x38] as *mut i64) = v10;
    *(&mut v9[0x3a] as *mut u8) = 0;
    *(&mut v9[0x3c] as *mut u64) = dat_107e309c0;
    *(&mut v9[0x3e] as *mut *mut u8) = _Thinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[0x40] as *mut u64) = 0xf;
    *(&mut v9[0x42] as *mut i64) = v3;
    *(&mut v9[0x44] as *mut u8) = 0;
    *(&mut v9[0x46] as *mut u64) = dat_107dc9ea0;
    *(&mut v9[0x48] as *mut *mut u8) = _CompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
    *(&mut v9[0x4a] as *mut u64) = 10;
    *(&mut v9[0x4c] as *mut i64) = v6;
    *(&mut v9[0x4e] as *mut u8) = 0;
    v14 = v9;
    if v1 == 0 {
      /* kuna: unstructured goto to label_1025fde2c */ panic!("kuna: unstructured goto to label_1025fde2c");
    }
    if v4 == 0 {
      v11 = 1;
      /* kuna: unstructured goto to label_1025fde60 */ panic!("kuna: unstructured goto to label_1025fde60");
    }
    if v2 == 0 {
      v11 = 2;
      /* kuna: unstructured goto to label_1025fde60 */ panic!("kuna: unstructured goto to label_1025fde60");
    }
    if v5 == 0 {
      v11 = 3;
      /* kuna: unstructured goto to label_1025fde60 */ panic!("kuna: unstructured goto to label_1025fde60");
    }
    if v16 == 0 {
      v11 = 4;
      /* kuna: unstructured goto to label_1025fde60 */ panic!("kuna: unstructured goto to label_1025fde60");
    }
    if v10 == 0 {
      v11 = 5;
      /* kuna: unstructured goto to label_1025fde60 */ panic!("kuna: unstructured goto to label_1025fde60");
    }
    if v3 == 0 {
      v11 = 6;
      /* kuna: unstructured goto to label_1025fde60 */ panic!("kuna: unstructured goto to label_1025fde60");
    }
    v15 = 7;
    if v6 != 0 {
      v15 = 8;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x140);
// label_1025fde2c:
    v11 = 0;
// label_1025fde60:
    v15 = v11;
    if *(&mut v14[v11 * 10 + 0x10] as *mut i64) != 0 {
      v12 = &mut v14[v11 * 10] as *mut [u8; 16];
      v18 = *(&mut v14[v11 * 10 + 0xe] as *mut u64);
      v19 = *(&mut v14[v11 * 10 + 0x10] as *mut u64);
      *v12 = *(&mut v14[v11 * 10 + 10] as *mut [u8; 16]);
      *(v12[1] as *mut u64) = v18;
      *((v12[1] as i64 + 8) as *mut u64) = v19;
      *(v12[2] as *mut u64) = *(&mut v14[v11 * 10 + 0x12] as *mut u64);
      v15 = v11 + 1;
    }
    if v11 + 2 != 8 {
      v12 = &mut v14[(v11 + 2) * 10] as *mut [u8; 16];
      if *((v12[1] as i64 + 8) as *mut i64) != 0 {
        v13 = &mut v14[v15 * 10] as *mut [u8; 16];
        v17 = *v12;
        v18 = *(v12[1] as *mut u64);
        v19 = *((v12[1] as i64 + 8) as *mut u64);
        *(v13[2] as *mut u64) = *(v12[2] as *mut u64);
        *v13 = v17;
        *(v13[1] as *mut u64) = v18;
        *((v13[1] as i64 + 8) as *mut u64) = v19;
        v15 += 1;
      }
      if v11 + 3 != 8 {
        v12 = &mut v14[(v11 + 3) * 10] as *mut [u8; 16];
        if *((v12[1] as i64 + 8) as *mut i64) != 0 {
          v13 = &mut v14[v15 * 10] as *mut [u8; 16];
          v17 = *v12;
          v18 = *(v12[1] as *mut u64);
          v19 = *((v12[1] as i64 + 8) as *mut u64);
          *(v13[2] as *mut u64) = *(v12[2] as *mut u64);
          *v13 = v17;
          *(v13[1] as *mut u64) = v18;
          *((v13[1] as i64 + 8) as *mut u64) = v19;
          v15 += 1;
        }
        if v11 + 4 != 8 {
          v12 = &mut v14[(v11 + 4) * 10] as *mut [u8; 16];
          if *((v12[1] as i64 + 8) as *mut i64) != 0 {
            v13 = &mut v14[v15 * 10] as *mut [u8; 16];
            v17 = *v12;
            v18 = *(v12[1] as *mut u64);
            v19 = *((v12[1] as i64 + 8) as *mut u64);
            *(v13[2] as *mut u64) = *(v12[2] as *mut u64);
            *v13 = v17;
            *(v13[1] as *mut u64) = v18;
            *((v13[1] as i64 + 8) as *mut u64) = v19;
            v15 += 1;
          }
          if v11 + 5 != 8 {
            v12 = &mut v14[(v11 + 5) * 10] as *mut [u8; 16];
            if *((v12[1] as i64 + 8) as *mut i64) != 0 {
              v13 = &mut v14[v15 * 10] as *mut [u8; 16];
              v17 = *v12;
              v18 = *(v12[1] as *mut u64);
              v19 = *((v12[1] as i64 + 8) as *mut u64);
              *(v13[2] as *mut u64) = *(v12[2] as *mut u64);
              *v13 = v17;
              *(v13[1] as *mut u64) = v18;
              *((v13[1] as i64 + 8) as *mut u64) = v19;
              v15 += 1;
            }
            if v11 + 6 != 8 {
              v12 = &mut v14[(v11 + 6) * 10] as *mut [u8; 16];
              if *((v12[1] as i64 + 8) as *mut i64) != 0 {
                v13 = &mut v14[v15 * 10] as *mut [u8; 16];
                v17 = *v12;
                v18 = *(v12[1] as *mut u64);
                v19 = *((v12[1] as i64 + 8) as *mut u64);
                *(v13[2] as *mut u64) = *(v12[2] as *mut u64);
                *v13 = v17;
                *(v13[1] as *mut u64) = v18;
                *((v13[1] as i64 + 8) as *mut u64) = v19;
                v15 += 1;
              }
              if (v11 + 7 != 8 && (v12 = &mut v14[(v11 + 7) * 10] as *mut [u8; 16], *((v12[1] as i64 + 8) as *mut i64) != 0)) {
                v13 = &mut v14[v15 * 10] as *mut [u8; 16];
                v17 = *v12;
                v18 = *(v12[1] as *mut u64);
                v19 = *((v12[1] as i64 + 8) as *mut u64);
                *(v13[2] as *mut u64) = *(v12[2] as *mut u64);
                *v13 = v17;
                *(v13[1] as *mut u64) = v18;
                *((v13[1] as i64 + 8) as *mut u64) = v19;
                v15 += 1;
              }
            }
          }
        }
      }
    }
    v7 = &mut v8;
    if v15 <= 1 {
      /* kuna: unstructured goto to label_1025fddf8 */ panic!("kuna: unstructured goto to label_1025fddf8");
    }
    if 0x15 <= v15 {
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReverseyENCNvB11_27prompt_structure_componentss_0E0INtNtB1U_3vec3VecBZ_EEB11_(v14,v15,&mut v7);
      /* kuna: unstructured goto to label_1025fddf8 */ panic!("kuna: unstructured goto to label_1025fddf8");
    }
  }
  __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReverseyENCNvB1o_21prompt_structure_rowss0_0E0EB1o_(v14,v15,1,&mut v7);
// label_1025fddf8:
  *a0 = 8;
  a0[1] = v14 as u64;
  a0[2] = v15;
  return;
}
