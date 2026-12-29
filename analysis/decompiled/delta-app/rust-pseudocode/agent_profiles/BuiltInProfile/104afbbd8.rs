// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::BuiltInProfile>::profile
// Address: 0x104afbbd8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7profile(mut a0: *mut struct_148, mut a1: u8)
{
  let mut v1: *mut (); // x0 | x23
  let mut v2: *mut (); // x0 | x25
  let mut v3: *mut u64; // x0 | x21 | x23
  let mut v4: u64; // x1 | x22
  let mut v5: *mut u64; // x0 | x23
  let mut v6: *mut u8; // x24
  let mut v7: *mut (); // x26
  let mut v8: [u8; 16]; // x1:x0
  
  if a1 != 2 { // branch-flip
    if a1 != 1 {
      v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,6);
      v4 = SUB168(v8,8);
      v5 = SUB168(v8,0);
      v3 = v5;
      if v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5) as *mut u64;
      }
      if v3 != core::ptr::null_mut__ {
        *v3 = 1;
        v3[1] = 1;
        *(&mut v3[2] as *mut u32) = 0x6b726f77;
        *((v3 as i64 + 0x14) as *mut u16) = 0x7265;
        v6 = _WorkerScoutReviewerImplements_the_changes_the_parent_specifies__with_full_tool_access_Finds_information_in_the_worktrees_or_on_the_web_and_reports_back__has_terminal_and_web_access_but_no_file_editing_tools_Verifies_work_already_present_in_the_worktrees__regardless_of_who_did_it__and_reports_problems__has_terminal_and_web_access_but_no_file_editing_tools__;
        v4 = 6;
        /* kuna: unstructured goto to label_104afbd44 */ panic!("kuna: unstructured goto to label_104afbd44");
      }
      /* kuna: unstructured goto to label_104afbe10 */ panic!("kuna: unstructured goto to label_104afbe10");
    }
    v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,5);
    v4 = SUB168(v8,8);
    v5 = SUB168(v8,0);
    v3 = v5;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5) as *mut u64;
    }
    if v3 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104afbe10 */ panic!("kuna: unstructured goto to label_104afbe10");
    }
    *v3 = 1;
    v3[1] = 1;
    *(&mut v3[2] as *mut u32) = 0x756f6373;
    *((v3 as i64 + 0x14) as *mut u8) = 0x74;
    v6 = _ScoutReviewerImplements_the_changes_the_parent_specifies__with_full_tool_access_Finds_information_in_the_worktrees_or_on_the_web_and_reports_back__has_terminal_and_web_access_but_no_file_editing_tools_Verifies_work_already_present_in_the_worktrees__regardless_of_who_did_it__and_reports_problems__has_terminal_and_web_access_but_no_file_editing_tools__;
    v4 = 5;
// label_104afbd44:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,v6,v4);
      v6 = *((a1 as u64 * 8 + 0x1086b9378) as *mut *mut u8);
      v7 = *((a1 as u64 * 8 + 0x10987adc0) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1) as *mut ();
      if v2 != core::ptr::null_mut__ {
        memcpy(v2,v7,v6 as u64);
        (*a0).field_0xc8 = v4;
        (*a0).field_0x0 = v4;
        (*a0).field_0x8 = v1;
        (*a0).field_0x10 = v4;
        (*a0).field_0x18 = v6;
        (*a0).field_0x20 = v2;
        (*a0).field_0x28 = v6;
        (*a0).field_0x30 = 0xffffffffffffffff;
        (*a0).field_0x48 = 0xffffffffffffffff;
        (*a0).field_0xd4 = a1 != 1;
        (*a0).field_0xd0 = a1 == 0;
        *((*a0).field_0xd1 as *mut u16) = 0x101;
        (*a0).field_0xd3 = a1 == 0;
        (*a0).field_0xd5 = a1;
        (*a0).field_0x60 = 0xffffffffffffffff;
        (*a0).field_0xa8 = 0;
        (*a0).field_0xb8 = 0;
        (*a0).field_0xc0 = v3;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,8);
    v4 = SUB168(v8,8);
    v5 = SUB168(v8,0);
    v3 = v5;
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5) as *mut u64;
    }
    if v3 != core::ptr::null_mut__ {
      *v3 = 1;
      v3[1] = 1;
      v3[2] = 0x7265776569766572;
      v6 = _ReviewerImplements_the_changes_the_parent_specifies__with_full_tool_access_Finds_information_in_the_worktrees_or_on_the_web_and_reports_back__has_terminal_and_web_access_but_no_file_editing_tools_Verifies_work_already_present_in_the_worktrees__regardless_of_who_did_it__and_reports_problems__has_terminal_and_web_access_but_no_file_editing_tools__;
      v4 = 8;
      /* kuna: unstructured goto to label_104afbd44 */ panic!("kuna: unstructured goto to label_104afbd44");
    }
// label_104afbe10:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v4);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v4);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v6);
}
