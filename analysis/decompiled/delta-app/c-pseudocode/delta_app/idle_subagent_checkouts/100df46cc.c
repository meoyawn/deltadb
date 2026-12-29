// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::idle_subagent_checkouts::IdleSubagentCheckouts>::register_window
// Address: 0x100df46cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkoutsNtB4_21IdleSubagentCheckouts15register_window(char (*a0)[16],long *a1,char (*a2)[16],long a3) // return-dupe
{
  char v1 [16]; // q0 | stack - 0xc4 | stack - 0xc8 | stack - 0xd0
  char v2 [16]; // q0 | stack - 0xb8 | x1:x0
  char v3 [16]; // q1 | stack - 0xb4 | stack - 0xb8 | stack - 0xbc | stack - 0xc0
  char v4 [12]; // tmp
  unsigned int v5; // stack - 0xa0 | stack - 0xc4
  unsigned int v6; // stack - 0xbc
  undefined4 v7; // stack - 0x80 | stack - 0xb0 | w24
  char v8 [16]; // q0 | stack - 0x80 | stack - 0xb0 | w24 | w8 | x0
  long v9; // stack - 0x90 | x20 | x8
  unsigned long v10; // d0 | stack - 0xac | stack - 0xd0
  unsigned int v11; // stack - 0xb0
  long *v12; // stack - 0xd8 | x0 | x19
  long v13; // tmp_ldxn | x8
  long v14; // stack - 0x90 | x0 | x20 | x23 | x8
  long v15; // tmp_ldxn | x26 | x8
  unsigned long *v16; // x27
  unsigned long v17; // d0 | stack - 0xc4
  unsigned int v18; // stack - 0xa4 | stack - 0xa8 | stack - 0xc8
  unsigned int v19; // stack - 0xa0 | stack - 0xa4 | stack - 0xc4 | stack - 0xc8
  unsigned int v20; // stack - 0x9c | stack - 0xa0 | stack - 0xc0 | stack - 0xc4
  unsigned int v21; // stack - 0x9c | stack - 0xbc | stack - 0xc0
  unsigned int v22; // stack - 0xb8 | stack - 0xbc
  unsigned int v23; // stack - 0xb4 | stack - 0xb8
  unsigned int v24; // stack - 0xac
  unsigned int v25; // stack - 0xa8
  unsigned int v26; // stack - 0xa4
  unsigned int v27; // stack - 0xa0
  unsigned int v28; // stack - 0x9c
  unsigned long v29; // q0 | q1 | stack - 0x98 | stack - 0xb8
  long v30; // stack - 0x88 | x9
  char v31 [16]; // q1 | stack - 0x70
  
  v12 = a1;
  v14 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtNtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkouts27GlobalIdleSubagentCheckoutsEBP_(a3);
  if (*(long *)(v14 + 0x10)) {
    v15 = *(long *)(v14 + 0x10) << 5;
    v14 = *(long *)(v14 + 8);
    v16 = (unsigned long *)((unsigned long)v8 | 4);
    do {
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v8,v14);
      v7 = *(unsigned int *)v8;
      if (*(unsigned int *)v8) {
        v10 = *v16;
        v18 = (unsigned int)v16[1];
        v17 = *(unsigned long *)*(char (*)[12])((long)v16 + 0xcU);
        v4 = *(char (*)[12])((long)v16 + 0xcU);
        v20 = (unsigned int)((unsigned long)v17 >> 0x20);
        v19 = (unsigned int)v17;
        v22 = (unsigned int)((unsigned long)*(unsigned long *)((long)v16 + 0x14) >> 0x20);
        v21 = (unsigned int)*(unsigned long *)((long)v16 + 0x14);
        *v16 = v10;
        v16[1] = CONCAT44(v19,v18);
        *(unsigned int *)&v2[0xc] = v22;
        memcpy(&v2,&v4,0xc);
        *(char (*)[16])((long)v16 + 0xc) = *(unsigned __int128 *)v2;
        *(unsigned __int128 *)v2 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*(unsigned int *)v8,*(unsigned int *)&v8[4]);
        if ((SUB168(*(unsigned __int128 *)v2,0)) && ((**(void **)(SUB168(*(unsigned __int128 *)v2,8) + 0x18))(&v9), v6 = v21, v5 = v19, v30 == 0x3b8afd60f1f18a82 && v9 == 0x6a5fcf73d5941081)) {
          if (*(long *)(*(long *)(SUB168(*(unsigned __int128 *)v2,0) + 0x28) + 0x10) != a1[2]) {
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
            if (*(unsigned long *)&v8[8] != -1) {
              v13 = *(long *)(*(unsigned long *)&v8[8] + 8);
              *(long *)(*(unsigned long *)&v8[8] + 8) = v13 + -1;
              LORelease();
              if (v13 == 1) {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v8[8],0x50,8);
              }
            }
            goto label_100df4744;
          }
          v25 = (unsigned int)((unsigned long)v10 >> 0x20);
          v24 = (unsigned int)v10;
          v29 = CONCAT44(v22,v21);
          v10 = CONCAT44(v24,v7);
          v19 = v18;
          v18 = v25;
          v21 = v20;
          v20 = v5;
          v23 = v22;
          v22 = v6;
          *(unsigned __int128 *)v8 = *a2;
          *(unsigned __int128 *)v31 = a2[1];
          v9 = 0;
          v24 = (unsigned int)((unsigned long)v8 >> 0x20);
          v11 = SUB84(v8,0);
          v26 = (unsigned int)((unsigned long)&v10 >> 0x20);
          v25 = SUB84(&v10,0);
          v28 = (unsigned int)((unsigned long)&v9 >> 0x20);
          v27 = SUB84(&v9,0);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&v10,"delta_app::idle_subagent_checkouts::IdleSubagentCheckoutslocal_turns::subagents::SubagentRuntimethread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::worktree_picker::WorktreePickerdelta_app::app::user_session::UserSessionui::components::context_menu::ContextMenuui::components::scrollbar::ScrollbarStateSlotMap is full",0x39,&v11,0x10955a548);
          v14 = v9;
          if (v9) {
            if ((*(unsigned int *)v8) && (*(unsigned long *)&v8[8] != -1)) {
              v15 = *(long *)(*(unsigned long *)&v8[8] + 8);
              *(long *)(*(unsigned long *)&v8[8] + 8) = v15 + -1;
              LORelease();
              if (v15 == 1) {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v8[8],0x50,8);
              }
            }
            *(unsigned int *)&v1[8] = v18;
            *(unsigned long *)v1 = v10;
            *(unsigned int *)&v1[0xc] = v19;
            *(unsigned int *)&v3[4] = v21;
            *(unsigned int *)v3 = v20;
            *(unsigned int *)&v3[8] = v22;
            *(unsigned int *)&v3[0xc] = v23;
            *a0 = *(unsigned __int128 *)v1;
            a0[1] = *(unsigned __int128 *)v3;
            *(long *)a0[2] = v14;
            v14 = *a1;
            *a1 = v14 + -1;
            if (v14 + -1)
              return;
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client11LocalClientE9drop_slowCs53szLVEzziU_11licenses_ui(&v12);
            return;
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109558c80);
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readui::components::scrollbar::ScrollbarState<editor6::EditorScrollHandle>ui::components::scrollbar::ScrollbarState<gpui::elements::uniform_list::UniformListScrollHandle>ui::components::scrollbar::ScrollbarState<gpui::elements::list::ListState>ui::components::scrollbar::ScrollbarStateWrapper<editor6::EditorScrollHandle>ui::components::scrollbar::ScrollbarStateWrapper<gpui::elements::uniform_list::UniformListScrollHandle>ui::components::scrollbar::ScrollbarStateWrapper<gpui::elements::div::ScrollHandle>ui::components::scrollbar::ScrollbarStateWrapper<gpui::elements::list::ListState>licenses_ui::LicensesViewthread_view::ThreadViewdelta_app::DeltaWindowlocal_turns::LocalTurnseditor6::CommentModedelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::inbox::Inboxpane::comparison_menu::ComparisonMenuthread_view::background_terminals::BackgroundTerminalsdelta_app::mcp_settings::McpProviderPickerdelta_app::settings_window::SettingsWindowdelta_app::idle_subagent_checkouts::IdleSubagentCheckoutslocal_turns::subagents::SubagentRuntimethread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::worktree_picker::WorktreePickerdelta_app::app::user_session::UserSessionui::components::context_menu::ContextMenuui::components::scrollbar::ScrollbarStateSlotMap is full",4,"delta_app::idle_subagent_checkouts::IdleSubagentCheckoutslocal_turns::subagents::SubagentRuntimethread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::worktree_picker::WorktreePickerdelta_app::app::user_session::UserSessionui::components::context_menu::ContextMenuui::components::scrollbar::ScrollbarStateSlotMap is full",0x39,0x1095545d0);
        break;
      }
label_100df4744:
      v14 += 0x20;
      v15 -= 0x20;
    } while (v15);
  }
  v11 = 0;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtB4_3ops12control_flow11ControlFlowINtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkouts21IdleSubagentCheckoutsEEEB27_(&v11);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("session services must be created before a Delta windowpush_rejectedcheckpoint_would_orphan_local_deltasThe CLI destination has no parent directory.The bundled CLI is not executable.An unrelated command already exists at that location. Remove or rename it first; Delta will not replace it.",0x36,0x109560320); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
