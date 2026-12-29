// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::askpass_modal::AskPassModal>::new
// Address: 0x1010ac158; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app13askpass_modalNtB2_12AskPassModal3new(unsigned long *a0,unsigned long *a1,long *a2)
{
  int v1; // stack - 0x188 | w26
  unsigned int v2; // stack - 0x184 | w27
  unsigned long v3; // stack - 0x328 | x8 | x9
  char v4 [32]; // stack - 0x308
  unsigned char v5 [8]; // stack - 0x1a8 | w8
  unsigned long v6; // q0 | stack - 0x1c8
  int v7; // stack - 0x188 | w26 | w8
  long v8; // d0 | stack - 0x1d0 | x21
  char v9 [16]; // d0 | q0 | stack - 0x318 | stack - 0x320 | w23 | x2 | x8
  int *v10; // stack - 0x2e8 | x28 | x8
  long v11; // tmp_ldxn | x8
  unsigned long v12; // stack - 0x318 | x0 | x2 | x8
  unsigned int v13; // w1
  long v14; // stack - 0x180 | tmp_ldxn | x25 | x8
  long v15; // stack - 0x1d0 | x21
  unsigned long v16; // stack - 0x310 | x23
  unsigned long v17; // q0
  unsigned long v18; // stack - 0x310 | x23 | x3 | x8
  long *v19; // stack - 0x2e0 | x24 | x9
  unsigned char *v20; // stack - 0x2d8 | x8
  long v21; // d1 | stack - 0x1c0 | x0
  unsigned long v22; // q1 | stack - 0x1b8
  unsigned long v23; // q1 | stack - 0x1a0
  char v24 [16]; // q2 | stack - 0x198
  unsigned int v25; // stack - 0x184 | w27
  long v26; // stack - 0x180 | x0 | x25
  unsigned long v27; // stack - 0x178
  unsigned long v28; // d0 | stack - 0x170
  unsigned long v29; // q1 | stack - 0x160 | stack - 0x1a0
  char v30 [16]; // q2 | stack - 0x158 | stack - 0x198
  
  *(unsigned __int128 *)v9 = *(char (*)[16])&a1[3];
  v18 = a1[5];
  v3 = a1[6];
  v15 = *a2;
  *(long *)(v15 + 0x568) = *(long *)(v15 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v4,v15 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v6,v4);
  v8 = v15;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v7,&v8);
  v16 = (unsigned long)v9[0];
  v14 = v16 - 0x17;
  if (v9[0] <= 0x17)
    v14 = 0;
  if (v14) { // branch-flip
    if (v14 != 1) {
      v12 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbd0b0,6,*(unsigned long *)&v9[8] + 0x10,v18);
      goto label_1010ac234;
    }
    v12 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbd0b0,6,*(unsigned long *)&v9[8],v18);
    if (!(v12 & 1)) goto label_1010ac25c;
label_1010ac238:
    v13 = 0;
  }
  else {
    v12 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107bbd0b0,6,(unsigned long)v9 | 1,v16);
label_1010ac234:
    if (v12 & 1) goto label_1010ac238;
label_1010ac25c:
    if (v14 != 2) { // branch-flip
      if (v14 != 1) // branch-flip
        v12 = (unsigned long)v9 | 1;
      else {
        v12 = *(unsigned long *)&v9[8];
        v16 = v18;
      }
    }
    else {
      v12 = *(unsigned long *)&v9[8] + 0x10;
      v16 = v18;
    }
    v13 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in("UsernameTag name--deletedetachedattachedResponsefd != -1Split Up",8,v12,v16) ^ 1;
  }
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput10set_masked(&v7,v13,&v8);
  memcpy(&v10,&v7,0x118);
  if (v21 != -1) {
    v14 = *(long *)(v21 + 8);
    *(long *)(v21 + 8) = v14 + -1;
    LORelease();
    if (v14 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if (*(long *)(v15 + 0x148)) // branch-flip
    v28 = *(unsigned long *)(*(long *)(v15 + 0x140) + *(long *)(v15 + 0x148) * 8 + -8);
  else {
    v28 = 0;
  }
  v29 = v23;
  memcpy(&v30,&v24,0x10);
  v27 = SUB168(dat_106fed610,8);
  v26 = SUB168(dat_106fed610,0);
  v7 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v15,&v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v8,v15 + 0x28,v4,&v10);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v15);
  v1 = *(int *)&a2[1];
  v2 = ((unsigned int *)a2)[3];
  v14 = a2[2];
  if ((v14 == -1) || (v11 = *(long *)(v14 + 8), *(long *)(v14 + 8) = v11 + 1, 0 <= v11)) {
    v28 = SUB168(*(char (*)[16])&a2[3],8);
    v27 = SUB168(*(char (*)[16])&a2[3],0);
    v5[0] = 0;
    v20 = v5;
    v10 = &v7;
    v19 = &v8;
    v7 = v1;
    v25 = v2;
    v26 = v14;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&v8,"text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession",0x15,&v10,0x109577be8);
    if (v5[0] & 1) {
      if ((v7) && (v26 != -1)) {
        v11 = *(long *)(v26 + 8);
        *(long *)(v26 + 8) = v11 + -1;
        LORelease();
        if (v11 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,0x50,8);
        }
      }
      if ((v14 != -1) && (v11 = *(long *)(v14 + 8), *(long *)(v14 + 8) = v11 + 1, v11 < 0)) {
        (*(void *)SoftwareBreakpoint(1,0x1010ac510))(); // jump-as-call, return-dupe
        return;
      }
      v28 = SUB168(*(char (*)[16])&a2[3],8);
      v27 = SUB168(*(char (*)[16])&a2[3],0);
      v5[0] = 0;
      v10 = &v7;
      v19 = &v8;
      v20 = v5;
      v7 = v1;
      v25 = v2;
      v26 = v14;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v15,&v8,"text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession",0x15,&v10,0x109577bc0);
      if (v5[0] & 1) {
        if ((v7) && (v26 != -1)) {
          v14 = *(long *)(v26 + 8);
          *(long *)(v26 + 8) = v14 + -1;
          LORelease();
          if (v14 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,0x50,8);
          }
        }
        v17 = a1[1];
        *a0 = *a1;
        a0[1] = v17;
        a0[2] = a1[2];
        a0[3] = *(unsigned long *)v9;
        a0[4] = *(unsigned long *)&v9[8];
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
  (*(void *)SoftwareBreakpoint(1,0x1010ac510))();
  return;
}
