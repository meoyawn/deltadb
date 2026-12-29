// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProvider>::model_list
// Address: 0x101c1de38; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribedNtB4_29OpenAiSubscribedModelProvider10model_list(mut a0: *mut u64, mut a1: *mut (), mut a2: i64)
{
  let mut v1: i64; // stack - 0x40 | x8
  let mut v2: i64; // tmp_ldxn | x8 | x9
  let mut v3: u64; // x0
  let mut v4: *mut i64; // x8 | x9
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: i64; // stack - 0x38 | x9
  
  v5 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 + 0x28,*((a1 as i64 + 0x150) as *mut u32),*((a1 as i64 + 0x154) as *mut u32));
  if (SUB168(v5,0) != 0 && ((**((SUB168(v5,8) + 0x18) as *mut *mut *const ()))(&mut v1), v6 == 0x22a9e62a4aef519b && v1 == 0x24dcddb6fbfbadb6)) {
    if *((SUB168(v5,0) + 0x491) as *mut u8) == 0x1 {
      v3 = __RNvNtCsf6Ugp14WWaS_9delta_app15model_providers16empty_model_list();
      *a0 = 0;
      a0[1] = v3;
      return;
    }
    if *((a1 as i64 + 0x1a0) as *mut u32) & 1 != 0 { // branch-flip
      v4 = *((a1 as i64 + 0x1a8) as *mut *mut i64);
      if (v4 == core::ptr::null_mut__ || (v2 = *v4, *v4 = v2 + 1, 0 <= v2)) {
        a0[1] = v4 as u64;
        a0[2] = 0xffffffffffffffff;
        *a0 = 1;
        return;
      }
    }
    else {
      v4 = *((a1 as i64 + 0x250) as *mut *mut i64);
      v2 = *v4;
      *v4 = v2 + 1;
      if 0 <= v2 {
        *a0 = 0;
        a0[1] = v4 as u64;
        return;
      }
    }
  }
  else {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity_released_,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity_released_,0x26,0x1095e0888);
  }
  (*(SoftwareBreakpoint(1,0x101c1df6c) as *mut *const ()))(); // jump-as-call
  return;
}
