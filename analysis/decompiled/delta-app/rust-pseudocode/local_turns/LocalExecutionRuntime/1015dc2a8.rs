// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::LocalExecutionRuntime>::attach
// Address: 0x1015dc2a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_CsaMBZRxWanwt_11local_turnsNtB5_21LocalExecutionRuntime6attach(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64, mut a3: i64)
{
  let mut v1: [u8; 16]; // q0 | x1:x0
  let mut v2: [u8; 16]; // q1 | stack - 0x58
  let mut v3: *mut *mut u64; // stack - 0x60 | stack - 0x70 | x22 | x8
  let mut v4: *mut u64; // stack - 0x68 | stack - 0x78 | x20 | x8
  let mut v5: u8; // stack - 0x41 | w8
  let mut v6: *mut struct_84; // x0
  let mut v7: u64; // q0
  let mut v8: u64; // d1
  let mut v9: u64; // q1
  let mut v10: *mut u64; // stack - 0x68 | stack - 0x78 | x1 | x20 | x21 | x8 | x9
  let mut v11: *mut *mut u64; // stack - 0x60 | stack - 0x70 | x22 | x8
  let mut v12: u64; // stack - 0x58
  
  v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*(a1 as *mut u32),*((a1 as i64 + 4) as *mut u32));
  if (SUB168(v1._0_16_,0) != 0 && ((**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v3), v10 == 0x6ae3a5e41560c913 as *mut u64 && v3 == 0xa885b255ac387696 as *mut *mut u64)) {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,SUB168(v1._0_16_,0) + 200);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut struct_84;
    if v6 != core::ptr::null_mut__ {
      (*v6).field_0x0 = 1;
      (*v6).field_0x8 = 1;
      (*v6).field_0x10 = 0;
      (*v6).field_0x18 = 0xff;
      (*v6).field_0xa0 = 0;
      v7 = a1[1];
      v8 = a1[2];
      v9 = a1[3];
      *a0 = *a1;
      a0[1] = v7;
      a0[2] = v8;
      a0[3] = v9;
      v1._8_8_ = v10 as u64;
      v1._0_8_ = v3 as u64;
      v2._8_8_ = v12;
      v2._0_8_ = v11 as u64;
      *(&mut a0[4] as *mut [u8; 16]) = v1._0_16_;
      *(&mut a0[6] as *mut [u8; 16]) = v2._0_16_;
      a0[8] = v6 as u64;
      v5 = 0;
      v4 = a0;
      v3 = &mut v4;
      v10 = a2;
      v11 = &mut v5 as *mut *mut u64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a2,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v3,0x1095a50d8);
      if v5 & 1 != 0 {
        __RNvNtCs9gzNNEMJy83_12delta_runner12thread_turns20serve_agent_messages(&mut a0[4],a3);
        v5 = 1;
        v4 = (v4 as u64 & 0xffffffffffffff00) as *mut u64;
        v3 = &mut v5 as *mut *mut u64;
        v10 = &mut a0[4];
        v11 = &mut v4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&mut a0[4],_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,&mut v3,0x1095a5628);
        if v4 as u64 & 1 != 0 {
          v5 = 1;
          v4 = (v4 as u64 & 0xffffffffffffff00) as *mut u64;
          v3 = &mut v5 as *mut *mut u64;
          v11 = &mut v4;
          v10 = a0;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a0,_local_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v3,0x1095a5538);
          if v4 as u64 & 1 != 0 {
            return;
          }
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_local_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
