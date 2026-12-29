// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_select_all_target
// Address: 0x1025fd6f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view24thread_select_all_target(mut a0: *mut struct_121, mut a1: u64, mut a2: *mut struct_122, mut a3: *mut struct_117, mut a4: *mut i64) // return-dupe x2
{
  let mut v1: *mut u8; // x0 | x10 | x9
  let mut v2: u64; // x1 | x8
  let mut v3: u8; // w25
  let mut v4: u8; // w23
  let mut v5: u32; // stack - 0x32d0 | w8
  let mut v6: [u8; 1104]; // stack - 0x3770
  let mut v7: [u8; 24]; // stack - 0x32e8
  let mut v8: u64; // stack - 0x3320 | x27
  let mut v9: [u32; 2]; // stack - 0x80 | w8
  let mut v10: [u8; 128]; // stack - 0x32b8
  let mut v11: [i64; 59]; // stack - 0x3238
  let mut v12: [u64; 494]; // stack - 0x2fd0
  let mut v13: u64; // x8
  let mut v14: *mut u8; // x9
  let mut v15: u64; // x0 | x20 | x21
  let mut v16: u64; // stack - 0x3788 | x10 | x22
  let mut v17: u64; // stack - 0x3778 | stack - 0x78 | x10 | x11 | x22 | x26 | x9
  let mut v18: i64; // x21 | x24
  let mut v19: u64; // stack - 0x37a8 | stack - 0x70 | x0 | x24 | x25 | x28 | x8
  let mut v20: u64; // stack - 0x3780 | x10 | x28
  let mut v21: i64; // stack - 0x3318 | stack - 0x3798 | x24 | x26
  let mut v22: u64; // stack - 0x3310 | stack - 0x37b0 | x22
  let mut v23: u64; // stack - 0x3308 | stack - 0x3790 | x23 | x24
  let mut v24: u64; // stack - 0x3300 | stack - 0x37a0 | x26 | x28
  let mut v25: u64; // stack - 0x32f8
  let mut v26: u32; // stack - 0x32d0 | w8
  let mut v27: u64; // stack - 0x3060
  let mut v28: u64; // stack - 0x2060
  let mut v29: u64; // stack - 0x1060
  let mut v30: u64; // stack - 0xc8 | x8
  let mut v31: i64; // stack - 0xc0 | x8
  let mut v32: u64; // stack - 0xb8
  let mut v33: u64; // stack - 0xb0
  let mut v34: u64; // stack - 0xa8
  let mut v35: u64; // stack - 0x3778 | stack - 0x78 | x10 | x11 | x22 | x9
  let mut v36: u64; // stack - 0x37a8 | stack - 0x70 | x25 | x28 | x8
  
  v29 = 0;
  v28 = 0;
  v27 = 0;
  if (*a2).field_0x0 != 0x3 {
    (*a0).field_0x0 = 0xff;
    return;
  }
  v15 = (*a2).field_0x8;
  v20 = (*a3).field_0x8;
  v3 = (*a3).field_0x28;
  v16 = (*a3).field_0x30;
  v4 = (*a3).field_0x0;
  if (*a4 == 1 && v4 == 0x3) && v3 == 0x3 {
    v17 = a4[1];
    v19 = a4[2];
    if (v17 <= v20 && v16 <= v19 && (v20 != v17 || v16 != v19)) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a0[1].field_0x10[8],_Select_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x11);
      (*a0).field_0x0 = 3;
      (*a0).field_0x8 = v17;
      (*a0).field_0x28 = 3;
      (*a0).field_0x30 = v19;
      return;
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v6,a1);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(v7,v6,v15);
  __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0Cs8IpwkmZUuEM_11thread_view(&mut v8,v7);
  if v8 != 0xffffffffffffffff {
    __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v9,v6,v25);
    if v9[0] & 1 != 0 {
      v5 = v26;
      if v26 != 0 {
        v18 = 0;
        v26 = 0;
        loop {
          if v10[v18] != 0xff {
            (**((*((v11 as i64 + v18) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v11 as i64 + v18 + 0x18) as *mut u64),*((v11 as i64 + v18 + 8) as *mut u64),*((v11 as i64 + v18 + 0x10) as *mut u64));
          }
          if *((v12 as i64 + v18) as *mut u64) != 0xffffffffffffffff && 2 <= *((v12 as i64 + v18) as *mut u64) {
            (**((*((v12 as i64 + v18 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v12 as i64 + v18 + 0x20) as *mut u64),*((v12 as i64 + v18 + 0x10) as *mut u64),*((v12 as i64 + v18 + 0x18) as *mut u64));
          }
          v18 += 800;
          if !(v5 as u64 * 800 - v18 != 0) {
            break;
          }
        }
      }
      if v30 != 0xffffffffffffffff && 2 <= v30 {
        (**((v31 + 0x20) as *mut *mut *const ()))(v34,v32,v33);
      }
      v14 = _Select_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
      v13 = 0x13;
      v17 = v35;
      v19 = v36;
      if (((v4 == 0x3 && (v20 == v35)) && (v3 == 0x3)) && (v14 = _Select_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__, v16 == v36)) {
        v13 = 0x11;
        v14 = _Select_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
        v17 = 0;
        v19 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
      }
      v1 = _Select_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
      if (v35 <= v15 && v15 < v36 || v36 == v15) && v8 == 0 {
        v1 = v14;
      }
      v2 = 10;
      if (v35 <= v15 && v15 < v36 || v36 == v15) && v8 == 0 {
        v2 = v13;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a0[1].field_0x10[8],v1,v2);
      (*a0).field_0x0 = 3;
      (*a0).field_0x8 = v17;
      (*a0).field_0x28 = 3;
      (*a0).field_0x30 = v19;
      if 2 <= v8 {
        (**((v21 + 0x20) as *mut *mut *const ()))(v24,v22,v23);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v6); // return-dupe
      return;
    }
    if 2 <= v8 {
      (**((v21 + 0x20) as *mut *mut *const ()))(v24,v22,v23);
    }
  }
  v5 = v26;
  if v26 != 0 {
    v18 = 0;
    v26 = 0;
    loop {
      if v10[v18] != 0xff {
        (**((*((v11 as i64 + v18) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v11 as i64 + v18 + 0x18) as *mut u64),*((v11 as i64 + v18 + 8) as *mut u64),*((v11 as i64 + v18 + 0x10) as *mut u64));
      }
      if *((v12 as i64 + v18) as *mut u64) != 0xffffffffffffffff && 2 <= *((v12 as i64 + v18) as *mut u64) {
        (**((*((v12 as i64 + v18 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v12 as i64 + v18 + 0x20) as *mut u64),*((v12 as i64 + v18 + 0x10) as *mut u64),*((v12 as i64 + v18 + 0x18) as *mut u64));
      }
      v18 += 800;
      if !(v5 as u64 * 800 - v18 != 0) {
        break;
      }
    }
  }
  if v30 != 0xffffffffffffffff && 2 <= v30 {
    (**((v31 + 0x20) as *mut *mut *const ()))(v34,v32,v33);
  }
  v15 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a0[1].field_0x10[8],_Select_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,10);
  (*a0).field_0x0 = 3;
  (*a0).field_0x8 = 0;
  (*a0).field_0x28 = 3;
  (*a0).field_0x30 = v15;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v6);
  return;
}
