// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::askpass_modal::AskPassModal>::new
// Address: 0x1010ac158; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13askpass_modalNtB2_12AskPassModal3new(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut i64)
{
  let mut v1: i32; // stack - 0x188 | w26
  let mut v2: u32; // stack - 0x184 | w27
  let mut v3: u64; // stack - 0x328 | x8 | x9
  let mut v4: [u8; 32]; // stack - 0x308
  let mut v5: [u8; 8]; // stack - 0x1a8 | w8
  let mut v6: u64; // q0 | stack - 0x1c8
  let mut v7: i32; // stack - 0x188 | w26 | w8
  let mut v8: i64; // d0 | stack - 0x1d0 | x21
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x318 | stack - 0x320 | w23 | x2 | x8
  let mut v10: *mut i32; // stack - 0x2e8 | x28 | x8
  let mut v11: i64; // tmp_ldxn | x8
  let mut v12: u64; // stack - 0x318 | x0 | x2 | x8
  let mut v13: u32; // w1
  let mut v14: i64; // stack - 0x180 | tmp_ldxn | x25 | x8
  let mut v15: i64; // stack - 0x1d0 | x21
  let mut v16: u64; // stack - 0x310 | x23
  let mut v17: u64; // q0
  let mut v18: u64; // stack - 0x310 | x23 | x3 | x8
  let mut v19: *mut i64; // stack - 0x2e0 | x24 | x9
  let mut v20: *mut u8; // stack - 0x2d8 | x8
  let mut v21: i64; // d1 | stack - 0x1c0 | x0
  let mut v22: u64; // q1 | stack - 0x1b8
  let mut v23: u64; // q1 | stack - 0x1a0
  let mut v24: [u8; 16]; // q2 | stack - 0x198
  let mut v25: u32; // stack - 0x184 | w27
  let mut v26: i64; // stack - 0x180 | x0 | x25
  let mut v27: u64; // stack - 0x178
  let mut v28: u64; // d0 | stack - 0x170
  let mut v29: u64; // q1 | stack - 0x160 | stack - 0x1a0
  let mut v30: [u8; 16]; // q2 | stack - 0x158 | stack - 0x198
  
  v9._0_16_ = *(&mut a1[3] as *mut [u8; 16]);
  v18 = a1[5];
  v3 = a1[6];
  v15 = *a2;
  *((v15 + 0x568) as *mut i64) = *((v15 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v4,v15 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v6,v4);
  v8 = v15;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v7,&mut v8);
  v16 = v9[0] as u64;
  v14 = v16 - 0x17;
  if v9[0] <= 0x17 {
    v14 = 0;
  }
  if v14 != 0 { // branch-flip
    if v14 != 1 {
      v12 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbd0b0,6,v9._8_8_ + 0x10,v18);
      /* kuna: unstructured goto to label_1010ac234 */ panic!("kuna: unstructured goto to label_1010ac234");
    }
    v12 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbd0b0,6,v9._8_8_,v18);
    if v12 & 1 == 0 {
      /* kuna: unstructured goto to label_1010ac25c */ panic!("kuna: unstructured goto to label_1010ac25c");
    }
// label_1010ac238:
    v13 = 0;
  }
  else {
    v12 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbd0b0,6,v9 as u64 | 1,v16);
// label_1010ac234:
    if v12 & 1 != 0 {
      /* kuna: unstructured goto to label_1010ac238 */ panic!("kuna: unstructured goto to label_1010ac238");
    }
// label_1010ac25c:
    if v14 != 2 { // branch-flip
      if v14 != 1 { // branch-flip
        v12 = v9 as u64 | 1;
      }
      else {
        v12 = v9._8_8_;
        v16 = v18;
      }
    }
    else {
      v12 = v9._8_8_ + 0x10;
      v16 = v18;
    }
    v13 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(_UsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,v12,v16) ^ 1;
  }
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput10set_masked(&mut v7,v13,&mut v8);
  memcpy(&mut v10,&mut v7,0x118);
  if v21 != -1 {
    v14 = *((v21 + 8) as *mut i64);
    *((v21 + 8) as *mut i64) = v14 + -1;
    LORelease();
    if v14 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if *((v15 + 0x148) as *mut i64) != 0 { // branch-flip
    v28 = *((*((v15 + 0x140) as *mut i64) + *((v15 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v28 = 0;
  }
  v29 = v23;
  v30._0_16_ = v24._0_16_;
  v27 = SUB168(dat_106fed610,8);
  v26 = SUB168(dat_106fed610,0);
  v7 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v15,&mut v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v8,v15 + 0x28,v4,&mut v10);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v15);
  v1 = *(&mut a2[1] as *mut i32);
  v2 = *((a2 as i64 + 0xc) as *mut u32);
  v14 = a2[2];
  if (v14 == -1 || (v11 = *((v14 + 8) as *mut i64), *((v14 + 8) as *mut i64) = v11 + 1, 0 <= v11)) {
    v28 = SUB168(*(&mut a2[3] as *mut [u8; 16]),8);
    v27 = SUB168(*(&mut a2[3] as *mut [u8; 16]),0);
    v5[0] = 0;
    v20 = v5;
    v10 = &mut v7;
    v19 = &mut v8;
    v7 = v1;
    v25 = v2;
    v26 = v14;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&mut v8,_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x15,&mut v10,0x109577be8);
    if v5[0] & 1 != 0 {
      if (v7 != 0 && (v26 != -1)) {
        v11 = *((v26 + 8) as *mut i64);
        *((v26 + 8) as *mut i64) = v11 + -1;
        LORelease();
        if v11 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,0x50,8);
        }
      }
      if (v14 != -1 && (v11 = *((v14 + 8) as *mut i64), *((v14 + 8) as *mut i64) = v11 + 1, v11 < 0)) {
        (*(SoftwareBreakpoint(1,0x1010ac510) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v28 = SUB168(*(&mut a2[3] as *mut [u8; 16]),8);
      v27 = SUB168(*(&mut a2[3] as *mut [u8; 16]),0);
      v5[0] = 0;
      v10 = &mut v7;
      v19 = &mut v8;
      v20 = v5;
      v7 = v1;
      v25 = v2;
      v26 = v14;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&mut v8,_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x15,&mut v10,0x109577bc0);
      if v5[0] & 1 != 0 {
        if (v7 != 0 && (v26 != -1)) {
          v14 = *((v26 + 8) as *mut i64);
          *((v26 + 8) as *mut i64) = v14 + -1;
          LORelease();
          if v14 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,0x50,8);
          }
        }
        v17 = a1[1];
        *a0 = *a1;
        a0[1] = v17;
        a0[2] = a1[2];
        a0[3] = v9._0_8_;
        a0[4] = v9._8_8_;
        a0[5] = v18;
        a0[6] = v8;
        a0[7] = v6;
        a0[8] = v21;
        a0[9] = v22;
        a0[10] = v3;
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109577ae0);
  }
  (*(SoftwareBreakpoint(1,0x1010ac510) as *mut *const ()))();
  return;
}
