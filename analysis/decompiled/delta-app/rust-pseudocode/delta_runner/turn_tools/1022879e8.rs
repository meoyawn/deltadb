// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::turn_tools::turn_tool_definitions
// Address: 0x1022879e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64, mut a3: i64, mut a4: u64) // return-dupe x2
{
  let mut v1: u32; // w8
  let mut v2: i32; // w8
  let mut v3: u8; // w9
  let mut v4: [u8; 16]; // q0 | x1:x0
  let mut v5: [u8; 16]; // q0 | stack - 0x60 | stack - 0x68 | x8
  let mut v6: bool; // tmp
  let mut v7: *mut i32; // stack - 0xa0 | x22
  let mut v8: *mut i32; // stack - 0x98 | stack - 0xa0 | x1 | x20 | x22
  let mut v9: u64; // stack - 0x80 | x8 | x9
  let mut v10: u64; // stack - 0x68
  let mut v11: i64; // x0 | x12 | x13 | x22 | x9
  let mut v12: u64; // stack - 0x70 | x21 | x8
  let mut v13: i64; // x12 | x13 | x22 | x9
  let mut v14: *mut [u8; 16]; // x10
  let mut v15: *mut i64; // x11 | x12
  let mut v16: *mut [u8; 16]; // stack - 0x78 | x10 | x23 | x9
  let mut v17: *mut i32; // stack - 0x98 | x0 | x20
  let mut v18: *mut i32; // stack - 0x90 | stack - 0xa0 | x22 | x8
  let mut v19: *mut i32; // stack - 0x88 | x4
  let mut v20: *mut [u8; 16]; // stack - 0x78 | x8 | x9
  let mut v21: u64; // stack - 0x70 | x13 | x21 | x8
  let mut v22: i64; // stack - 0x60 | x8
  let mut v23: i64; // stack - 0x58 | x8
  
  if a3 != 0 { // branch-flip
    if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(a3) & 1 != 0 {
      __RNvMsd_CsjRfj4QlNGuc_5toolsNtB5_12ToolRegistry11definitions(&mut v8,a1);
      v7 = v8;
      v19 = &mut v17[v18 as i64 * 0x1e];
      v8 = v17;
      v18 = v7;
      v4._0_16_ = __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_foldINtNtB8_13in_place_drop11InPlaceDropBX_ENCINvNtNtB1G_8adapters6filter15filter_try_foldBX_B2E_INtNtB1I_6result6ResultB2E_zENCNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions0NCINvNtB8_16in_place_collect24write_in_place_with_dropBX_E0E0B49_EB4I_(&mut v8,v17,v17,&mut v9);
      __RNvMs0_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionE32forget_allocation_drop_remainingCs9gzNNEMJy83_12delta_runner(&mut v8);
      *(*a0 as *mut *mut i32) = v7;
      *(&mut (*a0)[8] as *mut *mut i32) = v17;
      *(a0[1] as *mut u64) = (((SUB168(v4._0_16_,8) - v17 as i64) as u64) >> 3) * -0x1111111111111111;
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v8);
      return;
    }
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools28visible_tool_names_for_model(&mut v9,a2,a4);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16agent_profile_id(&mut v8,a3);
    if (v8 == 0xffffffffffffffff as *mut i32 || (v18 != 0x5 as *mut i32)) {
      if (v8 != 0xffffffffffffffff as *mut i32 && (v8 != core::ptr::null_mut__)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8,1);
      }
      /* kuna: unstructured goto to label_102287b98 */ panic!("kuna: unstructured goto to label_102287b98");
    }
    v2 = *v17;
    v3 = *(&mut v17[1] as *mut u8);
    if v8 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8,1);
    }
    if v2 != 0x756f6373 || v3 != b't' {
      /* kuna: unstructured goto to label_102287b98 */ panic!("kuna: unstructured goto to label_102287b98");
    }
    if v21 != 0 {
      v12 = 0;
      v16 = v20;
// label_102287b3c:
      v14 = &mut v16[1];
      if *(&mut (*v16)[8] as *mut i64) != 0xd {
        /* kuna: unstructured goto to label_102287b2c */ panic!("kuna: unstructured goto to label_102287b2c");
      }
      if **(*v16 as *mut *mut i64) != CONCAT35(s_107e027ea._5_3_,s_107e027ea._0_5_) || *((*(*v16 as *mut *mut i64) as i64 + 5) as *mut i64) != CONCAT53(s_107e027ea._8_5_,s_107e027ea._5_3_) {
        /* kuna: unstructured goto to label_102287b2c */ panic!("kuna: unstructured goto to label_102287b2c");
      }
      if v12 + 1 < v21 {
        v11 = !v12 + v21;
        loop {
          if (*(&mut (*v14)[8] as *mut i64) != 0xd || (**(*v14 as *mut *mut i64) != CONCAT35(s_107e027ea._5_3_,s_107e027ea._0_5_) || *((*(*v14 as *mut *mut i64) as i64 + 5) as *mut i64) != CONCAT53(s_107e027ea._8_5_,s_107e027ea._5_3_))) {
            v20[v12] = *v14;
            v12 += 1;
          }
          v14 = &mut v14[1];
          v11 -= 1;
          if !(v11 != 0) {
            break;
          }
        }
      }
      v6 = 1;
      v21 = v12;
      /* kuna: unstructured goto to label_102287b9c */ panic!("kuna: unstructured goto to label_102287b9c");
    }
// label_102287ec0:
    v6 = 1;
  }
  else {
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools28visible_tool_names_for_model(&mut v9,a2,a4);
// label_102287b98:
    v6 = 0;
  }
