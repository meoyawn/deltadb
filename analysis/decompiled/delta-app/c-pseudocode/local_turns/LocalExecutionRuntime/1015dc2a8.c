// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::LocalExecutionRuntime>::attach
// Address: 0x1015dc2a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs9_CsaMBZRxWanwt_11local_turnsNtB5_21LocalExecutionRuntime6attach(unsigned long *a0,unsigned long *a1,unsigned long *a2,long a3)
{
  char v1 [16]; // q0 | x1:x0
  char v2 [16]; // q1 | stack - 0x58
  unsigned long **v3; // stack - 0x60 | stack - 0x70 | x22 | x8
  unsigned long *v4; // stack - 0x68 | stack - 0x78 | x20 | x8
  unsigned char v5; // stack - 0x41 | w8
  struct_84 *v6; // x0
  unsigned long v7; // q0
  unsigned long v8; // d1
  unsigned long v9; // q1
  unsigned long *v10; // stack - 0x68 | stack - 0x78 | x1 | x20 | x21 | x8 | x9
  unsigned long **v11; // stack - 0x60 | stack - 0x70 | x22 | x8
  unsigned long v12; // stack - 0x58
  
  *(unsigned __int128 *)v1 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*(unsigned int *)a1,((unsigned int *)a1)[1]);
  if ((SUB168(*(unsigned __int128 *)v1,0)) && ((**(void **)(SUB168(*(unsigned __int128 *)v1,8) + 0x18))(&v3), v10 == (unsigned long *)0x6ae3a5e41560c913 && v3 == (unsigned long **)0xa885b255ac387696)) {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v3,SUB168(*(unsigned __int128 *)v1,0) + 200);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = (struct_84 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8);
    if (v6) {
      v6->field_0x0 = 1;
      v6->field_0x8 = 1;
      v6->field_0x10 = 0;
      v6->field_0x18 = 0xff;
      v6->field_0xa0 = 0;
      v7 = a1[1];
      v8 = a1[2];
      v9 = a1[3];
      *a0 = *a1;
      a0[1] = v7;
      a0[2] = v8;
      a0[3] = v9;
      *(unsigned long *)&v1[8] = (unsigned long)v10;
      *(unsigned long *)v1 = (unsigned long)v3;
      *(unsigned long *)&v2[8] = v12;
      *(unsigned long *)v2 = (unsigned long)v11;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v1;
      *(char (*)[16])&a0[6] = *(unsigned __int128 *)v2;
      a0[8] = (unsigned long)v6;
      v5 = 0;
      v4 = a0;
      v3 = &v4;
      v10 = a2;
      v11 = (unsigned long **)&v5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a2,"thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections",0x17,&v3,0x1095a50d8);
      if (v5 & 1) {
        __RNvNtCs9gzNNEMJy83_12delta_runner12thread_turns20serve_agent_messages(&a0[4],a3);
        v5 = 1;
        v4 = (unsigned long *)((unsigned long)v4 & 0xffffffffffffff00);
        v3 = (unsigned long **)&v5;
        v10 = &a0[4];
        v11 = &v4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&a0[4],"delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections",0x27,&v3,0x1095a5628);
        if ((unsigned long)v4 & 1) {
          v5 = 1;
          v4 = (unsigned long *)((unsigned long)v4 & 0xffffffffffffff00);
          v3 = (unsigned long **)&v5;
          v11 = &v4;
          v10 = a0;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a0,"local_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections",0x17,&v3,0x1095a5538);
          if ((unsigned long)v4 & 1)
            return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"local_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections",0x17,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