// label_102287b9c:
  if (__RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3getNtNtB6_9subagents17SpawnSubagentToolECs9gzNNEMJy83_12delta_runner(a1) != 0 && (v12 = v21, a4 & 0xff == 1)) {
    if v21 == v9 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&mut v9);
    }
    *(v20[v12] as *mut *mut u8) = _spawn_subagentlist_subagent_modelscreate_threadshould_report_back_herebelongs_under_this_threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline_numbers_are_1_basedlines_;
    *(&mut v20[v12][8] as *mut u64) = 0xe;
    v12 += 1;
  }
  else {
    v11 = __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3getNtNtB6_13create_thread18SpawnSubthreadToolECs9gzNNEMJy83_12delta_runner(a1);
    v12 = v21;
    if v11 != 0 {
      v1 = a4 as u32 & 0xff;
      if v1 != 3 { // branch-flip
        if v1 == 1 {
// label_102287c80:
          if v21 == v9 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&mut v9);
          }
          *(v20[v12] as *mut u64) = 0x107e02d91;
          *(&mut v20[v12][8] as *mut u64) = 0xf;
          v12 += 1;
        }
      }
      else if a4 >> 0x20 & 1 != 0 {
        /* kuna: unstructured goto to label_102287c80 */ panic!("kuna: unstructured goto to label_102287c80");
      }
    }
  }
  v21 = v12;
  if v6 {
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecReE6retainNCNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitionss0_0EBV_(&mut v9);
  }
  else if v12 != 0 {
    v13 = v12 << 4;
    v15 = &mut (*v20)[8] as *mut i64;
    v11 = v13;
    loop {
      if (*v15 == 0xe && (*(v15[-1] as *mut i64) == 0x75735f6e77617073 && *((v15[-1] + 6) as *mut i64) == 0x746e656761627573)) {
        /* kuna: unstructured goto to label_102287d08 */ panic!("kuna: unstructured goto to label_102287d08");
      }
      v15 = &mut v15[2];
      v11 -= 0x10;
      if !(v11 != 0) {
        break;
      }
    }
    v15 = &mut (*v20)[8] as *mut i64;
    loop {
      if (*v15 == 0xf && (*(v15[-1] as *mut i64) == 0x75735f6e77617073 && *((v15[-1] + 7) as *mut i64) == 0x6461657268746275)) {
        /* kuna: unstructured goto to label_102287d08 */ panic!("kuna: unstructured goto to label_102287d08");
      }
      v15 = &mut v15[2];
      v13 -= 0x10;
      if !(v13 != 0) {
        break;
      }
    }
  }
// label_102287d50:
  __RNvMsd_CsjRfj4QlNGuc_5toolsNtB5_12ToolRegistry11definitions(&mut v10,a1);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14ToolDefinitionE6retainNCNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitionss1_0EB1v_(&mut v10,&mut v9,a1);
  if v23 != 0 {
    v13 = v23 * 0x78;
    v15 = (v22 + 0x10) as *mut i64;
    v11 = v13;
    loop {
      if (*v15 == 0xf && (*(v15[-1] as *mut i64) == 0x75735f6e77617073 && *((v15[-1] + 7) as *mut i64) == 0x6461657268746275)) {
        v16 = (v22 + 0x18) as *mut [u8; 16];
        loop {
          if (*(&mut v16[-1][8] as *mut i64) == 0xd && (**(v16[-1] as *mut *mut i64) == 0x745f657461657263 && *((*(v16[-1] as *mut *mut i64) as i64 + 5) as *mut i64) == 0x6461657268745f65)) {
            __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replaceReECs9gzNNEMJy83_12delta_runner(&mut v8,*(&mut (*v16)[8] as *mut u64),*(v16[1] as *mut u64),_should_report_back_herebelongs_under_this_threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline_numbers_are_1_basedlines_,0x17,_belongs_under_this_threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline_numbers_are_1_basedlines_,0x19);
            if *(*v16 as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v16)[8] as *mut u64),*(*v16 as *mut i64),1);
            }
            v4._8_8_ = v17 as u64;
            v4._0_8_ = v8 as u64;
            *v16 = v4._0_16_;
            *(v16[1] as *mut *mut i32) = v18;
          }
          v16 = &mut v16[7][8] as *mut [u8; 16];
          v13 -= 0x78;
          if !(v13 != 0) {
            break;
          }
        }
        break;
      }
      v15 = &mut v15[0xf];
      v11 -= 0x78;
      if !(v11 != 0) {
        break;
      }
    }
  }
  v5._8_8_ = v22;
  v5._0_8_ = v10;
  *a0 = v5._0_16_;
  *(a0[1] as *mut i64) = v23;
  if v9 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v9 << 4,8);
  return;
// label_102287b2c:
  v12 += 1;
  v16 = v14;
  if v21 == v12 {
    /* kuna: unstructured goto to label_102287ec0 */ panic!("kuna: unstructured goto to label_102287ec0");
  }
  /* kuna: unstructured goto to label_102287b3c */ panic!("kuna: unstructured goto to label_102287b3c");
// label_102287d08:
  if v12 == v9 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&mut v9);
  }
  *(v20[v12] as *mut *mut u8) = _list_subagent_modelscreate_threadshould_report_back_herebelongs_under_this_threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline_numbers_are_1_basedlines_;
  *(&mut v20[v12][8] as *mut u64) = 0x14;
  v21 = v12 + 1;
  /* kuna: unstructured goto to label_102287d50 */ panic!("kuna: unstructured goto to label_102287d50");
}
